#!/usr/bin/env bash
# ci_theatre_phase1.sh — acceptance harness for conveyor#4353 (CI-theatre cut, phase 1).
#
#   bash scripts/ci/tests/ci_theatre_phase1.sh cicut.1
#   bash scripts/ci/tests/ci_theatre_phase1.sh cicut.2
#   bash scripts/ci/tests/ci_theatre_phase1.sh cicut.3
#
# Owner direction 2026-12-28: the dead CI scaffolding is archived under archive/ci-theatre/
# (original repo-relative paths preserved), ripped out of the live tree and unreferenced.
#
# cicut.1  every archived scripts/ci/tests path is gone from its live path and present under
#          archive/ci-theatre/, every remaining scripts/ci/tests file is named by an executable
#          consumer or allowlisted, and no workflow or script names a moved test path.
# cicut.2  every archived top-level scripts/ci path is gone from its live path and present under
#          archive/ci-theatre/, every remaining top-level scripts/ci file is named by an
#          executable consumer or allowlisted, and no executable consumer names a moved tool.
# cicut.3  a temporary tree with a new unreferenced scripts/ci/tests/new_orphan.sh is refused
#          by check_ci_manifest.py --check while the repository tree is accepted.
#
# Offline, no network; exit 0 on pass, 1 on failure, 2 on usage error.
# Delivery-contract @verify binding (pr_contract reads these literal ids):
# @verify=cicut.1
# @verify=cicut.2
# @verify=cicut.3
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT"

scenario="${1:-}"
case "$scenario" in
  cicut.1|cicut.2|cicut.3) ;;
  *) echo "usage: bash scripts/ci/tests/ci_theatre_phase1.sh cicut.1|cicut.2|cicut.3" >&2; exit 2 ;;
esac

fail() { echo "FAIL: $*" >&2; exit 1; }
ok() { echo "ok: $*"; }

