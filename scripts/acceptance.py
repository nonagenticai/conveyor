#!/usr/bin/env python3
"""The native acceptance harness (S14 P3.1).

One checked-in manifest (`acceptance/native.toml`) and one command that refuses to call a
release reachable on partial evidence:

  * **contexts** — every required CI context's LATEST check run on the commit under test must
    conclude a declared `conclusion` (defaulting to `success`), or one of the row's
    `conclusions` where the same context legitimately differs by ref (`dco` is
    pull_request-only: `success` on a PR sha, `skipped` on a main push); an absent or
    unfinished run is red, never a pass, and an earlier success never masks a later failure.
    A `skipped` run is accepted only when the manifest's `skip_events` declares its workflow
    event, its `path_predicate` classifier says no input changed on a path-gated event
    (`pull_request`/`merge_group`, or a `push` with a completed successful or justified
    `merge_group` run on the same sha — `None`, unknown events and `workflow_dispatch` are
    refused), its `push_matrix_predicate` classifier says a main `push` selected a non-empty
    service matrix via `scripts/ci/service-images-affected.py`, or an earlier run on the same
    commit succeeded; the repository's own required-check authority (ruleset, else branch
    protection) must not name a context the manifest omits;
  * **probes** — every declared surface must answer its declared status; 404/422/5xx are never
    "reachable", and a 401 counts only where the manifest declares it (e.g. `/mcp`);
  * **commands** — each executable check runs and must select at least one test. Zero-selected
    is detected per runner (`--no-tests=fail` for nextest, `running N tests` lines for libtest,
    `stats` JSON for Playwright), and a declared `min_tests` is enforced.

Exit 0 only when every part passed. `--self-test` proves each refusal against synthetic input.

Run: `python3 scripts/acceptance.py --sha "$GITHUB_SHA"` (or with no `--sha`, `git rev-parse HEAD`).
"""

from __future__ import annotations

import argparse
import importlib.util
import json
import os
import re
import subprocess
import sys
import time
import tomllib
import urllib.error
import urllib.request
from pathlib import Path
from typing import Callable

DEFAULT_MANIFEST = Path(__file__).resolve().parent.parent / "acceptance" / "native.toml"
CLASSIFY_PATHS = Path(__file__).resolve().parent / "ci" / "classify_paths.py"
SERVICE_IMAGES_AFFECTED = Path(__file__).resolve().parent / "ci" / "service-images-affected.py"
_CHECK_RUN_RUN_ID = re.compile(r"/actions/runs/(\d+)(?:/|$)")
# The job's `github.token` cannot read classic branch protection (403 "Resource not accessible
# by integration"; measured 2026-12-15 on run 49442792667 after the required contexts moved from
# the ruleset to classic protection). The workflow mints the ci-bot App token scoped to
# `administration: read` and passes it under this name for the authority reads only; check-run
# reads keep the job token. Unset locally, the default gh credentials are used unchanged.
AUTHORITY_TOKEN_ENV = "ACCEPTANCE_AUTHORITY_TOKEN"


def fail(message: str) -> None:
    print(f"acceptance: FAIL — {message}", file=sys.stderr)


def ok(message: str) -> None:
    print(f"acceptance: ok — {message}")


def load_manifest(path: Path) -> dict:
    with path.open("rb") as handle:
        manifest = tomllib.load(handle)
    if not isinstance(manifest.get("contexts"), list) or not manifest["contexts"]:
        raise SystemExit("acceptance: the manifest declares no [[contexts]]")
    if not isinstance(manifest.get("probes"), list) or not manifest["probes"]:
        raise SystemExit("acceptance: the manifest declares no [[probes]]")
    return manifest


def run(
    command: list[str], *, timeout: int = 120, env: dict[str, str] | None = None
) -> subprocess.CompletedProcess:
    return subprocess.run(command, capture_output=True, text=True, timeout=timeout, env=env)


def gh_json(path: str, *, token: str | None = None) -> dict | list:
    """One GitHub API read; `token` overrides GH_TOKEN for this call only (env untouched)."""
    env = {**os.environ, "GH_TOKEN": token} if token else None
    result = run(["gh", "api", path], env=env)
    if result.returncode != 0:
        raise RuntimeError(result.stderr.strip() or f"gh api {path} failed")
    return json.loads(result.stdout)


def paginate_check_runs(fetch) -> list[dict]:
    """Every check run a paged fetch yields, not just the first page.

    The endpoint pages at 100, and a busy commit carries more: the queue's board/alarm/contract
    contexts land on the merge commit too. Measured 2026-12-08 on the deployed revision
    `a58a3489`: 127 check runs, with `web-gate`/`walk-gate` beyond page 1 — a single-page read
    reported both missing and refused a release whose gates were all green.
    """
    runs: list[dict] = []
    page = 1
    while True:
        batch = fetch(page)
        items = batch.get("check_runs") or []
        runs.extend(items)
        total = batch.get("total_count")
        if len(items) < 100:
            break
        if isinstance(total, int) and len(runs) >= total:
            break
        page += 1
        if page > 20:
            raise RuntimeError("check-runs pagination did not terminate")
    return runs


