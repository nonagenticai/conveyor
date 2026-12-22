//! #2119 — the audit family runs its scans, variants, reports and deliverables end to end.
//!
//! The six audit blueprints dispatch their declared actions in order through the run engine:
//! `seo_audit` and `cro_audit` run the narrated chain behind the `generate_video`/`narrated`
//! knobs, `marketing_scorecard` and `growth_bundle` merge their evidence into the report, and
//! `website_review` keeps its six-node base trace while each opt-in (critique, redesign, video)
//! selects its own rows and documents. Every run is driven through `produce.run` and the real
//! workflow node executor; media jobs are completed between ticks through the store's result
//! channel, and the external hosts (webscraper, inference, speech) are one local stub.
//!
//! The two audit blueprints proven elsewhere are cited, not re-proven: `website_review`'s base
//! six-node trace by `analysis_scan_run.rs::a_scan_assess_report_run_stores_its_findings`
//! (ANA.P3.1) and `audit_video` by
//! `analysis_scan_run.rs::the_audit_video_blueprint_runs_on_tenant_evidence` (ANA.P4.1).

use crate::support;

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use axum::response::IntoResponse as _;
use base64::Engine as _;
use conveyor_store::begin_scoped;
use conveyor_store::secret::create_secret_tx;
use serde_json::{Value, json};
use uuid::Uuid;

/// One test at a time: the external service URLs are process-global.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const TOKEN: &str = "dev:alice";
const WEBSCRAPER_URL: &str = "CONVEYOR_EXTERNAL_WEBSCRAPER_URL";

const TARGET: &str = "https://example.test/";
const SITEMAP: &str = "https://sitemap.example.test/sitemap.xml";
const COMPETITOR_ONE: &str = "https://competitor-one.test/";
const COMPETITOR_TWO: &str = "https://competitor-two.test/";
const INTENT: &str = "emergency plumber leads";
const AUTH_PASSWORD: &str = "SECRET-AUTH-PASSWORD-7c3e";
const LOGIN_COOKIE: &str = "SESSIONCOOKIE-99f3";

/// The six audit blueprints of the family (M2 capability map: audit family, 6 project types).
const AUDIT_BLUEPRINTS: [&str; 6] = [
    "seo_audit",
    "cro_audit",
    "marketing_scorecard",
    "growth_bundle",
    "website_review",
    "audit_video",
];

/// The sitemap the stub answers for a `sitemap.xml` fetch: two in-scope pages and one foreign
/// host that must never be fetched.
const SITEMAP_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
  <url><loc>https://example.test/page-a</loc></url>
  <url><loc>https://sitemap.example.test/page-b</loc></url>
  <url><loc>https://outside.test/leak</loc></url>
</urlset>"#;

/// A 44-byte WAV header with no samples: the shape the document store accepts for `audio/wav`.
fn wav_bytes() -> Vec<u8> {
    let mut bytes = Vec::with_capacity(44);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&36u32.to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes()); // PCM
    bytes.extend_from_slice(&1u16.to_le_bytes()); // mono
    bytes.extend_from_slice(&24_000u32.to_le_bytes());
    bytes.extend_from_slice(&48_000u32.to_le_bytes()); // byte rate
    bytes.extend_from_slice(&2u16.to_le_bytes()); // block align
    bytes.extend_from_slice(&16u16.to_le_bytes()); // bits
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&0u32.to_le_bytes());
    bytes
}

fn page_html(url: &str) -> String {
    format!(
        "<html><head><title>{url}</title></head>\
         <body><p>Thin page at {url}</p><img src=\"logo.png\"></body></html>"
    )
}

#[derive(Clone, Debug)]
struct Recorded {
    path: String,
    body: String,
}

#[derive(Clone)]
struct StubState {
    requests: Arc<Mutex<Vec<Recorded>>>,
    llm_ok: Arc<AtomicBool>,
}

fn chat_reply(content: Value) -> axum::response::Response {
    axum::Json(json!({
        "choices": [{
            "finish_reason": "stop",
            "message": {"role": "assistant", "content": content.to_string()}
        }]
    }))
    .into_response()
}

/// The ids the script compose action asked the model to answer for, read out of its system prompt.
fn ids_after(system: &str, marker: &str, stop: &str) -> Vec<String> {
    let start = system
        .find(marker)
        .map(|index| index + marker.len())
        .unwrap_or(system.len());
    let rest = &system[start..];
    let end = rest.find(stop).unwrap_or(rest.len());
    rest[..end]
        .split(',')
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
        .collect()
}

async fn answer(
    axum::extract::State(state): axum::extract::State<StubState>,
    uri: axum::http::Uri,
    body: axum::body::Bytes,
) -> axum::response::Response {
    let body_text = String::from_utf8_lossy(&body).into_owned();
    state
        .requests
        .lock()
        .expect("the stub request log")
        .push(Recorded {
            path: uri.path().to_owned(),
            body: body_text.clone(),
        });

    match uri.path() {
        "/api/scrape/url" => {
            let request: Value = serde_json::from_str(&body_text).unwrap_or(Value::Null);
            let url = request
                .get("url")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let html = if url.ends_with("sitemap.xml") {
                SITEMAP_XML.to_owned()
            } else {
                page_html(&url)
            };
            axum::Json(json!({
                "url": url,
                "html_content": html,
                "status": "completed",
            }))
            .into_response()
        }
        "/login" => axum::response::Response::builder()
            .status(axum::http::StatusCode::OK)
            .header(
                "set-cookie",
                format!("sid={LOGIN_COOKIE}; Path=/; HttpOnly"),
            )
            .body(axum::body::Body::from("ok"))
            .expect("the login stub response"),
        "/api/chat/completions" => {
            let request: Value = serde_json::from_str(&body_text).unwrap_or(Value::Null);
            let system = request["messages"]
                .as_array()
                .and_then(|messages| messages.iter().find(|m| m["role"] == "system"))
                .and_then(|m| m["content"].as_str())
                .unwrap_or_default()
                .to_owned();
            if system.contains("shot lists") {
                let ids = ids_after(&system, "in this order: ", ". Each description");
                let shots: Vec<Value> = ids
                    .iter()
                    .map(|id| {
                        json!({
                            "id": id,
                            "description": format!("the stub's description of {id}")
                        })
                    })
                    .collect();
                chat_reply(json!({
                    "storyline": "the stub's through-line",
                    "shots": shots
                }))
            } else if system.contains("propose redesigns") {
                chat_reply(json!({
                    "title": "A simpler captured site",
                    "summary": "The redesign simplifies the hero and the signup form.",
                    "changes": [{
                        "id": "c1",
                        "section": "hero",
                        "instruction": "Name the offer in the headline.",
                        "rationale": "The visitor learns what the page is for in one line."
                    }]
                }))
            } else if system.contains("assess a web page") {
                if !state.llm_ok.load(Ordering::SeqCst) {
                    return (
                        axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                        "the model is unavailable",
                    )
                        .into_response();
                }
                chat_reply(json!({
                    "findings": [{
                        "check_id": "llm-clarity",
                        "severity": "medium",
                        "title": "LLM clarity finding",
                        "description": "The page does not say what it offers.",
                        "recommendation": "State the offer in the hero."
                    }]
                }))
            } else {
                (
                    axum::http::StatusCode::BAD_REQUEST,
                    "the stub was asked something it does not answer",
                )
                    .into_response()
            }
        }
        "/api/tts/synthesize" => axum::Json(json!({
            "audio_base64": base64::engine::general_purpose::STANDARD.encode(wav_bytes()),
            "sample_rate": 24_000,
            "duration_sec": 0.0,
            "provider": "kokoro",
            "voice": "af_heart",
            "format": "wav",
            "speech_seconds": 0.0,
            "pause_seconds": 0.0,
        }))
        .into_response(),
        _ => (
            axum::http::StatusCode::NOT_FOUND,
            axum::Json(json!({"stub": true, "path": uri.path()})),
        )
            .into_response(),
    }
}

