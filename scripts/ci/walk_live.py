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
  wait     Wait, bounded, until `GET /version` steadily reports the target commit or one newer main
           commit containing it. Exit 3 `deploy-not-arrived`, exit 4 `image-not-built`.
  check    The same rule, just before the corpus runs (exit 3 when it fails).
  after    After the corpus the live version must still, steadily, contain the commit the corpus
           started on. Stamps both versions and this workflow run into the evidence record's
           `target`, and `moved` when the deployed version changed during the corpus.
  moved    A moved deploy tested neither version whole: exit 1 and say no verdict was given because
           the deployed version moved, naming every failed scenario row the evidence recorded.
  verdict  Every corpus scenario has a job-backed `passed` row, or exit 1 naming each that has not.
  report   Keep ONE GitHub issue (label `walk-live-red`): created or reopened and updated while the
           live corpus is red, closed by the next complete pass. It lists the merged pull requests
           that are not proven live yet. It never touches another issue.
  proof    Is this merge commit proven live: contained in a version on which the complete corpus
           passed? Reads what `publish` put on `walk-live`, and asks GitHub whether the run it names
           is a run of this workflow on main whose corpus and publish of that version passed. Exit 0 proven, exit 1 not proven with
           the reason; missing, unknown or unreadable is not proven.
  overdue  Every 15 minutes, from merge-flow.yml: a deployed version without any verdict after
           OVERDUE_HOURS turns the issue red (exit 1). While a run that covers it is under way, only
           after ACTIVE_HOURS.

The app runs in more than one pod, so one answer says what one pod runs. "Steadily" is READINGS
consecutive answers, READING_GAP seconds apart.

