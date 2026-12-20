//! conveyor#2435 — brand extraction and ICP from a URL.
//!
//! `analyse.brand_extract` fetches one page through the tenant's webscraper destination,
//! extracts the brand facts with provenance, stores the source page and the brand-facts record;
//! `analyse.icp` derives the ideal-customer profile over the same read and cites the
//! brand-extraction document it read. The seeded `web_design_v2` `brand_extract` stage row
//! resolves to the new action with the URL as its required input.

#[path = "support/mod.rs"]
mod support;

use axum::response::IntoResponse as _;
use base64::Engine as _;
use conveyor_actions::{Authority, InvokeOutcome, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

/// One test at a time: the webscraper destination URL is process-global.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const WEBSCRAPER_URL: &str = "CONVEYOR_EXTERNAL_WEBSCRAPER_URL";
const PAGE_URL: &str = "https://www.example.test/";
const FINAL_URL: &str = "https://www.example.test/home";

/// The reachable page the stub answers for `PAGE_URL`.
const BRAND_PAGE: &str = r##"<!doctype html><html><head>
<title>Acme Tools — Home</title>
<meta name="description" content="Acme Tools builds booking and scheduling software for trades across the United Kingdom and Ireland"/>
<meta name="keywords" content="emergency plumbers, property managers"/>
<meta name="theme-color" content="#112233"/>
<meta property="og:image" content="https://www.example.test/card.png"/>
</head><body>
<img src="https://www.example.test/logo.svg" alt="Acme logo"/>
<style>.hero{color:#112233;font-family:Inter,sans-serif}</style>
<h1>Booking software for trades</h1>
<h2>Pricing</h2>
<a href="/demo">Book a demo</a>
<a href="/contact">Contact us</a>
</body></html>"##;

fn request(action: &str, input: Value, actor_kind: &str, actor_id: Uuid) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id,
        actor_kind: actor_kind.to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: Some(format!("rid-{action}")),
        trace_id: Some(format!("trace-{action}")),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

async fn invoke_action(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
) -> Result<InvokeOutcome, conveyor_actions::ActionError> {
    invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(action, input, "user", seeded.user_id),
    )
    .await
}

/// The number of document rows the tenant holds.
async fn document_count(pg: &support::Pg, seeded: &support::Seeded) -> i64 {
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM document WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&mut *tx)
        .await
        .expect("count the documents");
    tx.commit().await.expect("commit");
    count
}

/// Download one stored document and return `(content_type, bytes)`.
async fn download(
    pg: &support::Pg,
    seeded: &support::Seeded,
    document_id: &str,
) -> (String, Vec<u8>) {
    let outcome = invoke_action(
        pg,
        seeded,
        "documents.download",
        json!({ "id": document_id }),
    )
    .await
    .expect("the document downloads");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    let content_type = output["content_type"]
        .as_str()
        .expect("a content type")
        .to_owned();
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(output["content_base64"].as_str().expect("the bytes"))
        .expect("base64");
    (content_type, bytes)
}

/// The webscraper stub: one route, answering by the requested URL.
async fn answer(axum::Json(request): axum::Json<Value>) -> axum::response::Response {
    let url = request
        .get("url")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let body = if url == PAGE_URL {
        json!({
            "url": url,
            "final_url": FINAL_URL,
            "html_content": BRAND_PAGE,
            "status": "completed",
        })
    } else if url.ends_with("/plain.txt") {
        json!({
            "url": url,
            "html_content": "just some text, not markup",
            "status": "completed",
        })
    } else {
        json!({
            "url": url,
            "status": "failed",
            "error": "dns failure: the host did not resolve",
        })
    };
    axum::Json(body).into_response()
}

struct Stub {
    base: String,
}

impl Stub {
    async fn start() -> Stub {
        let app = axum::Router::new().route("/api/scrape/url", axum::routing::post(answer));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the webscraper stub");
        let addr = listener.local_addr().expect("stub addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Stub {
            base: format!("http://{addr}"),
        }
    }
}

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    _stub: Stub,
}

impl Fixture {
    async fn new() -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        let stub = Stub::start().await;
        support::set_env(WEBSCRAPER_URL, &stub.base);
        Fixture {
            pg,
            seeded,
            _stub: stub,
        }
    }
}

