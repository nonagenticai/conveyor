#!/usr/bin/env bash
# conveyor#3149 — model-backed ADM artefacts, phase-gate staleness and Board model subjects.
#
# One scenario per tag. Run from anywhere in the repository:
#   bash scripts/ci/tests/arch_model_artefacts.sh CU3.1
#   ...
#   bash scripts/ci/tests/arch_model_artefacts.sh CU3.6
# Reads committed source and test files only: no network, no clock, no database.
#
# @verify=CU3.1 an artefact binds a published model view and artifacts_get reports the binding
# @verify=CU3.2 a draft or stale model binding is refused 422 without writing a row
# @verify=CU3.3 a view from another model or another tenant is refused artifact_view_mismatch
# @verify=CU3.4 an unbacked artefact is accepted and reports model_binding: unbacked
# @verify=CU3.5 phase advance refuses a stale bound mandatory artefact and leaves the phase open
# @verify=CU3.6 the Board decides a model subject by its published content_hash
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

ACTIONS="crates/actions/src/architecture.rs"
STORE="crates/store/src/architecture.rs"
TEST="crates/actions/tests/arch_model_artefacts.rs"

scenario="${1:-}"
fail=0

run_check() {
  local tag="$1"
  shift
  if ! python3 -I - "$tag" "$@" <<'PY'
import re
import sys
from pathlib import Path

tag = sys.argv[1]
paths = [Path(p) for p in sys.argv[2:]]
missing = [str(p) for p in paths if not p.is_file()]
if missing:
    print(f"FAIL: {tag} missing file(s): {', '.join(missing)}")
    sys.exit(1)
texts = [p.read_text(encoding="utf-8") for p in paths]


def body(text, marker):
    """The brace-balanced block starting at `marker`'s first `{`."""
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
        elif c == "/" and k + 1 < len(text) and text[k + 1] == "*":
            k += 2
            while k + 1 < len(text) and not (text[k] == "*" and text[k + 1] == "/"):
                k += 1
            k += 1
        elif c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
            if depth == 0:
                return text[j : k + 1]
        k += 1
    return text[j:]


def has(haystack, needle):
    return needle in haystack


def match(pattern, text):
    return re.search(pattern, text, re.DOTALL) is not None


errors = []

if tag == "CU3.1":
    actions, store, test = texts
    get_body = body(actions, "async fn architecture_artifacts_get(")
    create_action = body(actions, "async fn architecture_artifacts_create(")
    create_store = body(store, "pub async fn create_artifact_tx(")
    validate_store = body(store, "pub async fn validate_artifact_model_binding_tx(")
    get_report = body(store, "pub async fn artifact_model_binding_tx(")
    out = body(actions, "fn artifact_out(")
    if not has(actions, "pub model_binding: Value"):
        errors.append("ArtifactOut carries no model_binding field")
    if "artifact_model_binding_tx" not in get_body:
        errors.append("architecture.artifacts_get does not resolve the model binding")
    if "out.model_binding = binding" not in get_body:
        errors.append("architecture.artifacts_get does not set model_binding on the response")
    if "validate_artifact_model_binding_tx" not in create_store:
        errors.append("create_artifact_tx does not validate the meta.model_id binding")
    if "create_artifact_tx" not in create_action:
        errors.append("architecture.artifacts_create does not call create_artifact_tx")
    if "published_model_revision_tx" not in validate_store:
        errors.append("binding validation does not read the published model revision")
    if "r.status = 'published'" not in validate_store:
        errors.append("binding validation does not require a published revision")
    if "graph_hash != published_hash" not in validate_store:
        errors.append("binding validation does not compare meta.graph_hash to published content_hash")
    if not ("model_binding" in out and "model_binding_from_meta" in out):
        errors.append("artifact_out does not report model_binding")
    if "revision_id" not in get_report or "content_hash" not in get_report or '"state"' not in get_report:
        errors.append("artifact_model_binding_tx does not report the published revision binding")
    if "async fn artefact_binds_published_model_view_and_get_reports_binding" not in test:
        errors.append("the C-U3.1 test is missing")
    for needle in ("architecture.artifacts_get", "model_binding", "view_id", "graph_hash", "revision_id"):
        if needle not in test:
            errors.append(f"the C-U3.1 test does not assert {needle}")
    if not match(r"ArtifactModelUnpublished.*?422.*?artifact_model_unpublished|artifact_model_unpublished", actions):
        errors.append("artifact_model_unpublished refusal code is absent")

elif tag == "CU3.2":
    actions, store, test = texts
    validate_store = body(store, "pub async fn validate_artifact_model_binding_tx(")
    if not match(r'ArtifactModelUnpublished\s*\{\s*\.\.\s*\}\s*=>\s*\{?\s*ActionError::new\(\s*422\s*,\s*"artifact_model_unpublished"', actions):
        errors.append("ArtifactModelUnpublished is not mapped to 422 artifact_model_unpublished")
    if not match(r'ArtifactModelStale\s*\{\s*\.\.\s*\}\s*=>\s*\{?\s*ActionError::new\(\s*422\s*,\s*"artifact_model_stale"', actions):
        errors.append("ArtifactModelStale is not mapped to 422 artifact_model_stale")
    if "ArtifactModelUnpublished" not in validate_store:
        errors.append("draft/unpublished models are not refused in binding validation")
    if "ArtifactModelStale" not in validate_store:
        errors.append("stale graph hashes are not refused in binding validation")
    if "r.status = 'published'" not in validate_store:
        errors.append("binding validation does not read the published revision status")
    if "async fn draft_or_stale_model_binding_is_refused_without_a_row" not in test:
        errors.append("the C-U3.2 test is missing")
    for needle in ("artifact_model_unpublished", "artifact_model_stale", "artefact_count", "republish_with_new_graph"):
        if needle not in test:
            errors.append(f"the C-U3.2 test does not prove {needle}")
    if "validate_artifact_model_binding_tx" not in body(store, "pub async fn create_artifact_tx("):
        errors.append("create_artifact_tx validates before writing no row")

elif tag == "CU3.3":
    actions, store, test = texts
    validate_store = body(store, "pub async fn validate_artifact_model_binding_tx(")
    if not match(r'ArtifactViewMismatch\s*\{\s*\.\.\s*\}\s*=>\s*\{?\s*ActionError::new\(\s*422\s*,\s*"artifact_view_mismatch"', actions):
        errors.append("ArtifactViewMismatch is not mapped to 422 artifact_view_mismatch")
    if "FROM model_view v" not in validate_store:
        errors.append("binding validation does not read model_view")
    if "v.model_id = $3" not in validate_store:
        errors.append("binding validation does not require the view to belong to the named model")
    if "v.tenant_id = $1" not in validate_store:
        errors.append("binding validation does not scope the view to the caller's tenant")
    if "ArtifactViewMismatch" not in validate_store:
        errors.append("binding validation does not refuse a mismatched view")
    if "async fn view_from_another_model_or_tenant_is_refused" not in test:
        errors.append("the C-U3.3 test is missing")
    for needle in ("artifact_view_mismatch", "dev:bob", "other.view_id", "b_view", "artefact_count"):
        if needle not in test:
            errors.append(f"the C-U3.3 test does not prove {needle}")

elif tag == "CU3.4":
    actions, store, test = texts
    validate_store = body(store, "pub async fn validate_artifact_model_binding_tx(")
    binding_store = body(store, "pub async fn artifact_model_binding_tx(")
    meta_helper = body(actions, "fn model_binding_from_meta(")
    if "unbacked" not in binding_store or "model_id" not in binding_store:
        errors.append("artifact_model_binding_tx does not report unbacked when meta.model_id is absent")
    if "unbacked" not in meta_helper:
        errors.append("model_binding_from_meta does not report unbacked")
    if not match(r'None\s*\|\s*Some\(Value::Null\)\s*=>\s*return Ok\(\(\)\)', validate_store):
        errors.append("binding validation does not accept an artefact without meta.model_id")
    if "async fn unbacked_artefact_creates_and_reports_unbacked" not in test:
        errors.append("the C-U3.4 test is missing")
    if test.count('"unbacked"') < 2:
        errors.append("the C-U3.4 test does not assert unbacked on create and get")
    if 'get("model_id").is_none()' not in test:
        errors.append("the C-U3.4 test does not assert no model_id was guessed")

elif tag == "CU3.5":
    actions, store, test = texts
    # advance_phase_tx reads the gate through satisfied_phase_gate_tx, which a maturity claim
    # reads too (#3137); the two bodies are judged in the order they run.
    advance = body(store, "pub async fn advance_phase_tx(")
    if "satisfied_phase_gate_tx(" in advance:
        before, after = advance.split("satisfied_phase_gate_tx(", 1)
        advance = before + body(store, "async fn satisfied_phase_gate_tx(") + after
    assert_current = body(store, "async fn assert_bound_models_current_tx(")
    if "assert_bound_models_current_tx" not in advance:
        errors.append("advance_phase_tx does not check bound model freshness")
    if "resolved_artifacts" not in advance:
        errors.append("advance_phase_tx does not collect the resolved mandatory artefacts' meta")
    if advance.find("assert_bound_models_current_tx") > advance.find("UPDATE wbs_node"):
        errors.append("the stale-binding refusal runs after the phase is advanced")
    if "ArtifactModelSuperseded" not in assert_current:
        errors.append("a stale bound artefact is not refused")
    if "published_model_revision_tx" not in assert_current:
        errors.append("staleness is not checked against the current published revision")
    if "hash == graph_hash" not in assert_current:
        errors.append("staleness does not compare the published hash to the artefact's graph_hash")
    if "artifact_id: *artifact_id" not in assert_current:
        errors.append("the refusal does not name the artefact id")
    if not match(r'ArtifactModelSuperseded\s*\{\s*\.\.\s*\}\s*=>\s*\{?\s*ActionError::new\(\s*409\s*,\s*"architecture_artifact_model_stale"', actions):
        errors.append("ArtifactModelSuperseded is not mapped to 409 architecture_artifact_model_stale")
    if "async fn phase_advance_refuses_stale_bound_mandatory_artefact" not in test:
        errors.append("the C-U3.5 test is missing")
    for needle in ("architecture_artifact_model_stale", "detail.contains(&bound_id)", 'phase_status(&f, &project, "preliminary").await', '"open"'):
        if needle not in test:
            errors.append(f"the C-U3.5 test does not prove {needle}")

elif tag == "CU3.6":
    actions, store, test = texts
    table = body(store, "fn board_subject_table(")
    decide = body(store, "pub async fn decide_board_tx(")
    if '"model" => Some("model")' not in table:
        errors.append("board_subject_table does not admit subject_kind='model'")
    if not match(r'"model"', decide):
        errors.append("decide_board_tx does not validate subject_kind='model'")
    if "published_model_revision_tx" not in decide:
        errors.append("decide_board_tx does not resolve a model's published revision")
    if "a model decision needs a published model revision" not in decide:
        errors.append("decide_board_tx does not refuse an unpublished model")
    if '"content_hash".to_owned()' not in decide:
        errors.append("decide_board_tx does not name the published content_hash in evidence")
    if "async fn board_decides_model_subject_by_published_content_hash" not in test:
        errors.append("the C-U3.6 test is missing")
    for needle in ('"subject_kind": "model"', 'evidence["content_hash"]', "model.content_hash", "draft_id", "Uuid::now_v7().to_string()"):
        if needle not in test:
            errors.append(f"the C-U3.6 test does not prove {needle}")
    if not match(r'"model"\s*\|\s*"contract"|"board".*?"model"', decide):
        errors.append("decide_board_tx does not admit model in the subject kind vocabulary")
else:
    print(f"FAIL: unknown scenario {tag}")
    sys.exit(2)

if errors:
    for error in errors:
        print(f"FAIL: {tag} {error}")
    sys.exit(1)
print(f"ok: {tag} verified from committed source and tests")
PY
  then
    fail=1
  fi
}

case "$scenario" in
  CU3.1) run_check CU3.1 "$ACTIONS" "$STORE" "$TEST" ;;
  CU3.2) run_check CU3.2 "$ACTIONS" "$STORE" "$TEST" ;;
  CU3.3) run_check CU3.3 "$ACTIONS" "$STORE" "$TEST" ;;
  CU3.4) run_check CU3.4 "$ACTIONS" "$STORE" "$TEST" ;;
  CU3.5) run_check CU3.5 "$ACTIONS" "$STORE" "$TEST" ;;
  CU3.6) run_check CU3.6 "$ACTIONS" "$STORE" "$TEST" ;;
  *) echo "usage: bash scripts/ci/tests/arch_model_artefacts.sh CU3.1|CU3.2|CU3.3|CU3.4|CU3.5|CU3.6" >&2; exit 2 ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "arch_model_artefacts: FAIL" >&2
  exit 1
fi
