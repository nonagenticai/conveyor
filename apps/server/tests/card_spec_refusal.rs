//! conveyor#1694: a stored work-package spec the current validator refuses is the typed
//! `409 work_package_spec_unsupported` on the REST card read too — never a scrubbed `500`.
//!
//! `cargo test -p conveyor-server --test card_spec_refusal`.

use crate::common;

use std::sync::Arc;

use axum::http::StatusCode;
use conveyor_api::{AppState, Authenticator, Config, Metrics, app};
use conveyor_auth::AuthConfig;
use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use conveyor_store::work_package_spec::NewWorkPackageSpec;
use serde_json::{Value, json};
use tokio::net::TcpListener;
use uuid::Uuid;

pub(crate) async fn dev_state(db: &common::TestDb) -> AppState {
    let runtime_url = db.runtime_url.clone();
    let config = Config::from_lookup(|key| match key {
        "CONVEYOR_DEV_AUTH" => Some("1".to_owned()),
        "DATABASE_URL" => Some(runtime_url.clone()),
        _ => None,
    })
    .expect("dev configuration");
    let (services, _warnings) = conveyor_api::services::Services::from_config(&config);
    let signup = conveyor_api::routes::signup::SignupRuntime::from_config(&config);
    let tenant_services =
        conveyor_api::routes::tenant_services::TenantServicesRuntime::from_config(&config);
    AppState {
        pool: db.runtime.clone(),
        listen: conveyor_store::EventListen::connect(&db.runtime_url)
            .await
            .expect("LISTEN connection"),
        config: Arc::new(config),
        auth: Arc::new(Authenticator::new(AuthConfig::development()).expect("dev authenticator")),
        services,
        signup,
        tenant_services,
        design: Default::default(),
        issues: Default::default(),
        record: Default::default(),
        readiness: Default::default(),
        channel_rate: Default::default(),
        metrics: Metrics::install(),
        memory: Default::default(),
    }
}

pub(crate) async fn spawn_http(state: AppState) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("addr");
    tokio::spawn(async move {
        axum::serve(listener, app(state)).await.expect("serve");
    });
    format!("http://{addr}")
}

/// A feature-level `Background:` — a row written before the validator refused it. The store's
/// `upsert_tx` does not validate, so the legacy row can be inserted directly.
const LEGACY_FEATURE: &str = r#"Feature: a legacy background

  Background:
    Given a shared precondition

  @verify=R1
  Scenario: one scenario
    Given a card
    When the spec is read
    Then the read refuses
"#;

fn ready_dor() -> Value {
    json!({
        "independent": {"met": true, "evidence": "no blocked-by link"},
        "negotiable": {"met": true, "evidence": "outcome fixed; approach settled at delivery"},
        "valuable": {"met": true, "evidence": "the story's so-that names the benefit"},
        "estimable": {"met": true, "evidence": "baseline and every file are named"},
        "small": {"met": true, "evidence": "one work package, one run"},
        "testable": {"met": true, "evidence": "every scenario carries @verify"},
    })
}

/// A `dev-a` card whose stored spec no longer parses. `seed::dev` also grants the active
/// licence the card route requires, and `dev:alice` authenticates as the `dev-a` principal.
async fn seed_card(db: &common::TestDb) -> (TenantId, Uuid) {
    conveyor_server::seed::dev(&db.owner)
        .await
        .expect("seed dev");
    let tenant_id: Uuid = sqlx::query_scalar("SELECT id FROM tenant WHERE slug = 'dev-a'")
        .fetch_one(&db.super_pool)
        .await
        .expect("the dev-a tenant");
    let tenant = TenantId::from_uuid(tenant_id).expect("tenant id");
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, 'CARD-REFUSAL', 'Card refusal') RETURNING id",
    )
    .bind(tenant_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("project");
    let board: Uuid = sqlx::query_scalar(
        "INSERT INTO board (tenant_id, project_id, name) VALUES ($1, $2, 'Board') RETURNING id",
    )
    .bind(tenant_id)
    .bind(project)
    .fetch_one(&db.super_pool)
    .await
    .expect("board");
    let list: Uuid = sqlx::query_scalar(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         VALUES ($1, $2, 'Active', 1024, 'active') RETURNING id",
    )
    .bind(tenant_id)
    .bind(board)
    .fetch_one(&db.super_pool)
    .await
    .expect("list");
    let card_type: Uuid = sqlx::query_scalar(
        "INSERT INTO card_type (tenant_id, code, label) VALUES ($1, 'delivery', 'Delivery') RETURNING id",
    )
    .bind(tenant_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("card type");
    let card: Uuid = sqlx::query_scalar(
        "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, position)
         VALUES ($1, $2, $3, $4, 'Legacy card', 1024) RETURNING id",
    )
    .bind(tenant_id)
    .bind(board)
    .bind(list)
    .bind(card_type)
    .fetch_one(&db.super_pool)
    .await
    .expect("card");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    conveyor_store::work_package_spec::upsert_tx(
        &mut tx,
        tenant,
        card,
        &NewWorkPackageSpec {
            story_persona: "a delivery team".to_owned(),
            story_action: "read a legacy work-package spec".to_owned(),
            story_benefit: "a legacy row answers one typed refusal".to_owned(),
            feature: LEGACY_FEATURE.to_owned(),
            dor: ready_dor(),
        },
    )
    .await
    .expect("the store inserts a row it does not validate");
    tx.commit().await.expect("commit");

    (tenant, card)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_rest_card_read_refuses_a_stored_background_spec_with_the_typed_409() {
    let db = common::TestDb::fresh().await;
    let (_tenant, card) = seed_card(&db).await;
    let base = spawn_http(dev_state(&db).await).await;

    let response = reqwest::Client::new()
        .get(format!("{base}/api/cards/{card}"))
        .header("authorization", "Bearer dev:alice")
        .send()
        .await
        .expect("the card read");

    assert_eq!(response.status(), StatusCode::CONFLICT);
    assert_eq!(
        response
            .headers()
            .get("content-type")
            .and_then(|value| value.to_str().ok()),
        Some("application/problem+json")
    );
    let body: Value = response.json().await.expect("problem body");
    assert_eq!(body["type"], "work_package_spec_unsupported", "{body}");
    assert_eq!(body["status"], 409, "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains(&card.to_string()),
        "the refusal names the card: {detail}"
    );
    assert!(
        detail.contains("Background"),
        "the refusal carries the validator's message: {detail}"
    );
}
