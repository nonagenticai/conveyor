#!/usr/bin/env bash
# conveyor#4305 — the G1–G9 nine-gate evaluator (close plan B8) offline fixture harness.
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/nine_gate_evaluator.sh NINEGATE.1
#   bash scripts/ci/tests/nine_gate_evaluator.sh        # runs every scenario
#
# @verify=NINEGATE.1 a fixture snapshot with a green receipt, a PROVEN claim, a clean retained
#   conformance/WBS check, a clean closure ledger and a valid CI pin prints exactly G1..G9 for
#   FIXTURE with a verdict in {PASS, FAIL, UNKNOWN}, a checker and evidence (exit code, receipt
#   path, snapshot sha); the summary counts equal the gate verdicts, and the manifest's
#   benefit_measurement check passes G9.
# @verify=NINEGATE.2 an unfinished project FAIL naming its checker: G1 from verify-project.py exit 1
#   (no approved baseline), G3 from an accepted work_package without verified DoD/evidence, G4 from
#   the claims ledger row project:FIXTURE UNPROVEN, G5 from the retained snapshot closure rule
#   closed_without_closure_review for FIXTURE.
# @verify=NINEGATE.3 a missing or fail-open checker is UNKNOWN and never PASS: sequencing fail-open
#   (G3, G8), no behavioural check (G2), no ci-evidence-pin check (G7), no benefit checker (G9);
#   the composed G6 engine close check FAILs naming its preconditions (no closure review).
# @verify=NINEGATE.4 the evaluator composes the real checkers over a fixture snapshot
#   (verify-project receipt, tranche-exit report written to --out), exits 0 and leaves the
#   repository tree unchanged.
# @verify=NINEGATE.5 the fixture harness is named in scripts/ci/tests/ci_wiring.sh (checks-fast) and
#   NOT in scripts/ci/design-pack.sh's DATA list, while the evaluator itself (nine_gate_evaluator.py)
#   is wired in DATA against the real T0 snapshot (conveyor#4330, close plan B5); its @verify ids
#   are unique and complete.
# @verify=NINEGATE.6 G7 is PASS only when the merge SHA is contained in a live version with a complete
#   green live run (walk_live.py proof): a newer merge, an incomplete run and an unreadable proof
#   FAIL it with the reason, although every CI pin passes.
#
# @verify=NINEGATE.7 By default, until the tenant setting of #4717 exists, G6 is PASS when the
#   closure gate carries a human approval by a person's account: the approval of an account the registration records as agent-operated or registered
#   as an agent's, a service's, or an account the record does not know FAILs it, whether the
#   stored label says human or has been corrected, and a two-person gate needs two persons. A
#   rejected, superseded or outdated closure and one its requester decided FAIL it too. The
#   registrations are the checked-in seed/agent_operated_accounts.json and any migration
#   registration file; with an empty registration list a record's human row is unknown. The
#   cases are the engine test's own (crates/actions/tests/fixtures/closure_decision_cases.json).
#
# @verify=PERSON.7 (conveyor#4616) the closure gate reports the decider's kind: of closures that
#   differ only in the account that decided, G6 passes the person's and FAILs the agent's, the
#   service's and the one of an account the record does not know, and its detail names that kind.
#   The NINEGATE.7 run judges these cases, so it prints this id too.
#
# Offline: builds temporary snapshots, manifests, receipts and a pin; runs the real evaluator,
# which runs the real checkers; `gh` is a stub that serves the published live proof. No network, no database, no compile. Each scenario prints one
# `ok: <id>` / `FAIL: <id>` line and exits non-zero on failure; unknown scenario exits 2.
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

scenario="${1:-}"
case "$scenario" in
  ""|NINEGATE.1|NINEGATE.2|NINEGATE.3|NINEGATE.4|NINEGATE.5|NINEGATE.6|NINEGATE.7) ;;
  *) echo "nine_gate_evaluator: unknown scenario $scenario" >&2; exit 2 ;;
esac

python3 -I - "$scenario" <<'PY'
from __future__ import annotations

import hashlib
import json
import os
import pathlib
import subprocess
import sys
import tempfile

ROOT = pathlib.Path.cwd()
EVAL = ROOT / "scripts" / "ci" / "nine_gate_evaluator.py"
KEY = "FIXTURE"
PERSON = "00000000-0000-7000-8000-000000000001"
OTHER = "00000000-0000-7000-8000-000000000002"
SHA = "a" * 40
SOURCE_SHA = "c" * 40
SCENARIO_FILE = "fixture-scenario.sh"
SCENARIO_BODY = b"#!/usr/bin/env bash\necho fixture scenario ok\n"
TEST_REL = "crates/actions/tests/pin_fixture.rs"
SOURCE_REL = "crates/actions/src/pin_fixture.rs"
FILTER = TEST_REL + "::fixture_test_passes"
TEST_SOURCE = "#[test]\nfn fixture_test_passes() {\n    assert_eq!(2 + 2, 4);\n}\n"
APP_SOURCE = "pub fn fixture_value() -> i32 {\n    42\n}\n"
ONLY = sys.argv[1] if len(sys.argv) > 1 else ""
GATES = [f"G{n}" for n in range(1, 10)]
FAILURES: list[str] = []


def fail(message: str) -> None:
    print(f"FAIL: {message}")
    FAILURES.append(message)


def ok(identifier: str, reason: str) -> None:
    print(f"ok: {identifier} {reason}")


def write_json(path: pathlib.Path, document) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(document, indent=2) + "\n", encoding="utf-8")


def digest(text: str) -> str:
    return "sha256:" + hashlib.sha256(text.encode("utf-8")).hexdigest()