struct Stub {
    base: String,
    requests: Arc<Mutex<Vec<Recorded>>>,
    llm_ok: Arc<AtomicBool>,
}

impl Stub {
    async fn start() -> Stub {
        let requests = Arc::new(Mutex::new(Vec::new()));
        let llm_ok = Arc::new(AtomicBool::new(true));
        let state = StubState {
            requests: requests.clone(),
            llm_ok: llm_ok.clone(),
        };
        let app = axum::Router::new()
            .fallback(axum::routing::any(answer))
            .with_state(state);
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the destination stub");
        let addr = listener.local_addr().expect("stub addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Stub {
            base: format!("http://{addr}"),
            requests,
            llm_ok,
        }
    }

    fn configure(&self) {
        support::set_env(WEBSCRAPER_URL, &self.base);
    }

    fn requests(&self) -> Vec<Recorded> {
        self.requests.lock().expect("the stub request log").clone()
    }

    fn scrape_urls(&self) -> Vec<String> {
        self.requests()
            .into_iter()
            .filter(|request| request.path == "/api/scrape/url")
            .map(|request| {
                serde_json::from_str::<Value>(&request.body)
                    .ok()
                    .and_then(|body| body.get("url").and_then(Value::as_str).map(str::to_owned))
                    .unwrap_or_default()
            })
            .collect()
    }

    fn chat_calls(&self) -> usize {
        self.requests()
            .iter()
            .filter(|request| request.path == "/api/chat/completions")
            .count()
    }

    fn login_calls(&self) -> usize {
        self.requests()
            .iter()
            .filter(|request| request.path == "/login")
            .count()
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
        conveyor_store::seed::catalogue(&pg.owner)
            .await
            .expect("the catalogue seed");
        // The full embedded catalogue: the content project types (`seo_audit`, `cro_audit`, …)
        // are imported into the tenant by `seed_catalogue`; `seed::catalogue` installs only the
        // `delivery` row, card types and the board template.
        conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
            .await
            .expect("the tenant catalogue import");
        // WP-M6 (D3): the audit workflow's slides step invokes decks.render, which now enforces
        // its approval-policy gate; admit it through an earned waiver (the gate has its own
        // suite in deck_policy.rs).
        support::allow_action(&pg, seeded.tenant, "decks.render").await;
        support::allow_action(&pg, seeded.tenant, "produce.deck").await;
        let stub = Stub::start().await;
        stub.configure();
        support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &stub.base, None)
            .await;
        support::register_service_endpoint(&pg, seeded.tenant, "tts", &stub.base, None).await;
        let running = support::Running::start(&pg).await;
        let fixture = Fixture {
            pg,
            seeded,
            stub,
            running,
        };
        // The speech host's licence gate introspects the tenant's sealed licence token.
        fixture
            .seal("licence.token", b"audit-family-licence-token")
            .await;
        fixture
    }

    async fn invoke(&self, action: &str, input: Value) -> (u16, Value) {
        self.running
            .invoke(action, TOKEN, input, None, None, None)
            .await
    }

    /// Seal one tenant secret the actions under test open.
    async fn seal(&self, name: &str, value: &[u8]) {
        let mut tx = begin_scoped(&self.pg.runtime, self.seeded.tenant)
            .await
            .expect("scoped tx");
        create_secret_tx(&mut tx, self.seeded.tenant, name, value, "tenant")
            .await
            .expect("seal the secret");
        tx.commit().await.expect("commit the secret");
    }

    /// A stored, active page every audit type reads.
    async fn create_page(&self) -> String {
        let html = b"<html><head><title>Emergency plumber in Leeds</title></head>\
                     <body><h1>Emergency plumber in Leeds</h1>\
                     <p>An emergency plumber in Leeds answers burst pipes day and night.</p>\
                     <a href=\"https://example.test/about\">About us</a></body></html>";
        let (status, body) = self
            .invoke(
                "documents.create",
                json!({
                    "title": format!("Audit page {}", Uuid::now_v7().simple()),
                    "content_type": "text/html",
                    "content_base64": base64::engine::general_purpose::STANDARD.encode(html),
                }),
            )
            .await;
        assert_eq!(status, 201, "documents.create: {body}");
        body["output"]["id"]
            .as_str()
            .expect("the page document id")
            .to_owned()
    }

    /// A project of the given content project type.
    async fn create_project(&self, project_type: &str) -> String {
        let (status, body) = self
            .invoke(
                "projects.create",
                json!({
                    "title": format!("Audit proof {}", Uuid::now_v7().simple()),
                    "project_type_code": project_type,
                }),
            )
            .await;
        assert_eq!(status, 201, "projects.create {project_type}: {body}");
        body["output"]["id"]
            .as_str()
            .expect("the project id")
            .to_owned()
    }

    /// The newest stored document with `title`: its id, body and metadata.
    async fn latest_document_row(&self, title: &str) -> (Uuid, String, Value) {
        sqlx::query_as::<_, (Uuid, String, Value)>(
            "SELECT id, body, meta FROM document
              WHERE tenant_id = $1 AND title = $2
              ORDER BY created_at DESC, id DESC
              LIMIT 1",
        )
        .bind(self.seeded.tenant_id)
        .bind(title)
        .fetch_one(&self.pg.super_pool)
        .await
        .unwrap_or_else(|error| panic!("the stored document {title}: {error}"))
    }

    async fn document_count(&self, title: &str) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM document WHERE tenant_id = $1 AND title = $2")
            .bind(self.seeded.tenant_id)
            .bind(title)
            .fetch_one(&self.pg.super_pool)
            .await
            .expect("count the stored documents")
    }

    async fn media_video_job_count(&self) -> i64 {
        sqlx::query_scalar(
            "SELECT count(*) FROM job
              WHERE tenant_id = $1
                AND kind IN ('media.record_browser', 'media.compile_video',
                             'media.produce_video', 'media.mux_video')",
        )
        .bind(self.seeded.tenant_id)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("count the media video jobs")
    }
}

