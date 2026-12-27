//! T14 (#561) — the research and Lean wave's declared calls (SPEC_V2 §11.2/§11.9; ADR 0006).
//!
//! Every test runs against a fresh Postgres 18 and a counting destination stub that answers every
//! path with `{"stub": true, "path": ...}` — the path is the instrument for "the declaration
//! reached the operation it names". The stub counts every request, which is the instrument for
//! "refused before the backend": a schema or credential refusal that still called upstream would
//! move the counter.
//!
//! The suite is serial for the same reason `tool_platform.rs` and `estate_toolkits.rs` are:
//! `CONVEYOR_EXTERNAL_<SERVICE>_URL` is process-global, and each test points its services at its
//! own stub.
//!
//! The media service's static-path actions are a separate suite (`media_discovery_tools.rs`):
//! they resolve the tenant's canonical `media_discovery` row and sealed `media_discovery.token`,
//! which this fixture does not register, and #688 removed the auth objection that once kept them
//! out of the registry altogether.

use crate::support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::response::IntoResponse as _;
use serde_json::{Value, json};

/// One test at a time: the destination base URLs are process-global.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const WEBSCRAPER_URL: &str = "CONVEYOR_EXTERNAL_WEBSCRAPER_URL";
const LEAN4_URL: &str = "CONVEYOR_EXTERNAL_LEAN4_URL";

/// A destination stub that counts every request and names the path it was given.
struct Stub {
    base: String,
    hits: Arc<AtomicUsize>,
}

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

impl Stub {
    async fn start() -> Stub {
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
        Stub {
            base: format!("http://{addr}"),
            hits,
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
        support::set_env(LEAN4_URL, &stub.base);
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

    async fn seal_lean4_token(&self) {
        let mut tx = conveyor_store::begin_scoped(&self.pg.runtime, self.seeded.tenant)
            .await
            .expect("scoped tx");
        conveyor_store::secret::create_secret_tx(
            &mut tx,
            self.seeded.tenant,
            "lean4.token",
            b"parity-lean4-token",
            "tenant",
        )
        .await
        .expect("seal the lean4 token");
        tx.commit().await.expect("commit the lean4 token");
    }
}

/// P4.1: the scraper's two operations are the ones the app declares, and the answer is the
/// upstream document passed through unchanged.
/// @verify=t14-webscraper-config-present
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_scrape_reaches_the_declared_path() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;

    let (status, body) = fixture
        .invoke(
            "webscraper.scrape_url",
            json!({"url": "https://example.test/page"}),
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["path"], "/api/scrape/url", "{body}");

    let (status, body) = fixture
        .invoke(
            "webscraper.scrape_bulk",
            json!({"urls": ["https://example.test/a", "https://example.test/b"]}),
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["path"], "/api/scrape/bulk", "{body}");
    assert_eq!(fixture.stub.hits(), 2, "each call reached the service once");
}

/// P4.1: the top-level schema is closed — an unknown field is a 422 before the backend.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unknown_field_is_refused_before_the_backend() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;

    let (status, body) = fixture
        .invoke(
            "webscraper.scrape_url",
            json!({"url": "https://example.test/page", "not_a_field": true}),
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(
        fixture.stub.hits(),
        0,
        "the refusal must not reach the service"
    );
}

/// P4.2: the Lean prover's three operations are the declared paths, and the sealed bearer is what
/// lets the call leave the process.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_lean_check_reaches_the_declared_path() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    fixture.seal_lean4_token().await;

    for (action, input, path) in [
        (
            "lean4.check",
            json!({"source": "#check 1 + 1"}),
            "/api/check",
        ),
        (
            "lean4.elaborate",
            json!({"term": "1 + 1", "context": "open Nat"}),
            "/api/elaborate",
        ),
        (
            "lean4.prove",
            json!({"theorem": "theorem t : 1 + 1 = 2 := by norm_num"}),
            "/api/prove",
        ),
    ] {
        let (status, body) = fixture.invoke(action, input).await;
        assert_eq!(status, 200, "{action}: {body}");
        assert_eq!(body["output"]["path"], path, "{action}: {body}");
    }
    assert_eq!(fixture.stub.hits(), 3, "each call reached the prover once");
}

/// P4.2's negative: without the sealed bearer the call is a typed 503, never an anonymous request
/// the service answers 401 (the defect #410 records for the audio tools).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_lean_call_without_the_sealed_token_is_refused_before_the_backend() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;

    let (status, body) = fixture
        .invoke("lean4.check", json!({"source": "#check 1"}))
        .await;
    assert_eq!(status, 503, "{body}");
    assert_eq!(
        fixture.stub.hits(),
        0,
        "a missing credential must not reach the prover"
    );
}