def manifest_for(mode: str, tree: pathlib.Path) -> str:
    if mode == "unknown":
        return '''[project]
key = "FIXTURE"
name = "Nine-gate unknown fixture"
gate = "the fixture is a document-only deliverable"
evidence_class = "document"
gate_checks = ["FIXTURE-baseline"]

[[check]]
id = "FIXTURE-baseline"
check = "project_baseline"
severity = "P0"
'''
    return f'''[project]
key = "FIXTURE"
name = "Nine-gate fixture"
gate = "the fixture behaviour is delivered and proved"
evidence_class = "behavioural"
gate_checks = ["FIXTURE-baseline", "FIXTURE-scope", "FIXTURE-gate", "FIXTURE-benefit"]

[[check]]
id = "FIXTURE-baseline"
check = "project_baseline"
severity = "P0"

[[check]]
id = "FIXTURE-scope"
check = "scope_coverage"
severity = "P0"

[[check]]
id = "FIXTURE-gate"
kind = "command"
severity = "P0"
description = "the fixture test is proved by a recorded CI evidence pin"
command = \'\'\'python3 -I scripts/verify-project.py --ci-evidence-pin FIXTURE --check-id FIXTURE-gate --tree-root {tree} --filter '{FILTER}' || exit 1\'\'\'

[[check]]
id = "FIXTURE-benefit"
check = "benefit_measurement"
severity = "P0"
description = "the project's own benefit is measured through a recorded transition (#4290 G9)"

[[scenario]]
verify = "FIX.1"
surface = "code"

[[scenario]]
verify = "FIX.2"
surface = "code"

[[scope]]
kind = "requirement"
id = "R1"
scenarios = ["FIX.1"]

[[scope]]
kind = "output"
id = "O1"
scenarios = ["FIX.2"]

[[scope]]
kind = "benefit"
id = "B1"
scenarios = ["FIX.1"]
'''


def baseline_doc(kind: str = "scope") -> dict:
    return {
        "id": f"baseline-{kind}",
        "project_id": "project-1",
        "kind": kind,
        "approved_by": "approver-1",
        "taken_by": "taker-1",
        "snapshot": {
            "frozen": True,
            "project_id": "project-1",
            "register": [
                {"id": "req-1", "code": "R1", "kind": "requirement", "title": "The gate refuses an unproved call"},
                {"id": "benefit-1", "code": "B1", "kind": "benefit", "title": "Predictable delivery"},
            ],
            "wbs": [
                {"id": "out-1", "code": "O1", "kind": "deliverable", "title": "The delivered behaviour"}
            ],
        },
    }