/// The slides phase input: a title slide, which needs no image base.
fn deck() -> Value {
    json!({
        "deck": {
            "title": "Audit findings",
            "slides": [{"layout": "title", "title": "Audit findings", "subtitle": null}]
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
    })
}

/// Start a blueprint run through `produce.run`, declaring a spend ceiling for the run: the
/// narrated chain calls `produce.speech`, a `captures_usage` external action the workflow engine
/// refuses without `run.inputs.limits.cost_budget_usd`.
async fn start_run(fixture: &Fixture, blueprint: &str, project: &str, phases: Value) -> Uuid {
    let (status, body) = fixture
        .running
        .invoke(
            "produce.run",
            TOKEN,
            json!({"blueprint": blueprint, "project_id": project, "phases": phases}),
            None,
            None,
            None,
        )
        .await;
    assert!(
        status == 200 || status == 201,
        "produce.run {blueprint}: {body}"
    );
    let run_id =
        Uuid::parse_str(body["output"]["id"].as_str().expect("the run id")).expect("run uuid");
    sqlx::query(
        "UPDATE run
            SET inputs = jsonb_set(inputs, '{limits}', '{\"cost_budget_usd\": 100}'::jsonb, true)
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(run_id)
    .execute(&fixture.pg.super_pool)
    .await
    .expect("declare the run's spend budget");
    run_id
}

/// The run's status.
async fn run_status(fixture: &Fixture, run_id: Uuid) -> String {
    sqlx::query_scalar::<_, String>("SELECT status FROM run WHERE tenant_id = $1 AND id = $2")
        .bind(fixture.seeded.tenant_id)
        .bind(run_id)
        .fetch_one(&fixture.pg.super_pool)
        .await
        .expect("read the run status")
}

/// Complete every pending media job the phase enqueued, the way the in-process harness does:
/// record the executor's result through the store's own result writer and finish the job.
async fn complete_pending_media_jobs(fixture: &Fixture) {
    let jobs: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT id, kind FROM job
          WHERE tenant_id = $1
            AND status IN ('pending', 'running')
            AND kind IN ('media.record_browser', 'media.compile_video',
                         'media.render_html', 'media.thumbnail')
          ORDER BY created_at, id",
    )
    .bind(fixture.seeded.tenant_id)
    .fetch_all(&fixture.pg.super_pool)
    .await
    .expect("read the pending media jobs");
    for (job_id, kind) in jobs {
        let result = if kind == "media.render_html" {
            json!({
                "status": "completed",
                "output": "render.pdf",
                "content_type": "application/pdf",
                "bytes": 1024,
                "sha256": "cd".repeat(32),
            })
        } else {
            json!({
                "status": "completed",
                "output": "artefact.mp4",
                "content_type": "video/mp4",
                "bytes": 4096,
                "sha256": "ab".repeat(32),
            })
        };
        conveyor_store::jobs::record_result(
            &fixture.pg.runtime,
            fixture.seeded.tenant,
            job_id,
            result,
        )
        .await
        .expect("the media job result is recorded");
        sqlx::query("UPDATE job SET status = 'succeeded', updated_at = now() WHERE id = $1")
            .bind(job_id)
            .execute(&fixture.pg.super_pool)
            .await
            .expect("finish the media job");
    }
}

/// Drive a started run to a terminal status: tick the workflow node executor, completing any
/// media job a phase enqueued between ticks, and assert the run succeeded.
async fn drive_run(
    fixture: &Fixture,
    run_id: Uuid,
    blueprint: &str,
) -> Vec<(String, String, String)> {
    for _ in 0..40 {
        let status = run_status(fixture, run_id).await;
        if status != "queued" && status != "running" {
            break;
        }
        conveyor_actions::workflow::node::execute_node(
            &fixture.pg.runtime,
            fixture.seeded.tenant,
            "dev",
            run_id,
        )
        .await
        .unwrap_or_else(|failure| panic!("{blueprint} tick: {}", failure.message));
        complete_pending_media_jobs(fixture).await;
    }
    let trace = run_trace(fixture, run_id).await;
    assert!(
        !trace.is_empty(),
        "{blueprint}: the run dispatched at least one step"
    );
    assert_eq!(
        run_status(fixture, run_id).await,
        "succeeded",
        "{blueprint}: {trace:?}"
    );
    trace
}

/// The dispatched `(node, action, status)` trace in order.
async fn run_trace(fixture: &Fixture, run_id: Uuid) -> Vec<(String, String, String)> {
    sqlx::query_as(
        "SELECT node_id, action, status FROM run_step WHERE run_id = $1 ORDER BY position, attempt",
    )
    .bind(run_id)
    .fetch_all(&fixture.pg.super_pool)
    .await
    .expect("read the run trace")
}

/// The recorded output of one node step.
async fn step_output(fixture: &Fixture, run_id: Uuid, node_id: &str, action: &str) -> Value {
    sqlx::query_scalar::<_, Value>(
        "SELECT output FROM run_step
          WHERE run_id = $1 AND node_id = $2 AND action = $3
          ORDER BY position DESC, attempt DESC
          LIMIT 1",
    )
    .bind(run_id)
    .bind(node_id)
    .bind(action)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .unwrap_or_else(|error| panic!("step {node_id} ({action}): {error}"))
}

/// Assert the exact dispatched sequence and that every step succeeded.
fn assert_trace(trace: &[(String, String, String)], expected: &[(&str, &str)], blueprint: &str) {
    let dispatched: Vec<(&str, &str)> = trace
        .iter()
        .map(|(node, action, _)| (node.as_str(), action.as_str()))
        .collect();
    assert_eq!(dispatched, expected, "{blueprint}: {trace:?}");
    assert!(
        trace.iter().all(|(_, _, status)| status == "succeeded"),
        "{blueprint}: every step succeeded: {trace:?}"
    );
}

/// A stored report document: its body cites the source and its metadata holds findings + scorecard.
async fn store_document(fixture: &Fixture, title: &str, source: &str) -> Value {
    let (_, body, meta) = fixture.latest_document_row(title).await;
    assert!(
        body.contains(source),
        "{title}: the body names its evidence source {source}: {body}"
    );
    assert!(meta["findings"].is_array(), "{title}: findings: {meta}");
    assert!(meta["scorecard"].is_object(), "{title}: scorecard: {meta}");
    meta
}

/// A stored findings document with at least one finding and a scorecard.
async fn assert_finding_document(fixture: &Fixture, title: &str, source: &str) -> Value {
    let meta = store_document(fixture, title, source).await;
    let findings = meta["findings"]
        .as_array()
        .unwrap_or_else(|| panic!("{title}: findings: {meta}"));
    assert!(!findings.is_empty(), "{title}: findings: {meta}");
    meta
}

fn assert_every_finding_names_intent(findings: &[Value], intent: &str) {
    for finding in findings {
        assert!(
            !finding["url"].as_str().unwrap_or_default().is_empty(),
            "every finding carries its evidence source url: {finding}"
        );
        assert!(
            finding["evidence"]
                .as_str()
                .unwrap_or_default()
                .contains(intent),
            "every finding names the intent {intent:?}: {finding}"
        );
    }
}

/// Assert the delivery manifest names the findings document and a stored `video/mp4` deliverable.
async fn assert_video_delivery(
    fixture: &Fixture,
    manifest_title: &str,
    findings_title: &str,
) -> Uuid {
    let (findings_id, _, _) = fixture.latest_document_row(findings_title).await;
    let (_, body, _) = fixture.latest_document_row(manifest_title).await;
    let manifest: Value = serde_json::from_str(&body).expect("the manifest body is JSON");
    assert_eq!(
        manifest["schema"],
        json!("conveyor.delivery/1"),
        "{manifest}"
    );
    let entries = manifest["entries"]
        .as_array()
        .expect("the manifest entries");
    assert!(
        entries
            .iter()
            .any(|entry| entry["document_id"] == json!(findings_id.to_string())),
        "the manifest names the stored findings document: {manifest}"
    );
    let video = entries
        .iter()
        .find(|entry| entry["content_type"] == json!("video/mp4"))
        .unwrap_or_else(|| panic!("the manifest carries the video/mp4 deliverable: {manifest}"));
    assert_eq!(video["status"], json!("active"), "{video}");
    let video_id: Uuid = video["document_id"]
        .as_str()
        .expect("the video document id")
        .parse()
        .expect("the video document id is a uuid");
    let (kind, status, meta): (String, String, Value) =
        sqlx::query_as("SELECT kind, status, meta FROM document WHERE tenant_id = $1 AND id = $2")
            .bind(fixture.seeded.tenant_id)
            .bind(video_id)
            .fetch_one(&fixture.pg.super_pool)
            .await
            .expect("the stored video document");
    assert_eq!(kind, "document");
    assert_eq!(status, "active");
    assert_eq!(meta["content_type"], json!("video/mp4"), "{meta}");
    assert_eq!(meta["job_kind"], json!("media.compile_video"), "{meta}");
    video_id
}

/// The base six website_review phase inputs (the ANA.P3.1 shape); the caller adds opt-in knobs.
fn website_review_phases(page: &str) -> Value {
    json!({
        "capture": {"document_id": page, "url": TARGET},
        "analyse": {
            "document_id": page,
            "url": TARGET,
            "rubric": "site",
            "brand": null,
            "claims": [],
            "intent": null,
            "include_llm": false,
            "auth_info": null
        },
        "slide_plan": {
            "document_id": page,
            "url": TARGET,
            "rubric": "site",
            "slide_count": 6,
            "theme": "editorial",
            "aspect": "16:9",
            "title_card": false,
            "ken_burns": false,
            "source": "script"
        },
        "slides": deck(),
        "report": {"document_id": page, "claims": []},
        "growth_bundle": {
            "title": "Growth snippets",
            "body": "# Growth bundle\n\nThe snippet pack.",
            "analysis_title": "Analysis",
            "analysis_body": "# Analysis\n\nThe site scores well.",
            "brief": "a growth bundle brief",
            "target_duration_ms": 3000
        }
    })
}

// @verify=AUD.P1.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seo_audit_runs_the_narrated_chain_and_stores_the_deliverable() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let page = fixture.create_page().await;
    let project = fixture.create_project("seo_audit").await;

    let run = start_run(
        &fixture,
        "seo_audit",
        &project,
        json!({
            "crawl": {
                "document_id": page,
                "url": TARGET,
                "sitemap": SITEMAP,
                "sitemap_crawl": true,
                "competitor_urls": [COMPETITOR_ONE, COMPETITOR_TWO],
                "intent": INTENT,
                "generate_video": true
            },
            "analyse": {"document_id": page, "url": TARGET, "rubric": "site", "intent": INTENT},
            "script": {"brief": "A narrated summary of the SEO audit findings", "target_duration_ms": 3000},
            "slides": deck(),
            "narrate": {
                "text": "The SEO audit found pages to improve.",
                "voice": "af_heart",
                "speed": 1.0,
                "voice_acting": "warm, measured",
                "lexicon": []
            },
            "record": {
                "url": TARGET,
                "session": null,
                "duration_ms": 1000,
                "fps": 25,
                "width": 1280,
                "height": 720
            },
            "compile": {"shots": [{"id": "clip", "seconds": 1.5}], "name": "seo-audit.mp4", "width": 1280, "height": 720, "cadence": 30}
        }),
    )
    .await;
    let trace = drive_run(&fixture, run, "seo_audit").await;
    assert_trace(
        &trace,
        &[
            ("crawl", "analyse.site"),
            ("analyse", "analyse.assess"),
            ("script", "produce.script"),
            ("slides", "decks.render"),
            ("narrate", "produce.speech"),
            ("record", "media.record_browser"),
            ("compile", "media.compile_video"),
            ("report", "analyse.report"),
            ("store", "documents.compose"),
            ("deliver", "produce.deliver"),
        ],
        "seo_audit",
    );

    // The sitemap crawl fetched only the allowed hosts and named every competitor.
    let fetched: BTreeSet<String> = fixture.stub.scrape_urls().into_iter().collect();
    let expected: BTreeSet<String> = [
        TARGET,
        SITEMAP,
        "https://example.test/page-a",
        "https://sitemap.example.test/page-b",
        COMPETITOR_ONE,
        COMPETITOR_TWO,
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    assert_eq!(fetched, expected, "the crawl fetch set");
    assert!(
        fixture
            .stub
            .scrape_urls()
            .iter()
            .all(|url| !url.contains("outside.test")),
        "no host outside the named set is fetched"
    );

    // The stored SEO findings document names its evidence source and carries the findings.
    let meta = assert_finding_document(&fixture, "SEO audit findings", TARGET).await;
    let findings = meta["findings"].as_array().expect("findings");
    assert!(
        findings
            .iter()
            .any(|finding| { finding["check_id"] == json!("seo-competitor-page") }),
        "the competitor findings joined the report: {meta}"
    );
    assert_every_finding_names_intent(findings, INTENT);

    // The narrated video is stored as a deliverable in the manifest.
    assert_video_delivery(&fixture, "SEO audit delivery", "SEO audit findings").await;
}

// @verify=AUD.P1.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn include_llm_and_generate_video_variants() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;

    // include_llm off, generate_video on -> the script, slides, narrate, record and compile rows.
    let page = fixture.create_page().await;
    let project = fixture.create_project("seo_audit").await;
    let run = start_run(
        &fixture,
        "seo_audit",
        &project,
        json!({
            "crawl": {"document_id": page, "url": TARGET, "generate_video": true},
            "analyse": {"document_id": page, "url": TARGET, "rubric": "site", "include_llm": false},
            "script": {"brief": "A narrated summary of the SEO audit findings", "target_duration_ms": 3000},
            "slides": deck(),
            "narrate": {
                "text": "The SEO audit found pages to improve.",
                "voice": "af_heart",
                "speed": 1.0,
                "voice_acting": "warm, measured",
                "lexicon": []
            },
            "record": {
                "url": TARGET,
                "session": null,
                "duration_ms": 1000,
                "fps": 25,
                "width": 1280,
                "height": 720
            },
            "compile": {"shots": [{"id": "clip", "seconds": 1.5}], "name": "seo-audit.mp4", "width": 1280, "height": 720, "cadence": 30}
        }),
    )
    .await;
    let trace = drive_run(&fixture, run, "seo_audit").await;
    assert_trace(
        &trace,
        &[
            ("crawl", "analyse.site"),
            ("analyse", "analyse.assess"),
            ("script", "produce.script"),
            ("slides", "decks.render"),
            ("narrate", "produce.speech"),
            ("record", "media.record_browser"),
            ("compile", "media.compile_video"),
            ("report", "analyse.report"),
            ("store", "documents.compose"),
            ("deliver", "produce.deliver"),
        ],
        "seo_audit: generate_video variant",
    );
    assert_eq!(
        fixture.stub.chat_calls(),
        1,
        "only the script asked the model when include_llm is off"
    );

    // include_llm on, generate_video off -> the scan-only report; the model is unavailable, so
    // the assessment reports its degraded status instead of claiming a clean success.
    fixture.stub.llm_ok.store(false, Ordering::SeqCst);
    let page = fixture.create_page().await;
    let project = fixture.create_project("seo_audit").await;
    let run = start_run(
        &fixture,
        "seo_audit",
        &project,
        json!({
            "crawl": {"document_id": page, "url": TARGET, "generate_video": false},
            "analyse": {
                "document_id": page,
                "url": TARGET,
                "rubric": "site",
                "intent": INTENT,
                "include_llm": true
            }
        }),
    )
    .await;
    let trace = drive_run(&fixture, run, "seo_audit").await;
    assert_trace(
        &trace,
        &[
            ("crawl", "analyse.site"),
            ("analyse", "analyse.assess"),
            ("report", "analyse.report"),
            ("store", "documents.compose"),
        ],
        "seo_audit: scan-only variant",
    );
    let analyse = step_output(&fixture, run, "analyse", "analyse.assess").await;
    assert_eq!(
        analyse["degraded"],
        json!(true),
        "the AI-degraded run reports its degraded status: {analyse}"
    );
    assert!(
        analyse["degraded_reason"]
            .as_str()
            .is_some_and(|reason| !reason.is_empty()),
        "the degraded report names why: {analyse}"
    );
    assert!(
        analyse["findings"]
            .as_array()
            .is_some_and(|findings| !findings.is_empty()),
        "the deterministic findings survive the degraded leg: {analyse}"
    );
    assert_finding_document(&fixture, "SEO audit findings", TARGET).await;
}

