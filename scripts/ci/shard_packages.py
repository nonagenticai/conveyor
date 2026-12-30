#!/usr/bin/env python3
"""Print the nextest selection arguments for one `checks-shard` job (#2546, #2635, #2805).

Why this exists
---------------
Each `tests/*.rs` file is its own statically linked test executable. The workspace has ~844 of
them; at ~140 MB each the compile writes ~117 GB into `target`, against ~114 GB free on the
145 GB GitHub-hosted runner (measured 2026-12-14, run 49219288642: `target` 117G at failure,
largest single artefact 349 MB — i.e. debug-free, and the count is the driver).
`nextest run --partition count:N/4` partitions which tests *run*, not which binaries *compile*,
so every shard compiled the whole set. This splits the *build*: each shard builds only its
assigned targets.

The split (#2546, rebalanced #2635, affected selection #2805, runtime-weighted 2026-12-21)
------------------------------------------------------------------------------------------
Workspace members, their `tests/*.rs` integration test targets and their lib unit-test target
come from `cargo metadata --no-deps` (no compile). A package's weight is its **measured nextest
runtime** in seconds (run 50806429469, merge_group, 2026-12-21: JUnit testcase durations summed
per package; `conveyor-actions` per test target and lib), not its target count — the count split
was 252/251/251/251 yet measured 46m31s on shard 1 against 24–29m on shards 2–4. Every lib-kind
target (`lib`, `proc-macro`, `rlib`, `dylib`, `cdylib`, `staticlib`) counts as the lib target: a
proc-macro or cdylib crate's unit tests are real targets too. A target with no recorded test
duration gets the minimum weight 1.

A package heavier than the ideal shard weight (`total / of`) is split into its individual test
targets (and its lib target, as one unit); every other package stays whole. Whole packages are
assigned by descending measured weight to the least-loaded shard (ties to the lowest shard
index), then the split package's targets (descending measured weight, ties by name) fill the
least-loaded shard one by one. For four shards this spreads `conveyor-actions`' targets across
all four shards weighted by runtime and leaves the heaviest shard within 1.5x of the lightest.

`--packages` runs the splitter over the affected selection from `scripts/ci/affected.py`
instead of the whole workspace. `--plan` returns the CI plan object:

    {"mode": "full"|"affected", "of": N, "shards": [1..N], "packages": [...]}

A full selection (all workspace members, or no `--packages`) always uses four shards. An
affected selection uses the smallest N in 1..4 whose assignment has no empty group, weights
within the 1.5x bound, and no group heavier than the full four-shard assignment's heaviest
group, so only as many legs as the selection needs run without exceeding the full-shard
maximum weight. When no N satisfies all three (a heavy selection cannot be spread within the
cap in 1..4 legs), it fails safe to the full four-shard plan. Any non-member package, an empty
selection, or a full assignment with an empty group is refused.

Each shard's output is one or more nextest argument lines, one invocation per line:

* whole packages: `-p conveyor-api -p conveyor-store ...` (cargo's default targets for them);
* one split package slice: `-p conveyor-actions --test foo --test bar ... [--lib]`.

Cargo's target-selection flags (`--test`, `--lib`) are global to the selected packages, so a
shard that has both whole packages and a split slice runs two invocations rather than mixing
them: mixing would restrict the whole packages to the split package's target names. Each
invocation uses `--no-tests=fail` in the workflow, and this script refuses a shard that selects
no target.

Usage
-----
    scripts/ci/shard_packages.py --shard 3 --of 4          # -> one or more argv lines
    scripts/ci/shard_packages.py --json --of 4             # -> whole assignment, for the fixture
    scripts/ci/shard_packages.py --plan --packages '["conveyor-domain"]'   # -> CI plan

Exit codes: 0 ok, 1 a shard was assigned no target, 2 an unusable invocation or metadata.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

# Cargo target kinds that are a package's library unit-test target. `cargo metadata` reports
# `kind: ["lib"]` for a plain lib, `["proc-macro"]` for a proc macro, and `["cdylib","rlib"]`
# (or other crate-type combinations) for a cdylib/rlib crate; all are selected by `--lib`.
LIB_KINDS = frozenset({"lib", "proc-macro", "rlib", "dylib", "cdylib", "staticlib"})

# Measured nextest runtime weights (integer seconds, rounded, minimum 1).
# Source: run 50806429469 (merge_group, four shards, 2026-12-21) JUnit testcase
# durations summed per package and per conveyor-actions test target. The split uses
# measured runtime rather than target count so the four shards balance the actual
# test-time skew (shard 1 was 46m31s against 24-29m on its peers).
MEASURED_PACKAGE_SECONDS = {
    'conveyor-actions': 8365,
    'conveyor-actions-derive': 1,
    'conveyor-analysis': 7,
    'conveyor-api': 1913,
    'conveyor-auth': 5,
    'conveyor-billing-shim': 1,
    'conveyor-blog': 13,
    'conveyor-bus': 1,
    'conveyor-deck': 2,
    'conveyor-domain': 4,
    'conveyor-host': 1,
    'conveyor-host-agent': 1,
    'conveyor-inference-router': 339,
    'conveyor-licenses': 189,
    'conveyor-media': 218,
    'conveyor-motion': 1,
    'conveyor-ops': 1,
    'conveyor-pack': 5,
    'conveyor-platform': 1,
    'conveyor-produce': 7,
    'conveyor-proof-core': 1,
    'conveyor-render': 6,
    'conveyor-research': 23,
    'conveyor-runner': 2,
    'conveyor-scientific': 10,
    'conveyor-server': 621,
    'conveyor-sheets': 1,
    'conveyor-spec-ir': 1,
    'conveyor-store': 1207,
    'conveyor-web': 1,
    'conveyor-workflow': 2,
    'conveyor-zipstore': 1,
    'walk-game': 4,
    'walk-stairs': 1,
    'walk-world': 2,
}
CONVEYOR_ACTIONS_TARGET_SECONDS = {
    'action_contract': 15,
    'action_resolution': 16,
    'actions_available': 3,
    'agent_budget': 8,
    'agent_decides_gate': 6,
    'agent_judge_reject': 8,
    'agent_run': 4,
    'agent_run_resolved': 72,
    'agent_tool_grant': 6,
    'analyse_actions': 22,
    'analyse_environment': 15,
    'analyse_registered_services': 42,
    'analysis_evidence': 5,
    'analysis_scan_run': 12,
    'andon': 9,
    'andon_enforcement': 5,
    'andon_release': 4,
    'annotations': 14,
    'app_review': 7,
    'app_review_family': 29,
    'approval_answer': 7,
    'approval_evidence': 11,
    'approval_policies': 31,
    'approval_policy_truth': 3,
    'approval_standalone': 16,
    'approval_window_decide': 5,
    'approvals': 3,
    'approvals_null_approver_email': 4,
    'arch_model_artefacts': 32,
    'architecture_artifact_type': 7,
    'architecture_artifacts': 10,
    'architecture_artifacts_retire': 8,
    'architecture_contract_vocabulary': 16,
    'architecture_contracts': 5,
    'architecture_phase_review': 13,
    'architecture_record_refresh': 5,
    'architecture_supersede_entries': 11,
    'architecture_tailoring': 20,
    'artifact_review': 7,
    'ask_board': 48,
    'asset_review': 11,
    'async_invocations': 11,
    'audit_family': 22,
    'audit_media_deliver': 15,
    'audit_report_artefacts': 13,
    'audit_variants': 27,
    'authoring': 28,
    'authoring_standard': 33,
    'authority_deny': 6,
    'autonomy_console': 15,
    'autonomy_enforcement': 52,
    'autonomy_read': 6,
    'benchmark_parity': 13,
    'benchmark_run_counts': 6,
    'benchmark_sandbox': 5,
    'benchmark_start': 7,
    'benchmark_trend_metric': 5,
    'benefit_evaluation': 12,
    'benefit_lifecycle': 49,
    'benefit_structures': 20,
    'benefit_track': 13,
    'benefits_accountability': 26,
    'blog_capture_contract': 7,
    'blog_capture_document': 6,
    'blog_commission': 29,
    'blog_core_identity': 3,
    'blog_evidence': 25,
    'blog_figures': 16,
    'blog_ingestion': 27,
    'blog_og_render': 7,
    'blog_pipeline': 165,
    'blog_pipeline_defects': 15,
    'blog_pr_status': 7,
    'blog_publish': 44,
    'blog_register': 1,
    'blog_render': 18,
    'blog_review': 52,
    'blog_review_converge': 1,
    'blog_review_fix': 7,
    'blog_seam': 7,
    'blog_seam_variable': 47,
    'blog_slice_ids': 5,
    'blog_start': 28,
    'blog_support': 1,
    'blog_verify_retrieval': 38,
    'board': 67,
    'board_satellites': 37,
    'book_campaign': 26,
    'bpmn_gateway_routing': 9,
    'brand_extract': 12,
    'browser_auth': 24,
    'bus_delivery': 6,
    'byo_tools': 10,
    'c1': 13,
    'cadence_execution': 27,
    'cadence_t10': 5,
    'call_step': 81,
    'campaign_lead': 13,
    'capability': 34,
    'capability_agents_usage': 5,
    'capability_ceiling': 1,
    'capability_merged': 8,
    'capability_tenant': 3,
    'card_binding': 18,
    'card_done_gate': 116,
    'card_handoff': 49,
    'card_meta': 3,
    'ci_scenario_attestation': 90,
    'claim_release': 7,
    'close_gate': 61,
    'close_gate_duplicate': 7,
    'closure_evidence': 1,
    'closure_gate': 37,
    'coach': 289,
    'coach_queue': 14,
    'code_analysis_work_package': 13,
    'code_duplication_evidence': 23,
    'code_duplication_work_package': 40,
    'coding_jobs': 16,
    'coding_round3': 4,
    'coding_wiring': 1,
    'coding_workspaces': 6,
    'collaboration': 10,
    'compliance_assessment': 4,
    'compliance_dashboard': 8,
    'compliance_exceptions': 21,
    'compliance_findings': 6,
    'compliance_register': 5,
    'content_benchmarks': 8,
    'content_evidence': 9,
    'content_family_reachability': 1,
    'content_spec': 7,
    'conversations': 28,
    'copilot_coverage': 1,
    'credential_rotation': 11,
    'crm_write_path': 17,
    'data_governance': 6,
    'data_lineage': 13,
    'data_metadata': 4,
    'data_quality': 7,
    'decision_ladder': 89,
    'deck_animate': 25,
    'deck_animate_stage': 1,
    'deck_output_quality': 2,
    'deck_render_base': 4,
    'deck_theme': 37,
    'decks_templates_preview': 2,
    'definition_meeting': 34,
    'demo_credit': 40,
    'demo_film': 75,
    'demo_film_ffmpeg': 27,
    'design_tokens': 16,
    'destructive_gate': 15,
    'detached_handler': 6,
    'dev_family': 23,
    'development_closure_receipt': 36,
    'development_project': 38,
    'discovery_tools': 14,
    'document_gate': 14,
    'documents_bodyless_publish': 8,
    'documents_compose_gate': 11,
    'documents_html': 5,
    'draft_apply': 14,
    'duplicate': 1,
    'email_send': 8,
    'estate_toolkit_drafts': 1,
    'estate_toolkits': 28,
    'eval_accounting': 21,
    'eval_audits': 8,
    'eval_cases': 16,
    'eval_climb_gate': 37,
    'eval_compare': 10,
    'eval_content_cases': 10,
    'eval_cost_walk': 8,
    'eval_final': 5,
    'eval_graders': 5,
    'eval_instrument_digest': 5,
    'eval_prompt_subject': 12,
    'eval_regrade': 15,
    'eval_report': 16,
    'eval_roundtrip': 5,
    'eval_runs': 21,
    'eval_served_model': 4,
    'eval_signoff': 11,
    'eval_signoff_gate': 6,
    'eval_split': 10,
    'eval_stall': 10,
    'evals': 11,
    'executor_binding': 18,
    'executor_runtime': 18,
    'external_actions': 5,
    'external_inventory': 1,
    'external_paths': 1,
    'fabric_run': 12,
    'feedback': 9,
    'film_plan': 3,
    'film_storyboard': 4,
    'film_timeline': 9,
    'flow_migration': 1,
    'framework_targets': 1,
    'gate_policy': 13,
    'gate_schema': 7,
    'generate_deck': 16,
    'generate_image': 13,
    'generate_svg': 7,
    'github_app_credential': 2,
    'github_client': 1,
    'github_reads': 1,
    'github_toolkit': 5,
    'governance_dashboard': 8,
    'governance_waiver': 14,
    'governed_assets': 13,
    'harness_role_skills': 1,
    'idempotency': 5,
    'image_budgets': 1,
    'image_prepare': 19,
    'inception_gate': 16,
    'incidents_queue': 11,
    'inference': 6,
    'inference_call_drain': 4,
    'inference_capture': 9,
    'inference_live': 1,
    'inference_refusal': 14,
    'ingest_diff': 4,
    'inspection_action': 11,
    'internal_agent_runtime': 129,
    'job_activation': 10,
    'job_authority': 8,
    'job_binding_gate': 23,
    'job_catalogue_list': 12,
    'jobs_get': 12,
    'judge': 32,
    'kata_adopt': 12,
    'kata_benchmark': 33,
    'kata_contract_instrument': 8,
    'kata_gets': 3,
    'kata_measure': 5,
    'kata_open': 7,
    'kata_revert': 7,
    'kata_tenant': 5,
    'kata_topic': 4,
    'kata_union': 5,
    'kill_switch': 5,
    'knowledge_binding': 5,
    'knowledge_read_models': 175,
    'ladder_human_gate': 24,
    'lead_capture': 8,
    'lead_qualification_handover': 18,
    'lean_corpus': 1,
    'ledger': 9,
    'lessons': 74,
    'lessons_read': 5,
    'lib': 58,
    'm3': 28,
    'm4': 18,
    'm6': 18,
    'm7': 21,
    'mcp_meta': 1,
    'mcp_tasks_contract': 1,
    'media_captions': 25,
    'media_compile_family': 2,
    'media_discovery_tools': 16,
    'media_inspect': 8,
    'media_runner_payload': 39,
    'media_selectors': 14,
    'meetings_live_events': 16,
    'messages': 10,
    'metrics': 36,
    'model_artefacts_verify': 1,
    'model_bpmn': 8,
    'music_library': 62,
    'named_verbs': 18,
    'named_verbs_u2': 23,
    'narration': 11,
    'openapi31': 5,
    'ops': 26,
    'ops_dependencies': 7,
    'ops_host': 8,
    'ops_metrics': 13,
    'ops_read': 8,
    'ops_toolkit': 12,
    'ops_write': 11,
    'parity_http_mcp': 255,
    'pi_plan_approval': 21,
    'plan_spine': 68,
    'pm_gate_proof': 15,
    'pm_gate_unit_proof': 16,
    'portfolio': 9,
    'portfolio_governance': 7,
    'positions': 69,
    'presence': 11,
    'presence_gate': 7,
    'procedure_bpmn': 15,
    'procedure_versioning': 10,
    'procedures': 24,
    'process': 49,
    'process_agent': 5,
    'process_agent_resolved': 14,
    'process_cancel': 26,
    'process_catalogue': 14,
    'process_maps': 12,
    'process_publish_audit_gate': 9,
    'process_run_output': 8,
    'process_start': 49,
    'process_step': 66,
    'process_step_agents': 5,
    'process_trace': 6,
    'produce_authoring': 5,
    'produce_blueprints': 3,
    'produce_package': 46,
    'produce_phases': 5,
    'produce_procedures': 58,
    'produce_run': 16,
    'produce_still': 7,
    'production_blueprints': 1,
    'programme_baseline': 26,
    'programme_bundle_verdict': 8,
    'programme_close': 174,
    'programme_refresh': 13,
    'programme_streams': 15,
    'project_lifecycle': 21,
    'project_promote': 4,
    'project_request_intake': 69,
    'project_start_budget': 5,
    'project_types': 3,
    'prompt_audit_executed': 4,
    'prompt_audit_identity': 7,
    'prompt_audits': 23,
    'prompt_budgets': 6,
    'prompt_compile': 17,
    'prompt_identity': 13,
    'prompt_knowledge': 11,
    'prompt_recipes': 43,
    'proof_bridge_witnesses': 1,
    'proof_package': 1,
    'proof_policy_s5': 4,
    'proof_programme': 1,
    'proof_render': 1,
    'proof_seed_policy': 13,
    'proof_trace': 9,
    'proofs_attest': 9,
    'proofs_catalogue': 4,
    'proofs_record': 46,
    'proofs_reverify': 12,
    'queues': 5,
    'raci': 24,
    'reclosure_evidence': 1,
    'record_actions': 7,
    'record_etag': 6,
    'refinement_gate': 4,
    'register_msp_depth': 24,
    'registry': 20,
    'release_layers': 7,
    'research_evidence': 7,
    'research_tools': 18,
    'response_vocabulary': 30,
    'review_inbox': 16,
    'rework_path': 20,
    'rework_reading': 8,
    'risk_dashboard': 12,
    'risk_register': 30,
    'run_capability': 21,
    'run_overdue': 9,
    'run_repeat_guard': 10,
    'run_scenario_binding': 11,
    'run_step_gate': 11,
    'runbooks': 11,
    'runs': 14,
    'runs_job_link': 6,
    'runs_nudge': 20,
    'runway': 7,
    's3_wire': 1,
    'safe_cadence': 9,
    'safe_levels': 7,
    'safe_work_items': 14,
    'sales_lead_order': 13,
    'scene_plan': 12,
    'schema_contract': 5,
    'scientific_tools': 1,
    'service_endpoint_engine': 4,
    'service_endpoint_probe': 13,
    'service_endpoint_registration': 15,
    'sheets': 10,
    'site_actions': 12,
    'site_inventory': 1,
    'skill_allowlists': 1,
    'sop_ingestion': 92,
    'speech_transcribe': 16,
    'speech_voices': 4,
    'spine_gates': 89,
    'spine_msp': 32,
    'static_insert': 12,
    'step_judge_decisions': 10,
    'storage_actions': 5,
    'storyboard_assets': 9,
    'storyboard_branches': 35,
    'storyboard_draft': 6,
    'storyboard_export': 15,
    'storyboard_panel': 10,
    'storyboard_panel_authoring': 7,
    'storyboard_snapshots': 6,
    'strata_env': 1,
    'strata_live': 1,
    'strata_live_action': 4,
    'strategy_capability': 14,
    'studio_captions': 8,
    'studio_clip_ops': 20,
    'studio_collab': 10,
    'studio_generate': 6,
    'studio_loudness': 1,
    'studio_media': 14,
    'studio_proposals': 4,
    'studio_render': 5,
    'studio_timeline': 29,
    't14_live_receipts': 1,
    'test_decision_kinds': 14,
    'timeout': 4,
    'togaf_artifact_requirements': 14,
    'togaf_close_gate': 6,
    'togaf_kata_outcome': 11,
    'togaf_phase_g': 17,
    'togaf_profile_gates': 47,
    'tool_authoring': 56,
    'tool_bindings': 18,
    'tool_budget': 22,
    'tool_byo_publication': 5,
    'tool_catalogue': 14,
    'tool_credentials': 4,
    'tool_destinations': 11,
    'tool_execution_destructive': 4,
    'tool_input_schema': 4,
    'tool_job_path': 1,
    'tool_job_storage': 1,
    'tool_ledger': 6,
    'tool_platform': 86,
    'tool_progress': 9,
    'tool_promotion': 1,
    'tool_provenance': 1,
    'tool_publish_idempotency': 6,
    'tool_spend_budget': 5,
    'tool_store': 1,
    'tool_timeout_class': 1,
    'tool_v1_migration': 1,
    'toolkit_catalogue': 1,
    'toolkit_publish_live': 1,
    'trace_link_ends': 18,
    'tranche_retire': 9,
    'tranche_review_docs': 5,
    'tranche_review_evidence': 8,
    'tranche_review_exit': 14,
    'usage_ledger': 7,
    'usage_quota': 5,
    'verify_recording': 6,
    'video_contract': 13,
    'video_dialects': 22,
    'video_stages': 1,
    'vo_lines': 6,
    'vo_pack': 20,
    'w1': 23,
    'walkthrough_chain': 28,
    'webdesign': 31,
    'wip_handoff': 19,
    'work_package_dod': 36,
    'work_package_dor': 3,
    'work_package_e2e': 11,
    'work_package_gate_chain': 39,
    'work_package_lean': 9,
    'work_package_read': 7,
    'work_package_roles': 1,
    'work_package_scope': 4,
    'work_package_step_declaration': 27,
    'workers_leases': 13,
    'workflow_runs': 39,
    'workflow_trace_export': 11,
    'workflows': 16,
    'write_path': 56,
    'youtube': 32,
    'youtube_live': 1,
    'youtube_media': 16,
    'youtube_publish': 11,
    'youtube_transport': 1,
}


@dataclass(frozen=True)
class Package:
    """One workspace member: name, test targets, lib flag and measured runtime weights."""

    name: str
    tests: tuple[str, ...]
    has_lib: bool
    weight: int
    test_weights: tuple[tuple[str, int], ...] = ()
    lib_weight: int = 1


def workspace_packages(root: Path) -> list[Package]:
    """Every workspace member's test targets, from `cargo metadata --no-deps` (no compile)."""
    completed = subprocess.run(
        ["cargo", "metadata", "--no-deps", "--format-version", "1"],
        cwd=root,
        capture_output=True,
        text=True,
        check=False,
    )
    if completed.returncode != 0:
        sys.exit(f"cargo metadata failed: {completed.stderr.strip()[:400]}")
    metadata = json.loads(completed.stdout)
    members = set(metadata.get("workspace_members") or [])
    workspace_names = {
        package["name"]
        for package in metadata.get("packages") or []
        if package.get("id") in members
    }
    # The measured runtime table belongs to the conveyor workspace (it includes
    # `conveyor-actions`). A synthetic fixture workspace without that package falls back to
    # the deterministic target-count weight so splitter unit fixtures stay portable.
    use_measured = "conveyor-actions" in workspace_names
    packages: list[Package] = []
    for package in metadata.get("packages") or []:
        if package.get("id") not in members:
            continue
        name = package["name"]
        targets = package.get("targets") or []
        tests = tuple(
            sorted(target["name"] for target in targets if "test" in (target.get("kind") or []))
        )
        has_lib = any(LIB_KINDS & set(target.get("kind") or []) for target in targets)
        if not use_measured:
            test_weights = ()
            lib_weight = 1
            weight = len(tests) + (1 if has_lib else 0)
        elif name == "conveyor-actions":
            # Split package: each test target carries its own measured runtime.
            test_weights = tuple(
                (test, CONVEYOR_ACTIONS_TARGET_SECONDS.get(test, 1)) for test in tests
            )
            lib_weight = CONVEYOR_ACTIONS_TARGET_SECONDS.get("lib", 1) if has_lib else 1
            weight = sum(w for _, w in test_weights) + (lib_weight if has_lib else 0)
        else:
            test_weights = ()
            lib_weight = 1
            weight = MEASURED_PACKAGE_SECONDS.get(name, 1)
        packages.append(
            Package(
                name=name,
                tests=tests,
                has_lib=has_lib,
                weight=max(1, weight),
                test_weights=test_weights,
                lib_weight=lib_weight,
            )
        )
    if not packages:
        sys.exit("cargo metadata reported no workspace members")
    return sorted(packages, key=lambda package: package.name)


