//! S13 — the tenant-BYO upstream token path (`conveyor admin upstream-token`).
//!
//! Two shapes share one sealed row: a tenant's own token stored RAW, and a token minted through
//! the licences API stored as the envelope `{token, expires_at, source, licence_id}`. The engine
//! sends `.token` for either. This binary proves the fill writes, rotates and reads back both.

use crate::common;

use axum::response::IntoResponse;
use conveyor_auth::LicenceSyncClient;
use conveyor_domain::TenantId;
use conveyor_server::admin::upstream_tokens::{
    MINTER_NOT_CONFIGURED, MintClients, SESSION_CLIENT_NOT_CONFIGURED, TokenSource,
    UpstreamService, fill,
};
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

/// The two licences clients as the callers pass them.
fn mint_clients<'a>(
    bundle_minter: Option<&'a LicenceSyncClient>,
    session_client: Option<&'a LicenceSyncClient>,
) -> MintClients<'a> {
    MintClients {
        bundle_minter,
        session_client,
        ..Default::default()
    }
}

/// The same fixed test KEK the actions harness seals with (base64 of 32 zero bytes).
const TEST_KEK: &str = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";

/// Set the process-global sealing key exactly once, before any secret is written.
fn init_env() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        // SAFETY: once, before the first secret write; the engine reads the same value.
        unsafe { std::env::set_var("CONVEYOR_SECRET_KEK", TEST_KEK) };
    });
}

/// Restores an environment variable to its previous value on drop, so a panic between the set
/// and the restore cannot leak this test's value into another test in the same binary.
struct EnvRestore {
    key: &'static str,
    previous: Option<String>,
}

impl EnvRestore {
    /// Set `key` to `value`, remembering the previous value for [`Drop`].
    ///
    /// SAFETY: the caller holds `common::STRATA_ENV_LOCK`, so no sibling test in this binary
    /// (`all.rs` compiles `memory_consolidate.rs` and this module into one process) reads or
    /// writes `key` while the guard is alive.
    fn set(key: &'static str, value: &str) -> EnvRestore {
        let previous = std::env::var(key).ok();
        unsafe { std::env::set_var(key, value) };
        EnvRestore { key, previous }
    }
}

impl Drop for EnvRestore {
    fn drop(&mut self) {
        // SAFETY: the guard is constructed and dropped while `common::STRATA_ENV_LOCK` is held.
        unsafe {
            match &self.previous {
                Some(value) => std::env::set_var(self.key, value),
                None => std::env::remove_var(self.key),
            }
        }
    }
}

async fn tenant(db: &common::TestDb, slug: &str) -> Uuid {
    sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ($1, $1) RETURNING id")
        .bind(slug)
        .fetch_one(&db.super_pool)
        .await
        .expect("insert the tenant")
}

/// Read the sealed secret exactly as the engine does.
async fn open(db: &common::TestDb, tenant: Uuid, name: &str) -> Vec<u8> {
    let tenant_id = TenantId::from_uuid(tenant).expect("tenant");
    let mut tx = store::begin_scoped(&db.runtime, tenant_id)
        .await
        .expect("scoped tx");
    let bytes = store::secret::open_named_tx(&mut tx, tenant_id, name)
        .await
        .expect("open the secret");
    tx.commit().await.expect("commit");
    bytes
}

