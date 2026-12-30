#!/usr/bin/env bash
# Scenario harness for conveyor#4543 — the live nine-gate evaluator's G3
# (`wbs_accepted_without_verified_dod`) accepts a verified work-package DoD row only when it cites
# a real recorded run of the package's own scenario (owner ruling 2026-12-30): a succeeded run or
# step of the card, at the current spec version, that executed a step. Missing run or step data is
# UNKNOWN, and the WBS-node evidence path rule stays intact.
#
# @verify=DODEV.1 a run_id passes G3 only for a succeeded same-card run that carries the scenario and executed a succeeded step; an empty run, a run whose step belongs to another run, a run with only failed or control-flow steps, and unknown, failed, other-card, stale-spec and wrong-scenario runs FAIL with a named detail; a snapshot without runs or run_steps is UNKNOWN
# @verify=DODEV.2 a step_id passes G3 only for a succeeded executing step of such a run that carries the scenario; a proof_id or a string path is never a recorded run and FAILs
# @verify=DODEV.3 the live evaluator's own fixture harness stays green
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
PROOF = "11111111-1111-4111-8111-111111111111"


def run_row(run_id: str, *, card=CARD, status="succeeded", keys=(KEY_SCENARIO,), version=1) -> dict:
    return {
        "id": run_id,
        "card_id": card,
        "status": status,
        "scenario_keys": list(keys),
        "work_package_spec_version": version,
    }


def step_row(step_id: str, run_id: str, *, status="succeeded", keys=(), action="agent.run") -> dict:
    return {
        "id": step_id,
        "run_id": run_id,
        "status": status,
        "action": action,
        "scenario_keys": list(keys),
    }


# A real run of the scenario. Every refusal below keeps it in the snapshot, so the refusal can only
# come from the row's own citation.
REAL_RUN = run_row("run-1")
REAL_STEP = step_row("step-1", "run-1", keys=[KEY_SCENARIO])


def fail(message: str) -> None:
    print(message, file=sys.stderr)
    raise SystemExit(1)


def require(condition: bool, message: str) -> None:
    if not condition:
        fail(message)


def write(path: Path, value) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value), encoding="utf-8")


def spec(dod_evidence) -> dict:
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
    dod_evidence,
    node_evidence: list | None = None,
    runs: list | None = None,
    run_steps: list | None = None,
    absent: tuple = (),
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
    work = {
        "cards": [{"id": CARD, "spec": spec(dod_evidence)}],
        "runs": [REAL_RUN] if runs is None else runs,
        "run_steps": [REAL_STEP] if run_steps is None else run_steps,
    }
    for name in absent:
        del work[name]
    write(snap / "work.json", work)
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


def expect_refused(name: str, needle: str, want: str = "FAIL", **kwargs) -> None:
    verdict, detail = run_snapshot(name, **kwargs)
    require(verdict == want, f"{name}: expected G3 {want} ({RULE}), got {verdict}: {detail}")
    require(RULE in detail, f"{name}: G3 detail does not name {RULE}: {detail}")
    require(needle in detail, f"{name}: G3 detail does not name {needle!r}: {detail}")


def cite(**reference) -> list:
    return [{"scenario": KEY_SCENARIO, **reference}]


def refuse_run(name: str, needle: str, run: dict, steps: list) -> None:
    """The row cites `run` beside a real run; the detail must name the cited run."""
    expect_refused(
        name,
        f"cites run {run['id']!r} {needle}",
        dod_evidence=cite(run_id=run["id"]),
        runs=[REAL_RUN, run],
        run_steps=[REAL_STEP, *steps],
    )


def refuse_step(name: str, needle: str, step: dict, *runs: dict, **reference) -> None:
    expect_refused(
        name,
        needle,
        dod_evidence=cite(step_id=step["id"], **reference),
        runs=[REAL_RUN, *runs],
        run_steps=[REAL_STEP, step],
    )


