//! Merged integration-test binary: every direct tests/*.rs file is a module (issue #1893).

#[path = "admin_action_stdout.rs"]
mod admin_action_stdout;
#[path = "admin_actor.rs"]
mod admin_actor;
#[path = "andon.rs"]
mod andon;
#[path = "approval_expire.rs"]
mod approval_expire;
#[path = "approval_question_route.rs"]
mod approval_question_route;
#[path = "attempt_note.rs"]
mod attempt_note;
#[path = "benchmark_improvement.rs"]
mod benchmark_improvement;
#[path = "benchmark_jobs.rs"]
mod benchmark_jobs;
#[path = "benchmark_producer.rs"]
mod benchmark_producer;
#[path = "benchmark_worker.rs"]
mod benchmark_worker;
#[path = "benefit_realisations_receipt.rs"]
mod benefit_realisations_receipt;
#[path = "cadence_jobs.rs"]
mod cadence_jobs;
#[path = "card_spec_refusal.rs"]
mod card_spec_refusal;
#[path = "catalogue_install.rs"]
mod catalogue_install;
#[path = "copilot_async_drain_worker.rs"]
mod copilot_async_drain_worker;
#[path = "db_guard.rs"]
mod db_guard;
#[path = "delivery_retry.rs"]
mod delivery_retry;
#[path = "design_start.rs"]
mod design_start;
#[path = "documents_purge.rs"]
mod documents_purge;
#[path = "eval_audit.rs"]
mod eval_audit;
#[path = "eval_controls.rs"]
mod eval_controls;
#[path = "eval_grade.rs"]
mod eval_grade;
#[path = "eval_jobs.rs"]
mod eval_jobs;
#[path = "eval_runner.rs"]
mod eval_runner;
#[path = "eval_runner_properties.rs"]
mod eval_runner_properties;
#[path = "events.rs"]
mod events;
#[path = "executed_delivery.rs"]
mod executed_delivery;
#[path = "executor_binding.rs"]
mod executor_binding;
#[path = "feedback_admin.rs"]
mod feedback_admin;
#[path = "install.rs"]
mod install;
#[path = "intake.rs"]
mod intake;
#[path = "interaction_dispatch.rs"]
mod interaction_dispatch;
#[path = "job_reap.rs"]
mod job_reap;
#[path = "jobs_kill.rs"]
mod jobs_kill;
#[path = "jobs_lease_two_workers.rs"]
mod jobs_lease_two_workers;
#[path = "keybind_gap_wave2_closures_tokens.rs"]
mod keybind_gap_wave2_closures_tokens;
#[path = "lead_erasure_finish.rs"]
mod lead_erasure_finish;
#[path = "lease_sweep.rs"]
mod lease_sweep;
#[path = "media_discovery_backfill.rs"]
mod media_discovery_backfill;
#[path = "memory_consolidate.rs"]
mod memory_consolidate;
#[path = "model_validate.rs"]
mod model_validate;
#[path = "organisation_gate.rs"]
mod organisation_gate;
#[path = "organisation_loop.rs"]
mod organisation_loop;
#[path = "pending_start.rs"]
mod pending_start;
#[path = "process_gate.rs"]
mod process_gate;
#[path = "process_reap.rs"]
mod process_reap;
#[path = "process_step.rs"]
mod process_step;
#[path = "project_request_timeout.rs"]
mod project_request_timeout;
#[path = "prompt_audit_run.rs"]
mod prompt_audit_run;
#[path = "prune.rs"]
mod prune;
#[path = "quality_rubric.rs"]
mod quality_rubric;
#[path = "reconcile_process_catalogue.rs"]
mod reconcile_process_catalogue;
#[path = "record_worker_child_env.rs"]
mod record_worker_child_env;
#[path = "render_finalize.rs"]
mod render_finalize;
#[path = "retire_plan_seed.rs"]
mod retire_plan_seed;
#[path = "rls.rs"]
mod rls;
#[path = "run_retry.rs"]
mod run_retry;
#[path = "runner_dispatch.rs"]
mod runner_dispatch;
#[path = "s18_live_receipt.rs"]
mod s18_live_receipt;
#[path = "sandbox_live.rs"]
mod sandbox_live;
#[path = "schedule_catch_up.rs"]
mod schedule_catch_up;
#[path = "snapshot_deterministic.rs"]
mod snapshot_deterministic;
#[path = "snapshot_outputs.rs"]
mod snapshot_outputs;
#[path = "t12_live_receipt.rs"]
mod t12_live_receipt;
#[path = "tool_effect.rs"]
mod tool_effect;
#[path = "tranche_driver.rs"]
mod tranche_driver;
#[path = "upstream_token_refresh.rs"]
mod upstream_token_refresh;
#[path = "upstream_tokens.rs"]
mod upstream_tokens;
#[path = "worker_concurrency.rs"]
mod worker_concurrency;
#[path = "worker_ready.rs"]
mod worker_ready;
#[path = "youtube_upload.rs"]
mod youtube_upload;

#[path = "common/mod.rs"]
mod common;
#[path = "eval_support/mod.rs"]
mod fx;
#[path = "runner_harness/mod.rs"]
mod runner_harness;
#[path = "../../../crates/actions/tests/support/mod.rs"]
mod support;
