//! #1725 P8/S11 — the analysis and website actions execute against their declared services.
//!
//! `analyse.inspect` dispatches `webscraper`'s scrape path; `analyse.assess` runs a rubric over a
//! stored document; `analyse.extract_frames` enqueues the existing `media.thumbnail` executor job;
//! `produce.redesign` asks the inference router through the shared compose transport and binds the
//! answer to the local floor.
//!
//! The fixture is the one `media_discovery_tools.rs` established: a fresh Postgres, a seeded
//! tenant, one destination stub behind both external service URLs, and the tenant's sealed
//! licence token. The stub answers the inference path with an OpenAI-shaped redesign document and
//! every other path with the passthrough `{"stub": true, "path": ...}` body.

#[path = "support/mod.rs"]
mod support;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use axum::response::IntoResponse as _;
use base64::Engine as _;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

/// One test at a time: the destination base URLs are process-global.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const WEBSCRAPER_URL: &str = "CONVEYOR_EXTERNAL_WEBSCRAPER_URL";
const INFERENCE_URL: &str = "CONVEYOR_EXTERNAL_INFERENCE_URL";

/// The stub answers a duplicate change id when this is set, for the 422 path.
struct Stub {
    base: String,
    hits: Arc<AtomicUsize>,
    duplicate_ids: Arc<AtomicBool>,
}

async fn answer(
    axum::extract::State((hits, duplicate_ids)): axum::extract::State<(
        Arc<AtomicUsize>,
        Arc<AtomicBool>,
    )>,
    uri: axum::http::Uri,
    body: Option<axum::Json<Value>>,
) -> axum::response::Response {
    hits.fetch_add(1, Ordering::SeqCst);
    let user_turn = body
        .as_ref()
        .and_then(|axum::Json(body)| body.get("messages"))
        .and_then(Value::as_array)
        .and_then(|messages| {
            messages
                .iter()
                .rev()
                .find(|message| message.get("role").and_then(Value::as_str) == Some("user"))
        })
        .and_then(|message| message.get("content"))
        .and_then(Value::as_str)
        .unwrap_or_default();
    let is_redesign = serde_json::from_str::<Value>(user_turn)
        .ok()
        .is_some_and(|request| request.get("document").is_some());
    if is_redesign {
        let second = if duplicate_ids.load(Ordering::SeqCst) {
            "c1"
        } else {
            "c2"
        };
        let content = json!({
            "title": "The stub's redesign",
            "summary": "The stub simplifies the hero and the form.",
            "changes": [
                {"id": "c1", "section": "hero", "instruction": "shorten the headline",
                 "rationale": "reads faster"},
                {"id": second, "section": "form", "instruction": "remove one field",
                 "rationale": "fewer decisions"}
            ]
        })
        .to_string();
        return axum::Json(json!({
            "choices": [{"finish_reason": "stop", "message": {"role": "assistant", "content": content}}]
        }))
        .into_response();
    }
    axum::Json(json!({"stub": true, "path": uri.path()})).into_response()
}

impl Stub {
    async fn start() -> Stub {
        let hits = Arc::new(AtomicUsize::new(0));
        let duplicate_ids = Arc::new(AtomicBool::new(false));
        let app = axum::Router::new()
            .fallback(axum::routing::any(answer))
            .with_state((hits.clone(), duplicate_ids.clone()));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the destination stub");
        let addr = listener.local_addr().expect("stub addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Stub {
            base: format!("http://{addr}"),
            hits,
            duplicate_ids,
        }
    }

    fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }
}

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    stub: Stub,
    running: support::Running,
}

