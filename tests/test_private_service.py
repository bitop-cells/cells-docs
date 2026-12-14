"""Offline tests for diagnostic release binding, pins and cleanup."""

import base64
import contextlib
import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
from urllib.parse import urlsplit

import client_preview
import private_service as probe
import probe_release as release
from cryptography import x509
from cryptography.exceptions import InvalidSignature
from cryptography.hazmat.primitives import serialization as ser


class Probe(unittest.TestCase):
    def test_browser_link_is_private_and_failure_stops_the_trial(self):
        link = urlsplit("http://127.0.0.1:12345/" + "c" * 32)
        with patch.object(client_preview.subprocess, "run") as run:
            run.return_value.returncode = 1
            with self.assertRaises(ValueError):
                client_preview.browser_read("fixture.py", link)
        run.assert_called_once()
        args, options = run.call_args
        self.assertNotIn(link.path[1:], str(args))
        fixture = json.loads(options["input"])
        self.assertEqual(fixture["token"], link.path[1:])
        self.assertEqual(fixture["port"], 12345)
        self.assertEqual(options["stderr"], client_preview.subprocess.DEVNULL)
        self.assertEqual(options["stdout"], client_preview.subprocess.DEVNULL)

    def test_scoped_pins(self):
        src, dst = probe.identities()
        self.assertEqual(src["ca.der"], dst["ca.der"])
        self.assertEqual(src["server.der"], dst["cert.der"])
        self.assertEqual(dst["peer.der"], src["cert.der"])
        self.assertNotEqual(src["key.der"], dst["key.der"])
        for role in (src, dst):
            leaf = x509.load_der_x509_certificate(role["cert.der"])
            leaf.verify_directly_issued_by(
                x509.load_der_x509_certificate(role["ca.der"])
            )
            self.assertLessEqual(
                (leaf.not_valid_after_utc - leaf.not_valid_before_utc).total_seconds(),
                255,
            )

    def test_cli_signing_context(self):
        commits = {
            "core": "a" * 40,
            "runtime": "b" * 40,
            "cli": "c" * 40,
            "controller": "d" * 40,
        }
        client = bytes.fromhex("cffaedfe0c000001")
        m = release.describe(client, **commits)
        self.assertTrue(release.payload(m).startswith(b"bitop-cells/operator-cli/v1\0"))
        with self.assertRaises(ValueError):
            release.describe(client, core=commits["core"], runtime=commits["runtime"])
        with self.assertRaises(ValueError):
            release.describe(b"garbage", **commits)

    def test_signed_manifest(self):
        binary = b"\x7fELF\x02\x01\x01" + bytes(11) + b"\x3e\x00"
        commits = {"core": "a" * 40, "runtime": "b" * 40}
        m = release.describe(binary, **commits)
        with tempfile.TemporaryDirectory() as directory:
            public = Path(directory)
            signatures = {}
            for name, (key_type, _) in release.KEYS.items():
                key = key_type.generate()
                (public / (name + ".pub")).write_bytes(
                    key.public_key().public_bytes(
                        ser.Encoding.DER, ser.PublicFormat.SubjectPublicKeyInfo
                    )
                )
                signatures[name] = base64.b64encode(
                    key.sign(release.payload(m))
                ).decode()
            signed = {"manifest": m, "signatures": signatures}
            release.verify(public, m, signed)
            for wrong in (
                release.describe(binary + b"x", **commits),
                dict(m, commits=dict(commits, runtime="c" * 40)),
            ):
                with self.assertRaises(ValueError):
                    release.verify(public, wrong, signed)
                with self.assertRaises(InvalidSignature):
                    release.verify(public, wrong, dict(signed, manifest=wrong))
            with self.assertRaises(ValueError):
                release.verify(
                    public,
                    m,
                    dict(signed, signatures={"ed25519": signatures["ed25519"]}),
                )

    def test_partial_stage_unwinds_without_starting_roles(self):
        cell = {"host": probe.PAIR[0], "id": "c-" + "a" * 32}
        with (
            patch.object(probe, "namespace", return_value=(12, 22)),
            patch.object(probe, "remote", side_effect=["", "700:nick", "bad probe"]),
            patch.object(probe, "service") as service,
            patch.object(probe, "stop") as stop,
        ):
            with self.assertRaises(ValueError), contextlib.ExitStack() as stack:
                probe.stage(
                    stack,
                    "a" * 12,
                    {"src": cell, "dst": cell},
                    0,
                    {},
                    b"test",
                    ["127.0.0.1"] * 2,
                )
            self.assertEqual(service.call_count, 1)
            self.assertIn("RuntimeDirectoryMode=0700", service.call_args.args[2])
            self.assertIn("RuntimeMaxSec=180", service.call_args.args[2])
            stop.assert_called_once()
            self.assertEqual(stop.call_args.args[2][-1], service.call_args.args[1])


if __name__ == "__main__":
    unittest.main()