Exit codes: 0 done, 1 the live corpus is red (`verdict`), a moved deploy gave no verdict (`moved`),
not proven (`proof`) or without a verdict (`overdue`), 2 usage/unreadable input, 3 the deploy did not
arrive (or was rolled back), 4 the image was not built, 5 a GitHub call failed.
"""

from __future__ import annotations

import argparse
import datetime as dt
import importlib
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
PULL_RE = re.compile(r"\s*\(#(\d+)\)\s*$")
MARKER_RE = re.compile(r"<!-- walk-live state=(red|green) sha=([0-9a-f]{40}) -->")
# How far back a dispatch looks for the newest commit whose image was built.
DISPATCH_LOOKBACK = 50
# Ten answers over 90 seconds: two pods on two versions agree ten times in a row 1 time in 512.
READINGS = 10
READING_GAP = 10.0
# How long `check` and `after` keep reading before an unsteady version is a failure.
STEADY_TIMEOUT = 300.0
WORKFLOW = "walk-live.yml"
PROOF_REF = "walk-live"
PROOF_PATH = "docs/evidence/walk-coverage.json"
FEATURES = "apps/walk/features"
# Measured 2026-12-29: from the finished image to a live version 4 minutes, a steady reading before
# and after the corpus 2 to 3 each, 96 scenarios about 16: under half an hour, and under one hour
# with another corpus in front. That is the limit when no run is under way that could still answer.
OVERDUE_HOURS = 1
# A run under way is waited for, but not for ever (a runner that never comes keeps it queued). The
# job limits of walk-live.yml after the image is built: 60 + 130 (the corpus in front) + 130 + 20.
ACTIVE_HOURS = 6
OVERDUE_LOOKBACK = 50
MAX_UNPROVEN = 50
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


def is_ancestor(older: str, newer: str) -> bool:
    return git("merge-base", "--is-ancestor", older, newer).returncode == 0


def contains(newer: str, older: str) -> bool:
    """`newer` is a main commit that is, or descends from, `older`."""

    def holds() -> bool:
        return is_ancestor(older, newer) and is_ancestor(newer, "origin/main")

    if holds():
        return True
    # The checkout is older than the deploy it is waiting for.
    git("fetch", "-q", "origin", "+refs/heads/main:refs/remotes/origin/main")
    return holds()


def image_job(repo: str, sha: str) -> tuple[str | None, str]:
    """The `image` job of the ci push run at `sha`: (conclusion, else status, else None; when it ended)."""
    runs = json.loads(
        gh(["api", f"repos/{repo}/actions/workflows/{CI_WORKFLOW}/runs?head_sha={sha}&event=push&per_page=5"])
    ).get("workflow_runs") or []
    if not runs:
        return None, ""
    newest = max(runs, key=lambda row: row["id"])
    listed = gh(
        ["api", "--paginate", f"repos/{repo}/actions/runs/{newest['id']}/jobs?per_page=100",
         "--jq", f'.jobs[] | select(.name == "{IMAGE_JOB}") | "\\(.conclusion // .status) \\(.completed_at // "")"']
    ).split()
    if listed:
        return listed[0], listed[1] if len(listed) > 1 else ""
    # A finished run without the job never built an image.
    return ("skipped" if newest.get("status") == "completed" else None), ""


def image_state(repo: str, sha: str) -> str | None:
    return image_job(repo, sha)[0]


def published_record(repo: str) -> Any:
    """The coverage record the last complete live pass published. Raises when it cannot be read."""
    return json.loads(gh(["api", "-H", "Accept: application/vnd.github.raw+json",
                          f"repos/{repo}/contents/{PROOF_PATH}?ref={PROOF_REF}"]))


def run_facts(repo: str, run_id: int) -> dict[str, Any]:
    """What GitHub says of one workflow run: its file, branch, event, conclusion and passed jobs."""
    facts = json.loads(gh(["api", f"repos/{repo}/actions/runs/{run_id}",
                           "--jq", "{path, head_branch, event, conclusion}"]))
    facts["passed"] = gh(["api", "--paginate", f"repos/{repo}/actions/runs/{run_id}/jobs?per_page=100",
                          "--jq", '.jobs[] | select(.conclusion == "success") | .name']).splitlines()
    return facts


def corpus_size(repo: str, sha: str) -> int:
    """How many scenarios the corpus has at `sha`, by the runner's own reader and without a clone."""
    owner, _, name = repo.partition("/")
    query = ("query($owner:String!,$name:String!,$tree:String!){repository(owner:$owner,name:$name){"
             "object(expression:$tree){... on Tree{entries{name object{... on Blob{text}}}}}}}")
    answer = json.loads(gh(["api", "graphql", "-f", f"query={query}", "-f", f"owner={owner}",
                            "-f", f"name={name}", "-f", f"tree={sha}:{FEATURES}"]))
    tree = ((answer.get("data") or {}).get("repository") or {}).get("object") or {}
    with tempfile.TemporaryDirectory() as tmp:
        for entry in tree.get("entries") or []:
            if entry["name"].endswith(".feature"):
                Path(tmp, Path(entry["name"]).name).write_text(entry["object"]["text"], encoding="utf-8")
        sys.path.insert(0, str(Path(__file__).resolve().parent))
        return len(importlib.import_module("run-walk-gherkin").read_corpus(Path(tmp)))


def api_contains(repo: str, newer: str, older: str) -> bool:
    """`contains` without a clone: a reader of the proof may have a shallow checkout or none."""
    return gh(["api", f"repos/{repo}/compare/{older}...{newer}", "--jq", ".status"]).strip() in ("ahead", "identical")


def active_heads(repo: str) -> list[str]:
    """The commits of the walk-live runs on main that are not finished."""
    return gh(["api", f"repos/{repo}/actions/workflows/{WORKFLOW}/runs?branch=main&per_page=50",
               "--jq", '.workflow_runs[] | select(.status != "completed") | .head_sha']).split()