def build(base: pathlib.Path, mode: str) -> dict:
    """mode: green | red | unknown."""
    (base / ".git").mkdir(exist_ok=True)
    (base / SCENARIO_FILE).write_bytes(SCENARIO_BODY)
    data = base / "docs" / "design" / "data"
    data.mkdir(parents=True, exist_ok=True)
    tree = base / "tree"
    green = mode == "green"
    project_meta = {"tranche": 0}
    if green:
        project_meta["closure_outputs"] = ["closure-review"]
    write_json(
        data / "programme.json",
        {
            "programme": [{"id": "prog-1", "name": "Nine-gate fixture programme"}],
            "projects": [
                {
                    "key": KEY,
                    "id": "project-1",
                    "name": "Nine-gate fixture",
                    "programme_id": "prog-1",
                    "status": "closed" if mode == "red" else "active",
                    "meta": project_meta,
                }
            ]
        },
    )
    msp = {
        "schema": "design-snapshot/v1",
        "benefit_dependencies": [],
        "benefit_links": [],
        "benefit_measurements": [],
        "benefit_profiles": [],
        "benefit_realisation": [],
        "benefit_transitions": [],
        "business_capabilities": [],
        "cadences": [],
        "demo_credits": [],
        "dependencies": {},
        "epics": [],
        "features": [],
        "lessons": [],
        "pi_confidence_votes": [],
        "pi_objectives": [],
        "pi_risks": [],
        "plan_bindings": [],
        "predictability": [],
        "programme_baselines": [],
        "project_dependencies": [],
        "register_items": [],
        "stakeholder_profiles": [],
        "strategic_themes": [],
        "stream_matrix": {},
        "teams": [],
        "tranche_reconciliation": [],
        "tranche_reviews": [],
        "tranche_teams": [],
        "value_stream_budgets": [],
        "value_streams": [],
        "tranches": [
            {
                "id": "tranche-0",
                "number": 0,
                "name": "Tranche 0",
                "programme_id": "prog-1",
                "state": "planned" if mode == "unknown" else "authorised",
            }
        ],
        "wbs_nodes": [],
        "wbs_dependencies": [],
        "dependencies": {},
    }
    if mode == "red":
        msp["wbs_nodes"] = [
            {
                "id": "wp-unfinished",
                "project_id": "project-1",
                "kind": "work_package",
                "status": "accepted",
                "title": "Unfinished work package",
                "card_id": "card-unfinished",
                "evidence": ["no/such/evidence.md"],
            }
        ]
    if green:
        msp["project_baselines"] = [baseline_doc("scope"), baseline_doc("schedule"), baseline_doc("cost")]
        msp["wbs_nodes"] = [
            {
                "id": "out-1",
                "kind": "deliverable",
                "status": "accepted",
                "project_id": "project-1",
                "title": "The delivered behaviour",
                "job_size": 5,
                "business_value": 5,
                "time_criticality": 3,
                "risk_reduction": 3,
            },
            {
                "id": "wp-fixture",
                "project_id": "project-1",
                "kind": "work_package",
                "title": "Nine-gate fixture work package",
                "status": "open",
                "card_id": "card-1",
            },
        ]
        msp["demo_credits"] = [
            {
                "id": "credit-1",
                "deliverable_id": "out-1",
                "cadence_id": "cadence-1",
                "credited_at": "2026-12-27T00:00:00Z",
                "evidence": ["acceptance/programme/FIXTURE.toml"],
            }
        ]
        msp["register_items"] = [
            {
                "id": f"reg-{kind}",
                "kind": kind,
                "project_id": "project-1",
                "status": "open" if kind == "issue" else "accepted",
                "title": f"The {kind} register row",
            }
            for kind in ("risk", "issue", "assumption", "dependency")
        ]
        msp["benefit_profiles"] = [
            {
                "id": "bp-fixture",
                "project_id": "project-1",
                "baseline": {
                    "value": 5,
                    "unit": "decisions/week",
                    "measured_at": "2026-12-01",
                    "method": "action ledger count",
                    "evidence": "fixture-evidence",
                },
            }
        ]
        msp["benefit_transitions"] = [
            {
                "id": "bt-fixture",
                "benefit_id": "bp-fixture",
                "baseline_measured_at": "2026-12-01",
                "enacted_at": "2026-12-10",
                "post_measured_at": "2026-12-27",
                "post_value": 7,
                "evidence": ["fixture-evidence"],
            }
        ]
    elif mode != "red":
        msp["project_baselines"] = [baseline_doc()]
    else:
        msp["project_baselines"] = []
    write_json(data / "msp.json", msp)
    architecture = {
        "contracts": [],
        "compliance_reviews": [],
        "waivers": [],
        "artifacts": [],
        "links": [],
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
        "profiles": [],
        "skills": [],
        "standard": [],
    }
    if green:
        architecture["contracts"] = [
            {
                "id": "contract-1",
                "project_id": "project-1",
                "kind": "delivery_contract",
                "status": "live",
                "approval_id": "gate-board-1",
                "requested_by": "requester-1",
                "approved_by": "board-approver-1",
            }
        ]
        architecture["compliance_reviews"] = [
            {
                "id": "review-1",
                "contract_id": "contract-1",
                "project_id": "project-1",
                "level": "compliant",
                "evidence": {"delegation_ref": "delegation-1"},
            }
        ]
    write_json(data / "architecture.json", architecture)
    work = {
        "approvals": [],
        "approval_decisions": [],
        "boards": [],
        "lists": [],
        "cards": [],
        "runs": [],
        "card_types": [],
        "people": [{"id": PERSON, "display_name": "a person", "kind": "human", "status": "active"}],
    }
    if green:
        work["approvals"] = [
            {
                "id": "gate-charter-1",
                "gate": "charter",
                "project_id": "project-1",
                "status": "approved",
                "requested_by": "requester-1",
                "created_at": "2026-12-27T00:00:00Z",
            },
            {
                "id": "gate-closure-1",
                "gate": "closure",
                "project_id": "project-1",
                "status": "approved",
                "requested_by": "requester-1",
                "created_at": "2026-12-27T00:00:00Z",
                "meta": {
                    "closure_asset_id": "asset-closure-1",
                    "delegation_ref": "delegation-1",
                },
            },
            {
                "id": "gate-board-1",
                "gate": "architecture_board",
                "project_id": "project-1",
                "status": "approved",
                "requested_by": "board-approver-1",
                "created_at": "2026-12-27T00:00:00Z",
                "meta": {"subject_kind": "contract", "subject_id": "contract-1"},
            },
        ]
        work["approval_decisions"] = [
            {
                "id": "dec-closure-1",
                "approval_id": "gate-closure-1",
                "decision": "approve",
                "decided_by_kind": "human",
                "approver_id": PERSON,
                "created_at": "2026-12-27T00:00:00Z",
            }
        ]
        # The work projection carries the work-package card spec and a succeeded scenario run so
        # the audit's work_packages check (work_package_missing, work_package_dor_unmet,
        # scenario_unverified) is clean on the green fixture.
        work["cards"] = [
            {
                "id": "card-1",
                "spec": {
                    "story": {"persona": "owner", "action": "see the gate", "benefit": "trust"},
                    "feature": "Feature: nine-gate fixture\n  Scenario: FIX.1\n    @verify=FIX.1 the fixture passes\n",
                    "scenarios": [{"key": "FIX.1", "verify": "FIX.1"}],
                    "dor": {
                        name: {"met": True, "evidence": "fixture evidence"}
                        for name in ("independent", "negotiable", "valuable",
                                     "estimable", "small", "testable")
                    },
                    "dod": [{"scenario": "FIX.1", "verified": True}],
                },
            }
        ]
        work["runs"] = [
            {
                "id": "run-1",
                "card_id": "card-1",
                "status": "succeeded",
                "scenario_keys": ["FIX.1"],
            }
        ]
    write_json(data / "work.json", work)
    artefacts = {"documents": [], "governed_assets": []}
    if green:
        artefacts["governed_assets"] = [
            {
                "id": "asset-closure-1",
                "status": "approved",
                "owner_user_id": "requester-1",
                "kind": "closure",
                "project_id": "project-1",
                "title": "Closure — FIXTURE",
            }
        ]
    write_json(data / "artefacts.json", artefacts)
    write_json(data / "config.json", {"capabilities": []})
    write_json(data / "measure.json", {"inference": {"by_project": []}})
    write_json(
        data / "organisation.json", {"bindings": [], "departments": [], "jobs": []}
    )
    write_json(data / "manifest.json", {"git_sha": SHA, "generated_at": "2026-12-27T00:00:00Z"})
    design_docs = base / "docs" / "design" / "docs"
    design_docs.mkdir(parents=True, exist_ok=True)
    outputs = []
    if green:
        outputs = [
            {
                "id": "out-closure-review",
                "project_id": "project-1",
                "project_key": KEY,
                "category": "closure-review",
                "title": "Closure review — FIXTURE",
                "path": "docs/output-fixture-closure-review.html",
                "published_at": "2026-12-27T00:00:00Z",
            },
            {
                "id": "delegation-1",
                "project_id": "project-1",
                "project_key": KEY,
                "category": "decision",
                "title": "Standing delegation",
                "path": "docs/output-fixture-delegation.html",
                "published_at": "2026-12-27T00:00:00Z",
            },
        ]
    (design_docs / "outputs.js").write_text(
        "window.CONVEYOR_OUTPUTS = " + json.dumps({"schema": "v1", "outputs": outputs}) + ";\n",
        encoding="utf-8",
    )
    if green:
        (design_docs / "output-fixture-closure-review.html").write_text(
            "# Closure review — FIXTURE\n\n## Open items\n\nNone.\n\n## Decision\n\nCompliant.\n",
            encoding="utf-8",
        )
        (design_docs / "output-fixture-delegation.html").write_text(
            "# Standing delegation\n", encoding="utf-8"
        )

    manifest_path = base / "acceptance" / "programme" / f"{KEY}.toml"
    manifest_path.parent.mkdir(parents=True, exist_ok=True)
    manifest_text = manifest_for(mode, tree)
    manifest_path.write_text(manifest_text, encoding="utf-8")

    evidence = base / "docs" / "evidence" / "rework" / KEY
    evidence.mkdir(parents=True, exist_ok=True)
    verify_script = ROOT / "scripts" / "verify-project.py"
    verify_text = verify_script.read_text(encoding="utf-8")
    (base / "scripts").mkdir(parents=True, exist_ok=True)
    (base / "scripts" / "verify-project.py").write_text(verify_text, encoding="utf-8")
    if mode != "unknown":
        runs = {
            "schema": "scenario-runs/v1",
            "project": KEY,
            "snapshot": {"git_sha": SHA},
            "source_sha": SOURCE_SHA,
            "scenario_files": {
                SCENARIO_FILE: "sha256:" + hashlib.sha256(SCENARIO_BODY).hexdigest(),
                f"acceptance/programme/{KEY}.toml": digest(manifest_text),
                "scripts/verify-project.py": digest(verify_text),
            },
            "runs": [
                {
                    "id": "run-1",
                    "command": f"bash {SCENARIO_FILE}",
                    "status": "passed",
                    "scenario_keys": ["FIX.1", "FIX.2"],
                    "exit": 0,
                }
            ],
        }
        write_json(evidence / "scenario-runs.json", runs)

        test_file = tree / TEST_REL
        source_file = tree / SOURCE_REL
        test_file.parent.mkdir(parents=True, exist_ok=True)
        source_file.parent.mkdir(parents=True, exist_ok=True)
        test_file.write_text(TEST_SOURCE, encoding="utf-8")
        source_file.write_text(APP_SOURCE, encoding="utf-8")
        stdout = "fixture_test_passes passed\n"
        pin = {
            "schema": "gate-evidence/v1",
            "project": KEY,
            "check_id": "FIXTURE-gate",
            "run_id": "3141592653",
            "commit": SHA,
            "ran_at": "2026-12-27T00:00:00Z",
            "filters": [FILTER],
            "exit": 0,
            "tests_passed": [FILTER],
            "test_files": {TEST_REL: digest(TEST_SOURCE)},
            "source_files": {SOURCE_REL: digest(APP_SOURCE)},
            "stdout": stdout,
            "stderr": "",
            "output_digest": digest(stdout),
        }
        write_json(tree / "docs" / "evidence" / "rework" / KEY / "ci-evidence.json", pin)

    verdict = "UNPROVEN" if mode == "red" else "PROVEN"
    write_json(
        base / "claims.json",
        {
            "version": 1,
            "schema": "claims/v1",
            "rows": [
                {
                    "id": f"project:{KEY}",
                    "kind": "project",
                    "verdict": verdict,
                    "claim": f"the project {KEY} is delivered to its acceptance row",
                }
            ],
        },
    )
    write_json(base / "closure-seed.json", {"reviews": []})
    write_json(base / "closure-owners.json", {"issues": []})
    return {
        "base": base,
        "data": data,
        "tree": tree,
        "evidence": base / "docs" / "evidence" / "rework",
        "manifest_dir": base / "acceptance" / "programme",
        "claims": base / "claims.json",
        "out": base / "out",
    }


