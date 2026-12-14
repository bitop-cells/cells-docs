"""Check progress sources with local Git fixtures and a fake gh; no network."""
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "progress"))
import sources  # noqa: E402
import track  # noqa: E402

GIT_ENV = dict(os.environ, GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM="1",
               GIT_AUTHOR_NAME="t", GIT_AUTHOR_EMAIL="t@example.invalid",
               GIT_COMMITTER_NAME="t", GIT_COMMITTER_EMAIL="t@example.invalid",
               GIT_COMMITTER_DATE="1700000000 +0200", GIT_AUTHOR_DATE="1700000000 +0200")


def git(*args, cwd):
    return subprocess.run(["git", *args], cwd=cwd, env=GIT_ENV, check=True,
                          capture_output=True, text=True).stdout.strip()


class Progress(unittest.TestCase):
    def test_milestones_are_nonempty_and_unambiguous(self):
        track.validate_steps([["done", "One", "RC21"], ["active", "Two"], ["pending", "Three"]])
        for invalid in ([], None, [["maybe", "One"]], [["done", " "]],
                        [["done", "One"], ["active", "One"]], [["active", "One", 4]]):
            with self.subTest(invalid=invalid), self.assertRaises(ValueError):
                track.validate_steps(invalid)

    def test_focus_follows_the_first_unfinished_milestone(self):
        plan = json.loads((track.HERE / "roadmap.json").read_text())
        remaining = [item for stage in plan["stages"] for item in stage[5] if item[0] != "done"]
        if remaining:
            self.assertEqual([item for item in remaining if item[0] == "active"], remaining[:1])
            self.assertEqual(remaining[0][2], plan["current"]["release"])
        for item in plan.get("queued", []):
            track.validate_steps(item["steps"])
            self.assertFalse(any(step[0] == "active" for step in item["steps"]))
            self.assertIn(item["release"], [step[2] for step in remaining if len(step) == 3])

    def test_release_and_stage_counts_have_checklists(self):
        plan = json.loads((track.HERE / "roadmap.json").read_text())
        track.validate_steps(plan["current"]["steps"])
        lab = {item["release"] for item in plan.get("lab", [])}
        for item in plan.get("lab", []):
            track.validate_steps(item["steps"])
            self.assertTrue(all(step[0] == "done" for step in item["steps"]))
            self.assertTrue(any(row[0] == "done" and row[2:] == [item["release"]]
                                for stage in plan["stages"] for row in stage[5]))
        for title, status, _, _, _, milestones in plan["stages"]:
            with self.subTest(stage=title):
                track.validate_steps(milestones)
                complete = all(item[0] == "done" for item in milestones)
                lab_only = any(len(item) == 3 and item[2] in lab for item in milestones)
                self.assertEqual(status == "Verified in pilot", complete and not lab_only)
                self.assertEqual(status == "Verified in lab", complete and lab_only)