if CASE == "DODEV.1":
    expect_absent("run-valid", dod_evidence=cite(run_id="run-1"))
    # The run plan carries the scenario and its steps declare none: the live workflow-run shape.
    expect_absent(
        "run-valid-undeclared-step",
        dod_evidence=cite(run_id="run-1"),
        run_steps=[step_row("step-1", "run-1")],
    )
    expect_absent(
        "run-valid-after-retry",
        dod_evidence=cite(run_id="run-1", step_id=None, proof_id=None),
        run_steps=[step_row("step-0", "run-1", status="failed", keys=[KEY_SCENARIO]), REAL_STEP],
    )
    expect_absent(
        "run-verify-alias",
        dod_evidence=[{"scenario": VERIFY, "run_id": "run-1"}],
        runs=[run_row("run-1", keys=[VERIFY])],
    )

    empty = run_row("run-empty")
    refuse_run("run-empty", "that executed nothing: it has no recorded step", empty, [])
    refuse_run(
        "run-step-of-another-run",
        "that executed nothing: it has no recorded step",
        empty,
        [step_row("step-x", "run-1", keys=[KEY_SCENARIO])],
    )
    # Without the real run, neither the citation nor the scenario itself is satisfied.
    expect_refused(
        "run-empty-alone",
        "has no succeeded scenario run",
        dod_evidence=cite(run_id="run-empty"),
        runs=[empty],
        run_steps=[],
    )
    for status in ("failed", "skipped", "running"):
        refuse_run(
            f"run-step-{status}",
            "that has no succeeded executing step",
            empty,
            [step_row("step-x", "run-empty", status=status, keys=[KEY_SCENARIO])],
        )
    refuse_run(
        "run-only-control-flow",
        "that has no succeeded executing step",
        empty,
        [step_row("step-x", "run-empty", action="condition")],
    )
    refuse_run(
        "run-scenario-step-failed",
        "whose steps for the scenario did not succeed",
        empty,
        [
            step_row("step-x", "run-empty", keys=["another-scenario"]),
            step_row("step-y", "run-empty", status="failed", keys=[KEY_SCENARIO]),
        ],
    )

    def refuse_executed_run(name: str, needle: str, run: dict) -> None:
        refuse_run(name, needle, run, [step_row("step-x", run["id"], keys=[KEY_SCENARIO])])

    refuse_executed_run("run-failed", "whose status is failed", run_row("run-x", status="failed"))
    refuse_executed_run("run-other-card", "that belongs to card", run_row("run-x", card="card-2"))
    refuse_executed_run("run-stale-spec", "pinned to spec version 2", run_row("run-x", version=2))
    refuse_executed_run("run-unpinned", "pinned to spec version None", run_row("run-x", version=None))
    refuse_executed_run(
        "run-wrong-scenario", "whose scenario_keys do not carry", run_row("run-x", keys=["other"])
    )
    expect_refused(
        "run-unknown", "that is not in the snapshot's runs", dod_evidence=cite(run_id="run-missing")
    )

    for name in ("run_steps", "runs"):
        expect_refused(
            f"no-{name}-projection",
            f"but the snapshot carries no {name} projection",
            want="UNKNOWN",
            dod_evidence=cite(run_id="run-1"),
            absent=(name,),
        )
    # A definite refusal is not softened to UNKNOWN by the missing step data.
    expect_refused(
        "no-steps-projection-forged-run",
        "that is not in the snapshot's runs",
        dod_evidence=cite(run_id="run-missing"),
        absent=("run_steps",),
    )

