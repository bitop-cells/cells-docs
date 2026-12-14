"""Approved one-Cell operator test of the signed Mac preview command."""

import argparse
import contextlib
import http.client
import json
import re
import secrets
import selectors
import socket
import subprocess
import tempfile
from pathlib import Path
from urllib.parse import urlsplit

from private_service import execute, launch
from probe_release import describe, verify
from worker_links import PAIR


def check(condition):
    if not condition:
        raise ValueError("local preview proof failed")


def proof(binary, cell):
    with subprocess.Popen(
        [binary, "--json", "preview", cell["id"], "8080"],
        stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL,
    ) as process:
        try:
            with selectors.DefaultSelector() as selector:
                selector.register(process.stdout, selectors.EVENT_READ)
                check(selector.select(15))
                details = json.loads(process.stdout.readline())
            check(set(details) == {"url", "cell", "port", "seconds"})
            check(
                details["cell"] == cell["id"] + "@1"
                and details["port"] == 8080
                and 0 < details["seconds"] <= 60
            )
            link = urlsplit(details["url"])
            check(
                link.scheme == "http"
                and link.hostname == "127.0.0.1"
                and link.port
                and re.fullmatch("/[0-9a-f]{32}", link.path)
            )

            def request(path, headers):
                client = http.client.HTTPConnection("127.0.0.1", link.port, timeout=12)
                try:
                    client.request("GET", path, headers=headers)
                    response = client.getresponse()
                    return response.status, response.headers, response.read(65537)
                finally:
                    client.close()

            for path, headers in [
                ("/invalid", {}),
                (link.path, {"Host": "other.invalid"}),
                (link.path, {"Origin": "https://other.invalid"}),
                (link.path, {"Cookie": "unrelated=1"}),
            ]:
                status, _, body = request(path, headers)
                check(status == 403 and body.startswith(b"Preview unavailable."))
            print("PASS wrong token, foreign host, origin and cookie refused")
            status, headers, body = request(
                link.path, {"Sec-Fetch-Site": "none", "Sec-Fetch-Mode": "navigate"}
            )
            check(status == 200 and body == b"<b>local check</b>")
            check(
                headers["Content-Type"] == "text/plain; charset=utf-8"
                and headers["X-Content-Type-Options"] == "nosniff"
                and headers["Cache-Control"] == "no-store"
                and "sandbox" in headers["Content-Security-Policy"]
                and "default-src 'none'" in headers["Content-Security-Policy"]
            )
            check(process.wait(timeout=5) == 0 and process.stdout.read() == b"")
            with socket.socket() as client:
                client.settimeout(1)
                check(client.connect_ex(("127.0.0.1", link.port)) != 0)
            print("PASS marker served once as inert text and loopback port closed")
        finally:
            if process.poll() is None:
                process.kill()


def main():
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument("--live", action="store_true", required=True)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--release", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[2]
    commits = {
        r: subprocess.check_output(
            ["git", "-C", root / ("cells-" + r), "rev-parse", "HEAD"], text=True
        ).strip()
        for r in ("cli", "controller", "runtime", "core")
    }
    data = args.binary.read_bytes()
    manifest = describe(data, **commits)
    verify(
        Path.home() / ".config/bitop-cells/release-signing-v1/public",
        manifest,
        json.loads(args.release.read_bytes()),
    )
    print("PASS operator release signatures", manifest)
    with tempfile.TemporaryDirectory() as work, contextlib.ExitStack() as stack:
        binary = Path(work) / "cells-ctl"
        binary.write_bytes(data)
        binary.chmod(0o500)
        cell = launch(stack, PAIR[0], "preview-" + secrets.token_hex(6))
        execute(
            cell,
            "mkdir web && printf '%s' '<b>local check</b>' >web/index.html && httpd -p 8080 -h web",
        )
        proof(binary, cell)


if __name__ == "__main__":
    main()
