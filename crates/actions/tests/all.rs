//! Merged integration-test binary: every direct tests/*.rs file is a module (issue #1893).

#![recursion_limit = "512"]

#[path = "action_contract.rs"]
mod action_contract;
#[path = "action_resolution.rs"]
mod action_resolution;
#[path = "actions_available.rs"]
mod actions_available;
#[path = "agent_autonomy.rs"]
mod agent_autonomy;
#[path = "agent_autonomy_development.rs"]
mod agent_autonomy_development;
#[path = "agent_autonomy_starters.rs"]
mod agent_autonomy_starters;
#[path = "agent_budget.rs"]
mod agent_budget;
#[path = "agent_decides_gate.rs"]
mod agent_decides_gate;
#[path = "agent_evidence_bridge.rs"]
mod agent_evidence_bridge;
#[path = "agent_judge_reject.rs"]
mod agent_judge_reject;
#[path = "agent_run.rs"]
mod agent_run;
#[path = "agent_run_resolved.rs"]
mod agent_run_resolved;
#[path = "agent_tool_grant.rs"]
mod agent_tool_grant;
#[path = "analyse_actions.rs"]
mod analyse_actions;
#[path = "analyse_environment.rs"]
mod analyse_environment;
#[path = "analyse_registered_services.rs"]
mod analyse_registered_services;
#[path = "analysis_evidence.rs"]
mod analysis_evidence;
#[path = "analysis_scan_run.rs"]
mod analysis_scan_run;
#[path = "andon.rs"]
mod andon;
#[path = "andon_enforcement.rs"]
mod andon_enforcement;
#[path = "andon_release.rs"]
mod andon_release;
#[path = "annotations.rs"]
mod annotations;
#[path = "app_review.rs"]
mod app_review;
#[path = "app_review_family.rs"]
mod app_review_family;
#[path = "approval_answer.rs"]
mod approval_answer;
#[path = "approval_evidence.rs"]
mod approval_evidence;
#[path = "approval_policies.rs"]
mod approval_policies;
#[path = "approval_policy_truth.rs"]
mod approval_policy_truth;
#[path = "approval_run_starter.rs"]
mod approval_run_starter;
#[path = "approval_standalone.rs"]
mod approval_standalone;
#[path = "approval_window_decide.rs"]
mod approval_window_decide;
#[path = "approvals.rs"]
mod approvals;
#[path = "approvals_null_approver_email.rs"]
mod approvals_null_approver_email;
#[path = "arch_adm_content.rs"]
mod arch_adm_content;
#[path = "arch_biz_packages.rs"]
mod arch_biz_packages;
#[path = "arch_data_packages.rs"]
mod arch_data_packages;
#[path = "arch_delivered_models.rs"]
mod arch_delivered_models;
#[path = "arch_model_artefacts.rs"]
mod arch_model_artefacts;
#[path = "arch_model_packages.rs"]
mod arch_model_packages;
#[path = "arch_package_content.rs"]
mod arch_package_content;
#[path = "arch_prelim_packages.rs"]
mod arch_prelim_packages;
#[path = "arch_principles_packages.rs"]
mod arch_principles_packages;
#[path = "arch_role_grants.rs"]
mod arch_role_grants;
#[path = "arch_strategy_session.rs"]
mod arch_strategy_session;
#[path = "architecture_artifact_approval.rs"]
mod architecture_artifact_approval;
#[path = "architecture_artifact_type.rs"]
mod architecture_artifact_type;
#[path = "architecture_artifacts.rs"]
mod architecture_artifacts;
#[path = "architecture_artifacts_retire.rs"]
mod architecture_artifacts_retire;
#[path = "architecture_contract_vocabulary.rs"]
mod architecture_contract_vocabulary;
#[path = "architecture_contracts.rs"]
mod architecture_contracts;
#[path = "architecture_phase_review.rs"]
mod architecture_phase_review;
#[path = "architecture_record_refresh.rs"]
mod architecture_record_refresh;
#[path = "architecture_supersede_entries.rs"]
mod architecture_supersede_entries;
#[path = "architecture_tailoring.rs"]
mod architecture_tailoring;
#[path = "artifact_review.rs"]
mod artifact_review;
#[path = "ask_board.rs"]
mod ask_board;
#[path = "asset_review.rs"]
mod asset_review;
#[path = "async_invocations.rs"]
mod async_invocations;
#[path = "audit_family.rs"]
mod audit_family;
#[path = "audit_media_deliver.rs"]
mod audit_media_deliver;
#[path = "audit_report_artefacts.rs"]
mod audit_report_artefacts;
#[path = "audit_variants.rs"]
mod audit_variants;
#[path = "authoring.rs"]
mod authoring;
#[path = "authoring_assistant.rs"]
mod authoring_assistant;
#[path = "authoring_promote_registry.rs"]
mod authoring_promote_registry;
#[path = "authoring_standard.rs"]
mod authoring_standard;
#[path = "authority_deny.rs"]
mod authority_deny;
#[path = "autonomy_console.rs"]
mod autonomy_console;
#[path = "autonomy_enforcement.rs"]
mod autonomy_enforcement;
#[path = "autonomy_read.rs"]
mod autonomy_read;
#[path = "b023_pilot_defects.rs"]
mod b023_pilot_defects;
#[path = "b023_review_batch.rs"]
mod b023_review_batch;
#[path = "benchmark_parity.rs"]
mod benchmark_parity;
#[path = "benchmark_run_counts.rs"]
mod benchmark_run_counts;
#[path = "benchmark_sandbox.rs"]
mod benchmark_sandbox;
#[path = "benchmark_start.rs"]
mod benchmark_start;
#[path = "benchmark_trend_metric.rs"]
mod benchmark_trend_metric;
#[path = "benefit_evaluation.rs"]
mod benefit_evaluation;
#[path = "benefit_lifecycle.rs"]
mod benefit_lifecycle;
#[path = "benefit_structures.rs"]
mod benefit_structures;
#[path = "benefit_track.rs"]
mod benefit_track;
#[path = "benefits_accountability.rs"]
mod benefits_accountability;
#[path = "blog_capture_contract.rs"]
mod blog_capture_contract;
#[path = "blog_capture_document.rs"]
mod blog_capture_document;
#[path = "blog_commission.rs"]
mod blog_commission;
#[path = "blog_core_identity.rs"]
mod blog_core_identity;
#[path = "blog_evidence.rs"]
mod blog_evidence;
#[path = "blog_figures.rs"]
mod blog_figures;
#[path = "blog_ingestion.rs"]
mod blog_ingestion;
#[path = "blog_og_render.rs"]
mod blog_og_render;
#[path = "blog_pipeline.rs"]
mod blog_pipeline;
#[path = "blog_pipeline_defects.rs"]
mod blog_pipeline_defects;
#[path = "blog_pr_status.rs"]
mod blog_pr_status;
#[path = "blog_publish.rs"]
mod blog_publish;
#[path = "blog_register.rs"]
mod blog_register;
#[path = "blog_render.rs"]
mod blog_render;
#[path = "blog_review.rs"]
mod blog_review;
#[path = "blog_review_converge.rs"]
mod blog_review_converge;
#[path = "blog_review_fix.rs"]
mod blog_review_fix;
#[path = "blog_seam.rs"]
mod blog_seam;
#[path = "blog_seam_variable.rs"]
mod blog_seam_variable;
#[path = "blog_slice_ids.rs"]
mod blog_slice_ids;
#[path = "blog_start.rs"]
mod blog_start;
#[path = "blog_support.rs"]
mod blog_support;
#[path = "blog_verify_retrieval.rs"]
mod blog_verify_retrieval;
#[path = "board.rs"]
mod board;
#[path = "board_satellites.rs"]
mod board_satellites;
#[path = "book_campaign.rs"]
mod book_campaign;
#[path = "bpmn_gateway_routing.rs"]
mod bpmn_gateway_routing;
#[path = "brand_extract.rs"]
mod brand_extract;
#[path = "browser_auth.rs"]
mod browser_auth;
#[path = "bus_delivery.rs"]
mod bus_delivery;
#[path = "byo_tools.rs"]
mod byo_tools;
#[path = "c1.rs"]
mod c1;
#[path = "cadence_execution.rs"]
mod cadence_execution;
#[path = "cadence_t10.rs"]
mod cadence_t10;
#[path = "call_step.rs"]
mod call_step;
#[path = "campaign_lead.rs"]
mod campaign_lead;
#[path = "capability.rs"]
mod capability;
#[path = "capability_agents_usage.rs"]
mod capability_agents_usage;
#[path = "capability_ceiling.rs"]
mod capability_ceiling;
#[path = "capability_merged.rs"]
mod capability_merged;
#[path = "capability_tenant.rs"]
mod capability_tenant;
#[path = "card_binding.rs"]
mod card_binding;
#[path = "card_done_gate.rs"]
mod card_done_gate;
#[path = "card_handoff.rs"]
mod card_handoff;
#[path = "card_meta.rs"]
mod card_meta;
#[path = "card_process_start.rs"]
mod card_process_start;
#[path = "channel_text.rs"]
mod channel_text;
#[path = "ci_scenario_attestation.rs"]
mod ci_scenario_attestation;
#[path = "claim_release.rs"]
mod claim_release;
#[path = "close_gate.rs"]
mod close_gate;
#[path = "close_gate_duplicate.rs"]
mod close_gate_duplicate;
#[path = "closure_evidence.rs"]
mod closure_evidence;
#[path = "closure_facts.rs"]
mod closure_facts;
#[path = "closure_gate.rs"]
mod closure_gate;
#[path = "closure_honesty.rs"]
mod closure_honesty;
#[path = "coach.rs"]
mod coach;
#[path = "coach_queue.rs"]
mod coach_queue;
#[path = "code_analysis_work_package.rs"]
mod code_analysis_work_package;
#[path = "code_duplication_evidence.rs"]
mod code_duplication_evidence;
#[path = "code_duplication_work_package.rs"]
mod code_duplication_work_package;
#[path = "coding_jobs.rs"]
mod coding_jobs;
#[path = "coding_round3.rs"]
mod coding_round3;
#[path = "coding_wiring.rs"]
mod coding_wiring;
#[path = "coding_workspaces.rs"]
mod coding_workspaces;
#[path = "collaboration.rs"]
mod collaboration;
#[path = "compliance_assessment.rs"]
mod compliance_assessment;
#[path = "compliance_dashboard.rs"]
mod compliance_dashboard;
#[path = "compliance_exceptions.rs"]
mod compliance_exceptions;
#[path = "compliance_findings.rs"]
mod compliance_findings;
#[path = "compliance_register.rs"]
mod compliance_register;
#[path = "content_benchmarks.rs"]
mod content_benchmarks;
#[path = "content_build_verify.rs"]
mod content_build_verify;
#[path = "content_checks.rs"]
mod content_checks;
#[path = "content_delivery.rs"]
mod content_delivery;
#[path = "content_e2e.rs"]
mod content_e2e;
#[path = "content_evidence.rs"]
mod content_evidence;
#[path = "content_family_reachability.rs"]
mod content_family_reachability;
#[path = "content_figures.rs"]
mod content_figures;
#[path = "content_multimedia_assets.rs"]
mod content_multimedia_assets;
#[path = "content_newsletter.rs"]
mod content_newsletter;
#[path = "content_public_links.rs"]
mod content_public_links;
#[path = "content_qa.rs"]
mod content_qa;
#[path = "content_roles.rs"]
mod content_roles;
#[path = "content_spec.rs"]
mod content_spec;
#[path = "content_video_inputs.rs"]
mod content_video_inputs;
#[path = "content_website_adapter.rs"]
mod content_website_adapter;
#[path = "content_workbench.rs"]
mod content_workbench;
#[path = "content_workflow.rs"]
mod content_workflow;
#[path = "conversations.rs"]
mod conversations;
#[path = "copilot_coverage.rs"]
mod copilot_coverage;
#[path = "credential_rotation.rs"]
mod credential_rotation;
#[path = "crm_write_path.rs"]
mod crm_write_path;
#[path = "data_governance.rs"]
mod data_governance;
#[path = "data_lineage.rs"]
mod data_lineage;
#[path = "data_metadata.rs"]
mod data_metadata;
#[path = "data_quality.rs"]
mod data_quality;
#[path = "decision_ladder.rs"]
mod decision_ladder;
#[path = "deck_animate.rs"]
mod deck_animate;
#[path = "deck_animate_stage.rs"]
mod deck_animate_stage;
#[path = "deck_output_quality.rs"]
mod deck_output_quality;
#[path = "deck_render_base.rs"]
mod deck_render_base;
#[path = "deck_theme.rs"]
mod deck_theme;
#[path = "decks_templates_preview.rs"]
mod decks_templates_preview;
#[path = "definition_meeting.rs"]
mod definition_meeting;