impl Fixture {
    async fn new() -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        let stub = Stub::start().await;
        support::set_env(WEBSCRAPER_URL, &stub.base);
        support::set_env(INFERENCE_URL, &stub.base);
        let running = support::Running::start(&pg).await;
        Fixture {
            pg,
            seeded,
            stub,
            running,
        }
    }

    async fn invoke(&self, action: &str, input: Value) -> (u16, Value) {
        self.running
            .invoke(action, "dev:alice", input, None, None, None)
            .await
    }

    /// A document with stored bytes, through the public `documents.create` path.
    async fn create_document(&self, content_type: &str, bytes: &[u8]) -> String {
        let (status, body) = self
            .invoke(
                "documents.create",
                json!({
                    "title": format!("S11 fixture ({content_type})"),
                    "content_type": content_type,
                    "content_base64": base64::engine::general_purpose::STANDARD.encode(bytes),
                }),
            )
            .await;
        assert_eq!(status, 201, "documents.create: {body}");
        body["output"]["id"]
            .as_str()
            .expect("the document id")
            .to_owned()
    }

    /// The number of rows in the `job` table. A page reading is a read, so it enqueues none.
    async fn job_rows(&self) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM job")
            .fetch_one(&self.pg.super_pool)
            .await
            .expect("the job-table count")
    }

    /// The number of rows in the `document` table. A read writes no document.
    async fn document_rows(&self) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM document")
            .fetch_one(&self.pg.super_pool)
            .await
            .expect("the document-table count")
    }
}

/// Store an analysis result in the job engine: one succeeded job whose recorded result is the
/// report — the `payload.result` shape `record_result` and the runner write, and the document
/// `jobs.get` reports as the job's recorded output.
async fn store_analysis(fixture: &Fixture, kind: &str, report: Value) -> String {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO job (tenant_id, kind, dedupe_key, status, attempts, payload)
         VALUES ($1, $2, $3, 'succeeded', 1, jsonb_build_object('result', $4::jsonb))
         RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(kind)
    .bind(Uuid::now_v7().to_string())
    .bind(report)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("a stored analysis job");
    id.to_string()
}

/// A minimal ISO-BMFF-shaped mp4 the documents allowlist accepts.
fn mp4_bytes() -> Vec<u8> {
    let mut bytes = vec![0u8; 32];
    bytes[4..8].copy_from_slice(b"ftyp");
    bytes[8..12].copy_from_slice(b"isom");
    bytes
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_site_family_executes_and_binds_the_model() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;

    // ── inspect: the declaration reaches the scraper's own path ──────────────────────────
    let (status, body) = fixture
        .invoke("analyse.inspect", json!({"url": "https://example.test/"}))
        .await;
    assert_eq!(status, 200, "analyse.inspect: {body}");
    assert_eq!(body["output"]["path"], "/api/scrape/url", "{body}");

    // ── assess: a rubric over a stored page ──────────────────────────────────────────────
    let html = fixture
        .create_document(
            "text/plain",
            b"<html><head><title>Emergency plumber in Leeds</title></head>\
              <body><h1>Emergency plumber in Leeds</h1>\
              <p>An emergency plumber in Leeds answers burst pipes day and night.</p></body></html>",
        )
        .await;
    let (status, body) = fixture
        .invoke(
            "analyse.assess",
            json!({"document_id": html, "url": "https://example.test/", "rubric": "content"}),
        )
        .await;
    assert_eq!(status, 200, "analyse.assess: {body}");
    assert_eq!(body["output"]["url"], "https://example.test/", "{body}");
    assert!(
        body["output"]["scorecard"]["overall_score"].is_number(),
        "the report carries a score: {body}"
    );

    // ── extract_frames: one enqueued media.thumbnail job naming the stored video ─────────
    let video = fixture.create_document("video/mp4", &mp4_bytes()).await;
    let (status, body) = fixture
        .invoke(
            "analyse.extract_frames",
            json!({"video_document": video, "count": 3}),
        )
        .await;
    assert_eq!(status, 200, "analyse.extract_frames: {body}");
    let job_id = body["output"]["job_id"]
        .as_str()
        .expect("the enqueued job id");
    let mut tx = begin_scoped(&fixture.pg.runtime, fixture.seeded.tenant)
        .await
        .expect("scoped tx");
    let kind: String = sqlx::query_scalar("SELECT kind FROM job WHERE id = $1::uuid")
        .bind(job_id)
        .fetch_one(&mut *tx)
        .await
        .expect("the enqueued job row");
    let _ = tx.rollback().await;
    assert_eq!(kind, "media.thumbnail");

    // ── redesign: the compose transport asks the router, and the floor binds the answer ──
    let (status, body) = fixture
        .invoke(
            "produce.redesign",
            json!({"document_id": html, "brief": "make the hero say what we do"}),
        )
        .await;
    assert_eq!(status, 200, "produce.redesign: {body}");
    assert_eq!(body["output"]["title"], "The stub's redesign", "{body}");
    assert_eq!(
        body["output"]["changes"].as_array().map(Vec::len),
        Some(2),
        "{body}"
    );
    assert_eq!(body["output"]["changes"][0]["id"], "c1", "{body}");

    // A duplicate id is a 422, not a 5xx: the workflow tick must not re-buy the answer.
    fixture.stub.duplicate_ids.store(true, Ordering::SeqCst);
    let (status, body) = fixture
        .invoke(
            "produce.redesign",
            json!({"document_id": html, "brief": "make the hero say what we do"}),
        )
        .await;
    assert_eq!(status, 422, "duplicate id refused: {body}");
    assert!(
        body.to_string().contains("redesign-invalid"),
        "the refusal names its code: {body}"
    );

    assert!(
        fixture.stub.hits() >= 3,
        "the inspection and the two model turns reached the stub"
    );
}