def parse_packages(raw: str | None, packages: list[Package]) -> list[Package] | None:
    """The selected package subset from `--packages` (JSON list/object or comma list)."""
    if raw is None:
        return None
    text = raw.strip()
    if not text:
        sys.exit("--packages: empty selection; omit it for the full workspace")
    if text.startswith("["):
        try:
            names = json.loads(text)
        except json.JSONDecodeError as exc:
            sys.exit(f"--packages: invalid JSON list: {exc}")
    elif text.startswith("{"):
        try:
            data = json.loads(text)
        except json.JSONDecodeError as exc:
            sys.exit(f"--packages: invalid JSON object: {exc}")
        names = data.get("packages") if isinstance(data, dict) else None
    else:
        names = [name for name in re.split(r"[,\s]+", text) if name]
    if not isinstance(names, list) or not all(isinstance(name, str) for name in names):
        sys.exit("--packages: expected a JSON list of package names or a plan object")
    names = sorted(set(name.strip() for name in names if name.strip()))
    if not names:
        sys.exit("--packages: empty selection; omit it for the full workspace")
    known = {package.name for package in packages}
    unknown = [name for name in names if name not in known]
    if unknown:
        sys.exit(f"--packages names non-member package(s): {', '.join(unknown)}")
    selected = set(names)
    return [package for package in packages if package.name in selected]