async fn versions(db: &common::TestDb, tenant: Uuid, name: &str) -> i64 {
    sqlx::query_scalar("SELECT version FROM secret WHERE tenant_id = $1 AND name = $2")
        .bind(tenant)
        .bind(name)
        .fetch_one(&db.super_pool)
        .await
        .expect("the secret row")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_byo_token_is_sealed_raw_and_rotated_in_place() {
    init_env();
    let db = common::TestDb::fresh().await;
    let tenant = tenant(&db, "tok-byo").await;

    let first = fill(
        &db.super_pool,
        MintClients::default(),
        "tok-byo",
        UpstreamService::Inference,
        TokenSource::Byo(b"byo-token-one".to_vec()),
    )
    .await
    .expect("seal the BYO token");
    assert_eq!(first.secret, "llm_medium.token");
    assert_eq!(first.source, "byo");
    assert_eq!(first.expires_at, None);
    assert_eq!(
        open(&db, tenant, "llm_medium.token").await,
        b"byo-token-one"
    );
    assert_eq!(versions(&db, tenant, "llm_medium.token").await, 1);
    let names: Vec<String> =
        sqlx::query_scalar("SELECT name FROM secret WHERE tenant_id = $1 ORDER BY name")
            .bind(tenant)
            .fetch_all(&db.super_pool)
            .await
            .expect("list the tenant's secrets");
    assert_eq!(names, vec!["llm_medium.token".to_owned()]);

    // A second fill is a rotation of the same row, not a second secret.
    let second = fill(
        &db.super_pool,
        MintClients::default(),
        "tok-byo",
        UpstreamService::Inference,
        TokenSource::Byo(b"byo-token-two".to_vec()),
    )
    .await
    .expect("rotate the BYO token");
    assert_eq!(second.source, "byo");
    assert_eq!(
        open(&db, tenant, "llm_medium.token").await,
        b"byo-token-two"
    );
    assert_eq!(versions(&db, tenant, "llm_medium.token").await, 2);
    let rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM secret WHERE tenant_id = $1 AND name = 'llm_medium.token'",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count the secret rows");
    assert_eq!(rows, 1, "a name is one secret, rotated in place");
}

/// A licences stub that answers the declared bundle-token route with one fixed document and
/// records every request it sees.
/// `POST /internal/tenants/{tenant}/bundle-token` is the path `mint_bundle_token` calls
/// (crates/auth/src/licence.rs); every other method or path is 404, never a catch-all.
async fn licences_stub() -> (String, std::sync::Arc<std::sync::Mutex<Vec<String>>>) {
    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let record = seen.clone();
    let app = axum::Router::new()
        .route(
            "/internal/tenants/{tenant}/bundle-token",
            axum::routing::post(move |req: axum::extract::Request| {
                let record = record.clone();
                async move {
                    record
                        .lock()
                        .expect("lock")
                        .push(format!("{} {}", req.method(), req.uri()));
                    axum::Json(json!({
                        "token": "minted-token-abc",
                        "expires_at": "2026-11-10T12:00:00Z",
                        "tenant_id": "ignored",
                        "bundle": "conveyor",
                        "app": "laya",
                        "license_id": "lic-1",
                        "token_id": "tok-1"
                    }))
                }
            }),
        )
        .fallback(|| async { axum::http::StatusCode::NOT_FOUND });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the licences stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, seen)
}

/// @verify=IMG.P1.3 — a bundle-held app keeps the bundle-token mint and never reads the active
/// standalone licence.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_minted_token_is_sealed_as_the_envelope() {
    init_env();
    let db = common::TestDb::fresh().await;
    let tenant = tenant(&db, "tok-mint").await;
    let (base, seen) = licences_stub().await;
    let client = LicenceSyncClient::new(&base).expect("licences client");

    let filled = fill(
        &db.super_pool,
        mint_clients(Some(&client), None),
        "tok-mint",
        UpstreamService::Laya,
        TokenSource::Mint,
    )
    .await
    .expect("mint the token");
    assert_eq!(filled.secret, "decision_model.token");
    assert_eq!(filled.source, "licences");
    assert_eq!(filled.expires_at.as_deref(), Some("2026-11-10T12:00:00Z"));

    let bytes = open(&db, tenant, "decision_model.token").await;
    let names: Vec<String> =
        sqlx::query_scalar("SELECT name FROM secret WHERE tenant_id = $1 ORDER BY name")
            .bind(tenant)
            .fetch_all(&db.super_pool)
            .await
            .expect("list the tenant's secrets");
    assert_eq!(names, vec!["decision_model.token".to_owned()]);
    let envelope: Value = serde_json::from_slice(&bytes).expect("the envelope is JSON");
    assert_eq!(envelope["token"], "minted-token-abc");
    assert_eq!(envelope["expires_at"], "2026-11-10T12:00:00Z");
    assert_eq!(envelope["source"], "licences");
    assert_eq!(envelope["licence_id"], "lic-1");

    // A bundle-held app keeps the bundle-token mint and never reads a standalone licence.
    let calls = seen.lock().expect("lock").clone();
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert!(
        calls[0].contains("/bundle-token") && calls[0].contains("app=laya"),
        "the bundle-token mint presents the service's app: {calls:?}"
    );
    assert!(
        !calls.iter().any(|call| call.contains("/licenses/active")),
        "the bundle-held service never uses the active-licence route: {calls:?}"
    );
}