// @verify=AUD.P1.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn toggle_off_variants_are_scan_only() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;

    // The narrated-video toggle off: no script, slides, narrate, record or compile row.
    let page = fixture.create_page().await;
    let project = fixture.create_project("seo_audit").await;
    let run = start_run(
        &fixture,
        "seo_audit",
        &project,
        json!({
            "crawl": {
                "document_id": page,
                "url": TARGET,
                "generate_video": true,
                "narrated": false
            },
            "analyse": {"document_id": page, "url": TARGET, "rubric": "site"}
        }),
    )
    .await;
    let trace = drive_run(&fixture, run, "seo_audit").await;
    assert_trace(
        &trace,
        &[
            ("crawl", "analyse.site"),
            ("analyse", "analyse.assess"),
            ("report", "analyse.report"),
            ("store", "documents.compose"),
        ],
        "seo_audit: narrated toggle off",
    );
    assert_finding_document(&fixture, "SEO audit findings", TARGET).await;
    assert_eq!(
        fixture.media_video_job_count().await,
        0,
        "no record or compile job for the toggle-off run"
    );

    // The sitemap-crawl toggle off: only the target URL is fetched.
    let before = fixture.stub.scrape_urls().len();
    let page = fixture.create_page().await;
    let project = fixture.create_project("seo_audit").await;
    let run = start_run(
        &fixture,
        "seo_audit",
        &project,
        json!({
            "crawl": {
                "document_id": page,
                "url": TARGET,
                "sitemap": SITEMAP,
                "sitemap_crawl": false,
                "competitor_urls": [COMPETITOR_ONE, COMPETITOR_TWO]
            },
            "analyse": {"document_id": page, "url": TARGET, "rubric": "site"}
        }),
    )
    .await;
    let trace = drive_run(&fixture, run, "seo_audit").await;
    assert_trace(
        &trace,
        &[
            ("crawl", "analyse.site"),
            ("analyse", "analyse.assess"),
            ("report", "analyse.report"),
            ("store", "documents.compose"),
        ],
        "seo_audit: sitemap crawl off",
    );
    let fetched = fixture.stub.scrape_urls();
    assert_eq!(
        fetched[before..].to_vec(),
        vec![TARGET.to_owned()],
        "crawl off fetches only the target URL: {fetched:?}"
    );
    assert_finding_document(&fixture, "SEO audit findings", TARGET).await;
}

