//! #2743 (F5) — `analyse.design_tokens`: CSS design tokens with provenance, the mapped theme
//! profile stored as a deterministic `design-theme` document, same-origin entry-URL stylesheet
//! reading through the existing webscraper fetch path, and typed field refusals.
//!
//! Each acceptance scenario of issue #2743 is one test below, carrying its literal `@verify` tag.

#[path = "support/mod.rs"]
mod support;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use base64::Engine as _;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// One test at a time: the webscraper base URL is process-global.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const WEBSCRAPER_URL: &str = "CONVEYOR_EXTERNAL_WEBSCRAPER_URL";

#[derive(Clone)]
struct StubState {
    pages: Arc<Mutex<BTreeMap<String, String>>>,
    requests: Arc<Mutex<Vec<String>>>,
}

/// A local webscraper stand-in answering `POST /api/scrape/url` from a URL → body table and
/// recording every URL it was asked to fetch.
struct WebscraperStub {
    base: String,
    state: StubState,
}

impl WebscraperStub {
    async fn start(pages: Vec<(&str, &str)>) -> WebscraperStub {
        let mut table = BTreeMap::new();
        for (url, body) in pages {
            table.insert(url.to_owned(), body.to_owned());
        }
        let state = StubState {
            pages: Arc::new(Mutex::new(table)),
            requests: Arc::new(Mutex::new(Vec::new())),
        };
        let app = axum::Router::new()
            .route("/api/scrape/url", axum::routing::post(scrape))
            .with_state(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the webscraper stub");
        let addr = listener.local_addr().expect("stub address");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        WebscraperStub {
            base: format!("http://{addr}"),
            state,
        }
    }

    fn requests(&self) -> Vec<String> {
        self.state
            .requests
            .lock()
            .expect("stub request lock")
            .clone()
    }
}

async fn scrape(State(state): State<StubState>, axum::Json(body): axum::Json<Value>) -> Response {
    let url = body
        .get("url")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    state
        .requests
        .lock()
        .expect("stub request lock")
        .push(url.clone());
    let html = state
        .pages
        .lock()
        .expect("stub page lock")
        .get(&url)
        .cloned()
        .unwrap_or_default();
    (StatusCode::OK, axum::Json(json!({"html_content": html}))).into_response()
}

struct Fixture {
    pg: support::Pg,
    running: support::Running,
}

impl Fixture {
    async fn new() -> Fixture {
        let pg = support::Pg::fresh().await;
        let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        let running = support::Running::start(&pg).await;
        Fixture { pg, running }
    }

    async fn invoke(&self, input: Value) -> (u16, Value) {
        self.running
            .invoke(
                "analyse.design_tokens",
                "dev:alice",
                input,
                None,
                None,
                None,
            )
            .await
    }

