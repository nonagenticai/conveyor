//! Dedicated tests for the six closed-unit #2440 provisioning/Telegram keys (gap unit #3420).
//!
//! #2440 was superseded by #2441 and its signup intake / Telegram decision / approve / reject /
//! retry surfaces landed under #2987 (#2441 P3). The removal and stuck-request resolution
//! lifecycle (PRV.P3.*) is not implemented in this tree and carries no tag here. These tests
//! exercise the delivered pending intake, Telegram decision recording, provisioning, one-time
//! licence sealing and idempotent retry; the existing `signup.rs` unit tests and
//! `signup_rollup.sh` keep their own tags untouched.

use crate::support;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, post, put};
use axum::{Json, Router};
use conveyor_store::signup::{self, ApprovalDecision, NewSignup, RejectDecision};
use serde_json::{Value, json};
use tokio::net::TcpListener;
use uuid::Uuid;

struct Stub {
    tenant_id: Uuid,
    users: Mutex<HashMap<String, Uuid>>,
    provision_calls: Mutex<u32>,
    minted: Mutex<bool>,
}

async fn token() -> Json<Value> {
    Json(json!({"access_token": "svc-token", "expires_in": 3600, "token_type": "Bearer"}))
}

async fn provision(State(stub): State<Arc<Stub>>, body: Json<Value>) -> (StatusCode, Json<Value>) {
    *stub.provision_calls.lock().expect("stub lock") += 1;
    let licence_token = {
        let mut minted = stub.minted.lock().expect("stub lock");
        if *minted {
            None
        } else {
            *minted = true;
            Some("raw-licence-once".to_owned())
        }
    };
    let keycloak_user_id = body
        .get("keycloak_user_id")
        .and_then(Value::as_str)
        .unwrap_or_default();
    (
        StatusCode::CREATED,
        Json(json!({
            "idempotency_key": body.get("idempotency_key").cloned().unwrap_or(Value::Null),
            "status": "success",
            "tenant_id": stub.tenant_id,
            "keycloak_user_id": keycloak_user_id,
            "already_existed": true,
            "temporary_password": null,
            "licenses": [{"app_key": "conveyor", "license_id": "lic-1", "token": licence_token}],
            "warnings": [],
            "partial_failures": [],
            "replayed": false
        })),
    )
}

async fn find_user(
    State(stub): State<Arc<Stub>>,
    Query(query): Query<HashMap<String, String>>,
) -> Json<Value> {
    let email = query.get("email").cloned().unwrap_or_default();
    let created = stub.users.lock().expect("stub lock").get(&email).copied();
    match created {
        None => Json(json!([])),
        Some(id) => Json(json!([{"id": id.to_string(), "username": email, "email": email}])),
    }
}

async fn create_user(State(stub): State<Arc<Stub>>, body: Json<Value>) -> StatusCode {
    let email = body
        .get("email")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    stub.users
        .lock()
        .expect("stub lock")
        .entry(email)
        .or_insert_with(Uuid::now_v7);
    StatusCode::CREATED
}

async fn email(_id: Path<String>) -> StatusCode {
    StatusCode::NO_CONTENT
}

async fn active_licence() -> Json<Value> {
    Json(json!({"active": true, "status": "active", "expires_at": null}))
}

async fn start_stub() -> (String, Uuid) {
    let tenant_id = Uuid::now_v7();
    let stub = Arc::new(Stub {
        tenant_id,
        users: Mutex::new(HashMap::new()),
        provision_calls: Mutex::new(0),
        minted: Mutex::new(false),
    });
    let app = Router::new()
        .route("/token", post(token))
        .route(
            "/realms/conveyor/protocol/openid-connect/token",
            post(token),
        )
        .route("/api/provision", post(provision))
        .route("/admin/realms/conveyor/users", get(find_user))
        .route("/admin/realms/conveyor/users", post(create_user))
        .route(
            "/admin/realms/conveyor/users/{id}/execute-actions-email",
            put(email),
        )
        .route("/licenses/active", get(active_licence))
        .with_state(stub);
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind stub");
    let addr = listener.local_addr().expect("stub addr");
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("stub server");
    });
    (format!("http://{addr}"), tenant_id)
}

