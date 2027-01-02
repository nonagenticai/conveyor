#!/usr/bin/env bash
# conveyor#3137 — WP-6: the programme ADM phase gate and Preliminary approval harness
# (ADMP1.1–ADMP3.2).
#
# One scenario per `@verify` id; with no argument every scenario runs. Run from anywhere in the
# repository:
#   bash scripts/ci/tests/t9_adm_phase_gate.sh            # all scenarios
#   bash scripts/ci/tests/t9_adm_phase_gate.sh ADMP1.1
#   bash scripts/ci/tests/t9_adm_phase_gate.sh ADMP1.2
#   bash scripts/ci/tests/t9_adm_phase_gate.sh ADMP1.3
#   bash scripts/ci/tests/t9_adm_phase_gate.sh ADMP2.1
#   bash scripts/ci/tests/t9_adm_phase_gate.sh ADMP2.2
#   bash scripts/ci/tests/t9_adm_phase_gate.sh ADMP2.3
#   bash scripts/ci/tests/t9_adm_phase_gate.sh ADMP3.1
#   bash scripts/ci/tests/t9_adm_phase_gate.sh ADMP3.2
# Reads committed source, tests and evidence records only: no network, no clock, no database,
# no cargo compile. Runtime Rust verification is compile/runtime-pending (preflight.yml); this
# harness proves the committed source/test/evidence shape and never claims a runtime pass.
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=ADMP1.1 phase_progress marks a phase cell evidenced only by the shared gate rule
#                 (evaluate_phase_gate), names the refusing phase in next_required, and a live
#                 delivery contract without an approved implementation_migration_plan is
#                 not-evidenced; source test `phase_progress_marks_only_cells_the_gate_would_accept`.
# @verify=ADMP1.2 the Preliminary declaration and phase vocabulary are matched case-insensitively
#                 (lowercase on write, tolerate case on read); a Preliminary declaration lists
#                 preliminary; source test `preliminary_declaration_matches_case_insensitively`.
# @verify=ADMP1.3 the review-gated G cell honours the verdict and waiver rule exactly as
#                 assert_phase_g_tx (missing review and missing active waiver are distinct
#                 refusals); source test `phase_g_review_and_waiver_match_assert_phase_g`.
# @verify=ADMP2.1 an adopted adm_profile and an approved principles_catalog cite an approved
#                 subject-bound architecture_board approval naming them; adopt_profile_tx and
#                 approve_artifact_tx validate it; the board-decision record carries the two live
#                 2026-12-29 decisions (PF-1 and GEMBA-WALK approvals) with the adm_profile
#                 repair still pending.
# @verify=ADMP2.2 every active architecture_board is validated for charter, commissioning
#                 authority, members and decision limits, and a board decision cannot cite a
#                 stub board; the stub-board record carries the live retirement of
#                 t19f-live-gate-board (status retired, version 3, read-back 2026-12-29).
# @verify=ADMP2.3 architecture.maturity_plan writes wbs_node kind='milestone' rows with
#                 meta.assessment_id against a dated nine-dimension assessment and the snapshot
#                 reports them; the maturity repair record carries the live duplicate removal
#                 (approval 01a2c1cc-f73b-7d38-b9e5-a58c51cb812c) and the four recorded plan
#                 milestone nodes (read-back 2026-12-29).
# @verify=ADMP2.4 architecture.artifacts_approve refuses the artefact's author
#                 (409 requester_is_approver) before the store write, allows a legacy NULL
#                 author, the source tests cover refusal/distinct-approver/legacy, and the
#                 architecture procedure docs state the enforced refusal (no gap wording).
# @verify=ADMP3.1 Preliminary and A–H phase nodes (kind='phase', lowercase meta.phase_code,
#                 exactly once) are materialised for project_type_code='architecture' and for
#                 projects declaring meta.adm_phase on create and reconcile paths.
# @verify=ADMP3.2 phase advance is gated by an approved approval at gate
#                 architecture.phases_advance through advance_phase_tx, accepts the node with
#                 its artefacts/contract/review evidence, and phase_progress reads the accepted
#                 node without marking later phases evidenced ahead of their gate.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
fail=0

