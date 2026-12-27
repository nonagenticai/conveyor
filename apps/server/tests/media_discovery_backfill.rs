//! #3655 — the operator backfill command seeds the canonical `media_discovery` BYO row and
//! `media_discovery.token` from an existing sealed `licence.token`. Idempotent; `--dry-run`
//! writes nothing; the token is never printed or logged.

use crate::common;

use conveyor_domain::TenantId;
use conveyor_server::admin::media_discovery_backfill;
use conveyor_store as store;
use uuid::Uuid;

/// The same fixed test KEK the actions harness seals with (base64 of 32 zero bytes).
const TEST_KEK: &str = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";

fn init_env() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        // SAFETY: once, before the first secret write; the engine reads the same value.
        unsafe { std::env::set_var("CONVEYOR_SECRET_KEK", TEST_KEK) };
    });
}

async fn tenant(db: &common::TestDb, slug: &str) -> Uuid {
    sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ($1, $1) RETURNING id")
        .bind(slug)
        .fetch_one(&db.super_pool)
        .await
        .expect("insert the tenant")
}

async fn seal(db: &common::TestDb, tenant_id: Uuid, name: &str, value: &[u8]) {
    let tenant = TenantId::from_uuid(tenant_id).expect("tenant id");
    let mut tx = store::begin_scoped(&db.super_pool, tenant)
        .await
        .expect("scope the secret write");
    store::secret::create_secret_tx(&mut tx, tenant, name, value, "tenant")
        .await
        .expect("seal the secret");
    tx.commit().await.expect("commit the secret");
}

async fn open(db: &common::TestDb, tenant_id: Uuid, name: &str) -> Option<Vec<u8>> {
    let tenant = TenantId::from_uuid(tenant_id).expect("tenant id");
    let mut tx = store::begin_scoped(&db.super_pool, tenant)
        .await
        .expect("scope the secret read");
    let opened = store::secret::open_named_tx(&mut tx, tenant, name).await;
    let _ = tx.rollback().await;
    match opened {
        Ok(bytes) => Some(bytes),
        Err(store::secret::SecretError::NotFound) => None,
        Err(error) => panic!("open {name}: {error}"),
    }
}