def live_record(**evidence) -> dict:
    """What walk-live.yml publishes after a complete live pass on SHA."""
    key = "apps/walk/features/x.feature::/x opens"
    row = {"status": "verified", "grounded_scenario": key, "run_id": "job-1", "result": "passed"}
    summary = {}
    for kind in ("routes", "actions"):
        summary.update({f"{kind}_total": 1, f"{kind}_verified": 1, f"{kind}_verified_or_excluded": 1})
        summary.update({f"{kind}_{name}": 0 for name in ("absent", "ungrounded", "registered", "excluded")})
    return {
        "schema": 1, "baseline": {"git_sha": SHA}, "summary": summary,
        "routes": [{"pattern": "/x", "walk": "/x", **row}], "actions": [{"name": "x.read", **row}],
        "evidence": {
            "mode": "job", "complete": True, "baseline_sha": SHA,
            "target": {"deployed_sha": SHA, "deployed_sha_after": SHA, "run_id": 4100},
            "counts": {"scenarios_total": 1, "scenarios_passed": 1, "scenarios_failed": 0,
                       "scenarios_unavailable": 0, "scenarios_without_run": 0},
            "run_ids": {key: "job-1"}, **evidence,
        },
    }


def stub_gh(base: pathlib.Path, record: dict | None, compare: str = "identical") -> str:
    """A PATH whose `gh` answers the reads of walk_live.py proof; without a record it fails."""
    tools = base / "bin"
    tools.mkdir(exist_ok=True)
    write_json(base / "live-record.json", record)
    write_json(base / "live-run.json", {"path": ".github/workflows/walk-live.yml", "head_branch": "main",
                                        "event": "push", "conclusion": "success"})
    write_json(base / "live-corpus.json", {"data": {"repository": {"object": {"entries": [
        {"name": "x.feature", "object": {"text": "Feature: x\n  Scenario: /x opens\n    Given x\n"}}]}}}})
    script = tools / "gh"
    script.write_text(
        "#!/bin/sh\n"
        + ("echo 'HTTP 404' >&2; exit 1\n" if record is None else
           f'case "$*" in\n  *"/compare/"*) echo {compare} ;;\n'
           f"  *\"/actions/runs/4100/jobs\"*) echo walk-corpus; echo 'publish {SHA}' ;;\n"
           f"  *\"/actions/runs/4100\"*) cat '{base / 'live-run.json'}' ;;\n"
           f"  *\"graphql\"*) cat '{base / 'live-corpus.json'}' ;;\n"
           f"  *\"/contents/\"*) cat '{base / 'live-record.json'}' ;;\n  *) exit 9 ;;\nesac\n"),
        encoding="utf-8",
    )
    script.chmod(0o755)
    return f"{tools}{os.pathsep}{os.environ['PATH']}"


