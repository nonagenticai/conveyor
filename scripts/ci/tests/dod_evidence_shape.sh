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
# pack required). The fixture project passes all nine gates, so only the row under test varies:
#   accepted evidence -> exit 0 and nine PASS verdicts;
#   refused evidence  -> exactly the blocking exit 1 (#4677 UNLOCK.4), with the expected G3 verdict
#                        and detail, the other eight gates PASS, a summary that counts the verdicts,
#                        and no other word on stderr. A crash, a usage error, a wrong exit code or a
#                        false verdict elsewhere is never a refusal; DODEV.1 proves that with
#                        evaluators that crash or misreport.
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
from collections import Counter
from pathlib import Path

ROOT = Path(sys.argv[1]).resolve()
CASE = sys.argv[2]
TMP = Path(sys.argv[3])
RULE = "wbs_accepted_without_verified_dod"
EVAL = ROOT / "scripts" / "ci" / "nine_gate_evaluator.py"
sys.dont_write_bytecode = True
# The fixture project shared by the evaluator harnesses: scripts/ci/tests/nine_gate_fixture.py.
sys.path.insert(0, str(ROOT / "scripts" / "ci" / "tests"))
from nine_gate_fixture import KEY, build, run_eval, write_json  # noqa: E402

GATES = [f"G{n}" for n in range(1, 10)]
BLOCKED = 1  # the evaluator's exit when a gate is FAIL or UNKNOWN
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
    raise SystemExit(message)


def require(condition: bool, message: str) -> None:
    if not condition:
        fail(message)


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
) -> dict:
    """The nine-gate green project, with its work package accepted on the evidence under test."""
    fixture = build(base, "green")
    msp = json.loads((fixture["data"] / "msp.json").read_text(encoding="utf-8"))
    work = json.loads((fixture["data"] / "work.json").read_text(encoding="utf-8"))
    package = next(node for node in msp["wbs_nodes"] if node["kind"] == "work_package")
    package["status"] = "accepted"
    package["card_id"] = CARD
    package["evidence"] = ["docs/SPEC.md"] if node_evidence is None else node_evidence
    work["cards"] = [{"id": CARD, "spec": spec(dod_evidence, verified)}]
    work["runs"] = [REAL_RUN] if runs is None else runs
    work["run_steps"] = [REAL_STEP] if run_steps is None else run_steps
    for name in absent:
        (msp if name in msp else work).pop(name)
    for name in null:
        (msp if name in msp else work)[name] = None
    write_json(fixture["data"] / "msp.json", msp)
    write_json(fixture["data"] / "work.json", work)
    return fixture


def run_snapshot(
    name: str,
    want: str,
    repo_root: Path = ROOT,
    evaluator: Path = EVAL,
    also: dict[str, str] | None = None,
    **kwargs,
) -> str:
    """Evaluate one snapshot; require the G3 verdict `want` and the exit code it stands for.

    Returns the G3 detail. PASS needs exit 0; FAIL or UNKNOWN needs the blocking exit. Every other
    gate must PASS, except those `also` names with their verdict (a projection G3 reads and another
    gate reads too). The summary must count the verdicts, and stderr must hold one line per
    blocking gate and nothing else, so a crash note cannot hide beside a report.
    """
    proc = run_eval(snapshot(TMP / name, **kwargs), repo_root=repo_root, evaluator=evaluator)
    said = f"{proc.stdout[:300]}{proc.stderr[-600:]}"
    require("Traceback" not in proc.stderr, f"{name}: the evaluator crashed: {said}")
    code = 0 if want == "PASS" else BLOCKED
    require(
        proc.returncode == code,
        f"{name}: evaluator exit {proc.returncode}, expected {code} for G3 {want}: {said}",
    )
    try:
        project = json.loads(proc.stdout)["projects"][KEY]
        gates = project["gates"]
    except (json.JSONDecodeError, KeyError, TypeError):
        fail(f"{name}: evaluator did not print the project's gates: {said}")
    require(sorted(gates) == GATES, f"{name}: evaluator printed gates {sorted(gates)}")
    verdict, detail = str(gates["G3"].get("verdict")), str(gates["G3"].get("detail"))
    require(verdict == want, f"{name}: expected G3 {want} ({RULE}), got {verdict}: {detail}")
    verdicts = {gate: str(row.get("verdict")) for gate, row in gates.items()}
    expected = {gate: "PASS" for gate in GATES} | {"G3": want} | (also or {})
    require(verdicts == expected, f"{name}: gate verdicts {verdicts}, expected {expected}")
    counts = {verdict: n for verdict, n in project.get("summary", {}).items() if n}
    require(
        counts == dict(Counter(verdicts.values())),
        f"{name}: the summary {counts} does not count the verdicts {verdicts}",
    )
    blocking = [gate for gate in GATES if verdicts[gate] != "PASS"]
    said_lines = proc.stderr.splitlines()
    named = [
        gate
        for line in said_lines
        for gate in blocking
        if line.startswith(f"nine_gate_evaluator: FAILED {KEY} {gate} {verdicts[gate]}: ")
    ]
    require(
        named == blocking and len(said_lines) == len(blocking),
        f"{name}: stderr is not one line per blocking gate {blocking}: {said}",
    )
    return detail


def expect_absent(name: str, **kwargs) -> None:
    run_snapshot(name, "PASS", **kwargs)


