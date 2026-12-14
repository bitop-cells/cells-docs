"""Loopback-only acceptance of real cells-link processes and controller relay."""
import os
from pathlib import Path
import signal
import subprocess as sp
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
AGENT = ROOT / "cells-agent"
LINK_BIN = AGENT / "target" / "debug" / "cells-link"
sys.path[:0] = [str(ROOT / repo / "tests") for repo in ("cells-runtime", "cells-controller")]
import project_app as pg
from relay import build


def stop(number, _):
    raise KeyboardInterrupt


def run_bounded(cmd, cwd, env, timeout):
    proc = sp.Popen(cmd, cwd=cwd, env=env)
    try:
        code = proc.wait(timeout=timeout)
    finally:
        if proc.poll() is None:
            proc.terminate()
            try:
                proc.wait(timeout=10)
            except sp.TimeoutExpired:
                proc.kill()
                proc.wait()
    if code:
        raise sp.CalledProcessError(code, cmd)


def main():
    pg.sandbox(__file__)
    pg.prove_sandbox()
    os.umask(0o077)
    signal.signal(signal.SIGTERM, stop)

    base_env = {k: v for k, v in os.environ.items() if not k.startswith("CELLS_")}
    base_env.update(
        CARGO_NET_OFFLINE="true",
        CARGO_PROFILE_DEV_DEBUG="0",
        CARGO_INCREMENTAL="0",
    )

    build_env = {k: v for k, v in base_env.items() if k != "CARGO_TARGET_DIR"}
    run_bounded(
        ["cargo", "build", "--locked", "--bin", "cells-link"],
        cwd=AGENT,
        env=build_env,
        timeout=300,
    )
    if not LINK_BIN.is_file():
        sys.exit(f"FAIL: missing cells-link binary at {LINK_BIN}")

    # Short canonical directory keeps Unix socket paths under macOS's 104-byte limit.
    tmp_base = os.path.realpath("/tmp")
    root = None
    with tempfile.TemporaryDirectory(prefix="cl-", dir=tmp_base) as name:
        root = Path(name)
        os.chmod(root, 0o700)
        build(root)
        test_env = dict(base_env)
        test_env.setdefault("CARGO_TARGET_DIR", str(HERE.parents[1] / "target" / "relay"))
        test_env["CELLS_RELAY_TEST_ROOT"] = str(root)
        test_env["CELLS_LINK_BIN"] = str(LINK_BIN)
        cmd = [
            "cargo", "test", "--locked", "--test", "links", "--",
            "--ignored", "--exact", "--nocapture", "real_cells_link_relay_acceptance",
        ]
        run_bounded(cmd, cwd=HERE, env=test_env, timeout=180)
    if root is not None and root.exists():
        sys.exit(f"FAIL: temporary directory retained: {root}")
    print("PASS real cells-link relay acceptance, temporary identities and homes removed")


if __name__ == "__main__":
    try:
        main()
    except sp.CalledProcessError as error:
        sys.exit("FAIL: links acceptance exited %d" % error.returncode)
    except sp.TimeoutExpired:
        sys.exit("FAIL: links acceptance timed out")
    except KeyboardInterrupt:
        sys.exit(130)