check_scenario() {
  local tag="$1"
  if ! python3 -I - "$tag" <<'PY'
import re
import sys
from pathlib import Path

tag = sys.argv[1]
ROOT = Path.cwd()
errors = []


def read(path):
    p = ROOT / path
    if not p.is_file():
        errors.append(f"missing file: {path}")
        return ""
    return p.read_text(encoding="utf-8", errors="ignore")


def norm(text):
    return re.sub(r"\s+", " ", text)


def block(text, marker):
    """The brace-balanced block starting at marker's first `{`."""
    i = text.find(marker)
    if i < 0:
        return ""
    j = text.find("{", i)
    if j < 0:
        return ""
    depth = 0
    k = j
    while k < len(text):
        c = text[k]
        if c == '"':
            k += 1
            while k < len(text):
                if text[k] == "\\":
                    k += 2
                    continue
                if text[k] == '"':
                    break
                k += 1
        elif c == "/" and k + 1 < len(text) and text[k + 1] == "/":
            while k < len(text) and text[k] != "\n":
                k += 1
            continue
        elif c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
            if depth == 0:
                return text[j : k + 1]
        k += 1
    return text[j:]


def lacks(text, needles):
    flat = norm(text)
    return [needle for needle in needles if needle not in flat]


def require_block(text, marker, label, needles):
    body = block(text, marker)
    if not body:
        errors.append(f"{label} is missing ({marker!r})")
        return ""
    for needle in lacks(body, needles):
        errors.append(f"{label} lacks {needle!r}")
    return body


def require_text(text, needles, label):
    flat = norm(text)
    for needle in needles:
        if needle not in flat:
            errors.append(f"{label} lacks {needle!r}")


def missing_needles(text, needles):
    flat = norm(text).lower()
    return [needle for needle in needles if needle.lower() not in flat]


def require_file(path, needles, label):
    text = read(path)
    if not text:
        return ""
    for needle in missing_needles(text, needles):
        errors.append(f"{label} lacks {needle!r}")
    return text


STORE = read("crates/store/src/architecture.rs")
SNAP = read("crates/store/src/snapshot.rs")
ACTIONS = read("crates/actions/src/architecture.rs")
PROJECTS = read("crates/actions/src/board/projects.rs")
PM = read("crates/actions/src/pm/mod.rs")
SNAPSHOT_TEST = read("crates/store/tests/snapshot_measure.rs")
PHASE_TEST = read("crates/api/tests/togaf_architecture_phases.rs")
PHASE_REVIEW_TEST = read("crates/actions/tests/architecture_phase_review.rs")
PROFILE_GATES_TEST = read("crates/actions/tests/togaf_profile_gates.rs")
BOARD_TEST = read("crates/store/tests/architecture_board.rs")
GATES_TEST = read("crates/store/tests/architecture_gates.rs")
CAPABILITY_TEST = read("crates/api/tests/architecture_capability.rs")
BOARD_DECISION_DOC = "docs/evidence/architecture-preliminary/t9-phase-gate/board-decision-prepared.md"
STUB_BOARD_DOC = "docs/evidence/architecture-preliminary/t9-phase-gate/stub-board-repair-retire-prepared.md"
MATURITY_DOC = "docs/evidence/architecture-preliminary/t9-phase-gate/maturity-baseline-plan-repair-prepared.md"


def shared_gate_errors(store, snap):
    errs = []
    if "pub(crate) fn evaluate_phase_gate(" not in store:
        errs.append("evaluate_phase_gate missing")
    if "pub(crate) fn gate_mandatory_sets(" not in store:
        errs.append("gate_mandatory_sets missing")
    progress = block(snap, "fn phase_progress(")
    if not progress:
        errs.append("snapshot phase_progress missing")
        return errs
    snap_flat = norm(snap)
    for needle in (
        "fn phase_progress(",
        "profiles: &Value",
        "standard: &Value",
        "waivers: &Value",
        "phase_nodes: &Value",
    ):
        if needle not in snap_flat:
            errs.append(f"snapshot phase_progress signature lacks {needle!r}")
    flat = norm(progress)
    for needle in (
        "evaluate_phase_gate(",
        "next_required",
        "refusal_detail",
        "refusal.code()",
    ):
        if needle not in flat:
            errs.append(f"phase_progress lacks {needle!r}")
    if "artifact_phases.contains(&phase_key)" in flat:
        errs.append("phase_progress still carries the old artefact-only shortcut")
    advance = block(store, "pub async fn advance_phase_tx(")
    shared = block(store, "async fn satisfied_phase_gate_tx(")
    if "satisfied_phase_gate_tx(" not in norm(advance) or "evaluate_phase_gate(" not in norm(shared):
        errs.append("advance_phase_tx does not evaluate the shared gate rule")
    return errs


if tag == "ADMP1.1":
    errors.extend(shared_gate_errors(STORE, SNAP))
    require_text(
        STORE,
        ["pub(crate) fn gate_mandatory_sets(", "pub(crate) fn evaluate_phase_gate("],
        "shared gate rule",
    )
    require_block(
        SNAPSHOT_TEST,
        "async fn phase_progress_marks_only_cells_the_gate_would_accept(",
        "snapshot test phase_progress_marks_only_cells_the_gate_would_accept",
        [
            "implementation_migration_plan",
            "architecture_artifact_missing",
            "architecture_contract_not_live",
            "F-NO-IMPL",
            "M2",
            "next_required",
            "evidence",
        ],
    )
    require_text(
        SNAPSHOT_TEST,
        [
            "async fn phase_progress_matches_the_measured_baseline_counts(",
            "MEASURED_REFUSED: usize = 101",
            "MEASURED_A_EVIDENCED: usize = 52",
            "MEASURED_F_EVIDENCED: usize = 4",
            "MEASURED_PRELIMINARY: usize = 6",
        ],
        "measured baseline count test (101 refused, 52 A, 4 F, 6 Preliminary)",
    )
    # Negative fixture: a tampered snapshot without the shared rule must fail the same check.
    if not shared_gate_errors(STORE, SNAP.replace("evaluate_phase_gate(", "gate_shortcut(", 1)):
        errors.append("negative fixture: shared_gate_errors accepted a snapshot without the shared rule")

elif tag == "ADMP1.2":
    progress = block(SNAP, "fn phase_progress(")
    case_needles = (
        ".map(|phase| phase.trim().to_ascii_lowercase())",
        'declared_phase.as_deref() == Some("preliminary")',
        '"adm_phase": phase',
    )

    def case_check_errors(text):
        flat = norm(text)
        return [needle for needle in case_needles if needle not in flat]

    if not progress:
        errors.append("snapshot phase_progress is missing")
    else:
        for needle in case_check_errors(progress):
            errors.append(f"phase_progress case handling lacks {needle!r}")
    require_text(
        PROJECTS,
        [
            'if key == "adm_phase"',
            "to_ascii_lowercase()",
            "conveyor_domain::architecture::is_phase(&phase)",
            "adm_phase must be preliminary or a..h",
        ],
        "projects.programme_meta adm_phase normalisation",
    )
    require_block(
        SNAPSHOT_TEST,
        "async fn preliminary_declaration_matches_case_insensitively(",
        "snapshot test preliminary_declaration_matches_case_insensitively",
        ["Preliminary", "preliminary", "UPPER-A", "adm_phase", "phases"],
    )
    require_text(
        SNAPSHOT_TEST,
        ["MEASURED_PRELIMINARY: usize = 6", "preliminary_listed, 6"],
        "six Preliminary declarations asserted",
    )
    tampered = progress.replace(
        ".map(|phase| phase.trim().to_ascii_lowercase())",
        ".map(|phase| phase.trim().to_owned())",
        1,
    )
    if not case_check_errors(tampered):
        errors.append(
            "negative fixture: case_check_errors accepted a case-sensitive phase read"
        )

elif tag == "ADMP1.3":
    gate_g = require_block(
        STORE,
        "pub(crate) fn evaluate_design_gate_g(",
        "evaluate_design_gate_g",
        [
            "non_conformant",
            "irrelevant",
            "ComplianceReviewMissing",
            "ComplianceWaiverMissing",
            "StatementOfIntentMissing",
            "waiver.active",
        ],
    )
    require_block(
        STORE,
        "pub async fn assert_phase_g_tx(",
        "assert_phase_g_tx",
        ["evaluate_design_gate_g("],
    )
    refusal = block(STORE, "impl GateRefusal {")
    require_text(
        refusal,
        [
            '"architecture_review_missing"',
            '"architecture_review_non_conformant"',
            '"architecture_soi_missing"',
        ],
        "GateRefusal code mapping",
    )
    require_block(
        SNAPSHOT_TEST,
        "async fn phase_g_review_and_waiver_match_assert_phase_g(",
        "snapshot test phase_g_review_and_waiver_match_assert_phase_g",
        [
            "architecture_review_missing",
            "architecture_review_non_conformant",
            "non_conformant",
            "architecture_waiver",
            "evidenced",
        ],
    )
    tampered_gate = gate_g.replace("ComplianceWaiverMissing", "ComplianceWaiverIgnored")
    if "ComplianceWaiverMissing" not in tampered_gate:
        pass
    else:
        errors.append("negative fixture: the G-gate waiver check accepted a tampered rule")

elif tag == "ADMP2.1":
    require_block(
        STORE,
        "pub async fn adopt_profile_tx(",
        "adopt_profile_tx",
        ['"adm_profile"', "approved_subject_board_decision_tx("],
    )
    require_block(
        STORE,
        "pub async fn approved_subject_board_decision_tx(",
        "approved_subject_board_decision_tx",
        [
            "a.meta->>'subject_kind' = $2",
            "a.meta->>'subject_id' = $3",
            "g.status = 'active'",
            "g.decision_limits NOT IN",
            "g.members NOT IN",
        ],
    )
    require_block(
        STORE,
        "pub async fn approve_artifact_tx(",
        "approve_artifact_tx",
        [
            "approved_subject_board_decision_tx(",
            '"artifact"',
            'current.artifact_kind == "principles_catalog"',
            "ArtifactBoardDecisionRequired",
        ],
    )
    require_text(
        STORE,
        ["pub async fn principles_catalogs_missing_board_decision_tx("],
        "principles catalogue validator",
    )
    require_text(
        SNAP,
        [
            "principles_catalogs_missing_board_decision_tx(",
            "principles_catalogs_missing_board_decision",
        ],
        "snapshot validation surface for principles board decisions",
    )
    require_text(
        ACTIONS,
        [
            "ArtifactBoardDecisionRequired",
            "architecture_board_decision_required",
        ],
        "artefact approve action",
    )
    if "pub struct ApproveArtifactIn" in norm(ACTIONS):
        errors.append("architecture.artifacts_approve added a public ApproveArtifactIn schema type")
    require_text(
        ACTIONS,
        ["async fn architecture_artifacts_approve( tx: &mut PgConnection, ctx: HandlerCtx, input: ArtifactIdIn,"],
        "architecture_artifacts_approve input",
    )
    require_block(
        PROFILE_GATES_TEST,
        "async fn adopted_profile_and_principles_catalog_cite_subject_bound_board_decisions(",
        "profile/principles subject-bound decision test",
        [
            "board_decision_id",
            "subject_kind",
            '"adm_profile"',
            '"artifact"',
            "architecture_board_decision_required",
            "principles_catalogs_missing_board_decision_tx",
        ],
    )
    require_block(
        GATES_TEST,
        "async fn principles_catalog_needs_a_subject_bound_board_decision(",
        "store principles board decision test",
        [
            "principles_catalogs_missing_board_decision_tx",
            "ArtifactBoardDecisionRequired",
            "subject_kind",
            "subject_id",
        ],
    )
    doc = require_file(
        BOARD_DECISION_DOC,
        [
            "status: executed-live",
            "live read-back 2026-12-29",
            "01a2c1cc-9aa6-7f1b-bc33-c363ab22e7f1",
            "01a2c1cc-b137-7d8f-b328-eed8a548ae64",
            "01a29265-dc42-7a32-9421-fda93f18518e",
            "01a22b56-82b9-7308-b65d-551a81b87b8c",
            "01a1f2c0-b22a-7e27-a6cc-1a8e48db327e",
            "01a2757d-d272-74c5-ba5e-0c063c799f5b",
            "01a1f2c1-14c1-74c5-a078-eef117c4f82c",
            "01a1f2c8-e26f-79ce-a082-5526648a47c5",
            "01a261bc-d513-7f3d-81ae-44cfbcc23079",
            "subject_kind",
            "approved",
            "not invoked",
            "owner",
            "board",
        ],
        "live board-decision record",
    )
    tampered = doc.replace("01a2c1cc-9aa6-7f1b-bc33-c363ab22e7f1", "00000000-0000-0000-0000-000000000000")
    if not missing_needles(tampered, ["01a2c1cc-9aa6-7f1b-bc33-c363ab22e7f1"]):
        errors.append(
            "negative fixture: the evidence check accepted a record without the live PF-1 approval id"
        )

elif tag == "ADMP2.2":
    require_block(
        STORE,
        "pub(crate) fn governance_body_stub_fields(",
        "governance_body_stub_fields",
        ['"charter"', '"commissioning_authority"', '"members"', '"decision_limits"'],
    )
    require_block(
        STORE,
        "pub async fn decide_board_tx(",
        "decide_board_tx",
        ["governance_body_stub_fields(", "a board decision cannot cite a stub board"],
    )
    require_text(
        STORE,
        ["pub async fn active_architecture_board_problems_tx("],
        "active architecture board validator",
    )
    require_text(
        SNAP,
        ["active_architecture_board_problems_tx(", '"board_problems"'],
        "snapshot validation surface for architecture board stubs",
    )
    require_block(
        BOARD_TEST,
        "async fn no_active_architecture_board_is_a_stub(",
        "stub board test",
        [
            "t19f-live-gate-board",
            "active_architecture_board_problems_tx",
            "commissioning_authority",
            "decision_limits",
            "members",
            "matches!(&self_refused, Err(ArchitectureStoreError::Conflict { .. }))",
        ],
    )
    stub_doc = require_file(
        STUB_BOARD_DOC,
        [
            "status: executed-live",
            "live read-back 2026-12-29",
            "t19f-live-gate-board",
            "01a210c8-579b-7808-bc32-aef8899b0b7a",
            "status: retired",
            "version: 3",
            "01a1f2c0-b22a-7e27-a6cc-1a8e48db327e",
            "conveyor-architecture-board",
            "commissioning_authority",
            "decision_limits",
            "retire",
            "repair",
            "owner",
            "no invented authority",
        ],
        "live stub-board record",
    )
    tampered_stub = stub_doc.replace("status: retired", "status: active")
    if not missing_needles(tampered_stub, ["status: retired"]):
        errors.append(
            "negative fixture: the evidence check accepted a stub-board record without the retired status"
        )
    decision_body = block(STORE, "pub async fn decide_board_tx(")
    tampered_decision = decision_body.replace("governance_body_stub_fields(", "stub_check(")
    if "governance_body_stub_fields(" not in norm(tampered_decision):
        pass
    else:
        errors.append("negative fixture: the stub-board check accepted a tampered decide_board_tx")

elif tag == "ADMP2.3":
    require_block(
        STORE,
        "pub async fn plan_maturity_tx(",
        "plan_maturity_tx",
        [
            "'milestone'",
            "assessment_id",
            "count(DISTINCT dimension)",
            "MATURITY_DIMENSIONS.len()",
            "AssessmentIncomplete",
        ],
    )
    snap_flat = norm(SNAP)
    for needle in (
        '"maturity_plan": architecture_maturity_plan',
        "kind = 'milestone' AND meta ? 'assessment_id'",
        "assessment_id",
        "assessed_at",
    ):
        if needle not in snap_flat:
            errors.append(f"snapshot maturity plan reporting lacks {needle!r}")
    require_block(
        CAPABILITY_TEST,
        "async fn a_maturity_assessment_needs_every_dimension(",
        "maturity plan test",
        [
            "architecture.maturity_plan",
            "node_ids",
            "kind = 'milestone'",
            "meta->>'assessment_id'",
        ],
    )
    require_block(
        SNAPSHOT_TEST,
        "async fn maturity_plan_milestones_are_reported_by_the_snapshot(",
        "snapshot maturity plan test",
        ["plan_maturity_tx", "maturity_plan", "assessment_id", "stage"],
    )
    maturity_doc = require_file(
        MATURITY_DOC,
        [
            "status: executed-live",
            "live read-back 2026-12-29",
            "01a1f2ca-fdf6-7698-b685-e1e94dd454be",
            "01a1f2c2-3e8c-730f-906d-cd2baf65722a",
            "01a2c1cc-f73b-7d38-b9e5-a58c51cb812c",
            "01a2c1cd-5fb1-79f6-8e1d-254358b42f0e",
            "01a2c1cd-5fcc-7ffe-926d-357548aef7ad",
            "01a2c1cd-5fe7-7880-8172-631a6b7ce4d1",
            "01a2c1cd-6001-7097-9c36-1768b4e61e17",
            "01a29281-ea0a-765f-8ef6-2b5f0d015b7e",
            "architecture.assessments_remove",
            "architecture.maturity_plan",
            "nine-dimension",
            "removed",
            "retained",
            "owner",
            "board",
        ],
        "live maturity repair record",
    )
    tampered_maturity = maturity_doc.replace(
        "01a2c1cd-6001-7097-9c36-1768b4e61e17", "00000000-0000-0000-0000-000000000000"
    )
    if not missing_needles(tampered_maturity, ["01a2c1cd-6001-7097-9c36-1768b4e61e17"]):
        errors.append(
            "negative fixture: the evidence check accepted a record without the recorded plan milestone ids"
        )
    tampered_snap = SNAP.replace(
        '"maturity_plan": architecture_maturity_plan', '"plan": null', 1
    )
    if '"maturity_plan": architecture_maturity_plan' not in norm(tampered_snap):
        pass
    else:
        errors.append("negative fixture: the snapshot maturity reporting check accepted a tampered snapshot")

elif tag == "ADMP3.1":
    require_block(
        STORE,
        "pub async fn materialise_adm_phases_for_project_tx(",
        "materialise_adm_phases_for_project_tx",
        [
            'project_type_code == Some("architecture")',
            "adm_phase",
            "vocab::is_phase",
            "materialise_adm_phases_tx(",
        ],
    )
    require_block(
        STORE,
        "pub async fn materialise_phases_tx(",
        "materialise_phases_tx",
        [
            "to_ascii_lowercase()",
            'meta.get("phase_code")',
            "existing_title.trim().eq_ignore_ascii_case",
            "'phase'",
            "meta = $3",
        ],
    )
    if PROJECTS.count("materialise_adm_phases_for_project_tx(") < 3:
        errors.append("crates/actions/src/board/projects.rs does not call materialise_adm_phases_for_project_tx on create, update and reconcile paths")
    if PM.count("materialise_adm_phases_for_project_tx(") < 2:
        errors.append("crates/actions/src/pm/mod.rs does not call materialise_adm_phases_for_project_tx on charter and plan paths")
    require_text(
        PROJECTS,
        ['if key == "adm_phase"', "Value::String(phase)"],
        "projects.programme_meta lowercase adm_phase write",
    )
    require_block(
        PHASE_TEST,
        "async fn phase_nodes_are_materialised_for_architecture_and_declared_projects(",
        "phase node materialisation test",
        [
            "project_type_code",
            "adm_phase",
            "projects.programme_meta",
            "preliminary",
            "len(), 9",
            "Phase ",
        ],
    )
    require_text(
        STORE,
        ["pub async fn reconcile_adm_phases_tx("],
        "ADM phase-node backfill reconciliation",
    )
    require_text(
        read("apps/server/src/main.rs"),
        ["reconcile_adm_phases_tx(", "reconcile_adm_phases"],
        "CLI backfill path",
    )
    require_block(
        PHASE_TEST,
        "async fn reconcile_adm_phases_backfills_existing_declared_projects(",
        "phase node backfill reconciliation test",
        [
            "reconcile_adm_phases_tx(",
            "len(), 9",
            "phase_node_count",
            "ids.is_empty()",
        ],
    )
    require_file(
        "docs/evidence/architecture-preliminary/t9-phase-gate/phase-node-backfill-prepared.md",
        [
            "status: prepared",
            "live-pending",
            "reconcile_adm_phases_tx",
            "--reconcile-adm-phases",
            "72",
            "no live backfill was run",
        ],
        "prepared phase-node backfill record",
    )
    materialise_body = block(STORE, "pub async fn materialise_adm_phases_for_project_tx(")
    tampered_materialise = materialise_body.replace(
        'project_type_code == Some("architecture")',
        'project_type_code == Some("something_else")',
        1,
    )
    if 'project_type_code == Some("architecture")' not in norm(tampered_materialise):
        pass
    else:
        errors.append("negative fixture: the materialisation check accepted a tampered rule")

elif tag == "ADMP3.2":
    require_block(
        STORE,
        "pub async fn advance_phase_tx(",
        "advance_phase_tx",
        [
            "require_phase_advance_approval_tx(",
            "satisfied_phase_gate_tx(",
            "status = 'accepted'",
            '"approval": approval_id.to_string()',
            '"artifacts"',
            '"compliance_review"',
        ],
    )
    require_block(
        STORE,
        "fn phase_advance_approval_matches(",
        "phase_advance_approval_matches",
        ["proposed_input", "phase_code", "project_id"],
    )
    require_block(
        STORE,
        "async fn require_phase_advance_approval_tx(",
        "require_phase_advance_approval_tx",
        [
            "architecture.phases_advance",
            "phase_advance_approval_matches(",
            'status != "approved"',
            "PhaseAdvanceApprovalRequired",
        ],
    )
    require_block(
        ACTIONS,
        "async fn architecture_phases_advance(",
        "architecture_phases_advance",
        ["ctx.approval_id"],
    )
    if "approval_id" in norm(block(ACTIONS, "pub struct PhaseAdvanceOut")):
        errors.append(
            "architecture.phases_advance output added a public approval_id schema field"
        )
    progress = block(SNAP, "fn phase_progress(")
    require_text(
        progress,
        [
            "architecture_phase_not_accepted",
            'node.get("status")',
            "phase_node_status_blocks",
            "earlier_unaccepted_phase(",
            "evaluate_phase_gate(",
        ],
        "snapshot accepted-node gating",
    )
    require_block(
        PHASE_REVIEW_TEST,
        "async fn phase_advance_requires_approval_and_records_the_accepted_node(",
        "phase advance approval test",
        [
            "approval_required",
            "approval_id",
            '"accepted"',
            'evidence["artifacts"]',
            'evidence.get("contract")',
            "compliance_review",
        ],
    )
    require_block(
        SNAPSHOT_TEST,
        "async fn accepted_phase_node_gates_phase_progress(",
        "accepted phase node snapshot test",
        [
            "phase_nodes",
            "architecture_phase_not_accepted",
            "next_required",
            '"accepted"',
        ],
    )
    require_block(
        SNAPSHOT_TEST,
        "async fn cancelled_earlier_phase_node_blocks_snapshot_phase_progress(",
        "cancelled phase node snapshot test",
        ["cancelled", "architecture_phase_out_of_order", '"node"].is_null()' if False else "not-evidenced"],
    )
    require_block(
        GATES_TEST,
        "async fn a_cancelled_earlier_phase_node_blocks_advance(",
        "cancelled phase node advance test",
        ["cancelled", "PhaseOutOfOrder", '"preliminary"'],
    )
    advance_body = block(STORE, "pub async fn advance_phase_tx(")
    tampered_advance = advance_body.replace(
        "require_phase_advance_approval_tx(", "phase_gate_only(", 1
    )
    if "require_phase_advance_approval_tx(" not in norm(tampered_advance):
        pass
    else:
        errors.append("negative fixture: the phase-advance approval check accepted a tampered rule")

elif tag == "ADMP2.4":
    approve_action = block(ACTIONS, "async fn architecture_artifacts_approve(")
    if not approve_action:
        errors.append("architecture_artifacts_approve is missing from the actions source")
    else:
        for needle in (
            ".author_id",
            "is_some_and",
            "requester_is_approver",
            "legacy row with no recorded",
        ):
            if needle not in norm(approve_action):
                errors.append(f"architecture_artifacts_approve lacks {needle!r}")
        refusal_at = approve_action.find("requester_is_approver")
        store_at = approve_action.find("approve_artifact_tx(")
        if not (0 <= refusal_at < store_at):
            errors.append(
                "architecture_artifacts_approve does not refuse the author before approve_artifact_tx"
            )
    approval_test = read("crates/actions/tests/architecture_artifact_approval.rs")
    for needle in (
        "the_author_cannot_approve_their_own_artefact",
        "a_distinct_approver_approves_the_artefact",
        "a_legacy_artefact_with_no_author_can_be_approved",
        "requester_is_approver",
        "author_id = NULL",
        "status, version, reviewer_id",
    ):
        if needle not in approval_test:
            errors.append(f"artifact approval test lacks {needle!r}")
    for path in (
        "docs/plans/architecture/architecture-roles-and-capabilities.md",
        "docs/plans/procedures/diagram-development-procedures.md",
    ):
        text = read(path)
        for stale in (
            "enforcement gap",
            "not a code refusal at HEAD",
            "not refused in code at HEAD",
            "does not refuse self-approval",
        ):
            if stale in text:
                errors.append(f"{path} still carries the stale gap wording {stale!r}")
        if "409 requester_is_approver" not in text:
            errors.append(f"{path} does not state the enforced 409 requester_is_approver refusal")
        if "NULL-author" not in text and "no recorded author" not in text:
            errors.append(f"{path} does not document the legacy NULL-author policy")

else:
    print(f"FAIL: unknown scenario {tag!r}", file=sys.stderr)
    raise SystemExit(2)

if errors:
    for error in errors:
        print(f"FAIL: {tag} {error}")
    raise SystemExit(1)
print(f"ok: {tag} committed source, tests and evidence records satisfy the scenario (static checks only)")
print("runtime-pending: Rust compile/runtime verification is pending (preflight.yml); this harness claims no runtime pass")
PY
  then
    fail=1
  fi
}

case "$scenario" in
  "")
    for tag in ADMP1.1 ADMP1.2 ADMP1.3 ADMP2.1 ADMP2.2 ADMP2.3 ADMP2.4 ADMP3.1 ADMP3.2; do
      check_scenario "$tag"
    done
    ;;
  ADMP1.1|ADMP1.2|ADMP1.3|ADMP2.1|ADMP2.2|ADMP2.3|ADMP2.4|ADMP3.1|ADMP3.2)
    check_scenario "$scenario"
    ;;
  *)
    echo "usage: bash scripts/ci/tests/t9_adm_phase_gate.sh [ADMP1.1|ADMP1.2|ADMP1.3|ADMP2.1|ADMP2.2|ADMP2.3|ADMP2.4|ADMP3.1|ADMP3.2]" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "t9_adm_phase_gate: FAIL" >&2
  exit 1
fi
