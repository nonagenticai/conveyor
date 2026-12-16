//! Background telemetry writer: the offline half of the non-streaming write path.
//!
//! A served non-streaming request used to await its `inference_call` INSERT and one Redis cost
//! `XADD` per attempt before answering; a slow database or Redis could therefore become a slow
//! inference. The handler still builds the ledger row and every `CostEvent` on the request path,
//! exactly as before, then hands ONE bounded job (row + events in attempt order) to this worker
//! with `try_send`. The queue is bounded and never blocks: a full or closed queue drops telemetry
//! without failing inference and books
//! `inference_router_inference_call_write_failed_total{reason="backpressure"}`.
//!
//! The worker owns a cloned `Option<PgPool>` and `Arc<dyn CostSink>` — NOT `AppState` — so its
//! lifetime is independent of any request or router. Ordering and accounting are preserved:
//! the ledger row is written (awaited) before the events, events are emitted in attempt order,
//! the unlicensed/tenant-attribution pre-checks run before each XADD, and `tokens_total` is
//! booked only after the sink confirms delivery.
//!
//! When no writer is installed (the default `AppDeps::default()`, used by unit and integration
//! tests), the request path falls back to the original inline awaits in `completions.rs`. On
//! shutdown the writer closes its queue, drains queued jobs within a bounded timeout, and accounts
//! for any jobs dropped when the timeout expires.

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use sqlx::PgPool;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

use crate::ledger::{self, LedgerRow};
use crate::metering::{
    CostEvent, CostSink, licence_is_absent, tenant_id_rejection_reason, tenant_is_unattributed,
};
use crate::metrics;

/// Default bound on the number of queued telemetry jobs.
pub const DEFAULT_WRITE_QUEUE_CAPACITY: usize = 1024;

/// Default bound on the drain wait performed by `main` during graceful shutdown.
pub const SHUTDOWN_DRAIN_TIMEOUT: Duration = Duration::from_secs(5);

/// One unit of background telemetry: an optional ledger row followed by the attempt events.
///
/// `row` is `None` only when the request ended before any row was built (a pre-dispatch refusal,
/// which also has no events and is therefore not enqueued at all). `events` stay in attempt order;
/// failover attempts are included exactly as they were inline.
#[derive(Debug, Default, Clone)]
pub struct TelemetryJob {
    pub row: Option<LedgerRow>,
    pub events: Vec<CostEvent>,
}

impl TelemetryJob {
    pub fn new(row: Option<LedgerRow>, events: Vec<CostEvent>) -> Self {
        Self { row, events }
    }

    pub fn is_empty(&self) -> bool {
        self.row.is_none() && self.events.is_empty()
    }
}

/// What `shutdown` did: how many queued jobs were drained and how many were dropped on timeout.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ShutdownReport {
    pub drained: usize,
    pub dropped: usize,
}

/// The bounded background writer for non-streaming telemetry.
pub struct TelemetryWriter {
    sender: Mutex<Option<mpsc::Sender<TelemetryJob>>>,
    worker: Mutex<Option<JoinHandle<()>>>,
    pending: Arc<AtomicUsize>,
    processed: Arc<AtomicU64>,
}

impl TelemetryWriter {
    /// Start the background worker. Must be called from within a Tokio runtime.
    pub fn spawn(pool: Option<PgPool>, cost: Arc<dyn CostSink>, capacity: usize) -> Self {
        let capacity = capacity.max(1);
        let (tx, mut rx) = mpsc::channel::<TelemetryJob>(capacity);
        let pending = Arc::new(AtomicUsize::new(0));
        let processed = Arc::new(AtomicU64::new(0));
        let worker_pending = Arc::clone(&pending);
        let worker_processed = Arc::clone(&processed);
        let handle = tokio::spawn(async move {
            while let Some(job) = rx.recv().await {
                process_job(&pool, &cost, job).await;
                worker_pending.fetch_sub(1, Ordering::SeqCst);
                worker_processed.fetch_add(1, Ordering::SeqCst);
            }
        });
        Self {
            sender: Mutex::new(Some(tx)),
            worker: Mutex::new(Some(handle)),
            pending,
            processed,
        }
    }