/// #2107 P1 — every page-reading `analyse.*` action reads the caller's stored documents, returns
/// its typed report, writes no row, and refuses another tenant's document id.
///
/// The six page-reading verbs are `analyse.site`, `analyse.brand`, `analyse.content`,
/// `analyse.report`, `analyse.app` and `analyse.assess` (the registry test fixes the whole
/// twelve-verb family since #2436; the other three — `inspect`, `extract_frames`, `video` —
/// dispatch a service or enqueue a job rather than read a stored page).
// (#2436 re-binds the analysis A/B scenario id to compare_two_stored_analyses below.)
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_page_reading_analyse_action_runs_on_stored_evidence() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;

    // One stored, active page with bytes — the evidence every page-reading handler reads.
    let page = fixture
        .create_document(
            "text/plain",
            b"<html><head><title>Emergency plumber in Leeds</title></head>\
              <body><h1>Emergency plumber in Leeds</h1>\
              <p>An emergency plumber in Leeds answers burst pipes day and night.</p>\
              <a href=\"https://example.test/about\">About us</a></body></html>",
        )
        .await;

    // No row is written by any of the six handlers: `crates/actions/src/analysis/` contains no
    // INSERT/UPDATE/DELETE at all, and every one declares `effect = "read"` (measured:
    // `grep -rnE 'INSERT INTO|UPDATE .* SET|DELETE FROM' crates/actions/src/analysis/` is empty).
    // There is therefore no analysis table to count; the concrete store check a read family can
    // still trip is an enqueued job, so the job-table count pins "no row is written".
    let jobs_before = fixture.job_rows().await;

    // ── analyse.site: {document_id, url} → one Report ────────────────────────────────────
    let (status, body) = fixture
        .invoke(
            "analyse.site",
            json!({"document_id": page, "url": "https://example.test/"}),
        )
        .await;
    assert_eq!(status, 200, "analyse.site: {body}");
    assert_eq!(body["output"]["url"], "https://example.test/", "{body}");
    assert!(
        body["output"]["findings"].is_array(),
        "a typed report: {body}"
    );
    assert!(
        body["output"]["scorecard"]["overall_score"].is_number(),
        "{body}"
    );

    // ── analyse.brand: {document_id, brand?} → one Report ────────────────────────────────
    let (status, body) = fixture
        .invoke(
            "analyse.brand",
            json!({
                "document_id": page,
                "brand": {"palette": ["#0b5fff"], "typography": ["Inter"]}
            }),
        )
        .await;
    assert_eq!(status, 200, "analyse.brand: {body}");
    assert!(body["output"]["findings"].is_array(), "{body}");
    assert!(
        body["output"]["scorecard"]["overall_score"].is_number(),
        "{body}"
    );

    // ── analyse.content: {document_ids: [..]} → one Report per page (an array) ───────────
    let (status, body) = fixture
        .invoke("analyse.content", json!({"document_ids": [page]}))
        .await;
    assert_eq!(status, 200, "analyse.content: {body}");
    let reports = body["output"].as_array().expect("an array of reports");
    assert_eq!(reports.len(), 1, "one report per stored page: {body}");
    assert!(reports[0]["findings"].is_array(), "{body}");
    assert!(
        reports[0]["scorecard"]["overall_score"].is_number(),
        "{body}"
    );

    // ── analyse.report: {document_id, claims: [..]} → one Report ─────────────────────────
    let (status, body) = fixture
        .invoke(
            "analyse.report",
            json!({
                "document_id": page,
                "claims": [{
                    "claim": "The plumber works in Leeds",
                    "reference": "Emergency plumber in Leeds"
                }]
            }),
        )
        .await;
    assert_eq!(status, 200, "analyse.report: {body}");
    assert!(body["output"]["findings"].is_array(), "{body}");
    assert!(
        body["output"]["scorecard"]["overall_score"].is_number(),
        "{body}"
    );

    // ── analyse.app: {document_ids: [..], routes: [..]} → one Report ──────────────────────
    let (status, body) = fixture
        .invoke(
            "analyse.app",
            json!({
                "document_ids": [page],
                "routes": [{"path": "/about", "served": true}]
            }),
        )
        .await;
    assert_eq!(status, 200, "analyse.app: {body}");
    assert!(body["output"]["findings"].is_array(), "{body}");
    assert!(
        body["output"]["scorecard"]["overall_score"].is_number(),
        "{body}"
    );

    // ── analyse.assess: {document_id, url, rubric} → one Report ───────────────────────────
    let (status, body) = fixture
        .invoke(
            "analyse.assess",
            json!({"document_id": page, "url": "https://example.test/", "rubric": "content"}),
        )
        .await;
    assert_eq!(status, 200, "analyse.assess: {body}");
    assert!(body["output"]["findings"].is_array(), "{body}");
    assert!(
        body["output"]["scorecard"]["overall_score"].is_number(),
        "{body}"
    );

    // Six reads, zero writes: the job table is unchanged.
    assert_eq!(
        fixture.job_rows().await,
        jobs_before,
        "a page reading is a read — no row is written"
    );

    // ── a document under a SECOND tenant is refused ──────────────────────────────────────
    // Seed dev-b with one stored page. Bob holds a single membership, so the dev token
    // resolves tenant dev-b without X-Active-Tenant.
    let _dev_b = support::seed(&fixture.pg, "dev-b", "bob", "Bob").await;
    let (status, body) = fixture
        .running
        .invoke(
            "documents.create",
            "dev:bob",
            json!({
                "title": "dev-b page",
                "content_type": "text/plain",
                "content_base64": base64::engine::general_purpose::STANDARD
                    .encode(b"<h1>dev-b only</h1>"),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "the dev-b document: {body}");
    let foreign = body["output"]["id"]
        .as_str()
        .expect("the dev-b document id")
        .to_owned();

    // Every page-reading handler resolves the id inside the caller's tenant, so a dev-a caller
    // holding dev-b's id gets the `resource_not_found` shape (`404`, "no such document in this
    // tenant"), never the other tenant's bytes.
    let foreign_inputs = [
        (
            "analyse.site",
            json!({"document_id": foreign.clone(), "url": "https://example.test/"}),
        ),
        ("analyse.brand", json!({"document_id": foreign.clone()})),
        (
            "analyse.content",
            json!({"document_ids": [foreign.clone()]}),
        ),
        ("analyse.report", json!({"document_id": foreign.clone()})),
        ("analyse.app", json!({"document_ids": [foreign.clone()]})),
        (
            "analyse.assess",
            json!({"document_id": foreign.clone(), "rubric": "site"}),
        ),
    ];
    for (action, input) in foreign_inputs {
        let (status, body) = fixture.invoke(action, input).await;
        assert_eq!(
            status, 404,
            "{action} refuses another tenant's document: {body}"
        );
        assert!(
            body.to_string().contains("no such document"),
            "{action} names the not-found reason: {body}"
        );
    }
}

// ── #2436 — the stored-analysis surfaces: compare, report PDF and fixes ROI ranking ─────

/// The report a stored analysis carries: `{url, findings, scorecard}`, the `Report` shape the
/// `analyse.*` actions return.
fn report(url: &str, findings: Value, overall: f64, grade: &str, buckets: Value) -> Value {
    json!({
        "url": url,
        "findings": findings,
        "scorecard": {"overall_score": overall, "grade": grade, "buckets": buckets},
    })
}

fn finding(category: &str, severity: &str, check_id: &str, title: &str) -> Value {
    json!({
        "check_id": check_id,
        "category": category,
        "severity": severity,
        "title": title,
        "description": format!("{title} was measured on the stored page."),
        "recommendation": format!("Fix {title}."),
        "url": "https://example.test/",
    })
}

// @verify=ANA.P1.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn compare_two_stored_analyses() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;

    let shared = finding("seo", "high", "seo-missing-title", "Missing title");
    let before = store_analysis(
        &fixture,
        "analyse.site",
        report(
            "https://example.test/",
            json!([shared.clone()]),
            80.0,
            "B",
            json!({"seo": 80.0, "accessibility": 70.0}),
        ),
    )
    .await;
    let after = store_analysis(
        &fixture,
        "analyse.site",
        report(
            "https://example.test/",
            json!([
                shared,
                finding("accessibility", "medium", "a11y-skip-link", "No skip link"),
            ]),
            88.5,
            "B",
            json!({"seo": 90.0, "accessibility": 75.0, "ux": 60.0}),
        ),
    )
    .await;

    let (status, body) = fixture
        .invoke(
            "analyse.compare",
            json!({"before_id": before, "after_id": after}),
        )
        .await;
    assert_eq!(status, 200, "analyse.compare: {body}");
    let out = &body["output"];
    assert_eq!(out["before_id"], json!(before), "{out}");
    assert_eq!(out["after_id"], json!(after), "{out}");
    assert_eq!(out["kind"], json!("analyse.site"), "{out}");

    // Every shared dimension, sorted, each with both scores and their delta; "ux" is only in
    // the candidate, so it is not a shared dimension.
    let dimensions = out["dimensions"].as_array().expect("dimensions");
    let names: Vec<&str> = dimensions
        .iter()
        .map(|row| row["dimension"].as_str().expect("a dimension"))
        .collect();
    assert_eq!(names, ["accessibility", "seo"], "{out}");
    assert_eq!(dimensions[0]["before_score"], json!(70.0), "{out}");
    assert_eq!(dimensions[0]["after_score"], json!(75.0), "{out}");
    assert_eq!(dimensions[0]["delta"], json!(5.0), "{out}");
    assert_eq!(dimensions[1]["before_score"], json!(80.0), "{out}");
    assert_eq!(dimensions[1]["after_score"], json!(90.0), "{out}");
    assert_eq!(dimensions[1]["delta"], json!(10.0), "{out}");
    assert_eq!(out["overall"]["delta"], json!(8.5), "{out}");
    assert_eq!(out["findings"]["new_findings"], json!(1), "{out}");
    assert_eq!(out["findings"]["resolved_findings"], json!(0), "{out}");
    assert_eq!(out["findings"]["persistent_findings"], json!(1), "{out}");
}