cicut_1() {
  local out
  if ! out="$(python3 -I scripts/ci/check_ci_manifest.py --check)"; then
    printf '%s\n' "$out" >&2
    fail "cicut.1 check_ci_manifest.py --check exited non-zero"
  fi
  printf '%s\n' "$out" | grep -q '^ok: ci manifest' \
    || fail "cicut.1 check_ci_manifest.py did not report ok"

  python3 -I - <<'PY' || fail "cicut.1 archived test paths or dangling references are wrong"
import pathlib
import re
import subprocess
import sys

moved = [p for p in """
scripts/ci/tests/acceptance_authority.sh
scripts/ci/tests/acceptance_record_live.sh
scripts/ci/tests/action_residuals.sh
scripts/ci/tests/actions_cache_pin.sh
scripts/ci/tests/adr-sources_reaudit_2178.sh
scripts/ci/tests/adr_0030_register.sh
scripts/ci/tests/adrr-governance_reaudit_2722.sh
scripts/ci/tests/agent_wiring_reaudit_1921.sh
scripts/ci/tests/api_readiness_reaudit_1914.sh
scripts/ci/tests/assurance-catchup_reaudit_1978.sh
scripts/ci/tests/bash32_harness_parse.sh
scripts/ci/tests/bevy_concurrency.sh
scripts/ci/tests/bevy_game_architecture_gaps.sh
scripts/ci/tests/bevy_game_board_gaps.sh
scripts/ci/tests/bevy_game_council_gaps.sh
scripts/ci/tests/bevy_game_e2e_fixtures.sh
scripts/ci/tests/bevy_game_gaps.sh
scripts/ci/tests/bevy_game_handoff_gaps.sh
scripts/ci/tests/bevy_game_people_gaps.sh
scripts/ci/tests/bevy_game_population_gaps.sh
scripts/ci/tests/bevy_game_presence_contract.sh
scripts/ci/tests/bevy_game_programme_gaps.sh
scripts/ci/tests/bevy_game_project_gaps.sh
scripts/ci/tests/bevy_game_runtime_gaps.sh
scripts/ci/tests/bevy_game_shell_gaps.sh
scripts/ci/tests/bevy_game_staffing_contract.sh
scripts/ci/tests/bevy_game_strategy_contract.sh
scripts/ci/tests/bevy_game_wall_nav.sh
scripts/ci/tests/bevy_game_world_gaps.sh
scripts/ci/tests/board_repair.sh
scripts/ci/tests/bug0157_reaudit_2070.sh
scripts/ci/tests/byo-mode-removed.sh
scripts/ci/tests/c1_baseline_model_decision.sh
scripts/ci/tests/c2_registration.sh
scripts/ci/tests/ci-cost_reaudit_2635.sh
scripts/ci/tests/ci-shard-split_reaudit_2546.sh
scripts/ci/tests/claim-r2-r4_reaudit_2549.sh
scripts/ci/tests/claims_followup.sh
scripts/ci/tests/claims_intake.sh
scripts/ci/tests/claims_open_owner.sh
scripts/ci/tests/claims_owner.sh
scripts/ci/tests/claims_residuals.sh
scripts/ci/tests/claims_sweep.sh
scripts/ci/tests/classify_paths.sh
scripts/ci/tests/classify_paths_contract.sh
scripts/ci/tests/closure_followup_11.sh
scripts/ci/tests/closure_followup_1213.sh
scripts/ci/tests/closure_followup_1215.sh
scripts/ci/tests/closure_followup_1594.sh
scripts/ci/tests/closure_followup_18.sh
scripts/ci/tests/closure_followup_20.sh
scripts/ci/tests/closure_followup_572.sh
scripts/ci/tests/closure_followup_916.sh
scripts/ci/tests/closure_followup_921.sh
scripts/ci/tests/closure_followup_972.sh
scripts/ci/tests/closure_residue_decisions.sh
scripts/ci/tests/closure_s07_artefact_standard.sh
scripts/ci/tests/cod-dup4-caps_reaudit_3031.sh
scripts/ci/tests/cod-dup5_reaudit_3050.sh
scripts/ci/tests/codet-4-5_reaudit_2379.sh
scripts/ci/tests/codet-8_reaudit_2410.sh
scripts/ci/tests/coding_claude_ci.sh
scripts/ci/tests/coding_claude_ci_project.sh
scripts/ci/tests/coding_lean_proof.sh
scripts/ci/tests/compose_artefact_self_test.sh
scripts/ci/tests/conformance_audit.sh
scripts/ci/tests/conformance_baseline_reaudit_1795.sh
scripts/ci/tests/connections-byo_reaudit_2106.sh
scripts/ci/tests/connections-probe_reaudit_2030.sh
scripts/ci/tests/consistency-spec_reaudit_2554.sh
scripts/ci/tests/control_page.sh
scripts/ci/tests/conversation_surface.sh
scripts/ci/tests/deck-th_reaudit_2742.sh
scripts/ci/tests/declared_and_class_outputs_evidence.sh
scripts/ci/tests/delivery_skills.sh
scripts/ci/tests/design_pack_live.sh
scripts/ci/tests/docs_code_drift.sh
scripts/ci/tests/docs_plan_marker.sh
scripts/ci/tests/dt-p3_reaudit_2743.sh
scripts/ci/tests/early_gate.sh
scripts/ci/tests/exemption-fixtures_reaudit_2214.sh
scripts/ci/tests/fixtures/coverage/drifted-register.json
scripts/ci/tests/fixtures/tranches-reviewed.json
scripts/ci/tests/foreign_claim_refusal.sh
scripts/ci/tests/gate-reclaim_reaudit_1947.sh
scripts/ci/tests/gate_affected_walk.sh
scripts/ci/tests/gate_busy.sh
scripts/ci/tests/gate_evidence_refresh.sh
scripts/ci/tests/gate_evidence_truth.sh
scripts/ci/tests/gate_local_parity.sh
scripts/ci/tests/gate_nextest_split.sh
scripts/ci/tests/gate_override_scope.sh
scripts/ci/tests/gate_queue.sh
scripts/ci/tests/gate_remote_env.sh
scripts/ci/tests/gate_services.sh
scripts/ci/tests/gate_stamp.sh
scripts/ci/tests/gemba_walk_record.sh
scripts/ci/tests/gemba_walk_reopen_record.sh
scripts/ci/tests/guard_bypasses.sh
scripts/ci/tests/guard_dor_hermetic.sh
scripts/ci/tests/hook_hierarchy.sh
scripts/ci/tests/image-prep_reaudit_2744.sh
scripts/ci/tests/in_flight_map.sh
scripts/ci/tests/in_flight_pr_rework.sh
scripts/ci/tests/issue_contract_detail.py
scripts/ci/tests/issue_contract_tranche.sh
scripts/ci/tests/issue_structure_rework.sh
scripts/ci/tests/keybind_gap_wave2-closures.sh
scripts/ci/tests/knowledge_read_models.sh
scripts/ci/tests/lane_truth_merged.sh
scripts/ci/tests/lineage_migration_batch.sh
scripts/ci/tests/live_render_default_cap.sh
scripts/ci/tests/lsr-engine_reaudit_3047.sh
scripts/ci/tests/m1_content_inventory.sh
scripts/ci/tests/m2-design_reaudit_2104.sh
scripts/ci/tests/m3-sales_reaudit_2453.sh
scripts/ci/tests/m5t_reaudit_1725.sh
scripts/ci/tests/med-mux_reaudit_2959.sh
scripts/ci/tests/media_audio_master_live.sh
scripts/ci/tests/media_audio_master_unit.sh
scripts/ci/tests/media_envelope_live.sh
scripts/ci/tests/media_envelope_unit.sh
scripts/ci/tests/media_render_memory_live.sh
scripts/ci/tests/media_render_memory_unit.sh
scripts/ci/tests/media_skip_guards.sh
scripts/ci/tests/owner_review_policy.sh
scripts/ci/tests/package_a_review.sh
scripts/ci/tests/packlint_reaudit_2044.sh
scripts/ci/tests/perf_gate.sh
scripts/ci/tests/pkg-contracts_reaudit_2741.sh
scripts/ci/tests/portfolio_workspace.sh
scripts/ci/tests/pr_state_hardening.sh
scripts/ci/tests/preflight_timeout_shape.sh
scripts/ci/tests/private_refs_redaction.sh
scripts/ci/tests/probe_project_close.py
scripts/ci/tests/produce-blueprints_reaudit_2064.sh
scripts/ci/tests/programme_mirror.sh
scripts/ci/tests/programme_record_reset.sh
scripts/ci/tests/programme_workspace.sh
scripts/ci/tests/project-acceptance_reaudit_2167.sh
scripts/ci/tests/proof_base_pin.sh
scripts/ci/tests/proof_trace.sh
scripts/ci/tests/proofs_web.sh
scripts/ci/tests/provisioning-lsr_reaudit_2440.sh
scripts/ci/tests/queue_lane_guard.sh
scripts/ci/tests/queue_ops_codeql_row.sh
scripts/ci/tests/readiness_ops_reaudit_1917.sh
scripts/ci/tests/ready_repair.sh
scripts/ci/tests/receipt-spec_reaudit_2235.sh
scripts/ci/tests/record_agreement.sh
scripts/ci/tests/record_freshness.sh
scripts/ci/tests/record_pages.sh
scripts/ci/tests/record_rollup.sh
scripts/ci/tests/record_truth_refresh.sh
scripts/ci/tests/redis-bus-spec_reaudit_2221.sh
scripts/ci/tests/release_receipts.sh
scripts/ci/tests/release_workflow.sh
scripts/ci/tests/render_route.sh
scripts/ci/tests/report_hardening.sh
scripts/ci/tests/reseed-governance_reaudit_2509.sh
scripts/ci/tests/rework_dod.sh
scripts/ci/tests/risk_studio.sh
scripts/ci/tests/runs_live_receipt.sh
scripts/ci/tests/rust_gate_stamp.sh
scripts/ci/tests/rwg-report_reaudit_2227.sh
scripts/ci/tests/rwg2-report_reaudit_2240.sh
scripts/ci/tests/s13-plan-spec_reaudit_2241.sh
scripts/ci/tests/s18-turn_reaudit_1942.sh
scripts/ci/tests/safe_epic_documents_evidence.sh
scripts/ci/tests/screen_claims.sh
scripts/ci/tests/seed-def-adm_reaudit_2565.sh
scripts/ci/tests/seed-status_reaudit_1954.sh
scripts/ci/tests/service_images.sh
scripts/ci/tests/shard_disk_reaudit_1907.sh
scripts/ci/tests/spec-analyse-verbs_reaudit_1994.sh
scripts/ci/tests/studio_verification.sh
scripts/ci/tests/study_snapshot_2026_12_26.sh
scripts/ci/tests/t0_record_actions.sh
scripts/ci/tests/t12-evidence_reaudit_2244.sh
scripts/ci/tests/t13_tool_platform_proof.sh
scripts/ci/tests/t14_estate_toolkit_truth.sh
scripts/ci/tests/t15_publish_contract.sh
scripts/ci/tests/t18_surface_gate.sh
scripts/ci/tests/t20_tranche_review_copy.sh
scripts/ci/tests/tenant_self_dev_arming.sh
scripts/ci/tests/test_apply_agent_wiring.py
scripts/ci/tests/test_audit_blog_programme.py
scripts/ci/tests/test_audit_coding_drill.py
scripts/ci/tests/test_audit_design_publish.py
scripts/ci/tests/test_audit_m0.py
scripts/ci/tests/test_audit_m2.py
scripts/ci/tests/test_audit_p0.py
scripts/ci/tests/test_audit_platform.py
scripts/ci/tests/test_audit_s00.py
scripts/ci/tests/test_audit_s01.py
scripts/ci/tests/test_audit_s02.py
scripts/ci/tests/test_audit_s03.py
scripts/ci/tests/test_audit_s04.py
scripts/ci/tests/test_audit_s05.py
scripts/ci/tests/test_audit_s06.py
scripts/ci/tests/test_audit_s06b.py
scripts/ci/tests/test_audit_s06c.py
scripts/ci/tests/test_audit_s06d.py
scripts/ci/tests/test_audit_s07.py
scripts/ci/tests/test_audit_s08.py
scripts/ci/tests/test_audit_s09.py
scripts/ci/tests/test_audit_s10.py
scripts/ci/tests/test_audit_s11.py
scripts/ci/tests/test_audit_s13.py
scripts/ci/tests/test_audit_s15.py
scripts/ci/tests/test_audit_s16.py
scripts/ci/tests/test_audit_s17.py
scripts/ci/tests/test_audit_s18.py
scripts/ci/tests/test_audit_s19.py
scripts/ci/tests/test_audit_s20.py
scripts/ci/tests/test_audit_s21.py
scripts/ci/tests/test_audit_spec_v2.py
scripts/ci/tests/test_audit_t10.py
scripts/ci/tests/test_audit_t11.py
scripts/ci/tests/test_audit_t14.py
scripts/ci/tests/test_audit_t15.py
scripts/ci/tests/test_audit_t17.py
scripts/ci/tests/test_audit_t18.py
scripts/ci/tests/test_audit_t19.py
scripts/ci/tests/test_audit_t19f.py
scripts/ci/tests/test_audit_t20.py
scripts/ci/tests/test_audit_t3.py
scripts/ci/tests/test_audit_t5.py
scripts/ci/tests/test_audit_t6.py
scripts/ci/tests/test_audit_t7.py
scripts/ci/tests/test_audit_t8.py
scripts/ci/tests/test_audit_t9.py
scripts/ci/tests/test_audit_website_prospects.py
scripts/ci/tests/test_classify_paths.py
scripts/ci/tests/test_content_plan.py
scripts/ci/tests/test_demo_film_live_proof.py
scripts/ci/tests/test_evidence_pin_claims.py
scripts/ci/tests/test_output_class_determination.py
scripts/ci/tests/test_perf_budgets.py
scripts/ci/tests/toolkit-burst_reaudit_2124.sh
scripts/ci/tests/toolkit-spend_reaudit_2092.sh
scripts/ci/tests/toolkit_bindings.sh
scripts/ci/tests/tranche_reopen_surface.sh
scripts/ci/tests/tranche_review_order.sh
scripts/ci/tests/unit_readiness_routes.sh
scripts/ci/tests/verdict-pool.py
scripts/ci/tests/verify_id_audit.sh
scripts/ci/tests/voices-toolkit_reaudit_2345.sh
scripts/ci/tests/w2v_ui_artefacts.sh
scripts/ci/tests/walk_browser_install.sh
scripts/ci/tests/walk_cinematic_surface.sh
scripts/ci/tests/walk_proof_full_clone.sh
scripts/ci/tests/walkthrough_reaudit_1802.sh
scripts/ci/tests/wbs_dependency_evidence.sh
scripts/ci/tests/web-suite-trace_reaudit_1993.sh
scripts/ci/tests/web_bindings.sh
scripts/ci/tests/web_browser_install.sh
scripts/ci/tests/web_building_directory.sh
scripts/ci/tests/web_capability_scope.sh
scripts/ci/tests/web_jobs_depth.sh
scripts/ci/tests/web_knowledge_workbench.sh
scripts/ci/tests/web_operations_depth.sh
scripts/ci/tests/web_plan_workspace.sh
scripts/ci/tests/web_portfolio_metering.sh
scripts/ci/tests/web_projects_lifecycle.sh
scripts/ci/tests/web_public_registers.sh
scripts/ci/tests/web_sheet_a11y.sh
scripts/ci/tests/web_tools_depth.sh
scripts/ci/tests/web_validation_coverage.sh
scripts/ci/tests/wip_cap.sh
scripts/ci/tests/work_package_session_contract.sh
scripts/ci/tests/workflow_gates.sh
scripts/ci/tests/wp_anchor_issues.sh
scripts/ci/tests/ws-search_reaudit_2770.sh
""".split() if p]
arch_root = "archive/ci-theatre/"
tracked = set(subprocess.check_output(["git", "ls-files", "-z"]).decode("utf-8", "replace").split("\0"))
tracked.discard("")
problems = []
for path in moved:
    arch = arch_root + path
    if path in tracked or pathlib.Path(path).exists():
        problems.append(f"still live: {path}")
    if arch not in tracked:
        problems.append(f"archive path not tracked: {arch}")
    elif not pathlib.Path(arch).is_file():
        problems.append(f"archive file missing: {arch}")

deleted = {path.rsplit("/", 1)[-1] for path in moved}
token_re = re.compile(r"[A-Za-z0-9_][A-Za-z0-9_.\-]*[A-Za-z0-9_]|[A-Za-z0-9_]")
hits = []
scanned = 0
for base in (".github/workflows", "scripts"):
    for path in sorted(pathlib.Path(base).rglob("*")):
        if not path.is_file():
            continue
        rel = path.as_posix()
        if rel.startswith("scripts/claims/logs/"):
            continue  # captured CI logs are data, not executable consumers
        if rel in (
            "scripts/ci/tests/ci_theatre_phase1.sh",
            "scripts/ci/tests/studio_removal.sh",
            "scripts/ci/tests/ci_theatre_phase4.sh",
        ):
            continue  # the phase harnesses carry their own archived-path lists
        try:
            raw = path.read_bytes()
        except OSError:
            continue
        if b"\0" in raw[:8000]:
            continue
        scanned += 1
        text = raw.decode("utf-8", "replace")
        if arch_root in text:
            hits.append((rel, arch_root))
        for name in sorted(set(token_re.findall(text)) & deleted):
            hits.append((rel, name))

for item in problems:
    print(f"problem: {item}", file=sys.stderr)
for rel, name in hits:
    print(f"dangling: {rel} names moved test {name}", file=sys.stderr)
if problems or hits:
    sys.exit(1)
print(
    f"ok: {len(moved)} archived test paths live-gone and archive-present; "
    f"{scanned} workflow/script files name none of them or {arch_root}"
)
PY

  ok "cicut.1 archive moves and manifest clean: $out"
}