fn config_with_services(pg: &support::Pg, stub: &str) -> conveyor_api::Config {
    let runtime_url = pg.runtime_url.clone();
    let owner_url = pg.owner_url.clone();
    let base = stub.to_owned();
    conveyor_api::Config::from_lookup(move |key| match key {
        "DATABASE_URL" | "DATABASE_LISTEN_URL" => Some(runtime_url.clone()),
        "DATABASE_MIGRATE_URL" => Some(owner_url.clone()),
        "CONVEYOR_DEV_AUTH" => Some("1".into()),
        "CONVEYOR_SIGNUP_ENABLED" => Some("1".into()),
        "BIND_ADDR" => Some("127.0.0.1:0".into()),
        "APP_KEY" => Some("conveyor".into()),
        "LICENCES_BASE_URL" => Some(base.clone()),
        "SERVICE_TOKEN_URL" => Some(format!("{base}/token")),
        "SERVICE_CLIENT_ID" => Some("conveyor-backend".into()),
        "SERVICE_CLIENT_SECRET" => Some("test-secret".into()),
        "PROVISIONING_BASE_URL" => Some(base.clone()),
        "BILLING_BASE_URL" => Some(base.clone()),
        "KEYCLOAK_ADMIN_URL" => Some(base.clone()),
        "KEYCLOAK_ADMIN_REALM" => Some("conveyor".into()),
        "KEYCLOAK_ADMIN_CLIENT_ID" => Some("conveyor-backend".into()),
        "KEYCLOAK_ADMIN_CLIENT_SECRET" => Some("admin-secret".into()),
        _ => None,
    })
    .expect("test config")
}

async fn make_super_admin(pg: &support::Pg, login: &str) {
    let subject = format!("dev:{login}");
    sqlx::query(
        "INSERT INTO platform_admin (user_id)
         SELECT id FROM app_user WHERE oidc_subject = $1
         ON CONFLICT (user_id) DO NOTHING",
    )
    .bind(subject)
    .execute(&pg.owner)
    .await
    .expect("grant platform_admin");
}

async fn pending(pg: &support::Pg, email: &str, name: &str) -> signup::SignupRow {
    signup::insert_pending(
        &pg.owner,
        NewSignup {
            email,
            name,
            company: None,
            message: None,
            locale: None,
            source: "web",
            intake_client: Some("fr-signup-intake"),
        },
    )
    .await
    .expect("insert the pending signup")
    .expect("a new pending row")
}

/// @verify=PRV.P1.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn signup_intake_records_a_pending_request_and_creates_nothing() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "signup-intake", "alice", "Alice").await;

    let row = pending(&pg, "pending@example.test", "Pending Person").await;
    assert_eq!(row.status, "pending");
    assert_eq!(row.email, "pending@example.test");
    assert!(row.decided_at.is_none());
    assert!(row.tenant_id.is_none());
    let loaded = signup::load(&pg.owner, row.id)
        .await
        .expect("load")
        .expect("the pending request is retrievable");
    assert_eq!(loaded.id, row.id);
    assert_eq!(loaded.status, "pending");

    // A re-submit for the same pending address is a silent no-op.
    let duplicate = signup::insert_pending(
        &pg.owner,
        NewSignup {
            email: "PENDING@example.test",
            name: "Pending Person Again",
            company: None,
            message: None,
            locale: None,
            source: "web",
            intake_client: Some("fr-signup-intake"),
        },
    )
    .await
    .expect("re-submit");
    assert!(duplicate.is_none(), "one pending row per address");

    // No tenant, user or licence exists for the pending request.
    let tenants: i64 =
        sqlx::query_scalar("SELECT count(*) FROM tenant WHERE name = 'Pending Person'")
            .fetch_one(&pg.owner)
            .await
            .expect("count tenants");
    assert_eq!(tenants, 0);
    let users: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM app_user WHERE lower(email) = 'pending@example.test'",
    )
    .fetch_one(&pg.owner)
    .await
    .expect("count users");
    assert_eq!(users, 0);
}

/// @verify=PRV.P1.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn telegram_approve_records_the_approver() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "signup-telegram-ok", "alice", "Alice").await;
    let row = pending(&pg, "telegram-ok@example.test", "Approved Person").await;
    let claimed = signup::claim_approval(&pg.owner, row.id)
        .await
        .expect("claim")
        .expect("the pending row is claimable");
    let token = claimed.approving_claim.expect("claim token");
    let steps = json!({
        "identity": {"status": "ok"},
        "provision": {"status": "ok"},
        "local": {"status": "ok"},
        "licence_token": {"status": "skipped", "detail": {"no_token_returned": true}},
        "catalogue": {"status": "ok"},
        "email": {"status": "ok"}
    });
    let approved = signup::mark_approved(
        &pg.owner,
        row.id,
        token,
        ApprovalDecision {
            tenant: Uuid::now_v7(),
            tenant_name: "Telegram Workspace",
            tenant_slug: "telegram-workspace",
            kc_user_id: Uuid::now_v7(),
            steps: &steps,
            decided_by: None,
            decided_via: "telegram",
            decider_actor: "telegram:424242",
            complete: true,
        },
    )
    .await
    .expect("approve")
    .expect("the claimed row is approved");
    assert_eq!(approved.status, "approved");
    assert_eq!(approved.decided_via.as_deref(), Some("telegram"));
    assert_eq!(approved.decider_actor.as_deref(), Some("telegram:424242"));
    assert!(approved.decided_at.is_some());
    assert!(approved.tenant_id.is_some());
    assert!(approved.identity_minted);

    // A decided row can no longer be claimed for a second decision.
    assert!(
        signup::claim_approval(&pg.owner, row.id)
            .await
            .expect("claim again")
            .is_none()
    );
}

