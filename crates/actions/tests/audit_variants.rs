//! #2119 — the analysis-layer variants over `analyse.site` and `analyse.assess`.
//!
//! Proves the optional crawl, intent, model and sealed-auth capabilities are real behaviour:
//! sitemap expansion fetches only the allowed hosts; crawl-off fetches only the target; each
//! competitor is named separately; intent reaches the report and every finding; `include_llm`
//! makes no model call when off, calls the model when on, and degrades to a successful report
//! when the model fails; sealed auth authenticates before the read and its plaintext never
//! appears in the response, findings or report.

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

/// One test at a time: the destination base URLs are process-global.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const WEBSCRAPER_URL: &str = "CONVEYOR_EXTERNAL_WEBSCRAPER_URL";

const TARGET: &str = "https://example.test/";
const SITEMAP: &str = "https://sitemap.example.test/sitemap.xml";
const COMPETITOR_ONE: &str = "https://competitor-one.test/";
const COMPETITOR_TWO: &str = "https://competitor-two.test/";
const INTENT: &str = "emergency plumber leads";

const AUTH_PASSWORD: &str = "SECRET-AUTH-PASSWORD-7c3e";
const AUTH_TOKEN: &str = "SECRET-BEARER-TOKEN-9d2a";
const AUTH_COOKIE_HEADER: &str = "SECRET-CONFIG-COOKIE-4b81";
const LOGIN_COOKIE: &str = "SESSIONCOOKIE-99f3";

/// The sitemap the stub answers for a `sitemap.xml` fetch: two in-scope pages and one foreign
/// host that must never be fetched.
const SITEMAP_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
  <url><loc>https://example.test/page-a</loc></url>
  <url><loc>https://sitemap.example.test/page-b</loc></url>
  <url><loc>https://outside.test/leak</loc></url>
</urlset>"#;

#[derive(Clone, Debug)]
struct Recorded {
    method: String,
    path: String,
    headers: Vec<(String, String)>,
    body: String,
}

#[derive(Clone)]
struct StubState {
    requests: Arc<Mutex<Vec<Recorded>>>,
    llm_ok: Arc<AtomicBool>,
}

fn page_html(url: &str) -> String {
    format!(
        "<html><head><title>{url}</title></head>\
         <body><p>Thin page at {url}</p><img src=\"logo.png\"></body></html>"
    )
}