// @verify=ANA.P1.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn compare_refuses_unstored_or_incomparable() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;

    // An id no job of this tenant carries: 404 naming the id, writing nothing.
    let unknown = Uuid::now_v7();
    let jobs_before = fixture.job_rows().await;
    let documents_before = fixture.document_rows().await;
    let (status, body) = fixture
        .invoke(
            "analyse.compare",
            json!({"before_id": unknown, "after_id": unknown}),
        )
        .await;
    assert_eq!(status, 404, "{body}");
    assert_eq!(body["type"], json!("not_found"), "{body}");
    assert!(
        body.to_string().contains(&unknown.to_string()),
        "the refusal names the offending id: {body}"
    );
    assert_eq!(
        fixture.job_rows().await,
        jobs_before,
        "an unknown id writes no job"
    );
    assert_eq!(
        fixture.document_rows().await,
        documents_before,
        "an unknown id writes no document"
    );

    // Two stored analyses of different kinds: a typed 409 naming both kinds, writing nothing.
    let site = store_analysis(
        &fixture,
        "analyse.site",
        report(
            "https://example.test/",
            json!([]),
            80.0,
            "B",
            json!({"seo": 80.0}),
        ),
    )
    .await;
    let app = store_analysis(
        &fixture,
        "analyse.app",
        report(
            "https://example.test/",
            json!([]),
            70.0,
            "C",
            json!({"seo": 70.0}),
        ),
    )
    .await;
    let jobs_before = fixture.job_rows().await;
    let documents_before = fixture.document_rows().await;
    let (status, body) = fixture
        .invoke(
            "analyse.compare",
            json!({"before_id": site, "after_id": app}),
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], json!("incomparable_analyses"), "{body}");
    let text = body.to_string();
    assert!(text.contains("analyse.site"), "{body}");
    assert!(text.contains("analyse.app"), "{body}");
    assert_eq!(
        fixture.job_rows().await,
        jobs_before,
        "a refusal writes no job"
    );
    assert_eq!(
        fixture.document_rows().await,
        documents_before,
        "a refusal writes no document"
    );
}

