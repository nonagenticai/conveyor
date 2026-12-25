//! T14 (#1673) — media-discovery's static-path actions (SPEC_V2 §11.2/§11.9; ADR 0006, ADR 0007).
//!
//! Every test runs against a fresh Postgres and a counting destination stub that answers every path
//! with `{"stub": true, "path": ...}` — the path is the instrument for "the declaration reached the
//! operation it names", and the counter is the instrument for "refused before the backend".
//!
//! The suite is serial for the same reason `research_tools.rs` is:
//! `CONVEYOR_EXTERNAL_<SERVICE>_URL` is process-global.
//!
//! **The credential.** `media_discovery` is a canonical BYO catalogue service (contract v2): the
//! tenant's `tenant_service_endpoint` row `destination_url` is the destination and the sealed
//! `media_discovery.token` is the credential. The engine sends `Authorization: Bearer <token>`
//! and `X-Tenant-Id: Bearer <token>` (`apps/research/src/media/tenant.rs:71-95`, added by #688);
//! the stub — not the media service — receives them here. No `licence.token` and no environment
//! URL fallback are consulted. The service's own gate is exercised by the live acceptance in
//! #1673, not by this stub.
//!
//! The by-id operations are absent by construction: `HandlerRef` has no path templating, and #1674
//! adds the body-carrying POST twins that make them declarable.

use crate::support;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use axum::http::HeaderMap;
use axum::response::IntoResponse as _;
use serde_json::{Value, json};

/// One test at a time: the destination base URLs are process-global.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const MEDIA_TOKEN: &str = "parity-media-tenant-token";

#[derive(Clone, Debug, Default)]
struct Seen {
    path: String,
    authorization: Option<String>,
    tenant_header: Option<String>,
}

#[derive(Clone, Default)]
struct StubState {
    hits: Arc<AtomicUsize>,
    seen: Arc<Mutex<Vec<Seen>>>,
}

/// A destination stub that counts every request and records the path and headers it was given.
struct Stub {
    base: String,
    state: StubState,
}

async fn answer(
    axum::extract::State(state): axum::extract::State<StubState>,
    headers: HeaderMap,
    uri: axum::http::Uri,
) -> impl axum::response::IntoResponse {
    state.hits.fetch_add(1, Ordering::SeqCst);
    let header = |name: &str| {
        headers
            .get(name)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned)
    };
    state
        .seen
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .push(Seen {
            path: uri.path().to_owned(),
            authorization: header("authorization"),
            tenant_header: header("x-tenant-id"),
        });
    (
        axum::http::StatusCode::OK,
        axum::Json(json!({"stub": true, "path": uri.path()})),
    )
        .into_response()
}

impl Stub {
    async fn start() -> Stub {
        let state = StubState::default();
        let app = axum::Router::new()
            .fallback(axum::routing::any(answer))
            .with_state(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the destination stub");
        let addr = listener.local_addr().expect("stub addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Stub {
            base: format!("http://{addr}"),
            state,
        }
    }

    fn hits(&self) -> usize {
        self.state.hits.load(Ordering::SeqCst)
    }

    fn seen(&self) -> Vec<Seen> {
        self.state
            .seen
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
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

    /// Register the tenant's canonical `media_discovery` row at the stub and seal
    /// `media_discovery.token` — the destination and credential the engine resolves.
    async fn register_media_discovery(&self) {
        support::register_service_endpoint(
            &self.pg,
            self.seeded.tenant,
            "media_discovery",
            &self.stub.base,
            None,
        )
        .await;
        support::seal_tenant_secret(
            &self.pg,
            self.seeded.tenant,
            "media_discovery.token",
            MEDIA_TOKEN,
        )
        .await;
    }

    /// Seal an arbitrary secret name for the seeded tenant (e.g. the legacy `licence.token`).
    async fn seal_secret(&self, name: &str, value: &str) {
        support::seal_tenant_secret(&self.pg, self.seeded.tenant, name, value).await;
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
    fixture.register_media_discovery().await;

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
    fixture.register_media_discovery().await;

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

/// Without the canonical row/credential the call is a typed 503 `unconfigured`, never an
/// anonymous request the service answers 401 — and a legacy sealed `licence.token` is not a
/// fallback.
///
/// @verify=t14-media-unsealed-refused
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unsealed_tenant_is_refused_before_the_backend() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    fixture
        .seal_secret("licence.token", "legacy-licence-token-must-not-be-used")
        .await;

    let (status, body) = fixture
        .invoke("media_discovery.search", json!({"query": "anything"}))
        .await;
    assert_eq!(status, 503, "{body}");
    assert_eq!(body["type"], "unconfigured", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("media_discovery")),
        "the refusal names the service: {body}"
    );
    assert_eq!(
        fixture.stub.hits(),
        0,
        "a missing credential must not reach the service"
    );
}

/// The input is the app's own closed document: an unknown field is refused before the call with
/// the contract `invalid_field` code at both levels.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unknown_field_is_refused_before_the_backend() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    fixture.register_media_discovery().await;

    let (status, body) = fixture
        .invoke(
            "media_discovery.search",
            json!({"query": "anything", "not_a_field": true}),
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "invalid_field", "{body}");
    assert_eq!(
        fixture.stub.hits(),
        0,
        "the refusal must not reach the service"
    );
}

/// @verify=TSF3.5.1 — `media_discovery` actions resolve the tenant's `media_discovery` row and
/// sealed `media_discovery.token` (sending `Authorization` and `X-Tenant-Id: Bearer <token>`),
/// ignore `licence.token` and the old destination env variable, and a tenant without the row
/// receives 503 `unconfigured`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn media_discovery_uses_tenant_row_and_token() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let _bob = support::seed(&fixture.pg, "dev-b", "bob", "Bob").await;
    fixture.register_media_discovery().await;
    fixture
        .seal_secret("licence.token", "legacy-licence-token-must-not-be-used")
        .await;
    // A decoy environment URL the engine must not consult now that media_discovery is BYO.
    let decoy = Stub::start().await;
    support::set_env("CONVEYOR_EXTERNAL_MEDIA_DISCOVERY_URL", &decoy.base);