#[path = "delivery_executor.rs"]
mod delivery_executor;
#[path = "delivery_tool_grants.rs"]
mod delivery_tool_grants;
#[path = "demo_credit.rs"]
mod demo_credit;
#[path = "demo_film.rs"]
mod demo_film;
#[path = "demo_film_ffmpeg.rs"]
mod demo_film_ffmpeg;
#[path = "demo_film_live_evidence.rs"]
mod demo_film_live_evidence;
#[path = "demo_film_package_live_evidence.rs"]
mod demo_film_package_live_evidence;
#[path = "denial_floor.rs"]
mod denial_floor;
#[path = "design_tokens.rs"]
mod design_tokens;
#[path = "destructive_gate.rs"]
mod destructive_gate;
#[path = "dev_family.rs"]
mod dev_family;
#[path = "dev_gate_set.rs"]
mod dev_gate_set;
#[path = "development_closure_receipt.rs"]
mod development_closure_receipt;
#[path = "development_merge_gate_run_scoped.rs"]
mod development_merge_gate_run_scoped;
#[path = "development_pr_actions.rs"]
mod development_pr_actions;
#[path = "development_project.rs"]
mod development_project;
#[path = "discovery_tools.rs"]
mod discovery_tools;
#[path = "document_gate.rs"]
mod document_gate;
#[path = "documents_bodyless_publish.rs"]
mod documents_bodyless_publish;
#[path = "documents_compose_gate.rs"]
mod documents_compose_gate;
#[path = "documents_html.rs"]
mod documents_html;
#[path = "draft_apply.rs"]
mod draft_apply;
#[path = "email_send.rs"]
mod email_send;
#[path = "erp.rs"]
mod erp;
#[path = "erp_toolkit.rs"]
mod erp_toolkit;
#[path = "estate_toolkit_drafts.rs"]
mod estate_toolkit_drafts;
#[path = "estate_toolkits.rs"]
mod estate_toolkits;
#[path = "eval_accounting.rs"]
mod eval_accounting;
#[path = "eval_audits.rs"]
mod eval_audits;
#[path = "eval_cases.rs"]
mod eval_cases;
#[path = "eval_climb_gate.rs"]
mod eval_climb_gate;
#[path = "eval_compare.rs"]
mod eval_compare;
#[path = "eval_content_cases.rs"]
mod eval_content_cases;
#[path = "eval_cost_walk.rs"]
mod eval_cost_walk;
#[path = "eval_final.rs"]
mod eval_final;
#[path = "eval_graders.rs"]
mod eval_graders;
#[path = "eval_instrument_digest.rs"]
mod eval_instrument_digest;
#[path = "eval_prompt_subject.rs"]
mod eval_prompt_subject;
#[path = "eval_regrade.rs"]
mod eval_regrade;
#[path = "eval_report.rs"]
mod eval_report;
#[path = "eval_roundtrip.rs"]
mod eval_roundtrip;
#[path = "eval_runs.rs"]
mod eval_runs;
#[path = "eval_served_model.rs"]
mod eval_served_model;
#[path = "eval_signoff.rs"]
mod eval_signoff;
#[path = "eval_signoff_gate.rs"]
mod eval_signoff_gate;
#[path = "eval_split.rs"]
mod eval_split;
#[path = "eval_stall.rs"]
mod eval_stall;
#[path = "evals.rs"]
mod evals;
#[path = "executor_binding.rs"]
mod executor_binding;
#[path = "executor_runtime.rs"]
mod executor_runtime;
#[path = "external_actions.rs"]
mod external_actions;
#[path = "external_inventory.rs"]
mod external_inventory;
#[path = "external_paths.rs"]
mod external_paths;
#[path = "fabric_run.rs"]
mod fabric_run;
#[path = "feedback.rs"]
mod feedback;
#[path = "film_plan.rs"]
mod film_plan;
#[path = "film_storyboard.rs"]
mod film_storyboard;
#[path = "film_timeline.rs"]
mod film_timeline;
#[path = "flow_migration.rs"]
mod flow_migration;
#[path = "framework_targets.rs"]
mod framework_targets;
#[path = "gate_policy.rs"]
mod gate_policy;
#[path = "gate_schema.rs"]
mod gate_schema;
#[path = "generate_deck.rs"]
mod generate_deck;
#[path = "generate_image.rs"]
mod generate_image;
#[path = "generate_svg.rs"]
mod generate_svg;
#[path = "github_app_credential.rs"]
mod github_app_credential;
#[path = "github_channel.rs"]
mod github_channel;
#[path = "github_client.rs"]
mod github_client;
#[path = "github_reads.rs"]
mod github_reads;
#[path = "github_toolkit.rs"]
mod github_toolkit;
#[path = "governance_dashboard.rs"]
mod governance_dashboard;
#[path = "governance_waiver.rs"]
mod governance_waiver;
#[path = "governed_assets.rs"]
mod governed_assets;
#[path = "harness_role_skills.rs"]
mod harness_role_skills;
#[path = "helper_reads.rs"]
mod helper_reads;
#[path = "idempotency.rs"]
mod idempotency;
#[path = "image_budgets.rs"]
mod image_budgets;
#[path = "image_prepare.rs"]
mod image_prepare;
#[path = "inception_gate.rs"]
mod inception_gate;
#[path = "incidents_queue.rs"]
mod incidents_queue;
#[path = "inference.rs"]
mod inference;
#[path = "inference_call_drain.rs"]
mod inference_call_drain;
#[path = "inference_capture.rs"]
mod inference_capture;
#[path = "inference_live.rs"]
mod inference_live;
#[path = "inference_refusal.rs"]
mod inference_refusal;
#[path = "ingest_diff.rs"]
mod ingest_diff;
#[path = "input_validation.rs"]
mod input_validation;
#[path = "internal_agent_runtime.rs"]
mod internal_agent_runtime;
#[path = "jeveration_text_to_image.rs"]
mod jeveration_text_to_image;
#[path = "job_activation.rs"]
mod job_activation;
#[path = "job_authority.rs"]
mod job_authority;
#[path = "job_binding_gate.rs"]
mod job_binding_gate;
#[path = "job_catalogue_list.rs"]
mod job_catalogue_list;
#[path = "jobs_get.rs"]
mod jobs_get;
#[path = "judge.rs"]
mod judge;
#[path = "judge_router.rs"]
mod judge_router;
#[path = "kata_adopt.rs"]
mod kata_adopt;
#[path = "kata_benchmark.rs"]
mod kata_benchmark;
#[path = "kata_contract_instrument.rs"]
mod kata_contract_instrument;
#[path = "kata_gets.rs"]
mod kata_gets;
#[path = "kata_measure.rs"]
mod kata_measure;
#[path = "kata_open.rs"]
mod kata_open;
#[path = "kata_revert.rs"]
mod kata_revert;
#[path = "kata_tenant.rs"]
mod kata_tenant;
#[path = "kata_topic.rs"]
mod kata_topic;
#[path = "kata_union.rs"]
mod kata_union;
#[path = "keybind_gap_c2_signup.rs"]
mod keybind_gap_c2_signup;
#[path = "keybind_gap_ci.rs"]
mod keybind_gap_ci;
#[path = "keybind_gap_coding_toolkit.rs"]
mod keybind_gap_coding_toolkit;
#[path = "keybind_gap_connections.rs"]
mod keybind_gap_connections;
#[path = "keybind_gap_content_estate.rs"]
mod keybind_gap_content_estate;
#[path = "keybind_gap_governance_claims.rs"]
mod keybind_gap_governance_claims;
#[path = "keybind_gap_media.rs"]
mod keybind_gap_media;
#[path = "keybind_gap_produce_decks.rs"]
mod keybind_gap_produce_decks;
#[path = "keybind_gap_provisioning_lsr.rs"]
mod keybind_gap_provisioning_lsr;
#[path = "keybind_gap_spec_evidence.rs"]
mod keybind_gap_spec_evidence;
#[path = "keybind_gap_superseded_fixes.rs"]
mod keybind_gap_superseded_fixes;
#[path = "keybind_gap_wave2_closures_ops.rs"]
mod keybind_gap_wave2_closures_ops;
#[path = "keybind_gap_wave2_closures_t10.rs"]
mod keybind_gap_wave2_closures_t10;
#[path = "keybind_gap_wave2_closures_t20.rs"]
mod keybind_gap_wave2_closures_t20;
#[path = "kill_switch.rs"]
mod kill_switch;
#[path = "knowledge_binding.rs"]
mod knowledge_binding;
#[path = "knowledge_read_models.rs"]
mod knowledge_read_models;
#[path = "ladder_human_gate.rs"]
mod ladder_human_gate;
#[path = "ladder_laya.rs"]
mod ladder_laya;
#[path = "large_solution_exclusion.rs"]
mod large_solution_exclusion;
#[path = "lead_capture.rs"]
mod lead_capture;
#[path = "lead_qualification_handover.rs"]
mod lead_qualification_handover;
#[path = "lean_corpus.rs"]
mod lean_corpus;
#[path = "ledger.rs"]
mod ledger;
#[path = "lessons.rs"]
mod lessons;
#[path = "lessons_read.rs"]
mod lessons_read;
#[path = "m3.rs"]
mod m3;
#[path = "m4.rs"]
mod m4;
#[path = "m6.rs"]
mod m6;
#[path = "m7.rs"]
mod m7;
#[path = "machine_channel_refusal.rs"]
mod machine_channel_refusal;
#[path = "mcp_meta.rs"]
mod mcp_meta;
#[path = "mcp_output_schema.rs"]
mod mcp_output_schema;
#[path = "mcp_tasks_contract.rs"]
mod mcp_tasks_contract;
#[path = "mcp_tool_filter.rs"]
mod mcp_tool_filter;
#[path = "media_captions.rs"]
mod media_captions;
#[path = "media_compile_family.rs"]
mod media_compile_family;
#[path = "media_content_render.rs"]
mod media_content_render;
#[path = "media_discovery_tools.rs"]
mod media_discovery_tools;
#[path = "media_inspect.rs"]
mod media_inspect;
#[path = "media_production_toolkit.rs"]
mod media_production_toolkit;
#[path = "media_runner_payload.rs"]
mod media_runner_payload;
#[path = "media_selectors.rs"]
mod media_selectors;
#[path = "meetings_live_events.rs"]
mod meetings_live_events;
#[path = "messages.rs"]
mod messages;
#[path = "metrics.rs"]
mod metrics;
#[path = "model_artefacts_verify.rs"]
mod model_artefacts_verify;
#[path = "model_bpmn.rs"]
mod model_bpmn;
#[path = "model_ledger_reconcile.rs"]
mod model_ledger_reconcile;
#[path = "music_library.rs"]
mod music_library;
#[path = "named_verbs.rs"]
mod named_verbs;
#[path = "named_verbs_u2.rs"]
mod named_verbs_u2;
#[path = "narration.rs"]
mod narration;
#[path = "openapi31.rs"]
mod openapi31;
#[path = "ops.rs"]
mod ops;
#[path = "ops_dependencies.rs"]
mod ops_dependencies;
#[path = "ops_host.rs"]
mod ops_host;
#[path = "ops_metrics.rs"]
mod ops_metrics;
#[path = "ops_metrics_action.rs"]
mod ops_metrics_action;
#[path = "ops_read.rs"]
mod ops_read;
#[path = "ops_toolkit.rs"]
mod ops_toolkit;
#[path = "ops_write.rs"]
mod ops_write;
#[path = "parallel_programmes.rs"]
mod parallel_programmes;
#[path = "parity_http_mcp.rs"]
mod parity_http_mcp;
#[path = "pi_plan_approval.rs"]
mod pi_plan_approval;
#[path = "plan_spine.rs"]
mod plan_spine;
#[path = "pm_gate_proof.rs"]
mod pm_gate_proof;
#[path = "pm_gate_unit_proof.rs"]
mod pm_gate_unit_proof;
#[path = "portfolio.rs"]
mod portfolio;
#[path = "portfolio_governance.rs"]
mod portfolio_governance;
#[path = "portfolio_recommend.rs"]
mod portfolio_recommend;
#[path = "positions.rs"]
mod positions;
#[path = "presence.rs"]
mod presence;
#[path = "presence_gate.rs"]
mod presence_gate;
#[path = "procedure_bpmn.rs"]
mod procedure_bpmn;
#[path = "procedure_versioning.rs"]
mod procedure_versioning;
#[path = "procedures.rs"]
mod procedures;
#[path = "process.rs"]
mod process;
#[path = "process_agent.rs"]
mod process_agent;
#[path = "process_agent_resolved.rs"]
mod process_agent_resolved;
#[path = "process_cancel.rs"]
mod process_cancel;
#[path = "process_catalogue.rs"]
mod process_catalogue;
#[path = "process_maps.rs"]
mod process_maps;
#[path = "process_publish_audit_gate.rs"]
mod process_publish_audit_gate;
#[path = "process_run_output.rs"]
mod process_run_output;
#[path = "process_start.rs"]
mod process_start;
#[path = "process_step.rs"]
mod process_step;
#[path = "process_step_agents.rs"]
mod process_step_agents;
#[path = "process_trace.rs"]
mod process_trace;
#[path = "produce_attribution.rs"]
mod produce_attribution;
#[path = "produce_authoring.rs"]
mod produce_authoring;
#[path = "produce_blueprints.rs"]
mod produce_blueprints;
#[path = "produce_package.rs"]
mod produce_package;
#[path = "produce_phases.rs"]
mod produce_phases;
#[path = "produce_procedures.rs"]
mod produce_procedures;
#[path = "produce_run.rs"]
mod produce_run;
#[path = "produce_still.rs"]
mod produce_still;
#[path = "production_blueprints.rs"]
mod production_blueprints;
#[path = "programme_baseline.rs"]
mod programme_baseline;
#[path = "programme_bundle_verdict.rs"]
mod programme_bundle_verdict;
#[path = "programme_close.rs"]
mod programme_close;
#[path = "programme_refresh.rs"]
mod programme_refresh;
#[path = "programme_streams.rs"]
mod programme_streams;
#[path = "project_archive.rs"]
mod project_archive;
#[path = "project_lifecycle.rs"]
mod project_lifecycle;
#[path = "project_promote.rs"]
mod project_promote;
#[path = "project_request_intake.rs"]
mod project_request_intake;
#[path = "project_start_budget.rs"]
mod project_start_budget;
#[path = "project_types.rs"]
mod project_types;
#[path = "prompt_audit_executed.rs"]
mod prompt_audit_executed;
#[path = "prompt_audit_identity.rs"]
mod prompt_audit_identity;
#[path = "prompt_audits.rs"]
mod prompt_audits;
#[path = "prompt_budgets.rs"]
mod prompt_budgets;
#[path = "prompt_compile.rs"]
mod prompt_compile;
#[path = "prompt_eval_candidate.rs"]
mod prompt_eval_candidate;
#[path = "prompt_identity.rs"]
mod prompt_identity;
#[path = "prompt_improvement.rs"]
mod prompt_improvement;
#[path = "prompt_knowledge.rs"]
mod prompt_knowledge;
#[path = "prompt_prepare.rs"]
mod prompt_prepare;
#[path = "prompt_recipes.rs"]
mod prompt_recipes;
#[path = "proof_bridge_witnesses.rs"]
mod proof_bridge_witnesses;
#[path = "proof_package.rs"]
mod proof_package;
#[path = "proof_policy_s5.rs"]
mod proof_policy_s5;
#[path = "proof_programme.rs"]
mod proof_programme;
#[path = "proof_render.rs"]
mod proof_render;
#[path = "proof_seed_policy.rs"]
mod proof_seed_policy;
#[path = "proof_trace.rs"]
mod proof_trace;
#[path = "proofs_attest.rs"]
mod proofs_attest;
#[path = "proofs_catalogue.rs"]
mod proofs_catalogue;
#[path = "proofs_record.rs"]
mod proofs_record;
#[path = "proofs_reverify.rs"]
mod proofs_reverify;
#[path = "queues.rs"]
mod queues;
#[path = "raci.rs"]
mod raci;
#[path = "reclosure_evidence.rs"]
mod reclosure_evidence;
#[path = "record_actions.rs"]
mod record_actions;
#[path = "record_etag.rs"]
mod record_etag;
#[path = "refinement_gate.rs"]
mod refinement_gate;
#[path = "register_msp_depth.rs"]
mod register_msp_depth;
#[path = "registry.rs"]
mod registry;
#[path = "release_layers.rs"]
mod release_layers;
#[path = "release_withdraw.rs"]
mod release_withdraw;
#[path = "repository_scope.rs"]
mod repository_scope;
#[path = "required_outputs.rs"]
mod required_outputs;
#[path = "research_analysis_engines.rs"]
mod research_analysis_engines;
#[path = "research_compat.rs"]
mod research_compat;
#[path = "research_evidence.rs"]
mod research_evidence;
#[path = "research_governance.rs"]
mod research_governance;
#[path = "research_mapping.rs"]
mod research_mapping;
#[path = "research_object.rs"]
mod research_object;
#[path = "research_pack.rs"]
mod research_pack;
#[path = "research_profile_schema.rs"]
mod research_profile_schema;
#[path = "research_r16_actions.rs"]
mod research_r16_actions;
#[path = "research_r17_actions.rs"]
mod research_r17_actions;
#[path = "research_r18.rs"]
mod research_r18;
#[path = "research_r19.rs"]
mod research_r19;
#[path = "research_r20.rs"]
mod research_r20;
#[path = "research_repo_capture.rs"]
mod research_repo_capture;
#[path = "research_rights.rs"]
mod research_rights;
#[path = "research_search.rs"]
mod research_search;
#[path = "research_tools.rs"]
mod research_tools;
#[path = "response_vocabulary.rs"]
mod response_vocabulary;
#[path = "retire_in_use.rs"]
mod retire_in_use;
#[path = "review_inbox.rs"]
mod review_inbox;
#[path = "rework_path.rs"]
mod rework_path;
#[path = "rework_reading.rs"]
mod rework_reading;
#[path = "risk_dashboard.rs"]
mod risk_dashboard;
#[path = "risk_register.rs"]
mod risk_register;
#[path = "role_resolution.rs"]
mod role_resolution;
#[path = "run_capability.rs"]
mod run_capability;
#[path = "run_overdue.rs"]
mod run_overdue;
#[path = "run_repeat_guard.rs"]
mod run_repeat_guard;
#[path = "run_scenario_binding.rs"]
mod run_scenario_binding;
#[path = "run_step_gate.rs"]
mod run_step_gate;
#[path = "runbooks.rs"]
mod runbooks;
#[path = "runs.rs"]
mod runs;
#[path = "runs_job_link.rs"]
mod runs_job_link;
#[path = "runs_nudge.rs"]
mod runs_nudge;
#[path = "runway.rs"]
mod runway;
#[path = "s3_wire.rs"]
mod s3_wire;
#[path = "safe_cadence.rs"]
mod safe_cadence;
#[path = "safe_levels.rs"]
mod safe_levels;
#[path = "safe_work_items.rs"]
mod safe_work_items;
#[path = "sales_invoice_bridge.rs"]
mod sales_invoice_bridge;
#[path = "sales_lead_order.rs"]
mod sales_lead_order;
#[path = "scene_plan.rs"]
mod scene_plan;
#[path = "schema_contract.rs"]
mod schema_contract;
#[path = "scientific_tools.rs"]
mod scientific_tools;
#[path = "seed_process_publish.rs"]
mod seed_process_publish;
#[path = "service_endpoint_admin.rs"]
mod service_endpoint_admin;
#[path = "service_endpoint_attribution.rs"]
mod service_endpoint_attribution;
#[path = "service_endpoint_engine.rs"]
mod service_endpoint_engine;
#[path = "service_endpoint_probe.rs"]
mod service_endpoint_probe;
#[path = "service_endpoint_registration.rs"]
mod service_endpoint_registration;
#[path = "service_endpoint_registry_v2.rs"]
mod service_endpoint_registry_v2;
#[path = "service_endpoint_slot_sync_followup.rs"]
mod service_endpoint_slot_sync_followup;
#[path = "service_endpoint_truthfulness.rs"]
mod service_endpoint_truthfulness;
#[path = "sheets.rs"]
mod sheets;
#[path = "site_actions.rs"]
mod site_actions;
#[path = "site_inventory.rs"]
mod site_inventory;
#[path = "skill_allowlists.rs"]
mod skill_allowlists;
#[path = "slot_sync_replay.rs"]
mod slot_sync_replay;
#[path = "sop_ingestion.rs"]
mod sop_ingestion;
#[path = "speech_transcribe.rs"]
mod speech_transcribe;
#[path = "speech_voices.rs"]
mod speech_voices;
#[path = "spine_gates.rs"]
mod spine_gates;
#[path = "spine_msp.rs"]
mod spine_msp;
#[path = "static_insert.rs"]
mod static_insert;
#[path = "step_judge_decisions.rs"]
mod step_judge_decisions;
#[path = "storage_actions.rs"]
mod storage_actions;
#[path = "storyboard_assets.rs"]
mod storyboard_assets;
#[path = "storyboard_branches.rs"]
mod storyboard_branches;
#[path = "storyboard_draft.rs"]
mod storyboard_draft;
#[path = "storyboard_export.rs"]
mod storyboard_export;
#[path = "storyboard_panel.rs"]
mod storyboard_panel;
#[path = "storyboard_panel_authoring.rs"]
mod storyboard_panel_authoring;
#[path = "storyboard_snapshots.rs"]
mod storyboard_snapshots;
#[path = "strata_env.rs"]
mod strata_env;
#[path = "strata_live.rs"]
mod strata_live;
#[path = "strata_live_action.rs"]
mod strata_live_action;
#[path = "strategy_capability.rs"]
mod strategy_capability;
#[path = "studio_captions.rs"]
mod studio_captions;
#[path = "studio_clip_ops.rs"]
mod studio_clip_ops;
#[path = "studio_collab.rs"]
mod studio_collab;
#[path = "studio_generate.rs"]
mod studio_generate;
#[path = "studio_loudness.rs"]
mod studio_loudness;
#[path = "studio_media.rs"]
mod studio_media;
#[path = "studio_proposals.rs"]
mod studio_proposals;
#[path = "studio_render.rs"]
mod studio_render;
#[path = "studio_timeline.rs"]
mod studio_timeline;
#[path = "surface_hardening.rs"]
mod surface_hardening;
#[path = "t10_live_governance.rs"]
mod t10_live_governance;
#[path = "t14_live_receipts.rs"]
mod t14_live_receipts;
#[path = "t1_t2_declared_rules.rs"]
mod t1_t2_declared_rules;
#[path = "telegram_connector.rs"]
mod telegram_connector;
#[path = "tenant_services_followup_v2.rs"]
mod tenant_services_followup_v2;
#[path = "tenant_services_followup_v3.rs"]
mod tenant_services_followup_v3;
#[path = "tenant_services_gaps.rs"]
mod tenant_services_gaps;
#[path = "test_decision_kinds.rs"]
mod test_decision_kinds;
#[path = "timeout.rs"]
mod timeout;
#[path = "timeout_budget.rs"]
mod timeout_budget;
#[path = "togaf_artifact_requirements.rs"]
mod togaf_artifact_requirements;
#[path = "togaf_close_gate.rs"]
mod togaf_close_gate;
#[path = "togaf_kata_outcome.rs"]
mod togaf_kata_outcome;
#[path = "togaf_phase_g.rs"]
mod togaf_phase_g;
#[path = "togaf_profile_gates.rs"]
mod togaf_profile_gates;
#[path = "tool_authoring.rs"]
mod tool_authoring;
#[path = "tool_authoring_timeout_clamp.rs"]
mod tool_authoring_timeout_clamp;
#[path = "tool_bindings.rs"]
mod tool_bindings;
#[path = "tool_budget.rs"]
mod tool_budget;
#[path = "tool_byo_publication.rs"]
mod tool_byo_publication;
#[path = "tool_catalogue.rs"]
mod tool_catalogue;
#[path = "tool_credentials.rs"]
mod tool_credentials;
#[path = "tool_destinations.rs"]
mod tool_destinations;
#[path = "tool_execution_destructive.rs"]
mod tool_execution_destructive;
#[path = "tool_input_schema.rs"]
mod tool_input_schema;
#[path = "tool_job_path.rs"]
mod tool_job_path;
#[path = "tool_job_storage.rs"]
mod tool_job_storage;
#[path = "tool_ledger.rs"]
mod tool_ledger;
#[path = "tool_platform.rs"]
mod tool_platform;
#[path = "tool_progress.rs"]
mod tool_progress;
#[path = "tool_promotion.rs"]
mod tool_promotion;
#[path = "tool_provenance.rs"]
mod tool_provenance;
#[path = "tool_publish_idempotency.rs"]
mod tool_publish_idempotency;
#[path = "tool_spend_budget.rs"]
mod tool_spend_budget;
#[path = "tool_store.rs"]
mod tool_store;
#[path = "tool_timeout_class.rs"]
mod tool_timeout_class;
#[path = "tool_v1_migration.rs"]
mod tool_v1_migration;
#[path = "toolkit_bindings.rs"]
mod toolkit_bindings;
#[path = "toolkit_catalogue.rs"]
mod toolkit_catalogue;
#[path = "toolkit_publish_live.rs"]
mod toolkit_publish_live;
#[path = "trace_link_ends.rs"]
mod trace_link_ends;
#[path = "tranche_exit_gate.rs"]
mod tranche_exit_gate;
#[path = "tranche_reopen.rs"]
mod tranche_reopen;
#[path = "tranche_retire.rs"]
mod tranche_retire;
#[path = "tranche_review_docs.rs"]
mod tranche_review_docs;
#[path = "tranche_review_evidence.rs"]
mod tranche_review_evidence;
#[path = "tranche_review_exit.rs"]
mod tranche_review_exit;
#[path = "upstream_retry_after.rs"]
mod upstream_retry_after;
#[path = "usage_ledger.rs"]
mod usage_ledger;
#[path = "usage_quota.rs"]
mod usage_quota;
#[path = "usage_tenant_scope.rs"]
mod usage_tenant_scope;
#[path = "verify_recording.rs"]
mod verify_recording;
#[path = "video_contract.rs"]
mod video_contract;
#[path = "video_dialects.rs"]
mod video_dialects;
#[path = "video_stages.rs"]
mod video_stages;
#[path = "vo_lines.rs"]
mod vo_lines;
#[path = "vo_pack.rs"]
mod vo_pack;
#[path = "w1.rs"]
mod w1;
#[path = "walkthrough_chain.rs"]
mod walkthrough_chain;
#[path = "webdesign.rs"]
mod webdesign;
#[path = "wip_handoff.rs"]
mod wip_handoff;
#[path = "work_package_dod.rs"]
mod work_package_dod;
#[path = "work_package_dor.rs"]
mod work_package_dor;
#[path = "work_package_e2e.rs"]
mod work_package_e2e;
#[path = "work_package_gate_chain.rs"]
mod work_package_gate_chain;
#[path = "work_package_lean.rs"]
mod work_package_lean;
#[path = "work_package_lineage_record.rs"]
mod work_package_lineage_record;
#[path = "work_package_read.rs"]
mod work_package_read;
#[path = "work_package_roles.rs"]
mod work_package_roles;
#[path = "work_package_scope.rs"]
mod work_package_scope;
#[path = "work_package_step_declaration.rs"]
mod work_package_step_declaration;
#[path = "workers_leases.rs"]
mod workers_leases;
#[path = "workflow_runs.rs"]
mod workflow_runs;
#[path = "workflow_trace_export.rs"]
mod workflow_trace_export;
#[path = "workflows.rs"]
mod workflows;
#[path = "wp_cards_backfill.rs"]
mod wp_cards_backfill;
#[path = "write_path.rs"]
mod write_path;
#[path = "youtube.rs"]
mod youtube;
#[path = "youtube_live.rs"]
mod youtube_live;
#[path = "youtube_media.rs"]
mod youtube_media;
#[path = "youtube_publish.rs"]
mod youtube_publish;
#[path = "youtube_transport.rs"]
mod youtube_transport;

