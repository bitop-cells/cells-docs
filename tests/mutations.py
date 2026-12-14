"""Inject one controlled defect per project into disposable, credential-free copies."""

import os
import shutil
import subprocess
import tempfile
from pathlib import Path

root = Path(__file__).resolve().parents[2]
with tempfile.TemporaryDirectory() as td:
    base = Path(td)
    for project in [
        "docs",
        "web",
        "core",
        "runtime",
        "controller",
        "cli",
        "agent",
        "mcp",
    ]:
        src = root / ("cells-" + project)
        dest = base / src.name
        dest.mkdir()
        for name in (
            "Cargo.lock",
            "Cargo.toml",
            "src",
            "examples",
            "ui",
            "tsconfig.json",
            "check",
            "clippy.toml",
            "tests",
            "design",
        ):
            source = src / name
            if source.is_dir():
                shutil.copytree(source, dest / name)
            elif source.exists():
                shutil.copy2(source, dest / name)
        if project == "docs":
            # Engineering notes link to the standalone site guides. Copy only
            # Markdown, never dependencies, generated pages or private settings.
            site = src / "site"
            for guide in (*site.glob("*.md"), *(site / "content/docs").rglob("*.mdx")):
                target = dest / guide.relative_to(src)
                target.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(guide, target)
        for doc in src.glob("*.md"):
            shutil.copy2(doc, dest / doc.name)
    (base / "cells-web/node_modules").symlink_to(root / "cells-web/node_modules")
    os.environ.update(
        CARGO_NET_OFFLINE="true",
        CARGO_TARGET_DIR=str(base / "target"),
        CARGO_PROFILE_TEST_DEBUG="0",
    )

    def check(name, file, before, after, test, expected=None):
        # Require a passing baseline and the named failure. A missing test,
        # dependency, compiler error or stale mutation site is not a catch.
        repo = base / ("cells-" + name)
        path = repo / file
        text = path.read_text()
        if text.count(before) != 1:
            raise SystemExit(f"{name}: update mutation site {before!r}")
        cmd = (
            test.split()
            if expected
            else ["cargo", "test", "--locked", "--quiet", "--all-features", test]
        )

        def run():
            return subprocess.run(
                cmd,
                cwd=repo,
                check=False,
                stdout=subprocess.PIPE,
                stderr=subprocess.STDOUT,
                text=True,
                timeout=240,
            )

        baseline = run()
        if baseline.returncode or (not expected and "1 passed" not in baseline.stdout):
            raise SystemExit(
                f"{name} baseline failed or did not select one test: {baseline.stdout[-1500:]}"
            )
        try:
            path.write_text(text.replace(before, after))
            result = run()
            if (
                not result.returncode
                or (expected or test + " --- FAILED") not in result.stdout
            ):
                raise SystemExit(
                    f"{name} mutation survived or failed unexpectedly: {result.stdout[-1500:]}"
                )
            print(f"PASS {name} rejected {after!r}", flush=True)
        finally:
            path.write_text(text)

    check(
        "docs",
        "README.md",
        "](DIRECTION.md)",
        "](DELETED.md)",
        "./check",
        "broken local link DELETED.md",
    )
    check(
        "web",
        "ui/model.ts",
        "import { api }",
        'fetch("/api/me");\nimport { api }',
        "node tests/boundaries.mjs",
        "Route browser requests",
    )
    check(
        "runtime",
        "src/filename.rs",
        "name.len() <= 128",
        "name.len() < 128",
        "accepted_names_always_resolve_to_one_visible_component",
    )
    check(
        "core",
        "src/lib.rs",
        "host.available.vcpu < need.vcpu",
        "host.available.vcpu <= need.vcpu",
        "placement_matches_budget_and_is_independent_of_input_order",
    )
    check(
        "controller",
        "src/lib.rs",
        "cell.reserved.vcpu = 0;",
        "cell.reserved.vcpu = 1;",
        "short_traces_conserve_capacity_and_never_extend_a_lease",
    )
    check(
        "agent",
        "src/main.rs",
        "peer.write_all(&body)?;",
        'peer.write_all(b"[]")?;',
        "local_call_preserves_arguments_and_waits_for_an_explicit_reply",
    )
    check(
        "cli",
        "src/main.rs",
        '"unschedulable"',
        '"not-placeable"',
        "documented_example_matches_the_wire_contract",
    )
    check(
        "mcp",
        "src/main.rs",
        "if self.workspace_dir.is_some()",
        "if self.workspace_dir.is_none()",
        "each_directory_arms_only_its_own_tool",
    )
    check(
        "mcp",
        "src/project/transfer.rs",
        "(hash(&self.data) == *sha).then_some(true)",
        "Some(true)",
        "artifact_must_match_size_and_checksum_across_chunks",
    )
    check(
        "core",
        "src/project/network.rs",
        "now < self.expires_at",
        "now <= self.expires_at",
        "every_three_member_graph_agrees_on_dns_routes_and_access",
    )
    check(
        "core",
        "src/project/network.rs",
        "0 if self.rules.is_empty()",
        "0",
        "connection_actions_have_one_unambiguous_wire_shape",
    )
    check(
        "runtime",
        "src/project.rs",
        "self.revoked.store(true, Ordering::Release);",
        "self.revoked.store(false, Ordering::Release);",
        "source_controls_visibility_and_access",
    )
    for injected, message in [
        ('import "../main";', "Keep personal UI independent of ui/main.tsx"),
        ('void import("../main");', "Keep personal UI independent of ui/main.tsx"),
        ('window["localStorage"].clear();', "Unexpected localStorage"),
        ('window["fetch"]("/api/me");', "Route browser requests"),
    ]:
        check(
            "web",
            "ui/work/workspace.tsx",
            "const epoch =",
            injected + "\nconst epoch =",
            "node tests/boundaries.mjs",
            message,
        )