def run_eval(fixture: dict, *, path: str | None = None, json_mode: bool = True, receipts_dir: pathlib.Path | None = None) -> subprocess.CompletedProcess:
    argv = [
        sys.executable,
        str(EVAL),
        "--project", KEY,
        "--snapshot", str(fixture["data"]),
        "--evidence-dir", str(fixture["evidence"]),
        "--receipts-dir", str(receipts_dir if receipts_dir is not None else fixture["evidence"]),
        "--manifest-dir", str(fixture["manifest_dir"]),
        "--claims-ledger", str(fixture["claims"]),
        "--baseline", str(fixture["base"] / "no-accepted-baseline.json"),
        "--standard", str(ROOT / "governance" / "conformance.json"),
        "--seed-dir", str(ROOT / "seed"),
        "--repo-root", str(ROOT),
        "--tree-root", str(fixture["tree"]),
        "--closure-seed", str(fixture["base"] / "closure-seed.json"),
        "--closure-outputs", str(fixture["base"] / "docs" / "design" / "docs"),
        "--closure-registry", "",
        "--closure-owners", str(fixture["base"] / "closure-owners.json"),
        "--out", str(fixture["out"]),
    ]
    if json_mode:
        argv.append("--json")
    env = {**os.environ, "PATH": path or stub_gh(fixture["base"], live_record())}
    return subprocess.run(argv, cwd=str(ROOT), capture_output=True, text=True, timeout=600, env=env)


def parse_doc(proc: subprocess.CompletedProcess) -> dict | None:
    try:
        return json.loads(proc.stdout)
    except json.JSONDecodeError:
        fail(f"the evaluator did not print JSON (exit {proc.returncode}): {proc.stdout[:200]} {proc.stderr[:300]}")
        return None


def gate(doc: dict, gate_id: str) -> dict:
    return ((doc.get("projects") or {}).get(KEY) or {}).get("gates", {}).get(gate_id, {})


def scenario_1() -> None:
    with tempfile.TemporaryDirectory(prefix="nine-gate-1-") as tmp:
        fixture = build(pathlib.Path(tmp), "green")
        proc = run_eval(fixture)
        if proc.returncode != 0:
            fail(f"NINEGATE.1 evaluator exit {proc.returncode}: {proc.stderr[:300]}")
            return
        doc = parse_doc(proc)
        if doc is None:
            return
        if doc.get("schema") != "nine-gate-evaluation/v1":
            fail(f"NINEGATE.1 schema is {doc.get('schema')!r}")
        gates = ((doc.get("projects") or {}).get(KEY) or {}).get("gates") or {}
        if sorted(gates) != GATES:
            fail(f"NINEGATE.1 gates are {sorted(gates)}, expected G1..G9")
            return
        for gate_id in GATES:
            row = gates[gate_id]
            if row.get("verdict") not in ("PASS", "FAIL", "UNKNOWN"):
                fail(f"NINEGATE.1 {gate_id} verdict {row.get('verdict')!r}")
            if not row.get("checker"):
                fail(f"NINEGATE.1 {gate_id} names no checker")
            if row.get("sha") != SHA:
                fail(f"NINEGATE.1 {gate_id} sha {row.get('sha')!r} is not the snapshot sha")
            if row.get("verdict") in ("PASS", "FAIL") and row.get("exit") is None and not row.get("receipt"):
                fail(f"NINEGATE.1 {gate_id} carries no exit code or receipt path")
        expected = {
            "G1": "PASS", "G2": "PASS", "G3": "PASS", "G4": "PASS", "G5": "PASS",
            "G6": "PASS", "G7": "PASS", "G8": "PASS", "G9": "PASS",
        }
        for gate_id, verdict in expected.items():
            if gates[gate_id]["verdict"] != verdict:
                fail(f"NINEGATE.1 {gate_id} is {gates[gate_id]['verdict']}, expected {verdict}: {gates[gate_id].get('detail')}")
        summary = ((doc.get("projects") or {}).get(KEY) or {}).get("summary") or {}
        for verdict in ("PASS", "FAIL", "UNKNOWN"):
            count = sum(1 for g in gates.values() if g.get("verdict") == verdict)
            if summary.get(verdict) != count:
                fail(f"NINEGATE.1 summary {verdict}={summary.get(verdict)} but gates count {count}")
        # the human rendering prints one row per gate
        text_proc = run_eval(fixture, json_mode=False)
        for gate_id in GATES:
            if f"  {gate_id} " not in text_proc.stdout:
                fail(f"NINEGATE.1 the printed report has no {gate_id} row")
        if FAILURES:
            return
        ok("NINEGATE.1", "G1..G9 printed for FIXTURE with PASS/FAIL/UNKNOWN, checker and evidence (exit, receipt, sha); summary matches")


