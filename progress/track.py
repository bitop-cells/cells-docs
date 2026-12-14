#!/usr/bin/env python3
"""Generate the private local tracker. No web server or browser-side API tokens."""
import argparse
import concurrent.futures
import datetime as dt
import fcntl
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time
import webbrowser

import sources

HERE = Path(__file__).resolve().parent
WORKSPACE = HERE.parent.parent
OUT = Path.home() / ".local/state/bitop-cells/progress"
REPOS = sources.REPOS
INTERVAL = 300


def stamp():
    return dt.datetime.now(dt.timezone.utc).isoformat(timespec="seconds")


def literal(data):
    # A Git commit can contain HTML, a closing script tag or JS delimiters.
    return json.dumps(data, ensure_ascii=True, allow_nan=False).replace("<", "\\u003c")


def atomic(path, data):
    with tempfile.NamedTemporaryFile("w", encoding="utf-8", dir=path.parent, delete=False) as f:
        f.write(data)
    os.replace(f.name, path)


def write_page(folder, remote, watch, syncing=False):
    try:
        render(folder, remote, watch, syncing)
    except (OSError, ValueError, KeyError, TypeError) as exc:
        if not watch or not (folder / "index.html").is_file():
            raise
        print(f"Keeping the last good snapshot ({type(exc).__name__}).", flush=True)


def validate_steps(steps):
    if not isinstance(steps, list) or not steps:
        raise ValueError("Missing milestone list")
    labels = set()
    for step in steps:
        if (not isinstance(step, list) or len(step) not in (2, 3)
                or step[0] not in ("done", "active", "partial", "pending")
                or not all(isinstance(v, str) and v.strip() for v in step[1:])
                or step[1] in labels):
            raise ValueError("Invalid or repeated milestone")
        labels.add(step[1])


def render(folder, remote, watch, syncing):
    items = []
    for name in REPOS:
        try:
            local = sources.local(WORKSPACE, name)
        except Exception:
            local = {"missing": False, "error": "Checkout unavailable"}
        items.append(dict(name=name, local=local, github=remote.get(name)))
    plan = json.loads((HERE / "roadmap.json").read_text())
    if not plan["stages"] or not plan["current"]["steps"] or not plan["releases"]:
        raise ValueError("Roadmap incomplete")
    releases = set()
    for item in [plan["current"], *plan.get("queued", []), *plan.get("lab", [])]:
        validate_steps(item["steps"])
        if item["release"] in releases:
            raise ValueError("Repeated work checklist")
        releases.add(item["release"])
    for stage in plan["stages"]:
        if not isinstance(stage, list) or len(stage) != 6:
            raise ValueError("Missing stage details")
        validate_steps(stage[5])
    verified = {row[2] for stage in plan["stages"] for row in stage[5]
                if len(row) == 3 and row[0] == "done"}
    for item in plan.get("lab", []):
        if item["release"] not in verified or any(step[0] != "done" for step in item["steps"]):
            raise ValueError("Unverified lab milestone")
    data = literal(dict(plan=plan, repos=items, at=stamp(), watch=watch, syncing=syncing))
    page = (HERE / "index.html").read_text()
    for key, asset in [("LOGO", "mark.svg"), ("MACHINE", "machine.svg"),
                       ("STYLE", "style.css"), ("SCRIPT", "app.js")]:
        page = page.replace("<!--" + key + "-->", (HERE / asset).read_text())
    if page.count("CELLS_INITIAL_SNAPSHOT") != 1:
        raise ValueError("Missing or repeated tracker snapshot placeholder")
    atomic(folder / "status.js", "window.updateCells(" + data + ");")
    atomic(folder / "index.html", page.replace("CELLS_INITIAL_SNAPSHOT", data))


def collect(previous):
    def lookup(repo):
        try:
            values = sources.github(repo)
        except (OSError, ValueError, subprocess.SubprocessError, AttributeError, TypeError, KeyError):
            values = {"error": "GitHub unavailable"}
        if values.get("error") and not values.get("sha") and previous.get(repo, {}).get("sha"):
            return {**previous[repo], "error": "Last known result · " + values["error"]}
        return dict(values, checked=stamp())
    with concurrent.futures.ThreadPoolExecutor(max_workers=3) as pool:
        return dict(zip(REPOS, pool.map(lookup, REPOS)))


def run(folder, watch, show):
    os.umask(0o077)
    folder.mkdir(mode=0o700, parents=True, exist_ok=True)
    if folder.is_symlink() or folder.stat().st_uid != os.getuid() or folder.stat().st_mode & 0o077:
        raise SystemExit("Choose a private output directory owned by you (0700).")
    path = folder / "index.html"
    print(path.as_uri(), flush=True)
    with (folder / ".lock").open("w") as lock:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            if show and path.is_file():
                webbrowser.open(path.as_uri())
            print("The local tracker is already updating.")
            return
        remote = {}
        while True:
            if watch:
                write_page(folder, remote, watch, True)
                if show:
                    webbrowser.open(path.as_uri())
                    show = False
            remote = collect(remote)
            write_page(folder, remote, watch)
            if not watch:
                if show:
                    webbrowser.open(path.as_uri())
                return
            print("GitHub checked. Local changes refresh every 20s. Press Ctrl-C to stop.", flush=True)
            deadline = time.monotonic() + INTERVAL
            while time.monotonic() < deadline:
                time.sleep(min(20, max(0, deadline - time.monotonic())))
                if time.monotonic() < deadline:
                    write_page(folder, remote, watch)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--watch", action="store_true", help="Keep refreshing until interrupted")
    parser.add_argument("--open", action="store_true", help="Open the local page in your browser")
    args = parser.parse_args()
    try:
        run(OUT, args.watch, args.open)
    except KeyboardInterrupt:
        sys.exit(0)
