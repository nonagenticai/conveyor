#!/usr/bin/env bash
# Scenario harness for conveyor#4543 — the live nine-gate evaluator's G3
# (`wbs_accepted_without_verified_dod`) accepts the engine's verified work-package DoD
# evidence shape `{scenario, run_id|step_id|proof_id}` only when its reference resolves
# against the snapshot's work runs and run steps, and keeps the WBS-node evidence path rule
# intact.
#
# @verify=DODEV.1 a verified DoD row carrying a succeeded same-card run's run_id passes G3; unknown, failed, other-card and wrong-scenario run references still FAIL with a named detail
# @verify=DODEV.2 a verified DoD row carrying a succeeded same-card step's step_id passes G3; unknown, failed, other-card and wrong-scenario step references still FAIL with a named detail, and proof_id requires a UUID
# @verify=DODEV.3 the live evaluator's own fixture harness stays green with the new fixtures and the evaluator declares the DoD evidence helpers
# @verify=DODEV.4 the WBS-node evidence path rule is not weakened by the DoD evidence change
#
# Runnable scenarios drive the live evaluator over throwaway snapshots (no network, no design
# pack required) and check the G3 `wbs_accepted_without_verified_dod` verdict and detail.
#
# Usage: bash scripts/ci/tests/dod_evidence_shape.sh [DODEV.1|DODEV.2|DODEV.3|DODEV.4|all]
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-all}"
case "$only" in
  all|DODEV.1|DODEV.2|DODEV.3|DODEV.4) ;;
  *) echo "dod_evidence_shape.sh: unknown argument: $only (want DODEV.1..DODEV.4 or all)" >&2; exit 2 ;;
esac

TMP="$(mktemp -d "${TMPDIR:-/tmp}/dod-evidence-shape.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT

cat > "$TMP/check.py" <<'PY'
from __future__ import annotations

import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(sys.argv[1]).resolve()
CASE = sys.argv[2]
TMP = Path(sys.argv[3])
RULE = "wbs_accepted_without_verified_dod"
EVAL = ROOT / "scripts" / "ci" / "nine_gate_evaluator.py"
KEY = "A"
KEY_SCENARIO = "fixture-scenario"
VERIFY = "FIX.1"
CARD = "card-1"


def fail(message: str) -> None:
    print(message, file=sys.stderr)
    raise SystemExit(1)


def require(condition: bool, message: str) -> None:
    if not condition:
        fail(message)


def write(path: Path, value) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value), encoding="utf-8")


def spec(dod_evidence: list) -> dict:
    return {
        "story": {
            "persona": "a fixture reader",
            "action": "read a fixture DoD row",
            "benefit": "a verified fixture",
        },
        "feature": (
            "Feature: fixture\n\n"
            f"  @verify={VERIFY}\n"
            "  Scenario: fixture scenario\n"
            "    Given a fixture\n    When it runs\n    Then it passes\n"
        ),
        "scenarios": [
            {
                "key": KEY_SCENARIO,
                "name": "fixture scenario",
                "verify": VERIFY,
                "given": ["a fixture"],
                "when": ["it runs"],
                "then": ["it passes"],
            }
        ],
        "dor": {
            criterion: {"met": True, "evidence": f"fixture evidence for {criterion}"}
            for criterion in (
                "independent",
                "negotiable",
                "valuable",
                "estimable",
                "small",
                "testable",
            )
        },
        "dod": [{"scenario": KEY_SCENARIO, "verified": True, "evidence": dod_evidence}],
        "version": 1,
    }