// @verify=AUD.P2.1
// @verify=AUD.P2.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cro_audit_ai_intent_and_video_toggle() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;

    // AUD.P2.1: the full chain with AI analysis and the requested intent.
    let page = fixture.create_page().await;
    let project = fixture.create_project("cro_audit").await;
    let run = start_run(
        &fixture,
        "cro_audit",
        &project,
        json!({
            "crawl": {
                "document_id": page,
                "url": TARGET,
                "intent": INTENT,
                "generate_video": true
            },
            "analyse": {
                "document_id": page,
                "url": TARGET,
                "rubric": "content",
                "intent": INTENT,
                "include_llm": true
            },
            "script": {"brief": "A narrated summary of the CRO audit findings", "target_duration_ms": 3000},
            "slides": deck(),
            "narrate": {
                "text": "The CRO audit found conversion fixes.",
                "voice": "af_heart",
                "speed": 1.0,
                "voice_acting": "warm, measured",
                "lexicon": []
            },
            "record": {
                "url": TARGET,
                "session": null,
                "duration_ms": 1000,
                "fps": 25,
                "width": 1280,
                "height": 720
            },
            "compile": {"shots": [{"id": "clip", "seconds": 1.5}], "name": "cro-audit.mp4", "width": 1280, "height": 720, "cadence": 30}
        }),
    )
    .await;
    let trace = drive_run(&fixture, run, "cro_audit").await;
    assert_trace(
        &trace,
        &[
            ("crawl", "analyse.site"),
            ("analyse", "analyse.assess"),
            ("script", "produce.script"),
            ("slides", "decks.render"),
            ("narrate", "produce.speech"),
            ("record", "media.record_browser"),
            ("compile", "media.compile_video"),
            ("report", "analyse.report"),
            ("store", "documents.compose"),
            ("deliver", "produce.deliver"),
        ],
        "cro_audit: full chain",
    );
    let analyse = step_output(&fixture, run, "analyse", "analyse.assess").await;
    assert_eq!(
        analyse["intent"],
        json!(INTENT),
        "the assessment carries the intent: {analyse}"
    );
    let meta = assert_finding_document(&fixture, "CRO audit findings", TARGET).await;
    let findings = meta["findings"].as_array().expect("CRO findings");
    assert!(
        findings.iter().any(|finding| {
            finding["check_id"] == json!("llm-clarity")
                && finding["source_tool"] == json!("llm_assessor")
        }),
        "the CRO findings carry the AI analysis: {meta}"
    );
    assert_every_finding_names_intent(findings, INTENT);
    assert_video_delivery(&fixture, "CRO audit delivery", "CRO audit findings").await;

    // AUD.P2.2: the narrated-video toggle off yields slides and the report only, no record or
    // compile row.
    let video_jobs_before = fixture.media_video_job_count().await;
    let page = fixture.create_page().await;
    let project = fixture.create_project("cro_audit").await;
    let run = start_run(
        &fixture,
        "cro_audit",
        &project,
        json!({
            "crawl": {
                "document_id": page,
                "url": TARGET,
                "generate_video": true,
                "narrated": false
            },
            "analyse": {"document_id": page, "url": TARGET, "rubric": "content"},
            "slides": deck()
        }),
    )
    .await;
    let trace = drive_run(&fixture, run, "cro_audit").await;
    assert_trace(
        &trace,
        &[
            ("crawl", "analyse.site"),
            ("analyse", "analyse.assess"),
            ("slides", "decks.render"),
            ("report", "analyse.report"),
            ("store", "documents.compose"),
        ],
        "cro_audit: narrated toggle off",
    );
    assert_finding_document(&fixture, "CRO audit findings", TARGET).await;
    assert_eq!(
        fixture.media_video_job_count().await,
        video_jobs_before,
        "no record or compile row is invoked when the narrated toggle is off"
    );
}