// @verify=ANA.P2.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn critique_report_exports_pdf() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;

    let critique = store_analysis(
        &fixture,
        "analyse.assess",
        report(
            "https://example.test/",
            json!([
                finding("seo", "critical", "seo-missing-title", "Missing title"),
                finding("accessibility", "medium", "a11y-skip-link", "No skip link"),
            ]),
            62.0,
            "D",
            json!({"seo": 50.0, "accessibility": 74.0}),
        ),
    )
    .await;

    let (status, body) = fixture
        .invoke("analyse.report_pdf", json!({"analysis_id": critique}))
        .await;
    assert_eq!(status, 200, "analyse.report_pdf: {body}");
    let out = &body["output"];
    assert_eq!(out["analysis_id"], json!(critique), "{out}");
    assert_eq!(out["content_type"], json!("application/pdf"), "{out}");
    // One page per report section: summary, category scores, one findings page per category.
    assert_eq!(out["pages"], json!(4), "{out}");
    let encoded = out["base64"].as_str().expect("the PDF bytes");
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .expect("the PDF is base64");
    assert!(bytes.starts_with(b"%PDF-"), "the bytes are a PDF");
    assert_eq!(out["bytes"].as_u64(), Some(bytes.len() as u64), "{out}");
    assert_eq!(
        out["sha256"],
        json!(conveyor_render::sha256_hex(&bytes)),
        "the response names the document's sha256: {out}"
    );
}