def snapshot(
    base: Path,
    *,
    dod_evidence: list,
    node_evidence: list | None = None,
    runs: list | None = None,
    run_steps: list | None = None,
) -> tuple[Path, Path]:
    snap = base / "snap"
    write(
        snap / "manifest.json",
        {
            "schema": "design-snapshot/v1",
            "git_sha": "test-head",
            "generated_at": "2026-12-29T00:00:00Z",
        },
    )
    write(
        snap / "programme.json",
        {
            "programme": [{"id": "pg1", "name": "fixture", "status": "active"}],
            "projects": [
                {
                    "id": "pA",
                    "key": KEY,
                    "programme_id": "pg1",
                    "status": "active",
                    "created_at": "2026-12-29T00:00:00Z",
                    "meta": {"tranche": 4},
                }
            ],
        },
    )
    write(
        snap / "msp.json",
        {
            "tranches": [
                {
                    "id": "tr-4",
                    "number": 4,
                    "state": "in_review",
                    "entry_criteria": "x",
                    "exit_criteria": "y",
                }
            ],
            "tranche_reviews": [],
            "project_baselines": [],
            "wbs_dependencies": [],
            "dependencies": {},
            "wbs_nodes": [
                {
                    "id": "wp-1",
                    "project_id": "pA",
                    "kind": "work_package",
                    "title": "fixture work package",
                    "status": "accepted",
                    "card_id": CARD,
                    "evidence": (
                        ["docs/SPEC.md"] if node_evidence is None else node_evidence
                    ),
                }
            ],
        },
    )
    write(snap / "artefacts.json", {"governed_assets": [], "documents": []})
    write(
        snap / "architecture.json",
        {
            "profiles": [],
            "standard": [],
            "artifacts": [],
            "links": [],
            "contracts": [],
            "compliance_reviews": [],
            "waivers": [],
            "board": [],
            "board_decisions": [],
            "board_problems": [],
            "iterations": [],
            "maturity": [],
            "maturity_plan": [],
            "nonfunctional_requirements": [],
            "phase_nodes": [],
            "phase_progress": [],
            "principles_catalogs_missing_board_decision": [],
            "skills": [],
        },
    )
    write(snap / "coverage.json", {"projects": []})
    write(
        snap / "work.json",
        {
            "cards": [{"id": CARD, "spec": spec(dod_evidence)}],
            "runs": (
                runs
                if runs is not None
                else [
                    {
                        "id": "run-1",
                        "card_id": CARD,
                        "status": "succeeded",
                        "scenario_keys": [KEY_SCENARIO],
                    }
                ]
            ),
            "run_steps": run_steps if run_steps is not None else [],
        },
    )
    write(base / "claims.json", {"version": 1, "schema": "claims/v1", "rows": []})
    write(base / "closure-seed.json", {"reviews": []})
    write(base / "closure-owners.json", {"issues": []})
    (base / "outputs").mkdir(parents=True, exist_ok=True)
    (base / "evidence").mkdir(parents=True, exist_ok=True)
    (base / "manifests").mkdir(parents=True, exist_ok=True)
    return snap, base / "evidence"


def run_snapshot(name: str, **kwargs) -> tuple[str, str]:
    base = TMP / name
    snap, evidence = snapshot(base, **kwargs)
    proc = subprocess.run(
        [
            sys.executable,
            str(EVAL),
            "--project", KEY,
            "--snapshot", str(snap),
            "--evidence-dir", str(evidence),
            "--receipts-dir", str(evidence),
            "--manifest-dir", str(base / "manifests"),
            "--claims-ledger", str(base / "claims.json"),
            "--standard", str(ROOT / "governance" / "conformance.json"),
            "--seed-dir", str(ROOT / "seed"),
            "--repo-root", str(ROOT),
            "--tree-root", str(ROOT),
            "--closure-seed", str(base / "closure-seed.json"),
            "--closure-outputs", str(base / "outputs"),
            "--closure-registry", "",
            "--closure-owners", str(base / "closure-owners.json"),
            "--out", str(base / "out"),
            "--json",
        ],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
        timeout=300,
    )
    require(
        proc.returncode == 0,
        f"{name}: evaluator exit {proc.returncode}: {proc.stdout[:300]}{proc.stderr[:300]}",
    )
    try:
        doc = json.loads(proc.stdout)
    except json.JSONDecodeError:
        fail(f"{name}: evaluator did not print JSON: {proc.stdout[:300]}{proc.stderr[:300]}")
    gate = ((doc.get("projects") or {}).get(KEY) or {}).get("gates", {}).get("G3", {})
    return str(gate.get("verdict") or ""), str(gate.get("detail") or "")


def expect_absent(name: str, **kwargs) -> None:
    verdict, detail = run_snapshot(name, **kwargs)
    require(
        verdict == "PASS",
        f"{name}: expected G3 PASS (no {RULE}), got {verdict}: {detail}",
    )


def expect_gap(name: str, needle: str, **kwargs) -> None:
    verdict, detail = run_snapshot(name, **kwargs)
    require(
        verdict == "FAIL",
        f"{name}: expected G3 FAIL ({RULE}), got {verdict}: {detail}",
    )
    require(
        RULE in detail,
        f"{name}: G3 detail does not name {RULE}: {detail}",
    )
    require(
        needle in detail,
        f"{name}: G3 detail does not name {needle!r}: {detail}",
    )


