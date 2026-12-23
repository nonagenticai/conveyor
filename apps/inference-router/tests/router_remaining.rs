//! Remaining inference-router defects (#3102): BYO-served setup attribution after `byo_mode`
//! removal, the versioned KEK ring with lazy re-wrap, and the admin provider test's allowed-model
//! check.

use crate::common;

use std::net::SocketAddr;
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
use conveyor_inference_router::billing::AllowAllGate;
use conveyor_inference_router::catalog::Catalog;
use conveyor_inference_router::config::Config;
use conveyor_inference_router::metering::{CostEvent, CostSink};
use conveyor_inference_router::policy::PolicyStore;
use conveyor_inference_router::provider::{self, BoxFuture};
use conveyor_inference_router::routing::RouterService;
use conveyor_inference_router::state::{AppDeps, AppState};
use conveyor_inference_router::tenant_provider::{
    self, ApiKeyChange, ProviderError, ProviderInput, Sealer, TenantProviderStore,
};
use jsonwebtoken::jwk::JwkSet;
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

const TENANT_A: &str = "7c9e6679-7425-40de-944b-e07fc1f90ae7";
const TOKEN: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

const ISSUER: &str = "https://auth.example.test/realms/portal";
const SA_URL: &str = "https://auth.example.test/realms/portal/certs";
const USER_URL: &str = "https://portal.example.test/realms/portal/certs";
const SA_KID: &str = "sa-kid";
const USER_KID: &str = "user-kid";
const SA_AZP: &str = "provisioning-sa";
const FIXTURE: &str = include_str!("fixtures/admin-test-key.jwks.json");
const DER: &[u8] = include_bytes!("fixtures/admin-test-key.der");

const EMPTY_CATALOG: &str = "providers: []\ndefault_chain: []\n";

const KEK_V1: [u8; 32] = [7u8; 32];
const KEK_V2: [u8; 32] = [9u8; 32];

fn v1_sealer() -> Sealer {
    Sealer::from_bytes(KEK_V1)
}

fn v2_only_sealer() -> Sealer {
    Sealer::from_key_material("kek:v2", KEK_V2, None).expect("kek:v2 is a valid key id")
}

fn rotated_sealer() -> Sealer {
    Sealer::from_key_material("kek:v2", KEK_V2, Some(("kek:v1", KEK_V1)))
        .expect("the v2/v1 ring is valid")
}

fn kek_base64() -> String {
    base64::engine::general_purpose::STANDARD.encode(KEK_V1)
}