/// An explicit fill writes the minted envelope to the canonical llm_medium.token row only and
/// reports it without the token. The legacy alias rows (inference.token / llm.token) are dropped
/// by migration 0267 and are never created.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fill_writes_only_the_canonical_secret_row_for_inference() {
    init_env();
    let db = common::TestDb::fresh().await;
    let tenant = tenant(&db, "tok-fill-canonical").await;
    let (base, seen) = licences_stub().await;
    let client = LicenceSyncClient::new(&base).expect("licences client");

    let filled = fill(
        &db.super_pool,
        mint_clients(Some(&client), None),
        "tok-fill-canonical",
        UpstreamService::Inference,
        TokenSource::Mint,
    )
    .await
    .expect("mint inference");
    assert_eq!(filled.secret, "llm_medium.token");
    assert_eq!(filled.secrets, vec!["llm_medium.token"]);
    assert_eq!(filled.source, "licences");
    let bytes = open(&db, tenant, "llm_medium.token").await;
    let envelope: Value = serde_json::from_slice(&bytes).expect("the envelope is JSON");
    assert_eq!(envelope["token"], "minted-token-abc");
    assert_eq!(envelope["source"], "licences");
    assert_eq!(versions(&db, tenant, "llm_medium.token").await, 1);
    let names: Vec<String> =
        sqlx::query_scalar("SELECT name FROM secret WHERE tenant_id = $1 ORDER BY name")
            .bind(tenant)
            .fetch_all(&db.super_pool)
            .await
            .expect("list the tenant's secrets");
    assert_eq!(
        names,
        vec!["llm_medium.token".to_owned()],
        "the fill never creates a legacy alias row"
    );
    let calls = seen.lock().expect("lock").clone();
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert!(
        calls[0].contains("/bundle-token") && calls[0].contains("app=inference-router"),
        "one mint fills the canonical row: {calls:?}"
    );
    let report = format!("{filled:?}");
    assert!(!report.contains("minted-token-abc"), "{report}");
}