class Local(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        self.env = mock.patch.dict(os.environ, {"GIT_CONFIG_GLOBAL": os.devnull,
                                                "GIT_CONFIG_NOSYSTEM": "1"})
        self.env.start()

    def tearDown(self):
        self.env.stop()
        self.tmp.cleanup()

    def make(self, name="cells-core"):
        upstream = self.root / "upstream.git"
        git("init", "-q", "--bare", "-b", "main", str(upstream), cwd=self.root)
        repo = self.root / name
        git("clone", "-q", str(upstream), str(repo), cwd=self.root)
        git("checkout", "-q", "-b", "main", cwd=repo)
        (repo / "a").write_text("1")
        git("add", "a", cwd=repo)
        git("commit", "-q", "-m", "First line\nwrapped", "-m", "body", cwd=repo)
        git("push", "-q", "-u", "origin", "main", cwd=repo)
        return repo

    def test_clean_checkout_tracks_upstream(self):
        repo = self.make()
        state = sources.local(self.root, "cells-core")
        self.assertEqual(state["branch"], "main")
        self.assertEqual(state["sha"], git("rev-parse", "HEAD", cwd=repo))
        self.assertEqual(len(state["sha"]), 40)
        self.assertEqual(state["subject"], "First line wrapped")
        self.assertEqual(state["committed_at"], "2023-11-14T22:13:20Z")
        self.assertEqual((state["dirty"], state["ahead"], state["behind"]), (0, 0, 0))
        self.assertFalse(state["missing"])
        self.assertIsNone(state["error"])

    def test_dirty_untracked_ahead_and_behind(self):
        repo = self.make()
        other = self.root / "other"
        git("clone", "-q", str(self.root / "upstream.git"), str(other), cwd=self.root)
        (other / "b").write_text("2")
        git("add", "b", cwd=other)
        git("commit", "-q", "-m", "remote", cwd=other)
        git("push", "-q", cwd=other)
        git("fetch", "-q", cwd=repo)
        git("commit", "-q", "--allow-empty", "-m", "one", cwd=repo)
        git("commit", "-q", "--allow-empty", "-m", "two", cwd=repo)
        (repo / "a").write_text("changed")
        (repo / "new").write_text("x")
        (repo / "staged").write_text("y")
        git("add", "staged", cwd=repo)
        state = sources.local(self.root, "core")
        self.assertEqual((state["dirty"], state["ahead"], state["behind"]), (3, 2, 1))

    def test_no_upstream_and_detached(self):
        repo = self.make()
        git("checkout", "-q", "--detach", cwd=repo)
        state = sources.local(self.root, "cells-core")
        self.assertIsNone(state["branch"])
        self.assertIsNone(state["ahead"])
        self.assertIsNone(state["behind"])
        self.assertEqual(state["sha"], git("rev-parse", "HEAD", cwd=repo))

    def test_missing_checkout(self):
        state = sources.local(self.root, "cells-web")
        self.assertTrue(state["missing"])
        self.assertIsNone(state["sha"])
        (self.root / "cells-web").mkdir()  # a folder that is not a checkout
        self.assertTrue(sources.local(self.root, "cells-web")["missing"])

    def test_missing_git_binary(self):
        self.make()
        with mock.patch.object(sources, "_run", side_effect=FileNotFoundError("git")):
            state = sources.local(self.root, "cells-core")
        self.assertFalse(state["missing"])
        self.assertEqual(state["error"], "git is not installed")
        self.assertIsNone(state["sha"])

    def test_unknown_repository_is_refused(self):
        for name in ("cells-other", "../cells-core", "other/cells-core", ""):
            with self.subTest(name=name), self.assertRaises(ValueError):
                sources.local(self.root, name)


HEAD = "c" * 40
OLD = "d" * 40


def graphql(**overrides):
    repository = {
        "defaultBranchRef": {"name": "main", "target": {
            "oid": HEAD, "message": "Ship it\n\nDetails", "committedDate": "2026-12-14T12:00:00Z"}},
        "pullRequests": {"totalCount": 2},
        "issues": {"totalCount": 5},
        "releases": {"nodes": [{"tagName": "v2-draft", "isDraft": True},
                               {"tagName": "v1.1.0-rc.1", "isDraft": False}]},
    }
    repository.update(overrides)
    return {"data": {"repository": repository}}


def run(workflow, name, sha, conclusion="success", status="completed", updated="2026-12-14T12:05:00Z"):
    return {"id": 9000 + workflow, "workflow_id": workflow, "name": name, "status": status, "conclusion": conclusion,
            "html_url": "https://github.com/bitop-cells/cells-core/actions/runs/%d" % workflow,
            "updated_at": updated, "head_sha": sha, "display_title": "ignored"}


RUNS = {"workflow_runs": [
    run(1, "Verify", HEAD, status="in_progress", conclusion=None),
    run(2, "Release", OLD, conclusion="failure", updated="2026-12-01T00:00:00Z"),
    run(1, "Verify", OLD, conclusion="failure"),
]}


class FakeGh:
    """Answer gh api calls from canned (returncode, stdout, stderr) replies."""

    def __init__(self, graph=(0, graphql(), ""), runs=(0, RUNS, ""), jobs=(0, {"jobs": []}, "")):
        self.replies = {"graphql": graph, "runs": runs, "jobs": jobs}
        self.calls = []

    def __call__(self, argv, cwd=None, env=None):
        self.calls.append(argv)
        kind = "graphql" if "graphql" in argv else "jobs" if "/jobs?" in argv[-1] else "runs"
        if isinstance(self.replies[kind], BaseException):
            raise self.replies[kind]
        code, body, err = self.replies[kind]
        out = body if isinstance(body, str) else json.dumps(body)
        return subprocess.CompletedProcess(argv, code, out, err)


class GitHub(unittest.TestCase):
    def fetch(self, fake, repo="cells-core"):
        with mock.patch.object(sources, "_run", fake):
            return sources.github(repo)

    def test_healthy_repository(self):
        fake = FakeGh()
        state = self.fetch(fake)
        self.assertEqual(state["default_branch"], "main")
        self.assertEqual(state["sha"], HEAD)
        self.assertEqual(state["subject"], "Ship it")
        self.assertEqual(state["committed_at"], "2026-12-14T12:00:00Z")
        self.assertEqual((state["prs"], state["issues"]), (2, 5))
        self.assertEqual(state["release"], "v1.1.0-rc.1")  # prerelease counts, draft does not
        self.assertIsNone(state["error"])
        graph, runs = fake.calls
        self.assertEqual(graph[:6], ["gh", "api", "--hostname", "github.com", "--method", "POST"])
        self.assertIn("owner=bitop-cells", graph)
        self.assertIn("name=cells-core", graph)
        self.assertEqual(runs[:6], ["gh", "api", "--hostname", "github.com", "--method", "GET"])
        self.assertEqual(runs[6], "/repos/bitop-cells/cells-core/actions/runs"
                                  "?branch=main&per_page=100&exclude_pull_requests=true")

    def test_prs_are_not_counted_as_issues(self):
        state = self.fetch(FakeGh(graph=(0, graphql(pullRequests={"totalCount": 7},
                                                    issues={"totalCount": 0}), "")))
        self.assertEqual((state["prs"], state["issues"]), (7, 0))
        self.assertIn("issues(states: OPEN)", sources.GRAPHQL)  # GraphQL issues exclude PRs

    def test_latest_run_per_workflow_exposes_stale_ci(self):
        runs = {r["name"]: r for r in self.fetch(FakeGh())["runs"]}
        self.assertEqual(set(runs), {"Verify", "Release"})
        self.assertEqual(runs["Verify"]["sha"], HEAD)
        self.assertEqual(runs["Verify"]["status"], "in_progress")
        self.assertIsNone(runs["Verify"]["conclusion"])
        self.assertEqual(runs["Release"]["sha"], OLD)  # stale: not at HEAD
        self.assertEqual(sorted(runs["Release"]), ["conclusion", "failure", "name", "sha", "status",
                                                    "updated_at", "url"])
        self.assertIsNone(runs["Release"]["failure"])

    def failing(self, steps, count=1, **fake):
        runs = {"workflow_runs": [run(n, "W%d" % n, HEAD, conclusion="failure")
                                  for n in range(1, count + 1)]
                + [run(50, "Old", OLD, conclusion="failure")]}
        jobs = {"jobs": [{"name": "setup", "conclusion": "success", "steps": []},
                         {"name": "verify", "conclusion": "failure", "steps": steps}]}
        gh = FakeGh(runs=(0, runs, ""), **({"jobs": (0, jobs, "")} if not fake else fake))
        return gh, self.fetch(gh)

    def test_private_access_failure_needs_exact_step_and_skipped_check(self):
        access = {"name": "Check private sibling access", "conclusion": "failure"}
        skipped = {"name": "Run ./check", "conclusion": "skipped"}
        gh, state = self.failing([{"name": "Set up job", "conclusion": "success"}, access, skipped])
        self.assertIsNone(state["error"])
        self.assertEqual(state["runs"][-1]["failure"], {
            "job": "verify", "step": "Check private sibling access", "private_access": True})
        self.assertEqual(gh.calls[2][-1], "/repos/bitop-cells/cells-core/actions/runs/9001/jobs"
                                          "?filter=latest&per_page=30")
        self.assertEqual(gh.calls[2][5], "GET")
        self.assertFalse(any("logs" in arg for call in gh.calls for arg in call))
        for steps in ([access, {"name": "Run ./check", "conclusion": "failure"}],
                      [access],
                      [dict(access, name="Check private sibling access "), skipped],
                      [{"name": "Build", "conclusion": "failure"}, skipped]):
            failure = self.failing(steps)[1]["runs"][-1]["failure"]
            self.assertFalse(failure["private_access"], steps)
            self.assertEqual(failure["step"], steps[0]["name"].strip())

    def test_failure_lookups_are_bounded_and_skip_stale_runs(self):
        gh, state = self.failing([{"name": "x" * 500, "conclusion": "failure"}], count=5)
        jobs = [call[-1] for call in gh.calls if "/jobs?" in call[-1]]
        self.assertEqual(len(jobs), sources.FAILURE_PAGES)
        self.assertFalse(any("/9050/" in url for url in jobs))  # the stale run
        named = [r for r in state["runs"] if r["failure"]]
        self.assertEqual(len(named), sources.FAILURE_PAGES)
        self.assertEqual(len(named[0]["failure"]["step"]), sources.NAME_LIMIT)
        self.assertEqual(len(self.fetch(FakeGh()) and FakeGh().calls), 0)

    def test_unreadable_job_metadata_keeps_the_run_failing_without_error(self):
        for reply in ((1, "", "gh: HTTP 403: token ghp_secret"), (0, "<html>", ""),
                      (0, {"jobs": "no"}, ""), (0, {"jobs": [{"conclusion": "failure"}]}, ""),
                      subprocess.TimeoutExpired("gh", 20)):
            state = self.failing([], jobs=reply)[1]
            self.assertIsNone(state["error"])
            self.assertEqual(state["runs"][-1]["conclusion"], "failure")
            failure = state["runs"][-1]["failure"]
            self.assertIn(failure, (None, {"job": None, "step": None, "private_access": False}))
            self.assertNotIn("ghp_secret", json.dumps(state))

    def test_no_release(self):
        state = self.fetch(FakeGh(graph=(0, graphql(releases={"nodes": []}), "")))
        self.assertIsNone(state["release"])
        self.assertIsNone(state["error"])

    def test_runs_failure_is_partial_not_healthy(self):
        state = self.fetch(FakeGh(runs=(1, "", "gh: HTTP 503: Service Unavailable (https://x)")))
        self.assertEqual(state["sha"], HEAD)
        self.assertIsNone(state["runs"])  # unknown, not an empty healthy list
        self.assertEqual(state["error"], "runs: GitHub API error (HTTP 503)")

    def test_graphql_failure_keeps_everything_unknown(self):
        fake = FakeGh(graph=(1, "", "HTTP 401: Bad credentials token=ghp_secret"))
        state = self.fetch(fake)
        self.assertEqual(len(fake.calls), 1)
        for key in ("default_branch", "sha", "prs", "issues", "release", "runs"):
            self.assertIsNone(state[key], key)
        self.assertEqual(state["error"],
                         "GitHub API error (HTTP 401); runs: skipped without a default branch")
        self.assertNotIn("ghp_", state["error"])

    def test_graphql_partial_errors(self):
        body = graphql(releases=None)
        body["errors"] = [{"message": "secret detail"}]
        state = self.fetch(FakeGh(graph=(1, body, "gh: secret detail")))
        self.assertEqual(state["sha"], HEAD)
        self.assertEqual(state["error"], "GitHub GraphQL error")
        self.assertNotIn("secret", state["error"])

    def test_missing_fields_are_flagged(self):
        state = self.fetch(FakeGh(graph=(0, graphql(issues=None), "")))
        self.assertIsNone(state["issues"])
        self.assertEqual(state["error"], "GitHub response lacked issues")

    def test_missing_gh_and_timeout(self):
        for error, message in ((FileNotFoundError("gh"), "gh is not installed"),
                               (subprocess.TimeoutExpired("gh", 20), "gh timed out")):
            with self.subTest(message=message):
                state = self.fetch(FakeGh(graph=error, runs=error))
                self.assertIsNone(state["sha"])
                self.assertIsNone(state["runs"])
                self.assertTrue(state["error"].startswith(message))

    def test_unauthenticated_and_invalid_json(self):
        state = self.fetch(FakeGh(graph=(4, "", "To get started, run: gh auth login")))
        self.assertTrue(state["error"].startswith("gh is not authenticated"))
        state = self.fetch(FakeGh(runs=(0, "<html>", "")))
        self.assertEqual(state["error"], "runs: GitHub returned invalid JSON")
        self.assertIsNone(state["runs"])

    def test_unknown_repository_is_refused(self):
        fake = FakeGh()
        for name in ("cells-other", "octocat/cells-core", "cells-core/../x"):
            with self.subTest(name=name), self.assertRaises(ValueError):
                self.fetch(fake, name)
        self.assertEqual(fake.calls, [])
        self.assertEqual(self.fetch(fake, "bitop-cells/website")["sha"], HEAD)

    def test_no_shell_and_bounded_timeout(self):
        with mock.patch.object(sources.subprocess, "run") as run_:
            run_.return_value = subprocess.CompletedProcess([], 0, "{}", "")
            sources._run(["gh", "api"])
        kwargs = run_.call_args.kwargs
        self.assertNotIn("shell", kwargs)
        self.assertEqual(kwargs["timeout"], sources.TIMEOUT)
        self.assertIs(kwargs["stdin"], subprocess.DEVNULL)


if __name__ == "__main__":
    unittest.main()
