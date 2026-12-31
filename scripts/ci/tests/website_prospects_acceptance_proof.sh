#!/usr/bin/env bash
# conveyor — WEBSITE-PROSPECTS's acceptance proof harness (close plan B2 / manifest backfill).
#
# One scenario per WEBSITE-PROSPECTS acceptance row in acceptance/programme/WEBSITE-PROSPECTS.toml.
# Each row binds to the committed offline proof that exercises the prospect-pipeline CRM
# behaviour: a named Rust test asserted defined and not #[ignore]d (the Rust proofs themselves
# run in preflight.yml / ci-public), or a committed audit unittest run by its test method. This
# harness never compiles, never touches the network or a database.
#
# Not bound: scripts/check-website-prospects-gate.py --self-test and
# scripts/ci/tests/test_audit_website_prospects.py are red at HEAD — the snapshot records
# WEBSITE-PROSPECTS in tranche 0 after the A3 re-baseline while the gate clause still reads
# tranche 14; their manifest check WEBSITE-PROSPECTS-capability-gate stays declared and red.
#
# @verify=WEBSITEPROSPECTS.1 the CRM project board carries the five lanes and admits a lead move
# @verify=WEBSITEPROSPECTS.2 a captured lead records its source, email and company name
# @verify=WEBSITEPROSPECTS.3 the mcp channel admits the capture grant and refuses anything wider
# @verify=WEBSITEPROSPECTS.4 the licence token is the mcp channel for app conveyor
# @verify=WEBSITEPROSPECTS.5 a connector creates a prospect and reads it back once
# @verify=WEBSITEPROSPECTS.6 the CRM vocabulary creates cards and moves a lead
# @verify=WEBSITEPROSPECTS.7 a typed lead link round-trips and refuses invalid targets
# @verify=WEBSITEPROSPECTS.8 a cross-tenant lead link is refused
# @verify=WEBSITEPROSPECTS.9 opportunity create validates typed lead links
# @verify=WEBSITEPROSPECTS.10 every WEBSITE-PROSPECTS closure output names its real gate, commit and owner
# @verify=WEBSITEPROSPECTS.11 the approved WEBSITE-PROSPECTS baseline and contract cover exactly the packages that exist
#
# Usage: bash scripts/ci/tests/website_prospects_acceptance_proof.sh [<scenario-id>]
#   an id runs that one scenario; no argument runs all of them.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok: $1 ${2:-}"; }
bad() { echo "FAIL: $1 ${2:-}"; fail=1; }

# id|kind|spec|description
#   py   spec = <file>::<Class[.method]>       (runs the committed audit unittest)
#   rust spec = <file>::<fn>                   (asserts the test is defined, not #[ignore]d)
ROWS=(
  "WEBSITEPROSPECTS.1|rust|crates/actions/tests/crm_write_path.rs::a_crm_project_board_carries_the_five_lanes_and_admits_a_lead_move|the CRM project board carries the five lanes and admits a lead move"
  "WEBSITEPROSPECTS.2|rust|crates/actions/tests/crm_write_path.rs::a_captured_lead_records_its_source_email_and_company_name|a captured lead records its source, email and company name"
  "WEBSITEPROSPECTS.3|rust|crates/actions/tests/crm_write_path.rs::the_mcp_channel_admits_the_capture_grant_and_refuses_anything_wider|the mcp channel admits the capture grant and refuses anything wider"
  "WEBSITEPROSPECTS.4|rust|crates/actions/tests/crm_write_path.rs::the_licence_token_is_the_mcp_channel_for_app_conveyor|the licence token is the mcp channel for app conveyor"
  "WEBSITEPROSPECTS.5|rust|crates/actions/tests/crm_write_path.rs::a_connector_creates_a_prospect_and_reads_it_back_once|a connector creates a prospect and reads it back once"
  "WEBSITEPROSPECTS.6|rust|crates/actions/tests/board_satellites.rs::the_crm_vocabulary_creates_cards_and_moves_a_lead|the CRM vocabulary creates cards and moves a lead"
  "WEBSITEPROSPECTS.7|rust|crates/actions/tests/crm_typed_links.rs::crml_1_typed_lead_links_round_trip_and_refusals|a typed lead link round-trips and refuses invalid targets"
  "WEBSITEPROSPECTS.8|rust|crates/actions/tests/crm_typed_links.rs::crml_1_cross_tenant_link_is_refused|a cross-tenant lead link is refused"
  "WEBSITEPROSPECTS.9|rust|crates/actions/tests/crm_typed_links.rs::crml_2_opportunity_validates_typed_lead_links|opportunity create validates typed lead links"
  "WEBSITEPROSPECTS.10|py|scripts/ci/tests/test_audit_website_prospects.py::OutputProvenanceTests.test_every_closure_output_names_its_real_gate_and_commit|every WEBSITE-PROSPECTS closure output names its real gate, commit and owner"
  "WEBSITEPROSPECTS.11|py|scripts/ci/tests/test_website_prospects_architecture_contract.py::ArchitectureContractAndScope|the approved WEBSITE-PROSPECTS baseline and contract cover exactly the packages that exist"
)