def replaced_by_newer_run(repo: str, run_id: str) -> bool:
    """Whether main has a walk-live run newer than this one. Unknown is no."""
    try:
        listed = gh(["api", f"repos/{repo}/actions/workflows/{WORKFLOW}/runs?branch=main&per_page=20",
                     "--jq", ".workflow_runs[].id"]).split()
        return any(int(row) > int(run_id) for row in listed)
    except (GitHubError, ValueError) as error:
        print(f"walk_live: cannot tell whether a newer run exists: {error}", file=sys.stderr)
        return False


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
    """(`arrived` | `nothing-deployed` | `image-not-built` | `deploy-not-arrived`, last live commit).

    `arrived` takes READINGS consecutive answers naming one and the same version.
    """
    deadline = clock() + timeout
    built = False
    steady: str | None = None
    count = 0
    while True:
        live = read_live()
        if live is not None and is_contained(live, target):
            count = count + 1 if live == steady else 1
            steady = live
            if count >= READINGS:
                return "arrived", live
        else:
            steady, count = None, 0
        if not built and not count:
            image = read_image()
            built = image == "success"
            if image == "skipped":
                return "nothing-deployed", live
            if image in ("failure", "cancelled", "timed_out"):
                return "image-not-built", live
        print(f"walk-live: live is {live or 'unreadable'} ({count} of {READINGS}); waiting for {target}",
              flush=True)
        if clock() >= deadline:
            return "deploy-not-arrived", live
        sleep(READING_GAP if count else poll)


def still_live(
    target: str,
    read_live: Callable[[], str | None],
    is_contained: Callable[[str, str], bool],
    timeout: float,
    clock: Callable[[], float] = time.monotonic,
    sleep: Callable[[float], None] = time.sleep,
) -> tuple[bool, str | None]:
    """Whether READINGS consecutive answers contain `target`, and the last answer.

    A newer deploy may roll out meanwhile, so the versions may differ; one pod that answers with a
    version without `target` is a rollback at once. An unreadable answer starts the count again.
    """
    deadline = clock() + timeout
    count = 0
    while True:
        live = read_live()
        if live is not None and not is_contained(live, target):
            return False, live
        count = count + 1 if live is not None else 0
        if count >= READINGS:
            return True, live
        if clock() >= deadline:
            return False, live
        sleep(READING_GAP)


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
    if record.get("complete") is not True:
        gaps.append("the evidence record is incomplete: the corpus stopped before its end")
    if record.get("mode") != "job":
        gaps.append(f"the evidence mode is {record.get('mode')!r}, not job")
    recorded = (record.get("baseline") or {}).get("git_sha")
    if recorded != baseline:
        gaps.append(f"the evidence was recorded at {recorded}, not at the live commit {baseline}")
    return gaps


def proven_version(record: Any) -> tuple[str | None, str]:
    """The live version the published record proves, or None and why it proves none."""
    if not isinstance(record, dict):
        return None, "the published live record is not a JSON object"
    if not isinstance(record.get("evidence"), dict):
        return None, "no complete green live run is published (the published record carries no executed evidence)"
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    # One rule for "publishable" and "proven": the guard the publish job runs.
    problems = importlib.import_module("require-walk-verified").check_record(record)
    evidence = record.get("evidence")
    evidence = evidence if isinstance(evidence, dict) else {}
    counts = evidence.get("counts")
    counts = counts if isinstance(counts, dict) else {}
    target = evidence.get("target")
    if evidence.get("mode") != "job":
        problems.append(f"the evidence mode is {evidence.get('mode')!r}, not job")
    if counts.get("scenarios_passed") != counts.get("scenarios_total"):
        problems.append(f"{counts.get('scenarios_passed')} of {counts.get('scenarios_total')} scenarios passed")
    if not isinstance(target, dict) or target.get("deployed_sha") != evidence.get("baseline_sha"):
        problems.append("it does not name the live version the corpus ran on")
    elif target.get("deployed_sha_after") != evidence.get("baseline_sha"):
        problems.append("the live version changed during the corpus, so no version was tested whole")
    if problems:
        return None, f"no complete green live run is published ({problems[0]})"
    return evidence["baseline_sha"], ""


