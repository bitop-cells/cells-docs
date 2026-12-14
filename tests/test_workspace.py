"""Check the check runner without requiring sibling clones or Git credentials."""
import runpy
import unittest
from pathlib import Path

runner = runpy.run_path(str(Path(__file__).resolve().parents[1] / "check"))
affected, check_pins = runner["affected"], runner["check_pins"]


class Workspace(unittest.TestCase):
    def test_each_checkout_uses_its_own_read_key(self):
        check_keys = runner["check_deploy_keys"]
        deps = ["cells-core", "cells-runtime"]
        checkout = """  - uses: actions/checkout@sha
      repository: bitop-cells/cells-core
      ssh-key: ${{ secrets.CELLS_CORE_READ_KEY }}
      persist-credentials: false
"""
        valid = checkout + checkout.replace("core", "runtime").replace("CORE", "RUNTIME")
        check_keys("agent", valid, deps)
        for bad in (checkout, valid.replace("RUNTIME", "CORE"),
                    valid.replace("false", "true"), valid + "      token: shared\n"):
            with self.subTest(bad=bad), self.assertRaises(SystemExit):
                check_keys("agent", bad, deps)

    def test_changed_projects_include_consumers(self):
        self.assertEqual(affected(["runtime"]), ["runtime", "agent", "cli"])
        self.assertEqual(affected(["controller", "runtime", "cli"]),
                         ["runtime", "controller", "agent", "cli"])
        self.assertEqual(affected(["web"]), ["web"])
        self.assertEqual(affected(["core"]), list(runner["EDGES"]))
        for project, deps in runner["EDGES"].items():
            for dep in deps:
                self.assertLess(affected([]).index(dep), affected([]).index(project))

    def test_pins_have_one_immutable_revision_per_dependency(self):
        entry = "    repository: bitop-cells/cells-core\n    ref: "
        sha = "a" * 40
        valid = entry + sha + "\n"
        check_pins("agent", valid, {"cells-core": sha})
        check_pins("agent", valid, {"cells-core": None})
        for invalid in ("", entry + "$core", entry + "main", valid * 2,
                        valid.replace("cells-core", "cells-web"), entry + "b" * 40):
            with self.subTest(invalid=invalid), self.assertRaises(SystemExit):
                check_pins("agent", invalid, {"cells-core": sha})


if __name__ == "__main__":
    unittest.main()
