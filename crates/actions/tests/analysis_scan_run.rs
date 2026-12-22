//! #2107 P3 — the analysis scan runs end to end: capture, analyse, slide plan, slides, report and
//! store, the typed refusal for an unregistered stage action, and the two source-ingest actions.
//!
//! #2107 P4 — the `audit_video` blueprint runs its four audit phases over a tenant video and
//! stores the report, and the committed blueprint keeps every phase resolved.
//!
//! A scan is proven where the work actually runs. `produce.run` compiles the committed
//! `website_review` blueprint into a workflow, the executor ticks its six action nodes, and the
//! report's findings land on a stored document's metadata. The refusal test proves the
//! manifest-load detection and the shared typed 422; the ingest test proves both webscraper
//! actions reach their declared paths without one repeating another's fetch.

use crate::support;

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

/// A minimal ISO-BMFF-shaped mp4 the documents allowlist accepts (`ftyp` at bytes 4..8).
fn mp4_bytes() -> Vec<u8> {
    let mut bytes = vec![0u8; 32];
    bytes[4..8].copy_from_slice(b"ftyp");
    bytes[8..12].copy_from_slice(b"isom");
    bytes
}

/// Store one tenant video document through the public `documents.create` path.
async fn create_video_document(running: &support::Running) -> String {
    let (status, body) = running
        .invoke(
            "documents.create",
            "dev:alice",
            json!({
                "title": "Audit source clip",
                "content_type": "video/mp4",
                "content_base64": base64::engine::general_purpose::STANDARD.encode(mp4_bytes()),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "documents.create: {body}");
    body["output"]["id"]
        .as_str()
        .expect("the video document id")
        .to_owned()
}

/// The newest job a phase enqueued: its id and the executor kind the action named.
async fn newest_job(pg: &support::Pg, kind: &str) -> Option<Uuid> {
    // The tenant's worker enqueues its own kinds (memory.consolidate among them); the phase's job
    // is the newest of the kind the phase dispatches.
    sqlx::query_scalar("SELECT id FROM job WHERE kind = $1 ORDER BY created_at DESC LIMIT 1")
        .bind(kind)
        .fetch_optional(&pg.super_pool)
        .await
        .expect("read the job ledger")
}

/// Complete a media job the way the harness does — no executor, no ffmpeg or model host: record
/// the executor's measurement through the store's own result writer and perform the runner's
/// finish (the same pair `analysis_evidence.rs` uses).
async fn complete_job(
    pg: &support::Pg,
    tenant: conveyor_domain::TenantId,
    job_id: Uuid,
    measurement: Value,
) {
    conveyor_store::jobs::record_result(&pg.runtime, tenant, job_id, measurement)
        .await
        .expect("the measurement is recorded on the job");
    sqlx::query("UPDATE job SET status = 'succeeded', updated_at = now() WHERE id = $1")
        .bind(job_id)
        .execute(&pg.super_pool)
        .await
        .expect("the job is finished");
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
    support::allow_action(&pg, seeded.tenant, "decks.render").await;
    support::allow_action(&pg, seeded.tenant, "produce.deck").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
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
    // The empty-params phases take their input from here. `store` is self-contained: its
    // committed params read the run (`run.project_id`) and earlier steps (`steps.N.output`),
    // both resolved by the executor, so it takes no caller input.
    let (status, body) = running
        .invoke(
            "produce.run",
            "dev:alice",
            json!({
                "blueprint": "website_review",
                "project_id": project,
                "phases": {
                    "capture": {"document_id": page, "url": source},
                    "analyse": {
                        "document_id": page,
                        "url": source,
                        "rubric": "site",
                        "brand": null,
                        "claims": [],
                        "intent": null,
                        "include_llm": false,
                        "auth_info": null
                    },
                    // The slide plan re-reads the assessed page; the slides render a deck the
                    // deck toolkit accepts (no image slide, so the base is never read).
                    "slide_plan": {
                        "document_id": page,
                        "url": source,
                        "rubric": "site",
                        "slide_count": 6,
                        "theme": "editorial",
                        "aspect": "16:9",
                        "title_card": false,
                        "ken_burns": false,
                        "source": "script"
                    },
                    "slides": {
                        "deck": {
                            "title": "Site assessment",
                            "slides": [
                                {"layout": "title", "title": "Site assessment", "subtitle": null}
                            ]
                        },
                        "format": "pptx",
                        "base": ".",
                        "theme": "editorial",
                        "aspect": "16:9",
                        "presenter_notes": true,
                        "captions_policy": "burned_in",
                        "source": "script",
                        "title_card": false,
                        "ken_burns": false,
                        "slide_durations_ms": [4000],
                        "title_card_duration_ms": 2000
                    },
                    "report": {"document_id": page, "claims": []},
                    "growth_bundle": {
                        "title": "Growth snippets",
                        "body": "# Growth bundle\n\nThe snippet pack.",
                        "analysis_title": "Analysis",
                        "analysis_body": "# Analysis\n\nThe site scores well.",
                        "brief": "a growth bundle brief",
                        "target_duration_ms": 3000
                    }
                }
            }),
            None,
            None,
            Some("p3-run"),
        )
        .await;
    assert!(status == 200 || status == 201, "produce.run: {body}");
    let run_id = Uuid::parse_str(body["output"]["id"].as_str().expect("the run id")).expect("uuid");

    // seven action nodes: seven execute ticks and an eighth that settles the run.
    for tick in 1..=8 {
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
            ("slide_plan", "analyse.assess"),
            ("slides", "decks.render"),
            ("report", "analyse.report"),
            ("store", "documents.compose"),
            ("growth_bundle", "documents.compose"),
        ],
        "{rows:?}"
    );
    assert!(
        rows.iter().all(|(_, _, status)| status == "succeeded"),
        "every stage succeeded: {rows:?}"
    );

    // ── the stored document carries the report's findings/scorecard and names the source ────
    // `store` composes `meta: {{ steps.5.output }}` — the report step's Report — and a body whose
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
    support::allow_action(&pg, seeded.tenant, "decks.render").await;
    support::allow_action(&pg, seeded.tenant, "produce.deck").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");

    // Drive the handler's OWN load-and-refuse path (`produce.run` calls exactly this): give it
    // the live registry minus the action the committed `website_review` report phase names, and
    // the refusal must name that stage and that action — the guard inside `load_blueprint` is
    // what the handler executes, so deleting it fails this test.
    let mut names = conveyor_actions::registry::registry().names();
    names.retain(|name| *name != "analyse.report");
    let refusal = conveyor_actions::produce::load_blueprint(&names, "website_review")
        .expect_err("the missing action yields the typed refusal");
    assert_eq!(refusal.status, 422, "the refusal is a 422: {refusal:?}");
    // `stage_action_unknown` is built through `invalid()`, so the union code is the schema
    // refusal and the stage's own code and message live on its one typed field error.
    assert_eq!(
        refusal.code, "action-invalid-input",
        "the refusal is the typed schema refusal: {refusal:?}"
    );
    assert_eq!(
        refusal.errors.len(),
        1,
        "the refusal carries one field error: {refusal:?}"
    );
    let error = &refusal.errors[0];
    assert_eq!(error.field, "definition", "{refusal:?}");
    assert_eq!(
        error.code, "produce.stage_action_unknown",
        "the field error carries the stage refusal's own code: {refusal:?}"
    );
    assert!(
        error.detail.contains("report"),
        "the refusal names the stage: {refusal:?}"
    );
    assert!(
        error.detail.contains("analyse.report"),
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
    support::allow_action(&pg, seeded.tenant, "decks.render").await;
    support::allow_action(&pg, seeded.tenant, "produce.deck").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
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

// @verify=ANA.P4.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_audit_video_blueprint_runs_on_tenant_evidence() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::allow_action(&pg, seeded.tenant, "decks.render").await;
    support::allow_action(&pg, seeded.tenant, "produce.deck").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;

    let video = create_video_document(&running).await;
    let project = create_project(&running).await;

    // The evidence `analyse.video` scores; the two measurement jobs record the same facts.
    let evidence = json!({
        "container": {
            "duration_s": 4.0,
            "width": 640,
            "height": 360,
            "fps": 20.0,
            "video_bitrate_kbps": 300.0
        },
        "scenes": [{"start_s": 0.0, "end_s": 4.0, "mean_motion": 0.2}],
        "audio": {"loudness_lufs": -30.0, "beat_count": 8}
    });

    // ── compile the committed audit_video blueprint and start the run ──────────────────────
    // The four audit phases have committed empty params, so each reads its input from here. The
    // store phase carries committed params (two of which read the run and the report step's
    // output), and a templated phase still names the caller's input key — its committed document
    // stays the node's template.
    let (status, body) = running
        .invoke(
            "produce.run",
            "dev:alice",
            json!({
                "blueprint": "audit_video",
                "project_id": project,
                "phases": {
                    "extract_frames": {"video_document": video, "count": 3},
                    // The OCR job reads the stored bytes by name; the executor (not run here)
                    // would segment the frame, so the same stored bytes stand in for the frame.
                    "ocr": {"documents": {"frame.png": video}, "input": "frame.png"},
                    "vision_verification": evidence,
                    "report": {"document_id": video, "claims": []}
                }
            }),
            None,
            None,
            Some("p4-run"),
        )
        .await;
    assert!(status == 200 || status == 201, "produce.run: {body}");
    let run_id = Uuid::parse_str(body["output"]["id"].as_str().expect("the run id")).expect("uuid");

    // ── tick 1: extract_frames enqueues the thumbnail job; complete it in process ──────────
    conveyor_actions::workflow::node::execute_node(&pg.runtime, seeded.tenant, "dev", run_id)
        .await
        .unwrap_or_else(|failure| panic!("tick 1: {}", failure.message));
    let job = newest_job(&pg, "media.thumbnail")
        .await
        .unwrap_or_else(|| panic!("extract_frames enqueues the thumbnail executor"));
    complete_job(
        &pg,
        seeded.tenant,
        job,
        json!({"input": "clip.mp4", "frames": [{"name": "frame-1.png", "offset_s": 0.0}]}),
    )
    .await;

    // ── tick 2: ocr enqueues the OCR job; complete it the same way ─────────────────────────
    conveyor_actions::workflow::node::execute_node(&pg.runtime, seeded.tenant, "dev", run_id)
        .await
        .unwrap_or_else(|failure| panic!("tick 2: {}", failure.message));
    let job = newest_job(&pg, "media.ocr")
        .await
        .unwrap_or_else(|| panic!("ocr enqueues the OCR executor"));
    complete_job(
        &pg,
        seeded.tenant,
        job,
        json!({"input": "frame.png", "text": "Emergency plumber in Leeds"}),
    )
    .await;

    // ── ticks 3–5: vision_verification, report and store; tick 6 settles the run ───────────
    for tick in 3..=6 {
        conveyor_actions::workflow::node::execute_node(&pg.runtime, seeded.tenant, "dev", run_id)
            .await
            .unwrap_or_else(|failure| panic!("tick {tick}: {}", failure.message));
    }

    // ── every phase dispatched its registered action, in order ────────────────────────────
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
            ("extract_frames", "analyse.extract_frames"),
            ("ocr", "media.ocr"),
            ("vision_verification", "analyse.video"),
            ("report", "analyse.report"),
            ("store", "documents.compose"),
        ],
        "{rows:?}"
    );
    assert!(
        rows.iter().all(|(_, _, status)| status == "succeeded"),
        "every phase succeeded: {rows:?}"
    );

    // ── the audit report is stored on the tenant, carrying the report's metadata ───────────
    // The store phase composes `meta: {{ steps.4.output }}` — the report step's Report.
    let (body_text, meta): (String, Value) =
        sqlx::query_as("SELECT body, meta FROM document WHERE tenant_id = $1 AND title = $2")
            .bind(seeded.tenant_id)
            .bind("Video quality audit findings")
            .fetch_one(&pg.super_pool)
            .await
            .expect("the stored audit report document");
    assert!(
        !body_text.is_empty(),
        "the stored audit report has a body: {body_text:?}"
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

// Supporting check for ANA.P4.2 (the DoD's proof is `manifest.rs::all_sixteen_load`).
#[test]
fn the_blueprint_stays_fully_resolved() {
    let registered = conveyor_actions::registry::registry().names();
    let loaded = conveyor_produce::manifest::load_all(&registered)
        .expect("every committed blueprint loads against the live registry");
    let blueprint = loaded
        .blueprints
        .iter()
        .find(|blueprint| blueprint.key == "audit_video")
        .expect("the audit_video blueprint is committed");

    let phases: Vec<(&str, &str)> = blueprint
        .phases
        .iter()
        .map(|phase| (phase.id.as_str(), phase.action.as_str()))
        .collect();
    assert_eq!(
        phases,
        vec![
            ("extract_frames", "analyse.extract_frames"),
            ("ocr", "media.ocr"),
            ("vision_verification", "analyse.video"),
            ("report", "analyse.report"),
            ("store", "documents.compose"),
        ],
        "the four audit phases plus the report store"
    );

    let known: std::collections::BTreeSet<&str> = registered.into_iter().collect();
    for phase in &blueprint.phases {
        assert!(
            known.contains(phase.action.as_str()),
            "phase `{}` names `{}`, which the live registry does not serve",
            phase.id,
            phase.action
        );
    }

    assert!(
        loaded
            .unresolved
            .iter()
            .all(|row| row.blueprint != "audit_video"),
        "audit_video keeps every phase resolved: {:?}",
        loaded.unresolved
    );
}
