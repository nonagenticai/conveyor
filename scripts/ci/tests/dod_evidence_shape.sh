#!/usr/bin/env bash
# Scenario harness for conveyor#4543 — the live nine-gate evaluator's G3
# (`wbs_accepted_without_verified_dod`) accepts a verified work-package DoD row only when it cites
# a real recorded run of the package's own scenario (owner rulings 2026-12-30): a succeeded step
# that carries the scenario and was run by a registered scenario executor. Missing data is
# UNKNOWN, and the WBS-node evidence path rule stays intact.
#
# @verify=DODEV.1 a run_id passes G3 only for a succeeded same-card run at the current spec version holding a succeeded registered-executor step that carries the scenario; an empty run, a gate, action-less, control, unregistered, asserted-agent or other-scenario step, another run's step, a failed step, and unknown, failed, other-card, stale-spec and wrong-scenario runs FAIL with a named detail; missing projections or an unreadable executor list are UNKNOWN
# @verify=DODEV.2 a step_id passes G3 only for such a step; a proof_id, a string path, a non-UUID id and a row that is not verified: true FAIL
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
import uuid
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
EXECUTOR = "media.run_gherkin"


def uid(label: str) -> str:
    """The row id a fixture label stands for: recorded ids are UUIDs."""
    return str(uuid.uuid5(uuid.NAMESPACE_URL, label))


def run_row(run_id: str, *, card=CARD, status="succeeded", keys=(KEY_SCENARIO,), version=1) -> dict:
    return {
        "id": uid(run_id),
        "card_id": card,
        "status": status,
        "scenario_keys": list(keys),
        "work_package_spec_version": version,
    }


def step_row(
    step_id: str, run_id: str, *, status="succeeded", keys=(KEY_SCENARIO,), action=EXECUTOR
) -> dict:
    return {
        "id": uid(step_id),
        "run_id": uid(run_id),
        "status": status,
        "action": action,
        "scenario_keys": list(keys),
    }


# A real run of the scenario. Every refusal below keeps it in the snapshot, so the refusal can only
# come from the row's own citation.
REAL_RUN = run_row("run-1")
REAL_STEP = step_row("step-1", "run-1")


def fail(message: str) -> None:
    print(message, file=sys.stderr)
    raise SystemExit(1)


def require(condition: bool, message: str) -> None:
    if not condition:
        fail(message)


def write(path: Path, value) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value), encoding="utf-8")


def spec(dod_evidence, verified) -> dict:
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
        "dod": [{"scenario": KEY_SCENARIO, "verified": verified, "evidence": dod_evidence}],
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
    null: tuple = (),
    verified=True,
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
    msp = {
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
    }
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
        "cards": [{"id": CARD, "spec": spec(dod_evidence, verified)}],
        "runs": [REAL_RUN] if runs is None else runs,
        "run_steps": [REAL_STEP] if run_steps is None else run_steps,
    }
    for name in absent:
        (msp if name in msp else work).pop(name)
    for name in null:
        (msp if name in msp else work)[name] = None
    write(snap / "msp.json", msp)
    write(snap / "work.json", work)
    write(base / "claims.json", {"version": 1, "schema": "claims/v1", "rows": []})
    write(base / "closure-seed.json", {"reviews": []})
    write(base / "closure-owners.json", {"issues": []})
    (base / "outputs").mkdir(parents=True, exist_ok=True)
    (base / "evidence").mkdir(parents=True, exist_ok=True)
    (base / "manifests").mkdir(parents=True, exist_ok=True)
    return snap, base / "evidence"


def run_snapshot(name: str, repo_root: Path = ROOT, **kwargs) -> tuple[str, str]:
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
            "--repo-root", str(repo_root),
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
    """One evidence item; `run` and `step` name fixture labels, anything else is passed through."""
    item = {"scenario": KEY_SCENARIO}
    for name, value in reference.items():
        if name in ("run", "step"):
            item[f"{name}_id"] = uid(value)
        else:
            item[name] = value
    return [item]


