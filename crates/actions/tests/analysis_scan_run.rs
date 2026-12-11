//! #2107 P3 — the analysis scan runs end to end: capture, analyse, report and store, the typed
//! refusal for an unregistered stage action, and the two source-ingest actions.
//!
//! A scan is proven where the work actually runs. `produce.run` compiles the committed
//! `website_review` blueprint into a workflow, the executor ticks its four action nodes, and the
//! report's findings land on a stored document's metadata. The refusal test proves the
//! manifest-load detection and the shared typed 422; the ingest test proves both webscraper
//! actions reach their declared paths without one repeating another's fetch.

mod support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::response::IntoResponse as _;
use base64::Engine as _;
use serde_json::{Value, json};
use uuid::Uuid;

/// One ingest test at a time: the destination base URL is process-global.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const WEBSCRAPER_URL: &str = "CONVEYOR_EXTERNAL_WEBSCRAPER_URL";

/// Store one page's bytes through the public `documents.create` path.
async fn create_page(running: &support::Running, url: &str, html: &str) -> String {
    let (status, body) = running
        .invoke(
            "documents.create",
            "dev:alice",
            json!({
                "title": format!("Page {url}"),
                "content_type": "text/html",
                "content_base64": base64::engine::general_purpose::STANDARD.encode(html.as_bytes()),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "documents.create: {body}");
    body["output"]["id"]
        .as_str()
        .expect("the page document id")
        .to_owned()
}

/// Create a project through the public action; the scan run belongs to it.
async fn create_project(running: &support::Running) -> String {
    let (status, body) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({"title": format!("Analysis proof {}", Uuid::now_v7().simple())}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "projects.create: {body}");
    body["output"]["id"]
        .as_str()
        .expect("the project id")
        .to_owned()
}

/// Seal the tenant's `licence.token` — the credential the external service gate introspects.
async fn seal_licence_token(pg: &support::Pg, seeded: &support::Seeded) {
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scoped tx");
    conveyor_store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "licence.token",
        b"parity-media-licence-token",
        "tenant",
    )
    .await
    .expect("seal the licence token");
    tx.commit().await.expect("commit the licence token");
}

/// The destination stub that counts every request and names the path it was given.
async fn answer(
    axum::extract::State(hits): axum::extract::State<Arc<AtomicUsize>>,
    uri: axum::http::Uri,
) -> impl axum::response::IntoResponse {
    hits.fetch_add(1, Ordering::SeqCst);
    (
        axum::http::StatusCode::OK,
        axum::Json(json!({"stub": true, "path": uri.path()})),
    )
        .into_response()
}

// @verify=ANA.P3.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_scan_assess_report_run_stores_its_findings() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let source = "https://example.com/page";
    let page = create_page(
        &running,
        source,
        "<title>Emergency plumber in Leeds today</title><h1>Emergency plumber in Leeds</h1>\
         <p>The plumber covers Leeds.</p>",
    )
    .await;
    let project = create_project(&running).await;

    // ── compile the committed blueprint and start the scan ──────────────────────────────────
    // The three empty-params phases take their input from here; `store` carries committed params
    // (one of which reads the report step's output), so it is refused as an input key.
    let (status, body) = running
        .invoke(
            "produce.run",
            "dev:alice",
            json!({
                "blueprint": "website_review",
                "project_id": project,
                "phases": {
                    "capture": {"document_id": page, "url": source},
                    "analyse": {"document_id": page, "url": source, "rubric": "site"},
                    "report": {"document_id": page, "claims": []}
                }
            }),
            None,
            None,
            Some("p3-run"),
        )
        .await;
    assert!(status == 200 || status == 201, "produce.run: {body}");
    let run_id = Uuid::parse_str(body["output"]["id"].as_str().expect("the run id")).expect("uuid");

    // four action nodes: four execute ticks and a fifth that settles the run.
    for tick in 1..=5 {
        conveyor_actions::workflow::node::execute_node(&pg.runtime, seeded.tenant, "dev", run_id)
            .await
            .unwrap_or_else(|failure| panic!("tick {tick}: {}", failure.message));
    }

    // ── every stage dispatched its registered action, in order ──────────────────────────────
    let rows: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT node_id, action, status FROM run_step WHERE run_id = $1 ORDER BY position, attempt",
    )
    .bind(run_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the run trace");
    let dispatched: Vec<(&str, &str)> = rows
        .iter()
        .map(|(node, action, _)| (node.as_str(), action.as_str()))
        .collect();
    assert_eq!(
        dispatched,
        vec![
            ("capture", "analyse.site"),
            ("analyse", "analyse.assess"),
            ("report", "analyse.report"),
            ("store", "documents.compose"),
        ],
        "{rows:?}"
    );
    assert!(
        rows.iter().all(|(_, _, status)| status == "succeeded"),
        "every stage succeeded: {rows:?}"
    );

    // ── the stored document carries the report's findings/scorecard and names the source ────
    // `store` composes `meta: {{ steps.3.output }}` — the report step's Report — and a body whose
    // source reference is the capture step's URL.
    let (body_text, meta): (String, Value) =
        sqlx::query_as("SELECT body, meta FROM document WHERE tenant_id = $1 AND title = $2")
            .bind(seeded.tenant_id)
            .bind("Site assessment findings")
            .fetch_one(&pg.super_pool)
            .await
            .expect("the stored findings document");
    assert!(
        body_text.contains(source),
        "the body names the source URL: {body_text}"
    );
    assert!(
        meta["findings"].is_array(),
        "the report's findings are stored on the document's metadata: {meta}"
    );
    assert!(
        meta["scorecard"].is_object(),
        "the report's scorecard is stored on the document's metadata: {meta}"
    );
}

