#!/usr/bin/env python3
"""Refuse a tranche `continue` while any member is red, stale or missing.

A tranche review records a decision over a *set* of projects; the audit's
`tranche_review_without_authorisation` checks the review's own link, but nothing executable
reads the members' receipts. This is that check: it resolves the tranche's membership from
the live snapshot (`meta.tranche`), reads each member's latest acceptance receipt, and exits 0
only when every member is green **at the snapshot's head sha**.

A receipt is fresh only when its `snapshot.git_sha` equals the snapshot manifest's `git_sha`;
a green receipt from an older head proves nothing about this one. A member with no receipt, or
an unreadable receipt, is not green.

The shared implementation lives in `scripts/tranche_exit_gate.py`; `scripts/programme-record.py`
runs this gate before a passing `tranches.review` (`continue`/`close`) or a `tranches.authorise`
write, and `scripts/audit-programme-conformance.py` reports the conformance rule
`tranche_exit_unmet` for a recorded passing review whose exit is unmet.

Usage:
    python3 scripts/check-tranche-exit.py --tranche 4 --snapshot /tmp/snap/data
    python3 scripts/check-tranche-exit.py --tranche 4 --snapshot /tmp/snap/data --json-out /tmp/exit.json
    python3 scripts/check-tranche-exit.py --self-test

Exit: 0 every member green and fresh; 1 any red/stale/missing member; 2 usage or unreadable
input. The review that consumes this runs only on exit 0; otherwise it records `pause`, which
authorises nothing.
"""

from __future__ import annotations

import argparse
import json
import sys
import tempfile
from pathlib import Path
from typing import Any, NoReturn

SCRIPTS = Path(__file__).resolve().parent
if str(SCRIPTS) not in sys.path:
    sys.path.insert(0, str(SCRIPTS))
import tranche_exit_gate as gate  # noqa: E402

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_EVIDENCE = ROOT / "docs" / "evidence" / "rework"


def fail(message: str, code: int = 2) -> "NoReturn":
    print(f"check-tranche-exit: {message}", file=sys.stderr)
    raise SystemExit(code)


def load_json(path: Path) -> Any:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except FileNotFoundError:
        fail(f"missing {path}")
    except json.JSONDecodeError as error:
        fail(f"{path} is not JSON: {error}")


def judge(snapshot: Path, evidence_dir: Path, tranche: int) -> dict[str, Any]:
    manifest = load_json(snapshot / "manifest.json")
    programme = load_json(snapshot / "programme.json")
    if not isinstance(programme, dict):
        fail(f"{snapshot / 'programme.json'} is not a JSON object")
    if not isinstance(manifest, dict):
        fail(f"{snapshot / 'manifest.json'} is not a JSON object")
    return gate.judge_snapshot_docs(manifest, programme, evidence_dir, tranche)


def print_report(report: dict[str, Any]) -> None:
    print(f"tranche {report['tranche']} at {report['snapshot_sha'] or 'no sha'}")
    for row in report["members"]:
        print(f"  {row['key']:<10} {row['state']:<8} {row['reason']}")
    if report["ready"]:
        print(f"tranche {report['tranche']} exit criteria hold: every member is green and fresh")
    else:
        print(f"tranche {report['tranche']} is NOT ready to continue:")
        for line in report["blocking"]:
            print(f"  - {line}")


def self_test() -> int:
    failures: list[str] = []
    work = Path(tempfile.mkdtemp(prefix="tranche-exit-selftest-"))
    snapshot = work / "snapshot"
    snapshot.mkdir()
    (snapshot / "manifest.json").write_text(json.dumps({"git_sha": "head-1"}))
    (snapshot / "programme.json").write_text(
        json.dumps(
            {
                "projects": [
                    {"key": "A", "status": "closed", "meta": {"tranche": 4}},
                    {"key": "B", "status": "active", "meta": {"tranche": 4}},
                    {"key": "C", "status": "closed", "meta": {"tranche": 5}},
                ]
            }
        )
    )
    evidence = work / "evidence"
    evidence.mkdir()

    def receipt(key: str, verdict: str = "green", sha: str = "head-1") -> None:
        (evidence / f"{key}.json").write_text(
            json.dumps(
                {
                    "project": key,
                    "verdict": verdict,
                    "snapshot": {"git_sha": sha},
                    "checks": [{"id": f"{key}-project", "result": "pass"}],
                }
            )
        )

    # Every member green and fresh -> ready.
    receipt("A")
    receipt("B")
    report = judge(snapshot, evidence, 4)
    if not report["ready"]:
        failures.append(f"green tranche refused: {report['blocking']}")
    if [row["key"] for row in report["members"]] != ["A", "B"]:
        failures.append(f"membership resolved wrong: {report['members']}")

    # One red member -> refused, and the red member is named.
    receipt("B", verdict="red")
    report = judge(snapshot, evidence, 4)
    if report["ready"]:
        failures.append("a red member did not refuse the tranche")
    if not any("B: red" in line for line in report["blocking"]):
        failures.append(f"the red member is not named: {report['blocking']}")

    # A green receipt from an older head is stale -> refused.
    receipt("B")
    receipt("A", sha="head-0")
    report = judge(snapshot, evidence, 4)
    if report["ready"]:
        failures.append("a stale receipt did not refuse the tranche")
    if not any("A: stale" in line for line in report["blocking"]):
        failures.append(f"the stale member is not named: {report['blocking']}")

    # A missing receipt is not green.
    (evidence / "A.json").unlink()
    report = judge(snapshot, evidence, 4)
    if report["ready"] or not any("A: missing" in line for line in report["blocking"]):
        failures.append(f"a missing receipt was not refused: {report['blocking']}")

    # An unreadable receipt is not green either.
    (evidence / "A.json").write_text("{not json", encoding="utf-8")
    receipt("B")
    report = judge(snapshot, evidence, 4)
    if report["ready"] or not any("A: red" in line for line in report["blocking"]):
        failures.append(f"an unreadable receipt was not refused: {report['blocking']}")

    # A tranche with no members is not ready.
    report = judge(snapshot, evidence, 9)
    if report["ready"] or not report["blocking"]:
        failures.append("an empty tranche reported ready")

    if failures:
        for failure in failures:
            print(f"SELFTEST FAIL: {failure}", file=sys.stderr)
        return 1
    print(f"check-tranche-exit: self-test OK — {5} negative controls")
    return 0


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tranche", type=int)
    parser.add_argument("--snapshot")
    parser.add_argument("--evidence-dir", type=Path, default=DEFAULT_EVIDENCE)
    parser.add_argument("--json-out", type=Path)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        raise SystemExit(self_test())
    if args.tranche is None or not args.snapshot:
        fail("--tranche and --snapshot are required (or --self-test)")
    report = judge(Path(args.snapshot), args.evidence_dir, args.tranche)
    if args.json_out:
        args.json_out.write_text(json.dumps(report, indent=1) + "\n", encoding="utf-8")
    print_report(report)
    raise SystemExit(0 if report["ready"] else 1)


if __name__ == "__main__":
    main()