async fn answer(
    axum::extract::State(state): axum::extract::State<StubState>,
    method: axum::http::Method,
    uri: axum::http::Uri,
    headers: axum::http::HeaderMap,
    body: axum::body::Bytes,
) -> axum::response::Response {
    let body_text = String::from_utf8_lossy(&body).into_owned();
    let recorded = Recorded {
        method: method.to_string(),
        path: uri.path().to_owned(),
        headers: headers
            .iter()
            .map(|(name, value)| {
                (
                    name.as_str().to_owned(),
                    value.to_str().unwrap_or_default().to_owned(),
                )
            })
            .collect(),
        body: body_text.clone(),
    };
    state
        .requests
        .lock()
        .expect("the stub request log")
        .push(recorded);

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
            if !state.llm_ok.load(Ordering::SeqCst) {
                return (
                    axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                    "the model is unavailable",
                )
                    .into_response();
            }
            let content = json!({
                "findings": [{
                    "check_id": "llm-clarity",
                    "severity": "medium",
                    "title": "LLM clarity finding",
                    "description": "The page does not say what it offers.",
                    "recommendation": "State the offer in the hero."
                }]
            })
            .to_string();
            axum::Json(json!({
                "choices": [{
                    "finish_reason": "stop",
                    "message": {"role": "assistant", "content": content}
                }]
            }))
            .into_response()
        }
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

    fn login_requests(&self) -> Vec<Recorded> {
        self.requests()
            .into_iter()
            .filter(|request| request.path == "/login")
            .collect()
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
        support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &stub.base, None)
            .await;
        // WP-M6 (D3): blueprints/audits invoke decks.render, which enforces the approval-policy
        // gate; this fixture admits it through an earned waiver (gate suite: deck_policy.rs).
        support::allow_action(&pg, seeded.tenant, "decks.render").await;
        support::allow_action(&pg, seeded.tenant, "produce.deck").await;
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

    async fn create_document(&self, bytes: &[u8]) -> String {
        let (status, body) = self
            .invoke(
                "documents.create",
                json!({
                    "title": "Variant fixture page",
                    "content_type": "text/plain",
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

    async fn seal_secret(&self, name: &str, value: &Value) {
        let bytes = serde_json::to_vec(value).expect("the auth document is JSON");
        let mut tx = begin_scoped(&self.pg.runtime, self.seeded.tenant)
            .await
            .expect("scoped tx");
        create_secret_tx(&mut tx, self.seeded.tenant, name, &bytes, "tenant")
            .await
            .expect("seal the auth secret");
        tx.commit().await.expect("commit the sealed secret");
    }
}

fn assert_every_finding_names_intent(output: &Value, intent: &str) {
    let findings = output["findings"]
        .as_array()
        .expect("the report carries findings");
    assert!(!findings.is_empty(), "expected findings: {output}");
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

// @verify=AUD.P1.2
// @verify=AUD.P1.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sitemap_crawl_fetches_only_allowed_hosts_and_names_every_competitor() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let document = fixture
        .create_document(
            b"<html><head><title>Stored page</title></head><body><h1>Stored</h1></body></html>",
        )
        .await;

    let (status, body) = fixture
        .invoke(
            "analyse.site",
            json!({
                "document_id": document,
                "url": TARGET,
                "sitemap": SITEMAP,
                "sitemap_crawl": true,
                "competitor_urls": [COMPETITOR_ONE, COMPETITOR_TWO],
                "intent": INTENT,
            }),
        )
        .await;
    assert_eq!(status, 200, "analyse.site crawl: {body}");
    let output = &body["output"];
    assert_eq!(output["url"], TARGET, "{body}");
    assert_eq!(output["intent"], INTENT, "{body}");

    // Every page the sitemap lists within the allowed hosts, the target and each competitor
    // was fetched — and no host outside the named set was ever requested.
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
    assert_eq!(fetched, expected, "exact fetch set");
    assert!(
        fixture
            .stub
            .scrape_urls()
            .iter()
            .all(|url| !url.contains("outside.test")),
        "a foreign host from the sitemap must never be fetched"
    );

    // Each sitemap page was assessed: findings carry its URL as their evidence source.
    let findings = output["findings"].as_array().expect("findings");
    for page in [
        "https://example.test/page-a",
        "https://sitemap.example.test/page-b",
    ] {
        assert!(
            findings.iter().any(|finding| finding["url"] == page),
            "no finding for sitemap page {page}: {body}"
        );
    }
    assert!(
        findings.iter().all(|finding| !finding["url"]
            .as_str()
            .unwrap_or_default()
            .contains("outside.test")),
        "no finding may come from an out-of-scope host: {body}"
    );

    // Each competitor is named separately: one distinct finding per competitor host/url.
    let summaries: Vec<&Value> = findings
        .iter()
        .filter(|finding| {
            finding.get("check_id").and_then(Value::as_str) == Some("seo-competitor-page")
        })
        .collect();
    assert_eq!(
        summaries.len(),
        2,
        "one competitor summary per competitor: {body}"
    );
    let one = summaries
        .iter()
        .find(|finding| finding.get("url").and_then(Value::as_str) == Some(COMPETITOR_ONE))
        .expect("competitor one finding");
    assert!(
        one.get("title")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .contains("competitor-one.test"),
        "competitor one is named by host: {one}"
    );
    let two = summaries
        .iter()
        .find(|finding| finding.get("url").and_then(Value::as_str) == Some(COMPETITOR_TWO))
        .expect("competitor two finding");
    assert!(
        two.get("title")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .contains("competitor-two.test"),
        "competitor two is named by host: {two}"
    );

    assert_every_finding_names_intent(output, INTENT);
}

// @verify=AUD.P1.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sitemap_crawl_off_fetches_only_the_target_url() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let document = fixture
        .create_document(b"<html><body><p>Stored page</p></body></html>")
        .await;

    let (status, body) = fixture
        .invoke(
            "analyse.site",
            json!({
                "document_id": document,
                "url": TARGET,
                "sitemap": SITEMAP,
                "sitemap_crawl": false,
                "competitor_urls": [COMPETITOR_ONE, COMPETITOR_TWO],
                "intent": INTENT,
            }),
        )
        .await;
    assert_eq!(status, 200, "analyse.site crawl off: {body}");
    assert_eq!(
        fixture.stub.scrape_urls(),
        vec![TARGET.to_owned()],
        "crawl off fetches the target and nothing else"
    );
    assert!(
        fixture.stub.login_requests().is_empty(),
        "no login is performed for a site crawl"
    );
    assert_eq!(body["output"]["intent"], INTENT, "{body}");
    assert_every_finding_names_intent(&body["output"], INTENT);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn analyse_site_without_new_inputs_keeps_the_stored_read() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let document = fixture
        .create_document(b"<html><body><p>No title or heading here.</p></body></html>")
        .await;

    let (status, body) = fixture
        .invoke(
            "analyse.site",
            json!({"document_id": document, "url": TARGET}),
        )
        .await;
    assert_eq!(status, 200, "analyse.site stored: {body}");
    assert!(
        fixture.stub.requests().is_empty(),
        "no new input means no live fetch: {:?}",
        fixture.stub.requests()
    );
    assert!(body["output"].get("intent").is_none(), "{body}");
    assert!(body["output"].get("degraded").is_none(), "{body}");
    assert!(body["output"].get("degraded_reason").is_none(), "{body}");
    let findings = body["output"]["findings"].as_array().expect("findings");
    assert!(!findings.is_empty());
    assert!(
        findings.iter().all(|finding| finding["url"] == TARGET),
        "{body}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn assess_include_llm_off_makes_no_model_call() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let document = fixture
        .create_document(b"<html><body><p>No title here.</p></body></html>")
        .await;

    let (status, body) = fixture
        .invoke(
            "analyse.assess",
            json!({
                "document_id": document,
                "url": TARGET,
                "rubric": "content",
                "include_llm": false,
            }),
        )
        .await;
    assert_eq!(status, 200, "analyse.assess: {body}");
    assert_eq!(
        fixture.stub.chat_calls(),
        0,
        "include_llm off makes no model call"
    );
    assert!(
        fixture.stub.requests().is_empty(),
        "no fetch or model call was made: {:?}",
        fixture.stub.requests()
    );
    assert!(body["output"].get("degraded").is_none(), "{body}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn assess_include_llm_on_calls_the_model_and_reports_its_findings() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let document = fixture
        .create_document(b"<html><body><p>No title here.</p></body></html>")
        .await;

    let (status, body) = fixture
        .invoke(
            "analyse.assess",
            json!({
                "document_id": document,
                "url": TARGET,
                "rubric": "content",
                "intent": "cro audit",
                "include_llm": true,
            }),
        )
        .await;
    assert_eq!(status, 200, "analyse.assess with llm: {body}");
    assert_eq!(fixture.stub.chat_calls(), 1, "one model call");
    assert!(body["output"].get("degraded").is_none(), "{body}");
    assert_eq!(body["output"]["intent"], "cro audit", "{body}");
    let findings = body["output"]["findings"].as_array().expect("findings");
    let llm = findings
        .iter()
        .find(|finding| finding["check_id"] == "llm-clarity")
        .unwrap_or_else(|| panic!("the model's finding is in the report: {body}"));
    assert_eq!(llm["source_tool"], "llm_assessor", "{llm}");
    assert_eq!(llm["severity"], "medium", "{llm}");
    assert_eq!(llm["url"], TARGET, "{llm}");
    assert!(
        llm["evidence"]
            .as_str()
            .unwrap_or_default()
            .contains("cro audit"),
        "the model finding names the intent: {llm}"
    );
    let chat = fixture
        .stub
        .requests()
        .into_iter()
        .find(|request| request.path == "/api/chat/completions")
        .expect("the recorded chat request");
    assert!(
        chat.body.contains("cro audit"),
        "the model prompt names the intent: {}",
        chat.body
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn assess_include_llm_failure_is_a_degraded_success() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    fixture.stub.llm_ok.store(false, Ordering::SeqCst);
    let document = fixture
        .create_document(b"<html><body><p>No title here.</p></body></html>")
        .await;

    let (status, body) = fixture
        .invoke(
            "analyse.assess",
            json!({
                "document_id": document,
                "url": TARGET,
                "rubric": "content",
                "include_llm": true,
            }),
        )
        .await;
    assert_eq!(
        status, 200,
        "a failed model call is still a successful report: {body}"
    );
    assert_eq!(fixture.stub.chat_calls(), 1, "the model was attempted");
    assert_eq!(body["output"]["degraded"], json!(true), "{body}");
    let reason = body["output"]["degraded_reason"]
        .as_str()
        .unwrap_or_default();
    assert!(!reason.is_empty(), "a degraded report names why: {body}");
    assert!(
        body["output"]["findings"]
            .as_array()
            .is_some_and(|findings| !findings.is_empty()),
        "the deterministic findings survive the degraded model leg: {body}"
    );
}

// @verify=AUD.P5.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn auth_login_authenticates_before_the_read_without_leaking() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let document = fixture
        .create_document(b"<html><body><p>Logged-out wall.</p></body></html>")
        .await;
    fixture
        .seal_secret(
            "site-login-auth",
            &json!({
                "login_url": format!("{}/login", fixture.stub.base),
                "username": "alice@example.test",
                "password": AUTH_PASSWORD,
            }),
        )
        .await;

    let page_url = "https://app.example.test/dashboard";
    let (status, body) = fixture
        .invoke(
            "analyse.assess",
            json!({
                "document_id": document,
                "url": page_url,
                "rubric": "app",
                "intent": "app critique",
                "auth_info": {"secret": "site-login-auth"},
            }),
        )
        .await;
    assert_eq!(status, 200, "authenticated critique: {body}");

    // The login was performed BEFORE the page read, and the page read carried the session cookie
    // the login answered with.
    let requests = fixture.stub.requests();
    let login_index = requests
        .iter()
        .position(|request| request.path == "/login")
        .unwrap_or_else(|| panic!("the login endpoint was called: {requests:?}"));
    let scrape_index = requests
        .iter()
        .position(|request| request.path == "/api/scrape/url")
        .unwrap_or_else(|| panic!("the page read was called: {requests:?}"));
    assert!(
        login_index < scrape_index,
        "the login must precede the page read: {requests:?}"
    );
    assert_eq!(requests[login_index].method, "POST");
    assert_eq!(requests[scrape_index].method, "POST");
    assert!(
        requests[login_index].body.contains(AUTH_PASSWORD),
        "the stub receives the login credential: {}",
        requests[login_index].body
    );
    let scrape_body: Value =
        serde_json::from_str(&requests[scrape_index].body).expect("the scrape request body");
    assert_eq!(scrape_body["url"], page_url, "{scrape_body}");
    assert_eq!(
        scrape_body["cookies"]["sid"], LOGIN_COOKIE,
        "the page read carries the session cookie: {scrape_body}"
    );

    // The plaintext never appears in the response, the findings or the report.
    let response_text = body.to_string();
    assert!(
        !response_text.contains(AUTH_PASSWORD),
        "the password leaked into the response: {response_text}"
    );
    assert!(
        !response_text.contains(LOGIN_COOKIE),
        "the session cookie leaked into the response: {response_text}"
    );
    assert_eq!(body["output"]["url"], page_url, "{body}");
    assert_eq!(body["output"]["intent"], "app critique", "{body}");
    assert_every_finding_names_intent(&body["output"], "app critique");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn auth_token_and_cookie_reach_the_webscraper_without_leaking() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let document = fixture
        .create_document(b"<html><body><p>Stored page.</p></body></html>")
        .await;

    // A bearer token and a cookie header in one sealed auth document.
    fixture
        .seal_secret(
            "site-token-auth",
            &json!({"token": AUTH_TOKEN, "cookie": format!("cfg={AUTH_COOKIE_HEADER}")}),
        )
        .await;
    let page_url = "https://app.example.test/private";
    let (status, body) = fixture
        .invoke(
            "analyse.assess",
            json!({
                "document_id": document,
                "url": page_url,
                "rubric": "content",
                "auth_info": {"secret": "site-token-auth"},
            }),
        )
        .await;
    assert_eq!(status, 200, "token-authenticated read: {body}");
    let requests = fixture.stub.requests();
    assert_eq!(requests.len(), 1, "one scrape, no login: {requests:?}");
    assert_eq!(requests[0].path, "/api/scrape/url");
    assert_eq!(requests[0].method, "POST");
    assert!(
        requests[0]
            .headers
            .iter()
            .any(|(name, value)| name == "content-type" && value.contains("application/json")),
        "the scrape request is JSON: {:?}",
        requests[0].headers
    );
    assert!(
        fixture.stub.login_requests().is_empty(),
        "no login_url means no login call"
    );
    let scrape_body: Value =
        serde_json::from_str(&requests[0].body).expect("the scrape request body");
    assert_eq!(
        scrape_body["headers"]["Authorization"],
        format!("Bearer {AUTH_TOKEN}"),
        "{scrape_body}"
    );
    assert_eq!(
        scrape_body["cookies"]["cfg"], AUTH_COOKIE_HEADER,
        "{scrape_body}"
    );
    let response_text = body.to_string();
    assert!(
        !response_text.contains(AUTH_TOKEN),
        "the token leaked into the response: {response_text}"
    );
    assert!(
        !response_text.contains(AUTH_COOKIE_HEADER),
        "the cookie leaked into the response: {response_text}"
    );

    // A cookie-only auth document is sent as the cookies map with no Authorization header.
    fixture
        .seal_secret(
            "site-cookie-auth",
            &json!({"cookie": format!("session={AUTH_COOKIE_HEADER}")}),
        )
        .await;
    let (status, body) = fixture
        .invoke(
            "analyse.assess",
            json!({
                "document_id": document,
                "url": "https://app.example.test/private",
                "rubric": "content",
                "auth_info": {"secret": "site-cookie-auth"},
            }),
        )
        .await;
    assert_eq!(status, 200, "cookie-authenticated read: {body}");
    let last = fixture
        .stub
        .requests()
        .into_iter()
        .rev()
        .find(|request| request.path == "/api/scrape/url")
        .expect("the cookie scrape request");
    let scrape_body: Value = serde_json::from_str(&last.body).expect("the scrape request body");
    assert_eq!(
        scrape_body["cookies"]["session"], AUTH_COOKIE_HEADER,
        "{scrape_body}"
    );
    assert!(
        scrape_body
            .get("headers")
            .and_then(|headers| headers.get("Authorization"))
            .is_none(),
        "no bearer was invented for a cookie-only credential: {scrape_body}"
    );
    assert!(
        !body.to_string().contains(AUTH_COOKIE_HEADER),
        "the cookie leaked into the response: {body}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_missing_auth_secret_is_a_typed_refusal() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let document = fixture
        .create_document(b"<html><body><p>Stored page.</p></body></html>")
        .await;

    let (status, body) = fixture
        .invoke(
            "analyse.assess",
            json!({
                "document_id": document,
                "url": "https://app.example.test/private",
                "rubric": "content",
                "auth_info": {"secret": "does-not-exist"},
            }),
        )
        .await;
    assert_eq!(
        status, 404,
        "an unknown auth secret is a typed not-found: {body}"
    );
    assert!(
        fixture.stub.requests().is_empty(),
        "a refused read fetches nothing: {:?}",
        fixture.stub.requests()
    );
}

// @verify=AUD.P1.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_intent_selector_reaches_the_scan() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    conveyor_store::seed::catalogue(&fixture.pg.owner)
        .await
        .expect("the catalogue seed");
    conveyor_store::seed::seed_catalogue(&fixture.pg.owner, Some("dev-a"))
        .await
        .expect("the tenant catalogue import");
    let document = fixture
        .create_document(b"<html><body><p>No title or heading here.</p></body></html>")
        .await;
    let (status, created) = fixture
        .invoke(
            "projects.create",
            json!({
                "title": format!("Intent proof {}", Uuid::now_v7().simple()),
                "project_type_code": "seo_audit",
            }),
        )
        .await;
    assert_eq!(status, 201, "projects.create: {created}");
    let project = created["output"]["id"]
        .as_str()
        .expect("the project id")
        .to_owned();

    // A seo_audit brief naming an intent; generate_video is absent, so the scan and report run.
    let (status, body) = fixture
        .running
        .invoke(
            "produce.run",
            "dev:alice",
            json!({
                "blueprint": "seo_audit",
                "project_id": project,
                "phases": {
                    "crawl": {"document_id": document, "url": TARGET, "intent": INTENT},
                    "analyse": {
                        "document_id": document,
                        "url": TARGET,
                        "rubric": "site",
                        "intent": INTENT
                    }
                }
            }),
            None,
            None,
            None,
        )
        .await;
    assert!(
        status == 200 || status == 201,
        "produce.run seo_audit: {body}"
    );
    let run_id =
        Uuid::parse_str(body["output"]["id"].as_str().expect("the run id")).expect("run uuid");

    // Tick the scan phase (the first selected node) and read its resolved input and output.
    conveyor_actions::workflow::node::execute_node(
        &fixture.pg.runtime,
        fixture.seeded.tenant,
        "dev",
        run_id,
    )
    .await
    .unwrap_or_else(|failure| panic!("crawl tick: {}", failure.message));
    let (input, output): (Value, Value) = sqlx::query_as(
        "SELECT input, output FROM run_step
          WHERE run_id = $1 AND node_id = 'crawl' AND action = 'analyse.site'
          ORDER BY position, attempt
          LIMIT 1",
    )
    .bind(run_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("the crawl step row");
    assert_eq!(
        input["intent"],
        json!(INTENT),
        "the scan-phase params carry the intent: {input}"
    );
    assert_eq!(
        output["intent"],
        json!(INTENT),
        "the scan report carries the intent: {output}"
    );
    assert_every_finding_names_intent(&output, INTENT);

    // Finish the run (analyse, report, store and the settling tick) so no live run remains.
    for _ in 0..6 {
        conveyor_actions::workflow::node::execute_node(
            &fixture.pg.runtime,
            fixture.seeded.tenant,
            "dev",
            run_id,
        )
        .await
        .unwrap_or_else(|failure| panic!("settling tick: {}", failure.message));
        let status: String = sqlx::query_scalar("SELECT status FROM run WHERE id = $1")
            .bind(run_id)
            .fetch_one(&fixture.pg.super_pool)
            .await
            .expect("the run status");
        if status == "succeeded" || status == "failed" {
            break;
        }
    }
}