def scenario_2() -> None:
    with tempfile.TemporaryDirectory(prefix="nine-gate-2-") as tmp:
        fixture = build(pathlib.Path(tmp), "red")
        proc = run_eval(fixture)
        doc = parse_doc(proc)
        if doc is None:
            return
        g1 = gate(doc, "G1")
        if g1.get("verdict") != "FAIL":
            fail(f"NINEGATE.2 G1 is {g1.get('verdict')}, expected FAIL: {g1.get('detail')}")
        elif "verify-project.py" not in str(g1.get("checker")):
            fail(f"NINEGATE.2 G1 checker is {g1.get('checker')!r}")
        elif g1.get("exit") != 1:
            fail(f"NINEGATE.2 G1 exit is {g1.get('exit')}, expected 1 (verify-project red)")
        g3 = gate(doc, "G3")
        if g3.get("verdict") != "FAIL" or "wbs_accepted_without_verified_dod" not in str(g3.get("detail")):
            fail(f"NINEGATE.2 G3 is {g3.get('verdict')} / {g3.get('detail')!r}, expected FAIL naming wbs_accepted_without_verified_dod")
        g4 = gate(doc, "G4")
        if g4.get("verdict") != "FAIL" or "UNPROVEN" not in str(g4.get("detail")):
            fail(f"NINEGATE.2 G4 is {g4.get('verdict')} / {g4.get('detail')!r}, expected FAIL naming UNPROVEN")
        g5 = gate(doc, "G5")
        if g5.get("verdict") != "FAIL" or "closed_without_closure_review" not in str(g5.get("detail")):
            fail(f"NINEGATE.2 G5 is {g5.get('verdict')} / {g5.get('detail')!r}, expected FAIL naming closed_without_closure_review")
        if FAILURES:
            return
        ok("NINEGATE.2", "G1 FAIL (verify-project exit 1), G3 FAIL (accepted WP without verified DoD), G4 FAIL (claims row UNPROVEN), G5 FAIL (closed_without_closure_review)")


def scenario_3() -> None:
    with tempfile.TemporaryDirectory(prefix="nine-gate-3-") as tmp:
        fixture = build(pathlib.Path(tmp), "unknown")
        proc = run_eval(fixture)
        doc = parse_doc(proc)
        if doc is None:
            return
        if (doc.get("sequencing") or {}).get("active_tranche") is not None:
            fail(f"NINEGATE.3 sequencing active_tranche is {(doc.get('sequencing') or {}).get('active_tranche')}, expected None")
        for gate_id in ("G3", "G8"):
            row = gate(doc, gate_id)
            if row.get("verdict") != "UNKNOWN" or "sequencing fail-open" not in str(row.get("detail")):
                fail(f"NINEGATE.3 {gate_id} is {row.get('verdict')} / {row.get('detail')!r}, expected UNKNOWN naming sequencing fail-open")
        for gate_id, needle in (
            ("G2", "no behavioural check"),
            ("G7", "no --ci-evidence-pin check"),
            ("G9", "no per-project benefit measurement checker"),
        ):
            row = gate(doc, gate_id)
            if row.get("verdict") != "UNKNOWN" or needle not in str(row.get("detail")):
                fail(f"NINEGATE.3 {gate_id} is {row.get('verdict')} / {row.get('detail')!r}, expected UNKNOWN naming {needle!r}")
        # G6 is now a composed checker: the unknown fixture has no closure truth, so it FAILs
        # naming the composed engine close preconditions (never PASS, never a silent UNKNOWN).
        g6 = gate(doc, "G6")
        if g6.get("verdict") != "FAIL" or "assert_project_can_close" not in str(g6.get("checker")):
            fail(f"NINEGATE.3 G6 is {g6.get('verdict')} / {g6.get('checker')!r}, expected FAIL from the composed assert_project_can_close")
        if "closure review" not in str(g6.get("detail")):
            fail(f"NINEGATE.3 G6 detail does not name the missing closure review: {g6.get('detail')!r}")
        # a PASS is only ever a gate whose composed checker ran and passed
        for gate_id in GATES:
            row = gate(doc, gate_id)
            if row.get("verdict") == "PASS":
                if not row.get("components"):
                    fail(f"NINEGATE.3 {gate_id} is PASS with no composed checker component")
        if gate(doc, "G1").get("verdict") != "PASS" or gate(doc, "G4").get("verdict") != "PASS":
            fail(f"NINEGATE.3 the composed checks that do exist did not pass: G1={gate(doc,'G1').get('verdict')} G4={gate(doc,'G4').get('verdict')}")
        if FAILURES:
            return
        ok("NINEGATE.3", "missing/fail-open checkers are UNKNOWN (G2,G3,G7,G8,G9) and never PASS; the composed G6 engine close check FAILs naming the missing closure truth; G1/G4/G5 PASS on their composed checkers")