def commit_check_runs(repo: str, sha: str) -> list[dict]:
    return paginate_check_runs(
        lambda page: gh_json(f"repos/{repo}/commits/{sha}/check-runs?per_page=100&page={page}"))


def required_contexts(repo: str, branch: str, *, token: str | None = None) -> set[str]:
    """The repository's own required-check authority: rulesets first, then branch protection.

    `token` is the scoped authority token (AUTHORITY_TOKEN_ENV) for the rulesets and protection
    reads; when omitted the environment's ACCEPTANCE_AUTHORITY_TOKEN is used, and with neither
    the default gh credentials (GH_TOKEN) are used unchanged.
    """
    if token is None:
        token = os.environ.get(AUTHORITY_TOKEN_ENV) or None
    names: set[str] = set()
    try:
        rulesets = gh_json(f"repos/{repo}/rulesets", token=token)
    except (RuntimeError, json.JSONDecodeError):
        rulesets = []
    if isinstance(rulesets, list):
        for summary in rulesets:
            if summary.get("target") not in (None, "branch"):
                continue
            try:
                detail = gh_json(f"repos/{repo}/rulesets/{summary['id']}", token=token)
            except (RuntimeError, json.JSONDecodeError):
                continue
            ref_name = ((detail.get("conditions") or {}).get("ref_name") or {}).get("include") or []
            default_scope = any(token in ref_name for token in ("~DEFAULT_BRANCH", "~ALL"))
            if ref_name and not default_scope and f"refs/heads/{branch}" not in ref_name:
                continue
            for rule in detail.get("rules") or []:
                if rule.get("type") != "required_status_checks":
                    continue
                for check in (rule.get("parameters") or {}).get("required_status_checks") or []:
                    context = check.get("context")
                    if context:
                        names.add(context)
    if names:
        return names
    try:
        protection = gh_json(f"repos/{repo}/branches/{branch}/protection", token=token)
    except (RuntimeError, json.JSONDecodeError) as error:
        hint = "" if token else f"; set {AUTHORITY_TOKEN_ENV} to a token with administration: read"
        raise RuntimeError(
            "no required-check authority is readable (rulesets and branch protection both refused)"
            f"{hint}: {error}"
        ) from error
    for check in ((protection.get("required_status_checks") or {}).get("contexts") or []):
        names.add(check)
    return names


def changed_paths_needed(predicate: str, paths: list[str]) -> bool:
    """Ask `scripts/ci/classify_paths.py` whether changed paths require a path-gated context.

    Fail-safe: an unreadable classifier or an unknown predicate reports True (the job would have
    been needed), so a skip is never justified by a predicate that could not answer.
    """
    try:
        spec = importlib.util.spec_from_file_location("acceptance_classify_paths", CLASSIFY_PATHS)
        if spec is None or spec.loader is None:
            return True
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        return bool(module.needed(predicate, paths))
    except (ImportError, OSError, ValueError, AttributeError):
        return True


def service_matrix_selected(paths: list[str]) -> bool | None:
    """Ask `scripts/ci/service-images-affected.py` whether `paths` select any service image row.

    The same classifier the workflow's `classify` job runs on a push to produce
    `service_matrix`. None when the classifier cannot be loaded or raises (never justify a skip
    on evidence the classifier could not evaluate).
    """
    try:
        spec = importlib.util.spec_from_file_location(
            "acceptance_service_images_affected", SERVICE_IMAGES_AFFECTED
        )
        if spec is None or spec.loader is None:
            return None
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        return bool(module.select_bins(paths))
    except (ImportError, OSError, ValueError, AttributeError):
        return None


def commit_changed_paths(repo: str, sha: str) -> list[str] | None:
    """The changed paths of `sha`, or None when they cannot be read completely.

    Prefers the local object database (the workflow checks out the commit and its parent); falls
    back to GitHub's commit endpoint. An API error, an absent/empty response or a full 300-file
    page (the endpoint's truncation limit) is unreadable evidence — the caller refuses to justify
    a skip on path grounds rather than treating a truncated list as complete.
    """
    try:
        parent = run(["git", "rev-parse", "--verify", "--quiet", f"{sha}^"])
        if parent.returncode == 0 and parent.stdout.strip():
            base = parent.stdout.strip()
            diff = run(["git", "diff", "--name-only", base, sha])
            if diff.returncode == 0:
                return [line for line in diff.stdout.splitlines() if line] or []
    except (OSError, subprocess.SubprocessError):
        pass
    try:
        data = gh_json(f"repos/{repo}/commits/{sha}")
    except (RuntimeError, json.JSONDecodeError):
        return None
    files = data.get("files") if isinstance(data, dict) else None
    if not isinstance(files, list) or not files or len(files) >= 300:
        return None
    paths: list[str] = []
    for item in files:
        if not isinstance(item, dict) or not isinstance(item.get("filename"), str):
            return None
        paths.append(item["filename"])
        previous = item.get("previous_filename")
        if isinstance(previous, str) and previous:
            paths.append(previous)
    return paths