def refuse_run(name: str, needle: str, *steps: dict, **run) -> None:
    """The row cites `run-x`, holding `steps`, beside a real run; the detail must name `run-x`."""
    expect_refused(
        name,
        f"cites run {uid('run-x')!r} {needle}",
        dod_evidence=cite(run="run-x"),
        runs=[REAL_RUN, run_row("run-x", **run)],
        run_steps=[REAL_STEP, *steps],
    )


def refuse_step(name: str, needle: str, step: dict, *runs: dict, **reference) -> None:
    expect_refused(
        name,
        needle,
        dod_evidence=cite(step="step-x", **reference),
        runs=[REAL_RUN, *runs],
        run_steps=[REAL_STEP, step],
    )


# Steps that succeeded without a registered executor running the scenario.
NOT_EXECUTED = {
    "gate": {"action": "gate"},
    "start": {"action": "start"},
    "end": {"action": "end"},
    "wait": {"action": "wait"},
    "condition": {"action": "condition"},
    "no-action": {"action": ""},
    "null-action": {"action": None},
    "asserted-agent": {"action": "agent.run"},
    "unregistered": {"action": "cards.get"},
    "chosen-command": {"action": "verify.command"},
}

if CASE == "DODEV.1":
    for action in ("media.run_gherkin", "ci.scenario_attestation"):
        expect_absent(
            f"run-valid-{action}",
            dod_evidence=cite(run="run-1"),
            run_steps=[step_row("step-1", "run-1", action=action)],
        )
    expect_absent(
        "run-valid-after-retry",
        dod_evidence=cite(run="run-1", step_id=None, proof_id=None),
        run_steps=[step_row("step-0", "run-1", status="failed"), REAL_STEP],
    )
    expect_absent(
        "run-cited-by-verify-id", dod_evidence=[{"scenario": VERIFY, "run_id": uid("run-1")}]
    )
    expect_absent(
        "run-valid-beside-refused",
        dod_evidence=cite(run="run-missing") + cite(run="run-1"),
    )

    empty = "that executed nothing: it has no recorded step"
    refuse_run("run-empty", empty)
    refuse_run("run-step-of-another-run", empty, step_row("step-x", "run-1"))
    for label, step in NOT_EXECUTED.items():
        refuse_run(
            f"run-{label}-step",
            f"that did not execute the scenario: step {uid('step-x')!r} whose action "
            f"{step['action']!r} is not a scenario executor",
            step_row("step-x", "run-x", **step),
        )
    # The live workflow shape: one agent step, no keys; the run's own plan names the scenario.
    undeclared = "whose scenario_keys do not carry the scenario"
    for label, step in (
        ("undeclared-agent", {"action": "agent.run", "keys": []}),
        ("undeclared-executor", {"keys": []}),
        ("other-scenario", {"keys": ["another-scenario"]}),
        ("verify-id-only", {"keys": [VERIFY]}),
    ):
        refuse_run(
            f"run-{label}-step",
            f"that did not execute the scenario: step {uid('step-x')!r} {undeclared}",
            step_row("step-x", "run-x", **step),
        )
    for status in ("failed", "skipped", "running"):
        refuse_run(
            f"run-step-{status}",
            f"that did not execute the scenario: step {uid('step-x')!r} whose status is {status}",
            step_row("step-x", "run-x", status=status),
        )
    # One step carries the scenario and another ran the executor: neither is an execution of it.
    refuse_run(
        "run-split-between-steps",
        "that did not execute the scenario",
        step_row("step-x", "run-x", keys=["another-scenario"]),
        step_row("step-y", "run-x", action="agent.run"),
    )

    executed = step_row("step-x", "run-x")
    refuse_run("run-failed", "whose status is failed", executed, status="failed")
    refuse_run("run-other-card", "that belongs to card", executed, card="card-2")
    refuse_run("run-stale-spec", "pinned to spec version 2", executed, version=2)
    refuse_run("run-unpinned", "pinned to spec version None", executed, version=None)
    refuse_run("run-wrong-scenario", "whose scenario_keys do not carry", executed, keys=["other"])
    refuse_run("run-verify-id-only", "whose scenario_keys do not carry", executed, keys=[VERIFY])
    expect_refused(
        "run-unknown", "that is not in the snapshot's runs", dod_evidence=cite(run="run-missing")
    )

    for name in ("run_steps", "runs", "cards", "wbs_nodes"):
        for how in ("absent", "null"):
            verdict, detail = run_snapshot(
                f"no-{name}-{how}", dod_evidence=cite(run="run-1"), **{how: (name,)}
            )
            require(
                verdict == "UNKNOWN" and f"the snapshot carries no {name} projection" in detail,
                f"no-{name}-{how}: expected G3 UNKNOWN naming {name}, got {verdict}: {detail}",
            )
    # A definite refusal is not softened to UNKNOWN by the missing step data.
    expect_refused(
        "no-steps-projection-forged-run",
        "that is not in the snapshot's runs",
        dod_evidence=cite(run="run-missing"),
        absent=("run_steps",),
    )

    # The executor list has one source, the engine's own; a list G3 cannot read is UNKNOWN.
    source = Path("crates/actions/src/scenario_executor.rs")
    listed = (ROOT / source).read_text(encoding="utf-8")
    entry = "    ScenarioExecutor {\n        action: "
    require(entry in listed, f"{source} no longer lists executors in the shape G3 reads")

    def with_executors(name: str, text: str | None) -> Path:
        root = TMP / f"{name}-root"
        (root / source).parent.mkdir(parents=True)
        (root / "docs").mkdir()
        (root / "docs" / "SPEC.md").write_text("fixture\n", encoding="utf-8")
        for module in ("media.rs", "verify.rs", "ci_evidence.rs"):
            path = source.with_name(module)
            (root / path).write_bytes((ROOT / path).read_bytes())
        if text is not None:
            (root / source).write_text(text, encoding="utf-8")
        return root

    for name, text in (
        ("missing", None),
        ("renamed", listed.replace("SCENARIO_EXECUTORS", "EXECUTORS")),
        ("empty", listed.replace("ScenarioExecutor {\n        action", "Other {\n        action")),
        ("computed", listed.replace(entry, "    extra(),\n" + entry, 1)),
        ("unresolved", listed.replace("crate::media::RUN_GHERKIN,", "crate::media::GONE,", 1)),
    ):
        require(text != listed, f"executors-{name}: the fixture edit changed nothing")
        expect_refused(
            f"executors-{name}",
            f"the scenario executors cannot be read from {source}",
            want="UNKNOWN",
            repo_root=with_executors(name, text),
            dod_evidence=cite(run="run-1"),
        )
    # A commented-out executor is not registered.
    start = listed.index(entry)
    end = listed.index("    },\n", start) + len("    },\n")
    removed = "".join("//" + line for line in listed[start:end].splitlines(keepends=True))
    expect_refused(
        "executors-commented-out",
        "whose action 'media.run_gherkin' is not a scenario executor",
        repo_root=with_executors("commented", listed[:start] + removed + listed[end:]),
        dod_evidence=cite(run="run-1"),
        run_steps=[step_row("step-1", "run-1", action="media.run_gherkin")],
    )
    # Only the one module-level list counts. Each decoy still registers media.run_gherkin and
    # stands before a real list that no longer does.
    opening = "pub const SCENARIO_EXECUTORS: &[ScenarioExecutor] = &["
    require(listed.count(opening) == 1, f"{source} no longer has exactly one `{opening}`")
    at = listed.index(opening)
    decoy = listed[at : listed.index("];\n", at) + len("];\n")]
    real = listed[:start] + listed[end:]
    media_step = [step_row("step-1", "run-1", action="media.run_gherkin")]
    expect_refused(
        "executors-second-list",
        f"the scenario executors cannot be read from {source}",
        want="UNKNOWN",
        repo_root=with_executors("second-list", real[:at] + decoy + real[at:]),
        dod_evidence=cite(run="run-1"),
        run_steps=media_step,
    )
    nested = "mod decoy {\n" + "".join("    " + line for line in decoy.splitlines(True)) + "}\n"
    expect_refused(
        "executors-nested-decoy",
        "whose action 'media.run_gherkin' is not a scenario executor",
        repo_root=with_executors("nested-decoy", real[:at] + nested + real[at:]),
        dod_evidence=cite(run="run-1"),
        run_steps=media_step,
    )

