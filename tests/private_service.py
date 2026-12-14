"""Operator-only one-shot service probe. Requires explicit approval for live use."""

import argparse
import contextlib
import datetime as dt
import hashlib
import io
import json
import re
import secrets
import shlex
import subprocess
import tarfile
import time
from pathlib import Path

from cryptography import x509
from cryptography.hazmat.primitives import serialization as ser
from cryptography.hazmat.primitives.asymmetric import ec
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.x509.oid import ExtendedKeyUsageOID, NameOID
from probe_release import describe, verify
from worker_links import CLI, PAIR, require, snapshot

TEST = "check.svc.cells.internal"
ROLES = (("dial", "dns", "ingress"), ("origin", "accept"))
FILES = (
    "test.json",
    "enabled",
    "probe",
    "cert.der",
    "key.der",
    "ca.der",
    "server.der",
    "endpoint",
    "peer.der",
    "relay.sock",
)


def identities():
    now = dt.datetime.now(dt.timezone.utc)
    ca = Ed25519PrivateKey.generate()

    def name(n):
        return x509.Name([x509.NameAttribute(NameOID.COMMON_NAME, n)])

    def issue(n, key, usage=None):
        b = (
            x509.CertificateBuilder()
            .subject_name(name(n))
            .issuer_name(name("probe-ca"))
            .public_key(key.public_key())
            .serial_number(x509.random_serial_number())
            .not_valid_before(now - dt.timedelta(seconds=15))
            .not_valid_after(now + dt.timedelta(minutes=4))
            .add_extension(
                x509.BasicConstraints(ca=usage is None, path_length=None), critical=True
            )
        )
        if usage:
            b = b.add_extension(x509.ExtendedKeyUsage([usage]), critical=False)
        if usage == ExtendedKeyUsageOID.SERVER_AUTH:
            b = b.add_extension(
                x509.SubjectAlternativeName(
                    [x509.DNSName("controller.cells.internal")]
                ),
                False,
            )
        return b.sign(ca, None).public_bytes(ser.Encoding.DER)

    root = issue("probe-ca", ca)

    def leaf(n, usage):
        k = ec.generate_private_key(ec.SECP256R1())
        return {
            "ca.der": root,
            "cert.der": issue(n, k, usage),
            "key.der": k.private_bytes(
                ser.Encoding.DER, ser.PrivateFormat.PKCS8, ser.NoEncryption()
            ),
        }

    src = leaf("probe-src", ExtendedKeyUsageOID.CLIENT_AUTH)
    dst = leaf("probe-dst", ExtendedKeyUsageOID.SERVER_AUTH)
    dst["peer.der"] = src["cert.der"]
    src["server.der"] = dst["cert.der"]
    return src, dst


def remote(host, command, data=b""):
    require(host in PAIR)
    return (
        subprocess.check_output(
            [
                "ssh",
                "-oBatchMode=yes",
                "-oStrictHostKeyChecking=yes",
                "-oConnectTimeout=5",
                host + "-lan",
                command,
            ],
            input=data,
            timeout=25,
        )
        .decode()
        .strip()
    )


def ctl(*args):
    return json.loads(subprocess.check_output([CLI, "--json", *args], timeout=105))


def cleanup_cell(cell):
    d = ctl("delete", cell)
    require(d["id"] == cell and d["disk_removed"] and d["unit_removed"])
    print("PASS deleted", cell)


def launch(stack, host, label):
    vm = ctl(
        "--host",
        host + "-lan",
        "run",
        label,
        "--class",
        "nano",
        "--image",
        "busybox",
        "--network",
        "private",
        "--arch",
        "amd64",
        "--ttl",
        "210",
    )
    require(vm["name"] == label and re.fullmatch(r"c-[0-9a-f]{32}", vm["id"]))
    stack.callback(cleanup_cell, vm["id"])
    require(
        vm["host"] == host + "-lan"
        and vm["network"] == "private"
        and vm["generation"] == 1
    )
    print("Launched", vm["id"], host)
    return {
        "id": vm["id"],
        "host": host,
        "task": secrets.token_hex(16),
        "generation": 1,
        "expires": vm["expires_at"],
    }


def execute(cell, cmd):
    r = ctl("exec", cell["id"] + "@1", cmd)
    require(r["exit_code"] == 0)
    return r["output"].strip()