def check_run_event(run: dict, repo: str, cache: dict[str, str | None]) -> str | None:
    """The workflow event (push, merge_group, pull_request, ...) that produced a check run.

    A check-run payload carries the check-suite id, not the event; its `details_url` names the
    Actions run. Unreadable or absent evidence returns None (a declared event skip is never
    granted without proof).
    """
    url = str(run.get("details_url") or run.get("html_url") or "")
    match = _CHECK_RUN_RUN_ID.search(url)
    if not match:
        return run.get("event") if isinstance(run.get("event"), str) else None
    run_id = match.group(1)
    if run_id not in cache:
        try:
            data = gh_json(f"repos/{repo}/actions/runs/{run_id}")
            cache[run_id] = str(data.get("event") or "") or None if isinstance(data, dict) else None
        except (RuntimeError, json.JSONDecodeError):
            cache[run_id] = None
    return cache[run_id]


def context_conclusions(row: dict) -> set[str]:
    """The conclusions this context may legitimately carry on the commit under test.

    One value by default. A row may declare a set instead, for a context whose conclusion is
    correct in more than one spelling: `dco` is pull_request-only, so the same repository
    shows `skipped` on a main push and `success` on a PR sha. A failure is never in a set.
    """
    declared = row.get("conclusions")
    if declared is None:
        return {str(row.get("conclusion", "success"))}
    return {str(value) for value in declared}


def latest_check_run(runs: list[dict]) -> dict | None:
    """The latest run of one context, or None when the context has no run at all.

    A sha can carry the same context more than once: a merge-queue run and a push run both land
    on one commit. The latest attempt (by `started_at`, then `completed_at`, then id) decides;
    the earlier ones are history, never an alternative result.
    """
    if not runs:
        return None
    return max(
        runs,
        key=lambda run: (
            str(run.get("started_at") or run.get("completed_at") or ""),
            str(run.get("completed_at") or ""),
            int(run.get("id") or 0),
        ),
    )


def skip_justification(
    row: dict,
    latest: dict,
    found: list[dict],
    changed_paths: list[str] | None = None,
    _seen: set[int] | None = None,
) -> str | None:
    """Why a `skipped` latest run is intentional, or None when the skip is not justified.

    A skip is only accepted on positive evidence, never because it is merely `skipped`:

      * an earlier completed run of the same context on this exact commit succeeded (e.g. the
        merge-queue run proved it and a later merge-proven push skipped it);
      * the run's own workflow event is one the manifest declares in `skip_events` (e.g.
        `service-image` is excluded from `merge_group` by design);
      * the manifest's `path_predicate` (the same scripts/ci/classify_paths.py predicate the
        workflow's `classify` job calls) says no input changed on this commit. That is only a
        proof on a path-gated event (`pull_request`, `merge_group`, or a merge-proven `push`);
        `None`, unknown events and `workflow_dispatch` are refused. On a `push`, the proof must
        be a completed `merge_group` run on the same sha that itself succeeded or was justified
        — a failed, cancelled, pending or absent merge-queue run never justifies the skip;
      * the manifest's `push_matrix_predicate` (the same `scripts/ci/service-images-affected.py`
        classifier the workflow's `classify` job runs on a `push`) says the commit's changed
        paths select a non-empty service matrix, so `publish-service-images` builds the images
        that `service-image` is skipped for by design (#2938). Only a `push` qualifies; an empty
        matrix or unreadable changed paths keep the skip red because the job should have run.
    """
    seen = set() if _seen is None else _seen
    name = row["name"]
    for earlier in found:
        if earlier is latest:
            continue
        if earlier.get("status") == "completed" and earlier.get("conclusion") == "success":
            return f"{name!r} is skipped; an earlier run on this commit succeeded"
    event = latest.get("event")
    declared_events = row.get("skip_events") or []
    if isinstance(event, str) and event in declared_events:
        return f"{name!r} is skipped on {event} by design"
    predicate = row.get("path_predicate")
    if predicate:
        if changed_paths is None or event not in ("pull_request", "merge_group", "push"):
            return None
        if not changed_paths_needed(str(predicate), changed_paths):
            if event == "push":
                proof = None
                for earlier in found:
                    if earlier is latest or earlier.get("event") != "merge_group":
                        continue
                    if earlier.get("status") != "completed":
                        continue
                    conclusion = earlier.get("conclusion")
                    if conclusion == "success":
                        proof = earlier
                        break
                    if conclusion == "skipped":
                        key = id(earlier)
                        if key in seen:
                            continue
                        seen.add(key)
                        if skip_justification(
                            row, earlier, found, changed_paths, seen
                        ) is not None:
                            proof = earlier
                            break
                if proof is None:
                    return None
            return f"{name!r} is skipped: no {predicate} inputs changed on this commit"
    matrix_predicate = row.get("push_matrix_predicate")
    if matrix_predicate:
        if matrix_predicate != "service-image" or event != "push" or changed_paths is None:
            return None
        if service_matrix_selected(changed_paths) is True:
            return (
                f"{name!r} is skipped on push by design: "
                f"{matrix_predicate} matrix is non-empty"
            )
    return None