elif CASE == "DODEV.2":
    expect_absent("step-valid", dod_evidence=cite(step="step-1"))
    expect_absent("step-valid-with-run", dod_evidence=cite(step="step-1", run="run-1"))
    # As in the engine, a malformed id is absent, so the well-formed run is the citation.
    expect_absent("malformed-step-beside-run", dod_evidence=cite(step_id="step-1", run="run-1"))

    for label, step in NOT_EXECUTED.items():
        refuse_step(
            f"step-{label}",
            f"whose action {step['action']!r} is not a scenario executor",
            step_row("step-x", "run-1", **step),
        )
    refuse_step("step-failed", "status is failed", step_row("step-x", "run-1", status="failed"))
    for label, keys in (("other-scenario", ["another-scenario"]), ("verify-id-only", [VERIFY])):
        refuse_step(
            f"step-{label}",
            "scenario_keys do not carry the scenario",
            step_row("step-x", "run-1", keys=keys),
        )
    refuse_step("step-orphan", "is not in the snapshot's runs", step_row("step-x", "run-gone"))
    refuse_step(
        "step-of-another-run",
        f"that belongs to run {uid('run-2')!r}, not {uid('run-1')!r}",
        step_row("step-x", "run-2"),
        run_row("run-2"),
        run="run-1",
    )
    for name, needle, run in (
        ("failed-run", "whose status is failed", {"status": "failed"}),
        ("other-card", "that belongs to card", {"card": "card-2"}),
        ("stale-spec", "pinned to spec version 2", {"version": 2}),
    ):
        refuse_step(f"step-{name}", needle, step_row("step-x", "run-x"), run_row("run-x", **run))
    expect_refused(
        "step-unknown",
        "that is not in the snapshot's run steps",
        dod_evidence=cite(step="step-missing"),
    )
    for name in ("run_steps", "runs"):
        expect_refused(
            f"step-no-{name}-projection",
            f"but the snapshot carries no {name} projection",
            want="UNKNOWN",
            dod_evidence=cite(step="step-1"),
            absent=(name,),
        )

    certificate = "is a certificate and not a recorded run"
    expect_refused("proof-uuid", certificate, dod_evidence=cite(proof_id=PROOF))
    expect_refused("proof-with-run", certificate, dod_evidence=cite(proof_id=PROOF, run="run-1"))
    expect_refused("string-path", "not a recorded run or step", dod_evidence=["docs/SPEC.md"])
    no_id = "no run_id or step_id that is a UUID"
    expect_refused("path-object", no_id, dod_evidence=cite(path="docs/SPEC.md"))
    expect_refused("malformed-run-id", no_id, dod_evidence=cite(run_id="run-1"))
    expect_refused("numeric-run-id", no_id, dod_evidence=cite(run_id=1))
    expect_refused(
        "path-beside-forged-run",
        "that is not in the snapshot's runs",
        dod_evidence=cite(path="docs/SPEC.md", run="run-missing"),
    )
    expect_refused("empty-evidence", "carries no evidence", dod_evidence=[])
    expect_refused(
        "mismatched-scenario",
        "evidence for scenario 'another-scenario'",
        dod_evidence=[{"scenario": "another-scenario", "run_id": uid("run-1")}],
    )
    expect_refused(
        "unnamed-scenario", "evidence for scenario ''", dod_evidence=[{"run_id": uid("run-1")}]
    )
    for value in (False, None, "false", "true", 1):
        expect_refused(
            f"verified-{value!r}", "is not verified", dod_evidence=cite(run="run-1"), verified=value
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
    good_dod = cite(run="run-1")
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
        node_evidence=cite(run="run-1"),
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
  run_case DODEV.1 "run_id evidence accepted only for a run whose registered executor step ran the scenario; missing data is UNKNOWN"
fi
if [ "$only" = "all" ] || [ "$only" = "DODEV.2" ]; then
  run_case DODEV.2 "step_id evidence accepted only for a registered executor step; proof_id, path and unverified rows refused"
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