/// An unset destination is the typed `503 action-service-unconfigured`, never a call to a guessed
/// host.
///
/// @verify=t14-webscraper-unconfigured-is-typed
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unset_scraper_destination_is_a_typed_refusal() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    support::set_env(WEBSCRAPER_URL, "");

    let (status, body) = fixture
        .invoke(
            "webscraper.scrape_url",
            json!({"url": "https://example.test/page"}),
        )
        .await;
    assert_eq!(status, 503, "{body}");
    assert_eq!(
        body["type"], "action-service-unconfigured",
        "the refusal is typed: {body}"
    );
    assert_eq!(fixture.stub.hits(), 0, "no HTTP call leaves the process");
    support::set_env(WEBSCRAPER_URL, &fixture.stub.base);
}

// ── R8 (#3423) — the research toolkit and its tools ────────────────────────────────────────

/// R8.1 — every research toolkit tool names a registered internal action with a closed input
/// schema and a declared effect class, and the toolkit binds all thirteen tools (the ten R8
/// tools plus the three R15 tools).
///
/// @verify=R8.1
#[test]
fn research_toolkit_declares_closed_schemas_and_effect_classes() {
    use conveyor_actions::registry::registry;
    use conveyor_actions::spec::{ActionKind, Effect};
    use conveyor_actions::toolkits::manifest;

    let embedded = manifest::manifests().expect("the embedded manifests validate");
    let toolkit = embedded
        .iter()
        .find(|toolkit| toolkit.key == "research")
        .expect("the research toolkit is embedded");
    assert_eq!(toolkit.destination.as_deref(), Some("internal"));
    assert_eq!(
        toolkit.status, "draft",
        "draft until a live probe receipt exists"
    );
    assert_eq!(
        toolkit.tools.len(),
        13,
        "all thirteen research tools are bound"
    );

    let expected: [(&str, &str, Effect); 13] = [
        ("source_resolve", "research.source_resolve", Effect::Write),
        ("source_capture", "research.source_capture", Effect::Write),
        ("citation_verify", "research.citation_verify", Effect::Read),
        ("search_strategy", "research.search_strategy", Effect::Write),
        ("extract_propose", "research.extract_propose", Effect::Write),
        ("appraise_draft", "research.appraise_draft", Effect::Write),
        ("screen_score", "research.screen_score", Effect::Write),
        ("dedupe_cluster", "research.dedupe_cluster", Effect::Write),
        ("manifest_build", "research.manifest_build", Effect::Read),
        ("snapshot_verify", "research.snapshot_verify", Effect::Read),
        ("repo_capture", "research.repo_capture", Effect::Write),
        (
            "guideline_register",
            "research.guideline_register",
            Effect::Write,
        ),
        ("output_signoff", "research.output_signoff", Effect::Write),
    ];
    for (key, action, effect) in expected {
        let tool = toolkit
            .tools
            .iter()
            .find(|tool| tool.key == key)
            .unwrap_or_else(|| panic!("the research toolkit binds {key}"));
        assert_eq!(tool.action, action, "{key} dispatches {action}");
        let spec = registry()
            .get(action)
            .unwrap_or_else(|| panic!("{action} is registered"));
        assert_eq!(
            spec.kind,
            ActionKind::Internal,
            "{action} is an engine action"
        );
        assert_eq!(spec.effect, effect, "{action} declares its effect class");
        assert!(
            !spec.scope_names().is_empty(),
            "{action} declares its scope"
        );
        let schema = spec.input_schema();
        assert_eq!(
            schema.get("additionalProperties").and_then(Value::as_bool),
            Some(false),
            "{action}: the input schema is closed"
        );
        assert!(
            schema
                .get("properties")
                .and_then(Value::as_object)
                .is_some(),
            "{action}: the closed schema names its input members"
        );
    }
}

/// R8.2 — an unavailable lookup backend returns a typed `unavailable`, never an empty success.
///
/// @verify=R8.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unavailable_lookup_backend_is_a_typed_unavailable() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    // The discovery URL is process-global: save the previous value and restore it so another
    // suite (discovery_tools) never observes this test's empty value.
    let previous = std::env::var("CONVEYOR_EXTERNAL_DISCOVERY_URL").ok();
    support::set_env("CONVEYOR_EXTERNAL_DISCOVERY_URL", "");

    let (status, body) = fixture
        .invoke(
            "research.source_resolve",
            json!({"identifier": "doi:10.1000/xyz"}),
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body["output"]["status"], "unavailable",
        "an unconfigured discovery service is a typed unavailable: {body}"
    );
    assert!(
        body["output"].get("source").is_none(),
        "an unavailable lookup never returns an empty source record: {body}"
    );

    let (status, body) = fixture
        .invoke(
            "research.citation_verify",
            json!({"identifier": "doi:10.1000/xyz"}),
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body["output"]["status"], "unavailable",
        "an unconfigured discovery service is a typed unavailable, not unresolved: {body}"
    );
    match previous {
        Some(value) => support::set_env("CONVEYOR_EXTERNAL_DISCOVERY_URL", &value),
        None => support::unset_env("CONVEYOR_EXTERNAL_DISCOVERY_URL"),
    }
}