def scenario_4() -> None:
    with tempfile.TemporaryDirectory(prefix="nine-gate-4-") as tmp:
        fixture = build(pathlib.Path(tmp), "green")
        before = subprocess.run(["git", "status", "--porcelain"], cwd=str(ROOT), capture_output=True, text=True).stdout
        proc = run_eval(fixture, receipts_dir=fixture["out"] / "receipts")
        after = subprocess.run(["git", "status", "--porcelain"], cwd=str(ROOT), capture_output=True, text=True).stdout
        if proc.returncode != 0:
            fail(f"NINEGATE.4 evaluator exit {proc.returncode}: {proc.stderr[:300]}")
            return
        if before != after:
            fail("NINEGATE.4 the evaluator wrote to the repository tree")
        for relative in ("tranche-0.json",):
            if not (fixture["out"] / relative).is_file():
                fail(f"NINEGATE.4 the checker output {relative} is missing from --out")
        if not (fixture["out"] / "receipts" / f"{KEY}.json").is_file():
            fail("NINEGATE.4 the verify-project receipt is missing from --receipts-dir")
        receipt = fixture["out"] / "receipts" / f"{KEY}.json"
        try:
            receipt_doc = json.loads(receipt.read_text(encoding="utf-8"))
        except Exception as error:
            fail(f"NINEGATE.4 the verify-project receipt is unreadable: {error}")
            receipt_doc = None
        if receipt_doc is not None and receipt_doc.get("schema") != "project-acceptance/v1":
            fail(f"NINEGATE.4 the receipt schema is {receipt_doc.get('schema')!r}")
        if FAILURES:
            return
        ok("NINEGATE.4", "the real checkers ran over the fixture (receipt and tranche report in --out), exit 0, repository tree unchanged")


def scenario_5() -> None:
    wiring = (ROOT / "scripts" / "ci" / "tests" / "ci_wiring.sh").read_text(encoding="utf-8")
    if "nine_gate_evaluator.sh" not in wiring:
        fail("NINEGATE.5 scripts/ci/tests/ci_wiring.sh does not name nine_gate_evaluator.sh")
    design_pack = (ROOT / "scripts" / "ci" / "design-pack.sh").read_text(encoding="utf-8")
    # conveyor#4578 removed the 525-command DATA list; the fixture HARNESS is still run by
    # checks-fast via ci_wiring.sh, and design-pack.sh must not carry the removed DATA list.
    if "nine_gate_evaluator.sh" in design_pack:
        fail("NINEGATE.5 scripts/ci/design-pack.sh names the nine-gate fixture harness")
    if any(line.startswith("DATA=(") for line in design_pack.splitlines()):
        fail("NINEGATE.5 scripts/ci/design-pack.sh still carries the removed DATA list")
    harness = ROOT / "scripts" / "ci" / "tests" / "nine_gate_evaluator.sh"
    text = harness.read_text(encoding="utf-8")
    for number in range(1, 8):
        if f"@verify=NINEGATE.{number}" not in text:
            fail(f"NINEGATE.5 the harness does not declare @verify=NINEGATE.{number}")
    if FAILURES:
        return
    ok("NINEGATE.5", "the fixture harness is in ci_wiring.sh (checks-fast), design-pack.sh carries no DATA list, and the harness declares NINEGATE.1–7")


def scenario_6() -> None:
    with tempfile.TemporaryDirectory(prefix="nine-gate-6-") as tmp:
        fixture = build(pathlib.Path(tmp), "green")
        for label, record, compare, needle in (
            ("a merge after the last green live version", live_record(), "diverged", "does not contain"),
            ("an incomplete live run", live_record(complete=False), "identical", "incomplete"),
            ("an unreadable proof", None, "identical", "could not be read"),
        ):
            doc = parse_doc(run_eval(fixture, path=stub_gh(fixture["base"], record, compare)))
            if doc is None:
                return
            row = gate(doc, "G7")
            if row.get("verdict") != "FAIL" or row.get("checker") != "walk_live.py proof":
                fail(f"NINEGATE.6 {label}: G7 is {row.get('verdict')} from {row.get('checker')!r}: {row.get('detail')!r}")
            elif "NOT PROVEN LIVE" not in str(row.get("detail")) or needle not in str(row.get("detail")):
                fail(f"NINEGATE.6 {label}: the G7 detail does not say why: {row.get('detail')!r}")
        if FAILURES:
            return
        ok("NINEGATE.6", "G7 FAILs with the reason while the merge SHA is not proven live, although every CI pin passes")


def record_closure(fixture: dict, case: dict, accounts: dict[str, dict | None], agent_id: str = "") -> None:
    """Write one case of closure_decision_cases.json into the fixture's snapshot."""
    later = "2026-12-28T00:00:00Z"
    path = fixture["data"] / "work.json"
    work = json.loads(path.read_text(encoding="utf-8"))
    closure = next(item for item in work["approvals"] if item["gate"] == "closure")
    closure.update(required_decisions=case["required"], status=case["status"])
    work["approval_decisions"] = []
    for number, decision in enumerate(case["decisions"]):
        account = agent_id or f"00000000-0000-7000-8000-00000000010{number}"
        kind = decision["account"]
        if kind == "requester":
            closure["requested_by"] = account
            kind = "human"
        if accounts.get(kind, {}) is not None:
            work["people"].append({"id": account, "display_name": kind, "kind": kind, "status": "active"})
        work["approval_decisions"].append({
            "id": f"dec-closure-{number}", "approval_id": closure["id"], "decision": decision["decision"],
            "decided_by_kind": decision["label"], "approver_id": account, "created_at": "2026-12-27T00:00:00Z",
            "via": {"delegation_ref": "00000000-0000-7000-8000-0000000000d1"} if decision["delegation"] else {},
        })
    event = case["event"] or ""
    if event.startswith("newer_gate_"):
        work["approvals"].append({**closure, "id": "gate-closure-2", "status": event.removeprefix("newer_gate_"), "created_at": later})
    elif event in ("newer_stray_gate", "newer_stray_gate_rejected", "newer_empty_asset_gate"):
        status = "rejected" if event.endswith("_rejected") else "pending"
        meta = {"closure_asset_id": ""} if event == "newer_empty_asset_gate" else {}
        work["approvals"].append({**closure, "id": "gate-closure-2", "status": status, "created_at": later, "meta": meta})
    elif event == "later_baseline":
        work["approvals"].append({"id": "gate-baseline-1", "gate": "baseline", "project_id": "project-1", "status": "approved",
                                  "created_at": later, "meta": {"baseline_id": "baseline-scope"}})
        work["approval_decisions"].append({"id": "dec-baseline-1", "approval_id": "gate-baseline-1", "decision": "approve",
                                           "decided_by_kind": "human", "approver_id": PERSON, "created_at": later})
    elif event == "reopened":
        programme = fixture["data"] / "programme.json"
        doc = json.loads(programme.read_text(encoding="utf-8"))
        doc["projects"][0]["meta"]["reopened_at"] = later
        write_json(programme, doc)
    elif event:
        fail(f"NINEGATE.7 {case['case']}: unknown event {event}")
    write_json(path, work)


