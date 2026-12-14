"""Isolated project traffic through two worker adapters and a TLS relay."""
import os
from pathlib import Path
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path[:0] = [str(ROOT / repo / "tests") for repo in ("cells-runtime", "cells-controller")]
import project_app as pg
from relay import build

if __name__ == "__main__":
    pg.sandbox(__file__)
    pg.prove_sandbox()
    os.umask(0o077)
    os.environ.setdefault("CARGO_TARGET_DIR", str(HERE.parents[1] / "target" / "relay"))
    with tempfile.TemporaryDirectory(prefix="cells-split-") as d:
        os.environ["CELLS_RELAY_TEST_ROOT"] = d
        build(Path(d))
        pg.run_acceptance(pg.pg_bin(), crate=HERE)
    print("PASS encrypted worker application, temporary identities and database removed")