def _new_group(shard: int) -> dict:
    return {
        "shard": shard,
        "packages": [],
        "slices": [],
        "weight": 0,
    }


def assign(packages: list[Package], of: int) -> dict:
    """The balanced assignment: one whole-package list plus split slices per shard."""
    if not 1 <= of <= 4:
        sys.exit("--of must be between 1 and 4")
    if not packages:
        sys.exit("no packages selected")
    groups = [_new_group(index + 1) for index in range(of)]
    total = sum(package.weight for package in packages)
    ideal = total / of
    # A package larger than an ideal shard cannot be balanced whole; split it into targets.
    split = [package for package in packages if package.weight > ideal]
    split_names = {package.name for package in split}
    whole = [package for package in packages if package.name not in split_names]

    def least_loaded() -> dict:
        return min(groups, key=lambda group: (group["weight"], group["shard"]))

    # Whole packages: descending weight, then name, so placement never depends on metadata order.
    for package in sorted(whole, key=lambda package: (-package.weight, package.name)):
        target = least_loaded()
        target["packages"].append(package.name)
        target["weight"] += package.weight

    # Split packages: each target is one unit, weighted by its measured runtime. Targets are
    # placed longest-first (LPT) to balance the shard runtime, then the lib target.
    for package in sorted(split, key=lambda package: (-package.weight, package.name)):
        slices = {
            group["shard"]: {
                "package": package.name,
                "tests": [],
                "lib": False,
            }
            for group in groups
        }
        if package.test_weights:
            weights = dict(package.test_weights)
            lib_weight = package.lib_weight
        else:
            # A whole package that exceeded the ideal shard (e.g. one lib-only package in a
            # small workspace) keeps its measured weight on its single target; distribute a
            # multi-target package's weight across its units.
            units = list(package.tests) + (["__lib__"] if package.has_lib else [])
            count = max(1, len(units))
            share, extra = divmod(package.weight, count)
            weights = {}
            for index, test in enumerate(package.tests):
                weights[test] = max(1, share + (1 if index < extra else 0))
            lib_index = len(package.tests)
            lib_weight = max(1, share + (1 if lib_index < extra else 0))
        for name in sorted(package.tests, key=lambda test: (-weights.get(test, 1), test)):
            target = least_loaded()
            target["weight"] += weights.get(name, 1)
            slices[target["shard"]]["tests"].append(name)
        if package.has_lib:
            target = least_loaded()
            target["weight"] += lib_weight
            slices[target["shard"]]["lib"] = True
        for group in groups:
            slice_ = slices[group["shard"]]
            if slice_["tests"] or slice_["lib"]:
                slice_["tests"].sort()
                group["slices"].append(slice_)

    for group in groups:
        group["packages"].sort()
        group["slices"].sort(key=lambda slice_: slice_["package"])
    return {
        "of": of,
        "split_packages": sorted(split_names),
        "groups": groups,
    }