/// @verify=PRV.P1.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn telegram_reject_closes_the_request_without_a_tenant() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "signup-telegram-reject", "alice", "Alice").await;
    let row = pending(&pg, "telegram-reject@example.test", "Reject Me").await;
    let repair = json!({
        "state": "pending",
        "attempts": 0,
        "nextAttemptAt": null,
        "lastAttemptAt": null,
        "lastError": null
    });
    let rejected = signup::mark_rejected(
        &pg.owner,
        row.id,
        RejectDecision {
            decided_by: None,
            decided_via: "telegram",
            decider_actor: "telegram:424242",
            repair_initial: &repair,
        },
    )
    .await
    .expect("reject")
    .expect("the pending row is rejected");
    assert_eq!(rejected.status, "rejected");
    assert_eq!(rejected.decided_via.as_deref(), Some("telegram"));
    assert_eq!(rejected.decider_actor.as_deref(), Some("telegram:424242"));
    assert!(rejected.decided_at.is_some());
    assert!(rejected.tenant_id.is_none());
    assert!(rejected.tenant_slug.is_none());

    let tenants: i64 = sqlx::query_scalar("SELECT count(*) FROM tenant WHERE name = 'Reject Me'")
        .fetch_one(&pg.owner)
        .await
        .expect("count tenants");
    assert_eq!(tenants, 0, "a rejected request provisions nothing");
    let users: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM app_user WHERE lower(email) = 'telegram-reject@example.test'",
    )
    .fetch_one(&pg.owner)
    .await
    .expect("count users");
    assert_eq!(users, 0);
    assert!(
        signup::claim_approval(&pg.owner, row.id)
            .await
            .expect("claim after reject")
            .is_none(),
        "a rejected request is never approved later"
    );
}

/// @verify=PRV.P2.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn approved_request_provisions_tenant_and_first_user() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "signup-approve", "alice", "Alice").await;
    make_super_admin(&pg, "alice").await;
    let (stub, stub_tenant) = start_stub().await;
    let running = support::Running::start_with_config(config_with_services(&pg, &stub)).await;
    let row = pending(&pg, "owner@acme.example", "Acme Owner").await;

    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/approve", row.id),
            Some("dev:alice"),
            &[],
            Some(json!({"tenantName": "Acme Workspace"})),
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["tenant"]["id"], stub_tenant.to_string());
    assert_eq!(body["tenant"]["slug"], "acme-workspace");
    assert_eq!(body["approval"]["status"], "approved");

    let tenant_id: Uuid = sqlx::query_scalar("SELECT id FROM tenant WHERE slug = 'acme-workspace'")
        .fetch_one(&pg.owner)
        .await
        .expect("the tenant row");
    assert_eq!(tenant_id, stub_tenant);
    let user_id: Uuid =
        sqlx::query_scalar("SELECT id FROM app_user WHERE lower(email) = 'owner@acme.example'")
            .fetch_one(&pg.owner)
            .await
            .expect("the first user");
    // `membership` is under FORCE RLS: read it inside the tenant-scoped transaction.
    let scoped = conveyor_domain::TenantId::from_uuid(tenant_id).expect("tenant");
    let mut tx = conveyor_store::begin_scoped(&pg.owner, scoped)
        .await
        .expect("scope membership");
    let (members, admins): (i64, i64) = sqlx::query_as(
        "SELECT count(*), count(*) FILTER (WHERE role = 'admin')
           FROM membership WHERE tenant_id = $1 AND user_id = $2",
    )
    .bind(tenant_id)
    .bind(user_id)
    .fetch_one(&mut *tx)
    .await
    .expect("the first user's membership");
    tx.commit().await.expect("commit membership");
    assert_eq!((members, admins), (1, 1));

    let stored = signup::load(&pg.owner, row.id)
        .await
        .expect("load")
        .expect("the approval row");
    assert_eq!(stored.status, "approved");
    assert_eq!(stored.tenant_id, Some(stub_tenant));
    assert_eq!(stored.decided_via.as_deref(), Some("onboarding"));
}

