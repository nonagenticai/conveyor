#!/usr/bin/env python3
"""Refuse a tranche `continue` while any member is red, stale or missing.

A tranche review records a decision over a *set* of projects; the audit's
`tranche_review_without_authorisation` checks the review's own link, but nothing executable
reads the members' receipts. This is that check: it resolves the tranche's membership from
the live snapshot (`meta.tranche`), reads each member's latest acceptance receipt, and exits 0
only when every member is green **at the snapshot's head sha**.

A receipt is fresh only when its `snapshot.git_sha` is a non-empty value equal to the snapshot
manifest's `git_sha`; the manifest itself must carry a non-empty `git_sha` and `generated_at`.
A green receipt from an older head proves nothing about this one. A member with no receipt, an
unreadable or malformed receipt, or a green receipt with no passing check is not green.

Pass `--expect-sha <fresh-head-sha>` to require the snapshot manifest's `git_sha` to equal an
explicit expected head (for example `$(git rev-parse origin/main)` at the moment of review); a
snapshot built at another sha is refused.

The shared implementation lives in `scripts/tranche_exit_gate.py`; `scripts/programme-record.py`
runs this gate before a passing `tranches.review` (`continue`/`close`) or a `tranches.authorise`
write.
`tranche_exit_unmet` for a recorded passing review whose exit is unmet.

Usage:
    python3 scripts/check-tranche-exit.py --tranche 4 --snapshot /tmp/snap/data
    python3 scripts/check-tranche-exit.py --tranche 4 --snapshot /tmp/snap/data --expect-sha <head>
    python3 scripts/check-tranche-exit.py --tranche 4 --snapshot /tmp/snap/data --json-out /tmp/exit.json
    python3 scripts/check-tranche-exit.py --self-test

Exit: 0 every member green and fresh and the manifest valid; 1 any red/stale/missing member or
invalid manifest/wrong expected head; 2 usage or unreadable input. The review that consumes
this runs only on exit 0; otherwise it records `pause`, which authorises nothing.
"""

from __future__ import annotations

import argparse
import json
import os
import subprocess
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