def group_arguments(group: dict) -> list[str]:
    """The nextest argv lines for one shard: whole packages first, then one per split slice."""
    lines: list[str] = []
    if group["packages"]:
        lines.append(" ".join(f"-p {name}" for name in group["packages"]))
    for slice_ in group["slices"]:
        args = ["-p", slice_["package"]]
        for name in slice_["tests"]:
            args.extend(["--test", name])
        if slice_["lib"]:
            args.append("--lib")
        lines.append(" ".join(args))
    return lines


def empty_groups(assignment: dict) -> list[int]:
    """Shards in an assignment that selected no target."""
    return [
        group["shard"]
        for group in assignment["groups"]
        if group["weight"] == 0 or not group_arguments(group)
    ]


def plan_for(packages: list[Package], selected: list[Package] | None) -> dict:
    """The CI plan for the full workspace or an affected selection (#2805)."""
    all_names = [package.name for package in packages]
    full_assignment = assign(packages, 4)
    gaps = empty_groups(full_assignment)
    if gaps:
        sys.exit(f"the full workspace assignment leaves empty shard(s): {gaps}")
    full_plan = {
        "mode": "full",
        "of": 4,
        "shards": [1, 2, 3, 4],
        "packages": all_names,
    }
    if selected is None or {package.name for package in selected} == set(all_names):
        return full_plan
    selected_names = sorted(package.name for package in selected)
    if not selected:
        sys.exit("no packages selected")
    full_max_weight = max(group["weight"] for group in full_assignment["groups"])
    for of in range(1, 5):
        assignment = assign(selected, of)
        if empty_groups(assignment):
            continue
        weights = [group["weight"] for group in assignment["groups"]]
        if min(weights) <= 0 or max(weights) > 1.5 * min(weights):
            continue
        if max(weights) > full_max_weight:
            continue
        return {
            "mode": "affected",
            "of": of,
            "shards": list(range(1, of + 1)),
            "packages": selected_names,
        }
    # Fail safe: never put a heavy selection on an unsafe single leg; run the full four shards.
    return full_plan