def namespace(c):
    unit = "bitop-cell-" + c["id"] + ".service"
    pid, ino = remote(
        c["host"],
        f"""set -eu
pid=$(systemctl show -p MainPID --value {unit})
test "$pid" -gt 1
grep -Fq '/{unit}' /proc/$pid/cgroup
net=$(sudo -n stat -Lc %i /proc/$pid/ns/net)
test "$net" != "$(stat -Lc %i /proc/self/ns/net)"
sudo -n nsenter --net=/proc/$pid/ns/net -- ip -4 addr show dev celltap | grep -Fq '192.0.2.1/30'
echo "$pid $net" """,
    ).split()
    return int(pid), int(ino)


def stop(host, path, units):
    require(re.fullmatch(r"/run/cells-svc-[a-f0-9]{12}-[01]", path))
    targets = " ".join(units)
    remote(
        host,
        f"""set -eu
for unit in {targets}; do
  if [ "$(systemctl show --value -p LoadState "$unit")" != not-found ]; then
    sudo -n systemctl stop "$unit" || test "$(systemctl show --value -p LoadState "$unit")" = not-found
  fi
  test "$(systemctl show --value -p ActiveState "$unit")" = inactive
done
test ! -e {path}""",
    )
    print("PASS removed temporary units and identities", host)


def service(host, unit, props, cmd):
    args = [
        "sudo",
        "-n",
        "systemd-run",
        "--quiet",
        "--collect",
        "--service-type=exec",
        "--unit",
        unit,
    ]
    for prop in [
        "User=nick",
        "NoNewPrivileges=yes",
        "PrivateDevices=yes",
        "PrivateTmp=yes",
        "ProtectSystem=strict",
        "ProtectHome=tmpfs",
        "IPAddressDeny=any",
        "LimitCORE=0",
        "UMask=0077",
        "TimeoutStopSec=3",
        "TasksMax=12",
        *props,
    ]:
        args.extend(["-p", prop])
    remote(host, shlex.join([*args, "--", *cmd]))


def stage(stack, work, test, idx, creds, binary, ips):
    c = (test["src"], test["dst"])[idx]
    host = c["host"]
    pid, ino = namespace(c)
    path = f"/run/cells-svc-{work}-{idx}"
    units = [f"cells-svc-{work}-{r}.service" for r in ROLES[idx]]
    cfg = dict(test, local_ip=ips[idx], peer_ip=ips[1 - idx], namespace=ino, pid=pid)
    files = dict(
        creds, probe=binary, enabled=b"", **{"test.json": json.dumps(cfg).encode()}
    )
    if idx == 0:
        files["endpoint"] = f"{ips[1]}:8080".encode()
    buf = io.BytesIO()
    with tarfile.open(fileobj=buf, mode="w") as tar:
        for n, content in files.items():
            require(n in FILES)
            item = tarfile.TarInfo(n)
            item.mode = 0o500 if n == "probe" else 0o600
            item.size = len(content)
            tar.addfile(item, io.BytesIO(content))
    # A bounded systemd unit owns the tmpfs directory and removes the keys
    # even if the operator loses connectivity before the ExitStack unwinds.
    keep = Path(path).name + ".service"
    remote(host, f'test "$(findmnt -no FSTYPE /run)" = tmpfs && test ! -e {path}')
    service(
        host,
        keep,
        [
            "RuntimeDirectory=" + Path(path).name,
            "RuntimeDirectoryMode=0700",
            "RuntimeMaxSec=180",
            "CapabilityBoundingSet=",
            "PrivateNetwork=yes",
        ],
        ["/usr/bin/sleep", "175"],
    )
    stack.callback(stop, host, path, [*units, keep])
    require(remote(host, f"stat -c %a:%U {path}") == "700:nick")
    digest = remote(host, f"cd {path} && tar -xf - && sha256sum probe", buf.getvalue())
    require(digest.split()[0] == hashlib.sha256(binary).hexdigest())
    for role, unit in zip(ROLES[idx], units):
        tap = role in ("ingress", "dns", "origin")
        properties = [
            "BindReadOnlyPaths=/home/nick/.local/share/bitop-cells/managed-v1/"
            + c["id"],
            "RestrictAddressFamilies=AF_INET AF_UNIX",
            "IPAddressAllow=" + ("192.0.2.0/30" if tap else ips[1 - idx] + "/32"),
            "CapabilityBoundingSet="
            + ("CAP_NET_BIND_SERVICE" if role == "dns" else ""),
            "RuntimeMaxSec=140",
            "MemoryMax=96M",
            "CPUQuota=25%",
            "WorkingDirectory=" + path,
        ]
        if role == "dns":
            properties.append("AmbientCapabilities=CAP_NET_BIND_SERVICE")
        if tap:
            properties.append(f"NetworkNamespacePath=/proc/{pid}/ns/net")
        if role in ("origin", "dial"):
            properties.append("ReadWritePaths=" + path)
        service(host, unit, properties, [path + "/probe", role])
    time.sleep(0.3)
    require(
        remote(host, "systemctl is-active " + " ".join(units)).split()
        == ["active"] * len(units)
    )
    return path