/// @verify=IMG.P1.1 — the image_gen mint reads the tenant's active conveyor licence and mints on
/// it through the session client, never through bundle-token.
/// @verify=IMG.P4.1 — the mint seals the bearer `media.generate_image` sends through its row;
/// the live 512x512 receipt through the public row is recorded on #2441.
///
/// The image host's public `/image-gen/` gate admits only the `conveyor` app, which is a
/// standalone provisioned licence (not a bundle member). Its mint reads the active licence as
/// the session client and mints on it (`POST /licenses/{id}/tokens`), never on bundle-token; the
/// sealed `image_gen.token` is the `<service>.token` the engine reads for the tenant's row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_image_gen_token_mints_on_the_conveyor_app_and_seals_under_its_own_name() {
    init_env();
    let db = common::TestDb::fresh().await;
    let tenant = tenant(&db, "tok-image-gen").await;

    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let record = seen.clone();
    let app = axum::Router::new().fallback(move |req: axum::extract::Request| {
        let record = record.clone();
        async move {
            let line = format!("{} {}", req.method(), req.uri());
            record.lock().expect("lock").push(line);
            let body = if req.uri().path().ends_with("/licenses/active") {
                json!({
                    "active": true,
                    "status": "active",
                    "license_id": "lic-conveyor",
                    "expires_at": "2030-01-01T00:00:00Z"
                })
            } else {
                json!({
                    "token_id": "tok-img",
                    "license_id": "lic-conveyor",
                    "token": "minted-image-token",
                    "token_type": "api",
                    "created_at": "2026-12-15T00:00:00Z",
                    "expires_at": "2026-12-16T00:00:00Z",
                    "long_lived_owner": null
                })
            };
            axum::Json(body).into_response()
        }
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the licences stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    let client = LicenceSyncClient::new(&base).expect("licences client");

    let filled = fill(
        &db.super_pool,
        mint_clients(None, Some(&client)),
        "tok-image-gen",
        UpstreamService::ImageGen,
        TokenSource::Mint,
    )
    .await
    .expect("mint the image_gen token");

    assert_eq!(filled.secret, "image_gen.token");
    assert_eq!(filled.source, "licences");
    assert_eq!(filled.expires_at.as_deref(), Some("2026-12-16T00:00:00Z"));
    let calls = seen.lock().expect("lock").clone();
    assert_eq!(calls.len(), 2, "{calls:?}");
    assert!(
        calls.iter().any(|call| call.starts_with("GET ")
            && call.contains("/licenses/active")
            && call.contains("app_key=conveyor")),
        "the mint reads the active conveyor licence: {calls:?}"
    );
    assert!(
        calls.iter().any(|call| call.starts_with("POST ")
            && call.contains("/licenses/lic-conveyor/tokens")
            && call.contains("expires_days=1")),
        "the mint posts to the licence-token route for a one-day token: {calls:?}"
    );
    assert!(
        !calls.iter().any(|call| call.contains("/bundle-token")),
        "image_gen is never minted through bundle-token: {calls:?}"
    );

    let bytes = open(&db, tenant, "image_gen.token").await;
    let envelope: Value = serde_json::from_slice(&bytes).expect("the envelope is JSON");
    assert_eq!(envelope["token"], "minted-image-token");
    assert_eq!(envelope["source"], "licences");
    assert_eq!(envelope["licence_id"], "lic-conveyor");
    let report = format!("{filled:?}");
    assert!(!report.contains("minted-image-token"), "{report}");
}

/// @verify=IMG.P1.2 — a tenant without an active `conveyor` licence is refused in type and no
/// row is written.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_image_gen_mint_without_an_active_conveyor_licence_is_refused_and_writes_nothing() {
    init_env();
    let db = common::TestDb::fresh().await;
    let tenant = tenant(&db, "tok-image-gen-unlicensed").await;

    let app = axum::Router::new()
        .fallback(|| async { axum::Json(json!({"active": false, "status": "unknown"})) });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the licences stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    let client = LicenceSyncClient::new(&base).expect("licences client");

    // An existing row is left untouched: a refused mint neither creates nor rotates it.
    fill(
        &db.super_pool,
        MintClients::default(),
        "tok-image-gen-unlicensed",
        UpstreamService::ImageGen,
        TokenSource::Byo(b"preexisting-image-token".to_vec()),
    )
    .await
    .expect("seed an existing row");
    let before = open(&db, tenant, "image_gen.token").await;
    let before_version = versions(&db, tenant, "image_gen.token").await;

    let error = fill(
        &db.super_pool,
        mint_clients(None, Some(&client)),
        "tok-image-gen-unlicensed",
        UpstreamService::ImageGen,
        TokenSource::Mint,
    )
    .await
    .expect_err("a tenant without an active conveyor licence cannot mint");
    assert!(error.contains("no active"), "{error}");
    assert!(error.contains("conveyor"), "{error}");
    assert_eq!(
        open(&db, tenant, "image_gen.token").await,
        before,
        "a refused mint leaves the existing row byte-identical"
    );
    assert_eq!(
        versions(&db, tenant, "image_gen.token").await,
        before_version,
        "a refused mint does not rotate the existing row"
    );
}

/// An image_gen mint with no session client is refused, names the setting and writes nothing —
/// a configured bundle minter is not a substitute.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_image_gen_mint_without_the_session_client_is_refused() {
    init_env();
    let db = common::TestDb::fresh().await;
    let tenant = tenant(&db, "tok-image-gen-no-session").await;
    let (base, seen) = licences_stub().await;
    let bundle_minter = LicenceSyncClient::new(&base).expect("licences client");

    let error = fill(
        &db.super_pool,
        mint_clients(Some(&bundle_minter), None),
        "tok-image-gen-no-session",
        UpstreamService::ImageGen,
        TokenSource::Mint,
    )
    .await
    .expect_err("a mint with no session client is refused");
    assert_eq!(error, SESSION_CLIENT_NOT_CONFIGURED);
    assert!(
        seen.lock().expect("lock").is_empty(),
        "no HTTP call is made before the refusal"
    );
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM secret WHERE tenant_id = $1")
        .bind(tenant)
        .fetch_one(&db.super_pool)
        .await
        .expect("count the secret rows");
    assert_eq!(rows, 0, "a refused mint writes no secret row");
}