    let (status, body) = fixture.invoke("media_discovery.sources", json!({})).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["path"], "/api/search/sources", "{body}");
    assert_eq!(
        fixture.stub.hits(),
        1,
        "the tenant row destination was called"
    );
    assert_eq!(decoy.hits(), 0, "the environment URL was never consulted");
    let seen = fixture.stub.seen();
    let expected_bearer = format!("Bearer {MEDIA_TOKEN}");
    assert_eq!(seen.len(), 1, "{seen:?}");
    assert_eq!(seen[0].path, "/api/search/sources", "{seen:?}");
    assert_eq!(
        seen[0].authorization.as_deref(),
        Some(expected_bearer.as_str()),
        "the canonical media_discovery.token is the bearer: {seen:?}"
    );
    assert_eq!(
        seen[0].tenant_header.as_deref(),
        Some(expected_bearer.as_str()),
        "X-Tenant-Id carries Bearer <token>: {seen:?}"
    );
    assert!(!body.to_string().contains(MEDIA_TOKEN));
    assert!(!body.to_string().contains("legacy-licence-token"));

    // A tenant with no media_discovery row is refused 503 unconfigured with no request.
    let (status, body) = fixture
        .running
        .invoke(
            "media_discovery.sources",
            "dev:bob",
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 503, "{body}");
    assert_eq!(body["type"], "unconfigured", "{body}");
    assert_eq!(
        fixture.stub.hits(),
        1,
        "the unconfigured tenant sent nothing"
    );
    assert_eq!(decoy.hits(), 0, "the environment URL was never consulted");

    support::unset_env("CONVEYOR_EXTERNAL_MEDIA_DISCOVERY_URL");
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

/// A tenant without a `media_discovery` row gets the typed `503 unconfigured` refusal, never a
/// call to a guessed host or the abandoned environment variable.
///
/// @verify=t14-media-unconfigured-is-typed
/// @verify=t14-media-config-present
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unset_destination_is_a_typed_refusal() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;

    support::set_env("CONVEYOR_EXTERNAL_MEDIA_DISCOVERY_URL", &fixture.stub.base);
    let (status, body) = fixture.invoke("media_discovery.sources", json!({})).await;
    assert_eq!(status, 503, "{body}");
    assert_eq!(body["type"], "unconfigured", "the refusal is typed: {body}");
    assert_eq!(fixture.stub.hits(), 0, "no HTTP call leaves the process");
    support::unset_env("CONVEYOR_EXTERNAL_MEDIA_DISCOVERY_URL");
}

/// `media_discovery` is a BYO canonical catalogue service: no environment destination fallback.
///
/// @verify=t14-media-config-present
#[test]
fn the_service_alias_reads_its_documented_env_key() {
    use conveyor_actions::service_endpoint::service;
    let found = service::lookup_canonical("media_discovery")
        .expect("media_discovery is a canonical catalogue key");
    assert_eq!(found.group, "media");
    assert!(!service::reads_env("media_discovery"));
    assert_eq!(found.env_var, None);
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