cicut_2() {
  local out
  if ! out="$(python3 -I scripts/ci/check_ci_manifest.py --check)"; then
    printf '%s\n' "$out" >&2
    fail "cicut.2 check_ci_manifest.py --check exited non-zero"
  fi

  python3 -I - <<'PY' || fail "cicut.2 archived top-level tools or dangling references are wrong"
import pathlib
import re
import subprocess
import sys

moved = [p for p in """
scripts/ci/check-workflow-gates.py
scripts/ci/in_flight_map.py
scripts/ci/in_flight_pr_rework.py
scripts/ci/issue_structure_rework.py
scripts/ci/test_author_delivery_optional.py
scripts/ci/test_check_category.py
scripts/ci/test_compose_artefact_bodies.py
scripts/ci/test_publish_artefact_bodies.py
scripts/ci/test_scheduled_absences.py
scripts/ci/work_package_migration_notice.py
scripts/ci/wp_anchor_issues.py
""".split() if p]
arch_root = "archive/ci-theatre/"
tracked = set(subprocess.check_output(["git", "ls-files", "-z"]).decode("utf-8", "replace").split("\0"))
tracked.discard("")
problems = []
for path in moved:
    arch = arch_root + path
    if path in tracked or pathlib.Path(path).exists():
        problems.append(f"still live: {path}")
    if arch not in tracked:
        problems.append(f"archive path not tracked: {arch}")
    elif not pathlib.Path(arch).is_file():
        problems.append(f"archive file missing: {arch}")

deleted = {path.rsplit("/", 1)[-1] for path in moved}
token_re = re.compile(r"[A-Za-z0-9_][A-Za-z0-9_.\-]*[A-Za-z0-9_]|[A-Za-z0-9_]")
prefixes = (
    ".github/workflows/",
    ".githooks/",
    "scripts/",
    ".claude/",
    "crates/",
    "apps/",
    "acceptance/",
    "seed/",
    "docs/design/scripts/",
)
candidates = [pathlib.Path("Makefile")]
for prefix in prefixes:
    base = pathlib.Path(prefix.rstrip("/"))
    if base.is_dir():
        candidates.extend(p for p in sorted(base.rglob("*")) if p.is_file())
hits = []
scanned = 0
for path in candidates:
    if not path.is_file():
        continue
    rel = path.as_posix()
    if rel.startswith("scripts/claims/logs/"):
        continue  # captured CI logs are data, not executable consumers
    if rel in (
        "scripts/ci/tests/ci_theatre_phase1.sh",
        "scripts/ci/tests/studio_removal.sh",
        "scripts/ci/tests/ci_theatre_phase4.sh",
    ):
        continue  # the phase harnesses carry their own archived-path lists
    try:
        raw = path.read_bytes()
    except OSError:
        continue
    if b"\0" in raw[:8000]:
        continue
    scanned += 1
    text = raw.decode("utf-8", "replace")
    if arch_root in text:
        hits.append((rel, arch_root))
    for name in sorted(set(token_re.findall(text)) & deleted):
        hits.append((rel, name))

for item in problems:
    print(f"problem: {item}", file=sys.stderr)
for rel, name in hits:
    print(f"invoked: {rel} names moved tool {name}", file=sys.stderr)
if problems or hits:
    sys.exit(1)
print(
    f"ok: {len(moved)} archived top-level tools live-gone and archive-present; "
    f"{scanned} executable corpus files name none of them or {arch_root}"
)
PY

  ok "cicut.2 archive moves and top-level manifest clean: $out"
}