fn enable_loopback_hatch() {
    // Test-only hatch: this binary's stubs bind 127.0.0.1; production builds cannot enable it.
    static LOOPBACK_HATCH: std::sync::Once = std::sync::Once::new();
    LOOPBACK_HATCH.call_once(provider::allow_loopback_targets_for_tests);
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
    let catalog = Catalog::from_yaml(EMPTY_CATALOG).expect("catalog");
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

async fn licence_stub(tenant: String) -> SocketAddr {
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
    sealer: Sealer,
) -> AppState {
    let config = config_with(licence.as_deref());
    let catalog = Catalog::from_yaml(catalog_yaml).expect("catalog");
    let policies = Arc::new(PolicyStore::new(
        Some(pool.clone()),
        Duration::from_secs(15),
    ));
    let store = Arc::new(TenantProviderStore::new(
        Some(pool.clone()),
        Some(sealer),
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
            let (cipher, key_id) = v1_sealer().seal(tenant_uuid, key.as_bytes()).expect("seal");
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
}

async fn spawn_openai_stub(fail_status: Option<u16>) -> (SocketAddr, OpenAiStub) {
    enable_loopback_hatch();
    let stub = OpenAiStub {
        hits: Arc::new(Mutex::new(Vec::new())),
        auth: Arc::new(Mutex::new(Vec::new())),
        fail_status,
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
        let model = body
            .get("model")
            .and_then(Value::as_str)
            .unwrap_or("byo-model");
        axum::Json(json!({
            "id": "chatcmpl-stub",
            "model": model,
            "choices": [{
                "index": 0,
                "message": {"role": "assistant", "content": "stub reply"},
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

async fn post_chat(state: AppState, token: &str, body: Value) -> (StatusCode, Value) {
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
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let value = serde_json::from_str(&text).unwrap_or(Value::String(text));
    (status, value)
}

async fn admin_send(
    state: AppState,
    method: Method,
    path: &str,
    headers: &[(&'static str, String)],
    body: Option<Value>,
) -> (StatusCode, Value, Option<String>) {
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
    let classification = response
        .headers()
        .get("x-ir-error-classification")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)
            .unwrap_or(Value::String(String::from_utf8_lossy(&bytes).into_owned()))
    };
    (status, body, classification)
}

// ── P1: BYO-served policy calls record llm_setup 3 ──────────────────────────────────────────

/// @verify=IRX.1
///
/// Post-`byo_mode` spelling: a `setup=local` policy whose only hop is a BYO credential.
#[tokio::test]
async fn local_allowed_byo_only_policy_records_byo_setup() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrate");
    let (addr, stub) = spawn_openai_stub(None).await;
    let credential_id = seed_provider(
        &db.pool,
        TENANT_A,
        "primary",
        "openai",
        "openai",
        &format!("http://{addr}/v1"),
        "byo-model",
        &["byo-model"],
        Some("sk-byo-only"),
        true,
    )
    .await;
    let doc = json!({
        "schema": 1,
        "setup": "local",
        "tiers": {"medium": [{
            "target": {"kind": "byo", "provider": "openai", "credential_id": credential_id},
            "model": "byo-model",
            "failover_on_error": true,
        }]}
    });
    seed_policy(&db.pool, TENANT_A, doc).await;
    let licence = licence_stub(TENANT_A.to_owned()).await;
    let recorder = Arc::new(Recorder::default());
    let state = dispatch_state(
        db.pool.clone(),
        EMPTY_CATALOG,
        Some(format!("http://{licence}/license/introspect")),
        Arc::clone(&recorder),
        v1_sealer(),
    );
    let (status, body) = post_chat(
        state,
        TOKEN,
        json!({"model": "tier-medium", "messages": [{"role": "user", "content": "hi"}], "max_tokens": 8}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(stub.hits.lock().expect("hits").len(), 1);
    assert_eq!(
        stub.auth
            .lock()
            .expect("auth")
            .first()
            .and_then(|value| value.clone()),
        Some("Bearer sk-byo-only".to_owned())
    );
    let row: Value =
        sqlx::query_scalar("SELECT to_jsonb(t) FROM inference_call t ORDER BY id DESC LIMIT 1")
            .fetch_one(&db.pool)
            .await
            .expect("ledger row");
    assert_eq!(row["llm_setup"], 3, "{row}");
    assert_eq!(row["key_owner"], "tenant", "{row}");
    assert_eq!(row["hop_index"], 0, "{row}");
    assert_eq!(row["hop_reason"], "first", "{row}");
    assert_eq!(row["policy_version"], 1, "{row}");
    assert_eq!(row["credential_id"], json!(credential_id), "{row}");

    let events = recorder.0.lock().expect("recorder");
    assert_eq!(events.len(), 1, "one cost event for the served hop");
    let usage_extra: Value =
        serde_json::from_str(events[0].usage_extra.as_deref().expect("usage_extra"))
            .expect("usage_extra json");
    assert_eq!(usage_extra["setup"], 3, "{usage_extra}");
    assert_eq!(usage_extra["key_owner"], "tenant", "{usage_extra}");
    assert_eq!(usage_extra["byo"], 1, "{usage_extra}");
}

/// @verify=IRX.2
///
/// Post-`byo_mode` spelling: a `setup=local` mixed policy whose medium tier lists a failing
/// platform hop followed by a BYO credential.
#[tokio::test]
async fn local_allowed_failover_to_byo_records_byo_setup() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrate");
    let (fail_addr, fail_stub) = spawn_openai_stub(Some(500)).await;
    let (ok_addr, ok_stub) = spawn_openai_stub(None).await;
    let credential_id = seed_provider(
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
    let catalog = format!(
        "providers:\n  - name: platform\n    enabled: true\n    customer_eligible: true\n    protocol: openai\n    endpoint: http://{fail_addr}/v1\n    model: local-llm\n    model_aliases:\n      local-llm: local-llm\ndefault_chain: [platform]\n"
    );
    let doc = json!({
        "schema": 1,
        "setup": "local",
        "tiers": {"medium": [
            {
                "target": {"kind": "platform", "provider": "platform"},
                "model": "local-llm",
                "failover_on_error": true,
            },
            {
                "target": {"kind": "byo", "provider": "openai", "credential_id": credential_id},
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
        &catalog,
        Some(format!("http://{licence}/license/introspect")),
        Arc::clone(&recorder),
        v1_sealer(),
    );
    let (status, body) = post_chat(
        state,
        TOKEN,
        json!({"model": "tier-medium", "messages": [{"role": "user", "content": "hi"}], "max_tokens": 8}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(fail_stub.hits.lock().expect("hits").len(), 1);
    assert_eq!(ok_stub.hits.lock().expect("hits").len(), 1);
    let row: Value =
        sqlx::query_scalar("SELECT to_jsonb(t) FROM inference_call t ORDER BY id DESC LIMIT 1")
            .fetch_one(&db.pool)
            .await
            .expect("ledger row");
    assert_eq!(row["llm_setup"], 3, "{row}");
    assert_eq!(row["key_owner"], "tenant", "{row}");
    assert_eq!(row["hop_index"], 1, "{row}");
    assert_eq!(row["hop_reason"], "failover_error", "{row}");
    assert_eq!(row["credential_id"], json!(credential_id), "{row}");

    let events = recorder.0.lock().expect("recorder");
    assert_eq!(events.len(), 2, "one cost event per attempt");
    let failed: Value =
        serde_json::from_str(events[0].usage_extra.as_deref().expect("usage_extra"))
            .expect("usage_extra json");
    assert_eq!(failed["hop_index"], 0, "{failed}");
    assert_eq!(failed["hop_reason"], "first", "{failed}");
    assert_eq!(failed["key_owner"], "platform", "{failed}");
    let served: Value =
        serde_json::from_str(events[1].usage_extra.as_deref().expect("usage_extra"))
            .expect("usage_extra json");
    assert_eq!(served["setup"], 3, "{served}");
    assert_eq!(served["key_owner"], "tenant", "{served}");
    assert_eq!(served["byo"], 1, "{served}");
    assert_eq!(served["hop_index"], 1, "{served}");
    assert_eq!(served["hop_reason"], "failover_error", "{served}");
}

// ── P2: versioned KEK ring with lazy re-wrap ─────────────────────────────────────────────────

/// @verify=IRX.6 — the config parses a versioned KEK ring (current + previous generation),
/// exposes both to the sealer, and refuses malformed or duplicate key ids at boot.
#[test]
fn secret_kek_rotation_config_parses_current_and_previous() {
    use conveyor_inference_router::config::{ConfigError, SecretKek};

    fn parse_config(pairs: &[(&str, &str)]) -> Result<Config, ConfigError> {
        let map: std::collections::HashMap<String, String> = pairs
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect();
        Config::from_lookup(|key| map.get(key).cloned())
    }

    let old = base64::engine::general_purpose::STANDARD.encode([7u8; 32]);
    let new = base64::engine::general_purpose::STANDARD.encode([9u8; 32]);

    // Default: a single kek:v1 generation, even without a KEK value.
    let defaults = parse_config(&[]).expect("defaults parse");
    assert_eq!(defaults.secret_kek_id, "kek:v1");
    assert_eq!(defaults.secret_kek, None);
    assert_eq!(defaults.secret_kek_previous, None);
    assert_eq!(defaults.secret_kek_previous_id, None);

    let single =
        parse_config(&[("INFERENCE_ROUTER_SECRET_KEK", old.as_str())]).expect("single generation");
    assert_eq!(single.secret_kek_id, "kek:v1");
    assert_eq!(
        single.secret_kek.as_ref().map(SecretKek::expose),
        Some(old.as_str())
    );
    assert!(single.secret_kek_previous.is_none());
    assert!(single.secret_kek_previous_id.is_none());

    // Configured rotation: current kek:v2 plus previous kek:v1, exposed to the sealer.
    let rotated = parse_config(&[
        ("INFERENCE_ROUTER_SECRET_KEK", new.as_str()),
        ("INFERENCE_ROUTER_SECRET_KEK_ID", "kek:v2"),
        ("INFERENCE_ROUTER_SECRET_KEK_PREVIOUS", old.as_str()),
        ("INFERENCE_ROUTER_SECRET_KEK_PREVIOUS_ID", "kek:v1"),
    ])
    .expect("rotation parses");
    assert_eq!(rotated.secret_kek_id, "kek:v2");
    assert_eq!(rotated.secret_kek_previous_id.as_deref(), Some("kek:v1"));
    assert_eq!(
        rotated.secret_kek_previous.as_ref().map(SecretKek::expose),
        Some(old.as_str())
    );
    let sealer = Sealer::from_config(&rotated)
        .expect("sealer builds")
        .expect("sealer present");
    assert_eq!(sealer.current_key_id(), "kek:v2");
    let tenant = Uuid::parse_str("7c9e6679-7425-40de-944b-e07fc1f90ae7").expect("uuid");
    let (ciphertext, key_id) = sealer.seal(tenant, b"sk-rotated").expect("seal");
    assert!(!ciphertext.is_empty());
    assert_eq!(key_id, "kek:v2");

    // Previous id defaults to kek:v1 when the current id moved to kek:v2.
    let default_previous = parse_config(&[
        ("INFERENCE_ROUTER_SECRET_KEK", new.as_str()),
        ("INFERENCE_ROUTER_SECRET_KEK_ID", "kek:v2"),
        ("INFERENCE_ROUTER_SECRET_KEK_PREVIOUS", old.as_str()),
    ])
    .expect("default previous id");
    assert_eq!(
        default_previous.secret_kek_previous_id.as_deref(),
        Some("kek:v1")
    );

    // Malformed and duplicate key ids are refused at parse time.
    assert!(matches!(
        parse_config(&[
            ("INFERENCE_ROUTER_SECRET_KEK", new.as_str()),
            ("INFERENCE_ROUTER_SECRET_KEK_ID", "kek:two"),
        ]),
        Err(ConfigError::InvalidSecretKekKeyId(raw)) if raw == "kek:two"
    ));
    assert!(matches!(
        parse_config(&[
            ("INFERENCE_ROUTER_SECRET_KEK", new.as_str()),
            ("INFERENCE_ROUTER_SECRET_KEK_PREVIOUS", old.as_str()),
            ("INFERENCE_ROUTER_SECRET_KEK_PREVIOUS_ID", "kek:0"),
        ]),
        Err(ConfigError::InvalidSecretKekKeyId(raw)) if raw == "kek:0"
    ));
    assert!(matches!(
        parse_config(&[
            ("INFERENCE_ROUTER_SECRET_KEK", old.as_str()),
            ("INFERENCE_ROUTER_SECRET_KEK_PREVIOUS", old.as_str()),
            ("INFERENCE_ROUTER_SECRET_KEK_PREVIOUS_ID", "kek:v1"),
        ]),
        Err(ConfigError::DuplicateSecretKekKeyId(raw)) if raw == "kek:v1"
    ));
}

/// @verify=IRX.3
#[test]
fn kek_ring_reads_v1_seals_v2_and_retains_v1() {
    let tenant = Uuid::parse_str(TENANT_A).expect("tenant uuid");
    let v1 = v1_sealer();
    let (v1_ciphertext, v1_key_id) = v1.seal(tenant, b"sk-under-v1").expect("seal under v1");
    assert_eq!(v1_key_id, "kek:v1");

    let rotated = rotated_sealer();
    let opened = rotated
        .open(tenant, &v1_ciphertext, &v1_key_id)
        .expect("rotated sealer opens v1");
    assert_eq!(opened, b"sk-under-v1");

    let (v2_ciphertext, v2_key_id) = rotated.seal(tenant, b"sk-under-v2").expect("seal under v2");
    assert_eq!(v2_key_id, "kek:v2");

    // The v2-only sealer opens the new ciphertext; the v1-only sealer keeps opening v1.
    assert_eq!(
        v2_only_sealer()
            .open(tenant, &v2_ciphertext, "kek:v2")
            .expect("v2-only opens v2"),
        b"sk-under-v2"
    );
    assert_eq!(
        v1.open(tenant, &v1_ciphertext, "kek:v1")
            .expect("v1-only retains v1"),
        b"sk-under-v1"
    );
    assert!(matches!(
        v1.open(tenant, &v2_ciphertext, "kek:v2")
            .expect_err("v1-only cannot open v2"),
        ProviderError::UnknownKeyId(id) if id == "kek:v2"
    ));
    assert!(matches!(
        v2_only_sealer()
            .open(tenant, &v1_ciphertext, "kek:v1")
            .expect_err("v2-only cannot open v1"),
        ProviderError::UnknownKeyId(id) if id == "kek:v1"
    ));

    // Malformed and unavailable key ids are typed errors.
    for malformed in ["not-a-kek", "kek:v", "kek:v0", "kek:v01", "kek:vX", "v1"] {
        assert!(
            matches!(
                rotated.open(tenant, &v1_ciphertext, malformed),
                Err(ProviderError::MalformedKeyId(id)) if id == malformed
            ),
            "{malformed} must be malformed"
        );
    }
    assert!(matches!(
        rotated
            .open(tenant, &v1_ciphertext, "kek:v3")
            .expect_err("unknown generation"),
        ProviderError::UnknownKeyId(id) if id == "kek:v3"
    ));

    // A sealer cannot hold the same key id twice.
    assert!(matches!(
        Sealer::from_key_material("kek:v1", KEK_V1, Some(("kek:v1", KEK_V2))),
        Err(ProviderError::Invalid(_))
    ));
}

/// @verify=IRX.4
#[tokio::test]
async fn resolve_lazily_rewraps_old_key_generation() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrate");
    let tenant = Uuid::parse_str(TENANT_A).expect("tenant uuid");
    let id = seed_provider(
        &db.pool,
        TENANT_A,
        "primary",
        "openai",
        "openai",
        "https://api.example.com/v1",
        "byo-model",
        &["byo-model"],
        Some("sk-rewrap"),
        true,
    )
    .await;
    let before = tenant_provider::load_row(&db.pool, tenant, id)
        .await
        .expect("load row")
        .expect("row exists");
    assert_eq!(before.api_key_key_id.as_deref(), Some("kek:v1"));

    let store = TenantProviderStore::new(
        Some(db.pool.clone()),
        Some(rotated_sealer()),
        Duration::from_secs(15),
        Duration::from_secs(1),
    );
    store.resolve(TENANT_A, id).await.expect("resolve");

    let after = tenant_provider::load_row(&db.pool, tenant, id)
        .await
        .expect("load row")
        .expect("row exists");
    assert_eq!(after.api_key_key_id.as_deref(), Some("kek:v2"));
    assert_eq!(after.api_key_fingerprint, before.api_key_fingerprint);
    assert_eq!(
        after.version, before.version,
        "re-wrap must not bump the version"
    );
    assert_ne!(after.api_key_ciphertext, before.api_key_ciphertext);
    let ciphertext = after.api_key_ciphertext.as_ref().expect("ciphertext");
    assert_eq!(
        v2_only_sealer()
            .open(tenant, ciphertext, "kek:v2")
            .expect("v2-only opens the re-wrapped row"),
        b"sk-rewrap"
    );
    let audits: i64 = sqlx::query_scalar("SELECT count(*) FROM tenant_provider_audit")
        .fetch_one(&db.pool)
        .await
        .expect("audit count");
    assert_eq!(audits, 0, "re-wrap must not write an audit row");
}

/// @verify=IRX.5
#[tokio::test]
async fn upsert_keep_lazily_rewraps_old_key_generation() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrate");
    let tenant = Uuid::parse_str(TENANT_A).expect("tenant uuid");
    seed_provider(
        &db.pool,
        TENANT_A,
        "primary",
        "openai",
        "openai",
        "https://api.example.com/v1",
        "byo-model",
        &["byo-model"],
        Some("sk-keep"),
        true,
    )
    .await;
    let before = tenant_provider::load_by_name(&db.pool, tenant, "primary")
        .await
        .expect("load row")
        .expect("row exists");
    assert_eq!(before.api_key_key_id.as_deref(), Some("kek:v1"));
    assert_eq!(
        before.api_key_fingerprint.as_deref(),
        Some(tenant_provider::fingerprint("sk-keep").as_str())
    );

    let actor = tenant_provider::Actor {
        kind: "super_admin".to_owned(),
        ref_hash: "0".repeat(64),
    };
    let input = ProviderInput {
        provider: None,
        protocol: None,
        base_url: None,
        default_model: Some("byo-model-2".to_owned()),
        models: Some(vec!["byo-model-2".to_owned()]),
        params: None,
        enabled: None,
        api_key: Some(ApiKeyChange::Keep),
    };
    let returned = tenant_provider::upsert(
        &db.pool,
        Some(&rotated_sealer()),
        tenant,
        "primary",
        &input,
        &actor,
        &[],
    )
    .await
    .expect("upsert");
    assert_eq!(returned.api_key_key_id.as_deref(), Some("kek:v2"));

    let after = tenant_provider::load_by_name(&db.pool, tenant, "primary")
        .await
        .expect("load row")
        .expect("row exists");
    assert_eq!(after.default_model, "byo-model-2");
    assert_eq!(after.api_key_key_id.as_deref(), Some("kek:v2"));
    assert_eq!(
        after.api_key_fingerprint, before.api_key_fingerprint,
        "fingerprint is unchanged by a re-wrap"
    );
    assert_eq!(after.version, before.version + 1);
    let ciphertext = after.api_key_ciphertext.as_ref().expect("ciphertext");
    assert_eq!(
        v2_only_sealer()
            .open(tenant, ciphertext, "kek:v2")
            .expect("v2-only opens the re-wrapped row"),
        b"sk-keep"
    );
    let audits: i64 = sqlx::query_scalar("SELECT count(*) FROM tenant_provider_audit")
        .fetch_one(&db.pool)
        .await
        .expect("audit count");
    assert_eq!(
        audits, 1,
        "only the provider_update audit row; the re-wrap writes none"
    );
    let action: String = sqlx::query_scalar("SELECT action FROM tenant_provider_audit")
        .fetch_one(&db.pool)
        .await
        .expect("audit action");
    assert_eq!(action, "provider_update");
}

// ── P3: admin provider test honours allowed_models ───────────────────────────────────────────

/// @verify=IRX.7
#[tokio::test]
async fn provider_test_rejects_model_outside_allowed_models() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrate");
    let (addr, stub) = spawn_openai_stub(None).await;
    seed_provider(
        &db.pool,
        TENANT_A,
        "primary",
        "openai",
        "openai",
        &format!("http://{addr}/v1"),
        "byo-model",
        &["byo-model"],
        Some("sk-test"),
        true,
    )
    .await;
    let state = admin_state(db.pool.clone());
    let headers = admin_headers(&["super_admin"], None);
    let path = format!("/api/admin/tenants/{TENANT_A}/providers/primary/test");

    // A model outside the credential's allowed set is refused before decrypting or calling
    // upstream and writes no provider_test audit row.
    let (status, body, classification) = admin_send(
        state.clone(),
        Method::POST,
        &path,
        &headers,
        Some(json!({"model": "other-model"})),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(classification.as_deref(), Some("provider_invalid"));
    assert_eq!(stub.hits.lock().expect("hits").len(), 0);
    let audits: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM tenant_provider_audit WHERE action = 'provider_test'",
    )
    .fetch_one(&db.pool)
    .await
    .expect("audit count");
    assert_eq!(audits, 0);

    // The allowed model still reaches the upstream stub and is audited.
    let (status, body, _) = admin_send(
        state,
        Method::POST,
        &path,
        &headers,
        Some(json!({"model": "byo-model"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["ok"], json!(true));
    assert_eq!(body["status"], json!(200));
    assert_eq!(stub.hits.lock().expect("hits").len(), 1);
    let audits: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM tenant_provider_audit WHERE action = 'provider_test'",
    )
    .fetch_one(&db.pool)
    .await
    .expect("audit count");
    assert_eq!(audits, 1);
}