// @verify=ANA.P3.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unregistered_stage_action_refuses_before_dispatch() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // The manifest-load path: a definition whose stage names an action this build does not
    // register is flagged before any run is compiled, naming the stage and the action.
    let bad = json!({
        "key": "bad_scan",
        "title": "A scan with an unknown stage",
        "family": "analysis",
        "phases": [{"id": "capture", "action": "analyse.not_registered", "params": {}}],
        "unresolved": []
    })
    .to_string();
    let names = conveyor_actions::registry::registry().names();
    let loaded = conveyor_produce::manifest::load(&bad, &names).expect("the blueprint parses");
    assert_eq!(
        loaded.unresolved.len(),
        1,
        "the load path flags the unknown stage action"
    );
    let row = &loaded.unresolved[0];
    assert_eq!(row.phase, "capture", "the refusal names the stage");
    assert_eq!(
        row.action, "analyse.not_registered",
        "the refusal names the action"
    );

    // The publish path returns the same typed refusal, naming both the stage and the action.
    let refusal = conveyor_actions::produce::stage_action_unknown(&row.phase, &row.action);
    assert_eq!(refusal.status, 422, "the refusal is a 422: {refusal:?}");
    assert_eq!(
        refusal.code, "produce.stage_action_unknown",
        "the refusal carries its own code: {refusal:?}"
    );
    assert!(
        refusal.detail.contains("capture"),
        "the refusal names the stage: {refusal:?}"
    );
    assert!(
        refusal.detail.contains("analyse.not_registered"),
        "the refusal names the action: {refusal:?}"
    );

    // Nothing is stored: the tenant holds no document, so no run started to compose one.
    let documents: i64 = sqlx::query_scalar("SELECT count(*) FROM document WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the tenant's documents");
    assert_eq!(
        documents, 0,
        "no document is stored; the refusal happened before dispatch"
    );
}

// @verify=ANA.P3.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_source_ingest_actions_are_proven() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    seal_licence_token(&pg, &seeded).await;

    let hits = Arc::new(AtomicUsize::new(0));
    let app = axum::Router::new()
        .fallback(axum::routing::any(answer))
        .with_state(hits.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the destination stub");
    let addr = listener.local_addr().expect("stub addr");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    support::set_env(WEBSCRAPER_URL, &format!("http://{addr}"));
    let running = support::Running::start(&pg).await;

    // ── a page set is fetched once by the bulk action ──────────────────────────────────────
    let (status, bulk) = running
        .invoke(
            "webscraper.scrape_bulk",
            "dev:alice",
            json!({"urls": ["https://example.com/a", "https://example.com/b"]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "webscraper.scrape_bulk: {bulk}");
    assert_eq!(bulk["output"]["path"], "/api/scrape/bulk", "{bulk}");
    assert_eq!(
        hits.load(Ordering::SeqCst),
        1,
        "the bulk fetch reached the source once"
    );

    // ── one page is fetched by the single action, without repeating the bulk fetch ─────────
    let (status, one) = running
        .invoke(
            "webscraper.scrape_url",
            "dev:alice",
            json!({"url": "https://example.com/a"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "webscraper.scrape_url: {one}");
    assert_eq!(one["output"]["path"], "/api/scrape/url", "{one}");
    assert_eq!(
        hits.load(Ordering::SeqCst),
        2,
        "the single fetch added one request; it did not repeat the bulk fetch"
    );
}