elif CASE == "DODEV.2":
    expect_absent("step-valid", dod_evidence=cite(step_id="step-1"))
    expect_absent("step-valid-with-run", dod_evidence=cite(step_id="step-1", run_id="run-1"))

    keyed = {"keys": [KEY_SCENARIO]}
    refuse_step("step-failed", "status is failed", step_row("step-x", "run-1", status="failed", **keyed))
    refuse_step(
        "step-control-flow", "control-flow node", step_row("step-x", "run-1", action="loop", **keyed)
    )
    refuse_step(
        "step-wrong-scenario",
        "scenario_keys do not carry",
        step_row("step-x", "run-1", keys=["another-scenario"]),
    )
    refuse_step("step-orphan", "is not in the snapshot's runs", step_row("step-x", "run-gone", **keyed))
    refuse_step(
        "step-of-another-run",
        "that belongs to run 'run-2', not 'run-1'",
        step_row("step-x", "run-2", **keyed),
        run_row("run-2"),
        run_id="run-1",
    )
    for name, needle, run in (
        ("failed-run", "whose status is failed", run_row("run-x", status="failed")),
        ("other-card", "that belongs to card", run_row("run-x", card="card-2")),
        ("stale-spec", "pinned to spec version 2", run_row("run-x", version=2)),
    ):
        refuse_step(f"step-{name}", needle, step_row("step-x", "run-x", **keyed), run)
    expect_refused(
        "step-unknown",
        "that is not in the snapshot's run steps",
        dod_evidence=cite(step_id="step-missing"),
    )
    for name in ("run_steps", "runs"):
        expect_refused(
            f"step-no-{name}-projection",
            f"but the snapshot carries no {name} projection",
            want="UNKNOWN",
            dod_evidence=cite(step_id="step-1"),
            absent=(name,),
        )

    certificate = "is a certificate and not a recorded run"
    expect_refused("proof-uuid", certificate, dod_evidence=cite(proof_id=PROOF))
    expect_refused("proof-with-run", certificate, dod_evidence=cite(proof_id=PROOF, run_id="run-1"))
    expect_refused(
        "string-path", "not a recorded run or step", dod_evidence=["docs/SPEC.md"]
    )
    expect_refused("path-object", "no run_id or step_id", dod_evidence=cite(path="docs/SPEC.md"))
    expect_refused(
        "path-beside-forged-run",
        "that is not in the snapshot's runs",
        dod_evidence=cite(path="docs/SPEC.md", run_id="run-missing"),
    )
    expect_refused("empty-evidence", "carries no evidence", dod_evidence=[])
    expect_refused(
        "mismatched-scenario",
        "evidence for scenario 'another-scenario'",
        dod_evidence=[{"scenario": "another-scenario", "run_id": "run-1"}],
    )
    expect_refused(
        "unnamed-scenario", "evidence for scenario ''", dod_evidence=[{"run_id": "run-1"}]
    )

elif CASE == "DODEV.3":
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

elif CASE == "DODEV.4":
    good_dod = cite(run_id="run-1")
    expect_refused(
        "node-evidence-outside",
        "lies outside the tree",
        dod_evidence=good_dod,
        node_evidence=["/tmp/outside-dod.json"],
    )
    expect_refused(
        "node-evidence-missing",
        "is not a path in the tree",
        dod_evidence=good_dod,
        node_evidence=["docs/evidence/not-in-the-tree.md"],
    )
    expect_refused(
        "node-evidence-empty",
        "no evidence path recorded in the tree",
        dod_evidence=good_dod,
        node_evidence=[],
    )
    expect_refused(
        "node-evidence-engine-shape",
        "no evidence path recorded in the tree",
        dod_evidence=good_dod,
        node_evidence=cite(run_id="run-1"),
    )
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
  run_case DODEV.1 "run_id evidence accepted only for a same-card run that executed the scenario; missing step data is UNKNOWN"
fi
if [ "$only" = "all" ] || [ "$only" = "DODEV.2" ]; then
  run_case DODEV.2 "step_id evidence accepted only for an executed step; proof_id and path evidence refused"
fi
if [ "$only" = "all" ] || [ "$only" = "DODEV.3" ]; then
  run_case DODEV.3 "the live evaluator harness stays green"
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