// @verify=AUD.P5.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn website_review_opt_ins() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let auth_secret = json!({
        "login_url": format!("{}/login", fixture.stub.base),
        "username": "alice@example.test",
        "password": AUTH_PASSWORD,
    })
    .to_string();
    fixture
        .seal("site-login-auth", auth_secret.as_bytes())
        .await;
    let page = fixture.create_page().await;

    // 1. critique only: the critique findings document is produced, nothing else.
    let mut phases = website_review_phases(&page);
    phases["capture"]["critique"] = json!(true);
    phases["critique"] = json!({
        "document_id": page,
        "url": TARGET,
        "rubric": "app",
        "brand": null,
        "claims": [],
        "intent": "site critique",
        "include_llm": false,
        "auth_info": {"secret": "site-login-auth"}
    });
    let project = fixture.create_project("website_review").await;
    let run = start_run(&fixture, "website_review", &project, phases).await;
    let trace = drive_run(&fixture, run, "website_review").await;
    assert_trace(
        &trace,
        &[
            ("capture", "analyse.site"),
            ("analyse", "analyse.assess"),
            ("slide_plan", "analyse.assess"),
            ("slides", "decks.render"),
            ("report", "analyse.report"),
            ("store", "documents.compose"),
            ("critique", "analyse.assess"),
            ("critique_store", "documents.compose"),
            ("growth_bundle", "documents.compose"),
        ],
        "website_review: critique opt-in",
    );
    store_document(&fixture, "Site assessment findings", TARGET).await;
    let critique_meta =
        assert_finding_document(&fixture, "Website critique findings", TARGET).await;
    let critique_findings = critique_meta["findings"]
        .as_array()
        .expect("critique findings");
    assert_every_finding_names_intent(critique_findings, "site critique");
    assert!(
        !critique_meta.to_string().contains(AUTH_PASSWORD),
        "the sealed credential never reaches the stored critique findings"
    );
    assert_eq!(fixture.document_count("Website redesign document").await, 0);
    assert_eq!(fixture.media_video_job_count().await, 0);
    assert_eq!(fixture.document_count("Site review delivery").await, 0);

    // 2. redesign only: the redesign document is produced, no critique or video row.
    let mut phases = website_review_phases(&page);
    phases["capture"]["redesign"] = json!(true);
    phases["redesign"] = json!({
        "document_id": page,
        "brief": "Simplify the hero and the signup form",
        "constraints": []
    });
    let project = fixture.create_project("website_review").await;
    let run = start_run(&fixture, "website_review", &project, phases).await;
    let trace = drive_run(&fixture, run, "website_review").await;
    assert_trace(
        &trace,
        &[
            ("capture", "analyse.site"),
            ("analyse", "analyse.assess"),
            ("slide_plan", "analyse.assess"),
            ("slides", "decks.render"),
            ("report", "analyse.report"),
            ("store", "documents.compose"),
            ("redesign", "produce.redesign"),
            ("redesign_store", "documents.compose"),
            ("growth_bundle", "documents.compose"),
        ],
        "website_review: redesign opt-in",
    );
    let (_, redesign_body, redesign_meta) = fixture
        .latest_document_row("Website redesign document")
        .await;
    assert!(
        redesign_body.contains(TARGET),
        "the redesign document cites its capture evidence: {redesign_body}"
    );
    assert_eq!(
        redesign_meta["title"],
        json!("A simpler captured site"),
        "{redesign_meta}"
    );
    assert!(
        redesign_meta["changes"]
            .as_array()
            .is_some_and(|changes| !changes.is_empty()),
        "the redesign carries its changes: {redesign_meta}"
    );
    assert_eq!(fixture.document_count("Website critique findings").await, 1);
    assert_eq!(fixture.media_video_job_count().await, 0);

    // 3. video only: the narrated video chain and its delivery manifest are produced.
    let mut phases = website_review_phases(&page);
    phases["capture"]["video"] = json!(true);
    phases["script"] = json!({
        "brief": "A narrated walkthrough of the captured site",
        "target_duration_ms": 3000
    });
    phases["narrate"] = json!({"text": "This is the site walkthrough."});
    phases["record"] = json!({
        "url": TARGET,
        "session": null,
        "duration_ms": 1000,
        "fps": 25,
        "width": 1280,
        "height": 720
    });
    phases["compile"] = json!({"shots": [{"id": "clip", "seconds": 1.5}], "name": "site-review.mp4", "width": 1280, "height": 720, "cadence": 30});
    let project = fixture.create_project("website_review").await;
    let run = start_run(&fixture, "website_review", &project, phases).await;
    let trace = drive_run(&fixture, run, "website_review").await;
    assert_trace(
        &trace,
        &[
            ("capture", "analyse.site"),
            ("analyse", "analyse.assess"),
            ("slide_plan", "analyse.assess"),
            ("slides", "decks.render"),
            ("report", "analyse.report"),
            ("store", "documents.compose"),
            ("script", "produce.script"),
            ("narrate", "produce.speech"),
            ("record", "media.record_browser"),
            ("compile", "media.compile_video"),
            ("growth_bundle", "documents.compose"),
            ("deliver", "produce.deliver"),
        ],
        "website_review: video opt-in",
    );
    store_document(&fixture, "Site assessment findings", TARGET).await;
    let (_, manifest_body, _) = fixture.latest_document_row("Site review delivery").await;
    assert!(
        manifest_body.contains(TARGET),
        "the delivery manifest cites the capture evidence: {manifest_body}"
    );
    assert_video_delivery(&fixture, "Site review delivery", "Site assessment findings").await;
    assert_eq!(fixture.document_count("Website critique findings").await, 1);
    assert_eq!(fixture.document_count("Website redesign document").await, 1);
    assert!(
        fixture.stub.login_calls() >= 1,
        "the critique authenticated"
    );
}

