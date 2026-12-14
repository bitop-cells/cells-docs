"""Read-only status sources for the progress view.

``local`` reads one sibling checkout with Git. ``github`` reads one repository
with the authenticated ``gh`` CLI against github.com: one GraphQL query and one
REST page of Actions runs. Neither function writes, caches or prints anything;
the caller caches and parallelizes. Error strings are fixed phrases plus an
HTTP status at most, never subprocess output, so nothing from ``gh`` (tokens,
hosts, prompts) can leak into results.
"""

from __future__ import annotations

import json
import os
import re
import subprocess
from urllib.parse import quote
from datetime import datetime, timezone
from pathlib import Path

OWNER = "bitop-cells"
HOST = "github.com"
REPOS = tuple(
    "cells-" + name
    for name in ("agent", "cli", "controller", "core", "docs", "mcp", "runtime", "web", "website")
)
TIMEOUT = 20  # seconds per subprocess
RUNS_PER_PAGE = 100  # one page only: workflows absent from the latest 100 runs are omitted
RELEASES = 10  # newest releases scanned for the first non-draft

GRAPHQL = """
query($owner: String!, $name: String!) {
  repository(owner: $owner, name: $name) {
    defaultBranchRef {
      name
      target { ... on Commit { oid message committedDate } }
    }
    pullRequests(states: OPEN) { totalCount }
    issues(states: OPEN) { totalCount }
    releases(first: %d, orderBy: {field: CREATED_AT, direction: DESC}) {
      nodes { tagName isDraft }
    }
  }
}
""" % RELEASES


class SourceError(Exception):
    """A failure whose message is safe to show."""


def _name(repo: str) -> str:
    name = repo.split("/", 1)[1] if repo.startswith(OWNER + "/") else repo
    if not name.startswith("cells-"):
        name = "cells-" + name
    if name not in REPOS:
        raise ValueError("unknown repository: %r" % (repo,))
    return name


def _run(argv, cwd=None, env=None) -> subprocess.CompletedProcess:
    """Run argv without a shell. Tests replace this function."""
    return subprocess.run(
        argv, cwd=cwd, env=env, stdin=subprocess.DEVNULL, capture_output=True,
        text=True, errors="replace", timeout=TIMEOUT, check=False,
    )


def _call(argv, tool, cwd=None, env=None) -> subprocess.CompletedProcess:
    try:
        return _run(argv, cwd=cwd, env=env)
    except FileNotFoundError:
        raise SourceError("%s is not installed" % tool) from None
    except subprocess.TimeoutExpired:
        raise SourceError("%s timed out" % tool) from None
    except OSError:
        raise SourceError("%s could not run" % tool) from None