def published_version(repo: str, record: Any) -> tuple[str | None, str]:
    """`proven_version`, and the run that says so really was that run.

    Whoever can push the branch can write the record, so nothing in it is believed that GitHub
    itself can answer: the named run is a walk-live run on main whose corpus passed and which
    published this very version, and the count is that version's own corpus. The report job may still
    run, or fail, after that: it says nothing about the corpus.
    """
    version, why = proven_version(record)
    if version is None:
        return None, why
    run_id = record["evidence"]["target"].get("run_id")
    if not isinstance(run_id, int) or isinstance(run_id, bool):
        return None, "the published record does not name the workflow run that made it"
    facts = run_facts(repo, run_id)
    if str(facts.get("path")).split("@")[0] != f".github/workflows/{WORKFLOW}":
        return None, f"run {run_id} is not a run of {WORKFLOW}"
    if facts.get("head_branch") != "main" or facts.get("event") not in ("push", "workflow_dispatch"):
        return None, f"run {run_id} did not run on main"
    if facts.get("conclusion") not in (None, "success", "failure"):
        return None, f"run {run_id} was not completed (it is {facts['conclusion']})"
    if "walk-corpus" not in facts["passed"]:
        return None, f"the corpus of run {run_id} did not pass"
    if f"publish {version}" not in facts["passed"]:
        return None, f"run {run_id} did not publish {version}"
    total, size = record["evidence"]["counts"].get("scenarios_total"), corpus_size(repo, version)
    if total != size:
        return None, f"the record counts {total} scenarios, but the corpus of {version} has {size}"
    return version, ""


def live_proof(
    repo: str,
    sha: str,
    read: Callable[[str], Any] | None = None,
    is_contained: Callable[[str, str, str], bool] | None = None,
) -> tuple[bool, str]:
    """(proven, reason) for one merge commit. Anything missing, unknown or unreadable is not proven."""
    if not SHA_RE.match(sha or ""):
        return False, f"{sha!r} is not a full commit sha"
    try:
        version, why = published_version(repo, (read or published_record)(repo))
        if version is None:
            return False, why
        if not (is_contained or api_contains)(repo, version, sha):
            return False, f"the last version with a complete green live run is {version}, which does not contain {sha}"
    except Exception as error:  # noqa: BLE001 — whatever went wrong, it is no proof
        return False, f"the live proof could not be read: {' '.join(str(error).split())[:MAX_DETAIL]}"
    return True, f"{sha} is contained in {version}, on which the complete live corpus passed"


# ── the one issue ───────────────────────────────────────────────────────────────────────────
def code(text: str) -> str:
    """Untrusted page text as one inert code span: no mention, no markup, no line break."""
    flat = " ".join(redact(text).split()).replace("`", "'")
    return f"`{flat[:MAX_DETAIL] or '-'}`"


def unproven_lines(repo: str, sha: str) -> list[str]:
    """The merged pull requests from the last proven version up to `sha`, as inert text."""
    try:
        base, why = published_version(repo, published_record(repo))
    except (GitHubError, ValueError) as error:
        base, why = None, f"the published live record could not be read: {error}"
    span = f"{base}..{sha}" if base else sha
    listed = git("log", "--first-parent", "--format=%H %s", span)
    if listed.returncode != 0:
        git("fetch", "-q", "origin", "+refs/heads/main:refs/remotes/origin/main")
        listed = git("log", "--first-parent", "--format=%H %s", span)
    lines = ["", "## Merged, but not proven live yet", ""]
    if listed.returncode != 0:
        return lines + [f"The list could not be read. Treat every merge up to `{sha}` as not proven."]
    if base:
        lines += [f"Merged after `{base}`, the last version with a complete green live run:", ""]
    else:
        lines += [f"No version is proven live: {code(why)}. The newest merges:", ""]
    rows = listed.stdout.splitlines()
    for row in rows[:MAX_UNPROVEN]:
        commit, _, subject = row.partition(" ")
        pull = PULL_RE.search(subject)
        name = f"PR {pull.group(1)}" if pull else f"commit {commit[:10]}"
        # A code span, not a link: a link would write a reference into each of those pull requests.
        lines.append(f"- {name}: {code(PULL_RE.sub('', subject))}")
    if len(rows) > MAX_UNPROVEN:
        lines.append(f"- and {len(rows) - MAX_UNPROVEN} older merges")
    return lines if rows else lines + ["- none"]


