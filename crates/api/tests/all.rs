//! Merged integration-test binary: every direct tests/*.rs file is a module (issue #1893).

#[path = "acceptance_journey.rs"]
mod acceptance_journey;
#[path = "action_body.rs"]
mod action_body;
#[path = "active_tenant.rs"]
mod active_tenant;
#[path = "agui_parity.rs"]
mod agui_parity;
#[path = "agui_v1.rs"]
mod agui_v1;
#[path = "approval_dual.rs"]
mod approval_dual;
#[path = "approval_eval_gate.rs"]
mod approval_eval_gate;
#[path = "architecture_artifacts.rs"]
mod architecture_artifacts;
#[path = "architecture_capability.rs"]
mod architecture_capability;
#[path = "architecture_compliance.rs"]
mod architecture_compliance;
#[path = "benchmark_arm.rs"]
mod benchmark_arm;
#[path = "benchmark_rls.rs"]
mod benchmark_rls;
#[path = "benchmark_trend.rs"]
mod benchmark_trend;
#[path = "board_cursor.rs"]
mod board_cursor;
#[path = "board_rls.rs"]
mod board_rls;
#[path = "capability_readiness.rs"]
mod capability_readiness;
#[path = "channel_callback.rs"]
mod channel_callback;
#[path = "channel_inbound.rs"]
mod channel_inbound;
#[path = "channel_policy.rs"]
mod channel_policy;
#[path = "claim_race.rs"]
mod claim_race;
#[path = "computed_set.rs"]
mod computed_set;
#[path = "copilot_approve.rs"]
mod copilot_approve;
#[path = "copilot_ask.rs"]
mod copilot_ask;
#[path = "copilot_async_accept.rs"]
mod copilot_async_accept;
#[path = "copilot_async_default.rs"]
mod copilot_async_default;
#[path = "copilot_async_drain.rs"]
mod copilot_async_drain;
#[path = "copilot_async_drain_twice.rs"]
mod copilot_async_drain_twice;
#[path = "copilot_async_reap.rs"]
mod copilot_async_reap;
#[path = "copilot_async_reap_live.rs"]
mod copilot_async_reap_live;
#[path = "copilot_authoring.rs"]
mod copilot_authoring;
#[path = "copilot_autonomy.rs"]
mod copilot_autonomy;
#[path = "copilot_bad_args.rs"]
mod copilot_bad_args;
#[path = "copilot_conversations.rs"]
mod copilot_conversations;
#[path = "copilot_crash_replay.rs"]
mod copilot_crash_replay;
#[path = "copilot_destructive.rs"]
mod copilot_destructive;
#[path = "copilot_identity.rs"]
mod copilot_identity;
#[path = "copilot_intake.rs"]
mod copilot_intake;
#[path = "copilot_person_decision.rs"]
mod copilot_person_decision;
#[path = "copilot_proposal.rs"]
mod copilot_proposal;
#[path = "copilot_quota.rs"]
mod copilot_quota;
#[path = "copilot_reap.rs"]
mod copilot_reap;
#[path = "copilot_reasoning.rs"]
mod copilot_reasoning;
#[path = "copilot_replay.rs"]
mod copilot_replay;
#[path = "copilot_retry.rs"]
mod copilot_retry;
#[path = "copilot_rounds.rs"]
mod copilot_rounds;
#[path = "copilot_seat.rs"]
mod copilot_seat;
#[path = "copilot_session.rs"]
mod copilot_session;
#[path = "copilot_surface.rs"]
mod copilot_surface;
#[path = "copilot_surface_transport.rs"]
mod copilot_surface_transport;
#[path = "copilot_tranche_review.rs"]
mod copilot_tranche_review;
#[path = "copilot_truncated.rs"]
mod copilot_truncated;
#[path = "copilot_turn.rs"]
mod copilot_turn;
#[path = "copilot_turn_dedupe.rs"]
mod copilot_turn_dedupe;
#[path = "design_live.rs"]
mod design_live;
#[path = "document_outputs.rs"]
mod document_outputs;
#[path = "document_workflow.rs"]
mod document_workflow;
#[path = "documents_ingest.rs"]
mod documents_ingest;
#[path = "documents_limits.rs"]
mod documents_limits;
#[path = "documents_roundtrip.rs"]
mod documents_roundtrip;
#[path = "eval_heldout.rs"]
mod eval_heldout;
#[path = "externals_declared.rs"]
mod externals_declared;
#[path = "golden_path.rs"]
mod golden_path;
#[path = "health_digest.rs"]
mod health_digest;
#[path = "health_ready.rs"]
mod health_ready;
#[path = "inference_capture_http.rs"]
mod inference_capture_http;
#[path = "issues.rs"]
mod issues;
#[path = "issues_cold_start.rs"]
mod issues_cold_start;
#[path = "job_routes.rs"]
mod job_routes;
#[path = "kata_role.rs"]
mod kata_role;
#[path = "knowledge_degraded.rs"]
mod knowledge_degraded;
#[path = "machine_login.rs"]
mod machine_login;
#[path = "mcp_agent.rs"]
mod mcp_agent;
#[path = "mcp_tasks.rs"]
mod mcp_tasks;
#[path = "meetings_agenda.rs"]
mod meetings_agenda;
#[path = "meetings_attendance.rs"]
mod meetings_attendance;
#[path = "meetings_authoring.rs"]
mod meetings_authoring;
#[path = "meetings_binding.rs"]
mod meetings_binding;
#[path = "meetings_console.rs"]
mod meetings_console;
#[path = "meetings_decision.rs"]
mod meetings_decision;
#[path = "meetings_human_seat.rs"]
mod meetings_human_seat;
#[path = "meetings_metering.rs"]
mod meetings_metering;
#[path = "meetings_outcomes.rs"]
mod meetings_outcomes;
#[path = "meetings_policy.rs"]
mod meetings_policy;
#[path = "model_profile.rs"]
mod model_profile;
#[path = "model_render.rs"]
mod model_render;
#[path = "notifications.rs"]
mod notifications;
#[path = "ops_incident.rs"]
mod ops_incident;
#[path = "platform_members.rs"]
mod platform_members;
#[path = "platform_portal_admin.rs"]
mod platform_portal_admin;
#[path = "platform_provisioning.rs"]
mod platform_provisioning;
#[path = "pm_baseline_change.rs"]
mod pm_baseline_change;
#[path = "pm_close_gate.rs"]
mod pm_close_gate;
#[path = "pm_gate_evidence.rs"]
mod pm_gate_evidence;
#[path = "pm_lifecycle.rs"]
mod pm_lifecycle;
#[path = "pm_self_approval.rs"]
mod pm_self_approval;
#[path = "pm_status.rs"]
mod pm_status;
#[path = "portfolio_roundtrip.rs"]
mod portfolio_roundtrip;
#[path = "position.rs"]
mod position;
#[path = "presence_stream.rs"]
mod presence_stream;
#[path = "programme_outputs.rs"]
mod programme_outputs;
#[path = "project_request.rs"]
mod project_request;
#[path = "project_start.rs"]
mod project_start;
#[path = "project_update.rs"]
mod project_update;
#[path = "proposal_custody.rs"]
mod proposal_custody;
#[path = "publish_action.rs"]
mod publish_action;
#[path = "race_move.rs"]
mod race_move;
#[path = "rbac_policy.rs"]
mod rbac_policy;
#[path = "readiness_probe.rs"]
mod readiness_probe;
#[path = "record_cache.rs"]
mod record_cache;
#[path = "reports_match_sql.rs"]
mod reports_match_sql;
#[path = "repositories_crud.rs"]
mod repositories_crud;
#[path = "request_memory.rs"]
mod request_memory;
#[path = "s07_assets.rs"]
mod s07_assets;
#[path = "s07_requests.rs"]
mod s07_requests;
#[path = "search_eval.rs"]
mod search_eval;
#[path = "search_index.rs"]
mod search_index;
#[path = "secrets_never_revealed.rs"]
mod secrets_never_revealed;
#[path = "signup_portal_admin.rs"]
mod signup_portal_admin;
#[path = "sse_board.rs"]
mod sse_board;
#[path = "sse_control.rs"]
mod sse_control;
#[path = "telegram_binding.rs"]
mod telegram_binding;
#[path = "telegram_inbound.rs"]
mod telegram_inbound;
#[path = "tenant_readiness.rs"]
mod tenant_readiness;
#[path = "tenant_rollup.rs"]
mod tenant_rollup;
#[path = "togaf_architecture_phases.rs"]
mod togaf_architecture_phases;
#[path = "togaf_delivery_design_gate.rs"]
mod togaf_delivery_design_gate;
#[path = "togaf_h_change.rs"]
mod togaf_h_change;
#[path = "toolkit_publication.rs"]
mod toolkit_publication;
#[path = "unit_readiness_parity.rs"]
mod unit_readiness_parity;
#[path = "version.rs"]
mod version;
#[path = "walk_auth_session.rs"]
mod walk_auth_session;
#[path = "web_hosts.rs"]
mod web_hosts;
#[path = "webhook_shape.rs"]
mod webhook_shape;

#[path = "architecture_support/mod.rs"]
mod arch;
#[path = "../../../apps/server/tests/common/mod.rs"]
mod common;
#[path = "copilot/mod.rs"]
mod copilot;
#[path = "keybind_gap_readiness.rs"]
mod keybind_gap_readiness;
#[path = "meetings_support/mod.rs"]
mod meetings;
#[path = "../../actions/tests/support/mod.rs"]
mod support;
#[path = "watched_body.rs"]
mod watched_body;
