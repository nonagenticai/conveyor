#!/usr/bin/env bash
# conveyor — the BLOG-PROGRAMME and CONTENT projects' acceptance proof harness (T0 delivery #4339).
#
# One scenario per project acceptance row in acceptance/programme/BLOG-PROGRAMME.toml (7) and
# acceptance/programme/CONTENT.toml (13). Each scenario either runs the committed offline harness
# (with its scenario filter(s)) that proves the project's declared behaviour, runs the named
# unit-test class, runs a committed checker script, or asserts the named Rust test(s) are defined
# and are not #[ignore]d. The Rust proofs themselves run in ci-public; this harness never
# compiles, never touches the network or a database.
#
# CONTENT.1–11 and CONTENT.13 are `pin` rows: naming a test proves nothing about its result, so
# the row also requires the recorded CI evidence pin (docs/evidence/rework/CONTENT/
# ci-evidence.json) to show that every named test PASSED in the successful merge_group run at
# CONTENT_PIN_MERGE_SHA and that the files the pin lists still have the digests that run
# compiled. Only those listed files (the pin's test_files and source_files) are bound: a change to
# one makes the scenarios fail until the pin is re-recorded from a run that executed the change.
# It does not show whether another file the tests depend on has changed.
#
# The BLOG-PROGRAMME.1–3 ids are bound to scripts/ci/tests/test_audit_blog_programme.py (their
# @verify tags live there, one file per id); the proof harness executes those tests by name.
#
# @verify=svc-32.1 starting a commissioned row writes one brief and replays idempotently
# @verify=svc-32.2 a draft renders into the article shape and refuses an unregistered citation
# @verify=svc-32.3 publication opens one branch, one commit and one pull request, never a merge
# @verify=svc-32.4 retrieval verification refuses an unmerged pull request
# @verify=CONTENT.1 a content spec is valid at /2 and legacy /1 stays accepted
# @verify=CONTENT.2 claims trace to pinned evidence and corrections supersede
# @verify=CONTENT.3 benchmarks and leaderboards carry caveats and never an official rank
# @verify=CONTENT.4 figures carry source-to-render provenance and freshness
# @verify=CONTENT.5 deterministic checks gate copy, evidence, SEO/a11y and links
# @verify=CONTENT.6 browser QA produces a report that gates delivery
# @verify=CONTENT.7 build/verify runs in a sandbox and delivery opens exactly one PR and never merges
# @verify=CONTENT.8 the website adapter emits the renderer contract and keeps the W1 seam
# @verify=CONTENT.9 a newsletter issue sends only behind a distinct approval and suppression
# @verify=CONTENT.10 a video-input pack hands off to the video studio without rendering
# @verify=CONTENT.11 the blog programme is reused unchanged and other multimedia shares the asset plan
# @verify=CONTENT.12 the CONTENT row is registered without duplicating a row or unit
# @verify=CONTENT.13 a deterministic vertical slice proves the pipeline end to end
#
# Usage: bash scripts/ci/tests/blog_content_projects_acceptance_proof.sh [<scenario-id>]
#   an id runs that one scenario; no argument runs all of them.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok: $1 ${2:-}"; }
bad() { echo "FAIL: $1 ${2:-}"; fail=1; }