def red_body(stage: str, sha: str, live: str | None, run_url: str, record: dict[str, Any] | None,
             unproven: list[str] | None = None) -> str:
    lines = [
        f"<!-- walk-live state=red sha={sha} -->",
        "The live walk corpus did not pass after a deploy. Work in this version does not count as "
        "done until a complete live pass closes this issue.",
        "",
        f"- **What failed:** {stage}",
        f"- **Commit under test:** `{sha}`",
        f"- **Live version:** `{live or 'not readable'}`",
        f"- **Run:** {run_url}",
        *(unproven or []),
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
    if record is not None and record.get("complete") is not True:
        lines += ["", f"The corpus stopped early: {len(record.get('scenarios') or [])} scenarios were "
                  "recorded and the others never ran."]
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


def report(repo: str, outcome: str, sha: str, body: str, run_url: str, dry_run: bool = False) -> str:
    issue = find_issue(repo)
    act = plan_report(outcome, sha, issue, contains)
    if act == "none":
        return "nothing to change"
    if dry_run:
        return f"dry run, would {act} the issue and wrote nothing"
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
    state, live = wait_for_deploy(
        args.sha, lambda: live_sha(args.version_url), lambda: "success", contains, STEADY_TIMEOUT, READING_GAP
    )
    if state != "arrived":
        say("the live version is too old or not steady",
            f"it last reported {live or 'no version'}; {READINGS} answers in a row must name one version "
            f"that contains {args.sha}")
        return 3
    output(live_sha=live)
    return 0


def moved_shas(record: dict[str, Any] | None, fallback: str) -> tuple[str, str]:
    """The deployed version before and after the corpus, from the record `after` stamped."""
    target = (record or {}).get("target") if isinstance(record, dict) else None
    target = target if isinstance(target, dict) else {}
    start = target.get("deployed_sha") or fallback
    end = target.get("deployed_sha_after") or fallback
    return str(start), str(end)


def record_moved(record: dict[str, Any] | None) -> bool:
    """The evidence record says the deployed version changed during the corpus."""
    target = (record or {}).get("target") if isinstance(record, dict) else None
    target = target if isinstance(target, dict) else {}
    before, after = target.get("deployed_sha"), target.get("deployed_sha_after")
    return (isinstance(before, str) and isinstance(after, str)
            and bool(before) and bool(after) and before != after)


def moved_message(record: dict[str, Any] | None, before: str, after: str) -> str:
    """Why a moved deploy gives no verdict, naming every failed scenario row the record has."""
    failing = failing_rows(record)
    text = (f"the deployed version moved during the corpus ({before} -> {after}); "
            "no verdict was given because the deployed version moved")
    if failing:
        named = "; ".join(
            f"{' '.join(redact(name).split())} ({result}): {' '.join(redact(why).split())[:MAX_DETAIL]}"
            for name, result, why in failing
        )
        text += f"; {len(failing)} failed scenario(s): {named}"
    return text


def cmd_after(args: argparse.Namespace) -> int:
    record = read_record(args.evidence)
    if record is None:
        print(f"walk_live: no evidence record at {args.evidence}", file=sys.stderr)
        return 2
    held, live = still_live(args.sha, lambda: live_sha(args.version_url), contains, STEADY_TIMEOUT)
    # A newer deploy during the run is no failure, but part of the corpus ran on each version.
    run_id = os.environ.get("GITHUB_RUN_ID", "")
    record.setdefault("target", {}).update(
        deployed_sha=args.sha, deployed_sha_after=live, run_id=int(run_id) if run_id.isdigit() else None)
    Path(args.evidence).write_text(json.dumps(record, indent=2) + "\n", encoding="utf-8")
    if not held:
        say("the live version went back during the corpus",
            f"it started on {args.sha} and now reports {live or 'no version'}")
        return 3
    moved = live != args.sha
    output(moved=str(moved).lower())
    if moved:
        say("the deployed version moved during the corpus",
            f"it started on {args.sha} and ended on {live}: neither is tested whole, so no verdict was "
            "given because the deployed version moved; the newer version's own run gives it", "warning")
    return 0


def cmd_moved(args: argparse.Namespace) -> int:
    """The deployed version moved mid-corpus: no verdict, and the run is not green."""
    record = read_record(args.evidence)
    if record is None:
        print(f"walk_live: no evidence record at {args.evidence}", file=sys.stderr)
        return 2
    before, after = moved_shas(record, args.sha)
    say("no verdict: the deployed version moved", moved_message(record, before, after))
    return 1


def cmd_verdict(args: argparse.Namespace) -> int:
    sys.path.insert(0, str(Path(__file__).resolve().parent))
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


def outcome_of(
    results: dict[str, str], deploy_state: str = "", replaced: Callable[[], bool] = lambda: False,
    moved: bool = False,
) -> tuple[str | None, str]:
    """(`red` | `green` | None, the failed stage) from the jobs' results.

    A moved deploy is judged first: the corpus ran on two versions and tested neither whole. It is
    no verdict when a newer run tests the newer version, and red without one. Otherwise a failed
    stage is red and a complete chain is green. None: a newer run replaced this one, a newer
    version went live during the corpus and has its own run, or nothing was deployed. Neither is a
    verdict. A job that was cancelled with no newer run (a person, a job limit, a lost runner) was
    replaced by nothing.
    """
    if moved:
        if replaced():
            return None, ""
        return "red", "a newer version went live during the corpus and no newer run tests it"
    for job, text in STAGES:
        if results.get(job) == "failure":
            if job == "deploy" and deploy_state == "image-not-built":
                text = "ci did not build the image, so there was no deploy to test"
            return "red", text
    if all(results.get(job) == "success" for job, _ in STAGES):
        return "green", ""
    if "cancelled" in results.values():
        if replaced():
            return None, ""
        return "red", "the run was cancelled and no newer run took its place"
    if results.get("scope") == "success" and (
        results.get("deploy") == "skipped" or deploy_state == "nothing-deployed"
    ):
        return None, ""
    return "red", "the run ended without a verdict"


def cmd_report(args: argparse.Namespace) -> int:
    results = {job: os.environ.get(f"{job.upper()}_RESULT", "") for job, _ in STAGES}
    try:
        record = read_record(args.evidence)
    except ValueError as error:
        print(f"walk_live: unreadable evidence: {error}", file=sys.stderr)
        record = None
    moved = os.environ.get("CORPUS_MOVED") == "true" or record_moved(record)
    outcome, stage = outcome_of(
        results,
        os.environ.get("DEPLOY_STATE", ""),
        lambda: replaced_by_newer_run(args.repo, os.environ.get("GITHUB_RUN_ID", "")),
        moved,
    )
    if moved:
        before, after = moved_shas(record, args.live_sha or args.sha)
        say("no verdict: the deployed version moved", moved_message(record, before, after))
    if outcome is None:
        print(f"walk_live: no verdict to report ({results})")
        return 0
    # Until the deploy arrived, the live version is not the one under test.
    sha = args.live_sha if os.environ.get("DEPLOY_STATE") == "arrived" and args.live_sha else args.sha
    body = ""
    if outcome == "red":
        body = red_body(stage, sha, args.live_sha or None, args.run_url, record, unproven_lines(args.repo, sha))
    print(f"walk_live: {outcome}: {report(args.repo, outcome, sha, body, args.run_url)}")
    return 0


def cmd_proof(args: argparse.Namespace) -> int:
    proven, reason = live_proof(args.repo, args.sha)
    print(f"walk_live: {'proven live' if proven else 'NOT PROVEN LIVE'}: {reason}")
    return 0 if proven else 1


def overdue_version(
    commits: list[str],
    has_verdict: Callable[[str], bool],
    built: Callable[[str], tuple[str | None, str]],
    now: dt.datetime,
    limit: Callable[[str], int] = lambda _sha: OVERDUE_HOURS,
) -> str | None:
    """The newest deployed commit that is `limit` hours old and that no verdict covers.

    `commits` is main from the live version back. Not only the live version counts: with a deploy
    every hour that one is always young, and no version would ever be overdue.
    """
    for sha in commits:
        if has_verdict(sha):
            return None
        state, ended = built(sha)
        if state == "success" and ended:
            age = now - dt.datetime.fromisoformat(ended.replace("Z", "+00:00"))
            if age >= dt.timedelta(hours=limit(sha)):
                return sha
    # The lookback holds no verdict at all.
    return commits[-1] if len(commits) >= OVERDUE_LOOKBACK else None


def cmd_overdue(args: argparse.Namespace) -> int:
    live = live_sha(args.version_url)
    if live is None:
        say("the live version is not readable", "so it cannot be said whether it has a live-corpus verdict")
        return 3
    if not contains(live, live):
        say("the live version is not on main", live)
        return 3
    issue = find_issue(args.repo)
    marker = MARKER_RE.search(issue["body"]) if issue else None
    verdicts = [marker.group(2)] if marker else []
    try:
        proven, _ = published_version(args.repo, published_record(args.repo))
    except (GitHubError, ValueError):
        proven = None
    verdicts += [proven] if proven else []
    commits = git("rev-list", "--first-parent", f"--max-count={OVERDUE_LOOKBACK}", live).stdout.split()
    if not commits:
        raise ValueError(f"no history of {live}")
    heads = active_heads(args.repo)

    def limit(sha: str) -> int:
        """A run that is not finished and whose commit contains `sha` can still give its verdict."""
        return ACTIVE_HOURS if any(is_ancestor(sha, head) for head in heads) else OVERDUE_HOURS

    late = overdue_version(
        commits,
        lambda sha: any(is_ancestor(sha, verdict) for verdict in verdicts),
        lambda sha: image_job(args.repo, sha),
        dt.datetime.now(dt.timezone.utc),
        limit,
    )
    if late is None:
        print(f"walk_live: no version up to {live} is overdue; {len(heads)} run(s) under way")
        return 0
    stage = f"a deployed version has had no live-corpus verdict for more than {limit(late)} hour(s)"
    body = red_body(stage, late, live, args.run_url, None, unproven_lines(args.repo, late))
    print(f"walk_live: red: {report(args.repo, 'red', late, body, args.run_url, args.dry_run)}")
    say("no live-corpus verdict", f"{stage}: {late}")
    return 1


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    commands = parser.add_subparsers(dest="command", required=True)
    specs = {
        "scope": (cmd_scope, ("repo", "sha", "event")),
        "wait": (cmd_wait, ("repo", "sha", "version-url")),
        "check": (cmd_check, ("sha", "version-url")),
        "after": (cmd_after, ("sha", "version-url", "evidence")),
        "moved": (cmd_moved, ("sha", "evidence")),
        "verdict": (cmd_verdict, ("sha", "evidence")),
        "report": (cmd_report, ("repo", "sha", "run-url")),
        "proof": (cmd_proof, ("repo", "sha")),
        "overdue": (cmd_overdue, ("repo", "version-url", "run-url")),
    }
    for name, (handler, required) in specs.items():
        sub = commands.add_parser(name)
        sub.set_defaults(handler=handler)
        for flag in required:
            sub.add_argument(f"--{flag}", required=True)
        if name in ("scope", "wait"):
            sub.add_argument("--timeout", type=float, required=True, help="seconds")
            sub.add_argument("--poll", type=float, default=30.0, help="seconds between readings")
        if name == "overdue":
            sub.add_argument("--dry-run", action="store_true", help="say what is overdue and write nothing")
        if name == "verdict":
            sub.add_argument("--features", default=FEATURES)
        if name == "report":
            sub.add_argument("--live-sha", default="")
            sub.add_argument("--evidence")
    args = parser.parse_args(argv)
    if "sha" in args and not SHA_RE.match(args.sha):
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
