//! The Prometheus recorder and the scrape endpoint.
//!
//! One `OnceLock` handle per process (the template/`strata_rag` pattern), so every test and
//! every clone records into the same registry. The database probe is the only database wait in
//! a scrape and has an explicit timeout: a scrape must answer `db_up 0` promptly during an
//! outage, never hang until the client gives up and report the whole service down.
//!
//! The per-tenant gauges (the andon cord, the outbox) are read outside the scrape: the serving
//! process calls [`Metrics::refresh_gauges`] again and again, and a scrape renders the last
//! result together with the time of the last full refresh.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::Duration;

use axum::extract::State;
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_store::andon::{CordSample, GaugeReads};
use metrics::{describe_counter, describe_gauge, describe_histogram};
use metrics_exporter_prometheus::{PrometheusBuilder, PrometheusHandle};
use sqlx::PgPool;

use crate::state::AppState;

/// How long a scrape waits for the database before reporting it down.
pub const GAUGE_TIMEOUT: Duration = Duration::from_secs(1);

/// The process-wide recorder handle, plus the refreshed gauges of one serving state.
#[derive(Clone, Debug)]
pub struct Metrics {
    handle: PrometheusHandle,
    gauges: Arc<Mutex<GaugeSnapshot>>,
}

/// The last known per-tenant gauges. Clones of one [`Metrics`] share it.
#[derive(Debug, Default)]
struct GaugeSnapshot {
    /// When the last full refresh began; `None` until one has succeeded.
    refreshed_at: Option<DateTime<Utc>>,
    cords: BTreeMap<TenantId, CordSample>,
    outbox_seq: i64,
}

impl Metrics {
    /// Install the recorder once and return a handle to it. Calling this again (a test
    /// binary, a second state) reuses the same registry; the refreshed gauges start empty.
    pub fn install() -> Self {
        static HANDLE: OnceLock<PrometheusHandle> = OnceLock::new();
        let handle = HANDLE.get_or_init(|| {
            describe_gauge!(
                "conveyor_db_up",
                "1 when the database answered the scrape probe inside the budget, else 0"
            );
            describe_counter!(
                "conveyor_http_requests_total",
                "HTTP requests by method and final status"
            );
            describe_histogram!(
                "conveyor_http_request_duration_seconds",
                "HTTP request latency by method"
            );
            describe_counter!(
                "conveyor_action_invocations_total",
                "Action invocations by action name and final status"
            );
            describe_histogram!(
                "conveyor_action_invocation_duration_seconds",
                "Action invocation latency by action name"
            );
            describe_counter!(
                "conveyor_metered_calls_given_up_total",
                "Metered calls that did not end after their action timed out and were given up"
            );
            PrometheusBuilder::new()
                .install_recorder()
                .expect("installing the Prometheus recorder once per process")
        });
        Self {
            handle: handle.clone(),
            gauges: Arc::default(),
        }
    }

    /// Record one action invocation. The label set is the fixed registry, so it is bounded.
    pub fn observe_action(&self, action: &str, status: u16, elapsed: Duration) {
        metrics::counter!(
            "conveyor_action_invocations_total",
            "action" => action.to_owned(),
            "status" => status.to_string()
        )
        .increment(1);
        metrics::histogram!(
            "conveyor_action_invocation_duration_seconds",
            "action" => action.to_owned()
        )
        .record(elapsed.as_secs_f64());
    }

    /// Run one refresh pass over every active tenant and publish what it read. Returns whether
    /// the pass was a full refresh: everything was read before `deadline`, and no tenant took
    /// longer than `tenant_limit`.
    ///
    /// Only a full refresh advances the timestamp and `conveyor_outbox_seq` and drops tenants
    /// that are no longer active. After a partial one the tenants that were read show their new
    /// state and the others keep their last state; before the first full refresh nothing is
    /// published at all, so a process never shows a state without its age.
    ///
    /// The timestamp is the instant the pass **began**, so the age a reader computes from it is
    /// never smaller than the real age of any state in the snapshot.
    pub async fn refresh_gauges(
        &self,
        pool: &PgPool,
        deadline: Duration,
        tenant_limit: Duration,
    ) -> bool {
        let began = Utc::now();
        let mut reads = GaugeReads::default();
        let pass = conveyor_store::andon::gauge_snapshot(pool, tenant_limit, &mut reads);
        let full = matches!(tokio::time::timeout(deadline, pass).await, Ok(true));
        let cords = reads.cords.into_iter().map(|cord| (cord.tenant, cord));

        let mut gauges = self.gauges();
        if full {
            *gauges = GaugeSnapshot {
                refreshed_at: Some(began),
                cords: cords.collect(),
                outbox_seq: reads.outbox_seq,
            };
        } else {
            if gauges.refreshed_at.is_some() {
                gauges.cords.extend(cords);
            }
            tracing::warn!("gauge refresh was not complete; the refresh timestamp is unchanged");
        }
        full
    }