/// @verify=BRD.P1.1 — a URL yields brand facts with provenance naming the requested URL, the
/// final URL and the stored source document.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_url_yields_brand_facts_with_provenance() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let outcome = invoke_action(
        &fixture.pg,
        &fixture.seeded,
        "analyse.brand_extract",
        json!({ "url": PAGE_URL }),
    )
    .await
    .expect("the brand extraction runs");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    assert_eq!(output["name"], "Acme Tools", "{output}");
    assert_eq!(output["domain"], "example.test", "{output}");
    assert_eq!(
        output["logo_url"], "https://www.example.test/logo.svg",
        "{output}"
    );
    assert_eq!(output["primary_color"], "#112233", "{output}");
    assert_eq!(output["secondary_color"], "#0d1b28", "{output}");

    let palette = output["facts"]["palette"].as_array().expect("the palette");
    assert!(
        palette.iter().any(|colour| colour == "#112233"),
        "the palette names the page's colours: {output}"
    );
    let typography = output["facts"]["typography"]
        .as_array()
        .expect("the typography");
    assert!(
        typography.iter().any(|family| family == "inter"),
        "the typography names the page's font family: {output}"
    );
    let terms = output["facts"]["voice"]["required_terms"]
        .as_array()
        .expect("the voice vocabulary");
    assert!(
        terms.iter().any(|term| term == "emergency plumbers"),
        "the voice names the page's declared vocabulary: {output}"
    );

    let provenance = &output["provenance"];
    assert_eq!(provenance["requested_url"], PAGE_URL, "{provenance}");
    assert_eq!(provenance["final_url"], FINAL_URL, "{provenance}");
    assert!(
        provenance["fetched_at"].is_string(),
        "the provenance names when the page was read: {provenance}"
    );
    let content_sha256 = provenance["content_sha256"]
        .as_str()
        .expect("the content hash");
    assert_eq!(content_sha256.len(), 64, "{provenance}");
    let source_id = provenance["source_document_id"]
        .as_str()
        .expect("the stored source document");

    // The stored source document holds the fetched HTML.
    let (source_type, source_bytes) = download(&fixture.pg, &fixture.seeded, source_id).await;
    assert_eq!(source_type, "text/html");
    assert_eq!(
        String::from_utf8_lossy(&source_bytes),
        BRAND_PAGE,
        "the source document holds the page that was fetched"
    );

    // The stored brand-facts record carries the facts and the provenance.
    let brand_id = output["document_id"]
        .as_str()
        .expect("the brand-facts document");
    let (brand_type, brand_bytes) = download(&fixture.pg, &fixture.seeded, brand_id).await;
    assert_eq!(brand_type, "application/json");
    let stored: Value = serde_json::from_slice(&brand_bytes).expect("the brand record is JSON");
    assert_eq!(
        stored["provenance"]["source_document_id"].as_str(),
        Some(source_id),
        "{stored}"
    );
    assert_eq!(
        stored["provenance"]["requested_url"].as_str(),
        Some(PAGE_URL),
        "{stored}"
    );
    assert_eq!(
        stored["facts"]["palette"][0].as_str(),
        Some("#112233"),
        "{stored}"
    );
}

/// @verify=BRD.P1.2 — an unreachable or non-HTML URL is a typed refusal naming the URL and the
/// failure class, and stores no brand-facts document.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unreachable_url_is_a_typed_refusal() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let before = document_count(&fixture.pg, &fixture.seeded).await;

    let unreachable_url = "https://www.example.test/unreachable";
    let refused = invoke_action(
        &fixture.pg,
        &fixture.seeded,
        "analyse.brand_extract",
        json!({ "url": unreachable_url }),
    )
    .await
    .expect_err("an unreachable URL is refused");
    assert_eq!(refused.status, 502, "{refused:?}");
    assert_eq!(refused.code, "page-unreachable");
    assert!(
        refused.detail.contains(unreachable_url),
        "the refusal names the URL: {}",
        refused.detail
    );
    assert_eq!(
        document_count(&fixture.pg, &fixture.seeded).await,
        before,
        "an unreachable URL stores no document"
    );

    let plain_url = "https://www.example.test/plain.txt";
    let non_html = invoke_action(
        &fixture.pg,
        &fixture.seeded,
        "analyse.brand_extract",
        json!({ "url": plain_url }),
    )
    .await
    .expect_err("a non-HTML response is refused");
    assert_eq!(non_html.status, 422, "{non_html:?}");
    assert_eq!(non_html.code, "page-not-html");
    assert!(
        non_html.detail.contains(plain_url),
        "the refusal names the URL: {}",
        non_html.detail
    );
    assert_eq!(
        document_count(&fixture.pg, &fixture.seeded).await,
        before,
        "a non-HTML response stores no document"
    );
}

/// @verify=BRD.P2.1 — an ICP is derived from a URL and stored citing the brand-extraction
/// document it read.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_icp_is_derived_from_a_url_and_stored_with_its_source() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let outcome = invoke_action(
        &fixture.pg,
        &fixture.seeded,
        "analyse.icp",
        json!({ "url": PAGE_URL }),
    )
    .await
    .expect("the ICP derivation runs");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    let segments = output["segments"].as_array().expect("the segments");
    assert!(
        segments
            .iter()
            .any(|segment| segment == "emergency plumbers"),
        "the profile names the page's segments: {output}"
    );
    let signals = output["fit_signals"].as_array().expect("the fit signals");
    for expected in ["pricing", "demo", "contact"] {
        assert!(
            signals.iter().any(|signal| signal == expected),
            "the fit signals name {expected}: {output}"
        );
    }

    let brand_id = output["brand_document_id"]
        .as_str()
        .expect("the cited brand-extraction document");
    let (brand_type, _brand_bytes) = download(&fixture.pg, &fixture.seeded, brand_id).await;
    assert_eq!(brand_type, "application/json");

    let icp_id = output["document_id"]
        .as_str()
        .expect("the stored ICP document");
    let (icp_type, icp_bytes) = download(&fixture.pg, &fixture.seeded, icp_id).await;
    assert_eq!(icp_type, "application/json");
    let stored: Value = serde_json::from_slice(&icp_bytes).expect("the ICP record is JSON");
    assert_eq!(
        stored["brand_document_id"].as_str(),
        Some(brand_id),
        "the stored document cites the brand-extraction document it read: {stored}"
    );
    assert_eq!(
        stored["provenance"]["requested_url"].as_str(),
        Some(PAGE_URL),
        "{stored}"
    );
    assert_eq!(
        stored["provenance"]["source_document_id"].as_str(),
        output["source_document_id"].as_str(),
        "{stored}"
    );
}

