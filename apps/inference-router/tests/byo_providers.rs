//! BYO tenant LLM providers: sealing, ownership/revocation, 1–3 policy tiers, OpenAI and
//! Anthropic dispatch (buffered, streaming, failover), the admin API and ledger/metering fields.

#[path = "common/mod.rs"]
mod common;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::extract::State;
use axum::http::{HeaderMap, Method, Request, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use base64::Engine as _;
use conveyor_auth::jwks::{FetchFuture, JwksSource};
use conveyor_inference_router::admin_auth::AdminVerifier;
use conveyor_inference_router::admin_policy::{CredentialMap, RegisteredCredential, validate_with};
use conveyor_inference_router::billing::AllowAllGate;
use conveyor_inference_router::catalog::Catalog;
use conveyor_inference_router::config::Config;
use conveyor_inference_router::metering::{CostEvent, CostSink};
use conveyor_inference_router::policy::PolicyStore;
use conveyor_inference_router::provider::{self, BoxFuture};
use conveyor_inference_router::routing::RouterService;
use conveyor_inference_router::state::{AppDeps, AppState};
use conveyor_inference_router::tenant_provider::{
    self, ApiKeyChange, ProviderInput, Sealer, TenantProviderStore,
};
use jsonwebtoken::jwk::JwkSet;
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

const TENANT_A: &str = "7c9e6679-7425-40de-944b-e07fc1f90ae7";
const TENANT_B: &str = "1b4e28ba-2fa1-41d2-883f-0016d3cca427";
const TOKEN: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

const ISSUER: &str = "https://auth.example.test/realms/portal";
const SA_URL: &str = "https://auth.example.test/realms/portal/certs";
const USER_URL: &str = "https://portal.example.test/realms/portal/certs";
const SA_KID: &str = "sa-kid";
const USER_KID: &str = "user-kid";
const SA_AZP: &str = "provisioning-sa";
const FIXTURE: &str = include_str!("fixtures/admin-test-key.jwks.json");
const DER: &[u8] = include_bytes!("fixtures/admin-test-key.der");

fn sealer() -> Sealer {
    // Test-only hatch: this binary's stubs bind 127.0.0.1; production builds cannot enable it.
    static LOOPBACK_HATCH: std::sync::Once = std::sync::Once::new();
    LOOPBACK_HATCH.call_once(provider::allow_loopback_targets_for_tests);
    Sealer::from_bytes([7u8; 32])
}

fn kek_base64() -> String {
    base64::engine::general_purpose::STANDARD.encode([7u8; 32])
}

#[derive(Default)]
struct Recorder(Mutex<Vec<CostEvent>>);

impl CostSink for Recorder {
    fn emit<'a>(&'a self, event: &'a CostEvent) -> BoxFuture<'a, bool> {
        Box::pin(async move {
            self.0.lock().expect("recorder").push(event.clone());
            true
        })
    }
}

fn config_with(licence_url: Option<&str>) -> Config {
    let kek = kek_base64();
    let licence = licence_url.map(str::to_owned);
    Config::from_lookup(move |key| match key {
        "INFERENCE_ROUTER_POLICY_MODE" => Some("on".to_owned()),
        "INFERENCE_ROUTER_SECRET_KEK" => Some(kek.clone()),
        "INFERENCE_ROUTER_INTROSPECT_MODE" => licence.as_ref().map(|_| "enforce".to_owned()),
        "INFERENCE_ROUTER_LICENSE_INTROSPECT_URL" => licence.clone(),
        _ => None,
    })
    .expect("test config")
}

fn admin_config() -> Config {
    let kek = kek_base64();
    Config::from_lookup(move |key| match key {
        "INFERENCE_ROUTER_POLICY_MODE" => Some("store".to_owned()),
        "INFERENCE_ROUTER_SECRET_KEK" => Some(kek.clone()),
        "INFERENCE_ROUTER_KEYCLOAK_JWKS_URL" => Some(SA_URL.to_owned()),
        "INFERENCE_ROUTER_PORTAL_JWKS_URL" => Some(USER_URL.to_owned()),
        "INFERENCE_ROUTER_ADMIN_AZP_ALLOWLIST" => Some(SA_AZP.to_owned()),
        "INFERENCE_ROUTER_ADMIN_JWT_ISSUERS" => Some(ISSUER.to_owned()),
        _ => None,
    })
    .expect("admin config")
}

struct SlotJwks;

impl JwksSource for SlotJwks {
    fn fetch<'a>(&'a self, url: &'a str) -> FetchFuture<'a> {
        let kid = if url == SA_URL { SA_KID } else { USER_KID };
        Box::pin(async move {
            let mut set: JwkSet = serde_json::from_str(FIXTURE).expect("fixture JWKS");
            for key in &mut set.keys {
                key.common.key_id = Some(kid.to_owned());
            }
            Ok(set)
        })
    }
}

fn encode(kid: &str, claims: &Value) -> String {
    let mut header = Header::new(Algorithm::RS256);
    header.kid = Some(kid.to_owned());
    jsonwebtoken::encode(&header, claims, &EncodingKey::from_rsa_der(DER)).expect("sign")
}

fn admin_headers(roles: &[&str], tenant: Option<&str>) -> Vec<(&'static str, String)> {
    let sa = encode(
        SA_KID,
        &json!({"azp": SA_AZP, "sub": "sa-subject", "iss": ISSUER, "exp": 4102444800u64}),
    );
    let mut user = json!({"realm_access": {"roles": roles}, "sub": "human-subject", "iss": ISSUER, "exp": 4102444800u64});
    if let Some(tenant) = tenant {
        user["tenant_id"] = json!(tenant);
    }
    let user = encode(USER_KID, &user);
    vec![
        ("authorization", format!("Bearer {sa}")),
        ("x-forwarded-user-authorization", format!("Bearer {user}")),
    ]
}

fn admin_state(pool: PgPool) -> AppState {
    let config = admin_config();
    let catalog = Catalog::from_yaml("providers: []\ndefault_chain: []\n").expect("catalog");
    let router = RouterService::new(catalog, Duration::from_secs(1)).expect("router");
    let admin = Arc::new(AdminVerifier::from_config(&config, Arc::new(SlotJwks)));
    let cost: Arc<dyn CostSink> = Arc::new(Recorder::default());
    let deps = AppDeps {
        ledger: Some(pool),
        budget: Arc::new(AllowAllGate),
        cost,
        policy: Arc::new(PolicyStore::new(None, Duration::from_secs(15))),
        ..AppDeps::default()
    };
    AppState::with_admin(config, router, deps, admin)
}

async fn licence_stub(tenant: String) -> std::net::SocketAddr {
    async fn handler(State(tenant): State<String>) -> axum::Json<Value> {
        axum::Json(json!({
            "active": true,
            "tenant_id": tenant,
            "license_id": "00000000-0000-4000-8000-0000000000c1",
            "app": {"key": "inference-router"},
            "expires_at": "2030-01-01T00:00:00Z",
        }))
    }
    let app = Router::new()
        .route("/license/introspect", post(handler))
        .with_state(tenant);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    address
}

fn dispatch_state(
    pool: PgPool,
    catalog_yaml: &str,
    licence: Option<String>,
    recorder: Arc<Recorder>,
) -> AppState {
    let config = config_with(licence.as_deref());
    let catalog = Catalog::from_yaml(catalog_yaml).expect("catalog");
    let policies = Arc::new(PolicyStore::new(
        Some(pool.clone()),
        Duration::from_secs(15),
    ));
    let store = Arc::new(TenantProviderStore::new(
        Some(pool.clone()),
        Some(sealer()),
        Duration::from_secs(15),
        Duration::from_secs(1),
    ));
    let router = RouterService::new(catalog, Duration::from_secs(1))
        .expect("router")
        .with_tenant_providers(store);
    let deps = AppDeps {
        ledger: Some(pool),
        budget: Arc::new(AllowAllGate),
        cost: recorder,
        policy: policies,
        ..AppDeps::default()
    };
    AppState::with_deps(config, router, deps)
}

const EMPTY_CATALOG: &str = "providers: []\ndefault_chain: []\n";

async fn seed_policy(pool: &PgPool, tenant: &str, doc: Value) {
    let tenant = Uuid::parse_str(tenant).expect("tenant uuid");
    sqlx::query(
        "INSERT INTO tenant_inference_policy_version \
         (tenant_id, version, doc, doc_sha256, actor_kind, actor_ref_hash) \
         VALUES ($1, 1, $2, 'test', 'test', 'test') \
         ON CONFLICT (tenant_id, version) DO UPDATE SET doc = EXCLUDED.doc",
    )
    .bind(tenant)
    .bind(doc)
    .execute(pool)
    .await
    .expect("policy version");
    sqlx::query(
        "INSERT INTO tenant_inference_policy (tenant_id, active_version) VALUES ($1, 1) \
         ON CONFLICT (tenant_id) DO UPDATE SET active_version = 1",
    )
    .bind(tenant)
    .execute(pool)
    .await
    .expect("active policy");
}

#[allow(clippy::too_many_arguments)]
async fn seed_provider(
    pool: &PgPool,
    tenant: &str,
    name: &str,
    provider: &str,
    protocol: &str,
    base_url: &str,
    default_model: &str,
    models: &[&str],
    api_key: Option<&str>,
    enabled: bool,
) -> Uuid {
    let tenant_uuid = Uuid::parse_str(tenant).expect("tenant uuid");
    let id = Uuid::now_v7();
    let (ciphertext, key_id, fingerprint) = match api_key {
        Some(key) => {
            let (cipher, key_id) = sealer().seal(tenant_uuid, key.as_bytes()).expect("seal");
            (
                Some(cipher),
                Some(key_id),
                Some(tenant_provider::fingerprint(key)),
            )
        }
        None => (None, None, None),
    };
    sqlx::query(
        "INSERT INTO tenant_provider \
         (id, tenant_id, service_kind, name, provider, protocol, base_url, default_model, \
          models, params, api_key_ciphertext, api_key_key_id, api_key_fingerprint, enabled) \
         VALUES ($1, $2, 'llm', $3, $4, $5, $6, $7, $8, '{}'::jsonb, $9, $10, $11, $12)",
    )
    .bind(id)
    .bind(tenant_uuid)
    .bind(name)
    .bind(provider)
    .bind(protocol)
    .bind(base_url)
    .bind(default_model)
    .bind(json!(models))
    .bind(ciphertext)
    .bind(key_id)
    .bind(fingerprint)
    .bind(enabled)
    .execute(pool)
    .await
    .expect("insert provider");
    id
}

#[derive(Clone, Default)]
struct OpenAiStub {
    hits: Arc<Mutex<Vec<Value>>>,
    auth: Arc<Mutex<Vec<Option<String>>>>,
    fail_status: Option<u16>,
    stream: bool,
}

async fn spawn_openai_stub(
    fail_status: Option<u16>,
    stream: bool,
) -> (std::net::SocketAddr, OpenAiStub) {
    let stub = OpenAiStub {
        hits: Arc::new(Mutex::new(Vec::new())),
        auth: Arc::new(Mutex::new(Vec::new())),
        fail_status,
        stream,
    };
    async fn handler(
        State(stub): State<OpenAiStub>,
        headers: HeaderMap,
        axum::Json(body): axum::Json<Value>,
    ) -> Response {
        stub.hits.lock().expect("hits").push(body.clone());
        stub.auth.lock().expect("auth").push(
            headers
                .get("authorization")
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned),
        );
        if let Some(status) = stub.fail_status {
            return (
                StatusCode::from_u16(status).expect("status"),
                axum::Json(json!({"error": {"message": "stub failure"}})),
            )
                .into_response();
        }
        if body.get("stream").and_then(Value::as_bool).unwrap_or(false) || stub.stream {
            let frames = [
                r#"data: {"id":"chatcmpl-byo","object":"chat.completion.chunk","created":0,"model":"byo-model","choices":[{"index":0,"delta":{"role":"assistant","content":"byo "},"finish_reason":null}]}"#,
                r#"data: {"id":"chatcmpl-byo","object":"chat.completion.chunk","created":0,"model":"byo-model","choices":[{"index":0,"delta":{"content":"stream"},"finish_reason":null}]}"#,
                r#"data: {"id":"chatcmpl-byo","object":"chat.completion.chunk","created":0,"model":"byo-model","choices":[{"index":0,"delta":{},"finish_reason":"stop"}]}"#,
                r#"data: {"id":"chatcmpl-byo","object":"chat.completion.chunk","created":0,"model":"byo-model","choices":[],"usage":{"prompt_tokens":4,"completion_tokens":2,"total_tokens":6}}"#,
            ];
            let mut text = String::new();
            for frame in frames {
                text.push_str(frame);
                text.push_str("\n\n");
            }
            text.push_str("data: [DONE]\n\n");
            return Response::builder()
                .status(StatusCode::OK)
                .header("content-type", "text/event-stream")
                .body(Body::from(text))
                .expect("sse");
        }
        let model = body
            .get("model")
            .and_then(Value::as_str)
            .unwrap_or("byo-model");
        axum::Json(json!({
            "id": "chatcmpl-byo",
            "model": model,
            "choices": [{
                "index": 0,
                "message": {"role": "assistant", "content": "byo openai reply"},
                "finish_reason": "stop",
            }],
            "usage": {"prompt_tokens": 4, "completion_tokens": 2, "total_tokens": 6},
        }))
        .into_response()
    }
    let app = Router::new()
        .route("/v1/chat/completions", post(handler))
        .with_state(stub.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (address, stub)
}

#[derive(Clone, Default)]
struct AnthropicStub {
    hits: Arc<Mutex<Vec<Value>>>,
    api_keys: Arc<Mutex<Vec<Option<String>>>>,
    versions: Arc<Mutex<Vec<Option<String>>>>,
}

async fn spawn_anthropic_stub() -> (std::net::SocketAddr, AnthropicStub) {
    let stub = AnthropicStub::default();
    async fn handler(
        State(stub): State<AnthropicStub>,
        headers: HeaderMap,
        axum::Json(body): axum::Json<Value>,
    ) -> Response {
        stub.hits.lock().expect("hits").push(body.clone());
        stub.api_keys.lock().expect("keys").push(
            headers
                .get("x-api-key")
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned),
        );
        stub.versions.lock().expect("versions").push(
            headers
                .get("anthropic-version")
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned),
        );
        if body.get("stream").and_then(Value::as_bool).unwrap_or(false) {
            let frames = [
                r#"event: message_start
data: {"type":"message_start","message":{"id":"msg_byo","type":"message","role":"assistant","model":"claude-byo","content":[],"stop_reason":null,"usage":{"input_tokens":5,"output_tokens":1}}}"#,
                r#"event: content_block_start
data: {"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}}"#,
                r#"event: content_block_delta
data: {"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"anthropic "}}"#,
                r#"event: content_block_delta
data: {"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"stream"}}"#,
                r#"event: message_delta
data: {"type":"message_delta","delta":{"stop_reason":"end_turn"},"usage":{"output_tokens":3}}"#,
                r#"event: message_stop
data: {"type":"message_stop"}"#,
            ];
            let mut text = String::new();
            for frame in frames {
                text.push_str(frame);
                text.push_str("\n\n");
            }
            return Response::builder()
                .status(StatusCode::OK)
                .header("content-type", "text/event-stream")
                .body(Body::from(text))
                .expect("sse");
        }
        axum::Json(json!({
            "id": "msg_byo",
            "type": "message",
            "role": "assistant",
            "model": "claude-byo",
            "content": [{"type": "text", "text": "anthropic reply"}],
            "stop_reason": "end_turn",
            "usage": {"input_tokens": 5, "output_tokens": 3},
        }))
        .into_response()
    }
    let app = Router::new()
        .route("/v1/messages", post(handler))
        .with_state(stub.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (address, stub)
}

fn byo_doc(credential_id: Uuid, provider: &str, model: &str) -> Value {
    json!({
        "schema": 1,
        "setup": "byo",
        "byo_mode": "byo_required",
        "tiers": {
            "medium": [{
                "target": {
                    "kind": "byo",
                    "provider": provider,
                    "credential_id": credential_id,
                },
                "model": model,
                "failover_on_error": true,
            }]
        },
        "tier_inheritance": "nearest_larger_then_smaller",
    })
}

async fn post_chat(
    state: AppState,
    token: &str,
    body: Value,
) -> (StatusCode, Value, Option<String>) {
    let request = Request::post("/api/chat/completions")
        .header("content-type", "application/json")
        .header("x-tenant-id", format!("Bearer {token}"))
        .body(Body::from(body.to_string()))
        .expect("request");
    let response = conveyor_inference_router::router::router(state)
        .oneshot(request)
        .await
        .expect("response");
    let status = response.status();
    let content_type = response
        .headers()
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let value = serde_json::from_str(&text).unwrap_or(Value::String(text));
    (status, value, content_type)
}

async fn admin_send(
    state: AppState,
    method: Method,
    path: &str,
    headers: &[(&'static str, String)],
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(path);
    for (name, value) in headers {
        builder = builder.header(*name, value.as_str());
    }
    let body = match body {
        Some(value) => {
            builder = builder.header("content-type", "application/json");
            Body::from(value.to_string())
        }
        None => Body::empty(),
    };
    let response = conveyor_inference_router::router::router(state)
        .oneshot(builder.body(body).expect("request"))
        .await
        .expect("response");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)
            .unwrap_or(Value::String(String::from_utf8_lossy(&bytes).into_owned()))
    };
    (status, body)
}

fn ledger_policy_doc(credential_id: Uuid, provider: &str) -> Value {
    json!({
        "schema": 1,
        "setup": "byo",
        "byo_mode": "byo_required",
        "tiers": {
            "medium": [{
                "target": {"kind": "byo", "provider": provider, "credential_id": credential_id},
                "model": "golden-model",
                "failover_on_error": true,
            }]
        }
    })
}

// ── P1: store and sealing ───────────────────────────────────────────────────────────────────

/// @verify=BYO.1
#[tokio::test]
async fn a_stored_key_is_sealed_tenant_bound_and_never_returned() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrate");
    let tenant = Uuid::parse_str(TENANT_A).expect("tenant");
    let actor = tenant_provider::Actor {
        kind: "super_admin".to_owned(),
        ref_hash: "0".repeat(64),
    };
    let input = ProviderInput {
        provider: Some("openai".to_owned()),
        protocol: Some("openai".to_owned()),
        base_url: Some("https://api.example.com/v1".to_owned()),
        default_model: Some("gpt-4.1".to_owned()),
        models: Some(vec!["gpt-4.1".to_owned()]),
        params: None,
        enabled: None,
        api_key: Some(ApiKeyChange::Set("sk-secret-key-value".to_owned())),
    };
    let row = tenant_provider::upsert(
        &db.pool,
        Some(&sealer()),
        tenant,
        "primary",
        &input,
        &actor,
        &[],
    )
    .await
    .expect("upsert");
    assert!(row.has_key());
    assert!(row.api_key_fingerprint.is_some());
    let stored: Vec<u8> =
        sqlx::query_scalar("SELECT api_key_ciphertext FROM tenant_provider WHERE id = $1")
            .bind(row.id)
            .fetch_one(&db.pool)
            .await
            .expect("ciphertext");
    assert_ne!(stored, b"sk-secret-key-value");
    assert!(!stored.windows(5).any(|window| window == b"sk-se"));
    let metadata = row.metadata_json();
    let text = metadata.to_string();
    assert!(!text.contains("sk-secret-key-value"));
    assert_eq!(metadata["has_key"], json!(true));
    assert!(metadata["fingerprint"].is_string());
    // The envelope is tenant-bound: the owning tenant opens it; another tenant's key cannot.
    assert_eq!(
        sealer()
            .open(
                tenant,
                &stored,
                row.api_key_key_id.as_deref().expect("key id")
            )
            .expect("owned open"),
        b"sk-secret-key-value"
    );
    let other = Uuid::parse_str(TENANT_B).expect("tenant b");
    assert!(
        sealer()
            .open(
                other,
                &stored,
                row.api_key_key_id.as_deref().expect("key id")
            )
            .is_err(),
        "another tenant's derived key must not open the ciphertext"
    );
}

/// @verify=BYO.2
#[tokio::test]
async fn another_tenant_cannot_open_reference_or_use_a_credential() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrate");
    let id = seed_provider(
        &db.pool,
        TENANT_A,
        "primary",
        "openai",
        "openai",
        "https://api.example.com/v1",
        "gpt-4.1",
        &["gpt-4.1"],
        Some("sk-owned-a"),
        true,
    )
    .await;
    let tenant_b = Uuid::parse_str(TENANT_B).expect("tenant b");
    assert!(
        tenant_provider::load_row(&db.pool, tenant_b, id)
            .await
            .expect("load")
            .is_none(),
        "a cross-tenant row load must return nothing"
    );
    // Resolution refuses the other tenant's row (and a disabled/missing one).
    let empty_store = TenantProviderStore::new(
        Some(db.pool.clone()),
        Some(sealer()),
        Duration::from_secs(15),
        Duration::from_secs(1),
    );
    let error = empty_store
        .resolve(TENANT_B, id)
        .await
        .err()
        .expect("cross-tenant resolve must fail");
    assert!(
        matches!(error, tenant_provider::ResolveError::NotFound(_)),
        "{error}"
    );
    // Revocation: disabling refuses runtime resolution; deleting removes it entirely.
    sqlx::query("UPDATE tenant_provider SET enabled = false WHERE id = $1")
        .bind(id)
        .execute(&db.pool)
        .await
        .expect("disable");
    let error = empty_store
        .resolve(TENANT_A, id)
        .await
        .err()
        .expect("disabled credential must fail");
    assert!(
        matches!(error, tenant_provider::ResolveError::Disabled(_)),
        "{error}"
    );
    let actor = tenant_provider::Actor {
        kind: "super_admin".to_owned(),
        ref_hash: "0".repeat(64),
    };
    assert!(
        tenant_provider::delete(
            &db.pool,
            Uuid::parse_str(TENANT_A).expect("tenant a"),
            "primary",
            &actor
        )
        .await
        .expect("delete")
        .is_some()
    );
    let error = empty_store
        .resolve(TENANT_A, id)
        .await
        .err()
        .expect("deleted credential must fail");
    assert!(
        matches!(error, tenant_provider::ResolveError::NotFound(_)),
        "{error}"
    );
}

// ── P2: validation and catalog ──────────────────────────────────────────────────────────────

fn credential(provider: &str, model: &str, enabled: bool) -> (Uuid, CredentialMap) {
    let id = Uuid::now_v7();
    let mut map = CredentialMap::new();
    map.insert(
        id,
        RegisteredCredential {
            id,
            provider: provider.to_owned(),
            protocol: "openai".to_owned(),
            default_model: model.to_owned(),
            models: vec![model.to_owned()],
            enabled,
            has_key: true,
        },
    );
    (id, map)
}

/// @verify=BYO.3
#[test]
fn policies_with_one_two_or_three_tiers_are_accepted() {
    let (cid, credentials) = credential("openai", "gpt-4.1", true);
    let hop = json!({
        "target": {"kind": "byo", "provider": "openai", "credential_id": cid},
        "model": "gpt-4.1"
    });
    for tiers in [
        json!({"medium": [hop]}),
        json!({"small": [hop], "high": [hop]}),
        json!({"small": [hop], "medium": [hop], "high": [hop]}),
    ] {
        let local = json!({
            "schema": 1,
            "setup": "local",
            "byo_mode": "byo_required",
            "tiers": tiers,
        });
        let (_, violations) = validate_with(&local, &[], &credentials);
        assert!(violations.is_empty(), "{violations:?}");
        let byo = json!({
            "schema": 1,
            "setup": "byo",
            "byo_mode": "byo_required",
            "tiers": tiers,
        });
        let (_, violations) = validate_with(&byo, &[], &credentials);
        assert!(violations.is_empty(), "{violations:?}");
    }
}

/// @verify=BYO.4
#[tokio::test]
async fn invalid_byo_hops_and_byo_mode_combinations_are_refused() {
    let (cid, credentials) = credential("openai", "gpt-4.1", true);
    let disabled_id = Uuid::now_v7();
    let mut disabled = CredentialMap::new();
    disabled.insert(
        disabled_id,
        RegisteredCredential {
            id: disabled_id,
            provider: "openai".to_owned(),
            protocol: "openai".to_owned(),
            default_model: "gpt-4.1".to_owned(),
            models: vec!["gpt-4.1".to_owned()],
            enabled: false,
            has_key: true,
        },
    );
    let mut credentials = credentials;
    credentials.extend(disabled.clone());
    let base = json!({
        "schema": 1,
        "setup": "byo",
        "byo_mode": "byo_required",
        "tiers": {"medium": [{
            "target": {"kind": "byo", "provider": "openai", "credential_id": cid},
            "model": "gpt-4.1"
        }]},
    });
    // Missing credential.
    let mut missing = base.clone();
    missing["tiers"]["medium"][0]["target"]["credential_id"] = json!(Uuid::now_v7());
    let (_, violations) = validate_with(&missing, &[], &credentials);
    assert!(
        violations.iter().any(|v| v.code == "credential_not_found"),
        "{violations:?}"
    );
    // Disabled credential.
    let mut disabled_doc = base.clone();
    disabled_doc["tiers"]["medium"][0]["target"]["credential_id"] = json!(disabled_id);
    let (_, violations) = validate_with(&disabled_doc, &[], &credentials);
    assert!(
        violations.iter().any(|v| v.code == "credential_disabled"),
        "{violations:?}"
    );
    // Provider mismatch.
    let mut mismatch = base.clone();
    mismatch["tiers"]["medium"][0]["target"]["provider"] = json!("anthropic");
    let (_, violations) = validate_with(&mismatch, &[], &credentials);
    assert!(
        violations.iter().any(|v| v.code == "provider_mismatch"),
        "{violations:?}"
    );
    // Model mismatch.
    let mut model = base.clone();
    model["tiers"]["medium"][0]["model"] = json!("not-allowed");
    let (_, violations) = validate_with(&model, &[], &credentials);
    assert!(
        violations.iter().any(|v| v.code == "model_not_allowed"),
        "{violations:?}"
    );
    // byo_mode platform_only forbids byo; byo_required forbids platform fallback.
    let mut platform_only = json!({
        "schema": 1,
        "setup": "local",
        "byo_mode": "platform_only",
        "tiers": {"medium": [{
            "target": {"kind": "byo", "provider": "openai", "credential_id": cid},
            "model": "gpt-4.1"
        }]},
    });
    let (_, violations) = validate_with(&platform_only, &[], &credentials);
    assert!(
        violations.iter().any(|v| v.code == "hop_kind_not_allowed"),
        "{violations:?}"
    );
    platform_only["byo_mode"] = json!("byo_required");
    platform_only["tiers"]["medium"] = json!([{
        "target": {"kind": "platform", "provider": "pgx-local"},
        "model": "local-llm"
    }]);
    let (_, violations) = validate_with(&platform_only, &["pgx-local".to_owned()], &credentials);
    assert!(
        violations.iter().any(|v| v.code == "hop_kind_not_allowed"),
        "{violations:?}"
    );

    // Through the admin API the same invalid document is a 422.
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrate");
    let state = admin_state(db.pool);
    let (status, body) = admin_send(
        state,
        Method::PUT,
        &format!("/api/admin/tenants/{TENANT_A}/inference-policy"),
        &admin_headers(&["super_admin"], None),
        Some(missing),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(body["error"], "policy_invalid");
}

/// @verify=BYO.5
#[tokio::test]
async fn the_admin_catalog_lists_database_registered_byo_providers_and_models() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrate");
    seed_provider(
        &db.pool,
        TENANT_A,
        "mine",
        "openai",
        "openai",
        "https://api.example.com/v1",
        "gpt-4.1",
        &["gpt-4.1", "gpt-4.1-mini"],
        Some("sk-x"),
        true,
    )
    .await;
    seed_provider(
        &db.pool,
        TENANT_A,
        "off",
        "anthropic",
        "anthropic",
        "https://api.anthropic.com",
        "claude-sonnet-4",
        &[],
        Some("sk-y"),
        false,
    )
    .await;
    let state = admin_state(db.pool);
    let (status, body) = admin_send(
        state,
        Method::GET,
        "/api/admin/catalog",
        &admin_headers(&["super_admin"], None),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["byo_providers"], json!(["openai"]));
    assert_eq!(
        body["byo"],
        json!([{"provider": "openai", "models": ["gpt-4.1", "gpt-4.1-mini"]}])
    );
}

/// @verify=BYO.5
#[tokio::test]
async fn tenant_admin_catalog_is_scoped_to_its_own_tenant() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrate");
    seed_provider(
        &db.pool,
        TENANT_A,
        "mine",
        "openai",
        "openai",
        "https://api.example.com/v1",
        "gpt-4.1",
        &["gpt-4.1"],
        Some("sk-a"),
        true,
    )
    .await;
    seed_provider(
        &db.pool,
        TENANT_B,
        "theirs",
        "anthropic",
        "anthropic",
        "https://api.anthropic.com",
        "claude-sonnet-4",
        &["claude-sonnet-4"],
        Some("sk-b"),
        true,
    )
    .await;
    let state = admin_state(db.pool);
    let (status, own) = admin_send(
        state.clone(),
        Method::GET,
        "/api/admin/catalog",
        &admin_headers(&["tenant_admin"], Some(TENANT_A)),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{own}");
    assert_eq!(own["byo_providers"], json!(["openai"]));
    assert_eq!(
        own["byo"],
        json!([{"provider": "openai", "models": ["gpt-4.1"]}])
    );
    let (status, all) = admin_send(
        state,
        Method::GET,
        "/api/admin/catalog",
        &admin_headers(&["super_admin"], None),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{all}");
    assert_eq!(all["byo_providers"], json!(["anthropic", "openai"]));
}

// ── P3: runtime dispatch ────────────────────────────────────────────────────────────────────

/// @verify=BYO.6
#[tokio::test]
async fn openai_byo_dispatch_fails_over_and_streams() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrate");
    let (fail_addr, fail_stub) = spawn_openai_stub(Some(500), false).await;
    let (ok_addr, ok_stub) = spawn_openai_stub(None, false).await;
    let fail_id = seed_provider(
        &db.pool,
        TENANT_A,
        "failing",
        "openai",
        "openai",
        &format!("http://{fail_addr}/v1"),
        "byo-model",
        &["byo-model"],
        Some("sk-fail"),
        true,
    )
    .await;
    let ok_id = seed_provider(
        &db.pool,
        TENANT_A,
        "working",
        "openai",
        "openai",
        &format!("http://{ok_addr}/v1"),
        "byo-model",
        &["byo-model"],
        Some("sk-ok"),
        true,
    )
    .await;
    let doc = json!({
        "schema": 1,
        "setup": "byo",
        "byo_mode": "byo_required",
        "tiers": {"medium": [
            {
                "target": {"kind": "byo", "provider": "openai", "credential_id": fail_id},
                "model": "byo-model",
                "failover_on_error": true,
            },
            {
                "target": {"kind": "byo", "provider": "openai", "credential_id": ok_id},
                "model": "byo-model",
                "failover_on_error": true,
            }
        ]}
    });
    seed_policy(&db.pool, TENANT_A, doc).await;
    let licence = licence_stub(TENANT_A.to_owned()).await;
    let recorder = Arc::new(Recorder::default());
    let state = dispatch_state(
        db.pool.clone(),
        EMPTY_CATALOG,
        Some(format!("http://{licence}/license/introspect")),
        Arc::clone(&recorder),
    );
    let (status, body, _) = post_chat(
        state.clone(),
        TOKEN,
        json!({"model": "tier-medium", "messages": [{"role": "user", "content": "hi"}], "max_tokens": 8}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["choices"][0]["message"]["content"], "byo openai reply");
    assert_eq!(fail_stub.hits.lock().expect("hits").len(), 1);
    assert_eq!(ok_stub.hits.lock().expect("hits").len(), 1);
    assert_eq!(
        ok_stub
            .auth
            .lock()
            .expect("auth")
            .first()
            .and_then(|v| v.clone()),
        Some("Bearer sk-ok".to_owned())
    );

    // Streaming through a BYO OpenAI-compatible credential.
    let (stream_addr, _stream_stub) = spawn_openai_stub(None, true).await;
    let stream_id = seed_provider(
        &db.pool,
        TENANT_A,
        "streaming",
        "openai",
        "openai",
        &format!("http://{stream_addr}/v1"),
        "byo-model",
        &["byo-model"],
        Some("sk-stream"),
        true,
    )
    .await;
    seed_policy(
        &db.pool,
        TENANT_A,
        byo_doc(stream_id, "openai", "byo-model"),
    )
    .await;
    let state = dispatch_state(
        db.pool.clone(),
        EMPTY_CATALOG,
        Some(format!("http://{licence}/license/introspect")),
        Arc::clone(&recorder),
    );
    let request = Request::post("/api/chat/completions")
        .header("content-type", "application/json")
        .header("x-tenant-id", format!("Bearer {TOKEN}"))
        .body(Body::from(
            json!({"model": "tier-medium", "stream": true, "messages": [{"role": "user", "content": "hi"}]})
                .to_string(),
        ))
        .expect("request");
    let response = conveyor_inference_router::router::router(state)
        .oneshot(request)
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let content_type = response
        .headers()
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("");
    assert!(content_type.contains("text/event-stream"), "{content_type}");
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("byo "), "{text}");
    assert!(text.contains("[DONE]"), "{text}");
}

/// @verify=BYO.7
#[tokio::test]
async fn anthropic_byo_dispatch_translates_headers_request_and_response() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrate");
    let (addr, stub) = spawn_anthropic_stub().await;
    let cid = seed_provider(
        &db.pool,
        TENANT_A,
        "claude",
        "anthropic",
        "anthropic",
        &format!("http://{addr}"),
        "claude-byo",
        &["claude-byo"],
        Some("sk-ant-test"),
        true,
    )
    .await;
    seed_policy(&db.pool, TENANT_A, byo_doc(cid, "anthropic", "claude-byo")).await;
    let licence = licence_stub(TENANT_A.to_owned()).await;
    let state = dispatch_state(
        db.pool.clone(),
        EMPTY_CATALOG,
        Some(format!("http://{licence}/license/introspect")),
        Arc::new(Recorder::default()),
    );
    let (status, body, _) = post_chat(
        state.clone(),
        TOKEN,
        json!({
            "model": "tier-medium",
            "messages": [
                {"role": "system", "content": "be brief"},
                {"role": "user", "content": "hello"}
            ],
            "max_tokens": 16,
            "temperature": 0.0
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["choices"][0]["message"]["content"], "anthropic reply");
    assert_eq!(
        stub.api_keys
            .lock()
            .expect("keys")
            .first()
            .and_then(|v| v.clone()),
        Some("sk-ant-test".to_owned())
    );
    assert_eq!(
        stub.versions
            .lock()
            .expect("versions")
            .first()
            .and_then(|v| v.clone()),
        Some("2023-06-01".to_owned())
    );
    let hit = stub.hits.lock().expect("hits")[0].clone();
    assert_eq!(hit["model"], "claude-byo");
    assert_eq!(hit["system"], "be brief");
    assert_eq!(hit["max_tokens"], 16);
    assert_eq!(hit["temperature"], 0.0);
    assert_eq!(hit["messages"][0]["role"], "user");

    // Streaming Anthropic events translate to OpenAI chunks.
    let request = Request::post("/api/chat/completions")
        .header("content-type", "application/json")
        .header("x-tenant-id", format!("Bearer {TOKEN}"))
        .body(Body::from(
            json!({"model": "tier-medium", "stream": true, "messages": [{"role": "user", "content": "hi"}]})
                .to_string(),
        ))
        .expect("request");
    let response = conveyor_inference_router::router::router(state)
        .oneshot(request)
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("anthropic "), "{text}");
    assert!(text.contains("[DONE]"), "{text}");
}

/// @verify=BYO.8
#[tokio::test]
async fn byo_required_never_falls_back_to_platform_and_missing_keys_fail_clearly() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrate");
    let (platform_addr, platform_stub) = spawn_openai_stub(None, false).await;
    let catalog = format!(
        "providers:\n  - name: platform\n    enabled: true\n    customer_eligible: true\n    protocol: openai\n    endpoint: http://{platform_addr}/v1\n    model: local-llm\n    model_aliases:\n      local-llm: local-llm\ndefault_chain: [platform]\n"
    );
    // A stored document that bypassed validation, declaring a platform hop under byo_required.
    let doc = json!({
        "schema": 1,
        "setup": "local",
        "byo_mode": "byo_required",
        "tiers": {"medium": [{
            "target": {"kind": "platform", "provider": "platform"},
            "model": "local-llm"
        }]}
    });
    seed_policy(&db.pool, TENANT_A, doc).await;
    let licence = licence_stub(TENANT_A.to_owned()).await;
    let state = dispatch_state(
        db.pool.clone(),
        &catalog,
        Some(format!("http://{licence}/license/introspect")),
        Arc::new(Recorder::default()),
    );
    let (status, body, _) = post_chat(
        state.clone(),
        TOKEN,
        json!({"model": "tier-medium", "messages": [{"role": "user", "content": "hi"}]}),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(
        platform_stub.hits.lock().expect("hits").len(),
        0,
        "byo_required must not fall back to a platform provider"
    );

    // A BYO credential with no key produces a clear error and never calls platform.
    let keyless = seed_provider(
        &db.pool,
        TENANT_A,
        "keyless",
        "openai",
        "openai",
        "https://api.example.com/v1",
        "byo-model",
        &["byo-model"],
        None,
        true,
    )
    .await;
    seed_policy(&db.pool, TENANT_A, byo_doc(keyless, "openai", "byo-model")).await;
    let state = dispatch_state(
        db.pool.clone(),
        &catalog,
        Some(format!("http://{licence}/license/introspect")),
        Arc::new(Recorder::default()),
    );
    let (status, body, _) = post_chat(
        state,
        TOKEN,
        json!({"model": "tier-medium", "messages": [{"role": "user", "content": "hi"}]}),
    )
    .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
    let text = body.to_string();
    assert!(text.contains("has no API key configured"), "{text}");
    assert_eq!(platform_stub.hits.lock().expect("hits").len(), 0);
}

// ── P4: admin provider API ──────────────────────────────────────────────────────────────────

/// @verify=BYO.9
#[tokio::test]
async fn provider_crud_and_tri_state_api_key_handling() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrate");
    let state = admin_state(db.pool.clone());
    let headers = admin_headers(&["super_admin"], None);
    let base = format!("/api/admin/tenants/{TENANT_A}/providers/primary");
    let create = json!({
        "provider": "openai",
        "protocol": "openai",
        "base_url": "https://api.example.com/v1",
        "default_model": "gpt-4.1",
        "models": ["gpt-4.1"],
        "api_key": "sk-first-secret"
    });
    let (status, body) =
        admin_send(state.clone(), Method::PUT, &base, &headers, Some(create)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["has_key"], json!(true));
    assert!(body["fingerprint"].is_string());
    assert!(!body.to_string().contains("sk-first-secret"), "{body}");
    assert!(body.get("api_key").is_none());
    let first_fp = body["fingerprint"].clone();
    let version = body["version"].as_i64().expect("version");
    assert_eq!(version, 1);

    // Absent api_key keeps the stored key and fingerprint.
    let update = json!({
        "provider": "openai",
        "protocol": "openai",
        "base_url": "https://api.example.com/v1",
        "default_model": "gpt-4.1-mini",
        "models": ["gpt-4.1-mini"]
    });
    let (status, body) = admin_send(
        state.clone(),
        Method::PUT,
        &base,
        &headers,
        Some(update.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["has_key"], json!(true));
    assert_eq!(body["fingerprint"], first_fp);
    assert_eq!(body["version"], json!(2));
    assert_eq!(body["default_model"], "gpt-4.1-mini");

    // "" clears the key.
    let mut clear = update.clone();
    clear["api_key"] = json!("");
    let (status, body) = admin_send(state.clone(), Method::PUT, &base, &headers, Some(clear)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["has_key"], json!(false));
    assert!(body["fingerprint"].is_null());
    let ciphertext: Option<Vec<u8>> =
        sqlx::query_scalar("SELECT api_key_ciphertext FROM tenant_provider WHERE name = 'primary'")
            .fetch_one(&db.pool)
            .await
            .expect("ciphertext");
    assert!(ciphertext.is_none());

    // A new value replaces the key.
    let mut replace = update.clone();
    replace["api_key"] = json!("sk-second-secret");
    let (status, body) =
        admin_send(state.clone(), Method::PUT, &base, &headers, Some(replace)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["has_key"], json!(true));
    assert_ne!(body["fingerprint"], first_fp);
    let row = tenant_provider::load_by_name(
        &db.pool,
        Uuid::parse_str(TENANT_A).expect("tenant"),
        "primary",
    )
    .await
    .expect("load")
    .expect("row");
    assert_eq!(
        sealer()
            .open(
                Uuid::parse_str(TENANT_A).expect("tenant"),
                row.api_key_ciphertext.as_ref().expect("ciphertext"),
                row.api_key_key_id.as_deref().expect("key id")
            )
            .expect("open"),
        b"sk-second-secret"
    );

    // List and get are masked; delete removes the row.
    let (status, list) = admin_send(
        state.clone(),
        Method::GET,
        &format!("/api/admin/tenants/{TENANT_A}/providers"),
        &headers,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{list}");
    assert_eq!(list["items"][0]["name"], "primary");
    assert!(!list.to_string().contains("sk-second-secret"));
    let (status, got) = admin_send(state.clone(), Method::GET, &base, &headers, None).await;
    assert_eq!(status, StatusCode::OK, "{got}");
    assert_eq!(got["has_key"], json!(true));
    let (status, deleted) = admin_send(state.clone(), Method::DELETE, &base, &headers, None).await;
    assert_eq!(status, StatusCode::OK, "{deleted}");
    assert_eq!(deleted["deleted"], "primary");
    let (status, _) = admin_send(state, Method::GET, &base, &headers, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Every write was audited.
    let actions: Vec<String> = sqlx::query_scalar(
        "SELECT action FROM tenant_provider_audit WHERE tenant_id = $1 ORDER BY id",
    )
    .bind(Uuid::parse_str(TENANT_A).expect("tenant"))
    .fetch_all(&db.pool)
    .await
    .expect("audit");
    assert_eq!(
        actions,
        vec![
            "provider_create",
            "provider_update",
            "provider_update",
            "provider_update",
            "provider_delete"
        ]
    );
}

/// @verify=BYO.10
#[tokio::test]
async fn unsafe_urls_authorization_and_provider_test_are_enforced() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrate");
    let state = admin_state(db.pool.clone());
    let headers = admin_headers(&["super_admin"], None);
    let path = format!("/api/admin/tenants/{TENANT_A}/providers/urlcheck");
    for bad in [
        "http://api.example.com/v1",
        "https://127.0.0.1/v1",
        "https://10.0.0.1/v1",
        "https://169.254.169.254/latest",
        "https://localhost/v1",
        "https://metadata.google\x2einternal",
    ] {
        let (status, body) = admin_send(
            state.clone(),
            Method::PUT,
            &path,
            &headers,
            Some(json!({
                "provider": "openai",
                "protocol": "openai",
                "base_url": bad,
                "default_model": "m",
                "api_key": "sk-x"
            })),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{bad}: {body}");
    }
    // tenant_admin is read-only and scoped to its own tenant.
    let (status, _) = admin_send(
        state.clone(),
        Method::PUT,
        &path,
        &admin_headers(&["tenant_admin"], Some(TENANT_A)),
        Some(json!({
            "provider": "openai",
            "protocol": "openai",
            "base_url": "https://api.example.com/v1",
            "default_model": "m"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = admin_send(
        state.clone(),
        Method::GET,
        &format!("/api/admin/tenants/{TENANT_A}/providers"),
        &admin_headers(&["tenant_admin"], Some(TENANT_B)),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = admin_send(
        state.clone(),
        Method::GET,
        &format!("/api/admin/tenants/{TENANT_A}/providers"),
        &[],
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // A safe https write succeeds; POST /test reaches the stub and audits.
    let (status, body) = admin_send(
        state.clone(),
        Method::PUT,
        &path,
        &headers,
        Some(json!({
            "provider": "openai",
            "protocol": "openai",
            "base_url": "https://api.example.com/v1",
            "default_model": "m",
            "api_key": "sk-test"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    // Non-secret params such as max_tokens are accepted; secret-shaped keys and invalid knobs
    // are refused at PUT.
    let params_path = format!("/api/admin/tenants/{TENANT_A}/providers/paramscheck");
    let (status, body) = admin_send(
        state.clone(),
        Method::PUT,
        &params_path,
        &headers,
        Some(json!({
            "provider": "openai",
            "protocol": "openai",
            "base_url": "https://api.example.com/v1",
            "default_model": "m",
            "params": {"max_tokens": 512, "timeout": 5, "max_concurrent": 1},
            "api_key": "sk-params"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    for bad_params in [
        json!({"api_key": "x"}),
        json!({"timeout": 0}),
        json!({"max_concurrent": 0}),
    ] {
        let (status, body) = admin_send(
            state.clone(),
            Method::PUT,
            &params_path,
            &headers,
            Some(json!({
                "provider": "openai",
                "protocol": "openai",
                "base_url": "https://api.example.com/v1",
                "default_model": "m",
                "params": bad_params
            })),
        )
        .await;
        assert_eq!(
            status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "{bad_params}: {body}"
        );
    }
    let (addr, stub) = spawn_openai_stub(None, false).await;
    seed_provider(
        &db.pool,
        TENANT_A,
        "testable",
        "openai",
        "openai",
        &format!("http://{addr}/v1"),
        "byo-model",
        &["byo-model"],
        Some("sk-test"),
        true,
    )
    .await;
    let (status, tested) = admin_send(
        state,
        Method::POST,
        &format!("/api/admin/tenants/{TENANT_A}/providers/testable/test"),
        &headers,
        Some(json!({"model": "byo-model"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{tested}");
    assert_eq!(tested["ok"], json!(true));
    assert_eq!(tested["status"], json!(200));
    assert!(tested["latency_ms"].is_number());
    assert!(tested["error"].is_null());
    assert_eq!(stub.hits.lock().expect("hits").len(), 1);
    let audits: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM tenant_provider_audit WHERE action = 'provider_test'",
    )
    .fetch_one(&db.pool)
    .await
    .expect("audit count");
    assert_eq!(audits, 1);
}

/// @verify=IRDEF.8
#[tokio::test]
async fn provider_put_refuses_secret_shaped_header_params() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrate");
    let state = admin_state(db.pool.clone());
    let headers = admin_headers(&["super_admin"], None);
    let path = format!("/api/admin/tenants/{TENANT_A}/providers/secretparams");
    let base = json!({
        "provider": "openai",
        "protocol": "openai",
        "base_url": "https://api.example.com/v1",
        "default_model": "gpt-4.1",
        "api_key": "sk-safe",
    });
    let mut safe = base.clone();
    safe["params"] = json!({"max_tokens": 512, "timeout": 5, "max_concurrent": 1});
    let (status, body) = admin_send(state.clone(), Method::PUT, &path, &headers, Some(safe)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    for key in [
        "x-api-key",
        "X-Api-Key",
        "apikey",
        "bearer",
        "credential",
        "auth",
    ] {
        let mut params = serde_json::Map::new();
        params.insert(key.to_owned(), json!("sk-secret"));
        let mut document = base.clone();
        document["params"] = Value::Object(params);
        let (status, body) =
            admin_send(state.clone(), Method::PUT, &path, &headers, Some(document)).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{key}: {body}");
        let detail = body["detail"].as_str().unwrap_or_default();
        assert!(detail.contains("secret-shaped"), "{key}: {body}");
    }
}

/// @verify=IRDEF.9
#[tokio::test]
async fn policy_put_rejects_a_keyless_credential() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrate");
    let state = admin_state(db.pool.clone());
    let headers = admin_headers(&["super_admin"], None);
    let keyless = seed_provider(
        &db.pool,
        TENANT_A,
        "keyless-policy",
        "openai",
        "openai",
        "https://api.example.com/v1",
        "gpt-4.1",
        &["gpt-4.1"],
        None,
        true,
    )
    .await;
    let doc = json!({
        "schema": 1,
        "setup": "byo",
        "byo_mode": "byo_required",
        "tiers": {"medium": [{
            "target": {"kind": "byo", "provider": "openai", "credential_id": keyless},
            "model": "gpt-4.1"
        }]}
    });
    let path = format!("/api/admin/tenants/{TENANT_A}/inference-policy");
    let (status, body) = admin_send(state.clone(), Method::PUT, &path, &headers, Some(doc)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(body["error"], "policy_invalid");
    let violations = body["violations"].as_array().expect("violations");
    assert!(
        violations.iter().any(|violation| {
            violation["path"] == "tiers.medium.0.target.credential_id"
                && violation["code"] == "credential_key_missing"
        }),
        "{body}"
    );

    // The same policy with a key-bearing credential is accepted.
    let keyed = seed_provider(
        &db.pool,
        TENANT_A,
        "keyed-policy",
        "openai",
        "openai",
        "https://api.example.com/v1",
        "gpt-4.1",
        &["gpt-4.1"],
        Some("sk-keyed"),
        true,
    )
    .await;
    let doc = json!({
        "schema": 1,
        "setup": "byo",
        "byo_mode": "byo_required",
        "tiers": {"medium": [{
            "target": {"kind": "byo", "provider": "openai", "credential_id": keyed},
            "model": "gpt-4.1"
        }]}
    });
    let (status, body) = admin_send(state, Method::PUT, &path, &headers, Some(doc)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

/// @verify=IRDEF.10
#[tokio::test]
async fn policy_failover_cost_events_carry_per_attempt_hop_attribution() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrate");
    let (fail_addr, fail_stub) = spawn_openai_stub(Some(500), false).await;
    let (ok_addr, ok_stub) = spawn_openai_stub(None, false).await;
    let fail_id = seed_provider(
        &db.pool,
        TENANT_A,
        "failing",
        "openai",
        "openai",
        &format!("http://{fail_addr}/v1"),
        "byo-model",
        &["byo-model"],
        Some("sk-fail"),
        true,
    )
    .await;
    let ok_id = seed_provider(
        &db.pool,
        TENANT_A,
        "working",
        "openai",
        "openai",
        &format!("http://{ok_addr}/v1"),
        "byo-model",
        &["byo-model"],
        Some("sk-ok"),
        true,
    )
    .await;
    let doc = json!({
        "schema": 1,
        "setup": "byo",
        "byo_mode": "byo_required",
        "tiers": {"medium": [
            {
                "target": {"kind": "byo", "provider": "openai", "credential_id": fail_id},
                "model": "byo-model",
                "failover_on_error": true,
            },
            {
                "target": {"kind": "byo", "provider": "openai", "credential_id": ok_id},
                "model": "byo-model",
                "failover_on_error": true,
            }
        ]}
    });
    seed_policy(&db.pool, TENANT_A, doc).await;
    let licence = licence_stub(TENANT_A.to_owned()).await;
    let recorder = Arc::new(Recorder::default());
    let state = dispatch_state(
        db.pool.clone(),
        EMPTY_CATALOG,
        Some(format!("http://{licence}/license/introspect")),
        Arc::clone(&recorder),
    );
    let (status, body, _) = post_chat(
        state,
        TOKEN,
        json!({
            "model": "tier-medium",
            "messages": [{"role": "user", "content": "hi"}],
            "max_tokens": 8
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(fail_stub.hits.lock().expect("hits").len(), 1);
    assert_eq!(ok_stub.hits.lock().expect("hits").len(), 1);
    {
        let events = recorder.0.lock().expect("recorder");
        assert_eq!(events.len(), 2, "one cost event per attempt");
        for (event, (index, reason)) in events.iter().zip([(0, "first"), (1, "failover_error")]) {
            let usage_extra: Value =
                serde_json::from_str(event.usage_extra.as_deref().expect("usage_extra"))
                    .expect("usage_extra json");
            assert_eq!(usage_extra["hop_index"], index, "{usage_extra}");
            assert_eq!(usage_extra["hop_reason"], reason, "{usage_extra}");
        }
    }
    let row: Value =
        sqlx::query_scalar("SELECT to_jsonb(t) FROM inference_call t ORDER BY id DESC LIMIT 1")
            .fetch_one(&db.pool)
            .await
            .expect("ledger row");
    assert_eq!(row["hop_index"], 1);
    assert_eq!(row["hop_reason"], "failover_error");
}

/// @verify=BYO.6
#[tokio::test]
async fn byo_provider_cache_clears_on_policy_epoch_and_cross_tenant_dispatch_fails() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrate");
    let (first_addr, first_stub) = spawn_openai_stub(None, false).await;
    let (second_addr, second_stub) = spawn_openai_stub(None, false).await;
    let cid = seed_provider(
        &db.pool,
        TENANT_A,
        "rotating",
        "openai",
        "openai",
        &format!("http://{first_addr}/v1"),
        "byo-model",
        &["byo-model"],
        Some("sk-rotate"),
        true,
    )
    .await;
    seed_policy(&db.pool, TENANT_A, byo_doc(cid, "openai", "byo-model")).await;
    let licence = licence_stub(TENANT_A.to_owned()).await;
    let config = config_with(Some(&format!("http://{licence}/license/introspect")));
    let catalog = Catalog::from_yaml(EMPTY_CATALOG).expect("catalog");
    let policies = Arc::new(PolicyStore::new(
        Some(db.pool.clone()),
        Duration::from_secs(15),
    ));
    let store = Arc::new(TenantProviderStore::new(
        Some(db.pool.clone()),
        Some(sealer()),
        Duration::from_secs(300),
        Duration::from_secs(1),
    ));
    tokio::spawn(Arc::clone(&store).run_epoch_poller(Duration::from_millis(30)));
    let router = RouterService::new(catalog, Duration::from_secs(1))
        .expect("router")
        .with_tenant_providers(Arc::clone(&store));
    let state = AppState::with_deps(
        config,
        router,
        AppDeps {
            ledger: Some(db.pool.clone()),
            budget: Arc::new(AllowAllGate),
            cost: Arc::new(Recorder::default()),
            policy: policies,
            ..AppDeps::default()
        },
    );
    let body = json!({"model": "tier-medium", "messages": [{"role": "user", "content": "hi"}]});
    let (status, _, _) = post_chat(state.clone(), TOKEN, body.clone()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(first_stub.hits.lock().expect("hits").len(), 1);
    assert_eq!(second_stub.hits.lock().expect("hits").len(), 0);
    // Update the base URL and bump the shared epoch; the poller must clear the cached provider.
    sqlx::query("UPDATE tenant_provider SET base_url = $1 WHERE id = $2")
        .bind(format!("http://{second_addr}/v1"))
        .bind(cid)
        .execute(&db.pool)
        .await
        .expect("update base_url");
    sqlx::query("UPDATE policy_epoch SET epoch = epoch + 1 WHERE id = 1")
        .execute(&db.pool)
        .await
        .expect("bump epoch");
    let deadline = tokio::time::Instant::now() + Duration::from_secs(3);
    loop {
        let (status, _, _) = post_chat(state.clone(), TOKEN, body.clone()).await;
        assert_eq!(status, StatusCode::OK);
        if !second_stub.hits.lock().expect("hits").is_empty() {
            break;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "the epoch poller did not clear the cached BYO provider"
        );
        tokio::time::sleep(Duration::from_millis(40)).await;
    }

    // A credential owned by another tenant is refused at dispatch (stored document bypassing
    // admin validation cannot use it).
    let (foreign_addr, foreign_stub) = spawn_openai_stub(None, false).await;
    let foreign_id = seed_provider(
        &db.pool,
        TENANT_B,
        "foreign",
        "openai",
        "openai",
        &format!("http://{foreign_addr}/v1"),
        "byo-model",
        &["byo-model"],
        Some("sk-foreign"),
        true,
    )
    .await;
    seed_policy(
        &db.pool,
        TENANT_A,
        byo_doc(foreign_id, "openai", "byo-model"),
    )
    .await;
    let policies = Arc::new(PolicyStore::new(
        Some(db.pool.clone()),
        Duration::from_secs(15),
    ));
    let router = RouterService::new(
        Catalog::from_yaml(EMPTY_CATALOG).expect("catalog"),
        Duration::from_secs(1),
    )
    .expect("router")
    .with_tenant_providers(Arc::new(TenantProviderStore::new(
        Some(db.pool.clone()),
        Some(sealer()),
        Duration::from_secs(15),
        Duration::from_secs(1),
    )));
    let state = AppState::with_deps(
        config_with(Some(&format!("http://{licence}/license/introspect"))),
        router,
        AppDeps {
            ledger: Some(db.pool.clone()),
            budget: Arc::new(AllowAllGate),
            cost: Arc::new(Recorder::default()),
            policy: policies,
            ..AppDeps::default()
        },
    );
    let (status, refusal, _) = post_chat(state, TOKEN, body).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{refusal}");
    assert!(
        refusal.to_string().contains("not found for this tenant"),
        "{refusal}"
    );
    assert_eq!(foreign_stub.hits.lock().expect("hits").len(), 0);

    // Runtime platform_only drops a BYO hop even for a stored document that bypassed validation.
    seed_policy(
        &db.pool,
        TENANT_A,
        json!({
            "schema": 1,
            "setup": "local",
            "byo_mode": "platform_only",
            "tiers": {"medium": [{
                "target": {"kind": "byo", "provider": "openai", "credential_id": foreign_id},
                "model": "byo-model"
            }]}
        }),
    )
    .await;
    let state = dispatch_state(
        db.pool.clone(),
        EMPTY_CATALOG,
        Some(format!("http://{licence}/license/introspect")),
        Arc::new(Recorder::default()),
    );
    let (status, refusal, _) = post_chat(
        state,
        TOKEN,
        json!({"model": "tier-medium", "messages": [{"role": "user", "content": "hi"}]}),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refusal}");
    assert_eq!(foreign_stub.hits.lock().expect("hits").len(), 0);
}

// ── P5: ledger, metering and contract ───────────────────────────────────────────────────────

/// @verify=BYO.11
#[tokio::test]
async fn a_byo_call_records_tenant_key_owner_identity_and_zero_platform_charge() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrate");
    let (addr, _stub) = spawn_openai_stub(None, false).await;
    let cid = seed_provider(
        &db.pool,
        TENANT_A,
        "golden",
        "openai",
        "openai",
        &format!("http://{addr}/v1"),
        "golden-model",
        &["golden-model"],
        Some("sk-golden"),
        true,
    )
    .await;
    seed_policy(&db.pool, TENANT_A, ledger_policy_doc(cid, "openai")).await;
    let licence = licence_stub(TENANT_A.to_owned()).await;
    let recorder = Arc::new(Recorder::default());
    let state = dispatch_state(
        db.pool.clone(),
        EMPTY_CATALOG,
        Some(format!("http://{licence}/license/introspect")),
        Arc::clone(&recorder),
    );
    let (status, body, _) = post_chat(
        state,
        TOKEN,
        json!({
            "model": "tier-medium",
            "messages": [{"role": "user", "content": "ledger"}],
            "max_tokens": 8
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let identity = format!("byo:{cid}");
    let row: Value =
        sqlx::query_scalar("SELECT to_jsonb(t) FROM inference_call t ORDER BY id DESC LIMIT 1")
            .fetch_one(&db.pool)
            .await
            .expect("ledger row");
    assert_eq!(row["policy_version"], 1);
    assert_eq!(row["llm_setup"], 3);
    assert_eq!(row["key_owner"], "tenant");
    assert_eq!(row["hop_index"], 0);
    assert_eq!(row["hop_reason"], "first");
    assert_eq!(row["served_provider"], identity);
    assert_eq!(row["credential_id"], json!(cid));
    assert_eq!(row["status"], "ok");

    let events = recorder.0.lock().expect("recorder");
    assert_eq!(events.len(), 1);
    let event = &events[0];
    assert_eq!(event.provider, identity);
    assert_eq!(
        event.cost_usd, "0.00000000",
        "BYO is tenant-paid, not platform-charged"
    );
    let usage_extra: Value =
        serde_json::from_str(event.usage_extra.as_deref().expect("usage_extra")).expect("json");
    assert_eq!(usage_extra["setup"], 3);
    assert_eq!(usage_extra["key_owner"], "tenant");
    assert_eq!(usage_extra["byo"], 1);
    assert_eq!(usage_extra["provider_identity"], identity);
    assert_eq!(usage_extra["policy_version"], 1);
    assert_eq!(usage_extra["hop_index"], 0);
    assert_eq!(usage_extra["hop_reason"], "first");
    assert!(Uuid::parse_str(usage_extra["chain_id"].as_str().expect("chain")).is_ok());
}

/// @verify=BYO.12
#[tokio::test]
async fn tenant_provider_migration_constraints_and_contract_lock_are_covered() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrate");
    // The key_owner constraint accepts tenant and refuses the old writer spelling.
    let ok = sqlx::query(
        "INSERT INTO inference_call (requested_model, request_sha256, latency_ms, status, key_owner, llm_setup)
         VALUES ('m', repeat('a', 64), 1, 'ok', 'tenant', 3)",
    )
    .execute(&db.pool)
    .await;
    assert!(ok.is_ok(), "{ok:?}");
    let bad = sqlx::query(
        "INSERT INTO inference_call (requested_model, request_sha256, latency_ms, status, key_owner)
         VALUES ('m', repeat('b', 64), 1, 'ok', 'byo')",
    )
    .execute(&db.pool)
    .await;
    assert!(bad.is_err(), "key_owner='byo' must be refused");
    // The protocol and service-kind vocabularies are enforced.
    let tenant = Uuid::parse_str(TENANT_A).expect("tenant");
    for (service, protocol, models, params) in [
        ("other", "openai", "[]", "{}"),
        ("llm", "grpc", "[]", "{}"),
        ("llm", "openai", "{}", "{}"),
        ("llm", "openai", "[]", "[]"),
    ] {
        let rejected = sqlx::query(
            "INSERT INTO tenant_provider
                (id, tenant_id, service_kind, name, provider, protocol, base_url, default_model, models, params)
             VALUES ($1, $2, $3, $4, 'openai', $5, 'https://api.example.com', 'm',
                     $6::jsonb, $7::jsonb)",
        )
        .bind(Uuid::now_v7())
        .bind(tenant)
        .bind(service)
        .bind(format!("bad-{service}-{protocol}"))
        .bind(protocol)
        .bind(models)
        .bind(params)
        .execute(&db.pool)
        .await;
        assert!(
            rejected.is_err(),
            "row ({service}, {protocol}, {models}, {params}) must be refused"
        );
    }
    // The key triple is all-or-nothing.
    let half_key = sqlx::query(
        "INSERT INTO tenant_provider
            (id, tenant_id, service_kind, name, provider, protocol, base_url, default_model)
         VALUES ($1, $2, 'llm', 'half', 'openai', 'openai', 'https://api.example.com', 'm')",
    )
    .bind(Uuid::now_v7())
    .bind(tenant)
    .execute(&db.pool)
    .await;
    assert!(half_key.is_ok());
    let unpaired = sqlx::query(
        "UPDATE tenant_provider SET api_key_ciphertext = '\\x0102'::bytea WHERE name = 'half'",
    )
    .execute(&db.pool)
    .await;
    assert!(
        unpaired.is_err(),
        "ciphertext without key_id/fingerprint must be refused"
    );
    // Duplicate (tenant_id, name) is refused.
    let duplicate = sqlx::query(
        "INSERT INTO tenant_provider
            (id, tenant_id, service_kind, name, provider, protocol, base_url, default_model)
         VALUES ($1, $2, 'llm', 'half', 'openai', 'openai', 'https://api.example.com', 'm')",
    )
    .bind(Uuid::now_v7())
    .bind(tenant)
    .execute(&db.pool)
    .await;
    assert!(
        duplicate.is_err(),
        "tenant provider names are unique per tenant"
    );

    // --check-lock compares the served document to the committed lock.
    let served = serde_json::to_value(conveyor_inference_router::router::openapi())
        .expect("openapi serialises");
    conveyor_inference_router::contract::check(&served, conveyor_inference_router::router::ROUTES)
        .expect("the contract lock matches the served document");
}
