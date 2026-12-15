#!/usr/bin/env python3
"""The post-merge acceptance producer — close a deferred DoD row at main's sha (#2539 P4).

A `produced:`/`live:` scenario is deferred at the PR to `acceptance-blocked-by #N`; after the
merge, the named acceptance gate runs and this producer writes the `unit-verification/v1` row
with `producer: acceptance` at main's sha. A row whose named gate has closed (ran) but which is
still deferred is named by the board report — a deferral is never permanent.

    acceptance_producer.py --self-test
    acceptance_producer.py --repo nonagenticai/conveyor --sha SHA --out DIR

Pure helpers (`produce`, `stale_deferrals`) read plain values so the fixture matrix runs offline.
"""

from __future__ import annotations

import argparse
import json
import pathlib
import re
import subprocess
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import issue_contract as contract  # noqa: E402

SCHEMA = "unit-verification/v1"
PRODUCER = "acceptance"
CLOSES_RE = re.compile(r"\b(?:close[sd]?|fix(?:e[sd])?|resolve[sd]?)\s*:?\s*#(\d+)", re.I)


def produced_ids(issue_body: str) -> list[str]:
    """The unit's scenarios whose `Verify:` routes to `produced` (live/lean outcomes)."""
    commands = contract.scenario_verify_commands(issue_body)
    return [
        verify_id
        for verify_id in contract.scenario_verify_ids(issue_body)
        if contract.verify_route(commands.get(verify_id, ""))[0] == "produced"
    ]


def produce(units: list[dict], head_sha: str, gate_state) -> list[dict]:
    """One `unit-verification/v1` record per unit with a produced scenario, at `head_sha`.

    `units` carry `{"number": int, "body": str}`. `gate_state(number)` returns "open", "closed"
    or "unknown". A closed named gate closes the deferred row (passed True); otherwise the row
    stays deferred with the gate named. The record's `producer` is `acceptance`.
    """
    records: list[dict] = []
    for unit in units:
        body = unit.get("body") or ""
        ids = produced_ids(body)
        if not ids:
            continue
        blocker = contract.acceptance_blocker(body)
        state = gate_state(blocker) if blocker is not None else "missing"
        rows: list[dict] = []
        for verify_id in ids:
            if blocker is not None and state == "closed":
                detail = f"the acceptance gate #{blocker} ran and closed at {head_sha}"
                rows.append(
                    {
                        "id": verify_id,
                        "kind": PRODUCER,
                        "route": "produced",
                        "passed": True,
                        "deferred": False,
                        "detail": detail,
                        "evidence": detail,
                    }
                )
            else:
                detail = (
                    f"deferred to the acceptance gate (acceptance-blocked-by #{blocker} "
                    f"{state})"
                    if blocker is not None
                    else "deferred to the acceptance gate (no acceptance-blocked-by recorded)"
                )
                rows.append(
                    {
                        "id": verify_id,
                        "kind": PRODUCER,
                        "route": "produced",
                        "passed": False,
                        "deferred": True,
                        "detail": detail,
                        "evidence": detail,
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


def stale_deferrals(units: list[dict], records: list[dict], gate_state) -> list[str]:
    """Board-report lines: produced rows still deferred after their named gate ran (closed).

    A row is closed only by an `acceptance` record at the same head with `passed: true` for that
    scenario id. Anything else is named — deferral is never permanent.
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
        if blocker is None or gate_state(blocker) != "closed":
            continue
        for verify_id in ids:
            if not closed.get((unit.get("number"), verify_id), False):
                stale.append(
                    f"#{unit.get('number')} scenario `{verify_id}` is still deferred after its "
                    f"named acceptance gate #{blocker} ran"
                )
    return stale


def _gh_json(path: str):
    proc = subprocess.run(
        ["gh", "api", path], capture_output=True, text=True, check=False
    )
    if proc.returncode != 0:
        raise RuntimeError(f"gh api {path}: {proc.stderr.strip()}")
    return json.loads(proc.stdout)


def _live_units(repo: str, sha: str) -> list[dict]:
    """The units whose PR merged at `sha`: linked issue body by `Closes #N`."""
    pulls = _gh_json(f"repos/{repo}/commits/{sha}/pulls")
    units: list[dict] = []
    seen: set[int] = set()
    for pull in pulls if isinstance(pulls, list) else []:
        if not pull.get("merged_at"):
            continue
        numbers = [int(number) for number in CLOSES_RE.findall(pull.get("body") or "")]
        for number in numbers:
            if number in seen:
                continue
            seen.add(number)
            try:
                issue = _gh_json(f"repos/{repo}/issues/{number}")
            except RuntimeError:
                continue
            units.append({"number": number, "body": issue.get("body") or ""})
    return units


def _live_gate_state(repo: str):
    cache: dict[int, str] = {}

    def state(number: int) -> str:
        if number not in cache:
            try:
                issue = _gh_json(f"repos/{repo}/issues/{number}")
                cache[number] = str(issue.get("state") or "unknown").lower()
            except (RuntimeError, json.JSONDecodeError):
                cache[number] = "unknown"
        return cache[number]

    return state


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
    closed_records = produce(units, "abc1234", lambda number: "closed")
    closed_row = closed_records[0]["scenarios"][0]
    assert closed_row["passed"] is True and closed_row["deferred"] is False, closed_row
    assert stale_deferrals(units, closed_records, lambda number: "closed") == []
    stale = stale_deferrals(units, open_records, lambda number: "closed")
    assert len(stale) == 1 and "#2539" in stale[0] and "ACC.1" in stale[0], stale
    print("acceptance_producer: self-test passed")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--repo", default="")
    parser.add_argument("--sha", default="")
    parser.add_argument("--out", type=pathlib.Path)
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    if not args.repo or not args.sha or args.out is None:
        parser.error("--repo, --sha and --out are required (or --self-test)")
    units = _live_units(args.repo, args.sha)
    gate_state = _live_gate_state(args.repo)
    records = produce(units, args.sha, gate_state)
    args.out.mkdir(parents=True, exist_ok=True)
    for record in records:
        unit = record.get("unit")
        path = args.out / f"unit-verification-{unit}-{args.sha}.json"
        path.write_text(json.dumps(record, indent=2) + "\n", encoding="utf-8")
        print(f"acceptance producer: wrote {path} ({record['passed']}/{record['total']} passed)")
    stale = stale_deferrals(units, records, gate_state)
    for line in stale:
        print(f"board: {line}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