if CASE == "DODEV.1":
    expect_absent(
        "run-id-valid",
        dod_evidence=[{"scenario": KEY_SCENARIO, "run_id": "run-1"}],
    )
    expect_absent(
        "run-id-verify-alias",
        dod_evidence=[{"scenario": VERIFY, "run_id": "run-1"}],
        runs=[
            {
                "id": "run-1",
                "card_id": CARD,
                "status": "succeeded",
                "scenario_keys": [VERIFY],
            }
        ],
    )
    expect_gap(
        "run-id-unknown",
        "not in the snapshot's runs",
        dod_evidence=[{"scenario": KEY_SCENARIO, "run_id": "run-missing"}],
    )
    expect_gap(
        "run-id-failed",
        "not succeeded",
        dod_evidence=[{"scenario": KEY_SCENARIO, "run_id": "run-failed"}],
        runs=[
            {
                "id": "run-1",
                "card_id": CARD,
                "status": "succeeded",
                "scenario_keys": [KEY_SCENARIO],
            },
            {
                "id": "run-failed",
                "card_id": CARD,
                "status": "failed",
                "scenario_keys": [KEY_SCENARIO],
            },
        ],
    )
    expect_gap(
        "run-id-other-card",
        "belongs to card",
        dod_evidence=[{"scenario": KEY_SCENARIO, "run_id": "run-other"}],
        runs=[
            {
                "id": "run-1",
                "card_id": CARD,
                "status": "succeeded",
                "scenario_keys": [KEY_SCENARIO],
            },
            {
                "id": "run-other",
                "card_id": "card-other",
                "status": "succeeded",
                "scenario_keys": [KEY_SCENARIO],
            },
        ],
    )
    expect_gap(
        "run-id-wrong-scenario",
        "scenario_keys do not carry",
        dod_evidence=[{"scenario": KEY_SCENARIO, "run_id": "run-other-scenario"}],
        runs=[
            {
                "id": "run-1",
                "card_id": CARD,
                "status": "succeeded",
                "scenario_keys": [KEY_SCENARIO],
            },
            {
                "id": "run-other-scenario",
                "card_id": CARD,
                "status": "succeeded",
                "scenario_keys": ["another-scenario"],
            },
        ],
    )
    print("DODEV.1 run_id evidence accepted only for a succeeded same-card run carrying the scenario")

elif CASE == "DODEV.2":
    step_run = {
        "id": "run-1",
        "card_id": CARD,
        "status": "succeeded",
        "scenario_keys": [KEY_SCENARIO],
    }
    expect_absent(
        "step-id-valid",
        dod_evidence=[{"scenario": KEY_SCENARIO, "step_id": "step-1"}],
        run_steps=[
            {
                "id": "step-1",
                "run_id": "run-1",
                "status": "succeeded",
                "scenario_keys": [KEY_SCENARIO],
            }
        ],
    )
    expect_absent(
        "proof-id-valid",
        dod_evidence=[
            {
                "scenario": KEY_SCENARIO,
                "proof_id": "11111111-1111-4111-8111-111111111111",
            }
        ],
    )
    expect_gap(
        "step-id-unknown",
        "not in the snapshot's run steps",
        dod_evidence=[{"scenario": KEY_SCENARIO, "step_id": "step-missing"}],
    )
    expect_gap(
        "step-id-failed",
        "not succeeded",
        dod_evidence=[{"scenario": KEY_SCENARIO, "step_id": "step-failed"}],
        run_steps=[
            {
                "id": "step-failed",
                "run_id": "run-1",
                "status": "failed",
                "scenario_keys": [KEY_SCENARIO],
            }
        ],
    )
    expect_gap(
        "step-id-run-failed",
        "not succeeded",
        dod_evidence=[{"scenario": KEY_SCENARIO, "step_id": "step-on-failed-run"}],
        runs=[
            {
                "id": "run-1",
                "card_id": CARD,
                "status": "succeeded",
                "scenario_keys": [KEY_SCENARIO],
            },
            {
                "id": "run-failed",
                "card_id": CARD,
                "status": "failed",
                "scenario_keys": [KEY_SCENARIO],
            },
        ],
        run_steps=[
            {
                "id": "step-on-failed-run",
                "run_id": "run-failed",
                "status": "succeeded",
                "scenario_keys": [KEY_SCENARIO],
            }
        ],
    )
    expect_gap(
        "step-id-other-card",
        "belongs to card",
        dod_evidence=[{"scenario": KEY_SCENARIO, "step_id": "step-other"}],
        runs=[
            step_run,
            {
                "id": "run-other",
                "card_id": "card-other",
                "status": "succeeded",
                "scenario_keys": [KEY_SCENARIO],
            },
        ],
        run_steps=[
            {
                "id": "step-other",
                "run_id": "run-other",
                "status": "succeeded",
                "scenario_keys": [KEY_SCENARIO],
            }
        ],
    )
    expect_gap(
        "step-id-wrong-scenario",
        "scenario_keys do not carry",
        dod_evidence=[{"scenario": KEY_SCENARIO, "step_id": "step-wrong"}],
        run_steps=[
            {
                "id": "step-wrong",
                "run_id": "run-1",
                "status": "succeeded",
                "scenario_keys": ["another-scenario"],
            }
        ],
    )
    expect_gap(
        "proof-id-invalid",
        "not a UUID",
        dod_evidence=[{"scenario": KEY_SCENARIO, "proof_id": "not-a-uuid"}],
    )
    expect_gap(
        "proof-id-with-run",
        "a proof_id is exclusive",
        dod_evidence=[
            {
                "scenario": KEY_SCENARIO,
                "proof_id": "11111111-1111-4111-8111-111111111111",
                "run_id": "run-1",
            }
        ],
    )
    expect_gap(
        "empty-evidence",
        "carries no evidence",
        dod_evidence=[],
    )
    expect_gap(
        "mismatched-scenario",
        "cites evidence for scenario",
        dod_evidence=[{"scenario": "another-scenario", "run_id": "run-1"}],
    )
    print("DODEV.2 step_id and proof_id evidence accepted only when genuine")

