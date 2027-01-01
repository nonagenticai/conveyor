#![forbid(unsafe_code)]
//! The composition root. `main.rs` is a thin wrapper so integration tests can build the
//! exact state and router the binary serves.

pub mod admin;
// S06 §5.5: the background refresh behind the andon and outbox gauges.
pub mod andon_refresh;
// Orphaned `running` audit rows: the bounded reconciler called from the worker tick.
pub mod audit_reconciler;
pub mod benchmark_improvement;
pub mod benchmark_producer;
pub mod benchmark_worker;
// S13/CONTRACT §7: the outbox relay — unpublished `event` rows to Redis Streams.
pub mod bus_relay;
pub mod cadence;
pub mod eval_audit;
pub mod eval_runner;
pub mod eval_worker;
pub mod export;
pub mod lead_erasure;
pub mod memory_consolidate;
pub mod prompt_audit_run;
pub mod publish;
// #1212: the record worker's generator — the live pipeline behind `store::record::run_forever`.
pub mod record_worker;
// The pack builders live in `conveyor-pack` so the API can serve the same bytes the CLI writes.
pub use conveyor_pack::{export as programme_export, outputs as publish_outputs, snapshot};
pub mod runner_dispatch;
pub mod sandbox;
pub mod seed;
// #760: `conveyor auth token` — the session's machine channel.
pub mod session;
pub mod shutdown;
// #3209 P2: the provider-slot sync drainer for the tenant_service_endpoint outbox.
pub mod slot_sync_relay;
pub mod telemetry;
// C7 — the tranche/programme driver (`tranche.advance` job).
pub mod tranche_driver;
pub mod worker;
// #182 slice B: the `youtube.upload` job — one document to the tenant's own YouTube channel.
pub mod youtube_upload;

pub use conveyor_api::state::AppStateError;
pub use conveyor_api::{ApiError, AppState, Config, ConfigError, Metrics, app, openapi};
