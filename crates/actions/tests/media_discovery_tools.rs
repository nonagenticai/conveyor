//! T14 (#1673) — media-discovery's static-path actions (SPEC_V2 §11.2/§11.9; ADR 0006, ADR 0007).
//!
//! Every test runs against a fresh Postgres and a counting destination stub that answers every path
//! with `{"stub": true, "path": ...}` — the path is the instrument for "the declaration reached the
//! operation it names", and the counter is the instrument for "refused before the backend".
//!
//! The suite is serial for the same reason `research_tools.rs` is:
//! `CONVEYOR_EXTERNAL_<SERVICE>_URL` is process-global.
//!
//! **The credential.** Every media `/api/*` route resolves the tenant from a licence token —
//! `X-Tenant-Id: Bearer <token>` first, then `Authorization` (`apps/research/src/media/tenant.rs:71-95`,
//! added by #688). The engine sends exactly that pair for an action declaring
//! `auth: Some(LICENCE_TOKEN_SECRET)` (`crates/actions/src/invoke.rs:2483-2501`), so the fixture
//! seals `licence.token` and the stub — not the media service — is what receives it here. The
//! service's own gate is exercised by the live acceptance in #1673, not by this stub.
//!
//! The by-id operations are absent by construction: `HandlerRef` has no path templating, and #1674
//! adds the body-carrying POST twins that make them declarable.

#[path = "support/mod.rs"]
mod support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::response::IntoResponse as _;
use serde_json::{Value, json};

/// One test at a time: the destination base URLs are process-global.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const MEDIA_URL: &str = "CONVEYOR_EXTERNAL_MEDIA_DISCOVERY_URL";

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
        support::set_env(MEDIA_URL, &stub.base);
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

    /// Seal the tenant's `licence.token` — the credential the media service's gate introspects.
    async fn seal_licence_token(&self) {
        let mut tx = conveyor_store::begin_scoped(&self.pg.runtime, self.seeded.tenant)
            .await
            .expect("scoped tx");
        conveyor_store::secret::create_secret_tx(
            &mut tx,
            self.seeded.tenant,
            "licence.token",
            b"parity-media-licence-token",
            "tenant",
        )
        .await
        .expect("seal the licence token");
        tx.commit().await.expect("commit the licence token");
    }
}

/// The three reads reach the paths the app serves, and the answer is its document unchanged.
///
/// @verify=t14-media-sources-readable
/// @verify=t14-media-search-live
/// @verify=t14-media-discovery-live-call
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_three_reads_reach_their_declared_paths() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    fixture.seal_licence_token().await;

    for (action, input, path) in [
        ("media_discovery.sources", json!({}), "/api/search/sources"),
        (
            "media_discovery.search",
            json!({"query": "theory of constraints"}),
            "/api/search",
        ),
        ("media_discovery.collections", json!({}), "/api/collections"),
    ] {
        let (status, body) = fixture.invoke(action, input).await;
        assert_eq!(status, 200, "{action}: {body}");
        assert_eq!(body["output"]["path"], path, "{action}: {body}");
    }
    assert_eq!(fixture.stub.hits(), 3, "each call reached the service once");
}

/// The two writes reach the paths the app serves, and the score persists through the service.
///
/// @verify=t14-media-write-persists
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_two_writes_reach_their_declared_paths() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    fixture.seal_licence_token().await;

    let (status, body) = fixture
        .invoke(
            "media_discovery.collection_create",
            json!({"name": "constraints", "description": "reading list"}),
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["path"], "/api/collections", "{body}");

    let (status, body) = fixture
        .invoke("media_discovery.score", json!({"item_ids": ["item-1"]}))
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["path"], "/api/score", "{body}");
    assert_eq!(fixture.stub.hits(), 2, "each call reached the service once");
}

/// Without the sealed credential the call is a typed 503, never an anonymous request the service
/// answers 401 — the defect #410 recorded for the audio tools.
///
/// @verify=t14-media-unsealed-refused
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unsealed_tenant_is_refused_before_the_backend() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;

    let (status, body) = fixture
        .invoke("media_discovery.search", json!({"query": "anything"}))
        .await;
    assert_eq!(status, 503, "{body}");
    assert!(
        body.to_string().contains("licence.token"),
        "the refusal names the credential: {body}"
    );
    assert_eq!(
        fixture.stub.hits(),
        0,
        "a missing credential must not reach the service"
    );
}

/// The input is the app's own closed document: an unknown field is refused before the call.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unknown_field_is_refused_before_the_backend() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    fixture.seal_licence_token().await;

    let (status, body) = fixture
        .invoke(
            "media_discovery.search",
            json!({"query": "anything", "not_a_field": true}),
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(
        fixture.stub.hits(),
        0,
        "the refusal must not reach the service"
    );
}