def judge(
    snapshot: Path,
    evidence_dir: Path,
    tranche: int,
    expect_sha: str | None = None,
    main_ref: str | None = None,
    floor_sha: str | None = None,
    repo: Path | str | None = None,
) -> dict[str, Any]:
    manifest = load_json(snapshot / "manifest.json")
    programme = load_json(snapshot / "programme.json")
    if not isinstance(programme, dict):
        fail(f"{snapshot / 'programme.json'} is not a JSON object")
    return gate.judge_snapshot_docs(
        manifest,
        programme,
        evidence_dir,
        tranche,
        expect_sha,
        main_ref=main_ref,
        floor_sha=floor_sha,
        repo=repo,
    )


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
    (snapshot / "manifest.json").write_text(
        json.dumps({"git_sha": "head-1", "generated_at": "2026-12-25T00:00:00Z"})
    )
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

    # A malformed receipt shape is a named red member, never a traceback.
    (evidence / "A.json").write_text(
        json.dumps({"verdict": "green", "snapshot": "head-1", "checks": []}),
        encoding="utf-8",
    )
    report = judge(snapshot, evidence, 4)
    if report["ready"] or not any("A: red" in line for line in report["blocking"]):
        failures.append(f"a malformed receipt was not refused: {report['blocking']}")

    # A green receipt with zero checks (or no passing check) is not green.
    (evidence / "A.json").write_text(
        json.dumps(
            {
                "project": "A",
                "verdict": "green",
                "snapshot": {"git_sha": "head-1"},
                "checks": [],
            }
        ),
        encoding="utf-8",
    )
    report = judge(snapshot, evidence, 4)
    if report["ready"] or not any("A: red" in line for line in report["blocking"]):
        failures.append(f"a checkless green receipt was not refused: {report['blocking']}")
    (evidence / "A.json").write_text(
        json.dumps(
            {
                "project": "A",
                "verdict": "green",
                "snapshot": {"git_sha": "head-1"},
                "checks": [{"id": "A-project", "result": "fail"}],
            }
        ),
        encoding="utf-8",
    )
    report = judge(snapshot, evidence, 4)
    if report["ready"] or not any("A: red" in line for line in report["blocking"]):
        failures.append(f"a green receipt with no passing check was not refused: {report['blocking']}")

    # A receipt with no snapshot sha is stale, never green.
    (evidence / "A.json").write_text(
        json.dumps({"project": "A", "verdict": "green", "snapshot": {}, "checks": [{"result": "pass"}]}),
        encoding="utf-8",
    )
    report = judge(snapshot, evidence, 4)
    if report["ready"] or not any("A: stale" in line for line in report["blocking"]):
        failures.append(f"a receipt with no sha was not refused: {report['blocking']}")

    # A manifest with no git_sha or no generated_at is not ready, whatever the receipts say.
    receipt("A")
    (snapshot / "manifest.json").write_text(json.dumps({"generated_at": "2026-12-25T00:00:00Z"}))
    report = judge(snapshot, evidence, 4)
    if report["ready"] or not any("no git_sha" in line for line in report["blocking"]):
        failures.append(f"a manifest with no git_sha was not refused: {report['blocking']}")
    (snapshot / "manifest.json").write_text(json.dumps({"git_sha": "head-1"}))
    report = judge(snapshot, evidence, 4)
    if report["ready"] or not any("no generated_at" in line for line in report["blocking"]):
        failures.append(f"a manifest with no generated_at was not refused: {report['blocking']}")
    (snapshot / "manifest.json").write_text(
        json.dumps({"git_sha": "head-1", "generated_at": "2026-12-25T00:00:00Z"})
    )

    # --expect-sha mismatch refuses the snapshot.
    report = judge(snapshot, evidence, 4, expect_sha="other-head")
    if report["ready"] or not any("expected other-head" in line for line in report["blocking"]):
        failures.append(f"an expect-sha mismatch was not refused: {report['blocking']}")

    # A tranche with no members is not ready.
    report = judge(snapshot, evidence, 9)
    if report["ready"] or not report["blocking"]:
        failures.append("an empty tranche reported ready")

    # #4677: the accepted snapshot sha is judged as an ancestor of main at or after the round
    # floor, not as the tip of main. Build a tiny git history to prove both rules.
    git_root = work / "git-repo"
    git_root.mkdir()
    env = {**os.environ, "GIT_AUTHOR_NAME": "fixture", "GIT_AUTHOR_EMAIL": "fixture@example.invalid",
           "GIT_COMMITTER_NAME": "fixture", "GIT_COMMITTER_EMAIL": "fixture@example.invalid"}
    subprocess.run(["git", "-C", str(git_root), "init", "-q"], check=True, env=env)
    commits: list[str] = []
    for index in range(3):
        subprocess.run(
            ["git", "-C", str(git_root), "commit", "--allow-empty", "-q", "-m", f"c{index}"],
            check=True,
            env=env,
        )
        commits.append(
            subprocess.run(
                ["git", "-C", str(git_root), "rev-parse", "HEAD"],
                check=True,
                capture_output=True,
                text=True,
                env=env,
            ).stdout.strip()
        )
    floor, accepted, tip = commits
    if gate.sha_problems(accepted, main_ref=tip, floor_sha=floor, repo=git_root):
        failures.append("an accepted ancestor snapshot at or after the floor was refused")
    if accepted == tip:
        failures.append("the fixture did not build three distinct commits")
    if not any(
        "not in the ancestry" in line
        for line in gate.sha_problems("f" * 40, main_ref=tip, repo=git_root)
    ):
        failures.append("a snapshot sha that is not an ancestor of main was not refused")
    if not any(
        "before the round floor" in line
        for line in gate.sha_problems(floor, floor_sha=tip, repo=git_root)
    ):
        failures.append("a snapshot sha older than the round floor was not refused")

    if failures:
        for failure in failures:
            print(f"SELFTEST FAIL: {failure}", file=sys.stderr)
        return 1
    print(f"check-tranche-exit: self-test OK — {12} negative controls")
    return 0


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tranche", type=int)
    parser.add_argument("--snapshot")
    parser.add_argument("--evidence-dir", type=Path, default=DEFAULT_EVIDENCE)
    parser.add_argument(
        "--expect-sha",
        metavar="SHA",
        help=(
            "the review's accepted snapshot sha (evidence.snapshot_sha) the manifest git_sha "
            "must equal; a different sha is refused"
        ),
    )
    parser.add_argument(
        "--main-ref",
        metavar="REF",
        help="the main ref the accepted snapshot sha must be an ancestor of (e.g. origin/main)",
    )
    parser.add_argument(
        "--floor-sha",
        metavar="SHA",
        help="the round-floor commit the accepted snapshot sha must be at or after",
    )
    parser.add_argument("--json-out", type=Path)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        raise SystemExit(self_test())
    if args.tranche is None or not args.snapshot:
        fail("--tranche and --snapshot are required (or --self-test)")
    report = judge(
        Path(args.snapshot),
        args.evidence_dir,
        args.tranche,
        expect_sha=args.expect_sha,
        main_ref=args.main_ref,
        floor_sha=args.floor_sha,
    )
    if args.json_out:
        args.json_out.write_text(json.dumps(report, indent=1) + "\n", encoding="utf-8")
    print_report(report)
    raise SystemExit(0 if report["ready"] else 1)


if __name__ == "__main__":
    main()