def run(binary, cross):
    peers = snapshot()
    hosts = PAIR if cross else (PAIR[0], PAIR[0])
    ips = [peers[h][2] for h in hosts] if cross else ["127.0.0.1"] * 2
    work = secrets.token_hex(6)
    with contextlib.ExitStack() as stack:
        dst = launch(stack, hosts[1], "web-" + work)
        src = launch(stack, hosts[0], "app-" + work)
        execute(
            dst,
            "mkdir web && printf cells-probe-ok >web/index.html && httpd -p 8080 -h web",
        )
        require(ctl("fetch", dst["id"] + "@1", "8080")["body"] == "cells-probe-ok")
        execute(
            src,
            "printf 'nameserver 192.0.2.1\\n' >/etc/resolv.conf; command -v wget && command -v nslookup",
        )
        issued = int(time.time())
        test = {
            "src": src,
            "dst": dst,
            "plan": hashlib.sha256(binary).hexdigest(),
            "issued": issued,
            "until": issued + 120,
        }
        require(min(src["expires"], dst["expires"]) >= test["until"])
        creds = identities()
        paths = {i: stage(stack, work, test, i, creds[i], binary, ips) for i in (1, 0)}
        print("PASS bounded roles active", hosts)

        def wget(authority):
            return execute(
                src, f"wget -T 3 -O - http://{authority}/ 2>/dev/null || printf REFUSED"
            )

        answer = execute(src, f"nslookup {TEST} 192.0.2.1")
        require(TEST in answer and "192.0.2.1" in answer.partition("Name:")[2])
        require(wget(TEST + ":8080") == "cells-probe-ok")
        print("PASS project DNS and bounded GET", hosts)
        for address in [
            "other.svc.cells.internal:8080",
            TEST + ":8081",
            "192.0.2.1:8080",
        ]:
            require(wget(address) == "REFUSED")
        print("PASS unknown service, wrong port and direct address refused")
        require(wget(TEST + ":8080") == "cells-probe-ok")
        remote(hosts[1], "rm " + paths[1] + "/enabled")
        refusal = execute(
            src, f"wget -T 3 -O - http://{TEST}:8080/ 2>&1 || printf REFUSED"
        )
        require("403" in refusal and refusal.endswith("REFUSED"))
        receipt = remote(
            hosts[1],
            f"sudo -n journalctl -q --no-pager -o cat _SYSTEMD_UNIT=cells-svc-{work}-accept.service",
        )
        require(
            receipt.splitlines()
            == [
                "pinned TLS service permitted=" + flag
                for flag in ("true", "true", "false")
            ]
        )
        print("PASS pinned TLS decisions matched both fetches and revoked request")
        require(
            "NXDOMAIN"
            in execute(src, "nslookup other.svc.cells.internal 192.0.2.1 2>&1 || true")
        )
        remote(hosts[0], "rm " + paths[0] + "/enabled")
        require("NXDOMAIN" in execute(src, f"nslookup {TEST} 192.0.2.1 2>&1 || true"))
        require(int(time.time()) < test["until"])
        print("PASS destination revocation and DNS withdrawal before expiry")
    require(snapshot() == peers)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    p.add_argument("--live", required=True, choices=["same", "cross"])
    p.add_argument("--binary", required=True, type=Path)
    p.add_argument("--release", required=True, type=Path)
    args = p.parse_args()
    binary = args.binary.read_bytes()
    root = Path(__file__).resolve().parents[2]
    commits = {
        r: subprocess.check_output(
            ["git", "-C", root / ("cells-" + r), "rev-parse", "HEAD"], text=True
        ).strip()
        for r in ("core", "runtime")
    }
    manifest = describe(binary, **commits)
    verify(
        Path.home() / ".config/bitop-cells/release-signing-v1/public",
        manifest,
        json.loads(args.release.read_bytes()),
    )
    print("PASS dual signatures", manifest)
    run(binary, args.live == "cross")