def context_verdict(
    row: dict,
    found: list[dict],
    *,
    changed_paths: list[str] | None = None,
) -> tuple[bool, str]:
    """Judge one context from its runs: the latest run decides, pending is never a pass.

    "Any success wins" was the false green measured 2026-12-10 on `75fd451e`: the merge-queue
    run's `checks`, `image` and `design-pack` successes masked the later push run's failures on
    the same sha. An absent context is red; a run that has not completed is pending and red.
    A `skipped` latest run passes only when `skip_justification` proves the skip intentional
    (or the manifest's declared `conclusions` explicitly includes `skipped`); a skip that should
    have run, a failure and a missing context are all red.
    """
    name = row["name"]
    expected = context_conclusions(row)
    expected_display = next(iter(expected)) if len(expected) == 1 else sorted(expected)
    latest = latest_check_run(found)
    if latest is None:
        return False, f"{name!r} has no check run"
    conclusion = latest.get("conclusion")
    if latest.get("status") != "completed" or conclusion is None:
        return False, f"{name!r} is {latest.get('status') or 'pending'}, not completed"
    if conclusion not in expected:
        if conclusion == "skipped":
            justification = skip_justification(row, latest, found, changed_paths)
            if justification is not None:
                return True, justification
        return False, (
            f"{name!r} concluded {conclusion!r}, expected {expected_display!r} "
            f"(latest of {len(found)} run(s))"
        )
    return True, f"{name!r} is {conclusion}"


def check_contexts(manifest: dict, repo: str, sha: str) -> bool:
    """Every manifest context's latest run passes; the authority names nothing omitted."""
    passed = True
    try:
        checks = commit_check_runs(repo, sha)
        authority = required_contexts(repo, manifest["meta"].get("main_branch", "main"))
    except (RuntimeError, json.JSONDecodeError) as error:
        fail(f"contexts: {error}")
        return False
    changed_paths: list[str] | None = None
    if any(
        row.get("path_predicate") or row.get("push_matrix_predicate")
        for row in manifest["contexts"]
    ):
        changed_paths = commit_changed_paths(repo, sha)
    by_name: dict[str, list[dict]] = {}
    for check in checks:
        by_name.setdefault(check.get("name") or "", []).append(check)
    event_cache: dict[str, str | None] = {}
    declared = {row["name"] for row in manifest["contexts"]}
    for row in manifest["contexts"]:
        found = by_name.get(row["name"]) or []
        if (
            row.get("skip_events")
            or row.get("path_predicate")
            or row.get("push_matrix_predicate")
        ):
            for run in found:
                if "event" not in run:
                    run["event"] = check_run_event(run, repo, event_cache)
        ok_run, verdict = context_verdict(row, found, changed_paths=changed_paths)
        if ok_run:
            ok(f"contexts: {verdict}")
        else:
            fail(f"contexts: {verdict} on {sha[:12]}")
            passed = False
    omitted = sorted(authority - declared)
    if omitted:
        fail(f"contexts: the repository requires {omitted} but the manifest does not declare them")
        passed = False
    elif authority:
        ok(f"contexts: the manifest covers all {len(authority)} required contexts")
    else:
        fail("contexts: the required-check authority is empty — the reconciliation would prove nothing")
        passed = False
    return passed


def fetch_status(url: str, timeout: int = 30) -> tuple[int, str]:
    request = urllib.request.Request(url, method="GET", headers={"User-Agent": "conveyor-acceptance/1"})
    try:
        with urllib.request.urlopen(request, timeout=timeout) as response:
            return response.status, response.read(2048).decode("utf-8", "replace")
    except urllib.error.HTTPError as error:
        return error.code, error.read(2048).decode("utf-8", "replace")
    except urllib.error.URLError as error:
        return 0, str(error.reason)


PROBE_ATTEMPTS = 3
PROBE_BACKOFF_SECONDS = 2


def check_probes(
    manifest: dict,
    base_url: str,
    fetch: Callable[[str], tuple[int, str]] = fetch_status,
    attempts: int = PROBE_ATTEMPTS,
    pause: Callable[[float], None] = time.sleep,
) -> bool:
    """Every probe answers an allowed status; a transient no-response/5xx is retried.

    A rolling deploy answers 503 from every surface for a minute or two; retrying briefly keeps
    that from reddening the release acceptance (measured 2026-12-08, run 47955155671). A
    persistent failure still fails with the last status, and a non-retryable status (e.g. 404)
    fails at once.
    """
    passed = True
    for row in manifest["probes"]:
        path = row["path"]
        expected = int(row["status"])
        allowed = {int(value) for value in row.get("allow", [])} | {expected}
        url = base_url.rstrip("/") + path
        status, body = 0, ""
        for attempt in range(1, attempts + 1):
            status, body = fetch(url)
            if status in allowed:
                break
            transient = status == 0 or status >= 500
            if not transient or attempt == attempts:
                break
            pause(PROBE_BACKOFF_SECONDS * attempt)
        if status in allowed:
            ok(f"probes: {path} -> {status}")
            continue
        passed = False
        if status in (0, 404, 422) or status >= 500:
            fail(f"probes: {path} is not reachable ({status or 'no response'}): {body.strip()[:120]}")
        else:
            fail(f"probes: {path} -> {status}, expected {sorted(allowed)}")
    return passed


