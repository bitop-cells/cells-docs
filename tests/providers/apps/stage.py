"""Stage a separate test-only binary, leaving the installed guest and its sources intact."""
from pathlib import Path
import shutil
import sys

HERE = Path(__file__).resolve().parent


def stage(root, dest):
    root = root.resolve(strict=True)
    dest = dest.resolve()
    if root == dest or root in dest.parents:
        raise SystemExit("Supply a new directory outside the workspace")
    dest.mkdir(mode=0o700)
    for repo in ("cells-core", "cells-runtime"):
        source = root / repo
        shutil.copytree(source / "src", dest / repo / "src")
        for name in ("Cargo.toml", "Cargo.lock"):
            shutil.copyfile(source / name, dest / repo / name)
    src = dest / "cells-runtime/src"
    for guest, extra in (("guest.rs", "app_terminal.rs"), ("guest.rs", "app_scratch.rs"),
                         ("guest/project.rs", "app_guest.rs")):
        with (src / guest).open("ab") as target:
            target.write(b"\n" + (HERE / extra).read_bytes())
    with (src / "guest.rs").open("a") as target:
        target.write("""
pub fn app_dispatch() -> Result<()> {
    if !Path::new("/.dockerenv").is_file() || Path::new("/dev/vdb").exists() {
        return Err(invalid());
    }
    match std::env::args().nth(1).as_deref() {
        Some("terminal") => app_terminal(),
        Some(role) => {
            app_terminal_fixture::verify_disposable_env()?;
            match role {
                "fill" => scratch_fixture::test(true),
                "reuse" => scratch_fixture::test(false),
                _ => project::app_guest(role),
            }
        }
        None => Err(invalid()),
    }
}
""")
    entry = (src / "bin/cells-guest.rs").read_text()
    if entry.count("guest::run()") != 1:
        raise SystemExit("Unexpected guest entry point")
    with (src / "bin/cells-provider-lab.rs").open("x") as out:
        out.write("#![allow(dead_code)]\n" + entry.replace("guest::run()", "guest::app_dispatch()"))


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit("Supply the workspace and a new destination")
    stage(Path(sys.argv[1]), Path(sys.argv[2]))
