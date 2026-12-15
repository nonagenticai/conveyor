#!/usr/bin/env python3
"""The native acceptance harness (S14 P3.1).

One checked-in manifest (`acceptance/native.toml`) and one command that refuses to call a
release reachable on partial evidence:

  * **contexts** — every required CI context's LATEST check run on the commit under test must
    conclude a declared `conclusion` (defaulting to `success`), or one of the row's
    `conclusions` where the same context legitimately differs by ref (`dco` is
    pull_request-only: `success` on a PR sha, `skipped` on a main push); an absent or
    unfinished run is red, never a pass, and an earlier success never masks a later failure;
    the repository's own required-check authority (ruleset, else branch protection) must not
    name a context the manifest omits;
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


def context_verdict(row: dict, found: list[dict]) -> tuple[bool, str]:
    """Judge one context from its runs alone: the latest run decides, and pending is never a pass.

    "Any success wins" was the false green measured 2026-12-10 on `75fd451e`: the merge-queue
    run's `checks`, `image` and `design-pack` successes masked the later push run's failures on
    the same sha. An absent context is red; a run that has not completed is pending and red.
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
    by_name: dict[str, list[dict]] = {}
    for check in checks:
        by_name.setdefault(check.get("name") or "", []).append(check)
    declared = {row["name"] for row in manifest["contexts"]}
    for row in manifest["contexts"]:
        ok_run, verdict = context_verdict(row, by_name.get(row["name"]) or [])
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
