//! `byo_mode` is retired from the inference router: no canonical policy contains it, and a
//! legacy stored document carrying it still parses and comes back from admin read-back without it.

use crate::common;

use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use conveyor_auth::jwks::{FetchFuture, JwksSource};
use conveyor_inference_router::admin_auth::AdminVerifier;
use conveyor_inference_router::admin_policy::{self, CredentialMap, validate_with};
use conveyor_inference_router::catalog::Catalog;
use conveyor_inference_router::config::Config;
use conveyor_inference_router::policy::PolicyStore;
use conveyor_inference_router::routing::RouterService;
use conveyor_inference_router::state::{AppDeps, AppState};
use jsonwebtoken::jwk::JwkSet;
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

const ISSUER: &str = "https://auth.example.test/realms/portal";
const SA_URL: &str = "https://auth.example.test/realms/portal/certs";
const USER_URL: &str = "https://portal.example.test/realms/portal/certs";
const SA_KID: &str = "sa-kid";
const USER_KID: &str = "user-kid";
const SA_AZP: &str = "provisioning-sa";
const FIXTURE: &str = include_str!("fixtures/admin-test-key.jwks.json");
const DER: &[u8] = include_bytes!("fixtures/admin-test-key.der");

const TENANT_A: &str = "7c9e6679-7425-40de-944b-e07fc1f90ae7";

const CATALOG: &str = "providers:
  - name: pgx-local
    enabled: true
    customer_eligible: true
    protocol: openai
    endpoint: http://127.0.0.1:9/v1
    model: local-llm
default_chain: [pgx-local]
";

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

fn config() -> Config {
    Config::from_lookup(|key| match key {
        "INFERENCE_ROUTER_KEYCLOAK_JWKS_URL" => Some(SA_URL.to_owned()),
        "INFERENCE_ROUTER_PORTAL_JWKS_URL" => Some(USER_URL.to_owned()),
        "INFERENCE_ROUTER_ADMIN_AZP_ALLOWLIST" => Some(SA_AZP.to_owned()),
        "INFERENCE_ROUTER_ADMIN_JWT_ISSUERS" => Some(ISSUER.to_owned()),
        "INFERENCE_ROUTER_POLICY_MODE" => Some("store".to_owned()),
        _ => None,
    })
    .expect("config")
}

fn state(config: Config, pool: PgPool) -> AppState {
    let catalog = Catalog::from_yaml(CATALOG).expect("catalog");
    let router = RouterService::new(catalog, Duration::from_secs(1)).expect("router");
    let admin = Arc::new(AdminVerifier::from_config(&config, Arc::new(SlotJwks)));
    let deps = AppDeps {
        ledger: Some(pool),
        ..AppDeps::default()
    };
    AppState::with_admin(config, router, deps, admin)
}

fn encode(kid: &str, claims: &Value) -> String {
    let mut header = Header::new(Algorithm::RS256);
    header.kid = Some(kid.to_owned());
    jsonwebtoken::encode(&header, claims, &EncodingKey::from_rsa_der(DER)).expect("sign")
}

fn admin_headers() -> Vec<(&'static str, String)> {
    let sa = encode(
        SA_KID,
        &json!({"azp": SA_AZP, "sub": "sa-subject", "iss": ISSUER, "exp": 4102444800u64}),
    );
    let user = encode(
        USER_KID,
        &json!({"realm_access": {"roles": ["super_admin"]}, "sub": "human-subject", "iss": ISSUER, "exp": 4102444800u64}),
    );
    vec![
        ("authorization", format!("Bearer {sa}")),
        ("x-forwarded-user-authorization", format!("Bearer {user}")),
    ]
}

fn legacy_doc() -> Value {
    json!({
        "schema": 1,
        "setup": "local",
        "byo_mode": "legacy",
        "tiers": {"medium": [{
            "target": {"kind": "platform", "provider": "pgx-local"},
            "model": "local-llm",
            "failover_on_error": true,
            "failover_on_validation": false
        }]},
        "tier_inheritance": "nearest_larger_then_smaller"
    })
}

#[test]
fn legacy_document_parses_and_canonical_omits_byo_mode() {
    let document = legacy_doc();
    let (parsed, violations) =
        validate_with(&document, &["pgx-local".to_owned()], &CredentialMap::new());
    assert!(violations.is_empty(), "{violations:?}");
    let parsed = parsed.expect("legacy document parses");
    let canonical = parsed.canonical();
    assert!(!canonical.contains("byo_mode"), "{canonical}");
    assert!(canonical.contains("\"setup\":\"local\""), "{canonical}");
}

/// @verify=TSVC.P4.2
#[tokio::test]
async fn legacy_policy_is_normalized() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    let tenant = uuid::Uuid::parse_str(TENANT_A).expect("tenant uuid");
    let document = legacy_doc();
    sqlx::query(
        "INSERT INTO tenant_inference_policy_version
             (tenant_id, version, doc, doc_sha256, actor_kind, actor_ref_hash)
         VALUES ($1, 1, $2, 'test', 'test', 'test')",
    )
    .bind(tenant)
    .bind(&document)
    .execute(&db.pool)
    .await
    .expect("legacy version row");
    sqlx::query("INSERT INTO tenant_inference_policy (tenant_id, active_version) VALUES ($1, 1)")
        .bind(tenant)
        .execute(&db.pool)
        .await
        .expect("active row");

    // The runtime read model parses the legacy document (unknown byo_mode is ignored).
    let store = PolicyStore::new(Some(db.pool.clone()), Duration::from_secs(15));
    let active = store
        .get_active(TENANT_A)
        .await
        .expect("legacy policy parses at runtime");
    assert_eq!(active.version, 1);
    assert_eq!(active.doc.setup, "local");

    // Admin read-back parses and strips byo_mode from the document.
    let state = state(config(), db.pool.clone());
    let path = format!("/api/admin/tenants/{TENANT_A}/inference-policy");
    let mut builder = Request::builder().method(Method::GET).uri(path.as_str());
    for (name, value) in admin_headers() {
        builder = builder.header(name, value);
    }
    let response = conveyor_inference_router::router::router(state)
        .oneshot(builder.body(Body::empty()).expect("request"))
        .await
        .expect("router answers");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    let body: Value = serde_json::from_slice(&bytes).expect("JSON body");
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["active_version"], 1);
    assert_eq!(body["doc"]["setup"], "local");
    assert!(
        body["doc"].get("byo_mode").is_none(),
        "admin read-back must omit byo_mode: {body}"
    );

    // The canonical form used for hashing never contains byo_mode.
    let described = admin_policy::describe(&db.pool, tenant)
        .await
        .expect("describe");
    let normalized = described["doc"].clone();
    assert!(normalized.get("byo_mode").is_none(), "{normalized}");
    let (parsed, violations) =
        validate_with(&document, &["pgx-local".to_owned()], &CredentialMap::new());
    assert!(violations.is_empty(), "{violations:?}");
    assert!(
        !parsed.expect("parsed").canonical().contains("byo_mode"),
        "canonical policy must not contain byo_mode"
    );
}