    /// The exposition text.
    pub fn render(&self) -> String {
        let mut text = self.handle.render();
        text.push_str(&self.gauges().render(Utc::now()));
        text
    }

    /// Every write replaces or extends the snapshot in one step, so a poisoned lock still
    /// guards a consistent value.
    fn gauges(&self) -> MutexGuard<'_, GaugeSnapshot> {
        self.gauges.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl GaugeSnapshot {
    /// The snapshot's exposition text, or nothing before the first full refresh.
    ///
    /// A recorder of its own formats it: the process-wide registry cannot forget a tenant's
    /// samples, and one exporter keeps the names, labels and escaping identical everywhere.
    fn render(&self, now: DateTime<Utc>) -> String {
        let Some(refreshed_at) = self.refreshed_at else {
            return String::new();
        };
        let recorder = PrometheusBuilder::new().build_recorder();
        metrics::with_local_recorder(&recorder, || {
            describe_gauge!(
                "conveyor_andon_last_refresh_timestamp_seconds",
                "Unix time of the last full refresh of the andon and outbox gauges"
            );
            describe_gauge!(
                "conveyor_outbox_seq",
                "The highest committed event.seq across this process's tenants (0 when none)"
            );
            describe_gauge!(
                "conveyor_andon_engaged",
                "1 when the tenant's andon cord is engaged, else 0"
            );
            describe_gauge!(
                "conveyor_andon_engaged_at_seconds",
                "Seconds since the tenant's cord was engaged (0 when it is not engaged)"
            );
            metrics::gauge!("conveyor_andon_last_refresh_timestamp_seconds")
                .set(refreshed_at.timestamp() as f64);
            metrics::gauge!("conveyor_outbox_seq").set(self.outbox_seq as f64);
            for cord in self.cords.values() {
                let label = cord.tenant.to_string();
                metrics::gauge!("conveyor_andon_engaged", "tenant_id" => label.clone())
                    .set(if cord.engaged { 1.0 } else { 0.0 });
                // Seconds since the cord was pulled; 0 while not engaged (and 0 for an engaged
                // row whose `engaged_at` was never stamped — absence must not read as a huge
                // age).
                let seconds = cord
                    .engaged_at
                    .filter(|_| cord.engaged)
                    .map_or(0.0, |at| (now - at).num_seconds().max(0) as f64);
                metrics::gauge!("conveyor_andon_engaged_at_seconds", "tenant_id" => label)
                    .set(seconds);
            }
        });
        recorder.handle().render()
    }
}

/// `GET /metrics`. Always 200: metrics exist precisely when the database does not.
///
/// The probe is the only database wait. The andon gauges are the estate-wide stop's safety
/// signal (S06 §5.5, decision 5): they come from the background refresh, never from a
/// request-driven cache, and carry the time of the last full refresh so a reader can judge
/// their age.
pub async fn metrics(State(state): State<AppState>) -> Response {
    let probe = tokio::time::timeout(GAUGE_TIMEOUT, conveyor_store::ping(&state.pool)).await;
    let up = matches!(probe, Ok(Ok(())));
    metrics::gauge!("conveyor_db_up").set(if up { 1.0 } else { 0.0 });

    (
        StatusCode::OK,
        [(
            header::CONTENT_TYPE,
            HeaderValue::from_static("text/plain; version=0.0.4; charset=utf-8"),
        )],
        state.metrics.render(),
    )
        .into_response()
}