#[path = "campaign_diagnostics.rs"]
mod campaign_diagnostics;
#[path = "crm_typed_links.rs"]
mod crm_typed_links;
#[path = "deck_policy.rs"]
mod deck_policy;
#[path = "gtm.rs"]
mod gtm;
#[path = "improvements.rs"]
mod improvements;
#[path = "locales_i18n.rs"]
mod locales_i18n;
#[path = "merqi_tenant_bc.rs"]
mod merqi_tenant_bc;
#[path = "proposals_pricing_contracts.rs"]
mod proposals_pricing_contracts;
#[path = "sales_pipeline.rs"]
mod sales_pipeline;
#[path = "sdr.rs"]
mod sdr;
#[path = "sequences.rs"]
mod sequences;
// Session 23 (2026-12-22 local build-out): campaign budget and campaign management.
#[path = "campaign_budget.rs"]
mod campaign_budget;
#[path = "campaign_management.rs"]
mod campaign_management;
#[path = "icp_gtm.rs"]
mod icp_gtm;
// Session 23 (2026-12-22 local build-out, second batch).
#[path = "campaign_performance.rs"]
mod campaign_performance;
#[path = "coverage_family.rs"]
mod coverage_family;
// Session 23 (2026-12-22 local build-out): the 14 architecture procedure acceptance tests
// (pr-arch-01..14, cited by docs/plans/procedures/architecture-and-pm-procedures.md).
#[path = "discovery.rs"]
mod discovery;
#[path = "m6_m2_reads.rs"]
mod m6_m2_reads;
#[path = "pr-arch-01.rs"]
mod pr_arch_01;
#[path = "pr-arch-02.rs"]
mod pr_arch_02;
#[path = "pr-arch-03.rs"]
mod pr_arch_03;
#[path = "pr-arch-04.rs"]
mod pr_arch_04;
#[path = "pr-arch-05.rs"]
mod pr_arch_05;
#[path = "pr-arch-06.rs"]
mod pr_arch_06;
#[path = "pr-arch-07.rs"]
mod pr_arch_07;
#[path = "pr-arch-08.rs"]
mod pr_arch_08;
#[path = "pr-arch-09.rs"]
mod pr_arch_09;
#[path = "pr-arch-10.rs"]
mod pr_arch_10;
#[path = "pr-arch-11.rs"]
mod pr_arch_11;
#[path = "pr-arch-12.rs"]
mod pr_arch_12;
#[path = "pr-arch-13.rs"]
mod pr_arch_13;
#[path = "pr-arch-14.rs"]
mod pr_arch_14;
// Session 23 bug fix: data_maturity.rs was unregistered under autotests=false (it uses the
// merged binary's crate::support layout, so it joins this binary).
#[path = "closure_request_again.rs"]
mod closure_request_again;
#[path = "closure_routes.rs"]
mod closure_routes;
#[path = "data_maturity.rs"]
mod data_maturity;
#[path = "person_decides.rs"]
mod person_decides;
#[path = "proposals_acceptance.rs"]
mod proposals_acceptance;

#[path = "../../api/tests/architecture_support/mod.rs"]
mod arch;
#[path = "support/blog_claim.rs"]
mod blog_claim;
#[path = "../../api/tests/meetings_support/mod.rs"]
mod meetings;
#[path = "support/mod.rs"]
mod support;

#[path = "web_schema_fixture.rs"]
mod web_schema_fixture;