    async fn create_document(&self, content_type: &str, bytes: &[u8]) -> String {
        let (status, body) = self
            .running
            .invoke(
                "documents.create",
                "dev:alice",
                json!({
                    "title": format!("design-tokens fixture ({content_type})"),
                    "content_type": content_type,
                    "content_base64": base64::engine::general_purpose::STANDARD.encode(bytes),
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "documents.create: {body}");
        body["output"]["id"]
            .as_str()
            .expect("the document id")
            .to_owned()
    }

    async fn download(&self, id: &str) -> Vec<u8> {
        let (status, body) = self
            .running
            .invoke(
                "documents.download",
                "dev:alice",
                json!({"id": id}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "documents.download: {body}");
        base64::engine::general_purpose::STANDARD
            .decode(
                body["output"]["content_base64"]
                    .as_str()
                    .expect("the downloaded bytes base64"),
            )
            .expect("the download base64 decodes")
    }

    async fn document_count(&self) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM document")
            .fetch_one(&self.pg.super_pool)
            .await
            .expect("the document count")
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

const CSS_THEME: &str = r#"
:root {
  --background: light-dark(#F5F6F8, #0B0F14);
  --surface: light-dark(#FFFFFF, #111827);
  --border: light-dark(#DDE1E6, #263042);
  --text: light-dark(#1B1F24, #E5E7EB);
  --muted: light-dark(#545D68, #9CA3AF);
  --accent: light-dark(#01689B, #38BDF8);
  --accent-strong: light-dark(#004F78, #0284C7);
  --accent-soft: light-dark(#E5F0F6, #0C4A6E);
  --brand: light-dark(#EE7F01, #FB923C);
  --success: light-dark(#26703A, #4ADE80);
  --danger: light-dark(#B42318, #F87171);
  --warning: light-dark(#8A5300, #FBBF24);
  --font-family: "Segoe UI", system-ui, sans-serif;
  --radius: 10px;
}
"#;

/// @verify=DT.P1.1 — stored CSS documents yield resolved tokens with provenance and a resolved
/// `var()` chain.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stylesheets_yield_resolved_tokens_with_provenance() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;

    let admin_css = b":root {\n  --color-ink: light-dark(#1b1f24, #e8eaed);\n  --accent-base: light-dark(#01689B, #4FB3E8);\n}\n";
    let site_css = b":root {\n  --text: var(--color-ink);\n  --accent: var(--accent-base);\n}\n";
    let admin_id = fixture.create_document("text/plain", admin_css).await;
    let site_id = fixture.create_document("text/plain", site_css).await;
    let admin_hash = sha256_hex(admin_css);
    let site_hash = sha256_hex(site_css);

    let (status, body) = fixture
        .invoke(json!({"document_ids": [admin_id, site_id]}))
        .await;
    assert_eq!(status, 200, "{body}");
    let tokens = body["output"]["tokens"]
        .as_array()
        .expect("the tokens array");

    let find = |property: &str| {
        tokens
            .iter()
            .find(|token| token["property"] == property)
            .unwrap_or_else(|| panic!("missing token {property}: {tokens:?}"))
    };

    let ink = find("--color-ink");
    assert_eq!(ink["raw_value"], "light-dark(#1b1f24, #e8eaed)", "{ink}");
    assert_eq!(ink["resolved_light"], "#1B1F24", "{ink}");
    assert_eq!(ink["resolved_dark"], "#E8EAED", "{ink}");
    assert_eq!(ink["kind"], "color", "{ink}");
    assert_eq!(ink["selector"], ":root", "{ink}");
    assert_eq!(ink["source_kind"], "document", "{ink}");
    assert_eq!(ink["document_id"], admin_id.as_str(), "{ink}");
    assert_eq!(ink["source"], admin_id.as_str(), "{ink}");
    assert_eq!(ink["content_hash"], admin_hash.as_str(), "{ink}");

    // The var() chain resolves to its base light/dark pair, never to a literal var(...).
    let accent = find("--accent");
    assert_eq!(accent["raw_value"], "var(--accent-base)", "{accent}");
    assert_eq!(accent["resolved_light"], "#01689B", "{accent}");
    assert_eq!(accent["resolved_dark"], "#4FB3E8", "{accent}");
    assert!(
        !accent["resolved_light"]
            .as_str()
            .unwrap_or_default()
            .contains("var("),
        "a resolved value must not keep var(: {accent}"
    );
    assert_eq!(accent["document_id"], site_id.as_str(), "{accent}");
    assert_eq!(accent["content_hash"], site_hash.as_str(), "{accent}");

    let text = find("--text");
    assert_eq!(text["resolved_light"], "#1B1F24", "{text}");
    assert_eq!(text["resolved_dark"], "#E8EAED", "{text}");
    assert_eq!(text["property"], "--text");
}

/// @verify=DT.P1.2 — an entry URL reads its same-origin linked stylesheets and never fetches a
/// cross-origin stylesheet.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn entry_url_reads_same_origin_stylesheets() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let entry_url = "https://app.example.test/";
    let admin_url = "https://app.example.test/static/admin.css";
    let site_url = "https://app.example.test/static/site.css";
    let cross_url = "https://cdn.other.test/fonts.css";
    let admin_css = ":root { --accent: light-dark(#01689B, #4FB3E8); }\n";
    let site_css = ":root { --surface: light-dark(#FFFFFF, #111827); }\n";
    let cross_css = ":root { --cross-origin: #FF00FF; }\n";
    let entry_html = r#"<!doctype html>
<html>
  <head>
    <link rel="stylesheet" href="/static/admin.css">
    <link rel="stylesheet" href="https://app.example.test/static/site.css">
    <link rel="stylesheet" href="https://cdn.other.test/fonts.css">
  </head>
  <body></body>
</html>
"#;

    let stub = WebscraperStub::start(vec![
        (entry_url, entry_html),
        (admin_url, admin_css),
        (site_url, site_css),
        (cross_url, cross_css),
    ])
    .await;
    support::set_env(WEBSCRAPER_URL, &stub.base);
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "analyse.design_tokens",
            "dev:alice",
            json!({"entry_url": entry_url}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let output = &body["output"];

    let requests = stub.requests();
    assert!(
        requests.iter().any(|url| url == entry_url),
        "the entry page was fetched through the webscraper: {requests:?}"
    );
    assert!(
        requests.iter().any(|url| url == admin_url),
        "the relative same-origin stylesheet was fetched: {requests:?}"
    );
    assert!(
        requests.iter().any(|url| url == site_url),
        "the absolute same-origin stylesheet was fetched: {requests:?}"
    );
    assert!(
        !requests.iter().any(|url| url == cross_url),
        "the cross-origin stylesheet must not be fetched: {requests:?}"
    );

    let sources = output["sources"].as_array().expect("the sources array");
    assert_eq!(sources.len(), 2, "{sources:?}");
    let admin_source = sources
        .iter()
        .find(|source| source["url"] == admin_url)
        .expect("the admin stylesheet is named in provenance");
    assert_eq!(admin_source["kind"], "url", "{admin_source}");
    assert_eq!(
        admin_source["content_hash"],
        sha256_hex(admin_css.as_bytes()).as_str(),
        "{admin_source}"
    );
    let site_source = sources
        .iter()
        .find(|source| source["url"] == site_url)
        .expect("the site stylesheet is named in provenance");
    assert_eq!(
        site_source["content_hash"],
        sha256_hex(site_css.as_bytes()).as_str(),
        "{site_source}"
    );

    let tokens = output["tokens"].as_array().expect("the tokens array");
    let accent = tokens
        .iter()
        .find(|token| token["property"] == "--accent")
        .expect("the accent token from the fetched stylesheet");
    assert_eq!(accent["source_kind"], "url", "{accent}");
    assert_eq!(accent["url"], admin_url, "{accent}");
    assert_eq!(accent["source"], admin_url, "{accent}");
    assert_eq!(
        accent["content_hash"],
        sha256_hex(admin_css.as_bytes()).as_str(),
        "{accent}"
    );
    assert!(
        !tokens
            .iter()
            .any(|token| token["property"] == "--cross-origin"),
        "no token comes from the cross-origin stylesheet: {tokens:?}"
    );
    assert_eq!(output["entry_url"], entry_url);
}

/// @verify=DT.P2.1 — semantic tokens map to the theme profile roles with light/dark values, and
/// the stored design-theme document carries the same profile with provenance.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn semantic_tokens_map_to_the_theme_profile() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let css_id = fixture
        .create_document("text/plain", CSS_THEME.as_bytes())
        .await;

    let (status, body) = fixture
        .invoke(json!({"document_ids": [css_id], "name": "OpenPlanner"}))
        .await;
    assert_eq!(status, 200, "{body}");
    let output = &body["output"];

    assert_eq!(output["profile"]["name"], "OpenPlanner");
    let palette = &output["profile"]["palette"];
    assert_eq!(palette["background"], "#F5F6F8", "{palette}");
    assert_eq!(palette["surface"], "#FFFFFF", "{palette}");
    assert_eq!(palette["border"], "#DDE1E6", "{palette}");
    assert_eq!(palette["text"], "#1B1F24", "{palette}");
    assert_eq!(palette["muted"], "#545D68", "{palette}");
    assert_eq!(palette["accent"], "#01689B", "{palette}");
    assert_eq!(palette["accent_strong"], "#004F78", "{palette}");
    assert_eq!(palette["accent_soft"], "#E5F0F6", "{palette}");
    assert_eq!(palette["brand"], "#EE7F01", "{palette}");
    assert_eq!(palette["success"], "#26703A", "{palette}");
    assert_eq!(palette["danger"], "#B42318", "{palette}");
    assert_eq!(palette["warning"], "#8A5300", "{palette}");
    assert_eq!(output["profile"]["font_family"], "Segoe UI");
    assert_eq!(output["profile"]["radius"], 10);
    assert_eq!(
        output["gaps"].as_array().map(Vec::len),
        Some(0),
        "a complete stylesheet has no gaps: {}",
        output["gaps"]
    );

    let roles = &output["roles"];
    assert_eq!(roles["background"]["light"], "#F5F6F8", "{roles}");
    assert_eq!(roles["background"]["dark"], "#0B0F14", "{roles}");
    assert_eq!(roles["text"]["light"], "#1B1F24", "{roles}");
    assert_eq!(roles["text"]["dark"], "#E5E7EB", "{roles}");
    assert_eq!(roles["accent"]["light"], "#01689B", "{roles}");
    assert_eq!(roles["accent"]["dark"], "#38BDF8", "{roles}");
    assert_eq!(roles["accent_strong"]["light"], "#004F78", "{roles}");
    assert_eq!(roles["accent_strong"]["dark"], "#0284C7", "{roles}");
    assert_eq!(roles["accent_soft"]["light"], "#E5F0F6", "{roles}");
    assert_eq!(roles["accent_soft"]["dark"], "#0C4A6E", "{roles}");
    assert_eq!(roles["font_family"]["light"], "Segoe UI", "{roles}");
    assert_eq!(roles["radius"]["light"], "10", "{roles}");

    // The inline wrapper and the stored document agree, and the stored document records the
    // source content hash.
    assert_eq!(output["design_theme"]["profile"], output["profile"]);
    let document_id = output["document"]["document_id"]
        .as_str()
        .expect("the stored design-theme document id");
    assert_eq!(output["document"]["content_type"], "application/json");
    let bytes = fixture.download(document_id).await;
    let stored: Value = serde_json::from_slice(&bytes).expect("the stored document is JSON");
    assert_eq!(stored["profile"], output["profile"]);
    let sources = stored["provenance"]["sources"]
        .as_array()
        .expect("the document carries source provenance");
    assert_eq!(sources.len(), 1, "{sources:?}");
    assert_eq!(sources[0]["document_id"], css_id.as_str(), "{sources:?}");
    assert_eq!(
        sources[0]["content_hash"],
        sha256_hex(CSS_THEME.as_bytes()).as_str(),
        "{sources:?}"
    );

    // The deck theme parser consumes the stored bytes as a valid, complete theme.
    let theme = conveyor_deck::theme::from_document_bytes(&bytes)
        .expect("the stored design-theme document is a deck theme");
    theme.validate().expect("a complete profile validates");
    assert_eq!(theme.palette.accent, "#01689B");
    assert_eq!(theme.font_family, "Segoe UI");
    assert_eq!(theme.radius, 10);

    let (status, body) = fixture
        .running
        .invoke(
            "documents.get",
            "dev:alice",
            json!({"id": document_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "documents.get: {body}");
    assert_eq!(body["output"]["meta"]["kind"], "design-theme", "{body}");
}

/// @verify=DT.P2.2 — a missing required role is reported in `gaps` with no invented default.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn missing_required_roles_are_reported_as_gaps() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let css = r#"
:root {
  --background: light-dark(#F5F6F8, #0B0F14);
  --surface: light-dark(#FFFFFF, #111827);
  --border: light-dark(#DDE1E6, #263042);
  --muted: light-dark(#545D68, #9CA3AF);
  --accent-strong: light-dark(#004F78, #0284C7);
  --accent-soft: light-dark(#E5F0F6, #0C4A6E);
  --font-family: "Segoe UI", sans-serif;
}
"#;
    let css_id = fixture.create_document("text/plain", css.as_bytes()).await;
    let (status, body) = fixture.invoke(json!({"document_ids": [css_id]})).await;
    assert_eq!(status, 200, "{body}");
    let output = &body["output"];

    let gaps: Vec<&str> = output["gaps"]
        .as_array()
        .expect("the gaps list")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(gaps.contains(&"palette.accent"), "{gaps:?}");
    assert!(gaps.contains(&"palette.text"), "{gaps:?}");
    assert!(!gaps.contains(&"palette.background"), "{gaps:?}");
    assert!(!gaps.contains(&"font_family"), "{gaps:?}");

    // No default colour is invented for either missing role.
    assert_eq!(output["profile"]["palette"]["accent"], "", "{output}");
    assert_eq!(output["profile"]["palette"]["text"], "", "{output}");
    assert_eq!(output["profile"]["palette"]["background"], "#F5F6F8");
    assert!(
        !output["roles"]
            .get("accent")
            .is_some_and(|value| !value.is_null()),
        "no accent role was invented: {}",
        output["roles"]
    );
    assert!(
        !output["roles"]
            .get("text")
            .is_some_and(|value| !value.is_null()),
        "no text role was invented: {}",
        output["roles"]
    );
}

/// @verify=DT.P2.3 — the same stored stylesheets produce the same profile and document bytes,
/// and the document records the stylesheet content hashes.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_same_stylesheets_produce_the_same_profile_and_document() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let css_id = fixture
        .create_document("text/plain", CSS_THEME.as_bytes())
        .await;
    let css_hash = sha256_hex(CSS_THEME.as_bytes());

    let (status, first) = fixture.invoke(json!({"document_ids": [css_id]})).await;
    assert_eq!(status, 200, "{first}");
    let (status, second) = fixture.invoke(json!({"document_ids": [css_id]})).await;
    assert_eq!(status, 200, "{second}");

    assert_eq!(first["output"]["profile"], second["output"]["profile"]);
    assert_eq!(
        first["output"]["design_theme"],
        second["output"]["design_theme"]
    );
    assert_eq!(
        first["output"]["document"]["content_hash"], second["output"]["document"]["content_hash"],
        "the stored document bytes hash identically"
    );

    let first_id = first["output"]["document"]["document_id"]
        .as_str()
        .expect("the first document id");
    let second_id = second["output"]["document"]["document_id"]
        .as_str()
        .expect("the second document id");
    let first_bytes = fixture.download(first_id).await;
    let second_bytes = fixture.download(second_id).await;
    assert_eq!(
        first_bytes, second_bytes,
        "the stored document bytes are identical"
    );

    let stored: Value = serde_json::from_slice(&first_bytes).expect("the stored document is JSON");
    let sources = stored["provenance"]["sources"]
        .as_array()
        .expect("the document carries source provenance");
    assert!(
        sources.iter().any(|source| {
            source["document_id"] == css_id.as_str() && source["content_hash"] == css_hash.as_str()
        }),
        "the document records the stylesheet content hash: {sources:?}"
    );
    let tokens = stored["provenance"]["tokens"]
        .as_array()
        .expect("the document carries tokens");
    assert!(
        tokens
            .iter()
            .all(|token| token["content_hash"] == css_hash.as_str()),
        "every token carries the stylesheet content hash: {tokens:?}"
    );
}

/// @verify=DT.P3.2 — unknown input members, non-HTTP URLs and non-CSS/non-HTML documents are
/// typed field refusals and no document is stored.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unknown_member_and_non_css_input_are_refused() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;

    let json_id = fixture
        .create_document("application/json", b"{\"not\":\"css\"}")
        .await;
    let before = fixture.document_count().await;
    assert_eq!(before, 1, "only the fixture document exists");

    // An unknown member is refused by the closed schema, naming the member.
    let (status, body) = fixture
        .invoke(json!({"document_ids": [], "unknown_member": true}))
        .await;
    assert_eq!(status, 422, "{body}");
    let errors = body["errors"].as_array().expect("field errors");
    assert!(
        errors
            .iter()
            .any(|error| error["field"] == "unknown_member" && error["code"] == "unknown_field"),
        "the unknown member is named: {body}"
    );

    // A non-HTTP entry URL is refused by field.
    let (status, body) = fixture
        .invoke(json!({"entry_url": "ftp://example.test/styles.css"}))
        .await;
    assert_eq!(status, 422, "{body}");
    let errors = body["errors"].as_array().expect("field errors");
    assert!(
        errors
            .iter()
            .any(|error| error["field"] == "entry_url" && error["code"] == "not_a_url"),
        "the non-HTTP URL is named: {body}"
    );

    // A stored document that is neither CSS nor an HTML entry page is refused by field.
    let (status, body) = fixture.invoke(json!({"document_ids": [json_id]})).await;
    assert_eq!(status, 422, "{body}");
    let errors = body["errors"].as_array().expect("field errors");
    assert!(
        errors
            .iter()
            .any(|error| error["field"] == "document_ids" && error["code"] == "not_css"),
        "the non-CSS document is named: {body}"
    );

    assert_eq!(
        fixture.document_count().await,
        before,
        "no document is stored on any refusal"
    );
}