// @verify=ANA.P2.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn report_pdf_unknown_id_writes_nothing() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let unknown = Uuid::now_v7();
    let jobs_before = fixture.job_rows().await;
    let documents_before = fixture.document_rows().await;
    let (status, body) = fixture
        .invoke("analyse.report_pdf", json!({"analysis_id": unknown}))
        .await;
    assert_eq!(status, 404, "{body}");
    assert_eq!(body["type"], json!("not_found"), "{body}");
    assert!(body.to_string().contains(&unknown.to_string()), "{body}");
    assert_eq!(fixture.job_rows().await, jobs_before);
    assert_eq!(fixture.document_rows().await, documents_before);
}

// @verify=ANA.P3.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fixes_rank_by_impact_against_cost() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;

    let mut critique = report(
        "https://example.test/",
        json!([finding("seo", "high", "seo-missing-title", "Missing title")]),
        62.0,
        "D",
        json!({"seo": 50.0}),
    );
    critique["fixes"] = json!([
        {"id": "f-low", "title": "Low impact fix", "impact": 4.0,
         "impact_source": "finding: seo-missing-title", "cost": 2.0,
         "cost_source": "estimated effort: 2 days"},
        {"id": "f-fast", "title": "Quick win", "impact": 3.0,
         "impact_source": "finding: seo-missing-title", "cost": 1.0,
         "cost_source": "estimated effort: 1 day"},
        {"id": "f-tie-hi", "title": "Higher impact tie", "impact": 6.0,
         "impact_source": "finding: seo-missing-title", "cost": 3.0,
         "cost_source": "estimated effort: 3 days"},
        {"id": "f-alt", "title": "Best ROI", "impact": 9.0,
         "impact_source": "finding: seo-missing-title", "cost": 2.0,
         "cost_source": "estimated effort: 2 days"}
    ]);
    let critique = store_analysis(&fixture, "analyse.assess", critique).await;

    let (status, body) = fixture
        .invoke("analyse.fixes_rank", json!({"analysis_id": critique}))
        .await;
    assert_eq!(status, 200, "analyse.fixes_rank: {body}");
    let out = &body["output"];
    assert_eq!(out["analysis_id"], json!(critique), "{out}");
    assert!(
        out["tie_break"]
            .as_str()
            .is_some_and(|rule| rule.contains("roi descending")),
        "the stated tie-break is returned: {out}"
    );
    let ranked = out["ranked"].as_array().expect("ranked rows");
    let ids: Vec<&str> = ranked
        .iter()
        .map(|row| row["id"].as_str().expect("id"))
        .collect();
    assert_eq!(ids, ["f-alt", "f-fast", "f-tie-hi", "f-low"], "{out}");
    for (index, row) in ranked.iter().enumerate() {
        assert_eq!(row["rank"], json!(index + 1), "{row}");
        assert!(row["impact"].is_number(), "{row}");
        assert!(row["impact_source"].is_string(), "{row}");
        assert!(row["cost"].is_number(), "{row}");
        assert!(row["cost_source"].is_string(), "{row}");
        assert!(row["roi"].is_number(), "{row}");
    }
    assert_eq!(ranked[0]["roi"], json!(4.5), "{out}");
    // The tie-break: equal ROI, higher impact first.
    assert_eq!(ranked[2]["roi"], ranked[3]["roi"], "{out}");
    assert!(
        ranked[2]["impact"].as_f64() > ranked[3]["impact"].as_f64(),
        "{out}"
    );
}

