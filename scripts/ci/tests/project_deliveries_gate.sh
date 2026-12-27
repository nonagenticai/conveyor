#!/usr/bin/env bash
# Behavioural fixture for scripts/check-development-project-deliveries.py — the development-project
# deliveries checker (OPSP4.1/OPSP4.2) wired into the CI fixture roll-up (conveyor#4295, B6b).
#
# @verify=B6B.4 an uncovered delivery is refused by name and a complete recorded row or dated exemption covers it
# @verify=B6B.5 the checker's --check reconciles the committed corpus at HEAD and the fixture is wired into the checks-fast roll-up
#
# Offline: temporary corpus/snapshot/exemption files and the real checker; no network, no database.
# Usage: bash scripts/ci/tests/project_deliveries_gate.sh [B6B.4|B6B.5]
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
case "$only" in
  ""|B6B.4|B6B.5) ;;
  *) echo "project_deliveries_gate: unknown scenario $only" >&2; exit 2 ;;
esac

python3 -I - "$only" <<'PY'
from __future__ import annotations

import json
import pathlib
import subprocess
import sys
import tempfile

ROOT = pathlib.Path.cwd()
ONLY = sys.argv[1] if len(sys.argv) > 1 else ""
CHECKER = ROOT / "scripts" / "check-development-project-deliveries.py"
HARNESS = "scripts/ci/tests/project_deliveries_gate.sh"
WIRING = ROOT / "scripts" / "ci" / "tests" / "ci_wiring.sh"
WORKFLOW = ROOT / ".github" / "workflows" / "ci-public.yml"


def ok(identifier: str, reason: str) -> None:
    print(f"ok: {identifier} {reason}")


def fail(message: str) -> None:
    print(f"FAIL: {message}")
    raise SystemExit(1)


def run_checker(
    corpus: pathlib.Path,
    snapshot: pathlib.Path | None,
    exemption: pathlib.Path | None,
) -> subprocess.CompletedProcess[str]:
    argv = [sys.executable, "-I", str(CHECKER), "--corpus", str(corpus)]
    if snapshot is not None:
        argv += ["--snapshot", str(snapshot)]
    if exemption is not None:
        argv += ["--exemption", str(exemption)]
    else:
        argv += ["--exemption", str(corpus.parent / "no-such-exemption.json")]
    return subprocess.run(argv, cwd=ROOT, capture_output=True, text=True, check=False)


UNIT = {
    "key": "T-DEMO",
    "issue_ref": "#1",
    "lane": "issue/1-demo",
    "pr_url": "https://github.com/example/repo/pull/1",
    "merged_at": "2026-12-20T00:00:00Z",
}
COMPLETE_ROW = {
    "key": "T-DEMO",
    "issue_ref": "#1",
    "lane": "issue/1-demo",
    "pr_url": "https://github.com/example/repo/pull/1",
    "steps": [
        {"step": "branch"},
        {"step": "pull_request"},
        {"step": "ci"},
        {"step": "merge"},
        {"step": "deploy"},
        {"step": "live_verify"},
        {"step": "rollback_plan"},
    ],
    "closure": {"closed_at": "2026-12-21T00:00:00Z"},
}