cicut_3() {
  local real_out tmp neg_out neg_rc
  if ! real_out="$(python3 -I scripts/ci/check_ci_manifest.py --check)"; then
    printf '%s\n' "$real_out" >&2
    fail "cicut.3 repository tree was refused by check_ci_manifest.py --check"
  fi
  tmp="$(mktemp -d "${TMPDIR:-/tmp}/ci-manifest-neg.XXXXXX")"
  mkdir -p "$tmp/scripts/ci/tests" "$tmp/.github/workflows"
  printf '#!/usr/bin/env bash\necho orphan\n' > "$tmp/scripts/ci/tests/new_orphan.sh"
  printf '#!/usr/bin/env bash\necho keep\n' > "$tmp/scripts/ci/keep.sh"
  printf 'name: keep.sh\non: push\njobs: {}\n' > "$tmp/.github/workflows/keep.yml"
  neg_rc=0
  neg_out="$(python3 -I scripts/ci/check_ci_manifest.py --root "$tmp" --check 2>&1)" || neg_rc=$?
  rm -rf "$tmp"
  if [ "$neg_rc" -eq 0 ]; then
    printf '%s\n' "$neg_out" >&2
    fail "cicut.3 negative tree with new_orphan.sh exited 0"
  fi
  case "$neg_out" in
    *scripts/ci/tests/new_orphan.sh*) ;;
    *) printf '%s\n' "$neg_out" >&2; fail "cicut.3 refusal did not name scripts/ci/tests/new_orphan.sh" ;;
  esac
  case "$neg_out" in
    *scripts/ci/keep.sh*) printf '%s\n' "$neg_out" >&2; fail "cicut.3 referenced keep.sh was refused" ;;
    *) ;;
  esac
  ok "cicut.3 negative tree refused (exit $neg_rc naming scripts/ci/tests/new_orphan.sh); repository tree accepted: $real_out"
}

case "$scenario" in
  cicut.1) cicut_1 ;;
  cicut.2) cicut_2 ;;
  cicut.3) cicut_3 ;;
esac