/// @verify=TSF3.6.1 — a tenant with a sealed `licence.token` and no `media_discovery` row: the
/// dry run writes nothing; the real run inserts the canonical row and seals the raw licence
/// bearer (unwrapped from its `{token}` envelope) as `media_discovery.token` with an audit event;
/// the second run is a no-op.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn backfill_is_idempotent_and_dry_run_writes_nothing() {
    init_env();
    let db = common::TestDb::fresh().await;
    let holder = tenant(&db, "media-holder").await;
    let no_licence = tenant(&db, "no-licence").await;
    let envelope = br#"{"token":"licence-bearer-abc","expires_at":"2030-01-01T00:00:00Z","source":"licences"}"#;
    seal(&db, holder, "licence.token", envelope).await;
    // The command scans every tenant; migrations seed platform tenants (e.g. `kata`), so the
    // baseline is read from the database rather than assumed to be the two rows created here.
    let baseline: i64 = sqlx::query_scalar("SELECT count(*) FROM tenant")
        .fetch_one(&db.super_pool)
        .await
        .expect("count tenants");
    assert!(baseline >= 2);

    // Dry run: nothing written, no row, no secret, no audit event.
    let dry = media_discovery_backfill::run(&db.super_pool, true)
        .await
        .expect("dry run");
    assert!(dry.dry_run);
    assert_eq!(dry.tenants_scanned as i64, baseline, "{dry:?}");
    assert_eq!(dry.rows_inserted, 1, "{dry:?}");
    assert_eq!(dry.secrets_sealed, 1, "{dry:?}");
    assert_eq!(dry.skipped as i64 + 1, baseline, "{dry:?}");
    let serialized = serde_json::to_string(&dry).expect("serialize the report");
    assert!(
        !serialized.contains("licence-bearer-abc"),
        "the report never carries the token: {serialized}"
    );
    let rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM tenant_service_endpoint
          WHERE tenant_id = $1 AND service = 'media_discovery'",
    )
    .bind(holder)
    .fetch_one(&db.super_pool)
    .await
    .expect("count rows");
    assert_eq!(rows, 0, "the dry run inserted no row");
    assert_eq!(
        open(&db, holder, "media_discovery.token").await,
        None,
        "the dry run sealed no secret"
    );
    let events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event WHERE aggregate_id = $1 AND type = 'service_endpoint.backfill'",
    )
    .bind(holder)
    .fetch_one(&db.super_pool)
    .await
    .expect("count events");
    assert_eq!(events, 0, "the dry run wrote no audit event");
    let audit_rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit_event
          WHERE tenant_id = $1 AND action = 'service_endpoint.backfill'",
    )
    .bind(holder)
    .fetch_one(&db.super_pool)
    .await
    .expect("count audit rows");
    assert_eq!(audit_rows, 0, "the dry run wrote no audit_event row");

    // Real run: row + sealed token + audit event + audit_event row.
    let report = media_discovery_backfill::run(&db.super_pool, false)
        .await
        .expect("backfill");
    assert!(!report.dry_run);
    assert_eq!(report.tenants_scanned as i64, baseline, "{report:?}");
    assert_eq!(report.rows_inserted, 1, "{report:?}");
    assert_eq!(report.secrets_sealed, 1, "{report:?}");
    assert_eq!(report.skipped as i64 + 1, baseline, "{report:?}");
    let serialized = serde_json::to_string(&report).expect("serialize the report");
    assert!(
        !serialized.contains("licence-bearer-abc"),
        "the report never carries the token: {serialized}"
    );

    let row: (
        String,
        String,
        serde_json::Value,
        Option<String>,
        Option<String>,
    ) = sqlx::query_as(
        "SELECT destination_url, api_format, settings, provider, model
           FROM tenant_service_endpoint
          WHERE tenant_id = $1 AND service = 'media_discovery'",
    )
    .bind(holder)
    .fetch_one(&db.super_pool)
    .await
    .expect("the backfilled row");
    assert_eq!(row.0, "https://media-discovery.internal");
    assert_eq!(row.1, "native");
    assert_eq!(row.2, serde_json::json!({}));
    assert_eq!(row.3, None);
    assert_eq!(row.4, None);

    assert_eq!(
        open(&db, holder, "media_discovery.token").await.as_deref(),
        Some(b"licence-bearer-abc".as_slice()),
        "the raw licence bearer (unwrapped from the envelope) is sealed as media_discovery.token"
    );
    let version: i64 = sqlx::query_scalar(
        "SELECT version FROM secret WHERE tenant_id = $1 AND name = 'media_discovery.token'",
    )
    .bind(holder)
    .fetch_one(&db.super_pool)
    .await
    .expect("the sealed version");
    assert_eq!(version, 1);

    let (event_type, payload): (String, serde_json::Value) = sqlx::query_as(
        "SELECT type, payload FROM event WHERE aggregate_id = $1 ORDER BY seq DESC LIMIT 1",
    )
    .bind(holder)
    .fetch_one(&db.super_pool)
    .await
    .expect("the audit event");
    assert_eq!(event_type, "service_endpoint.backfill");
    assert_eq!(payload["service"], "media_discovery");
    assert_eq!(
        payload["destination_url"],
        "https://media-discovery.internal"
    );
    assert_eq!(payload["token_sealed"], true);
    assert!(
        !payload.to_string().contains("licence-bearer-abc"),
        "the audit event never carries the token: {payload}"
    );

    // Second real run: a no-op for every tenant (the holder is already backfilled; the tenant
    // without licence.token is skipped).
    let again = media_discovery_backfill::run(&db.super_pool, false)
        .await
        .expect("second backfill");
    assert_eq!(again.tenants_scanned as i64, baseline, "{again:?}");
    assert_eq!(again.rows_inserted, 0, "{again:?}");
    assert_eq!(again.secrets_sealed, 0, "{again:?}");
    assert_eq!(again.skipped as i64, baseline, "{again:?}");
    let version: i64 = sqlx::query_scalar(
        "SELECT version FROM secret WHERE tenant_id = $1 AND name = 'media_discovery.token'",
    )
    .bind(holder)
    .fetch_one(&db.super_pool)
    .await
    .expect("the sealed version after the second run");
    assert_eq!(version, 1, "the second run rotated nothing");
    let events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event WHERE aggregate_id = $1 AND type = 'service_endpoint.backfill'",
    )
    .bind(holder)
    .fetch_one(&db.super_pool)
    .await
    .expect("count events after the second run");
    assert_eq!(events, 1, "the second run wrote no second audit event");
    let audit: (
        String,
        String,
        String,
        Option<String>,
        i64,
        serde_json::Value,
    ) = sqlx::query_as(
        "SELECT action, status, actor_kind, resource_type, count(*) OVER (), details
           FROM audit_event
          WHERE tenant_id = $1 AND action = 'service_endpoint.backfill'",
    )
    .bind(holder)
    .fetch_one(&db.super_pool)
    .await
    .expect("the audit_event row");
    assert_eq!(audit.0, "service_endpoint.backfill");
    assert_eq!(audit.1, "ok");
    assert_eq!(audit.2, "service");
    assert_eq!(audit.3.as_deref(), Some("tenant_service_endpoint"));
    assert_eq!(audit.4, 1, "the second run wrote no second audit_event row");
    assert_eq!(
        audit.5["destination_url"],
        "https://media-discovery.internal"
    );
    assert_eq!(audit.5["token_sealed"], true);
    assert!(
        !audit.5.to_string().contains("licence-bearer-abc"),
        "the audit_event details never carry the token: {}",
        audit.5
    );
    let rows_no_licence: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM tenant_service_endpoint
          WHERE tenant_id = $1 AND service = 'media_discovery'",
    )
    .bind(no_licence)
    .fetch_one(&db.super_pool)
    .await
    .expect("count rows for the tenant without licence");
    assert_eq!(
        rows_no_licence, 0,
        "a tenant without licence.token is untouched"
    );
}
