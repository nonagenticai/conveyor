//! #4504 — the record endpoint checks the snapshot version before loading the 21 MB json.
//!
//! A TTL expiry with an unchanged snapshot row reuses the cached body without selecting
//! `record_snapshot.json`; a moved version loads the new payload; a conditional `If-None-Match`
//! is answered `304` from the cache without the json select.

use crate::support;

use serde_json::json;
use uuid::Uuid;

/// The support config with the public tenant set (the live design window's setting).
fn config_with_public_tenant(pg: &support::Pg, slug: &str) -> conveyor_api::Config {
    let runtime_url = pg.runtime_url.clone();
    let owner_url = pg.owner_url.clone();
    let slug = slug.to_owned();
    conveyor_api::Config::from_lookup(move |key| match key {
        "DATABASE_URL" | "DATABASE_LISTEN_URL" => Some(runtime_url.clone()),
        "DATABASE_MIGRATE_URL" => Some(owner_url.clone()),
        "CONVEYOR_DEV_AUTH" => Some("1".into()),
        "BIND_ADDR" => Some("127.0.0.1:0".into()),
        "APP_KEY" => Some("conveyor".into()),
        "CONVEYOR_PUBLIC_TENANT" => Some(slug.clone()),
        "CONVEYOR_GIT_SHA" => Some("0123456789abcdef".into()),
        _ => None,
    })
    .expect("test config")
}

async fn seed_record(pg: &support::Pg, version: i64, body: &serde_json::Value) -> Uuid {
    support::seed(pg, "public", "alice", "Alice").await;
    let tenant: Uuid = sqlx::query_scalar("SELECT id FROM tenant WHERE slug = 'public'")
        .fetch_one(&pg.super_pool)
        .await
        .expect("the public tenant");
    sqlx::query("INSERT INTO record_state (tenant_id, version) VALUES ($1, $2)")
        .bind(tenant)
        .bind(version)
        .execute(&pg.super_pool)
        .await
        .expect("record state");
    insert_snapshot(pg, tenant, version, body).await;
    tenant
}

async fn insert_snapshot(pg: &support::Pg, tenant: Uuid, version: i64, body: &serde_json::Value) {
    sqlx::query(
        "INSERT INTO record_snapshot (tenant_id, version, source_sha, json) \
         VALUES ($1, $2, $3, $4)",
    )
    .bind(tenant)
    .bind(version)
    .bind(format!("sha-{version}"))
    .bind(body.to_string())
    .execute(&pg.super_pool)
    .await
    .expect("record snapshot");
}

/// @verify=DB.LAT.4 — an unchanged record version reuses the cached snapshot without loading
/// the json column, and a 304 after TTL expiry is answered from the cache.
#[tokio::test(flavor = "multi_thread")]
async fn an_unchanged_record_version_reuses_the_cached_snapshot_without_loading_json() {
    let pg = support::Pg::fresh().await;
    let body = json!({
        "schema": "design-standards/v1",
        "artefacts": [{"id": "a-1", "status": "evidenced"}],
    });
    let _tenant = seed_record(&pg, 1, &body).await;
    let running =
        support::Running::start_with_config(config_with_public_tenant(&pg, "public")).await;
    let client = reqwest::Client::new();
    let url = format!("{}/design/data/standards.json", running.base());

    let first = client.get(&url).send().await.expect("first request");
    assert_eq!(first.status(), 200);
    let etag = first
        .headers()
        .get("etag")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
        .expect("the record carries an ETag");
    assert_eq!(
        first
            .headers()
            .get("x-record-version")
            .and_then(|value| value.to_str().ok()),
        Some("1")
    );
    let first_body = first.text().await.expect("the record body");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&first_body).expect("JSON"),
        body
    );
    let reads = running.state.record.snapshot_json_reads();

    // TTL expires; record_state.version is still 1 and the snapshot row is unchanged.
    running.state.record.expire_for_test().await;
    let second = client.get(&url).send().await.expect("second request");
    assert_eq!(second.status(), 200);
    assert_eq!(
        second
            .headers()
            .get("x-record-version")
            .and_then(|value| value.to_str().ok()),
        Some("1")
    );
    assert_eq!(second.text().await.expect("the record body"), first_body);
    assert_eq!(
        running.state.record.snapshot_json_reads(),
        reads,
        "an unchanged version served the cached snapshot without selecting the json column"
    );

    // A conditional request after TTL expiry is answered 304 from the cache, still without the
    // json select.
    running.state.record.expire_for_test().await;
    let not_modified = client
        .get(&url)
        .header("if-none-match", etag)
        .send()
        .await
        .expect("conditional request");
    assert_eq!(not_modified.status(), 304);
    assert_eq!(
        running.state.record.snapshot_json_reads(),
        reads,
        "the 304 was answered from the cache without loading the json column"
    );
}

/// @verify=DB.LAT.4 — when record_state.version and the snapshot move to V+1, the new snapshot
/// json is read and served.
#[tokio::test(flavor = "multi_thread")]
async fn a_changed_record_version_reads_the_new_snapshot() {
    let pg = support::Pg::fresh().await;
    let first_body = json!({
        "schema": "design-standards/v1",
        "artefacts": [{"id": "a-1", "status": "evidenced"}],
    });
    let tenant = seed_record(&pg, 1, &first_body).await;
    let running =
        support::Running::start_with_config(config_with_public_tenant(&pg, "public")).await;
    let client = reqwest::Client::new();
    let url = format!("{}/design/data/standards.json", running.base());

    let first = client.get(&url).send().await.expect("first request");
    assert_eq!(first.status(), 200);
    assert_eq!(
        first
            .headers()
            .get("x-record-version")
            .and_then(|value| value.to_str().ok()),
        Some("1")
    );
    let reads = running.state.record.snapshot_json_reads();

    // The record advances to V+1 with a new snapshot row.
    let second_body = json!({
        "schema": "design-standards/v1",
        "artefacts": [{"id": "a-2", "status": "evidenced"}],
    });
    sqlx::query("UPDATE record_state SET version = 2 WHERE tenant_id = $1")
        .bind(tenant)
        .execute(&pg.super_pool)
        .await
        .expect("bump the state version");
    insert_snapshot(&pg, tenant, 2, &second_body).await;

    running.state.record.expire_for_test().await;
    let changed = client.get(&url).send().await.expect("changed request");
    assert_eq!(changed.status(), 200);
    assert_eq!(
        changed
            .headers()
            .get("x-record-version")
            .and_then(|value| value.to_str().ok()),
        Some("2")
    );
    let body = changed.text().await.expect("the record body");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&body).expect("JSON"),
        second_body
    );
    assert_eq!(
        running.state.record.snapshot_json_reads(),
        reads + 1,
        "a moved version selects the new snapshot json once"
    );
}