/// #744: the prover's credential is its own secret, under its own name, reported without a value.
///
/// The prover is a separate service with a separate licence (`lean4-prover`), so sealing it must
/// never touch `llm_medium.token` or `decision_model.token` — one service, one secret.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_lean4_token_seals_under_its_own_name() {
    init_env();
    let db = common::TestDb::fresh().await;
    let tenant = tenant(&db, "tok-lean4").await;

    let filled = fill(
        &db.super_pool,
        MintClients::default(),
        "tok-lean4",
        UpstreamService::Lean4,
        TokenSource::Byo(b"byo-lean4-token".to_vec()),
    )
    .await
    .expect("seal the prover's BYO token");

    assert_eq!(filled.secret, "lean4.token");
    assert_eq!(filled.source, "byo");
    assert_eq!(filled.expires_at, None);
    // The report names the secret and its source; the value never appears in it.
    let report = format!("{filled:?}");
    assert!(!report.contains("byo-lean4-token"), "{report}");

    assert_eq!(open(&db, tenant, "lean4.token").await, b"byo-lean4-token");
    // And nothing else was written: a separate service, a separate secret.
    let names: Vec<String> =
        sqlx::query_scalar("SELECT name FROM secret WHERE tenant_id = $1 ORDER BY name")
            .bind(tenant)
            .fetch_all(&db.super_pool)
            .await
            .expect("list the tenant's secrets");
    assert_eq!(names, vec!["lean4.token".to_owned()]);
}