    /// Try to enqueue one job without blocking.
    ///
    /// Returns `false` when the queue is full or already closed; in both cases the job is dropped
    /// and `backpressure` is booked, so a scrape can see telemetry lost under load.
    pub fn try_enqueue(&self, job: TelemetryJob) -> bool {
        let guard = self.sender.lock().expect("telemetry sender lock");
        let Some(sender) = guard.as_ref() else {
            metrics::record_write_failed("backpressure");
            return false;
        };
        // Count before sending so the worker cannot decrement before the increment lands.
        self.pending.fetch_add(1, Ordering::SeqCst);
        match sender.try_send(job) {
            Ok(()) => true,
            Err(mpsc::error::TrySendError::Full(_)) | Err(mpsc::error::TrySendError::Closed(_)) => {
                self.pending.fetch_sub(1, Ordering::SeqCst);
                metrics::record_write_failed("backpressure");
                false
            }
        }
    }

    /// True once `shutdown` has closed the queue (or the worker exited and took the receiver).
    pub fn is_closed(&self) -> bool {
        self.sender.lock().expect("telemetry sender lock").is_none()
    }

    /// Close the queue, wait up to `timeout` for every queued job to finish, then abort the worker
    /// if the deadline passed. Jobs still pending at the deadline are accounted as dropped.
    pub async fn shutdown(&self, timeout: Duration) -> ShutdownReport {
        let pending_at_shutdown = {
            let mut guard = self.sender.lock().expect("telemetry sender lock");
            // Read the count under the sender lock so no concurrent try_enqueue can slip between
            // the snapshot and the close.
            let pending = self.pending.load(Ordering::SeqCst);
            // Dropping the last Sender closes the channel; the worker drains buffered jobs first.
            guard.take();
            pending
        };
        let handle = self.worker.lock().expect("telemetry worker lock").take();
        let Some(mut handle) = handle else {
            let remaining = self.pending.load(Ordering::SeqCst);
            return ShutdownReport {
                drained: pending_at_shutdown.saturating_sub(remaining),
                dropped: 0,
            };
        };
        match tokio::time::timeout(timeout, &mut handle).await {
            Ok(_) => {
                let drained =
                    pending_at_shutdown.saturating_sub(self.pending.load(Ordering::SeqCst));
                let processed = self.processed.load(Ordering::SeqCst);
                tracing::info!(drained, processed, "telemetry writer drained on shutdown");
                ShutdownReport {
                    drained,
                    dropped: 0,
                }
            }
            Err(_) => {
                let dropped = self.pending.load(Ordering::SeqCst);
                handle.abort();
                let _ = handle.await;
                for _ in 0..dropped {
                    metrics::record_write_failed("backpressure");
                }
                let drained = pending_at_shutdown.saturating_sub(dropped);
                tracing::warn!(
                    dropped,
                    drained,
                    "telemetry writer shutdown timed out; dropped queued jobs"
                );
                ShutdownReport { drained, dropped }
            }
        }
    }
}

async fn process_job(pool: &Option<PgPool>, cost: &Arc<dyn CostSink>, job: TelemetryJob) {
    // Row first, then every attempt event in order — the same ordering the inline path used.
    if let Some(row) = &job.row {
        write_ledger(pool.as_ref(), row).await;
    }
    for event in &job.events {
        emit_cost(cost, event).await;
    }
}

