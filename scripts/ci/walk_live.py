#!/usr/bin/env python3
"""walk_live.py — the live walk corpus after a deploy: did it arrive, did it pass, who is told.

Owner decision 2026-12-28 (conveyor#4335): the walk suite on a pull request's own build blocks the
merge; the executed corpus (`run-walk-gherkin.py`) tests the DEPLOYED application, so it runs right
after each deploy (`.github/workflows/walk-live.yml`), and its failure is reported loudly.

Subcommands (each one step of that workflow):

  scope    Does this push deploy anything? Reads the verdict `ci` itself recorded: the `image` job
           of the push run at this commit. `skipped` is `nothing-deployed`, never a pass. While `ci`
           has not decided, it polls; an answer that never comes counts as `deploys`, so the wait
           below fails by name instead of the corpus being dropped. On a dispatch it names the
           newest main commit whose image was built.
  wait     Wait, bounded, until `GET /version` reports the target commit or a newer main commit
           containing it. Exit 3 `deploy-not-arrived`, exit 4 `image-not-built`.
  check    One reading of the same rule, just before the corpus runs (exit 3 when it fails).
  after    One reading after the corpus: the live version must still contain the commit the corpus
           started on. Stamps both versions into the evidence record's `target`.
  verdict  Every corpus scenario has a job-backed `passed` row, or exit 1 naming each that has not.
  report   Keep ONE GitHub issue (label `walk-live-red`): created or reopened and updated while the
           live corpus is red, closed by the next complete pass.

Exit codes: 0 done, 1 the live corpus is red (`verdict`), 2 usage/unreadable input, 3 the deploy did
not arrive (or was rolled back), 4 the image was not built, 5 a GitHub call failed.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request
from pathlib import Path
from typing import Any, Callable

SHA_RE = re.compile(r"^[0-9a-f]{40}$")
# The public edge refuses the default Python-urllib User-Agent (Cloudflare 1010).
USER_AGENT = "conveyor-walk-live/1"
CI_WORKFLOW = "ci-public.yml"
IMAGE_JOB = "image"
LABEL = "walk-live-red"
TITLE = "The live walk corpus is red after a deploy"
MARKER_RE = re.compile(r"<!-- walk-live state=(red|green) sha=([0-9a-f]{40}) -->")
# How far back a dispatch looks for the newest commit whose image was built.
DISPATCH_LOOKBACK = 50
MAX_DETAIL = 300
MAX_BODY = 60_000
SECRET_RES = (
    re.compile(r"(?i)\bbearer\s+[A-Za-z0-9._~+/=-]+"),
    # A machine address: the transport's own errors name the host.
    re.compile(r"\b(?:\d{1,3}\.){3}\d{1,3}\b"),
    re.compile(r"\beyJ[A-Za-z0-9_-]+(?:\.[A-Za-z0-9_-]+){0,2}"),
    re.compile(
        r"(?i)\b(?:password|passwd|secret|client_secret|access_token|refresh_token|id_token|token|code)"
        r"\s*[=:]\s*[^\s&,;]+"
    ),
)


class GitHubError(Exception):
    """A GitHub call that failed (exit 5)."""


# ── readings ────────────────────────────────────────────────────────────────────────────────
def gh(args: list[str]) -> str:
    done = subprocess.run(["gh", *args], capture_output=True, text=True, check=False)
    if done.returncode != 0:
        raise GitHubError(f"gh {' '.join(args[:3])} failed: {done.stderr.strip()[:400]}")
    return done.stdout


def git(*args: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(["git", *args], capture_output=True, text=True, check=False)


def live_sha(url: str) -> str | None:
    """The commit the live application was built from, or None when it does not say."""
    request = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    try:
        with urllib.request.urlopen(request, timeout=20) as response:
            value = json.loads(response.read())
    except (urllib.error.URLError, OSError, ValueError):
        return None
    sha = value.get("git_sha") if isinstance(value, dict) else None
    return sha if isinstance(sha, str) and SHA_RE.match(sha) else None


def contains(newer: str, older: str) -> bool:
    """`newer` is a main commit that is, or descends from, `older`."""

    def holds() -> bool:
        return (
            git("merge-base", "--is-ancestor", older, newer).returncode == 0
            and git("merge-base", "--is-ancestor", newer, "origin/main").returncode == 0
        )

    if holds():
        return True
    # The checkout is older than the deploy it is waiting for.
    git("fetch", "-q", "origin", "+refs/heads/main:refs/remotes/origin/main")
    return holds()


def image_state(repo: str, sha: str) -> str | None:
    """The `image` job of the ci push run at `sha`: its conclusion, else its status, else None."""
    runs = json.loads(
        gh(["api", f"repos/{repo}/actions/workflows/{CI_WORKFLOW}/runs?head_sha={sha}&event=push&per_page=5"])
    ).get("workflow_runs") or []
    if not runs:
        return None
    newest = max(runs, key=lambda row: row["id"])
    listed = gh(
        ["api", "--paginate", f"repos/{repo}/actions/runs/{newest['id']}/jobs?per_page=100",
         "--jq", f'.jobs[] | select(.name == "{IMAGE_JOB}") | (.conclusion // .status)']
    ).split()
    if listed:
        return listed[0]
    # A finished run without the job never built an image.
    return "skipped" if newest.get("status") == "completed" else None


# ── the rules, with every reading injected ──────────────────────────────────────────────────
def decide_scope(state: str | None) -> str | None:
    """`nothing-deployed`, `deploys`, or None while ci has not decided."""
    if state is None:
        return None
    return "nothing-deployed" if state == "skipped" else "deploys"


def wait_for_deploy(
    target: str,
    read_live: Callable[[], str | None],
    read_image: Callable[[], str | None],
    is_contained: Callable[[str, str], bool],
    timeout: float,
    poll: float,
    clock: Callable[[], float] = time.monotonic,
    sleep: Callable[[float], None] = time.sleep,
) -> tuple[str, str | None]:
    """(`arrived` | `nothing-deployed` | `image-not-built` | `deploy-not-arrived`, last live commit)."""
    deadline = clock() + timeout
    built = False
    while True:
        live = read_live()
        if live is not None and is_contained(live, target):
            return "arrived", live
        if not built:
            image = read_image()
            built = image == "success"
            if image == "skipped":
                return "nothing-deployed", live
            if image in ("failure", "cancelled", "timed_out"):
                return "image-not-built", live
        print(f"walk-live: live is {live or 'unreadable'}; waiting for {target}", flush=True)
        if clock() >= deadline:
            return "deploy-not-arrived", live
        sleep(poll)


def redact(text: str) -> str:
    for pattern in SECRET_RES:
        text = pattern.sub("[redacted]", text)
    return text


def failing_rows(record: dict[str, Any] | None) -> list[tuple[str, str, str]]:
    """(scenario, result, first error) for every scenario that did not pass."""
    rows = (record or {}).get("scenarios")
    failing = []
    for row in rows if isinstance(rows, list) else []:
        if row.get("result") == "passed" and row.get("run_id"):
            continue
        why = row.get("detail") or row.get("reason") or "no error was recorded"
        failing.append((str(row.get("scenario")), str(row.get("result")), str(why)))
    return failing


def verdict_gaps(record: dict[str, Any], expected: set[str], baseline: str) -> list[str]:
    """Why this record is not a complete live pass; empty means it is."""
    gaps = [f"{name}: {result} — {redact(why)[:MAX_DETAIL]}" for name, result, why in failing_rows(record)]
    seen = {str(row.get("scenario")) for row in record.get("scenarios") or []}
    gaps += [f"{name}: no row in the evidence record" for name in sorted(expected - seen)]
    if not expected:
        gaps.append("the corpus is empty")
    if record.get("mode") != "job":
        gaps.append(f"the evidence mode is {record.get('mode')!r}, not job")
    recorded = (record.get("baseline") or {}).get("git_sha")
    if recorded != baseline:
        gaps.append(f"the evidence was recorded at {recorded}, not at the live commit {baseline}")
    return gaps


# ── the one issue ───────────────────────────────────────────────────────────────────────────
def code(text: str) -> str:
    """Untrusted page text as one inert code span: no mention, no markup, no line break."""
    flat = " ".join(redact(text).split()).replace("`", "'")
    return f"`{flat[:MAX_DETAIL] or '-'}`"


def red_body(stage: str, sha: str, live: str | None, run_url: str, record: dict[str, Any] | None) -> str:
    lines = [
        f"<!-- walk-live state=red sha={sha} -->",
        "The live walk corpus did not pass after a deploy. Work in this version does not count as "
        "done until a complete live pass closes this issue.",
        "",
        f"- **What failed:** {stage}",
        f"- **Commit under test:** `{sha}`",
        f"- **Live version:** `{live or 'not readable'}`",
        f"- **Run:** {run_url}",
    ]
    # A job that succeeded on its retry still carries the first attempt's error; it did not fail.
    jobs = [
        row for row in (record or {}).get("features") or []
        if row.get("error") or (row.get("last_error") and row.get("status") != "succeeded")
    ]
    if jobs:
        lines += ["", "## Failed jobs", ""]
        for row in jobs:
            why = str(row.get("last_error") or row.get("error"))
            lines.append(f"- {code(str(row.get('feature')))} job {code(str(row.get('job_id')))}: {code(why)}")
    failing = failing_rows(record)
    if failing:
        lines += ["", f"## Scenarios that did not pass ({len(failing)})", ""]
        lines += [f"- {code(name)} ({result}): {code(why)}" for name, result, why in failing]
    elif record is None:
        lines += ["", "No evidence record was written; the run log carries the first error."]
    elif not jobs:
        lines += ["", "No scenario failed; the run log carries the check that refused the pass."]
    lines += ["", "_Kept by `.github/workflows/walk-live.yml`; edits are overwritten._"]
    body = "\n".join(lines) + "\n"
    if len(body) > MAX_BODY:
        body = body[:MAX_BODY].rsplit("\n", 1)[0] + "\n\nThe list is cut here; the run's artifact has all of it.\n"
    return body


def plan_report(
    outcome: str, sha: str, issue: dict[str, Any] | None, is_contained: Callable[[str, str], bool]
) -> str:
    """`create`, `update`, `reopen`, `close` or `none`.

    A verdict on an older version never overwrites one on a newer version.
    """
    if issue is None:
        return "create" if outcome == "red" else "none"
    marker = MARKER_RE.search(issue.get("body") or "")
    recorded = marker.group(2) if marker else None
    if recorded and recorded != sha and is_contained(recorded, sha):
        return "none"
    is_open = str(issue.get("state", "")).lower() == "open"
    if outcome == "red":
        return "update" if is_open else "reopen"
    return "close" if is_open else "none"


def find_issue(repo: str) -> dict[str, Any] | None:
    """The one issue, found by its label: a title scan of a busy repository misses it past a page."""
    rows = json.loads(
        gh(["issue", "list", "--repo", repo, "--label", LABEL, "--state", "all", "--limit", "100",
            "--json", "number,state,body"])
    )
    rows = [row for row in rows if MARKER_RE.search(row.get("body") or "")]
    return min(rows, key=lambda row: row["number"]) if rows else None


def report(repo: str, outcome: str, sha: str, body: str, run_url: str) -> str:
    issue = find_issue(repo)
    act = plan_report(outcome, sha, issue, contains)
    if act == "none":
        return "nothing to change"
    number = str(issue["number"]) if issue else ""
    if act == "close":
        body = MARKER_RE.sub(f"<!-- walk-live state=green sha={sha} -->", issue["body"], count=1)
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp) / "body.md"
        path.write_text(body, encoding="utf-8")
        if act == "create":
            gh(["label", "create", LABEL, "--repo", repo, "--force", "--color", "B60205",
                "--description", "The live walk corpus failed after a deploy"])
            return gh(["issue", "create", "--repo", repo, "--title", TITLE, "--label", LABEL,
                       "--body-file", str(path)]).strip()
        gh(["issue", "edit", number, "--repo", repo, "--body-file", str(path)])
    if act == "reopen":
        gh(["issue", "reopen", number, "--repo", repo, "--comment", f"Red again at `{sha}`: {run_url}"])
    elif act == "close":
        gh(["issue", "close", number, "--repo", repo, "--comment",
            f"Resolved: the complete live corpus passed on `{sha}`: {run_url}"])
    return f"#{number} {act}"


# ── commands ────────────────────────────────────────────────────────────────────────────────
def output(**values: str) -> None:
    lines = "".join(f"{key}={value}\n" for key, value in values.items())
    path = os.environ.get("GITHUB_OUTPUT")
    if path:
        with open(path, "a", encoding="utf-8") as handle:
            handle.write(lines)
    print(lines, end="")


def say(title: str, text: str, level: str = "error") -> None:
    print(f"::{level} title={title}::{text}")
    path = os.environ.get("GITHUB_STEP_SUMMARY")
    if path:
        with open(path, "a", encoding="utf-8") as handle:
            handle.write(f"**{title}** — {text}\n")


def say_nothing_deployed(sha: str) -> None:
    say("nothing new was deployed",
        f"{sha} built no image, so the live corpus did not run. This is not a pass.", "notice")


def read_record(path: str | None) -> dict[str, Any] | None:
    if not path or not Path(path).is_file():
        return None
    value = json.loads(Path(path).read_text(encoding="utf-8"))
    if not isinstance(value, dict):
        raise ValueError(f"{path} is not a JSON object")
    return value


def cmd_scope(args: argparse.Namespace) -> int:
    if args.event == "workflow_dispatch":
        listed = git("rev-list", "--first-parent", f"--max-count={DISPATCH_LOOKBACK}", args.sha).stdout.split()
        for sha in listed:
            state = image_state(args.repo, sha)
            if state is not None and state != "skipped":
                output(scope="deploys", target=sha)
                return 0
        say("no deployed commit found", f"no image build in the last {DISPATCH_LOOKBACK} main commits")
        return 4
    deadline = time.monotonic() + args.timeout
    while True:
        scope = decide_scope(image_state(args.repo, args.sha))
        if scope or time.monotonic() >= deadline:
            break
        time.sleep(args.poll)
    if scope is None:
        say("ci has not decided", f"no image job for {args.sha} yet; the deploy wait decides", "warning")
        scope = "deploys"
    if scope == "nothing-deployed":
        say_nothing_deployed(args.sha)
    output(scope=scope, target=args.sha)
    return 0


def cmd_wait(args: argparse.Namespace) -> int:
    state, live = wait_for_deploy(
        args.sha,
        lambda: live_sha(args.version_url),
        lambda: image_state(args.repo, args.sha),
        contains,
        args.timeout,
        args.poll,
    )
    output(state=state, live_sha=live or "")
    if state == "arrived":
        return 0
    if state == "nothing-deployed":
        say_nothing_deployed(args.sha)
        return 0
    if state == "image-not-built":
        say("the image was not built", f"ci built no image for {args.sha}; there is no deploy to test")
        return 4
    say("the deploy did not arrive",
        f"the live app reports {live or 'no version'}, which does not contain {args.sha}, after {args.timeout}s")
    return 3


def cmd_check(args: argparse.Namespace) -> int:
    live = live_sha(args.version_url)
    if live is None or not contains(live, args.sha):
        say("the live version is too old", f"it reports {live or 'no version'}, which does not contain {args.sha}")
        return 3
    output(live_sha=live)
    return 0


def cmd_after(args: argparse.Namespace) -> int:
    record = read_record(args.evidence)
    if record is None:
        print(f"walk_live: no evidence record at {args.evidence}", file=sys.stderr)
        return 2
    live = live_sha(args.version_url)
    # A newer deploy during the run still contains the commit under test: both versions are recorded.
    record.setdefault("target", {}).update(deployed_sha=args.sha, deployed_sha_after=live)
    Path(args.evidence).write_text(json.dumps(record, indent=2) + "\n", encoding="utf-8")
    if live is None or not contains(live, args.sha):
        say("the live version went back during the corpus",
            f"it started on {args.sha} and now reports {live or 'no version'}")
        return 3
    return 0


def cmd_verdict(args: argparse.Namespace) -> int:
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import importlib

    corpus = importlib.import_module("run-walk-gherkin").read_corpus(Path(args.features))
    record = read_record(args.evidence)
    if record is None:
        print(f"walk_live: no evidence record at {args.evidence}", file=sys.stderr)
        return 2
    gaps = verdict_gaps(record, {row["key"] for row in corpus}, args.sha)
    for gap in gaps:
        print(f"walk_live: {gap}", file=sys.stderr)
    if gaps:
        say("the live corpus is red", f"{len(gaps)} finding(s) on the live version {args.sha}")
        return 1
    print(f"walk_live: all {len(corpus)} scenarios passed on the live version {args.sha}")
    return 0


# The workflow's jobs in order, and what a reader is told when one of them is the first to fail.
STAGES = (
    ("scope", "it could not be decided what was deployed"),
    ("deploy", "the deploy did not arrive"),
    ("corpus", "the live corpus did not pass"),
    ("publish", "the passing evidence could not be published"),
)


def outcome_of(results: dict[str, str], deploy_state: str = "") -> tuple[str | None, str]:
    """(`red` | `green` | None, the failed stage) from the jobs' results.

    None: a newer run replaced this one, or nothing was deployed. Neither is a verdict.
    """
    for job, text in STAGES:
        if results.get(job) == "failure":
            if job == "deploy" and deploy_state == "image-not-built":
                text = "ci did not build the image, so there was no deploy to test"
            return "red", text
    if all(results.get(job) == "success" for job, _ in STAGES):
        return "green", ""
    return None, ""


def cmd_report(args: argparse.Namespace) -> int:
    results = {job: os.environ.get(f"{job.upper()}_RESULT", "") for job, _ in STAGES}
    outcome, stage = outcome_of(results, os.environ.get("DEPLOY_STATE", ""))
    if outcome is None:
        print(f"walk_live: no verdict to report ({results})")
        return 0
    # Until the deploy arrived, the live version is not the one under test.
    sha = args.live_sha if os.environ.get("DEPLOY_STATE") == "arrived" and args.live_sha else args.sha
    try:
        record = read_record(args.evidence)
    except ValueError as error:
        print(f"walk_live: unreadable evidence: {error}", file=sys.stderr)
        record = None
    body = red_body(stage, sha, args.live_sha or None, args.run_url, record)
    print(f"walk_live: {outcome}: {report(args.repo, outcome, sha, body, args.run_url)}")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    commands = parser.add_subparsers(dest="command", required=True)
    specs = {
        "scope": (cmd_scope, ("repo", "sha", "event")),
        "wait": (cmd_wait, ("repo", "sha", "version-url")),
        "check": (cmd_check, ("sha", "version-url")),
        "after": (cmd_after, ("sha", "version-url", "evidence")),
        "verdict": (cmd_verdict, ("sha", "evidence")),
        "report": (cmd_report, ("repo", "sha", "run-url")),
    }
    for name, (handler, required) in specs.items():
        sub = commands.add_parser(name)
        sub.set_defaults(handler=handler)
        for flag in required:
            sub.add_argument(f"--{flag}", required=True)
        if name in ("scope", "wait"):
            sub.add_argument("--timeout", type=float, required=True, help="seconds")
            sub.add_argument("--poll", type=float, default=30.0, help="seconds between readings")
        if name == "verdict":
            sub.add_argument("--features", default="apps/walk/features")
        if name == "report":
            sub.add_argument("--live-sha", default="")
            sub.add_argument("--evidence")
    args = parser.parse_args(argv)
    if not SHA_RE.match(args.sha):
        parser.error("--sha must be a full commit sha")
    try:
        return args.handler(args)
    except GitHubError as error:
        print(f"walk_live: {error}", file=sys.stderr)
        return 5
    except (OSError, ValueError) as error:
        print(f"walk_live: {error}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