/// A licences stub that refuses the bundle-token route, as it does for an app key it does not
/// know.
async fn refusing_licences_stub() -> String {
    let app = axum::Router::new().fallback(axum::routing::post(|| async {
        (
            axum::http::StatusCode::NOT_FOUND,
            axum::Json(json!({ "detail": "no such app" })),
        )
    }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the refusing licences stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    base
}

/// #744: a mint against an unknown catalogue app fails and writes nothing.
///
/// The default has to be a refusal: a silent success here would seal a token the prover will
/// only ever answer `401` to, and the operator would believe the credential works.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_mint_for_an_unknown_app_fails() {
    init_env();
    let db = common::TestDb::fresh().await;
    let tenant = tenant(&db, "tok-lean4-mint").await;
    let base = refusing_licences_stub().await;
    let client = LicenceSyncClient::new(&base).expect("licences client");

    let error = fill(
        &db.super_pool,
        mint_clients(Some(&client), None),
        "tok-lean4-mint",
        UpstreamService::Lean4,
        TokenSource::Mint,
    )
    .await
    .expect_err("a refused mint is an error, never a sealed token");

    assert!(error.contains("licences mint"), "{error}");
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM secret WHERE tenant_id = $1")
        .bind(tenant)
        .fetch_one(&db.super_pool)
        .await
        .expect("count the secret rows");
    assert_eq!(rows, 0, "a failed mint writes nothing");
}

/// #776: a mint with no minter credential is refused, names the variable, and writes nothing.
///
/// The refusal has to happen before the HTTP call and before the row: falling back to the
/// backend's credential would seal a token the licences service refuses at introspection, and
/// the operator would believe the prover's credential works.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_mint_without_the_minter_credential_is_refused() {
    init_env();
    let db = common::TestDb::fresh().await;
    let tenant = tenant(&db, "tok-no-minter").await;

    let error = fill(
        &db.super_pool,
        MintClients::default(),
        "tok-no-minter",
        UpstreamService::Lean4,
        TokenSource::Mint,
    )
    .await
    .expect_err("a mint with no minter credential is refused");

    assert_eq!(error, MINTER_NOT_CONFIGURED);
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM secret WHERE tenant_id = $1")
        .bind(tenant)
        .fetch_one(&db.super_pool)
        .await
        .expect("count the secret rows");
    assert_eq!(rows, 0, "a refused mint writes no secret row");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unknown_tenant_is_refused_and_writes_nothing() {
    init_env();
    let db = common::TestDb::fresh().await;
    let error = fill(
        &db.super_pool,
        MintClients::default(),
        "no-such-tenant",
        UpstreamService::Laya,
        TokenSource::Byo(b"token".to_vec()),
    )
    .await
    .expect_err("an unknown tenant is refused");
    assert!(error.contains("no tenant"), "{error}");
}

/// Inference and laya manage only their canonical v2 credential row; the legacy alias names are
/// dropped by migration 0267 and every service manages one row.
#[test]
fn canonical_secret_names_are_managed() {
    use conveyor_actions::service_endpoint::service;

    assert_eq!(
        service::credential_name(service::INFERENCE),
        "llm_medium.token",
        "the engine's canonical llm_medium credential name"
    );
    assert_eq!(
        service::credential_name(service::DECISION_MODEL),
        "decision_model.token",
        "the engine's canonical decision_model credential name"
    );
    assert_eq!(
        UpstreamService::Inference.managed_secrets(),
        &["llm_medium.token"][..]
    );
    assert_eq!(
        UpstreamService::Laya.managed_secrets(),
        &["decision_model.token"][..]
    );
    for legacy in ["inference.token", "llm.token", "laya.token"] {
        for service in UpstreamService::ALL {
            assert!(
                !service.managed_secrets().contains(&legacy),
                "{service:?} must not manage the dropped legacy secret {legacy}"
            );
        }
    }
    for service in [
        UpstreamService::Speech,
        UpstreamService::Strata,
        UpstreamService::StrataIngest,
        UpstreamService::Lean4,
        UpstreamService::ImageGen,
        UpstreamService::Tts,
        UpstreamService::Asr,
        UpstreamService::Vlm,
        UpstreamService::Ocr,
    ] {
        assert_eq!(
            service.managed_secrets(),
            &[service.secret()][..],
            "{service:?} owns one sealed row"
        );
    }
    // The canonical names are the engine's `<canonical service>.token` mapping.
    assert_eq!(
        UpstreamService::Inference.managed_secrets()[0],
        service::credential_name(service::INFERENCE)
    );
    assert_eq!(
        UpstreamService::Laya.managed_secrets()[0],
        service::credential_name(service::DECISION_MODEL)
    );
    assert_eq!(
        UpstreamService::Strata.managed_secrets(),
        &["strata_rag.token"][..],
        "the retrieval Strata row is the canonical strata_rag.token row"
    );
    assert_eq!(
        UpstreamService::Strata.managed_secrets()[0],
        service::credential_name("strata_rag")
    );
    assert!(
        !UpstreamService::Strata
            .managed_secrets()
            .contains(&"strata.token"),
        "the legacy strata.token row is never managed"
    );
}

/// @verify=UPSTREAM-REFRESH.P1.1 — the service vocabulary names each sealed secret, app and
/// mint route; the four new service_endpoint rows mint on the active conveyor licence and the
/// legacy `speech` row keeps its own speech token and bundle app.
#[test]
fn each_upstream_names_its_secret_and_app() {
    for (service, secret, app, active) in [
        (UpstreamService::Laya, "decision_model.token", "laya", false),
        (
            UpstreamService::Inference,
            "llm_medium.token",
            "inference-router",
            false,
        ),
        (UpstreamService::Speech, "speech.token", "speech", false),
        (
            UpstreamService::Strata,
            "strata_rag.token",
            "strata-rag",
            false,
        ),
        (
            UpstreamService::StrataIngest,
            "strata_ingest.token",
            "strata-ingest",
            false,
        ),
        (UpstreamService::Lean4, "lean4.token", "lean4-prover", false),
        (
            UpstreamService::ImageGen,
            "image_gen.token",
            "conveyor",
            true,
        ),
        (UpstreamService::Tts, "tts.token", "conveyor", true),
        (UpstreamService::Asr, "asr.token", "conveyor", true),
        (UpstreamService::Vlm, "vlm.token", "conveyor", true),
        (UpstreamService::Ocr, "ocr.token", "conveyor", true),
    ] {
        assert_eq!(service.secret(), secret);
        assert_eq!(service.licences_app(), app);
        assert_eq!(service.uses_active_licence(), active, "{service:?}");
    }
    assert_eq!(
        UpstreamService::ALL,
        [
            UpstreamService::Laya,
            UpstreamService::Inference,
            UpstreamService::Speech,
            UpstreamService::Strata,
            UpstreamService::StrataIngest,
            UpstreamService::Lean4,
            UpstreamService::ImageGen,
            UpstreamService::Tts,
            UpstreamService::Asr,
            UpstreamService::Vlm,
            UpstreamService::Ocr,
        ]
    );
}

/// @verify=TSF2.5.1 — the refresh manages `strata_ingest.token` for app `strata-ingest`.
#[test]
fn strata_ingest_is_managed_by_the_refresh() {
    assert_eq!(
        UpstreamService::StrataIngest.secret(),
        "strata_ingest.token"
    );
    assert_eq!(
        UpstreamService::StrataIngest.managed_secrets(),
        &["strata_ingest.token"][..]
    );
    assert_eq!(
        UpstreamService::StrataIngest.licences_app(),
        "strata-ingest"
    );
    assert!(
        !UpstreamService::StrataIngest.uses_active_licence(),
        "strata-ingest is a bundle-held app, not the standalone conveyor licence"
    );
    assert!(
        UpstreamService::ALL.contains(&UpstreamService::StrataIngest),
        "the refresh loop walks ALL"
    );
}

/// @verify=UPSTREAM-REFRESH.P1.2 — the admin CLI accepts the four new service names and keeps
/// the legacy `speech` name.
#[test]
fn cli_value_names_include_the_new_services() {
    use clap::ValueEnum;
    for (raw, expected) in [
        ("tts", UpstreamService::Tts),
        ("asr", UpstreamService::Asr),
        ("vlm", UpstreamService::Vlm),
        ("ocr", UpstreamService::Ocr),
        ("speech", UpstreamService::Speech),
    ] {
        assert_eq!(
            UpstreamService::from_str(raw, false).expect("a known service name"),
            expected,
            "{raw}"
        );
    }
    assert!(UpstreamService::from_str("not-a-service", false).is_err());
}

/// @verify=UPSTREAM-REFRESH.P1.3 — each service_endpoint secret name (`tts.token`,
/// `asr.token`, `vlm.token`, `ocr.token`) mints on the tenant's active `conveyor` licence and
/// seals under its own name, never through the bundle-token route.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn each_new_service_mints_on_the_active_conveyor_licence_under_its_own_secret() {
    init_env();
    let db = common::TestDb::fresh().await;
    let tenant = tenant(&db, "tok-service-endpoints").await;

    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let record = seen.clone();
    let app = axum::Router::new().fallback(move |req: axum::extract::Request| {
        let record = record.clone();
        async move {
            let line = format!("{} {}", req.method(), req.uri());
            let active = req.uri().path().ends_with("/licenses/active");
            record.lock().expect("lock").push(line);
            let body = if active {
                json!({
                    "active": true,
                    "status": "active",
                    "license_id": "lic-conveyor",
                    "expires_at": "2030-01-01T00:00:00Z"
                })
            } else {
                json!({
                    "token_id": "tok-service",
                    "license_id": "lic-conveyor",
                    "token": "minted-service-token",
                    "token_type": "api",
                    "created_at": "2026-12-18T00:00:00Z",
                    "expires_at": "2026-12-19T00:00:00Z",
                    "long_lived_owner": null
                })
            };
            axum::Json(body)
        }
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the licences stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    let client = LicenceSyncClient::new(&base).expect("licences client");

    for (service, secret) in [
        (UpstreamService::Tts, "tts.token"),
        (UpstreamService::Asr, "asr.token"),
        (UpstreamService::Vlm, "vlm.token"),
        (UpstreamService::Ocr, "ocr.token"),
    ] {
        let before = seen.lock().expect("lock").len();
        let filled = fill(
            &db.super_pool,
            mint_clients(None, Some(&client)),
            "tok-service-endpoints",
            service,
            TokenSource::Mint,
        )
        .await
        .unwrap_or_else(|error| panic!("mint {secret}: {error}"));

        assert_eq!(filled.secret, secret);
        assert_eq!(filled.source, "licences");
        assert_eq!(filled.expires_at.as_deref(), Some("2026-12-19T00:00:00Z"));
        let bytes = open(&db, tenant, secret).await;
        let envelope: Value = serde_json::from_slice(&bytes).expect("the envelope is JSON");
        assert_eq!(envelope["token"], "minted-service-token");
        assert_eq!(envelope["source"], "licences");
        assert_eq!(envelope["licence_id"], "lic-conveyor");

        let calls = seen.lock().expect("lock")[before..].to_vec();
        assert_eq!(calls.len(), 2, "{secret}: {calls:?}");
        assert!(
            calls.iter().any(|call| call.starts_with("GET ")
                && call.contains("/licenses/active")
                && call.contains("app_key=conveyor")),
            "{secret} reads the active conveyor licence: {calls:?}"
        );
        assert!(
            calls.iter().any(|call| call.starts_with("POST ")
                && call.contains("/licenses/lic-conveyor/tokens")
                && call.contains("expires_days=1")),
            "{secret} posts to the licence-token route: {calls:?}"
        );
        assert!(
            !calls.iter().any(|call| call.contains("/bundle-token")),
            "{secret} never uses bundle-token: {calls:?}"
        );
        let report = format!("{filled:?}");
        assert!(!report.contains("minted-service-token"), "{report}");
    }

    let names: Vec<String> =
        sqlx::query_scalar("SELECT name FROM secret WHERE tenant_id = $1 ORDER BY name")
            .bind(tenant)
            .fetch_all(&db.super_pool)
            .await
            .expect("list the tenant's secrets");
    assert_eq!(
        names,
        vec![
            "asr.token".to_owned(),
            "ocr.token".to_owned(),
            "tts.token".to_owned(),
            "vlm.token".to_owned(),
        ]
    );
}

/// The Strata upstream token fills the canonical `strata_rag.token` row that the uniform strata
/// dependency rule reads under the deployment URL.
/// @verify=TSVC1.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn filling_strata_seals_the_canonical_row_and_resolves_its_token() {
    init_env();
    let db = common::TestDb::fresh().await;
    let tenant = tenant(&db, "tok-strata").await;
    let tenant_id = TenantId::from_uuid(tenant).expect("tenant id");

    let filled = fill(
        &db.super_pool,
        MintClients::default(),
        "tok-strata",
        UpstreamService::Strata,
        TokenSource::Byo(b"byo-strata-token".to_vec()),
    )
    .await
    .expect("seal the strata BYO token");

    assert_eq!(filled.secret, "strata_rag.token");
    assert_eq!(filled.secrets, &["strata_rag.token"][..]);
    assert_eq!(filled.source, "byo");
    assert_eq!(
        open(&db, tenant, "strata_rag.token").await,
        b"byo-strata-token"
    );
    let names: Vec<String> =
        sqlx::query_scalar("SELECT name FROM secret WHERE tenant_id = $1 ORDER BY name")
            .bind(tenant)
            .fetch_all(&db.super_pool)
            .await
            .expect("list the tenant's secrets");
    assert_eq!(names, vec!["strata_rag.token".to_owned()]);
    assert!(
        !names.iter().any(|name| name == "strata.token"),
        "the legacy strata.token row is never written"
    );
    let report = format!("{filled:?}");
    assert!(!report.contains("byo-strata-token"), "{report}");

    // A deployment URL plus that canonical tenant secret resolves to the filled token. The lock
    // is shared with `memory_consolidate.rs` because both modules compile into this one binary;
    // the guard restores the previous value even if an assertion panics.
    let env_key = "CONVEYOR_EXTERNAL_STRATA_RAG_URL";
    let _lock = common::STRATA_ENV_LOCK.lock().await;
    let _env = EnvRestore::set(env_key, "https://deployment-rag.example.com:8092");
    let resolved = {
        let mut tx = store::begin_scoped(&db.runtime, tenant_id)
            .await
            .expect("scope the dependency read");
        let dependency =
            conveyor_actions::integrations::strata_dependency::resolve_strata_dependency(
                &mut tx,
                tenant_id,
                conveyor_actions::integrations::strata_dependency::StrataService::Rag,
                None,
            )
            .await;
        let _ = tx.rollback().await;
        dependency
    };
    let dependency =
        resolved.expect("the filled strata_rag.token resolves under the deployment URL");
    assert_eq!(
        dependency.base_url,
        "https://deployment-rag.example.com:8092"
    );
    assert_eq!(dependency.token, "byo-strata-token");
    assert_eq!(
        dependency.token_origin,
        conveyor_actions::integrations::strata_dependency::TokenOrigin::TenantSecret
    );
    assert_eq!(
        dependency.url_origin,
        conveyor_actions::integrations::strata_dependency::UrlOrigin::Environment(env_key)
    );
}