/// Write one ledger row, booking a refused write onto the write-failure family.
///
/// `db_error` is the reference's insert/commit failure (`inference_ledger.py:717`);
/// `db_not_initialised` is its missing-session-factory outcome (`:619`), which in this port is the
/// absent pool only unit and health builds have. `backpressure` is booked by the queue when a job
/// cannot be enqueued (and for jobs still pending when a shutdown drain times out).
pub(crate) async fn write_ledger(pool: Option<&PgPool>, row: &LedgerRow) {
    let started = Instant::now();
    // One line per hinted call so shadow mode is visible while it runs; off mode logs nothing
    // extra (the ledger is the durable surface either way).
    if let Some(hint) = row.route_hint.as_deref() {
        tracing::info!(
            route_hint = hint,
            route_hint_reason = row.route_hint_reason.as_deref(),
            requested_model = %row.requested_model,
            served_provider = ?row.served_provider,
            status = %row.status,
            "route hint recorded"
        );
    }
    let Some(pool) = pool else {
        metrics::record_write_failed("db_not_initialised");
        metrics::record_ledger_write("db_not_initialised", started.elapsed());
        return;
    };
    match ledger::insert(pool, row).await {
        Ok(()) => metrics::record_ledger_write("ok", started.elapsed()),
        Err(error) => {
            metrics::record_write_failed("db_error");
            metrics::record_ledger_write("db_error", started.elapsed());
            tracing::warn!(%error, "inference ledger write failed");
        }
    }
}

/// The unlicensed trio's inputs for one event, or `None` when the event carries a licence.
///
/// Split out of [`emit_cost`] so the classification is unit-testable without a live recorder. The
/// reference decides "unlicensed" on the licence identifier alone ([`licence_is_absent`] — none,
/// blank, or the literal `unknown`); the caller and worker labels go through the same bounded
/// normalisers as every other family, so a raw header can never reach a series.
pub(crate) fn unlicensed_trio(event: &CostEvent) -> Option<(String, String, f64, i64)> {
    if !licence_is_absent(&event.license_id) {
        return None;
    }
    let caller = metrics::caller_label(event.app_id.as_deref());
    let worker = metrics::worker_label(event.worker_name.as_deref());
    // A malformed decimal books zero dollars; it never fails the request.
    let cost_usd = event.cost_usd.parse::<f64>().unwrap_or(0.0);
    let tokens = event.input_tokens.max(0) + event.output_tokens.max(0);
    Some((caller, worker, cost_usd, tokens))
}

/// Book one cost event: refuse an unattributable tenant FIRST, then the unlicensed trio, then the
/// XADD, then the token totals ONLY when the sink confirms delivery.
///
/// The order is the reference's own (`metering.py` :574, :679, :797-835, then :1011-1035). Billing
/// dead-letters an event with no usable tenant, so the reference never emits one — it counts the
/// refusal on its own alert-keyed family and returns before the trio, the XADD and the tokens. The
/// trio then records what was spent without a licence whether or not the stream write succeeds
/// (the spend happened either way), while `tokens_total` is booked after a successful XADD, so a
/// dropped event cannot inflate the token families. Every emit site goes through this one helper
/// so none can drift.
pub(crate) async fn emit_cost(cost: &Arc<dyn CostSink>, event: &CostEvent) {
    if tenant_is_unattributed(&event.tenant_id) {
        metrics::record_cost_unattributed(&event.service_key, &event.provider);
        return;
    }
    if let Some(reason) = event
        .tenant_id
        .as_deref()
        .and_then(tenant_id_rejection_reason)
    {
        metrics::record_cost_malformed_tenant(&event.service_key, &event.provider, reason);
        return;
    }
    if let Some((caller, worker, cost_usd, tokens)) = unlicensed_trio(event) {
        metrics::record_cost_unlicensed(
            &event.service_key,
            &event.provider,
            &caller,
            &worker,
            cost_usd,
            tokens,
        );
    }
    let write_started = Instant::now();
    let delivered = cost.emit(event).await;
    metrics::record_cost_write(
        if delivered { "delivered" } else { "failed" },
        write_started.elapsed(),
    );
    if delivered {
        metrics::record_tokens(
            &event.service_key,
            &event.provider,
            "prompt",
            event.input_tokens,
        );
        metrics::record_tokens(
            &event.service_key,
            &event.provider,
            "completion",
            event.output_tokens,
        );
    }
}
