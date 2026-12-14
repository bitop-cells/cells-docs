"""Detached signatures for the service diagnostic and the operator preview client."""

import argparse
import base64
import hashlib
import json
import os
import re
import stat
from pathlib import Path

from cryptography.hazmat.primitives import serialization
from cryptography.hazmat.primitives.asymmetric import ed25519, mldsa

KEYS = {
    "ed25519": (ed25519.Ed25519PrivateKey, ed25519.Ed25519PublicKey),
    "ml-dsa-65": (mldsa.MLDSA65PrivateKey, mldsa.MLDSA65PublicKey),
}


def describe(binary, **commits):
    if not all(re.fullmatch("[0-9a-f]{40}", rev) for rev in commits.values()):
        raise ValueError("expected exact source revisions")
    if set(commits) == {"cli", "core", "controller", "runtime"}:
        if binary[:8] != bytes.fromhex("cffaedfe0c000001"):
            raise ValueError("expected ARM64 Mach-O")
        return {
            "platform": "darwin/arm64",
            "commits": commits,
            "sha256": {"cells-ctl": hashlib.sha256(binary).hexdigest()},
        }
    if set(commits) != {"runtime", "core"}:
        raise ValueError("incorrect source set")
    if binary[:7] != b"\x7fELF\x02\x01\x01" or binary[18:20] != b"\x3e\0":
        raise ValueError("expected x86-64 Linux ELF")
    return {
        "platform": "linux/amd64",
        "commits": commits,
        "sha256": {"service-probe": hashlib.sha256(binary).hexdigest()},
    }


def payload(manifest):
    prefix = (
        b"bitop-cells/operator-cli/v1\0"
        if manifest["platform"] == "darwin/arm64"
        else b"bitop-cells/private-service-probe/v1\0"
    )
    return prefix + json.dumps(manifest, sort_keys=True, separators=(",", ":")).encode(
        "ascii"
    )


def verify(public, manifest, release):
    if (
        set(release) != {"manifest", "signatures"}
        or release["manifest"] != manifest
        or set(release["signatures"]) != set(KEYS)
    ):
        raise ValueError("release or signature set mismatch")
    for name, (_, cls) in KEYS.items():
        key = serialization.load_der_public_key((public / (name + ".pub")).read_bytes())
        if not isinstance(key, cls):
            raise TypeError("incorrect signing key type")
        key.verify(
            base64.b64decode(release["signatures"][name], validate=True),
            payload(manifest),
        )


def main():
    os.umask(0o077)
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("binary", type=Path)
    p.add_argument("release", type=Path)
    for name in ("core", "runtime"):
        p.add_argument("--" + name, required=True)
    p.add_argument("--cli")
    p.add_argument("--controller")
    group = p.add_mutually_exclusive_group(required=True)
    group.add_argument("--sign-with", type=Path)
    group.add_argument("--verify-with", type=Path)
    a = p.parse_args()
    commits = {"core": a.core, "runtime": a.runtime}
    if a.cli is not None or a.controller is not None:
        if not (a.cli and a.controller):
            p.error("client builds need --cli and --controller")
        commits.update(cli=a.cli, controller=a.controller)
    m = describe(a.binary.read_bytes(), **commits)
    if a.verify_with:
        verify(a.verify_with, m, json.loads(a.release.read_bytes()))
        return
    signatures = {}
    for name, (cls, _) in KEYS.items():
        path = a.sign_with / (name + ".key")
        mode = path.lstat().st_mode
        if not stat.S_ISREG(mode) or stat.S_IMODE(mode) != 0o600:
            raise ValueError("expected private signing key mode 0600")
        key = serialization.load_der_private_key(path.read_bytes(), password=None)
        if not isinstance(key, cls):
            raise TypeError("incorrect signing key type")
        signatures[name] = base64.b64encode(key.sign(payload(m))).decode("ascii")
    release = {"manifest": m, "signatures": signatures}
    verify(a.sign_with / "public", m, release)
    with a.release.open("x") as f:
        json.dump(release, f, sort_keys=True, indent=2)
        f.write("\n")


if __name__ == "__main__":
    main()