def _iso(value) -> str | None:
    """Normalize epoch seconds or an ISO timestamp to YYYY-MM-DDTHH:MM:SSZ."""
    if value in (None, ""):
        return None
    try:
        if isinstance(value, (int, float)) or str(value).isdigit():
            moment = datetime.fromtimestamp(int(value), timezone.utc)
        else:
            moment = datetime.fromisoformat(str(value).replace("Z", "+00:00"))
            if moment.tzinfo is None:
                return None
        return moment.astimezone(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    except (ValueError, OverflowError, OSError):
        return None


def _subject(message) -> str | None:
    """Git's %s: the first paragraph with its lines joined by spaces."""
    if not isinstance(message, str):
        return None
    paragraph = message.strip().split("\n\n", 1)[0]
    return " ".join(line.strip() for line in paragraph.splitlines())


# Local checkout -------------------------------------------------------------

def local(root: Path, repo: str) -> dict:
    """Return the state of ``root/<repo>``, a sibling checkout.

    dirty counts porcelain entries, untracked included (an untracked directory
    counts once); ahead/behind are None without a configured, existing upstream.
    """
    name = _name(repo)
    path = Path(root) / name
    result = {"branch": None, "sha": None, "subject": None, "committed_at": None,
              "dirty": None, "ahead": None, "behind": None, "missing": False, "error": None}
    if not path.is_dir() or not (path / ".git").exists():
        result["missing"] = True
        return result
    env = dict(os.environ, GIT_OPTIONAL_LOCKS="0", GIT_TERMINAL_PROMPT="0", LC_ALL="C")
    try:
        status = _call(["git", "-C", str(path), "status", "--porcelain=v2", "--branch",
                        "--untracked-files=normal"], "git", env=env)
        if status.returncode != 0:
            raise SourceError("git status failed")
        dirty = 0
        for line in status.stdout.splitlines():
            if line.startswith("# branch.head "):
                head = line[len("# branch.head "):]
                result["branch"] = None if head == "(detached)" else head
            elif line.startswith("# branch.ab "):
                match = re.fullmatch(r"# branch\.ab \+(\d+) -(\d+)", line)
                if match:
                    result["ahead"], result["behind"] = int(match[1]), int(match[2])
            elif line and not line.startswith("#"):
                dirty += 1
        result["dirty"] = dirty
        log = _call(["git", "-C", str(path), "log", "-1", "--no-show-signature",
                     "--format=%H%x00%ct%x00%s"], "git", env=env)
        if log.returncode != 0:
            raise SourceError("git log failed")  # e.g. a repository with no commits
        sha, stamp, subject = (log.stdout.rstrip("\n").split("\0", 2) + ["", ""])[:3]
        if not re.fullmatch(r"[0-9a-f]{40}|[0-9a-f]{64}", sha):
            raise SourceError("git log returned an unexpected format")
        result.update(sha=sha, subject=subject, committed_at=_iso(stamp))
    except SourceError as error:
        result["error"] = str(error)
    return result


# GitHub ---------------------------------------------------------------------

def _gh(args, method="GET") -> tuple[object, str | None]:
    """Run ``gh api`` read-only; return (parsed JSON or None, safe error or None)."""
    env = dict(os.environ, GH_PROMPT_DISABLED="1", GH_NO_UPDATE_NOTIFIER="1",
               NO_COLOR="1", GH_PAGER="", PAGER="cat")
    env.pop("GH_HOST", None)
    env.pop("GH_REPO", None)
    try:
        proc = _call(["gh", "api", "--hostname", HOST, "--method", method] + args, "gh", env=env)
    except SourceError as error:
        return None, str(error)
    data = None
    try:
        data = json.loads(proc.stdout) if proc.stdout.strip() else None
    except ValueError:
        pass
    if proc.returncode == 0:
        return data, None if data is not None else "GitHub returned invalid JSON"
    status = re.search(r"\bHTTP (\d{3})\b", proc.stderr or "")
    if status:
        return data, "GitHub API error (HTTP %s)" % status[1]
    if re.search(r"auth login|not logged in|authentication", proc.stderr or "", re.I):
        return data, "gh is not authenticated"
    if isinstance(data, dict) and data.get("errors"):
        return data, "GitHub GraphQL error"
    return data, "gh failed"


def github(repo: str) -> dict:
    """Return the default-branch state of ``bitop-cells/<repo>`` on github.com.

    Any field that could not be read stays None (runs None, not []) and error
    names every failed part, so a partial result never looks healthy. Each run
    carries its own sha: a run whose sha differs from ``sha`` is stale.
    """
    name = _name(repo)
    result = {"default_branch": None, "sha": None, "subject": None, "committed_at": None,
              "prs": None, "issues": None, "release": None, "runs": None, "error": None}
    errors = []

    # POST is how gh sends GraphQL; the query itself is read-only.
    data, error = _gh(["graphql", "-f", "query=" + GRAPHQL,
                       "-f", "owner=" + OWNER, "-f", "name=" + name], method="POST")
    if error:
        errors.append(error)
    repository = ((data or {}).get("data") or {}).get("repository") if isinstance(data, dict) else None
    if repository:
        branch = repository.get("defaultBranchRef") or {}
        commit = branch.get("target") or {}
        result["default_branch"] = branch.get("name")
        result["sha"] = commit.get("oid")
        result["subject"] = _subject(commit.get("message"))
        result["committed_at"] = _iso(commit.get("committedDate"))
        result["prs"] = (repository.get("pullRequests") or {}).get("totalCount")
        # GraphQL issues are issues only; REST open_issues_count would add PRs.
        result["issues"] = (repository.get("issues") or {}).get("totalCount")
        releases = repository.get("releases")
        if releases is not None:
            tags = [r.get("tagName") for r in releases.get("nodes") or [] if r and not r.get("isDraft")]
            result["release"] = tags[0] if tags else None
        missing = [k for k in ("default_branch", "sha", "prs", "issues") if result[k] is None]
        if releases is None:
            missing.append("release")
        if missing and not error:
            errors.append("GitHub response lacked " + ", ".join(missing))
    elif not error:
        errors.append("GitHub repository not found")

    if result["default_branch"]:
        query = "branch=%s&per_page=%d&exclude_pull_requests=true" % (
            quote(result["default_branch"], safe=""), RUNS_PER_PAGE)
        data, error = _gh(["/repos/%s/%s/actions/runs?%s" % (OWNER, name, query)])
        runs = data.get("workflow_runs") if isinstance(data, dict) else None
        if error or not isinstance(runs, list):
            errors.append(("runs: " + error) if error else "runs: unexpected response")
        else:
            latest = {}
            for run in runs:  # newest first
                key = run.get("workflow_id") or run.get("name")
                if key not in latest:
                    latest[key] = {
                        "name": run.get("name"),
                        "status": run.get("status"),
                        "conclusion": run.get("conclusion"),
                        "url": run.get("html_url"),
                        "updated_at": _iso(run.get("updated_at")),
                        "sha": run.get("head_sha"),
                    }
            result["runs"] = sorted(latest.values(), key=lambda r: (r["name"] or ""))
    else:
        errors.append("runs: skipped without a default branch")

    result["error"] = "; ".join(dict.fromkeys(errors)) or None
    return result