def github_output(plan: dict) -> list[str]:
    """The GITHUB_OUTPUT lines classify appends for a plan (#2805)."""
    if plan["mode"] == "full":
        return [
            "shard_plan=full",
            "shard_of=4",
            'shard_matrix={"shard":[1,2,3,4]}',
            'shard_plan_matrix={"include":[{"label":"full"}]}',
            "shard_packages=",
        ]
    label = f"affected:{plan['of']}"
    return [
        f"shard_plan={label}",
        f"shard_of={plan['of']}",
        "shard_matrix=" + json.dumps({"shard": plan["shards"]}),
        "shard_plan_matrix=" + json.dumps({"include": [{"label": label}]}),
        "shard_packages=" + json.dumps(plan["packages"]),
    ]


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--shard", type=int, default=1, help="1-based shard index")
    parser.add_argument("--of", type=int, default=4, help="number of shards (1..4)")
    parser.add_argument("--json", action="store_true", help="print the whole assignment as JSON")
    parser.add_argument(
        "--packages",
        help="selected package list: JSON array, affected-plan object, or comma list",
    )
    parser.add_argument("--plan", action="store_true", help="print the CI shard plan JSON")
    parser.add_argument(
        "--github-output",
        action="store_true",
        help="with --plan: print GITHUB_OUTPUT lines instead of the JSON plan",
    )
    parser.add_argument(
        "--root",
        default=os.environ.get("GITHUB_WORKSPACE") or os.getcwd(),
        help="workspace root (default: $GITHUB_WORKSPACE or cwd)",
    )
    args = parser.parse_args(argv)

    packages = workspace_packages(Path(args.root))
    selected = parse_packages(args.packages, packages)
    if args.plan:
        plan = plan_for(packages, selected)
        if args.github_output:
            for line in github_output(plan):
                print(line)
        else:
            print(json.dumps(plan, indent=2))
        return 0
    if not 1 <= args.of <= 4:
        sys.exit("--of must be between 1 and 4")
    if not 1 <= args.shard <= args.of:
        sys.exit("--shard must be between 1 and --of")

    chosen = selected if selected is not None else packages
    assignment = assign(chosen, args.of)
    if args.json:
        gaps = empty_groups(assignment)
        if gaps:
            sys.exit(f"shard assignment of {args.of} leaves empty shard(s): {gaps}")
        mode = (
            "full"
            if selected is None or {p.name for p in selected} == {p.name for p in packages}
            else "affected"
        )
        print(
            json.dumps(
                {
                    "mode": mode,
                    "of": args.of,
                    "shards": list(range(1, args.of + 1)),
                    "selected_packages": sorted(p.name for p in chosen),
                    **assignment,
                },
                indent=2,
            )
        )
        return 0
    group = assignment["groups"][args.shard - 1]
    if group["weight"] == 0 or not group_arguments(group):
        sys.exit(f"shard {args.shard} of {args.of} was assigned no test target")
    gaps = empty_groups(assignment)
    if gaps:
        sys.exit(f"shard assignment of {args.of} leaves empty shard(s): {gaps}")
    for line in group_arguments(group):
        print(line)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
