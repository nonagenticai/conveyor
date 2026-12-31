//! Merged integration-test binary: every direct tests/*.rs file is a module (issue #1893).

#[path = "admin_auth.rs"]
mod admin_auth;
#[path = "admin_policy.rs"]
mod admin_policy;
#[path = "budget_breaker.rs"]
mod budget_breaker;
#[path = "byo_loopback_hatch.rs"]
mod byo_loopback_hatch;
#[path = "byo_mode_removed.rs"]
mod byo_mode_removed;
#[path = "byo_providers.rs"]
mod byo_providers;
#[path = "capability_scheduling.rs"]
mod capability_scheduling;
#[path = "capture_write.rs"]
mod capture_write;
#[path = "catalogue.rs"]
mod catalogue;
#[path = "cost_sink.rs"]
mod cost_sink;
#[path = "empty_completion.rs"]
mod empty_completion;
#[path = "hint_canary.rs"]
mod hint_canary;
#[path = "internal_guard.rs"]
mod internal_guard;
#[path = "internal_reads.rs"]
mod internal_reads;
#[path = "laya_abstain.rs"]
mod laya_abstain;
#[path = "laya_admin.rs"]
mod laya_admin;
#[path = "laya_decisions.rs"]
mod laya_decisions;
#[path = "laya_policy.rs"]
mod laya_policy;
#[path = "laya_prefilter.rs"]
mod laya_prefilter;
#[path = "laya_quality_control.rs"]
mod laya_quality_control;
#[path = "laya_questions.rs"]
mod laya_questions;
#[path = "laya_residual.rs"]
mod laya_residual;
#[path = "laya_rubric.rs"]
mod laya_rubric;
#[path = "laya_runtime.rs"]
mod laya_runtime;
#[path = "laya_runtime_defects.rs"]
mod laya_runtime_defects;
#[path = "laya_shadow.rs"]
mod laya_shadow;
#[path = "messages_route.rs"]
mod messages_route;
#[path = "metrics_families.rs"]
mod metrics_families;
#[path = "metrics_port.rs"]
mod metrics_port;
#[path = "migrations.rs"]
mod migrations;
#[path = "model_tiers.rs"]
mod model_tiers;
#[path = "paid_addon.rs"]
mod paid_addon;
#[path = "provider_status.rs"]
mod provider_status;
#[path = "reasoning_dialect.rs"]
mod reasoning_dialect;
#[path = "reasoning_only.rs"]
mod reasoning_only;
#[path = "reload.rs"]
mod reload;
#[path = "replay_canary.rs"]
mod replay_canary;
#[path = "router_defects.rs"]
mod router_defects;
#[path = "router_remaining.rs"]
mod router_remaining;
#[path = "routing_budget.rs"]
mod routing_budget;
#[path = "stage_metrics.rs"]
mod stage_metrics;
#[path = "telemetry_writer.rs"]
mod telemetry_writer;
#[path = "tier_routing.rs"]
mod tier_routing;
#[path = "usage_attribution.rs"]
mod usage_attribution;
#[path = "write_path.rs"]
mod write_path;

#[path = "common/mod.rs"]
mod common;
