#!/usr/bin/env python3
"""The post-merge acceptance producer — close a deferred DoD row at main's sha (#2539 P4).

A `produced:`/`live:` scenario, or a `test:web` row deferred to its gate, is deferred at the PR
to `acceptance-blocked-by #N`; after the merge, the named acceptance gate runs and this producer
writes the `unit-verification/v1` row with `producer: acceptance` at main's sha. A row is
marked `passed: true` only when the gate actually ran — a merged closing PR with a recorded
successful acceptance result — never because the issue merely closed. A closed gate without that
evidence leaves the row deferred and names it as stale in the machine-readable board report, the
uploaded artifact and the job summary: a deferral is never permanent.

The scheduled acceptance job runs once a day against main's tip; this producer processes every
merged unit in a bounded lookback window (default 48 h, or an explicit `--since-sha`/`--since`),
never only the units merged at the tip commit, so a unit merged earlier in the day is not missed.

    acceptance_producer.py --self-test
    acceptance_producer.py --repo nonagenticai/conveyor --sha SHA --out DIR \
        [--lookback-hours 48 | --since-sha SHA | --since ISO]

Pure helpers (`produce`, `stale_deferrals`, `gate_ran`, `pulls_merged_since`,
`units_from_pulls`) read plain values so the fixture matrix runs offline.
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import os
import pathlib
import re
import subprocess
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import issue_contract as contract  # noqa: E402

SCHEMA = "unit-verification/v1"
PRODUCER = "acceptance"
REPORT_SCHEMA = "acceptance-producer-report/v1"
CLOSES_RE = re.compile(r"\b(?:close[sd]?|fix(?:e[sd])?|resolve[sd]?)\s*:?\s*#(\d+)", re.I)
DEFAULT_LOOKBACK_HOURS = 48
MAX_PULL_PAGES = 10


def produced_ids(issue_body: str) -> list[str]:
    """The unit's scenarios that close through the acceptance gate.

    `produced` (`live:`/`produced:`) scenarios always; `test:web` scenarios only when the unit
    declares `acceptance-blocked-by`, because an undeclared web deferral is refused at the PR
    and has no gate to close it (#2539).
    """
    commands = contract.scenario_verify_commands(issue_body)
    blocker = contract.acceptance_blocker(issue_body)
    ids: list[str] = []
    for verify_id in contract.scenario_verify_ids(issue_body):
        route = contract.verify_route(commands.get(verify_id, ""))[0]
        if route == "produced" or (route == "test:web" and blocker is not None):
            ids.append(verify_id)
    return ids


def _observe(observation) -> dict:
    """Normalise a gate observation from the live lookup or an offline fixture."""
    if isinstance(observation, dict):
        return observation
    if isinstance(observation, str):
        return {"state": observation}
    return {"state": "unknown"}


def gate_ran(blocker: int, observation) -> tuple[bool, str]:
    """Whether the named acceptance gate actually ran, from recorded evidence.

    Issue closure alone is not evidence: the gate ran only when the issue is closed, a merged
    closing PR is recorded with its merge commit, and a successful acceptance check/result is
    recorded at that merge (or a later main run). Returns (ran, detail).
    """
    obs = _observe(observation)
    state = str(obs.get("state") or "unknown").lower()
    if state != "closed":
        return False, f"the acceptance gate #{blocker} is {state}, not closed"
    merged_pr = obs.get("merged_pr")
    merge_sha = str(obs.get("merge_sha") or "")
    conclusion = str(obs.get("acceptance_conclusion") or "").lower()
    if not merged_pr:
        return False, (
            f"the acceptance gate #{blocker} is closed with no merged closing PR — "
            "closure alone is not evidence the gate ran"
        )
    if not merge_sha or conclusion != "success":
        where = merge_sha or "its merge"
        return False, (
            f"the acceptance gate #{blocker} closed in PR #{merged_pr} but no successful "
            f"acceptance check/result is recorded at {where}"
        )
    run = obs.get("acceptance_run")
    detail = (
        f"the acceptance gate #{blocker} ran: PR #{merged_pr} merged at {merge_sha} with "
        f"acceptance {conclusion}" + (f" ({run})" if run else "")
    )
    return True, detail


def produce(units: list[dict], head_sha: str, gate_observation) -> list[dict]:
    """One `unit-verification/v1` record per unit with a produced/test:web-gated scenario.

    `units` carry `{"number": int, "body": str}`. `gate_observation(number)` returns either a
    state string ("open", "closed", "unknown") or a dict with `state`, `merged_pr`, `merge_sha`
    and `acceptance_conclusion`. A row passes only when `gate_ran` is true; a closed issue
    without recorded evidence keeps the row deferred. The record's `producer` is `acceptance`.
    """
    records: list[dict] = []
    for unit in units:
        body = unit.get("body") or ""
        ids = produced_ids(body)
        if not ids:
            continue
        commands = contract.scenario_verify_commands(body)
        blocker = contract.acceptance_blocker(body)
        observation = _observe(gate_observation(blocker)) if blocker is not None else {"state": "missing"}
        state = str(observation.get("state") or "unknown").lower()
        if blocker is not None:
            ran, ran_detail = gate_ran(blocker, observation)
        else:
            ran, ran_detail = False, "no acceptance-blocked-by recorded"
        rows: list[dict] = []
        for verify_id in ids:
            route = contract.verify_route(commands.get(verify_id, ""))[0] or "produced"
            if blocker is not None and ran:
                detail = f"{ran_detail}; closed at {head_sha}"
                rows.append(
                    {
                        "id": verify_id,
                        "kind": PRODUCER,
                        "route": route,
                        "passed": True,
                        "deferred": False,
                        "detail": detail,
                        "evidence": detail,
                        "gate": blocker,
                        "gate_state": state,
                    }
                )
            else:
                if blocker is not None:
                    detail = (
                        f"deferred to the acceptance gate (acceptance-blocked-by #{blocker} "
                        f"{state}: {ran_detail})"
                    )
                else:
                    detail = "deferred to the acceptance gate (no acceptance-blocked-by recorded)"
                rows.append(
                    {
                        "id": verify_id,
                        "kind": PRODUCER,
                        "route": route,
                        "passed": False,
                        "deferred": True,
                        "detail": detail,
                        "evidence": detail,
                        "gate": blocker,
                        "gate_state": state,
                    }
                )
        passed = sum(1 for row in rows if row["passed"])
        deferred = sum(1 for row in rows if row["deferred"])
        records.append(
            {
                "schema": SCHEMA,
                "producer": PRODUCER,
                "head_sha": head_sha,
                "unit": unit.get("number"),
                "scenarios": rows,
                "passed": passed,
                "deferred": deferred,
                "total": len(rows),
            }
        )
    return records


def stale_deferrals(units: list[dict], records: list[dict], gate_observation) -> list[str]:
    """Board-report lines: produced/test:web rows still deferred after their named gate closed.

    A row is closed only by an `acceptance` record at the same head with `passed: true` for that
    scenario id. A closed named gate whose rows are still deferred is named — whether the gate
    demonstrably ran (a stale record) or closed without recorded evidence (closure alone is not
    proof). Anything else is named — deferral is never permanent.
    """
    closed: dict[tuple[object, str], bool] = {}
    for record in records:
        for row in record.get("scenarios") or []:
            if row.get("kind") == PRODUCER and row.get("passed") is True:
                closed[(record.get("unit"), str(row.get("id")))] = True
    stale: list[str] = []
    for unit in units:
        body = unit.get("body") or ""
        ids = produced_ids(body)
        if not ids:
            continue
        blocker = contract.acceptance_blocker(body)
        if blocker is None:
            continue
        observation = _observe(gate_observation(blocker))
        state = str(observation.get("state") or "unknown").lower()
        if state != "closed":
            continue
        ran, detail = gate_ran(blocker, observation)
        for verify_id in ids:
            if not closed.get((unit.get("number"), verify_id), False):
                phrase = "ran" if ran else "closed"
                stale.append(
                    f"#{unit.get('number')} scenario `{verify_id}` is still deferred after its "
                    f"named acceptance gate #{blocker} {phrase}: {detail}"
                )
    return stale


def _gh_json(path: str):
    proc = subprocess.run(
        ["gh", "api", path], capture_output=True, text=True, check=False
    )
    if proc.returncode != 0:
        raise RuntimeError(f"gh api {path}: {proc.stderr.strip()}")
    return json.loads(proc.stdout)


def _parse_ts(value) -> dt.datetime:
    moment = dt.datetime.fromisoformat(str(value).replace("Z", "+00:00"))
    if moment.tzinfo is None:
        moment = moment.replace(tzinfo=dt.timezone.utc)
    return moment


def window_bounds(
    repo: str,
    since=None,
    until=None,
    since_sha: str = "",
    lookback_hours: int = DEFAULT_LOOKBACK_HOURS,
    now=None,
) -> tuple[dt.datetime, dt.datetime]:
    """The bounded merge window a scheduled run processes: (since, until).

    An explicit `since` wins; otherwise `since_sha` resolves to that commit's committer date;
    otherwise the window is the lookback from `now` (default 48 h, covering a daily schedule and
    its jitter, plus units merged earlier on the same day). All bounds are timezone-aware UTC.
    """
    if lookback_hours <= 0 and since is None and not since_sha:
        raise ValueError("lookback_hours must be positive")
    anchor = now or dt.datetime.now(dt.timezone.utc)
    if anchor.tzinfo is None:
        anchor = anchor.replace(tzinfo=dt.timezone.utc)
    end = until or anchor
    if end.tzinfo is None:
        end = end.replace(tzinfo=dt.timezone.utc)
    if since is not None:
        start = since
    elif since_sha:
        commit = _gh_json(f"repos/{repo}/commits/{since_sha}")
        raw_date = (
            (commit.get("commit") or {}).get("committer") or {}
        ).get("date") or (
            (commit.get("commit") or {}).get("author") or {}
        ).get("date")
        if not raw_date:
            raise ValueError(f"commit {since_sha} carries no date to open the window")
        start = _parse_ts(raw_date)
    else:
        start = anchor - dt.timedelta(hours=lookback_hours)
    if start.tzinfo is None:
        start = start.replace(tzinfo=dt.timezone.utc)
    return start, end


def pulls_merged_since(pulls: list, since: dt.datetime, until: dt.datetime | None = None) -> list[dict]:
    """Merged pulls whose `merged_at` falls inside [since, until], ordered by merge time."""
    selected: list[dict] = []
    for pull in pulls or []:
        if not isinstance(pull, dict):
            continue
        merged_at = pull.get("merged_at")
        if not merged_at:
            continue
        try:
            moment = _parse_ts(merged_at)
        except (TypeError, ValueError):
            continue
        if moment < since:
            continue
        if until is not None and moment > until:
            continue
        selected.append(pull)
    selected.sort(key=lambda pull: str(pull.get("merged_at") or ""))
    return selected


def units_from_pulls(pulls: list[dict], fetch_issue) -> list[dict]:
    """The units closed by `pulls`: linked issue body by `Closes #N` in the pull body."""
    units: list[dict] = []
    seen: set[int] = set()
    for pull in pulls:
        if not pull.get("merged_at"):
            continue
        for number in [int(value) for value in CLOSES_RE.findall(pull.get("body") or "")]:
            if number in seen:
                continue
            seen.add(number)
            try:
                issue = fetch_issue(number)
            except RuntimeError:
                continue
            units.append({"number": number, "body": issue.get("body") or ""})
    return units


def _live_units(
    repo: str,
    sha: str,
    bounds: tuple[dt.datetime, dt.datetime] | None = None,
    since=None,
    until=None,
    since_sha: str = "",
    lookback_hours: int = DEFAULT_LOOKBACK_HOURS,
    now=None,
) -> list[dict]:
    """Every unit merged in the bounded window (not only at the tip commit `sha`).

    Closed pulls are read newest-updated first and paging stops once a page predates the window;
    each merged pull's `Closes #N` issue supplies the unit body.
    """
    start, end = bounds or window_bounds(
        repo, since=since, until=until, since_sha=since_sha,
        lookback_hours=lookback_hours, now=now,
    )
    pulls: list[dict] = []
    for page in range(1, MAX_PULL_PAGES + 1):
        batch = _gh_json(
            f"repos/{repo}/pulls?state=closed&sort=updated&direction=desc"
            f"&per_page=100&page={page}"
        )
        if not isinstance(batch, list) or not batch:
            break
        pulls.extend(batch)
        oldest = min(
            (str(pull.get("updated_at") or "") for pull in batch if isinstance(pull, dict)),
            default="",
        )
        if oldest:
            try:
                if _parse_ts(oldest) < start:
                    break
            except (TypeError, ValueError):
                pass
        if len(batch) < 100:
            break
    merged = pulls_merged_since(pulls, start, end)

    def fetch_issue(number: int) -> dict:
        return _gh_json(f"repos/{repo}/issues/{number}")

    return units_from_pulls(merged, fetch_issue)


def _closing_pull(repo: str, number: int) -> dict | None:
    """The merged PR that closed issue #N, with its merge commit and merge time."""
    try:
        events = _gh_json(f"repos/{repo}/issues/{number}/events?per_page=100")
    except (RuntimeError, json.JSONDecodeError):
        events = []
    closed = [
        event
        for event in (events if isinstance(events, list) else [])
        if event.get("event") == "closed" and event.get("commit_id")
    ]
    if closed:
        commit_id = str(closed[-1]["commit_id"])
        try:
            pulls = _gh_json(f"repos/{repo}/commits/{commit_id}/pulls")
        except (RuntimeError, json.JSONDecodeError):
            pulls = []
        for pull in pulls if isinstance(pulls, list) else []:
            if pull.get("merged_at"):
                return {
                    "number": int(pull.get("number")),
                    "merge_sha": str(pull.get("merge_commit_sha") or commit_id),
                    "merged_at": str(pull.get("merged_at") or ""),
                }
    try:
        found = _gh_json(
            f"search/issues?q=repo:{repo}+is:pr+is:merged+%23{number}&per_page=100"
        )
    except (RuntimeError, json.JSONDecodeError):
        found = {}
    candidates = [
        item
        for item in (found.get("items") if isinstance(found, dict) else [])
        if item.get("pull_request")
        and number in [int(value) for value in CLOSES_RE.findall(item.get("body") or "")]
    ]
    if not candidates:
        return None
    candidates.sort(key=lambda item: str(item.get("closed_at") or item.get("updated_at") or ""))
    pr_number = int(candidates[-1].get("number"))
    try:
        pull = _gh_json(f"repos/{repo}/pulls/{pr_number}")
    except (RuntimeError, json.JSONDecodeError):
        return None
    if not pull.get("merged_at"):
        return None
    return {
        "number": pr_number,
        "merge_sha": str(pull.get("merge_commit_sha") or ""),
        "merged_at": str(pull.get("merged_at") or ""),
    }


def _acceptance_run(repo: str, merge_sha: str, merged_at: str) -> dict:
    """The recorded acceptance workflow result after the gate's merge, when one exists."""
    runs: list[dict] = []
    try:
        if merge_sha:
            payload = _gh_json(
                f"repos/{repo}/actions/workflows/acceptance.yml/runs"
                f"?head_sha={merge_sha}&per_page=20"
            )
            if isinstance(payload, dict):
                runs = payload.get("workflow_runs") or []
        success = next(
            (run for run in runs if str(run.get("conclusion") or "").lower() == "success"),
            None,
        )
        if success is None:
            payload = _gh_json(
                f"repos/{repo}/actions/workflows/acceptance.yml/runs?branch=main&per_page=30"
            )
            main_runs = payload.get("workflow_runs") if isinstance(payload, dict) else []
            main_runs = main_runs if isinstance(main_runs, list) else []
            if merged_at:
                try:
                    merged = _parse_ts(merged_at)
                    main_runs = [
                        run
                        for run in main_runs
                        if str(run.get("conclusion") or "").lower() == "success"
                        and run.get("created_at")
                        and _parse_ts(run["created_at"]) >= merged
                    ]
                except (TypeError, ValueError):
                    pass
            runs = main_runs
            success = next(
                (run for run in runs if str(run.get("conclusion") or "").lower() == "success"),
                None,
            )
    except (RuntimeError, json.JSONDecodeError, ValueError):
        success = None
    if success is not None:
        return {
            "conclusion": "success",
            "run": success.get("html_url") or success.get("id"),
            "head_sha": success.get("head_sha") or "",
        }
    return {"conclusion": None, "run": None, "head_sha": ""}


def _live_gate_observation(repo: str):
    """Memoised gate observation: issue state, merged closing PR and acceptance result."""
    cache: dict[int, dict] = {}

    def observe(number: int) -> dict:
        if number in cache:
            return cache[number]
        try:
            issue = _gh_json(f"repos/{repo}/issues/{number}")
            state = str(issue.get("state") or "unknown").lower()
        except (RuntimeError, json.JSONDecodeError):
            cache[number] = {"state": "unknown"}
            return cache[number]
        observation: dict = {"state": state}
        if state == "closed":
            closing = _closing_pull(repo, number)
            if closing:
                observation.update(
                    merged_pr=closing["number"],
                    merge_sha=closing["merge_sha"],
                    merged_at=closing["merged_at"],
                )
                result = _acceptance_run(repo, closing["merge_sha"], closing["merged_at"])
                observation["acceptance_conclusion"] = result["conclusion"]
                observation["acceptance_run"] = result["run"]
            else:
                observation.update(
                    merged_pr=None, merge_sha="", merged_at="", acceptance_conclusion=None
                )
        cache[number] = observation
        return observation

    return observe


def run(
    repo: str,
    sha: str,
    out: pathlib.Path,
    since=None,
    until=None,
    since_sha: str = "",
    lookback_hours: int = DEFAULT_LOOKBACK_HOURS,
    now=None,
) -> dict:
    """The scheduled producer run: window, records, stale deferrals and the board report."""
    start, end = window_bounds(
        repo, since=since, until=until, since_sha=since_sha,
        lookback_hours=lookback_hours, now=now,
    )
    units = _live_units(repo, sha, bounds=(start, end))
    observe = _live_gate_observation(repo)
    records = produce(units, sha, observe)
    stale = stale_deferrals(units, records, observe)
    out.mkdir(parents=True, exist_ok=True)
    for record in records:
        unit = record.get("unit")
        path = out / f"unit-verification-{unit}-{sha}.json"
        path.write_text(json.dumps(record, indent=2) + "\n", encoding="utf-8")
        print(f"acceptance producer: wrote {path} ({record['passed']}/{record['total']} passed)")
    report_units: list[dict] = []
    by_unit = {record.get("unit"): record for record in records}
    for unit in units:
        number = unit.get("number")
        blocker = contract.acceptance_blocker(unit.get("body") or "")
        record = by_unit.get(number)
        report_units.append(
            {
                "unit": number,
                "blocker": blocker,
                "gate": observe(blocker) if blocker is not None else None,
                "passed": record["passed"] if record else 0,
                "deferred": record["deferred"] if record else 0,
                "total": record["total"] if record else 0,
                "scenarios": [
                    {
                        "id": row["id"],
                        "route": row["route"],
                        "passed": row["passed"],
                        "deferred": row["deferred"],
                        "detail": row["detail"],
                    }
                    for row in (record["scenarios"] if record else [])
                ],
            }
        )
    report = {
        "schema": REPORT_SCHEMA,
        "producer": PRODUCER,
        "head_sha": sha,
        "window": {"since": start.isoformat(), "until": end.isoformat()},
        "units": len(units),
        "records": report_units,
        "passed": sum(record["passed"] for record in records),
        "deferred": sum(record["deferred"] for record in records),
        "total": sum(record["total"] for record in records),
        "stale_deferrals": stale,
    }
    (out / f"acceptance-report-{sha}.json").write_text(
        json.dumps(report, indent=2) + "\n", encoding="utf-8"
    )
    summary = [
        f"### Acceptance producer at `{sha}`",
        "",
        f"- merge window: `{start.isoformat()}` .. `{end.isoformat()}`",
        f"- units examined: {len(units)}; rows passed: {report['passed']}; "
        f"rows deferred: {report['deferred']}; stale deferrals: {len(stale)}",
        "",
    ]
    if stale:
        summary.append("#### Stale deferrals")
        summary.extend(f"- {line}" for line in stale)
    else:
        summary.append("#### No stale deferrals")
    (out / f"acceptance-summary-{sha}.md").write_text("\n".join(summary) + "\n", encoding="utf-8")
    for line in stale:
        print(f"board: {line}")
        if os.environ.get("GITHUB_ACTIONS") == "true":
            print(f"::warning::{line}")
    return report


def self_test() -> int:
    body = "\n".join(
        [
            "## Parts and acceptance criteria",
            "### P1 — one",
            "@verify=ACC.1",
            "Scenario: a live outcome",
            "  Given a deployed service",
            "  When the acceptance gate runs",
            "  Then the row closes",
            "Verify: `live: service_endpoint.test`",
            "## Dependencies",
            "| Relation | Issue | Why | State |",
            "|---|---|---|---|",
            "| acceptance-blocked-by | #18 | the live proof runs after the merge | open |",
        ]
    )
    units = [{"number": 2539, "body": body}]
    open_records = produce(units, "abc1234", lambda number: "open")
    row = open_records[0]["scenarios"][0]
    assert open_records[0]["producer"] == PRODUCER, open_records
    assert open_records[0]["head_sha"] == "abc1234"
    assert row["deferred"] is True and row["passed"] is False, row
    assert stale_deferrals(units, open_records, lambda number: "open") == []
    # Closure alone is NOT evidence the gate ran: the row stays deferred and is stale (#2539).
    closed_only = produce(units, "abc1234", lambda number: "closed")
    closed_row = closed_only[0]["scenarios"][0]
    assert closed_row["passed"] is False and closed_row["deferred"] is True, closed_row
    assert "closure alone" in closed_row["detail"], closed_row
    closed_stale = stale_deferrals(units, closed_only, lambda number: "closed")
    assert len(closed_stale) == 1 and "#2539" in closed_stale[0], closed_stale
    # A merged closing PR with a failed/absent acceptance result is still not proof.
    merged_only = {
        "state": "closed",
        "merged_pr": 42,
        "merge_sha": "def5678",
        "merged_at": "2026-12-15T10:00:00Z",
        "acceptance_conclusion": "failure",
    }
    merged_records = produce(units, "abc1234", lambda number: merged_only)
    assert merged_records[0]["scenarios"][0]["passed"] is False, merged_records
    assert len(stale_deferrals(units, merged_records, lambda number: merged_only)) == 1
    # Only closure + merged closing PR + recorded success closes the row.
    ran_observation = {
        "state": "closed",
        "merged_pr": 42,
        "merge_sha": "def5678",
        "merged_at": "2026-12-15T10:00:00Z",
        "acceptance_conclusion": "success",
        "acceptance_run": "https://example.invalid/run/1",
    }
    ran_records = produce(units, "abc1234", lambda number: ran_observation)
    ran_row = ran_records[0]["scenarios"][0]
    assert ran_row["passed"] is True and ran_row["deferred"] is False, ran_row
    assert stale_deferrals(units, ran_records, lambda number: ran_observation) == []
    stale = stale_deferrals(units, open_records, lambda number: ran_observation)
    assert len(stale) == 1 and "#2539" in stale[0] and "ACC.1" in stale[0], stale

    # Finding 1: a scheduled run covers every unit merged in the lookback window, not the tip.
    base = dt.datetime(2026, 12, 15, 12, 0, tzinfo=dt.timezone.utc)
    earlier = {"number": 1, "merged_at": "2026-12-15T01:00:00Z", "updated_at": "2026-12-15T01:00:00Z",
               "body": "Closes #101"}
    old = {"number": 2, "merged_at": "2026-12-10T00:00:00Z", "updated_at": "2026-12-10T00:00:00Z",
           "body": "Closes #102"}
    unmerged = {"number": 3, "merged_at": None, "updated_at": "2026-12-15T11:00:00Z",
                "body": "Closes #103"}
    start, end = window_bounds("o/r", lookback_hours=24, now=base)
    selected = pulls_merged_since([earlier, old, unmerged], start, end)
    assert [pull["number"] for pull in selected] == [1], selected
    original = globals()["_gh_json"]

    def fake_gh(path: str):
        if path.startswith("repos/o/r/pulls?"):
            return [earlier, old, unmerged]
        if path == "repos/o/r/commits/oldsha":
            return {"commit": {"committer": {"date": "2026-12-14T00:00:00Z"}}}
        if path == "repos/o/r/issues/101":
            return {"body": body}
        if path == "repos/o/r/issues/102":
            raise AssertionError("an out-of-window unit was fetched")
        if path == "repos/o/r/issues/18":
            return {"state": "closed"}
        if path == "repos/o/r/issues/18/events?per_page=100":
            return [{"event": "closed", "commit_id": "cafebabe"}]
        if path == "repos/o/r/commits/cafebabe/pulls":
            return [{"number": 77, "merged_at": "2026-12-15T02:00:00Z",
                     "merge_commit_sha": "cafebabe"}]
        if path.startswith("repos/o/r/actions/workflows/acceptance.yml/runs"):
            return {"workflow_runs": []}
        raise AssertionError(f"unexpected gh api path: {path}")

    temp = pathlib.Path(__import__("tempfile").mkdtemp(prefix="producer-"))
    try:
        globals()["_gh_json"] = fake_gh
        live_units = _live_units(
            "o/r", "tipsha", since_sha="", lookback_hours=24, now=base
        )
        assert [unit["number"] for unit in live_units] == [101], live_units
        since_sha_start, _ = window_bounds(
            "o/r", since_sha="oldsha", lookback_hours=24, now=base
        )
        assert since_sha_start == dt.datetime(2026, 12, 14, 0, 0, tzinfo=dt.timezone.utc)
        report = run(
            "o/r", "tipsha", temp, lookback_hours=24, now=base
        )
    finally:
        globals()["_gh_json"] = original
    assert report["units"] == 1, report
    assert report["passed"] == 0 and report["deferred"] == 1, report
    assert len(report["stale_deferrals"]) == 1, report
    assert "no successful acceptance check" in report["stale_deferrals"][0], report
    assert (temp / "acceptance-report-tipsha.json").exists()
    assert (temp / "acceptance-summary-tipsha.md").exists()
    assert "Stale deferrals" in (temp / "acceptance-summary-tipsha.md").read_text(encoding="utf-8")

    # Finding 3 consistency: a test:web row with a declared gate is handled by the producer.
    web_body = "\n".join(
        [
            "## Parts and acceptance criteria",
            "### P1 — one",
            "@verify=WEB.9",
            "Scenario: web",
            "  Given s",
            "  When w",
            "  Then t",
            "Verify: `apps/web/e2e/a.spec.ts::@verify=WEB.9`",
            "## Dependencies",
            "| Relation | Issue | Why | State |",
            "|---|---|---|---|",
            "| acceptance-blocked-by | #18 | the gate | open |",
        ]
    )
    gated = [{"number": 2541, "body": web_body}]
    assert produced_ids(web_body) == ["WEB.9"]
    closed_web = produce(gated, "abc1234", lambda number: ran_observation)
    assert closed_web[0]["scenarios"][0]["route"] == "test:web", closed_web
    assert closed_web[0]["scenarios"][0]["passed"] is True, closed_web
    web_no_gate = web_body.split("## Dependencies")[0]
    assert produced_ids(web_no_gate) == []
    print("acceptance_producer: self-test passed")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--repo", default="")
    parser.add_argument("--sha", default="")
    parser.add_argument("--out", type=pathlib.Path)
    parser.add_argument(
        "--lookback-hours",
        type=int,
        default=DEFAULT_LOOKBACK_HOURS,
        help="the recent merge window a scheduled run processes (default 48 h)",
    )
    parser.add_argument(
        "--since-sha",
        default="",
        help="open the merge window at this commit's committer date",
    )
    parser.add_argument(
        "--since",
        default="",
        help="explicit ISO timestamp opening the merge window",
    )
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    if not args.repo or not args.sha or args.out is None:
        parser.error("--repo, --sha and --out are required (or --self-test)")
    since = _parse_ts(args.since) if args.since else None
    run(
        args.repo,
        args.sha,
        args.out,
        since=since,
        since_sha=args.since_sha,
        lookback_hours=args.lookback_hours,
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