def scenario_b6b4() -> None:
    with tempfile.TemporaryDirectory(prefix="b6b-deliveries-") as raw:
        tmp = pathlib.Path(raw)
        corpus = tmp / "delivery.json"
        corpus.write_text(
            json.dumps({"corpus": {"units": [UNIT]}, "generated_at": "2026-12-27T00:00:00Z"}),
            encoding="utf-8",
        )
        empty = tmp / "empty.json"
        empty.write_text(json.dumps({"units": []}), encoding="utf-8")
        complete = tmp / "complete.json"
        complete.write_text(json.dumps({"units": [COMPLETE_ROW]}), encoding="utf-8")
        incomplete_row = dict(COMPLETE_ROW)
        incomplete_row["steps"] = [
            step
            for step in COMPLETE_ROW["steps"]
            if step["step"] not in ("deploy", "rollback_plan")
        ]
        incomplete = tmp / "incomplete.json"
        incomplete.write_text(json.dumps({"units": [incomplete_row]}), encoding="utf-8")
        exempted = tmp / "exemption.json"
        exempted.write_text(
            json.dumps(
                {
                    "exemptions": [
                        {
                            "recorded_at": "2026-12-21",
                            "reason": "delivered before the development-project ledger existed",
                            "deciding_approver": "owner",
                            "list": ["T-DEMO"],
                        }
                    ]
                }
            ),
            encoding="utf-8",
        )

        # 1. uncovered: exit 1 naming issue, lane and PR
        result = run_checker(corpus, empty, None)
        if result.returncode != 1:
            fail(
                f"B6B.4 an uncovered delivery did not exit 1: rc={result.returncode} "
                f"{result.stdout.strip()} {result.stderr.strip()}"
            )
        combined = result.stdout + result.stderr
        for needle in ("#1", "issue/1-demo", "pull/1"):
            if needle not in combined:
                fail(f"B6B.4 the uncovered-delivery refusal does not name {needle!r}: {combined.strip()}")

        # 2. complete recorded row: exit 0
        result = run_checker(corpus, complete, None)
        if result.returncode != 0:
            fail(
                f"B6B.4 a complete recorded development_project row did not exit 0: "
                f"rc={result.returncode} {result.stderr.strip()}"
            )

        # 3. incomplete recorded row: exit 1 naming the missing evidence
        result = run_checker(corpus, incomplete, None)
        if result.returncode != 1:
            fail(
                f"B6B.4 an incomplete recorded row did not exit 1: rc={result.returncode} "
                f"{result.stderr.strip()}"
            )
        if (
            "incomplete" not in result.stderr
            or "deploy" not in result.stderr
            or "rollback" not in result.stderr
        ):
            fail(
                f"B6B.4 the incomplete-row refusal does not name the missing evidence: "
                f"{result.stderr.strip()}"
            )

        # 4. dated exemption: exit 0
        result = run_checker(corpus, empty, exempted)
        if result.returncode != 0:
            fail(
                f"B6B.4 a dated exemption did not exit 0: rc={result.returncode} "
                f"{result.stderr.strip()}"
            )

        # 5. the checker's own self-test
        result = subprocess.run(
            [sys.executable, "-I", str(CHECKER), "--self-test"],
            cwd=ROOT,
            capture_output=True,
            text=True,
            check=False,
        )
        if result.returncode != 0:
            fail(
                f"B6B.4 the checker self-test did not exit 0: rc={result.returncode} "
                f"{result.stdout.strip()} {result.stderr.strip()}"
            )

    ok(
        "B6B.4",
        "an uncovered delivery exits 1 naming issue, lane and PR; a complete recorded row and a "
        "dated exemption exit 0; an incomplete row exits 1 naming the missing evidence; the "
        "checker self-test exits 0",
    )


def scenario_b6b5() -> None:
    # 1. --check over the committed corpus at HEAD
    result = subprocess.run(
        [sys.executable, "-I", str(CHECKER), "--check"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
    )
    if result.returncode != 0:
        fail(
            f"B6B.5 --check over the committed corpus did not exit 0: rc={result.returncode} "
            f"{result.stdout.strip()} {result.stderr.strip()}"
        )
    if "reconciled" not in result.stdout:
        fail(f"B6B.5 --check printed no reconciliation line: {result.stdout.strip()}")

    # 2. wired into the checks-fast fixture roll-up
    wiring = WIRING.read_text(encoding="utf-8")
    if "bash scripts/ci/tests/project_deliveries_gate.sh" not in wiring:
        fail("B6B.5 scripts/ci/tests/ci_wiring.sh does not call project_deliveries_gate.sh")
    workflow = WORKFLOW.read_text(encoding="utf-8")
    if "bash scripts/ci/tests/ci_wiring.sh" not in workflow:
        fail("B6B.5 the checks-fast job of ci-public.yml does not run scripts/ci/tests/ci_wiring.sh")

    # 3. the harness runs the checker with --check
    harness = (ROOT / HARNESS).read_text(encoding="utf-8")
    if "--check" not in harness or "check-development-project-deliveries.py" not in harness:
        fail("B6B.5 the harness does not invoke the checker with --check")

    # 4. @verify ids audit clean
    audit = subprocess.run(
        [
            sys.executable,
            "-I",
            str(ROOT / "scripts" / "ci" / "verify_id_audit.py"),
            "--fail-on",
            "missing-id",
            "--json",
            str(ROOT / HARNESS),
        ],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
    )
    if audit.returncode != 0:
        fail(
            f"B6B.5 verify_id_audit reported a missing-id: {audit.stdout.strip()} "
            f"{audit.stderr.strip()}"
        )
    ok(
        "B6B.5",
        "python3 -I scripts/check-development-project-deliveries.py --check exits 0 over the "
        "committed corpus, ci_wiring.sh calls the harness, checks-fast runs ci_wiring.sh and "
        "the ids audit clean",
    )


SCENARIOS = {"B6B.4": scenario_b6b4, "B6B.5": scenario_b6b5}
for identifier in ([ONLY] if ONLY else list(SCENARIOS)):
    SCENARIOS[identifier]()
PY