// Supporting run check for the scorecard and growth wiring (AUD.P3.1 / AUD.P4.1 prove the report
// artefacts in audit_report_artefacts.rs).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn marketing_scorecard_and_growth_bundle_run_and_store() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;

    // marketing_scorecard: gather -> score -> report -> pdf -> store; no narrated video.
    let page = fixture.create_page().await;
    let project = fixture.create_project("marketing_scorecard").await;
    let run = start_run(
        &fixture,
        "marketing_scorecard",
        &project,
        json!({
            "gather": {
                "document_id": page,
                "brand": {"palette": ["#0b5fff"], "typography": ["Inter"]}
            },
            "score": {"document_ids": [page]}
        }),
    )
    .await;
    let trace = drive_run(&fixture, run, "marketing_scorecard").await;
    assert_trace(
        &trace,
        &[
            ("gather", "analyse.brand"),
            ("score", "analyse.content"),
            ("report", "analyse.report"),
            ("pdf", "media.render_html"),
            ("store", "documents.compose"),
        ],
        "marketing_scorecard",
    );
    let (_, body, meta) = fixture
        .latest_document_row("Marketing scorecard findings")
        .await;
    assert!(!body.trim().is_empty(), "the scorecard document has a body");
    let findings = meta["findings"].as_array().expect("scorecard findings");
    assert!(!findings.is_empty(), "scorecard findings: {meta}");
    let present: BTreeSet<String> = findings
        .iter()
        .map(|finding| {
            finding["category"]
                .as_str()
                .expect("a finding category")
                .to_owned()
        })
        .collect();
    let buckets: BTreeSet<String> = meta["scorecard"]["buckets"]
        .as_object()
        .expect("scorecard buckets")
        .keys()
        .cloned()
        .collect();
    assert_eq!(buckets, present, "one bucket per present category: {meta}");
    assert!(
        buckets.contains("brand"),
        "the brand bucket is present: {buckets:?}"
    );
    let html = meta["html"].as_str().expect("the report rendered HTML");
    assert!(html.starts_with("<!DOCTYPE html>"), "{html}");
    assert_eq!(
        fixture.media_video_job_count().await,
        0,
        "the marketing scorecard narrates no video"
    );

    // growth_bundle: crawl -> analyse -> score -> report (typed snippets) -> store.
    let page = fixture.create_page().await;
    let project = fixture.create_project("growth_bundle").await;
    let run = start_run(
        &fixture,
        "growth_bundle",
        &project,
        json!({
            "crawl": {"document_id": page, "url": TARGET},
            "analyse": {"document_id": page, "url": TARGET, "rubric": "site"},
            "score": {"document_ids": [page]},
            "growth_bundle": {
                "title": "Growth snippets",
                "body": "# Growth bundle\n\nThe snippet pack.",
                "analysis_title": "Analysis",
                "analysis_body": "# Analysis\n\nThe site scores well.",
                "brief": "a growth bundle brief",
                "target_duration_ms": 3000
            }
        }),
    )
    .await;
    let trace = drive_run(&fixture, run, "growth_bundle").await;
    assert_trace(
        &trace,
        &[
            ("crawl", "analyse.site"),
            ("analyse", "analyse.assess"),
            ("score", "analyse.content"),
            ("report", "analyse.report"),
            ("store", "documents.compose"),
            ("growth_bundle", "documents.compose"),
        ],
        "growth_bundle",
    );
    let meta = assert_finding_document(&fixture, "Growth bundle findings", TARGET).await;
    let snippets = meta["snippets"]
        .as_array()
        .unwrap_or_else(|| panic!("the stored bundle carries snippets: {meta}"));
    assert!(!snippets.is_empty(), "the growth bundle has typed snippets");
    for snippet in snippets {
        let kind = snippet["kind"]
            .as_str()
            .unwrap_or_else(|| panic!("every snippet is typed: {snippet}"));
        assert!(
            matches!(kind, "finding" | "recommendation" | "scorecard_bucket"),
            "a known snippet kind: {snippet}"
        );
        assert!(
            snippet["source_row"]
                .as_str()
                .is_some_and(|row| !row.is_empty()),
            "every snippet cites its source row: {snippet}"
        );
    }
}

