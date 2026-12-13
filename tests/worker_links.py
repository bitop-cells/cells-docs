"""Opt-in, read-only homelab TSMP check. No guest traffic or open ports."""
import argparse
import datetime as dt
import ipaddress
import json
import re
import subprocess
from pathlib import Path

PAIR = ("bitop-coder-01", "bitop-coder-02")
CLI = Path(__file__).resolve().parents[2] / "cells-cli/target/release/cells-ctl"


def require(condition):
    if not condition:
        raise ValueError("worker identity, freshness or reachability check failed")


def identity(node, name, now):
    require(node["HostName"] == name and node["OS"] == "linux")
    require(node["Online"] is True and not node.get("Expired"))
    expiry = dt.datetime.fromisoformat(node["KeyExpiry"].replace("Z", "+00:00"))
    require(expiry > now + dt.timedelta(minutes=5))
    require(node["ID"] and re.fullmatch(r"nodekey:[0-9a-f]{64}", node["PublicKey"]))
    ips = [ipaddress.ip_address(ip) for ip in node["TailscaleIPs"]]
    address, = [ip for ip in ips if ip in ipaddress.ip_network("100.64.0.0/10")]
    return node["ID"], node["PublicKey"], str(address), expiry


def validate(hosts, views, now):
    identities = {}
    for host, peer in (PAIR, PAIR[::-1]):
        row, = [row for row in hosts if row["host"] == host + "-lan"]
        require(row["hostname"] == host and not row.get("error"))
        require(row["site"]["arch"] == "amd64" and row["site"]["trust"] == "private")
        require(row["transport"] == "mTLS/TLS1.3/X25519MLKEM768")
        view = views[host]
        require(view["BackendState"] == "Running")
        own = identity(view["Self"], host, now)
        seen, = [n for n in views[peer]["Peer"].values() if n["HostName"] == host]
        require(own == identity(seen, host, now))
        identities[host] = own
    left, right = (identities[name] for name in PAIR)
    require(all(a != b for a, b in zip(left[:3], right[:3])))
    return identities


def remote(name, *args):
    require(name in PAIR)
    return subprocess.check_output(
        ["ssh", "-oBatchMode=yes", "-oStrictHostKeyChecking=yes", "-oConnectTimeout=5",
         name + "-lan", "tailscale", *args], text=True, timeout=15)


def snapshot():
    hosts = json.loads(subprocess.check_output([CLI, "--json", "hosts"], timeout=30))
    views = {name: json.loads(remote(name, "status", "--json")) for name in PAIR}
    return validate(hosts, views, dt.datetime.now(dt.timezone.utc))


def check():
    before = snapshot()
    for host, peer in (PAIR, PAIR[::-1]):
        dest = before[peer][2]
        reply = remote(host, "ping", "--tsmp", "--timeout=5s", "--c=1", dest)
        pattern = rf"pong from {re.escape(peer)} \({re.escape(dest)}(?:, [0-9]+)?\) via TSMP in .+"
        require(any(re.fullmatch(pattern, line) for line in reply.splitlines()))
    require(snapshot() == before)
    print(dt.datetime.now(dt.timezone.utc).isoformat())
    for host, peer in (PAIR, PAIR[::-1]):
        print(f"PASS {host} to {peer} encrypted TSMP")
    print("PASS peer identities and valid keys matched before and after both probes")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument("--live", required=True, action="store_true")
    parser.parse_args()
    try:
        check()
    except (KeyError, ValueError, TypeError, subprocess.SubprocessError, OSError):
        raise SystemExit("Private worker link unconfirmed. Check both peers before retrying.")