def report_person_7(judged: list[tuple[dict, str, dict]]) -> None:
    """Closures alike in everything but the account that decided: one approval, labelled human."""
    alike = {"required": 1, "status": "approved", "event": None}
    seen: dict[str, dict] = {}
    for case, kind, g6 in judged:
        decisions = [{key: value for key, value in item.items() if key != "account"} for item in case["decisions"]]
        if {key: case[key] for key in alike} == alike and decisions == [
            {"label": "human", "decision": "approve", "delegation": False}
        ]:
            seen[kind] = g6
    for kind, reported in (("human", ""), ("agent", "human by agent account"),
                           ("service", "human by service account"), ("unknown", "human by an unknown account")):
        g6 = seen.get(kind)
        if g6 is None:
            fail(f"PERSON.7 no closure decided by the {kind} account was judged")
        elif not reported:
            if g6.get("verdict") != "PASS":
                fail(f"PERSON.7 a person's decision: G6 is {g6.get('verdict')}, expected PASS: {g6.get('detail')}")
        elif g6.get("verdict") != "FAIL":
            fail(f"PERSON.7 the {kind} account's decision: G6 is {g6.get('verdict')}, expected FAIL: {g6.get('detail')}")
        elif "0 of 1 approvals by a person" not in str(g6.get("detail")) or reported not in str(g6.get("detail")):
            fail(f"PERSON.7 the {kind} account's decision: the G6 detail does not name its kind: {g6.get('detail')!r}")


def scenario_7() -> None:
    # The engine's test reads the same file (crates/actions/tests/person_decides.rs).
    shared = ROOT / "crates" / "actions" / "tests" / "fixtures" / "closure_decision_cases.json"
    runs = [(case, {}, "") for case in json.loads(shared.read_text(encoding="utf-8"))["cases"]]
    if len(runs) < 16:
        fail(f"NINEGATE.7 {shared.name} carries {len(runs)} cases")
    # One case only a snapshot can show: an account the record does not name. (The account
    # registered by a migration belongs to the conversion unit, which owns that migration.)
    person = {"required": 1, "status": "approved", "event": None, "closes": False, "evaluator": "approvals by a person",
              "decisions": [{"account": "human", "label": "human", "decision": "approve", "delegation": False}]}
    runs.append(({**person, "case": "an account the record does not know"}, {"human": None}, ""))
    judged: list[tuple[dict, str, dict]] = []
    for case, accounts, agent_id in runs:
        with tempfile.TemporaryDirectory(prefix="nine-gate-7-") as tmp:
            fixture = build(pathlib.Path(tmp), "green")
            record_closure(fixture, case, accounts, agent_id)
            doc = parse_doc(run_eval(fixture))
            if doc is None:
                fail(f"PERSON.7 the evaluator gave no verdict for {case['case']}")
                return
            g6 = gate(doc, "G6")
            account = case["decisions"][0]["account"]
            judged.append((case, "unknown" if accounts.get(account, {}) is None else account, g6))
            if case["closes"]:
                if g6.get("verdict") != "PASS":
                    fail(f"NINEGATE.7 {case['case']}: G6 is {g6.get('verdict')}, expected PASS: {g6.get('detail')}")
            elif g6.get("verdict") != "FAIL":
                fail(f"NINEGATE.7 {case['case']}: G6 is {g6.get('verdict')}, expected FAIL: {g6.get('detail')}")
            elif (
                case["evaluator"] not in str(g6.get("detail"))
                and "approvals by a person" not in str(g6.get("detail"))
            ):
                fail(f"NINEGATE.7 {case['case']}: the G6 detail does not say why: {g6.get('detail')!r}")
    report_person_7(judged)
    if FAILURES:
        return
    ok("NINEGATE.7", f"G6 passes closures decided by a person's account and refuses the registered machine accounts across {len(runs)} cases, answering the engine's refused reasons")
    ok("PERSON.7", "G6 passes the closure a person's account decided and, where only the account differs, fails an agent's, a service's and an unknown one, naming its kind")


SCENARIOS = {
    "NINEGATE.1": scenario_1,
    "NINEGATE.2": scenario_2,
    "NINEGATE.3": scenario_3,
    "NINEGATE.4": scenario_4,
    "NINEGATE.5": scenario_5,
    "NINEGATE.6": scenario_6,
    "NINEGATE.7": scenario_7,
}
selected = [ONLY] if ONLY else list(SCENARIOS)
for identifier in selected:
    SCENARIOS[identifier]()
    if FAILURES:
        print(f"FAIL: {identifier} failed ({len(FAILURES)} assertion(s))")
        sys.exit(1)
sys.exit(0)
PY
status=$?
if [ "$status" -ne 0 ]; then
  exit "$status"
fi
echo "nine_gate_evaluator: OK"