not_ignored() { # <file> <fn-name>: exit 0 when the test is not #[ignore]d
  python3 -I - "$1" "$2" <<'PY'
import importlib.util, sys
from pathlib import Path
path, name = sys.argv[1], sys.argv[2]
script = Path("scripts/ci/gate_evidence.py").resolve()
spec = importlib.util.spec_from_file_location("gate_evidence", script)
module = importlib.util.module_from_spec(spec)
sys.dont_write_bytecode = True
spec.loader.exec_module(module)
source = Path(path).read_text(encoding="utf-8")
if module.rust_test_ignored(source, name):
    raise SystemExit(1)
PY
}

run_py() { # <id> <spec> <desc>
  local id="$1" spec="$2" desc="$3"
  local file="${spec%%::*}" ref="${spec#*::}"
  if [ ! -f "$file" ]; then
    bad "$id" "missing $file"
    return
  fi
  local out rc
  out="$(python3 -I "$file" "$ref" 2>&1)"
  rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "$id" "$file $ref exited $rc: $(printf '%s' "$out" | tail -1)"
    return
  fi
  ok "$id" "$desc — $file::$ref passed"
}

run_rust() { # <id> <spec> <desc>
  local id="$1" spec="$2" desc="$3"
  local file="${spec%%::*}" fn="${spec#*::}"
  if [ ! -f "$file" ]; then
    bad "$id" "missing $file"
    return
  fi
  if ! grep -Eq "(async )?fn ${fn}\(" "$file"; then
    bad "$id" "$file does not define $fn"
    return
  fi
  if ! not_ignored "$file" "$fn"; then
    bad "$id" "$file::$fn is #[ignore]d (an ignored test proves nothing)"
    return
  fi
  ok "$id" "$desc — $file::$fn is defined and un-ignored"
}

matched=0
for row in "${ROWS[@]}"; do
  IFS='|' read -r id kind spec desc <<<"$row"
  if [ -z "$only" ] || [ "$only" = "$id" ]; then
    matched=1
    case "$kind" in
      py) run_py "$id" "$spec" "$desc" ;;
      rust) run_rust "$id" "$spec" "$desc" ;;
      *) bad "$id" "unknown row kind $kind" ;;
    esac
  fi
done

if [ -n "$only" ] && [ "$matched" -eq 0 ]; then
  echo "website_prospects_acceptance_proof: unknown scenario: $only" >&2
  exit 2
fi
if [ "$fail" -ne 0 ]; then
  echo "website_prospects_acceptance_proof: FAILED" >&2
  exit 1
fi
if [ -n "$only" ]; then
  echo "website_prospects_acceptance_proof: $only ok"
else
  echo "website_prospects_acceptance_proof: all ${#ROWS[@]} scenarios ok"
fi
