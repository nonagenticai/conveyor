//! Merged integration-test binary: every direct tests/*.rs file is a module (issue #1893).

#[path = "andon_scope.rs"]
mod andon_scope;
#[path = "approval_race.rs"]
mod approval_race;
#[path = "architecture_board.rs"]
mod architecture_board;
#[path = "architecture_gates.rs"]
mod architecture_gates;
#[path = "architecture_supersede_entries.rs"]
mod architecture_supersede_entries;
#[path = "audit_idempotency.rs"]
mod audit_idempotency;
#[path = "authoring.rs"]
mod authoring;
#[path = "benchmark_session.rs"]
mod benchmark_session;
#[path = "benefit_transition.rs"]
mod benefit_transition;
#[path = "blog_evidence.rs"]
mod blog_evidence;
#[path = "blog_metrics.rs"]
mod blog_metrics;
#[path = "capability.rs"]
mod capability;
#[path = "capability_mapping.rs"]
mod capability_mapping;
#[path = "channel.rs"]
mod channel;
#[path = "claim_race.rs"]
mod claim_race;
#[path = "coach_remedy.rs"]
mod coach_remedy;
#[path = "collaboration_graph.rs"]
mod collaboration_graph;
#[path = "content_procedures_seed.rs"]
mod content_procedures_seed;
#[path = "context_manifest_race.rs"]
mod context_manifest_race;
#[path = "context_manifest_schema.rs"]
mod context_manifest_schema;
#[path = "demo_gate.rs"]
mod demo_gate;
#[path = "document_published.rs"]
mod document_published;
#[path = "erp_register.rs"]
mod erp_register;
#[path = "eval_climb_schema.rs"]
mod eval_climb_schema;
#[path = "eval_constraints.rs"]
mod eval_constraints;
#[path = "eval_grade.rs"]
mod eval_grade;
#[path = "eval_results.rs"]
mod eval_results;
#[path = "eval_runs.rs"]
mod eval_runs;
#[path = "eval_schema.rs"]
mod eval_schema;
#[path = "eval_signoff_gate.rs"]
mod eval_signoff_gate;
#[path = "eval_signoff_idx.rs"]
mod eval_signoff_idx;
#[path = "eval_slot.rs"]
mod eval_slot;
#[path = "eval_store.rs"]
mod eval_store;
#[path = "executor_gate.rs"]
mod executor_gate;
#[path = "feedback.rs"]
mod feedback;
#[path = "fr_retirement.rs"]
mod fr_retirement;
#[path = "identity_agent_actor.rs"]
mod identity_agent_actor;
#[path = "inference_.rs"]
mod inference_;
#[path = "jobs.rs"]
mod jobs;
#[path = "lesson.rs"]
mod lesson;
#[path = "materialise_race.rs"]
mod materialise_race;
#[path = "memory.rs"]
mod memory;
#[path = "memory_records_plan.rs"]
mod memory_records_plan;
#[path = "metrics_.rs"]
mod metrics_;
#[path = "migrate_tolerance.rs"]
mod migrate_tolerance;
#[path = "migration_0264_0266_constraints.rs"]
mod migration_0264_0266_constraints;
#[path = "model_aliases.rs"]
mod model_aliases;
#[path = "organisation.rs"]
mod organisation;
#[path = "outbox_idempotency.rs"]
mod outbox_idempotency;
#[path = "planned_cadence.rs"]
mod planned_cadence;
#[path = "pool.rs"]
mod pool;
#[path = "portfolio.rs"]
mod portfolio;
#[path = "portfolio_migration.rs"]
mod portfolio_migration;
#[path = "position_graph.rs"]
mod position_graph;
#[path = "positions.rs"]
mod positions;
#[path = "privileges.rs"]
mod privileges;
#[path = "process_seed.rs"]
mod process_seed;
#[path = "process_tree.rs"]
mod process_tree;
#[path = "programme_baseline.rs"]
mod programme_baseline;
#[path = "programme_cadence.rs"]
mod programme_cadence;
#[path = "programme_shared_config.rs"]
mod programme_shared_config;
#[path = "programme_stage_backfill.rs"]
mod programme_stage_backfill;
#[path = "prompt_audit.rs"]
mod prompt_audit;
#[path = "prompt_catalogue.rs"]
mod prompt_catalogue;
#[path = "prompt_prepare_policy.rs"]
mod prompt_prepare_policy;
#[path = "proof_list.rs"]
mod proof_list;
#[path = "proof_rls.rs"]
mod proof_rls;
#[path = "raci_graph.rs"]
mod raci_graph;
#[path = "rbac.rs"]
mod rbac;
#[path = "record_snapshot.rs"]
mod record_snapshot;
#[path = "refinement.rs"]
mod refinement;
#[path = "register_links.rs"]
mod register_links;
#[path = "research_activation.rs"]
mod research_activation;
#[path = "research_analysis.rs"]
mod research_analysis;
#[path = "research_compat.rs"]
mod research_compat;
#[path = "research_consumers.rs"]
mod research_consumers;
#[path = "research_evidence.rs"]
mod research_evidence;
#[path = "research_governance.rs"]
mod research_governance;
#[path = "research_hash_profile.rs"]
mod research_hash_profile;
#[path = "research_legal.rs"]
mod research_legal;
#[path = "research_object.rs"]
mod research_object;
#[path = "research_orchestration.rs"]
mod research_orchestration;
#[path = "research_org_template.rs"]
mod research_org_template;
#[path = "research_output.rs"]
mod research_output;
#[path = "research_pack.rs"]
mod research_pack;
#[path = "research_profile.rs"]
mod research_profile;
#[path = "research_profiles.rs"]
mod research_profiles;
#[path = "research_protocol.rs"]
mod research_protocol;
#[path = "research_r16_kernel.rs"]
mod research_r16_kernel;
#[path = "research_r16_seed.rs"]
mod research_r16_seed;
#[path = "research_r17_manifests.rs"]
mod research_r17_manifests;
#[path = "research_r17_org.rs"]
mod research_r17_org;
#[path = "research_r17_profiles.rs"]
mod research_r17_profiles;
#[path = "research_r19.rs"]
mod research_r19;
#[path = "research_rights.rs"]
mod research_rights;
#[path = "research_screening.rs"]
mod research_screening;
#[path = "research_search.rs"]
mod research_search;
#[path = "research_surveillance.rs"]
mod research_surveillance;
#[path = "research_tools.rs"]
mod research_tools;
#[path = "retire_plan_seed.rs"]
mod retire_plan_seed;
#[path = "retro.rs"]
mod retro;
#[path = "rework_reading.rs"]
mod rework_reading;
#[path = "rls_domain.rs"]
mod rls_domain;
#[path = "run_binding.rs"]
mod run_binding;
#[path = "run_memory.rs"]
mod run_memory;
#[path = "runner.rs"]
mod runner;
#[path = "s03_schema.rs"]
mod s03_schema;
#[path = "s07_governance.rs"]
mod s07_governance;
#[path = "s07_schema.rs"]
mod s07_schema;
#[path = "s07_search.rs"]
mod s07_search;
#[path = "s07_seed.rs"]
mod s07_seed;
#[path = "s07_store.rs"]
mod s07_store;
#[path = "s08_models.rs"]
mod s08_models;
#[path = "s08_portfolio.rs"]
mod s08_portfolio;
#[path = "s11_process.rs"]
mod s11_process;
#[path = "s16_capture.rs"]
mod s16_capture;
#[path = "s16_prune.rs"]
mod s16_prune;
#[path = "s16_schema.rs"]
mod s16_schema;
#[path = "schedule.rs"]
mod schedule;
#[path = "schema_limits_parity.rs"]
mod schema_limits_parity;
#[path = "seed_organisation_limits.rs"]
mod seed_organisation_limits;
#[path = "seed_programme.rs"]
mod seed_programme;
#[path = "seed_programme_definition.rs"]
mod seed_programme_definition;
#[path = "seed_runnability.rs"]
mod seed_runnability;
#[path = "snapshot_approval_meta.rs"]
mod snapshot_approval_meta;
#[path = "snapshot_capabilities.rs"]
mod snapshot_capabilities;
#[path = "snapshot_card_text.rs"]
mod snapshot_card_text;
#[path = "snapshot_compliance.rs"]
mod snapshot_compliance;
#[path = "snapshot_conformance.rs"]
mod snapshot_conformance;
#[path = "snapshot_delivery.rs"]
mod snapshot_delivery;
#[path = "snapshot_measure.rs"]
mod snapshot_measure;
#[path = "snapshot_progress.rs"]
mod snapshot_progress;
#[path = "snapshot_replaced.rs"]
mod snapshot_replaced;
#[path = "snapshot_scope.rs"]
mod snapshot_scope;
#[path = "storyboard.rs"]
mod storyboard;
#[path = "tenancy_parents.rs"]
mod tenancy_parents;
#[path = "tenant_actor.rs"]
mod tenant_actor;
#[path = "tenant_service_endpoint.rs"]
mod tenant_service_endpoint;
#[path = "tenant_service_endpoint_contract_drop.rs"]
mod tenant_service_endpoint_contract_drop;
#[path = "terminal_reason_backfill.rs"]
mod terminal_reason_backfill;
#[path = "test_tenant.rs"]
mod test_tenant;
#[path = "tool.rs"]
mod tool;
#[path = "trace_chain_3140.rs"]
mod trace_chain_3140;
#[path = "tranche_review.rs"]
mod tranche_review;
#[path = "transitions.rs"]
mod transitions;
#[path = "turn_dedupe.rs"]
mod turn_dedupe;
#[path = "webhook_seal.rs"]
mod webhook_seal;
#[path = "work_package_spec.rs"]
mod work_package_spec;
#[path = "workflow_publish.rs"]
mod workflow_publish;
#[path = "workflow_tick.rs"]
mod workflow_tick;
#[path = "workflow_trace.rs"]
mod workflow_trace;

#[path = "../../../apps/server/tests/common/mod.rs"]
mod common;
#[path = "support/mod.rs"]
mod support;
