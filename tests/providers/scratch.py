"""Exercise volatile scratch and restart a disposable cleanup process.

The parent represents the allocation authority. Children can only use the
exact test binding supplied by that parent. The journal never selects a
Docker target. This is not a managed worker or a persistent disk.
"""

import json
import multiprocessing
import os
from pathlib import Path
import re
import subprocess
import tempfile

MOUNT = "rw,nosuid,nodev,noexec,size=8m,mode=0700,uid=65534,gid=65534"
HELPER = "/usr/local/bin/cells-provider-lab"
INTERRUPTED = 73
STALE = 74


def save(path, binding, state):
    part = path.with_suffix(".new")
    with part.open("x") as stream:
        json.dump(dict(binding=binding, state=state), stream, sort_keys=True)
        stream.flush()
        os.fsync(stream.fileno())
    part.replace(path)
    directory = os.open(path.parent, os.O_RDONLY | os.O_DIRECTORY)
    try:
        os.fsync(directory)
    finally:
        os.close(directory)


def read_state(path, binding):
    # Compare exactly what save() writes. JSON bools compare equal to
    # integers in Python and decoding alone can hide duplicate fields.
    raw = path.read_bytes()
    for state in ("deleting", "released"):
        expected = json.dumps(dict(binding=binding, state=state), sort_keys=True)
        if raw == expected.encode("ascii"):
            return state
    return None


def observe(call, binding):
    """Only conclusive absence or a verified exact match can advance cleanup."""
    cid = binding["id"]
    name = binding["name"]
    token = binding["token"]
    image = binding["image"]
    assert re.fullmatch(r"[a-f0-9]{64}", cid)
    assert re.fullmatch(r"sha256:[a-f0-9]{64}", image)
    assert re.fullmatch(r"[a-f0-9]{24}", token)
    assert name in [f"cells-provider-test-{token}-{suffix}" for suffix in ("a", "b")]
    found = call("ps", "-aq", "--no-trunc", "--filter", "id=" + cid)
    named = call("ps", "-aq", "--no-trunc", "--filter", "name=^/" + name + "$")
    if not found and not named:
        return False
    if found != cid or named != cid:
        raise ValueError("fixture allocation changed")
    actual = call("inspect", "--format", (
        '{{.Id}} {{.Image}} {{.Name}} {{index .Config.Labels "cells.test"}} '
        '{{.HostConfig.NetworkMode}} {{.HostConfig.ReadonlyRootfs}} '
        '{{.HostConfig.Privileged}} {{.Config.User}} '
        '{{index .HostConfig.Tmpfs "/work"}}'), cid)
    if actual != f"{cid} {image} /{name} {token} none true false 65534:65534 {MOUNT}":
        raise ValueError("fixture identity or mount changed")
    return True


def reconcile(socket, path, binding, interrupt):
    assert __debug__ and socket.startswith("unix:///") and Path(socket[7:]).is_socket()

    def call(*args):
        return subprocess.check_output(
            ["docker", "--host", socket, *args], timeout=6, text=True,
            env={k: os.environ[k] for k in ("PATH", "HOME")}, stdin=subprocess.DEVNULL
        ).strip()

    if interrupt == "intent":
        assert observe(call, binding)
        save(path, binding, "deleting")
        os._exit(INTERRUPTED)
    state = read_state(path, binding)
    if state is None:
        os._exit(STALE)
    present = observe(call, binding)
    if state == "released":
        assert not present
        return
    if present:
        assert call("rm", "-f", binding["id"]) == binding["id"]
        if interrupt == "removed":
            os._exit(INTERRUPTED)
    assert not observe(call, binding)
    save(path, binding, "released")


def restart(socket, path, binding, interrupt=None, expected=0):
    # A fresh interpreter has no in-memory view of the preceding attempt.
    child = multiprocessing.get_context("spawn").Process(
        target=reconcile, args=(socket, path, binding, interrupt)
    )
    child.start()
    try:
        child.join(25)
        assert child.exitcode == expected, (interrupt, child.exitcode)
    finally:
        if child.is_alive():
            child.kill()
            child.join(3)
        child.close()


def exercise(invoke, docker, image, names, token, allocated, launch):
    def call(*args):
        return invoke(*docker, *args)

    bindings = []
    for name in names:
        cid = launch(name, "--tmpfs", "/work:" + MOUNT)
        allocated[name] = (cid, None)
        binding = dict(id=cid, token=token, image=image, name=name, generation=1)
        assert observe(call, binding)
        bindings.append(binding)
    first, second = bindings
    assert first["id"] != second["id"]
    # The first allocation stays full as the second writes its own 8 MiB.
    for phase in ("fill", "reuse"):
        for item in bindings:
            assert call("exec", item["id"], HELPER, phase) == ""
    print("PASS independent 8 MiB ceilings, ENOSPC, byte checks and reuse", flush=True)
    with tempfile.TemporaryDirectory(prefix="cells-scratch-") as store:
        for i, item in enumerate(bindings):
            path = Path(store) / f"{i}.json"
            restart(docker[-1], path, item, "intent", INTERRUPTED)
            assert read_state(path, item) == "deleting"
            restart(docker[-1], path, dict(item, generation=2), expected=STALE)
            restart(docker[-1], path, dict(item, id=bindings[1-i]["id"]), expected=STALE)
            assert observe(call, item)
            assert read_state(path, item) == "deleting"
            if i == 0:
                restart(docker[-1], path, item, "removed", INTERRUPTED)
                assert not observe(call, item)
                assert read_state(path, item) == "deleting"
                assert observe(call, second)
            restart(docker[-1], path, item)
            assert read_state(path, item) == "released"
            restart(docker[-1], path, item)
            assert not observe(call, item)
    print("PASS interrupted cleanup before and after removal, stale identity refusal and replay")