// @verify=ANA.P3.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fixes_rank_marks_unmeasured_and_empty() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;

    let mut critique = report(
        "https://example.test/",
        json!([finding("seo", "high", "seo-missing-title", "Missing title")]),
        62.0,
        "D",
        json!({"seo": 50.0}),
    );
    critique["fixes"] = json!([
        {"id": "measured", "impact": 5.0, "impact_source": "finding: seo-missing-title",
         "cost": 2.0, "cost_source": "estimated effort: 2 days"},
        {"id": "no-cost", "impact": 4.0, "impact_source": "finding: seo-missing-title"},
        {"id": "no-source", "impact": 4.0, "cost": 2.0}
    ]);
    let critique = store_analysis(&fixture, "analyse.assess", critique).await;

    let (status, body) = fixture
        .invoke("analyse.fixes_rank", json!({"analysis_id": critique}))
        .await;
    assert_eq!(status, 200, "analyse.fixes_rank: {body}");
    let out = &body["output"];
    assert_eq!(out["ranked"].as_array().map(Vec::len), Some(1), "{out}");
    assert_eq!(out["ranked"][0]["id"], json!("measured"), "{out}");
    assert_eq!(out["ranked"][0]["rank"], json!(1), "{out}");
    let unmeasured = out["unmeasured"].as_array().expect("unmeasured rows");
    assert_eq!(unmeasured.len(), 2, "{out}");
    let ids: Vec<&str> = unmeasured
        .iter()
        .map(|row| row["id"].as_str().expect("id"))
        .collect();
    assert_eq!(ids, ["no-cost", "no-source"], "{out}");
    for row in unmeasured {
        assert!(
            row.get("rank").is_none(),
            "an unmeasured fix receives no rank: {row}"
        );
        assert!(
            row["reason"]
                .as_str()
                .is_some_and(|reason| !reason.is_empty()),
            "{row}"
        );
    }

    // An empty fix set returns an empty ranking rather than an error.
    let empty = store_analysis(
        &fixture,
        "analyse.assess",
        report("https://example.test/", json!([]), 100.0, "A", json!({})),
    )
    .await;
    let (status, body) = fixture
        .invoke("analyse.fixes_rank", json!({"analysis_id": empty}))
        .await;
    assert_eq!(status, 200, "analyse.fixes_rank empty: {body}");
    let out = &body["output"];
    assert_eq!(out["ranked"], json!([]), "{out}");
    assert_eq!(out["unmeasured"], json!([]), "{out}");
}