def playwright_report(output: str) -> dict | None:
    """The Playwright JSON reporter's report, or None when the output carries none."""
    start = output.rfind('\n{')
    candidate = output[start + 1 :] if start >= 0 else output
    try:
        report = json.loads(candidate)
    except json.JSONDecodeError:
        return None
    return report if isinstance(report, dict) else None


def playwright_specs(output: str) -> list[dict] | None:
    """Every spec in a Playwright report, with whether a passing test proves it.

    Walks nested suites the way `scripts/build-walk-coverage.py`'s `load_report` does. A spec is
    proven only by a test whose outcome is `expected`/`flaky` and which carries a result with
    status `passed`: a skipped spec is present and unproven, and a count is not a pass (#2073).
    """
    report = playwright_report(output)
    if report is None:
        return None
    specs: list[dict] = []

    def walk(suite: dict) -> None:
        for spec in suite.get("specs", []) or []:
            proven = any(
                test.get("status") in {"expected", "flaky"}
                and any((result or {}).get("status") == "passed" for result in test.get("results", []) or [])
                for test in spec.get("tests", []) or []
            )
            specs.append({"title": str(spec.get("title") or ""), "ok": bool(spec.get("ok")), "proven": proven})
        for child in suite.get("suites", []) or []:
            walk(child)

    for suite in report.get("suites", []) or []:
        walk(suite)
    return specs


def missing_required_tests(output: str, required: list[str]) -> list[str] | None:
    """The declared scenario ids no passing spec proves, or None when the report is unreadable."""
    specs = playwright_specs(output)
    if specs is None:
        return None
    missing: list[str] = []
    for needle in required:
        # The id must not be a prefix of a longer one: `@verify=D1.agent.1` is not proved by
        # `@verify=D1.agent.10` (measured by a validator on #2073, 2026-12-10).
        pattern = re.compile(re.escape(needle) + r"(?!\d)")
        matched = [spec for spec in specs if pattern.search(spec["title"])]
        if not any(spec["ok"] and spec["proven"] for spec in matched):
            missing.append(needle)
    return missing


def selected_tests(rule: str, output: str) -> int | None:
    """How many tests the runner actually selected, or None when the output is unparseable."""
    if rule == "nextest":
        match = re.search(r"([0-9]+) tests? run", output)
        return int(match.group(1)) if match else None
    if rule == "libtest":
        counts = [int(value) for value in re.findall(r"running ([0-9]+) tests?", output)]
        return sum(counts) if counts else 0
    if rule == "playwright":
        report = playwright_report(output)
        if report is None:
            return None
        stats = report.get("stats") or {}
        return int(stats.get("expected") or 0) + int(stats.get("unexpected") or 0)
    return None


def check_commands(manifest: dict) -> bool:
    passed = True
    for row in manifest.get("commands", []):
        name, command = row["name"], row["run"]
        rule = row.get("zero_selected", "libtest")
        if rule == "nextest" and "--no-tests=fail" not in command:
            fail(f"commands: {name!r} is a nextest command without --no-tests=fail")
            passed = False
            continue
        result = run(["bash", "-lc", command], timeout=int(row.get("timeout_seconds", 3600)))
        output = (result.stdout or "") + (result.stderr or "")
        if result.returncode != 0:
            tail = "\n".join(output.strip().splitlines()[-8:])
            fail(f"commands: {name!r} exited {result.returncode}:\n{tail}")
            passed = False
            continue
        selected = selected_tests(rule, output)
        minimum = int(row.get("min_tests", 1))
        if selected is None:
            fail(f"commands: {name!r} selected an unreadable test count ({rule})")
            passed = False
        elif selected < minimum:
            fail(f"commands: {name!r} selected {selected} tests, below the declared minimum {minimum}")
            passed = False
        else:
            ok(f"commands: {name!r} selected {selected} tests (>= {minimum})")
        required = [str(needle) for needle in row.get("require_tests", []) or []]
        if not required:
            continue
        if rule != "playwright":
            fail(f"commands: {name!r} declares require_tests but its runner is {rule!r}; only playwright binds a scenario id")
            passed = False
            continue
        missing = missing_required_tests(output, required)
        if missing is None:
            fail(f"commands: {name!r} declares {len(required)} required scenario(s) but its Playwright report is unreadable")
            passed = False
        elif missing:
            fail(
                f"commands: {name!r} did not prove {len(missing)} required scenario(s): "
                + ", ".join(missing)
            )
            passed = False
        else:
            ok(f"commands: {name!r} proved all {len(required)} required scenarios")
    return passed


