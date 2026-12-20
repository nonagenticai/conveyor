//! The background telemetry writer, end to end: non-streaming responses do not await the ledger
//! INSERT or the cost XADD; a full queue drops telemetry without failing inference and books
//! `backpressure`; shutdown drains queued jobs within its bound.

#[path = "common/mod.rs"]
mod common;

use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::routing::post;
use conveyor_inference_router::billing::AllowAllGate;
use conveyor_inference_router::catalog::Catalog;
use conveyor_inference_router::config::Config;
use conveyor_inference_router::metering::{CostEvent, CostSink};
use conveyor_inference_router::metrics;
use conveyor_inference_router::provider::BoxFuture;
use conveyor_inference_router::router::router as api_router;
use conveyor_inference_router::routing::RouterService;
use conveyor_inference_router::state::{AppDeps, AppState};
use conveyor_inference_router::write_queue::{TelemetryJob, TelemetryWriter};
use serde_json::{Value, json};
use tokio::sync::{Notify, watch};
use tower::ServiceExt;

const TENANT: &str = "7d9c2b6e-0f3a-4a57-9c1e-2b6a1f0e4d55";

/// A cost sink that records each event only after the test opens its gate, and signals every emit
/// entry so the test can wait deterministically instead of sleeping.
struct GatedSink {
    entered: Notify,
    release: std::sync::Mutex<watch::Receiver<bool>>,
    events: std::sync::Mutex<Vec<CostEvent>>,
}

impl GatedSink {
    fn new() -> (Arc<Self>, watch::Sender<bool>) {
        let (release, receiver) = watch::channel(false);
        (
            Arc::new(Self {
                entered: Notify::new(),
                release: std::sync::Mutex::new(receiver),
                events: std::sync::Mutex::new(Vec::new()),
            }),
            release,
        )
    }

    fn events(&self) -> Vec<CostEvent> {
        self.events.lock().expect("events").clone()
    }
}

impl CostSink for GatedSink {
    fn emit<'a>(&'a self, event: &'a CostEvent) -> BoxFuture<'a, bool> {
        Box::pin(async move {
            self.entered.notify_one();
            let mut release = self.release.lock().expect("release gate").clone();
            let _ = release.wait_for(|open| *open).await;
            self.events.lock().expect("events").push(event.clone());
            true
        })
    }
}

async fn stub_provider() -> std::net::SocketAddr {
    async fn handler(axum::Json(_body): axum::Json<Value>) -> axum::Json<Value> {
        axum::Json(json!({
            "id": "chatcmpl-test",
            "model": "stub-model",
            "served_model": "stub-model",
            "choices": [{"index": 0, "message": {"role": "assistant", "content": "stub completion"}, "finish_reason": "stop"}],
            "usage": {"prompt_tokens": 7, "completion_tokens": 3, "total_tokens": 10}
        }))
    }
    let app = Router::new().route("/v1/chat/completions", post(handler));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("stub serves") });
    address
}

fn state_with_writer(
    pool: sqlx::PgPool,
    cost: Arc<dyn CostSink>,
    writer: Arc<TelemetryWriter>,
    address: std::net::SocketAddr,
) -> AppState {
    let catalog = Catalog::from_yaml(&format!(
        "providers:\n  - name: stub-telemetry\n    enabled: true\n    customer_eligible: true\n    protocol: openai\n    endpoint: http://{address}/v1\n    model: stub-model\n    model_aliases:\n      stub-model: stub-model\ndefault_chain: [stub-telemetry]\n"
    ))
    .expect("catalog");
    let router = RouterService::new(catalog, Duration::from_secs(1)).expect("router");
    AppState::with_deps(
        Config::from_lookup(|_| None).expect("defaults"),
        router,
        AppDeps {
            ledger: Some(pool),
            budget: Arc::new(AllowAllGate),
            cost,
            writer: Some(writer),
            ..AppDeps::default()
        },
    )
}

fn request(correlation_id: &str) -> Request<Body> {
    Request::post("/api/chat/completions")
        .header("content-type", "application/json")
        .header("x-tenant-id", TENANT)
        .header("x-correlation-id", correlation_id)
        .body(Body::from(
            json!({
                "model": "stub-model",
                "messages": [{"role": "user", "content": "attributed"}],
                "max_tokens": 8
            })
            .to_string(),
        ))
        .expect("request")
}

