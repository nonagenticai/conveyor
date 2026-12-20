#!/usr/bin/env bash
# The shared offline verifier for issue #3138 — T16 procedure ingestion (P1) and T17 tenant asset
# authoring (P2/P3).
#
# @verify=T16P1.1 — a draw.io export becomes a procedure draft on procedures.ingest_process
# @verify=T16P1.2 — a Visio (.vsdx) export becomes a procedure draft on the same path
# @verify=T16P1.3 — a malformed/unsupported diagram is refused and every converted draft stays gated
# @verify=T17P2.1 — a reviewed organisation asset publishes its owning row
# @verify=T17P2.2 — job, procedure and policy assets publish through their owning actions
# @verify=T17P2.3 — every asset kind is mapped or refused and no publish widens authority
# @verify=T17P3.1 — a brief and documents draft the catalogue through the authoring procedure
# @verify=T17P3.2 — the authoring pipeline is a seeded procedure that generates payloads
# @verify=T17P3.3 — the pipeline cannot publish, self-review or skip dependencies
#
# Usage: bash scripts/ci/tests/t16_t17_ingest_authoring.sh <ID>
#   IDs: T16P1.1 T16P1.2 T16P1.3 T17P2.1 T17P2.2 T17P2.3 T17P3.1 T17P3.2 T17P3.3
#        (no argument runs every scenario)
#
# The Rust proofs run in the PR's ci-public suite; this offline verifier asserts each scenario's
# named proving targets and gate bindings exist in the tree so a deleted target cannot pass silently.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

runs() { [ -z "$only" ] || [ "$1" = "$only" ]; }

have_test() { # <scenario> <file> <fn-name>
  local scenario="$1" file="$2" name="$3"
  if [ ! -f "$file" ]; then
    bad "$scenario: missing $file"
    return 1
  fi
  if grep -Eq "^async fn ${name}\(" "$file"; then
    ok "$scenario: $file defines $name"
  else
    bad "$scenario: $file does not define $name"
  fi
}

have_text() { # <scenario> <file> <literal>
  local scenario="$1" file="$2" needle="$3"
  if [ ! -f "$file" ]; then
    bad "$scenario: missing $file"
    return 1
  fi
  if grep -Fq -- "$needle" "$file"; then
    ok "$scenario: $file names $needle"
  else
    bad "$scenario: $file does not name $needle"
  fi
}

T16_TESTS="crates/actions/tests/procedure_bpmn.rs"
T16_GATE="scripts/check-t16-sop-gate.py"
T17_TESTS="crates/actions/tests/authoring.rs"
T17_GATE="scripts/check-t17-authoring-gate.py"

t17_clauses_present() { # <scenario>
  local scenario="$1"
  have_text "$scenario" "$T17_GATE" "A tenant supplies a short brief plus documents"
  have_text "$scenario" "$T17_GATE" "a reviewed catalogue of departments, jobs, procedures and policies is published"
  have_text "$scenario" "$T17_GATE" "no asset can publish itself or widen a tool grant"
}

case "$only" in
  ""|T16P1.1|T16P1.2|T16P1.3|T17P2.1|T17P2.2|T17P2.3|T17P3.1|T17P3.2|T17P3.3) ;;
  *) echo "t16_t17_ingest_authoring: unknown scenario: $only" >&2; exit 2 ;;
esac

# ── T16 P1 — Visio and draw.io conversion on the procedure-ingest path ──────────────────────
if runs T16P1.1; then
  have_test T16P1.1 "$T16_TESTS" "a_drawio_export_becomes_a_procedure_draft"
  have_text T16P1.1 "crates/actions/src/procedure/convert/drawio.rs" "pub fn parse"
  have_text T16P1.1 "crates/actions/src/procedure/ingest.rs" "convert::drawio::parse"
  have_text T16P1.1 "crates/actions/src/procedure/ingest.rs" "DRAWIO_CONVERTER"
  have_text T16P1.1 "$T16_GATE" "a_drawio_export_becomes_a_procedure_draft"
fi

if runs T16P1.2; then
  have_test T16P1.2 "$T16_TESTS" "a_visio_export_becomes_a_procedure_draft"
  have_text T16P1.2 "crates/actions/src/procedure/convert/visio.rs" "pub fn parse"
  have_text T16P1.2 "crates/actions/src/procedure/ingest.rs" "convert::visio::parse"
  have_text T16P1.2 "crates/actions/src/procedure/ingest.rs" "VISIO_CONVERTER"
  have_text T16P1.2 "crates/actions/src/procedure/ingest.rs" "record_process_source"
  have_text T16P1.2 "$T16_GATE" "a_visio_export_becomes_a_procedure_draft"
fi

if runs T16P1.3; then
  have_test T16P1.3 "$T16_TESTS" "a_malformed_diagram_is_refused_and_the_converted_draft_stays_gated"
  have_text T16P1.3 "crates/actions/src/procedure/ingest.rs" "converter.invalid"
  have_text T16P1.3 "crates/actions/src/procedure/ingest.rs" "record_process_source"
  have_text T16P1.3 "$T16_GATE" "a_malformed_diagram_is_refused_and_the_converted_draft_stays_gated"
fi

# ── T17 P2 — authoring.publish materialises the asset into its owning aggregate ─────────────
if runs T17P2.1; then
  have_test T17P2.1 "$T17_TESTS" "a_reviewed_organisation_asset_publishes_its_owning_row"
  t17_clauses_present T17P2.1
fi

if runs T17P2.2; then
  have_test T17P2.2 "$T17_TESTS" "job_procedure_and_policy_publish_through_their_owning_actions"
  t17_clauses_present T17P2.2
fi

if runs T17P2.3; then
  have_test T17P2.3 "$T17_TESTS" "every_asset_kind_is_mapped_or_refused_and_no_publish_widens_authority"
  t17_clauses_present T17P2.3
fi

# ── T17 P3 — the authoring pipeline drafts assets from the brief and documents ──────────────
if runs T17P3.1; then
  have_test T17P3.1 "$T17_TESTS" "a_brief_and_documents_draft_the_catalogue_through_the_authoring_procedure"
  t17_clauses_present T17P3.1
fi

if runs T17P3.2; then
  have_test T17P3.2 "$T17_TESTS" "the_authoring_pipeline_is_a_seeded_procedure_that_generates_payloads"
  t17_clauses_present T17P3.2
fi

if runs T17P3.3; then
  have_test T17P3.3 "$T17_TESTS" "the_authoring_pipeline_cannot_publish_self_review_or_skip_dependencies"
  t17_clauses_present T17P3.3
fi

if [ "$fail" -ne 0 ]; then
  echo "t16_t17_ingest_authoring: FAILED" >&2
  exit 1
fi
if [ -n "$only" ]; then
  echo "t16_t17_ingest_authoring: $only ok"
else
  echo "t16_t17_ingest_authoring: all 9 scenarios ok"
fi