# id|kind|spec|description
#   harness  spec = scripts/ci/tests/<harness>.sh:<filter>[,<filter>][+scripts/ci/tests/<harness>.sh:<filter>...]
#                   (runs the committed offline harness with each scenario filter)
#   rust     spec = <rust-test-file>::<fn-name>[,<rust-test-file>::<fn-name>...]
#                   (asserts each named test is defined and not #[ignore]d)
#   pin      spec = [<harness spec>];<rust-test-file>::<fn-name>[,...]
#                   (the harness filters, then the rust check, then the CI evidence pin)
#   unittest spec = <python-test-file>::<Class.method>  (runs the named test by name)
#   script   spec = <repository command>                 (runs the committed checker script)
CONTENT_PIN_MERGE_SHA="ccadabac0b9fcf760b311d175358786bdd0d6c0a"
ROWS=(
  "BLOG-PROGRAMME.1|unittest|scripts/ci/tests/test_audit_blog_programme.py::CapabilityManifestTests.test_manifest_discharges_the_gate|the declared gate is discharged by an executable capability check"
  "BLOG-PROGRAMME.2|unittest|scripts/ci/tests/test_audit_blog_programme.py::ProvenanceGapTests.test_p2_provenance_gap_is_recorded_open|every closure output names its real gate and commit (OPEN: recorded, not claimed)"
  "BLOG-PROGRAMME.3|unittest|scripts/ci/tests/test_audit_blog_programme.py::StatusTruthTests.test_live_status_held_open_with_gaps_recorded|the live status is corrected to the measured state (held open, gaps recorded)"
  "svc-32.1|rust|crates/actions/tests/blog_start.rs::brief_document_attached,crates/actions/tests/blog_start.rs::replay_returns_same_ids|starting a commissioned row writes one brief and replays idempotently"
  "svc-32.2|rust|crates/actions/tests/blog_render.rs::seven_beats_render_into_the_article_shape,crates/actions/tests/blog_render.rs::unregistered_citation_refused|a draft renders into the article shape and refuses an unregistered citation"
  "svc-32.3|rust|crates/actions/tests/blog_publish.rs::one_pr_no_merge|publication opens one branch, one commit and one pull request, never a merge"
  "svc-32.4|rust|crates/actions/tests/blog_verify_retrieval.rs::unmerged_refused_queued_unverified,crates/actions/tests/blog_verify_retrieval.rs::reads_merge_sha|retrieval verification refuses an unmerged pull request"
  "CONTENT.1|pin|;crates/actions/tests/content_spec.rs::spec_v2_and_legacy_v1|a content spec is valid at /2 and legacy /1 stays accepted"
  "CONTENT.2|pin|;crates/actions/tests/content_evidence.rs::ledger_trace_and_supersedes|claims trace to pinned evidence and corrections supersede"
  "CONTENT.3|pin|;crates/actions/tests/content_benchmarks.rs::benchmark_record_paired_and_comparability,crates/actions/tests/content_benchmarks.rs::leaderboard_snapshot_official_rank_false|benchmarks and leaderboards carry caveats and never an official rank"
  "CONTENT.4|pin|scripts/ci/tests/content_wp2.sh:contentwp2.1,contentwp2.2,contentwp2.3;crates/actions/tests/media_content_render.rs::mermaid_and_html_render_extensions,crates/actions/tests/content_figures.rs::chart_from_ledger_records_plan,crates/actions/tests/content_figures.rs::provenance_freshness_svg_safety|figures carry source-to-render provenance and freshness"
  "CONTENT.5|pin|scripts/ci/tests/content_wp2.sh:contentwp2.4,contentwp2.5;crates/actions/tests/content_checks.rs::copy_evidence_seo_link,crates/actions/tests/content_checks.rs::clean_content_passes_with_checklist_version|deterministic checks gate copy, evidence, SEO/a11y and links"
  "CONTENT.6|pin|scripts/ci/tests/content_wp3.sh:contentwp3.1,contentwp3.2,contentwp3.3;crates/actions/tests/content_qa.rs::qa_page_runner_viewport_matrix,crates/actions/tests/content_qa.rs::qa_report_and_gate,crates/actions/tests/content_qa.rs::qa_plan_sha_gate|browser QA produces a report that gates delivery"
  "CONTENT.7|pin|scripts/ci/tests/content_wp3.sh:contentwp3.4,contentwp3.5+scripts/ci/tests/content_wp4.sh:contentwp4.4,contentwp4.5,contentwp4.6;crates/actions/tests/content_build_verify.rs::sandbox_profile_only,crates/actions/tests/content_build_verify.rs::report_and_changed_outputs,crates/actions/tests/content_delivery.rs::commit_adopts_plan_bounded_retry,crates/actions/tests/content_delivery.rs::build_verify_one_pr_no_merge,crates/actions/tests/content_delivery.rs::status_approval_merge_cleanup|build/verify runs in a sandbox and delivery opens exactly one PR and never merges"
  "CONTENT.8|pin|scripts/ci/tests/content_wp4.sh:contentwp4.1,contentwp4.2,contentwp4.3;crates/actions/tests/content_website_adapter.rs::manifest_body_assets_handoff,crates/actions/tests/content_website_adapter.rs::w1_publish_seam_stays_unchanged,crates/actions/tests/content_website_adapter.rs::contract_fixture_pinned_commit|the website adapter emits the renderer contract and keeps the W1 seam"
  "CONTENT.9|pin|scripts/ci/tests/content_wp4.sh:contentwp4.8,contentwp4.9;crates/actions/tests/content_newsletter.rs::issue_preview_and_qa,crates/actions/tests/content_newsletter.rs::approval_gated_send_no_transport|a newsletter issue sends only behind a distinct approval and suppression"
  "CONTENT.10|pin|scripts/ci/tests/content_wp4.sh:contentwp4.10;crates/actions/tests/content_video_inputs.rs::pack_handoff_without_render|a video-input pack hands off to the video studio without rendering"
  "CONTENT.11|pin|scripts/ci/tests/content_wp2.sh:contentwp2.6,contentwp2.7,contentwp2.8;crates/actions/tests/content_multimedia_assets.rs::shared_asset_plan_and_checks|the blog programme is reused unchanged and other multimedia shares the asset plan"
  "CONTENT.12|script|python3 -I scripts/ci/check-content-plan.py --continuity|the CONTENT row is registered without duplicating a row or unit"
  "CONTENT.13|pin|scripts/ci/tests/content_wp5.sh:contentwp5.6,contentwp5.7;crates/actions/tests/content_e2e.rs::deterministic_vertical_slice,crates/actions/tests/content_e2e.rs::orchestration_slice_proof|a deterministic vertical slice proves the pipeline end to end"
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

run_harness() { # <id> <spec> <desc>
  local id="$1" spec="$2" desc="$3"
  local part filters filter path out rc ran=""
  local -a parts
  IFS='+' read -r -a parts <<<"$spec"
  for part in "${parts[@]}"; do
    path="${part%%:*}"
    filters="${part#*:}"
    if [ ! -f "$path" ]; then
      bad "$id" "missing harness $path"
      return
    fi
    local -a list
    IFS=',' read -r -a list <<<"$filters"
    for filter in "${list[@]}"; do
      out="$(bash "$path" "$filter" 2>&1)"
      rc=$?
      if [ "$rc" -ne 0 ]; then
        bad "$id" "$path $filter exited $rc: $(printf '%s' "$out" | tail -1)"
        return
      fi
      if ! printf '%s\n' "$out" | grep -Fq "ok: $filter " && ! printf '%s\n' "$out" | grep -Fq "ok: $filter"; then
        bad "$id" "$path $filter printed no success line for $filter"
        return
      fi
      ran="$ran${ran:+ }$path:$filter"
    done
  done
  ok "$id" "$desc — $ran passed"
}

run_rust() { # <id> <spec> <desc>
  local id="$1" spec="$2" desc="$3"
  local entry file fn
  local -a entries
  IFS=',' read -r -a entries <<<"$spec"
  local names=""
  for entry in "${entries[@]}"; do
    file="${entry%%::*}"
    fn="${entry#*::}"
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
    names="$names${names:+, }$file::$fn"
  done
  ok "$id" "$desc — $names defined and un-ignored"
}

run_pin() { # <id> <spec> <desc>
  local id="$1" spec="$2" desc="$3"
  local harness="${spec%%;*}" tests="${spec#*;}"
  local quiet="" out rc entry
  local -a argv entries
  if [ -n "$harness" ]; then
    quiet="$(run_harness "$id" "$harness" "$desc")"
    if [ "${quiet#ok: }" = "$quiet" ]; then
      bad "$id" "${quiet#FAIL: "$id" }"
      return
    fi
  fi
  quiet="$(run_rust "$id" "$tests" "$desc")"
  if [ "${quiet#ok: }" = "$quiet" ]; then
    bad "$id" "${quiet#FAIL: "$id" }"
    return
  fi
  argv=(python3 -I scripts/verify-project.py --ci-evidence-pin CONTENT --check-id "$id"
    --merge-sha "$CONTENT_PIN_MERGE_SHA")
  IFS=',' read -r -a entries <<<"$tests"
  for entry in "${entries[@]}"; do argv+=(--filter "$entry"); done
  out="$("${argv[@]}" 2>&1)"
  rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "$id" "CI evidence pin exited $rc: $(printf '%s' "$out" | tail -1)"
    return
  fi
  ok "$id" "$desc — ${#entries[@]} test(s) passed in the CI run pinned at $CONTENT_PIN_MERGE_SHA"
}

run_unittest() { # <id> <spec> <desc>
  local id="$1" spec="$2" desc="$3"
  local file="${spec%%::*}" test_name="${spec#*::}"
  if [ ! -f "$file" ]; then
    bad "$id" "missing $file"
    return
  fi
  local out rc
  out="$(python3 -I "$file" "$test_name" 2>&1)"
  rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "$id" "python3 -I $file $test_name exited $rc: $(printf '%s' "$out" | tail -1)"
    return
  fi
  ok "$id" "$desc — $file::$test_name passed"
}

run_script() { # <id> <spec> <desc>
  local id="$1" spec="$2" desc="$3"
  local -a argv
  read -r -a argv <<<"$spec"
  local out rc
  out="$("${argv[@]}" 2>&1)"
  rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "$id" "$spec exited $rc: $(printf '%s' "$out" | tail -1)"
    return
  fi
  ok "$id" "$desc — $spec exited 0"
}

matched=0
for row in "${ROWS[@]}"; do
  IFS='|' read -r id kind spec desc <<<"$row"
  if [ -z "$only" ] || [ "$only" = "$id" ]; then
    matched=1
    case "$kind" in
      harness) run_harness "$id" "$spec" "$desc" ;;
      pin) run_pin "$id" "$spec" "$desc" ;;
      rust) run_rust "$id" "$spec" "$desc" ;;
      unittest) run_unittest "$id" "$spec" "$desc" ;;
      script) run_script "$id" "$spec" "$desc" ;;
      *) bad "$id" "unknown row kind $kind" ;;
    esac
  fi
done

if [ -n "$only" ] && [ "$matched" -eq 0 ]; then
  echo "blog_content_projects_acceptance_proof: unknown scenario: $only" >&2
  exit 2
fi
if [ "$fail" -ne 0 ]; then
  echo "blog_content_projects_acceptance_proof: FAILED" >&2
  exit 1
fi
if [ -n "$only" ]; then
  echo "blog_content_projects_acceptance_proof: $only ok"
else
  echo "blog_content_projects_acceptance_proof: all ${#ROWS[@]} scenarios ok"
fi
