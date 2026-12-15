"""Check the check runner without requiring sibling clones or Git credentials."""
import runpy
import unittest
from pathlib import Path

runner = runpy.run_path(str(Path(__file__).resolve().parents[1] / "check"))
affected, check_pins = runner["affected"], runner["check_pins"]


class Workspace(unittest.TestCase):
    def test_source_lock_reads_as_seven_unambiguous_lines(self):
        read = runner["source_pins"]
        pins = {key: ("%040x" % n) for n, key in enumerate(runner["EDGES"], 1)}
        text = "".join(f"{sha} cells-{key}\n" for key, sha in pins.items())
        self.assertEqual(read(text), pins)
        for invalid in ("", text[:-1], text + text, text.replace("core", "other"),
                        text.replace("runtime", "core"), text.split("\n", 1)[1],
                        text.replace(pins["agent"], "main"), text.replace("cli", "../cli")):
            with self.subTest(invalid=invalid), self.assertRaises(SystemExit):
                read(invalid)

    def test_public_dependencies_need_no_private_keys(self):
        check = runner["check_public_checkouts"]
        deps = ["cells-core", "cells-runtime"]
        checkout = """  - uses: actions/checkout@sha
      repository: bitop-cells/cells-core
      persist-credentials: false
"""
        valid = checkout + checkout.replace("core", "runtime")
        check("agent", valid, deps)
        for bad in (checkout, valid + checkout,
                    valid.replace("false", "true"), valid + "      token: shared\n",
                    valid + "      ssh-key: something\n",
                    valid + "      KEY: ${{ secrets.CELLS_CORE_READ_KEY }}\n",
                    valid.replace("actions/checkout", "other/action")):
            with self.subTest(bad=bad), self.assertRaises(SystemExit):
                check("agent", bad, deps)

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
