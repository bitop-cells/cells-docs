"""Offline fixtures only. No SSH or controller requests."""
from copy import deepcopy
import datetime as dt
import unittest
from unittest.mock import patch

import worker_links as links


class WorkerLinks(unittest.TestCase):
    def setUp(self):
        self.now = dt.datetime(2026, 1, 1, tzinfo=dt.timezone.utc)
        self.hosts = [dict(host=h+"-lan", hostname=h, transport="mTLS/TLS1.3/X25519MLKEM768",
                           site=dict(arch="amd64", trust="private")) for h in links.PAIR]
        first, second = [dict(ID=str(i), PublicKey="nodekey:"+str(i)*64,
                              KeyExpiry="2026-01-02T00:00:00Z", HostName=name,
                              TailscaleIPs=[f"100.64.0.{i}"], OS="linux", Online=True)
                         for i, name in enumerate(links.PAIR, 1)]
        self.a, self.b = links.PAIR
        self.views = {self.a: dict(Self=first, Peer={"b": deepcopy(second)}, BackendState="Running"),
                      self.b: dict(Self=second, Peer={"a": deepcopy(first)}, BackendState="Running")}

    def read(self):
        return links.validate(self.hosts, self.views, self.now)

    def test_inconsistent_views_and_expiry(self):
        for field, value in (("ID", "wrong"), ("Online", False), ("Expired", True),
                             ("TailscaleIPs", ["100.64.0.9"]), ("OS", "other"),
                             ("KeyExpiry", "2026-01-01T00:01:00Z")):
            with self.subTest(field=field), patch.dict(self.views[self.a]["Self"], {field: value}):
                with self.assertRaises(ValueError):
                    self.read()
        self.hosts[0]["site"]["arch"] = "arm64"
        with self.assertRaises(ValueError):
            self.read()

    def test_untrusted_or_ambiguous_roster(self):
        for row, change in (
            (self.hosts[0], {"transport": "plaintext"}),
            (self.hosts[0]["site"], {"trust": "other"}),
            (self.views[self.a], {"BackendState": "Stopped"}),
            (self.views[self.b]["Peer"], {"duplicate": self.views[self.a]["Self"]}),
        ):
            with patch.dict(row, change), self.assertRaises(ValueError):
                self.read()
        for field in ("ID", "PublicKey", "TailscaleIPs"):
            first = self.views[self.a]["Self"]
            with patch.dict(first, {field: self.views[self.b]["Self"][field]}), \
                 patch.dict(self.views[self.b]["Peer"]["a"], first), self.assertRaises(ValueError):
                self.read()

    def test_rotation_requires_agreement_and_fresh_probe(self):
        before = self.read()
        self.views[self.a]["Self"]["PublicKey"] = "nodekey:" + "a"*64
        with self.assertRaises(ValueError):
            self.read()
        self.views[self.b]["Peer"]["a"] = deepcopy(self.views[self.a]["Self"])
        after = self.read()
        self.assertNotEqual(before, after)
        replies = [f"pong from {h} ({before[h][2]}, 1234) via TSMP in 1ms" for h in (self.b,self.a)]
        with patch.object(links, "snapshot", side_effect=[before,after]), \
             patch.object(links, "remote", side_effect=replies), patch("builtins.print") as output:
            with self.assertRaises(ValueError):
                links.check()
            output.assert_not_called()

    def test_both_directions_or_no_success(self):
        pair = self.read()
        replies = [f"pong from {h} ({pair[h][2]}) via TSMP in 1ms" for h in (self.b,self.a)]
        with patch.object(links, "snapshot", return_value=pair), patch("builtins.print") as output:
            with patch.object(links, "remote", side_effect=[replies[0], "timeout"]):
                with self.assertRaises(ValueError):
                    links.check()
                output.assert_not_called()
            with patch.object(links, "remote", side_effect=replies) as ping:
                links.check()
                self.assertEqual([c.args for c in ping.call_args_list],
                    [(src, "ping", "--tsmp", "--timeout=5s", "--c=1", pair[dest][2])
                     for src, dest in ((self.a,self.b), (self.b,self.a))])
                self.assertEqual(output.call_count, 4)

    def test_unrelated_pong_does_not_prove_connectivity(self):
        with patch.object(links, "snapshot", return_value=self.read()), \
             patch.object(links, "remote", return_value="pong from other (100.64.0.2) via TSMP in 1ms"):
            with self.assertRaises(ValueError):
                links.check()


if __name__ == "__main__":
    unittest.main()