/// @verify=PRV.P2.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn one_time_licence_tokens_are_sealed_once_and_never_echoed() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "signup-licence", "alice", "Alice").await;
    make_super_admin(&pg, "alice").await;
    let (stub, stub_tenant) = start_stub().await;
    let running = support::Running::start_with_config(config_with_services(&pg, &stub)).await;
    let row = pending(&pg, "licence@acme.example", "Licence Owner").await;

    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/approve", row.id),
            Some("dev:alice"),
            &[],
            Some(json!({"tenantName": "Licence Workspace"})),
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert!(
        !body.to_string().contains("raw-licence-once"),
        "the raw licence token is never returned or echoed: {body}"
    );

    // The minted bearer is sealed once as the tenant's `licence.token` secret. `secret` is
    // under FORCE RLS: read it inside the tenant-scoped transaction.
    let scoped = conveyor_domain::TenantId::from_uuid(stub_tenant).expect("tenant");
    let mut tx = conveyor_store::begin_scoped(&pg.owner, scoped)
        .await
        .expect("scope secrets");
    let secrets: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM secret WHERE tenant_id = $1 AND name = 'licence.token'",
    )
    .bind(stub_tenant)
    .fetch_one(&mut *tx)
    .await
    .expect("count the licence secret");
    assert_eq!(secrets, 1);
    let leaked: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM secret
          WHERE tenant_id = $1 AND name = 'licence.token'
            AND encode(ciphertext, 'escape') LIKE '%raw-licence-once%'",
    )
    .bind(stub_tenant)
    .fetch_one(&mut *tx)
    .await
    .expect("inspect the sealed licence ciphertext");
    tx.commit().await.expect("commit secrets");
    assert_eq!(
        leaked, 0,
        "the sealed ciphertext is not the plaintext bearer"
    );

    let stored = signup::load(&pg.owner, row.id)
        .await
        .expect("load")
        .expect("the approval row");
    assert_eq!(stored.steps["licence_token"]["status"], "ok");
    assert_eq!(stored.steps["licence_token"]["detail"]["sealed"], true);
}

/// @verify=PRV.P2.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn retry_does_not_duplicate_tenant_user_or_tokens() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "signup-retry", "alice", "Alice").await;
    make_super_admin(&pg, "alice").await;
    let (stub, stub_tenant) = start_stub().await;
    let running = support::Running::start_with_config(config_with_services(&pg, &stub)).await;
    let row = pending(&pg, "retry@acme.example", "Retry Owner").await;

    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/approve", row.id),
            Some("dev:alice"),
            &[],
            Some(json!({"tenantName": "Retry Workspace"})),
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["tenant"]["id"], stub_tenant.to_string());

    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/retry", row.id),
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["approval"]["status"], "approved");

    let stored = signup::load(&pg.owner, row.id)
        .await
        .expect("load")
        .expect("the approval row");
    assert_eq!(stored.tenant_id, Some(stub_tenant));
    let tenants: i64 =
        sqlx::query_scalar("SELECT count(*) FROM tenant WHERE slug = 'retry-workspace'")
            .fetch_one(&pg.owner)
            .await
            .expect("count tenants");
    assert_eq!(tenants, 1, "the retry reuses the tenant");
    let users: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM app_user WHERE lower(email) = 'retry@acme.example'",
    )
    .fetch_one(&pg.owner)
    .await
    .expect("count users");
    assert_eq!(users, 1, "the retry reuses the first user");
    // `membership` and `secret` are under FORCE RLS: read them inside a tenant-scoped tx.
    let scoped = conveyor_domain::TenantId::from_uuid(stub_tenant).expect("tenant");
    let mut tx = conveyor_store::begin_scoped(&pg.owner, scoped)
        .await
        .expect("scope rows");
    let members: i64 = sqlx::query_scalar("SELECT count(*) FROM membership WHERE tenant_id = $1")
        .bind(stub_tenant)
        .fetch_one(&mut *tx)
        .await
        .expect("count memberships");
    assert_eq!(members, 1, "no second admin membership");
    let secrets: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM secret WHERE tenant_id = $1 AND name = 'licence.token'",
    )
    .bind(stub_tenant)
    .fetch_one(&mut *tx)
    .await
    .expect("count the licence secret");
    tx.commit().await.expect("commit rows");
    assert_eq!(secrets, 1, "no second set of licence tokens");
}