def self_test() -> int:
    """Each refusal is proved against synthetic input; a harness that cannot refuse is a pass."""
    failures = 0
    total = 0

    def expect(condition: bool, label: str) -> None:
        nonlocal failures, total
        total += 1
        if condition:
            print(f"acceptance self-test: ok — {label}")
        else:
            print(f"acceptance self-test: FAIL — {label}", file=sys.stderr)
            failures += 1

    expect(selected_tests("libtest", "running 0 tests\n") == 0, "libtest zero-selected is zero")
    expect(selected_tests("libtest", "running 3 tests\nrunning 4 tests\n") == 7, "libtest sums the binaries")
    expect(selected_tests("nextest", "Summary [ 1.2s] 0 tests run: 0 passed") == 0, "nextest zero is zero")
    expect(selected_tests("nextest", "Summary [ 1.2s] 3128 tests run: 3128 passed") == 3128, "nextest reads its summary")
    expect(
        selected_tests("playwright", 'noise\n{"stats": {"expected": 0, "unexpected": 0}}') == 0,
        "playwright zero is zero",
    )
    expect(
        selected_tests("playwright", '{"stats": {"expected": 4, "unexpected": 1}}') == 5,
        "playwright counts expected plus unexpected",
    )
    expect(selected_tests("libtest", "no summary at all") == 0, "unparseable libtest is zero, never a pass")
    expect(selected_tests("playwright", "not json") is None, "unparseable playwright is unknown")

    def report(*specs: dict) -> str:
        """A Playwright report whose first suite nests the given `specs` a level deeper."""
        return "\n" + json.dumps({"stats": {"expected": 1, "unexpected": 0},
                                  "suites": [{"suites": [{"specs": list(specs)}]}]})

    def spec(title: str, *, ok: bool = True, status: str = "expected",
             results: list[dict] | None = None) -> dict:
        return {"title": title, "ok": ok,
                "tests": [{"status": status, "results": results if results is not None
                           else [{"status": "passed"}]}]}

    expect(
        missing_required_tests(report(spec("@verify=D1.memory.1 a remembered fact is recalled")),
                               ["@verify=D1.memory.1"]) == [],
        "a nested suite's passing spec proves its declared scenario id",
    )
    expect(
        missing_required_tests(report(spec("@verify=D1.memory.1 a remembered fact is recalled")),
                               ["@verify=D1.procedure.1"]) == ["@verify=D1.procedure.1"],
        "a declared id with no spec is refused, never silently counted",
    )
    expect(
        missing_required_tests(report(spec("@verify=D1.agent.10 ten agents are listed")),
                               ["@verify=D1.agent.1"]) == ["@verify=D1.agent.1"],
        "a longer id does not prove the shorter id it starts with",
    )
    expect(
        missing_required_tests(report(spec("@verify=D1.process.1 a process is authored", ok=False,
                                           status="unexpected", results=[{"status": "failed"}])),
                               ["@verify=D1.process.1"]) == ["@verify=D1.process.1"],
        "a failed spec does not prove its id",
    )
    expect(
        missing_required_tests(report(spec("@verify=D1.department.1 the organisation writes",
                                           status="skipped", results=[])),
                               ["@verify=D1.department.1"]) == ["@verify=D1.department.1"],
        "a skipped spec does not prove its id",
    )
    expect(
        missing_required_tests("not json", ["@verify=D1.memory.1"]) is None,
        "an unreadable report proves no id",
    )
    expect(context_conclusions({"name": "checks"}) == {"success"}, "a context defaults to success")
    expect(
        context_conclusions({"name": "dco", "conclusions": ["success", "skipped"]}) == {"success", "skipped"},
        "a context may declare the conclusions that are correct by ref",
    )
    expect(
        "failure" not in context_conclusions({"name": "dco", "conclusions": ["success", "skipped"]}),
        "a declared conclusion set still refuses a failure",
    )
    queue_then_push = [
        {"name": "checks", "status": "completed", "conclusion": "success", "id": 101,
         "started_at": "2026-12-10T19:20:00Z", "completed_at": "2026-12-10T19:21:00Z"},
        {"name": "checks", "status": "completed", "conclusion": "failure", "id": 202,
         "started_at": "2026-12-10T21:50:00Z", "completed_at": "2026-12-10T21:52:00Z"},
    ]
    expect(
        not context_verdict({"name": "checks"}, queue_then_push)[0],
        "a duplicate context is judged on its latest run: an earlier success cannot mask a later failure",
    )
    expect(
        not context_verdict({"name": "checks"}, list(reversed(queue_then_push)))[0],
        "the latest run is chosen by its timestamps, not by the order the API returned",
    )
    rerun_after_red = [
        {"name": "checks", "status": "completed", "conclusion": "failure", "id": 101,
         "started_at": "2026-12-10T19:20:00Z", "completed_at": "2026-12-10T19:21:00Z"},
        {"name": "checks", "status": "completed", "conclusion": "success", "id": 202,
         "started_at": "2026-12-10T21:50:00Z", "completed_at": "2026-12-10T21:52:00Z"},
    ]
    expect(
        context_verdict({"name": "checks"}, rerun_after_red)[0],
        "a later re-run success replaces the earlier failure",
    )
    expect(
        not context_verdict({"name": "checks"},
                            [{"name": "checks", "status": "in_progress", "conclusion": None,
                              "started_at": "2026-12-10T21:50:00Z", "completed_at": None}])[0],
        "an unfinished latest run is pending, never a pass",
    )
    expect(
        not context_verdict({"name": "checks"}, [])[0],
        "an absent context has no run and is red",
    )
    expect(
        context_verdict({"name": "dco", "conclusions": ["success", "skipped"]},
                        [{"name": "dco", "status": "completed", "conclusion": "success",
                          "started_at": "2026-12-10T19:26:00Z"},
                         {"name": "dco", "status": "completed", "conclusion": "skipped",
                          "started_at": "2026-12-10T20:39:00Z"}])[0],
        "a declared conclusion set is judged on the latest run only",
    )
    design_row = {"name": "design-pack", "path_predicate": "design"}
    merge_group_skip = {
        "name": "design-pack", "status": "completed", "conclusion": "skipped",
        "event": "merge_group", "id": 301, "started_at": "2026-12-16T16:50:33Z",
    }
    expect(
        context_verdict(design_row, [merge_group_skip], changed_paths=["src/main.rs"])[0],
        "an intentional path-filter skip is accepted when no design input changed",
    )
    expect(
        not context_verdict(design_row, [merge_group_skip],
                            changed_paths=["docs/design/docs/a.html"])[0],
        "a skipped path-gated context is red when its inputs changed and it should have run",
    )
    expect(
        context_verdict(design_row, [merge_group_skip],
                        changed_paths=None)[0] is False,
        "a skipped path-gated context is red when the changed paths cannot be read",
    )
    proven_push = [
        merge_group_skip,
        {"name": "design-pack", "status": "completed", "conclusion": "skipped",
         "event": "push", "id": 302, "started_at": "2026-12-16T17:23:21Z"},
    ]
    expect(
        context_verdict(design_row, proven_push, changed_paths=["src/main.rs"])[0],
        "a merge-proven push skip is accepted when the merge-queue run exists on the same commit",
    )
    earlier_success = [
        {**merge_group_skip, "conclusion": "success", "id": 300},
        proven_push[1],
    ]
    expect(
        context_verdict(design_row, earlier_success, changed_paths=["docs/design/docs/a.html"])[0],
        "a later skip is accepted when an earlier run on the same commit succeeded",
    )
    direct_push_skip = [
        {"name": "design-pack", "status": "completed", "conclusion": "skipped",
         "event": "push", "id": 302, "started_at": "2026-12-16T17:23:21Z"},
    ]
    expect(
        not context_verdict(design_row, direct_push_skip, changed_paths=["src/main.rs"])[0],
        "a main push skip with no merge-queue proof is red even when no design input changed",
    )
    unreadable_event_skip = [{**merge_group_skip, "event": None}]
    expect(
        not context_verdict(design_row, unreadable_event_skip,
                            changed_paths=["src/main.rs"])[0],
        "a path-gated skip is red when the workflow event is unreadable",
    )
    expect(
        not context_verdict(design_row, [{**merge_group_skip, "event": "workflow_dispatch"}],
                            changed_paths=["src/main.rs"])[0],
        "a path-gated skip is red on workflow_dispatch",
    )
    failed_mg_push = [
        {**merge_group_skip, "conclusion": "failure", "id": 303},
        proven_push[1],
    ]
    expect(
        not context_verdict(design_row, failed_mg_push, changed_paths=["src/main.rs"])[0],
        "a failed merge-queue run never justifies a push skip",
    )
    pending_mg_push = [
        {**merge_group_skip, "status": "in_progress", "conclusion": None, "id": 304},
        proven_push[1],
    ]
    expect(
        not context_verdict(design_row, pending_mg_push, changed_paths=["src/main.rs"])[0],
        "a pending merge-queue run never justifies a push skip",
    )
    service_row = {
        "name": "service-image",
        "skip_events": ["merge_group"],
        "push_matrix_predicate": "service-image",
    }
    service_skip = {
        "name": "service-image", "status": "completed", "conclusion": "skipped",
        "event": "merge_group", "id": 401, "started_at": "2026-12-16T16:50:33Z",
    }
    expect(
        context_verdict(service_row, [service_skip])[0],
        "an event-level designed skip is accepted on its declared event",
    )
    expect(
        not context_verdict(service_row, [{**service_skip, "event": "push"}])[0],
        "an event-level designed skip is red on an event where the context should have run",
    )
    expect(
        not context_verdict(service_row, [])[0],
        "a missing context is still red when skip rules are declared",
    )
    push_service_skip = {
        "name": "service-image", "status": "completed", "conclusion": "skipped",
        "event": "push", "id": 402, "started_at": "2026-12-17T06:20:00Z",
    }
    expect(
        context_verdict(service_row, [push_service_skip],
                        changed_paths=["apps/media/src/browser/produce.rs"])[0],
        "a service-image push skip is accepted when the changed paths select a service matrix",
    )
    expect(
        not context_verdict(service_row, [push_service_skip],
                            changed_paths=["docs/plans/00-INDEX.md"])[0],
        "a service-image push skip is red when the changed paths select no service images",
    )
    expect(
        not context_verdict(service_row, [push_service_skip], changed_paths=None)[0],
        "a service-image push skip is red when the changed paths cannot be read",
    )
    expect(
        not context_verdict(service_row, [{**push_service_skip, "event": "workflow_dispatch"}],
                            changed_paths=["apps/licenses/src/main.rs"])[0],
        "a service-image skip on workflow_dispatch is red even with a service matrix",
    )
    expect(
        not context_verdict(service_row, [{**push_service_skip, "conclusion": "failure"}],
                            changed_paths=["apps/licenses/src/main.rs"])[0],
        "a service-image failure is red even with a service matrix",
    )
    expect(
        context_verdict(
            service_row,
            [{**push_service_skip, "conclusion": "success", "id": 400,
              "started_at": "2026-12-17T05:00:00Z"}, push_service_skip],
            changed_paths=["docs/plans/00-INDEX.md"],
        )[0],
        "a service-image push skip is accepted after an earlier success on the same commit",
    )
    expect(
        service_matrix_selected(["apps/licenses/src/main.rs"])
        and not service_matrix_selected(["docs/plans/00-INDEX.md"]),
        "the push skip matrix predicate follows the workflow service-images classifier",
    )
    expect(
        changed_paths_needed("design", ["docs/design/docs/a.html"])
        and not changed_paths_needed("design", ["src/main.rs"]),
        "the skip path predicate follows the workflow classify predicate",
    )

    def paged(pages: dict) -> object:
        def fetch(page: int) -> dict:
            if page in pages:
                return pages[page]
            return {"total_count": None, "check_runs": []}
        return fetch

    first_page = {"total_count": 101, "check_runs": [{"name": f"noise-{i}"} for i in range(100)]}
    second_page = {"total_count": 101, "check_runs": [{"name": "web-gate"}]}
    runs = paginate_check_runs(paged({1: first_page, 2: second_page}))
    expect(
        len(runs) == 101 and any(check.get("name") == "web-gate" for check in runs),
        "a check run beyond the first page is read, never reported missing",
    )
    expect(
        len(paginate_check_runs(paged({1: {"total_count": 3,
                                           "check_runs": [{"name": "a"}, {"name": "b"},
                                                          {"name": "c"}]}}))) == 3,
        "a short page ends the read",
    )

    probe_manifest = {"probes": [{"path": "/health", "status": 200}]}

    def probe_fetcher(responses: list[tuple[int, str]]):
        remaining = list(responses)
        calls: list[str] = []

        def fetch(url: str) -> tuple[int, str]:
            calls.append(url)
            return remaining.pop(0) if remaining else (0, "")

        return fetch, calls

    fetch_recovering, _calls = probe_fetcher([(503, "no healthy upstream"), (200, "ok")])
    expect(
        check_probes(probe_manifest, "https://example.test", fetch=fetch_recovering,
                     pause=lambda _seconds: None),
        "a transient 503 that recovers is reachable",
    )
    fetch_persistent, persistent_calls = probe_fetcher([(503, "no healthy upstream")] * 3)
    expect(
        not check_probes(probe_manifest, "https://example.test", fetch=fetch_persistent,
                         pause=lambda _seconds: None)
        and len(persistent_calls) == 3,
        "a persistent 503 is still refused",
    )
    fetch_gone, gone_calls = probe_fetcher([(404, "gone")])
    refused_once = not check_probes(probe_manifest, "https://example.test", fetch=fetch_gone,
                                    pause=lambda _seconds: None)
    expect(refused_once and len(gone_calls) == 1, "a 404 is refused without a retry")
    print(f"acceptance self-test: {total - failures}/{total} refusals and readings")
    return 0 if failures == 0 else 1


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--manifest", type=Path, default=DEFAULT_MANIFEST)
    parser.add_argument("--sha", default="")
    parser.add_argument("--repo", default="")
    parser.add_argument("--base-url", default="")
    parser.add_argument("--branch", default="")
    parser.add_argument("--skip-contexts", action="store_true")
    parser.add_argument("--skip-probes", action="store_true")
    parser.add_argument("--skip-commands", action="store_true")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()

    if args.self_test:
        return self_test()

    manifest = load_manifest(args.manifest)
    meta = manifest.get("meta", {})
    repo = args.repo or meta.get("repo") or "nonagenticai/conveyor"
    base_url = args.base_url or meta.get("base_url") or "https://conveyor.nonagentic.ai"
    branch = args.branch or meta.get("main_branch") or "main"
    sha = args.sha
    if not sha:
        sha = run(["git", "rev-parse", "HEAD"]).stdout.strip()
    if not sha:
        raise SystemExit("acceptance: no --sha and no git HEAD")

    print(f"acceptance: {repo}@{sha[:12]} against {base_url} (branch {branch})")
    passed = True
    parts = []
    if not args.skip_contexts:
        passed &= check_contexts(manifest, repo, sha)
        parts.append("contexts")
    if not args.skip_probes:
        passed &= check_probes(manifest, base_url)
        parts.append("probes")
    if not args.skip_commands:
        passed &= check_commands(manifest)
        parts.append("commands")
    if not passed:
        print("acceptance: NOT REACHABLE — at least one part refused", file=sys.stderr)
        return 1
    print(f"acceptance: PASS — {', '.join(parts) or 'nothing'} all proved")
    return 0


if __name__ == "__main__":
    sys.exit(main())