def expect_refused(name: str, needle: str, want: str = "FAIL", **kwargs) -> None:
    detail = run_snapshot(name, want, **kwargs)
    require(RULE in detail, f"{name}: G3 detail does not name {RULE}: {detail}")
    require(needle in detail, f"{name}: G3 detail does not name {needle!r}: {detail}")


def expect_harness_red(name: str, needle: str, evaluator_source: str, check, **kwargs) -> None:
    """`check` must go red, saying `needle`, when the evaluator is replaced by this source."""
    evaluator = TMP / f"{name}.py"
    evaluator.write_text(evaluator_source, encoding="utf-8")
    try:
        check(name, evaluator=evaluator, **kwargs)
    except SystemExit as red:
        require(needle in str(red), f"{name}: red for another reason than {needle!r}: {red}")
        return
    fail(f"{name}: the harness accepted an evaluator that crashed or misreported")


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
            detail = run_snapshot(
                f"no-{name}-{how}",
                "UNKNOWN",
                # G6 reads the accepted deliverables from the same projection.
                also={"G6": "FAIL"} if name == "wbs_nodes" else None,
                dod_evidence=cite(run="run-1"),
                **{how: (name,)},
            )
            require(
                f"the snapshot carries no {name} projection" in detail,
                f"no-{name}-{how}: G3 detail does not name {name}: {detail}",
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

    # A crash also exits 1, so the exit code alone never proves a refusal. Each evaluator below is
    # the real one, broken in one way; the harness must go red and say why.
    broken = f"""import importlib.util, sys
spec = importlib.util.spec_from_file_location("evaluator", {str(EVAL)!r})
evaluator = importlib.util.module_from_spec(spec)
sys.modules["evaluator"] = evaluator
spec.loader.exec_module(evaluator)
"""
    boom = "def boom(args):\n    raise RuntimeError('fixture crash')\n"
    forged = dict(dod_evidence=cite(run="run-missing"))
    unknown_run = "that is not in the snapshot's runs"

    def refused(name: str, **kwargs) -> None:
        expect_refused(name, unknown_run, **kwargs)

    # Unbroken, the same wrapper is accepted: the reds below come from the break alone.
    wrapper = TMP / "wrapper-unbroken.py"
    wrapper.write_text(broken + "sys.exit(evaluator.main())\n", encoding="utf-8")
    refused("wrapper-unbroken-refused", evaluator=wrapper, **forged)
    expect_absent("wrapper-unbroken-valid", evaluator=wrapper, dod_evidence=cite(run="run-1"))

    crash = broken + boom + "evaluator.evaluate = boom\nsys.exit(evaluator.main())\n"
    expect_harness_red("crash-refused", "the evaluator crashed", crash, refused, **forged)
    expect_harness_red(
        "crash-valid", "the evaluator crashed", crash, expect_absent, dod_evidence=cite(run="run-1")
    )
    expect_harness_red(
        "crash-after-the-report",
        "the evaluator crashed",
        broken + boom + "evaluator.main()\nboom(None)\n",
        refused,
        **forged,
    )
    for code in (0, 2, 3):
        expect_harness_red(
            f"refused-exit-{code}",
            f"evaluator exit {code}, expected 1",
            broken + f"evaluator.main()\nsys.exit({code})\n",
            refused,
            **forged,
        )
    expect_harness_red(
        "valid-exit-1",
        "evaluator exit 1, expected 0",
        broken + "evaluator.main()\nsys.exit(1)\n",
        expect_absent,
        dod_evidence=cite(run="run-1"),
    )
    # A report that is right about G3 and wrong elsewhere is not a refusal either.
    def misreport(edit: str) -> str:
        return (
            broken
            + "real = evaluator.evaluate\n"
            + "def evaluate(*args, **kwargs):\n"
            + "    doc, code = real(*args, **kwargs)\n"
            + f"    project = doc['projects'][{KEY!r}]\n"
            + f"    {edit}\n"
            + "    return doc, code\n"
            + "evaluator.evaluate = evaluate\nsys.exit(evaluator.main())\n"
        )

    expect_harness_red(
        "false-fail-on-g7",
        "gate verdicts",
        misreport("project['gates']['G7']['verdict'] = 'FAIL'"),
        refused,
        **forged,
    )
    for check_name, check, kwargs in (
        ("refused", refused, forged),
        ("valid", expect_absent, dict(dod_evidence=cite(run="run-1"))),
    ):
        expect_harness_red(
            f"false-summary-{check_name}",
            "does not count the verdicts",
            misreport("project['summary'] = {'PASS': 7, 'FAIL': 2, 'UNKNOWN': 0}"),
            check,
            **kwargs,
        )
        expect_harness_red(
            f"crash-note-{check_name}",
            "stderr is not one line per blocking gate",
            broken
            + "code = evaluator.main()\n"
            + "print('thread main crashed', file=sys.stderr)\nsys.exit(code)\n",
            check,
            **kwargs,
        )
    expect_harness_red(
        "silent-exit-1", "did not print the project's gates", "raise SystemExit(1)\n", refused, **forged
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
            # No quotes in the name: it is a directory, and the fixture's `gh` reads it in a shell.
            f"verified-{type(value).__name__}-{value}",
            "is not verified",
            dod_evidence=cite(run="run-1"),
            verified=value,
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