// @verify=AUD.P7.1
#[test]
fn every_audit_blueprint_resolves_and_stores_its_report() {
    let registered = conveyor_actions::registry().names();
    let loaded = conveyor_produce::manifest::load_all(&registered)
        .expect("every committed blueprint loads against the live registry");
    assert!(
        loaded.unresolved.is_empty(),
        "every committed phase resolves at this build: {:?}",
        loaded.unresolved
    );

    let catalogue_path = format!("{}/../../seed/catalogue.json", env!("CARGO_MANIFEST_DIR"));
    let raw = std::fs::read_to_string(&catalogue_path)
        .unwrap_or_else(|error| panic!("read {catalogue_path}: {error}"));
    let catalogue: Value = serde_json::from_str(&raw)
        .unwrap_or_else(|error| panic!("parse {catalogue_path}: {error}"));
    let entries = catalogue["entries"]
        .as_array()
        .expect("seed/catalogue.json has an entries array");

    for key in AUDIT_BLUEPRINTS {
        let blueprint = loaded
            .blueprints
            .iter()
            .find(|blueprint| blueprint.key == key)
            .unwrap_or_else(|| panic!("the {key} blueprint is committed"));
        let phases: Vec<&str> = blueprint
            .phases
            .iter()
            .map(|phase| phase.id.as_str())
            .collect();

        // The catalogue's project_type row lists the same ordered phases.
        let row = entries
            .iter()
            .find(|entry| entry["kind"] == "project_type" && entry["code"] == key)
            .unwrap_or_else(|| panic!("{key}: no project_type catalogue row"));
        let catalogue_phases: Vec<&str> = row["meta"]["phases"]
            .as_array()
            .unwrap_or_else(|| panic!("{key}: meta.phases is not an array"))
            .iter()
            .map(|phase| phase.as_str().expect("a phase string"))
            .collect();
        assert_eq!(
            phases, catalogue_phases,
            "{key}: catalogue meta.phases equals the blueprint's ordered phase ids"
        );

        // Every declared action is registered.
        for phase in &blueprint.phases {
            assert!(
                registered.contains(&phase.action.as_str()),
                "{key}: phase `{}` names `{}`, which the registry does not serve",
                phase.id,
                phase.action
            );
        }

        // Every audit blueprint carries its store phase (documents.compose).
        let store = blueprint
            .phases
            .iter()
            .find(|phase| phase.id == "store")
            .unwrap_or_else(|| panic!("{key}: the blueprint carries its store phase"));
        assert_eq!(
            store.action, "documents.compose",
            "{key}: the store phase composes the findings document"
        );
    }

    // The two audit blueprints proven elsewhere are cited, not re-proven:
    // `website_review` by `analysis_scan_run.rs::a_scan_assess_report_run_stores_its_findings`
    // (ANA.P3.1) and `audit_video` by
    // `analysis_scan_run.rs::the_audit_video_blueprint_runs_on_tenant_evidence` (ANA.P4.1).
    for key in ["website_review", "audit_video"] {
        assert!(
            loaded
                .blueprints
                .iter()
                .any(|blueprint| blueprint.key == key),
            "{key} is committed"
        );
    }
}