elif CASE == "DODEV.3":
    evaluator_text = EVAL.read_text(encoding="utf-8")
    for marker in (
        "def _dod_row_evidence_problems(",
        "def _execution_evidence_problems(",
        "def _run_reference_problems(",
        "def _step_reference_problems(",
    ):
        require(marker in evaluator_text, f"the live evaluator lost {marker}")
    harness_text = (ROOT / "scripts" / "ci" / "tests" / "dod_evidence_shape.sh").read_text(
        encoding="utf-8"
    )
    for number in range(1, 5):
        require(
            f"@verify=DODEV.{number}" in harness_text,
            f"the harness does not declare @verify=DODEV.{number}",
        )
    proc = subprocess.run(
        ["bash", "scripts/ci/tests/nine_gate_evaluator.sh"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
        timeout=600,
    )
    require(
        proc.returncode == 0,
        f"nine_gate_evaluator.sh exit {proc.returncode}: {proc.stdout[-1000:]}{proc.stderr[-1000:]}",
    )
    require(
        "nine_gate_evaluator: OK" in proc.stdout,
        f"nine_gate_evaluator.sh did not print OK: {proc.stdout[-1000:]}",
    )
    print("DODEV.3 the live evaluator harness stays green and declares the DoD evidence helpers")

elif CASE == "DODEV.4":
    good_dod = [{"scenario": KEY_SCENARIO, "run_id": "run-1"}]
    expect_gap(
        "node-evidence-outside",
        "lies outside the tree",
        dod_evidence=good_dod,
        node_evidence=["/tmp/outside-dod.json"],
    )
    expect_gap(
        "node-evidence-missing",
        "is not a path in the tree",
        dod_evidence=good_dod,
        node_evidence=["docs/evidence/not-in-the-tree.md"],
    )
    expect_gap(
        "node-evidence-empty",
        "no evidence path recorded in the tree",
        dod_evidence=good_dod,
        node_evidence=[],
    )
    expect_gap(
        "node-evidence-engine-shape",
        "no evidence path recorded in the tree",
        dod_evidence=good_dod,
        node_evidence=[{"scenario": KEY_SCENARIO, "run_id": "run-1"}],
    )
    print("DODEV.4 node evidence path rule still fires on outside-tree, missing and non-path evidence")
else:
    fail(f"unknown case {CASE}")
PY

fail=0
ok() { echo "ok: $1 $2"; }
bad() { echo "FAIL: $1 $2" >&2; fail=1; }

run_case() { # <id> <message>
  local id="$1" message="$2" rc=0 detail=""
  detail="$(python3 -I "$TMP/check.py" "$ROOT" "$id" "$TMP" 2>&1)" || rc=$?
  if [ "$rc" -eq 0 ]; then
    ok "$id" "$message"
  else
    bad "$id" "$message"
    printf '%s\n' "$detail" >&2
  fi
}

if [ "$only" = "all" ] || [ "$only" = "DODEV.1" ]; then
  run_case DODEV.1 "run_id evidence accepted only for a succeeded same-card run carrying the scenario"
fi
if [ "$only" = "all" ] || [ "$only" = "DODEV.2" ]; then
  run_case DODEV.2 "step_id and proof_id evidence accepted only when genuine"
fi
if [ "$only" = "all" ] || [ "$only" = "DODEV.3" ]; then
  run_case DODEV.3 "the live evaluator harness stays green and declares the DoD evidence helpers"
fi
if [ "$only" = "all" ] || [ "$only" = "DODEV.4" ]; then
  run_case DODEV.4 "node evidence path rule still fires on outside-tree, missing and non-path evidence"
fi

if [ "$fail" -ne 0 ]; then
  echo "dod_evidence_shape: FAILED" >&2
  exit 1
fi
if [ "$only" = "all" ]; then
  echo "dod_evidence_shape: OK"
fi
