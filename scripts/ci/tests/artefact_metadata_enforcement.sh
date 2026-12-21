#!/usr/bin/env bash
# conveyor#3152 — the artefact unit enforces the mandatory metadata standard (Table B #6).
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/artefact_metadata_enforcement.sh METAENF.1
#   bash scripts/ci/tests/artefact_metadata_enforcement.sh METAENF.2
# Reads committed source and test files only: no network, no clock, no database.
#
# @verify=METAENF.1 approval refuses a blank change_initiative, purpose, stakeholders or scope
#                   (naming the missing field) and approves an artefact carrying all four
# @verify=METAENF.2 approval refuses a non-diagram artefact with neither document_id nor
#                   contract_id (naming the document-or-contract metadata), while document-backed
#                   and contract-backed artefacts approve
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

STORE="crates/store/src/architecture.rs"
ACTIONS="crates/actions/src/architecture.rs"
SUPPORT="crates/api/tests/architecture_support/mod.rs"
TEST="crates/api/tests/architecture_artifacts.rs"

scenario="${1:-}"
fail=0

run_check() {
  local tag="$1"
  shift
  if ! python3 -I - "$tag" "$@" <<'PY'
import sys
from pathlib import Path

tag = sys.argv[1]
paths = [Path(p) for p in sys.argv[2:]]
missing = [str(p) for p in paths if not p.is_file()]
if missing:
    print(f"FAIL: {tag} missing file(s): {', '.join(missing)}")
    sys.exit(1)
store, actions, support, test = (p.read_text(encoding="utf-8") for p in paths)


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


errors = []
ensure = body(store, "async fn ensure_artifact_complete_tx(")
approve = body(store, "pub async fn approve_artifact_tx(")
stakeholders_helper = body(store, "fn stakeholders_blank(")
blank_test = body(test, "async fn approval_refuses_blank_mandatory_metadata_for_every_kind(")
document_test = body(test, "async fn approval_requires_a_document_or_contract_for_non_diagrams(")

if tag == "METAENF.1":
    if not ensure:
        errors.append("crates/store/src/architecture.rs has no ensure_artifact_complete_tx")
    if "ensure_artifact_complete_tx(&mut *conn, tenant, &current)" not in approve:
        errors.append("approve_artifact_tx does not call ensure_artifact_complete_tx")
    ensure_at = approve.find("ensure_artifact_complete_tx")
    update_at = approve.find("UPDATE architecture_artifact")
    if ensure_at < 0 or update_at < 0 or ensure_at > update_at:
        errors.append("the completeness refusal does not run before the approval UPDATE")
    for field in ("change_initiative", "purpose", "stakeholders", "scope"):
        if f'"{field}"' not in ensure:
            errors.append(f"ensure_artifact_complete_tx does not require {field}")
    if ".trim().is_empty()" not in ensure:
        errors.append("the text metadata checks do not refuse blank (whitespace) values")
    if "stakeholders_blank(&record.stakeholders)" not in ensure:
        errors.append("ensure_artifact_complete_tx does not apply the stakeholders blank check")
    if not stakeholders_helper:
        errors.append("crates/store/src/architecture.rs has no stakeholders_blank helper")
    for variant in ("Value::Null", "Value::String", "Value::Array", "Value::Object"):
        if variant not in stakeholders_helper:
            errors.append(f"stakeholders_blank does not treat {variant} as blank")
    if "absent.join(\", \")" not in ensure:
        errors.append("the missing metadata refusal does not name the missing fields")
    if "ArchitectureRule::ArtifactIncomplete" not in ensure:
        errors.append("the metadata refusal is not ArtifactIncomplete")
    if 'ActionError::new(409, "architecture_artifact_incomplete"' not in actions:
        errors.append("ArtifactIncomplete is not mapped to 409 architecture_artifact_incomplete")
    if not blank_test:
        errors.append("the METAENF.1 integration test is missing")
    for needle in (
        "architecture_artifact_incomplete",
        "detail.contains(field)",
        "approved[\"status\"], \"approved\"",
        '"data_entity_catalog"',
        '"principles_catalog"',
        '"stakeholder_map"',
        '"solution_concept"',
    ):
        if needle not in blank_test:
            errors.append(f"the METAENF.1 test does not assert {needle}")
    for field in ("change_initiative", "purpose", "stakeholders", "scope"):
        if f'"{field}"' not in blank_test:
            errors.append(f"the METAENF.1 test does not exercise a blank {field}")
    for field in ("change_initiative", "purpose", "stakeholders", "scope"):
        if f'"{field}"' not in support:
            errors.append(f"the shared artefact fixture does not supply {field}")
    if '"document_id": document' not in support:
        errors.append("the shared artefact fixture does not supply a published document")

elif tag == "METAENF.2":
    if not ensure:
        errors.append("crates/store/src/architecture.rs has no ensure_artifact_complete_tx")
    if "record.document_id.is_none() && record.contract_id.is_none()" not in ensure:
        errors.append(
            "ensure_artifact_complete_tx does not refuse when both document_id and contract_id are absent"
        )
    non_diagram = ensure.find('"catalog" | "principles_catalog" | "matrix"')
    doc_rule = ensure.find("record.document_id.is_none() && record.contract_id.is_none()")
    if non_diagram < 0 or doc_rule < 0 or doc_rule < non_diagram:
        errors.append("the document-or-contract refusal is not in the non-diagram arm")
    if '"document_id or contract_id"' not in ensure:
        errors.append("the refusal does not name the missing document-or-contract metadata")
    if 'missing: "document_id".to_owned()' not in ensure:
        errors.append("diagrams no longer require document_id")
    if '"meta.viewpoint"' not in ensure:
        errors.append("diagrams no longer require meta.viewpoint")
    if '"entries"' not in ensure:
        errors.append("catalogues and matrices no longer require entries")
    if "ArchitectureRule::ArtifactIncomplete" not in ensure:
        errors.append("the document-or-contract refusal is not ArtifactIncomplete")
    if 'ActionError::new(409, "architecture_artifact_incomplete"' not in actions:
        errors.append("ArtifactIncomplete is not mapped to 409 architecture_artifact_incomplete")
    if not document_test:
        errors.append("the METAENF.2 integration test is missing")
    for needle in (
        "architecture_artifact_incomplete",
        'detail.contains("document_id") && detail.contains("contract_id")',
        "architecture_contract",
        '"contract_id"',
        "approved[\"status\"], \"approved\"",
        '"catalog"',
        '"principles_catalog"',
        '"matrix"',
        '"diagram"',
    ):
        if needle not in document_test:
            errors.append(f"the METAENF.2 test does not assert {needle}")
else:
    print(f"FAIL: unknown scenario {tag}")
    sys.exit(2)

if errors:
    for error in errors:
        print(f"FAIL: {tag} {error}")
    sys.exit(1)
print(f"ok: {tag} mandatory artefact metadata enforced at approval")
PY
  then
    fail=1
  fi
}

case "$scenario" in
  METAENF.1) run_check METAENF.1 "$STORE" "$ACTIONS" "$SUPPORT" "$TEST" ;;
  METAENF.2) run_check METAENF.2 "$STORE" "$ACTIONS" "$SUPPORT" "$TEST" ;;
  *)
    echo "usage: bash scripts/ci/tests/artefact_metadata_enforcement.sh METAENF.1|METAENF.2" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "artefact_metadata_enforcement: FAIL" >&2
  exit 1
fi