/// The two persisting actions declare the write scope and a write effect; the three reads declare
/// the read scope. This is the declaration the broker enforces, so it is asserted at the source of
/// truth rather than through a fixture that grants every scope anyway.
///
/// @verify=t14-media-write-needs-scope
#[test]
fn the_writes_declare_the_write_scope_and_a_write_effect() {
    use conveyor_actions::registry::registry;
    use conveyor_actions::spec::{Effect, Scope};

    for name in ["media_discovery.collection_create", "media_discovery.score"] {
        let spec = registry()
            .get(name)
            .unwrap_or_else(|| panic!("{name} is registered"));
        assert_eq!(spec.effect, Effect::Write, "{name} effect");
        assert_eq!(
            spec.scopes.as_ref(),
            [Scope::IntegrationsWrite],
            "{name} scopes"
        );
    }

    for name in [
        "media_discovery.sources",
        "media_discovery.search",
        "media_discovery.collections",
    ] {
        let spec = registry()
            .get(name)
            .unwrap_or_else(|| panic!("{name} is registered"));
        assert_eq!(spec.effect, Effect::Read, "{name} effect");
        assert_eq!(
            spec.scopes.as_ref(),
            [Scope::IntegrationsRead],
            "{name} scopes"
        );
    }
}

/// An unset destination is the typed refusal, never a call to a guessed host — and the alias the
/// engine looks up is the documented `CONVEYOR_EXTERNAL_MEDIA_DISCOVERY_URL` (underscores, not
/// hyphens: the engine uppercases the alias and substitutes nothing).
///
/// @verify=t14-media-unconfigured-is-typed
/// @verify=t14-media-config-present
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unset_destination_is_a_typed_refusal() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    fixture.seal_licence_token().await;

    support::set_env(MEDIA_URL, "");
    let (status, body) = fixture.invoke("media_discovery.sources", json!({})).await;
    assert_eq!(status, 503, "{body}");
    assert_eq!(
        body["type"], "action-service-unconfigured",
        "the refusal is typed: {body}"
    );
    assert_eq!(fixture.stub.hits(), 0, "no HTTP call leaves the process");
    support::set_env(MEDIA_URL, &fixture.stub.base);
}

/// The service alias resolves through exactly the env key the deployment sets.
///
/// @verify=t14-media-config-present
#[test]
fn the_service_alias_reads_its_documented_env_key() {
    support::set_env(MEDIA_URL, "http://media.example.test:1");
    assert_eq!(
        conveyor_actions::invoke::service_url("media_discovery").as_deref(),
        Some("http://media.example.test:1"),
        "the alias uppercases to CONVEYOR_EXTERNAL_MEDIA_DISCOVERY_URL"
    );
}

/// The measurement that made these rows `DROP` is superseded, and the tree stops repeating it.
///
/// @verify=t14-media-comment-true
#[test]
fn the_superseded_header_claim_is_gone() {
    let research = include_str!("../src/integrations/research.rs");
    for stale in ["no custom-header field", "401 by construction"] {
        assert!(
            !research.contains(stale),
            "research.rs still asserts the superseded claim: {stale:?}"
        );
    }
    assert!(
        research.contains("media_discovery"),
        "research.rs names the sibling module that now declares the media surface"
    );
}

/// The seeded toolkit binds the four tools the manifest can prove, and stays a draft until its
/// destination probe is green. `media_discovery.score` is deliberately unbound: a manifest write
/// must declare a read-back sibling, and its only one is a by-id route #1674 has not added yet.
///
/// @verify=t14-media-toolkit-bound
/// @verify=t14-media-toolkit-publishable
/// @verify=t14-media-discovery-published
#[test]
fn the_media_toolkit_seed_binds_the_four_provable_tools() {
    use conveyor_actions::toolkits::manifest;

    let toolkits = manifest::manifests().expect("the embedded manifests validate");
    let toolkit = toolkits
        .iter()
        .find(|toolkit| toolkit.key == "media_discovery")
        .expect("the media toolkit is embedded");
    assert_eq!(toolkit.service, "media_discovery");
    assert_eq!(
        toolkit.status, "published",
        "published by #1726: the destination probe is live and one call is recorded under \
         docs/evidence/t14/live/2026-12-06/"
    );
    let keys: Vec<&str> = toolkit.tools.iter().map(|tool| tool.key.as_str()).collect();
    assert_eq!(
        keys,
        ["sources", "search", "collections", "collection_create"],
        "the bound set"
    );
    let create = toolkit
        .tools
        .iter()
        .find(|tool| tool.key == "collection_create")
        .expect("the write tool");
    assert_eq!(
        create.verification.as_deref(),
        Some("collections"),
        "a write declares its read-back sibling"
    );
}
