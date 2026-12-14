"""Check the offline lab's evidence and recovery rules without an engine."""
import tempfile
import unittest
from pathlib import Path
from unittest.mock import Mock

import run
import scratch


class Driver(unittest.TestCase):
    cid = "a" * 64
    token = "b" * 24
    name = "cells-provider-test-" + token + "-a"
    image = "sha256:" + "c" * 64
    volume = "d" * 64
    binding = dict(id=cid, token=token, name=name, image=image, generation=1)

    def test_named_test_actually_ran(self):
        output = "test selected ... ok\ntest result: ok. 1 passed; 0 failed"
        run.require_test(output, "selected")
        for other in (output.replace("1 passed", "0 passed"),
                      output.replace("selected", "other"), output + "\n" + output):
            with self.subTest(other=other), self.assertRaises(RuntimeError):
                run.require_test(other, "selected")

    def test_recovery_requires_the_original_record(self):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "intent.json"
            for state in ("deleting", "released"):
                scratch.save(path, self.binding, state)
                self.assertEqual(scratch.read_state(path, self.binding), state)
                for change in (dict(generation=2), dict(id="e" * 64), dict(token="f" * 24)):
                    self.assertIsNone(scratch.read_state(path, dict(self.binding, **change)))
                saved = path.read_bytes()
                for invalid in (saved[:-1], saved.replace(b': 1', b': true'),
                                saved.replace(b': 1', b': 2, "generation": 1')):
                    path.write_bytes(invalid)
                    self.assertIsNone(scratch.read_state(path, self.binding))

    def test_observation_requires_both_identifiers_and_the_private_mount(self):
        valid = (f"{self.cid} {self.image} /{self.name} {self.token} "
                 f"none true false 65534:65534 {scratch.MOUNT}")
        def observe(*replies):
            return scratch.observe(Mock(side_effect=replies), self.binding)

        self.assertFalse(observe("", ""))
        self.assertTrue(observe(self.cid, self.cid, valid))
        for responses in (("", self.cid), (self.cid, ""), (self.cid, "f" * 64),
                          (self.cid, self.cid, valid.replace("8m", "16m")),
                          (self.cid, self.cid, valid.replace(self.token, "x"))):
            with self.subTest(replies=responses), self.assertRaises(ValueError):
                observe(*responses)

    def test_cleanup_rejects_foreign_or_leaked_allocations(self):
        for replies in (("", self.cid), (self.cid, "f" * 64), ("", "", self.volume)):
            invoke = Mock(side_effect=replies)
            with self.subTest(replies=replies), self.assertRaises(AssertionError):
                run.remove_owned(invoke, ["docker"], self.name, self.token,
                                 (self.cid, self.volume))
            self.assertFalse(any("rm" in call.args for call in invoke.call_args_list))


if __name__ == "__main__":
    unittest.main()