async fn migrated_db() -> common::TestDb {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("the service's own migrations");
    db
}

async fn row_count(pool: &sqlx::PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM inference_call")
        .fetch_one(pool)
        .await
        .expect("count ledger rows")
}

async fn correlation_ids(pool: &sqlx::PgPool) -> Vec<Option<String>> {
    sqlx::query_scalar("SELECT correlation_id FROM inference_call ORDER BY correlation_id")
        .fetch_all(pool)
        .await
        .expect("read ledger correlation ids")
}

async fn scrape() -> String {
    let response = metrics::router()
        .oneshot(
            Request::builder()
                .uri("/metrics")
                .body(Body::empty())
                .expect("metrics request"),
        )
        .await
        .expect("the metrics router answers");
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), 4 * 1024 * 1024)
        .await
        .expect("metrics body");
    String::from_utf8(bytes.to_vec()).expect("metrics body is UTF-8")
}

fn backpressure(body: &str) -> f64 {
    body.lines()
        .filter(|line| line.starts_with("inference_router_inference_call_write_failed_total"))
        .find(|line| line.contains("reason=\"backpressure\""))
        .and_then(|line| line.rsplit(' ').next())
        .and_then(|value| value.parse().ok())
        .unwrap_or(0.0)
}

/// @verify=IRM-3.1
#[tokio::test]
async fn non_stream_response_does_not_wait_for_telemetry() {
    metrics::preseed(&[]);
    let db = migrated_db().await;
    let address = stub_provider().await;
    let (sink, release) = GatedSink::new();
    let cost: Arc<dyn CostSink> = sink.clone();
    let writer = Arc::new(TelemetryWriter::spawn(
        Some(db.pool.clone()),
        Arc::clone(&cost),
        8,
    ));

    // Block the ledger INSERT with an exclusive table lock: if the request path still awaited the
    // write, the response could not arrive until the lock was released.
    let mut lock = db.pool.begin().await.expect("begin lock transaction");
    sqlx::query("LOCK TABLE inference_call IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *lock)
        .await
        .expect("lock inference_call");

    let state = state_with_writer(db.pool.clone(), Arc::clone(&cost), writer.clone(), address);
    let response = tokio::time::timeout(
        Duration::from_secs(2),
        api_router(state).oneshot(request("corr-1")),
    )
    .await
    .expect("the response must not await the ledger INSERT or the cost XADD")
    .expect("router answers");
    assert_eq!(response.status(), StatusCode::OK);

    // Releasing the lock lets the worker finish the row INSERT, then reach the cost sink, which
    // stays blocked on its own gate until we open it.
    lock.commit().await.expect("release ledger lock");
    tokio::time::timeout(Duration::from_secs(5), sink.entered.notified())
        .await
        .expect("the worker reached the cost sink");
    assert!(
        sink.events().is_empty(),
        "the sink must still be blocked before its XADD completes"
    );
    assert_eq!(
        row_count(&db.pool).await,
        1,
        "the ledger row is written before its cost event"
    );

    let _ = release.send(true);
    let report = writer.shutdown(Duration::from_secs(5)).await;
    assert_eq!(report.dropped, 0, "the queued job must drain on shutdown");
    let events = sink.events();
    assert_eq!(events.len(), 1, "one event per provider attempt");
    assert_eq!(events[0].correlation_id.as_deref(), Some("corr-1"));
}

/// @verify=IRM-3.2
#[tokio::test]
async fn full_write_queue_drops_telemetry_without_failing_inference() {
    metrics::preseed(&[]);
    let db = migrated_db().await;
    let address = stub_provider().await;
    let (sink, release) = GatedSink::new();
    let cost: Arc<dyn CostSink> = sink.clone();
    let writer = Arc::new(TelemetryWriter::spawn(
        Some(db.pool.clone()),
        Arc::clone(&cost),
        1,
    ));

    // Request A: the worker takes its job and blocks in the cost sink, leaving the one queue slot
    // free.
    let response = api_router(state_with_writer(
        db.pool.clone(),
        Arc::clone(&cost),
        writer.clone(),
        address,
    ))
    .oneshot(request("corr-a"))
    .await
    .expect("router answers");
    assert_eq!(response.status(), StatusCode::OK);
    tokio::time::timeout(Duration::from_secs(5), sink.entered.notified())
        .await
        .expect("the worker took the first job");

    // Request B fills the single queue slot.
    let response = api_router(state_with_writer(
        db.pool.clone(),
        Arc::clone(&cost),
        writer.clone(),
        address,
    ))
    .oneshot(request("corr-b"))
    .await
    .expect("router answers");
    assert_eq!(response.status(), StatusCode::OK);

    // Request C finds the queue full: inference still succeeds, telemetry is dropped, and the
    // backpressure series moves.
    let before = backpressure(&scrape().await);
    let response = api_router(state_with_writer(
        db.pool.clone(),
        Arc::clone(&cost),
        writer.clone(),
        address,
    ))
    .oneshot(request("corr-c"))
    .await
    .expect("a full write queue must not fail inference");
    assert_eq!(response.status(), StatusCode::OK);
    let after = backpressure(&scrape().await);
    assert!(
        after > before,
        "a full write queue must book backpressure: {before} -> {after}"
    );

    let _ = release.send(true);
    let report = writer.shutdown(Duration::from_secs(5)).await;
    assert_eq!(report.dropped, 0);

    let events = sink.events();
    assert_eq!(
        events.len(),
        2,
        "the dropped request produced no cost event"
    );
    let correlations: Vec<Option<String>> = events
        .iter()
        .map(|event| event.correlation_id.clone())
        .collect();
    assert!(correlations.contains(&Some("corr-a".to_owned())));
    assert!(correlations.contains(&Some("corr-b".to_owned())));
    assert!(!correlations.contains(&Some("corr-c".to_owned())));

    assert_eq!(
        row_count(&db.pool).await,
        2,
        "the dropped request wrote no ledger row"
    );
    assert_eq!(
        correlation_ids(&db.pool).await,
        vec![Some("corr-a".to_owned()), Some("corr-b".to_owned())]
    );
}

/// @verify=IRM-3.3
#[tokio::test]
async fn writer_shutdown_drains_queued_jobs() {
    metrics::preseed(&[]);
    let db = migrated_db().await;
    let address = stub_provider().await;
    let (sink, release) = GatedSink::new();
    let cost: Arc<dyn CostSink> = sink.clone();
    let writer = Arc::new(TelemetryWriter::spawn(
        Some(db.pool.clone()),
        Arc::clone(&cost),
        8,
    ));

    for correlation in ["corr-1", "corr-2", "corr-3"] {
        let response = api_router(state_with_writer(
            db.pool.clone(),
            Arc::clone(&cost),
            writer.clone(),
            address,
        ))
        .oneshot(request(correlation))
        .await
        .expect("router answers");
        assert_eq!(response.status(), StatusCode::OK);
    }

    // The sink is gated closed, so every job is queued/in-flight when shutdown starts. Close the
    // queue first, then open the sink; shutdown must wait for all three jobs to finish.
    let shutdown_writer = Arc::clone(&writer);
    let shutdown_task =
        tokio::spawn(async move { shutdown_writer.shutdown(Duration::from_secs(5)).await });
    tokio::time::timeout(Duration::from_secs(5), async {
        while !writer.is_closed() {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("shutdown closes the queue before draining");
    let _ = release.send(true);
    let report = tokio::time::timeout(Duration::from_secs(6), shutdown_task)
        .await
        .expect("shutdown must complete within its bound")
        .expect("shutdown task completes");

    assert_eq!(report.drained, 3, "all queued jobs must drain");
    assert_eq!(report.dropped, 0, "nothing may be dropped on a clean drain");
    assert_eq!(row_count(&db.pool).await, 3);
    assert_eq!(sink.events().len(), 3);
    assert_eq!(
        correlation_ids(&db.pool).await,
        vec![
            Some("corr-1".to_owned()),
            Some("corr-2".to_owned()),
            Some("corr-3".to_owned()),
        ]
    );

    // A send after close counts as dropped/backpressure, never blocks or succeeds.
    let before = backpressure(&scrape().await);
    assert!(!writer.try_enqueue(TelemetryJob::default()));
    let after = backpressure(&scrape().await);
    assert!(
        after > before,
        "a send after close must book backpressure: {before} -> {after}"
    );
}