/// @verify=BRD.P2.2 — an ICP is only produced from a page that was actually read: a fetch
/// failure returns the same typed fetch error as the extraction and stores no ICP document.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_icp_is_only_produced_from_a_page_that_was_read() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let before = document_count(&fixture.pg, &fixture.seeded).await;
    let failed_url = "https://www.example.test/unreachable";

    let extraction_refusal = invoke_action(
        &fixture.pg,
        &fixture.seeded,
        "analyse.brand_extract",
        json!({ "url": failed_url }),
    )
    .await
    .expect_err("the extraction refuses the failing fetch");
    let icp_refusal = invoke_action(
        &fixture.pg,
        &fixture.seeded,
        "analyse.icp",
        json!({ "url": failed_url }),
    )
    .await
    .expect_err("the ICP refuses the failing fetch");
    assert_eq!(
        icp_refusal.status, extraction_refusal.status,
        "{icp_refusal:?}"
    );
    assert_eq!(icp_refusal.code, extraction_refusal.code, "{icp_refusal:?}");
    assert_eq!(icp_refusal.code, "page-unreachable");
    assert!(
        icp_refusal.detail.contains(failed_url),
        "the refusal names the URL: {}",
        icp_refusal.detail
    );
    assert_eq!(
        document_count(&fixture.pg, &fixture.seeded).await,
        before,
        "a failed read stores no ICP document"
    );
}

/// @verify=BRD.P3.1 — the seeded web_design_v2 brand_extract stage names a registered action
/// whose required input is the URL the stage is given, and the stage stores the brand-facts
/// document with its provenance.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_web_design_v2_brand_stage_runs_from_a_url() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let path = format!(
        "{}/../../seed/content-stages.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let seed: Value = serde_json::from_str(
        &std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("read {path}: {error}")),
    )
    .unwrap_or_else(|error| panic!("parse {path}: {error}"));
    let row = seed["rows"]
        .as_array()
        .expect("content-stages rows")
        .iter()
        .find(|row| {
            row["blueprint"] == "web_design_v2"
                && row["stage"] == "brand_extract"
                && row["kind"] == "procedure"
        })
        .unwrap_or_else(|| panic!("no web_design_v2 brand_extract row in {path}"));
    let action = row["action"].as_str().expect("the row's action");
    assert_eq!(action, "analyse.brand_extract", "row {}", row["id"]);
    let spec = registry()
        .get(action)
        .unwrap_or_else(|| panic!("{action} is registered"));
    let schema = spec.input_schema();
    assert!(
        !conveyor_actions::validate_input(&schema, &json!({})).is_empty(),
        "{action} requires the URL the stage is given"
    );
    assert!(
        conveyor_actions::validate_input(&schema, &json!({ "url": PAGE_URL })).is_empty(),
        "{action} accepts the stage's URL input"
    );

    let outcome = invoke_action(
        &fixture.pg,
        &fixture.seeded,
        action,
        json!({ "url": PAGE_URL }),
    )
    .await
    .expect("the stage's action runs from a URL");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    assert_eq!(output["provenance"]["requested_url"], PAGE_URL);
    let brand_id = output["document_id"]
        .as_str()
        .expect("the stored brand-facts document");
    let (brand_type, brand_bytes) = download(&fixture.pg, &fixture.seeded, brand_id).await;
    assert_eq!(brand_type, "application/json");
    let stored: Value = serde_json::from_slice(&brand_bytes).expect("the brand record is JSON");
    assert!(
        stored["provenance"]["source_document_id"].is_string(),
        "the stored brand-facts document carries its provenance: {stored}"
    );
}

/// @verify=BRD.P3.2 — the registry mirrors name both new actions.
#[test]
fn the_registry_mirrors_name_both_actions() {
    let path = format!(
        "{}/../../docs/design/data/actions.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let dump: Value = serde_json::from_str(
        &std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("read {path}: {error}")),
    )
    .unwrap_or_else(|error| panic!("parse {path}: {error}"));
    let actions: Vec<&str> = dump["actions"]
        .as_array()
        .expect("actions array")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let registered = registry().names();
    for name in ["analyse.brand_extract", "analyse.icp"] {
        assert!(
            actions.contains(&name),
            "docs/design/data/actions.json names {name}"
        );
        assert!(registered.contains(&name), "the registry names {name}");
    }
}
