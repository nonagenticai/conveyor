//! conveyor#3772 — operator list and replay of failed `slot_sync_outbox` rows
//! (SLOT-SYNC-REPLAY.1.1–6.3).
//!
//! P1: tenant-scoped list and state-guarded replay, with fold into an existing pending row.
//! P2: tenants:write authority, replay attribution and a secret-free audit event.
//! P3: a failed row is never retried automatically; replay preserves attempts and last_error.
//! P4: replay serialises with enqueue through the advisory lock and second replays are
//!     idempotent; a fold links the source row to the pending target.
//! P5: list filters, paginates and counts beyond the 200-row page; history is append-only.
//! P6: error text and audit payloads redact secrets, cross-tenant/non-admin are refused, and an
//!     invalid service is 422 unknown_service.

use crate::support;

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use chrono::{DateTime, Utc};
use conveyor_actions::integrations::slot_sync;
use conveyor_actions::integrations::slot_sync::ERROR_TEXT_MAX_CHARS;
use conveyor_actions::integrations::strata_dependency;
use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

/// Process-global environment and stub serialization (same pattern as the followup tests).
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const ALLOW_LOOPBACK: &str = "CONVEYOR_PROBE_ALLOW_LOOPBACK";
const SLOT_DNS_ENV: &str = "CONVEYOR_SLOT_SYNC_TEST_DNS";
const REPLAYED_EVENT: &str = "slot_sync_outbox.replayed";

fn clear_envs() {
    support::unset_env(SLOT_DNS_ENV);
    strata_dependency::clear_minted_token_cache();
}

fn header_map(headers: &HeaderMap) -> HashMap<String, String> {
    headers
        .iter()
        .filter_map(|(name, value)| {
            value
                .to_str()
                .ok()
                .map(|value| (name.as_str().to_owned(), value.to_owned()))
        })
        .collect()
}

/// A fake strata provider-set server (`GET`/`PUT /api/tenant/providers`) that records every
/// request, keeps the resulting provider set, and can fail with a chosen upstream body.
#[derive(Clone, Default)]
struct ProvidersStub {
    view: Arc<Mutex<Value>>,
    puts: Arc<Mutex<Vec<Value>>>,
    secrets: Arc<Mutex<HashMap<String, String>>>,
    headers: Arc<Mutex<Vec<HashMap<String, String>>>>,
    gets: Arc<AtomicUsize>,
    requests: Arc<AtomicUsize>,
    failure: Arc<Mutex<Option<(u16, Value)>>>,
}

impl ProvidersStub {
    fn view(&self) -> Value {
        self.view.lock().unwrap_or_else(|p| p.into_inner()).clone()
    }

    fn puts(&self) -> Vec<Value> {
        self.puts.lock().unwrap_or_else(|p| p.into_inner()).clone()
    }

    fn hits(&self) -> usize {
        self.requests.load(Ordering::SeqCst)
    }

    fn fail_with(&self, status: u16, body: Value) {
        *self.failure.lock().unwrap_or_else(|p| p.into_inner()) = Some((status, body));
    }
}

fn failure_response(state: &ProvidersStub) -> Option<axum::response::Response> {
    let guard = state.failure.lock().unwrap_or_else(|p| p.into_inner());
    guard.as_ref().map(|(status, body)| {
        (
            StatusCode::from_u16(*status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
            Json(body.clone()),
        )
            .into_response()
    })
}

async fn providers_get(
    State(state): State<ProvidersStub>,
    headers: HeaderMap,
) -> axum::response::Response {
    state.requests.fetch_add(1, Ordering::SeqCst);
    state.gets.fetch_add(1, Ordering::SeqCst);
    state
        .headers
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .push(header_map(&headers));
    if let Some(response) = failure_response(&state) {
        return response;
    }
    Json(state.view()).into_response()
}

async fn providers_put(
    State(state): State<ProvidersStub>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> axum::response::Response {
    state.requests.fetch_add(1, Ordering::SeqCst);
    state
        .headers
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .push(header_map(&headers));
    state
        .puts
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .push(body.clone());
    if let Some(response) = failure_response(&state) {
        return response;
    }
    let mut view = state.view.lock().unwrap_or_else(|p| p.into_inner());
    if !view.is_object() {
        *view = json!({});
    }
    if let Some(inputs) = body.as_object() {
        for (slot, input) in inputs {
            if input.is_null() {
                state
                    .secrets
                    .lock()
                    .unwrap_or_else(|p| p.into_inner())
                    .remove(slot);
                if let Some(object) = view.as_object_mut() {
                    object.insert(slot.clone(), json!({"source": "unconfigured"}));
                }
                continue;
            }
            let Some(input) = input.as_object() else {
                continue;
            };
            let mut capability = serde_json::Map::new();
            capability.insert("source".to_owned(), json!("tenant"));
            for field in [
                "base_url",
                "dialect",
                "model",
                "model_id",
                "dims",
                "regions",
                "zdr",
                "timeout_ms",
                "concurrency",
            ] {
                if let Some(value) = input.get(field).filter(|value| !value.is_null()) {
                    capability.insert(field.to_owned(), value.clone());
                }
            }
            if let Some(key) = input.get("api_key").and_then(Value::as_str) {
                state
                    .secrets
                    .lock()
                    .unwrap_or_else(|p| p.into_inner())
                    .insert(slot.clone(), key.to_owned());
            }
            let has_key = state
                .secrets
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .contains_key(slot);
            capability.insert("has_api_key".to_owned(), json!(has_key));
            if let Some(object) = view.as_object_mut() {
                object.insert(slot.clone(), Value::Object(capability));
            }
        }
    }
    Json(view.clone()).into_response()
}

async fn providers_stub() -> (String, ProvidersStub, tokio::task::JoinHandle<()>) {
    let state = ProvidersStub::default();
    let app = axum::Router::new()
        .route(
            "/api/tenant/providers",
            axum::routing::get(providers_get).put(providers_put),
        )
        .with_state(state.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind providers stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, state, task)
}

async fn register_endpoint_row(
    pg: &support::Pg,
    tenant: TenantId,
    service: &str,
    destination: &str,
    api_format: &str,
    model: &str,
) {
    sqlx::query(
        "INSERT INTO tenant_service_endpoint
            (tenant_id, service, destination_url, api_format, model)
         VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (tenant_id, service) DO UPDATE
            SET destination_url = excluded.destination_url,
                api_format = excluded.api_format,
                model = excluded.model",
    )
    .bind(tenant.as_uuid())
    .bind(service)
    .bind(destination)
    .bind(api_format)
    .bind(model)
    .execute(&pg.super_pool)
    .await
    .expect("register the tenant endpoint row");
}

async fn register_strata_owner(pg: &support::Pg, tenant: TenantId, owner: &str, base: &str) {
    sqlx::query(
        "INSERT INTO tenant_service_endpoint (tenant_id, service, destination_url)
         VALUES ($1, $2, $3)
         ON CONFLICT (tenant_id, service) DO UPDATE
            SET destination_url = excluded.destination_url",
    )
    .bind(tenant.as_uuid())
    .bind(owner)
    .bind(base)
    .execute(&pg.super_pool)
    .await
    .expect("register the strata owner destination");
}

async fn clear_outbox(pg: &support::Pg, tenant: TenantId) {
    sqlx::query("DELETE FROM slot_sync_outbox WHERE tenant_id = $1")
        .bind(tenant.as_uuid())
        .execute(&pg.super_pool)
        .await
        .expect("clear the slot_sync_outbox");
}

async fn insert_outbox_row(
    pg: &support::Pg,
    tenant: TenantId,
    service: &str,
    status: &str,
    attempts: i32,
    last_error: Option<&str>,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO slot_sync_outbox (tenant_id, service, status, attempts, last_error)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(service)
    .bind(status)
    .bind(attempts)
    .bind(last_error)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the slot_sync_outbox row")
}

async fn insert_pending_row(pg: &support::Pg, tenant: TenantId, service: &str) -> Uuid {
    insert_outbox_row(pg, tenant, service, "pending", 0, None).await
}

async fn insert_failed_row(
    pg: &support::Pg,
    tenant: TenantId,
    service: &str,
    attempts: i32,
    last_error: Option<&str>,
) -> Uuid {
    insert_outbox_row(pg, tenant, service, "failed", attempts, last_error).await
}

async fn mark_failed(pg: &support::Pg, tenant: TenantId, id: Uuid, error: &str) {
    let mut tx = begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scoped transaction");
    conveyor_store::slot_sync::mark_failed_tx(&mut tx, tenant, id, error)
        .await
        .expect("mark the outbox row failed");
    tx.commit().await.expect("commit mark_failed");
}

#[allow(dead_code)]
#[derive(Debug, sqlx::FromRow)]
struct RowState {
    status: String,
    attempts: i32,
    last_error: Option<String>,
    skip_reason: Option<String>,
    replayed_at: Option<DateTime<Utc>>,
    replayed_by: Option<Uuid>,
    folded_into: Option<Uuid>,
}

async fn row_state(pg: &support::Pg, id: Uuid) -> RowState {
    sqlx::query_as::<_, RowState>(
        "SELECT status, attempts, last_error, skip_reason, replayed_at, replayed_by, folded_into
           FROM slot_sync_outbox
          WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the slot_sync_outbox row state")
}

async fn pending_ids(pg: &support::Pg, tenant: TenantId, service: &str) -> Vec<Uuid> {
    sqlx::query_scalar(
        "SELECT id FROM slot_sync_outbox
          WHERE tenant_id = $1 AND service = $2 AND status = 'pending'
          ORDER BY created_at, id",
    )
    .bind(tenant.as_uuid())
    .bind(service)
    .fetch_all(&pg.super_pool)
    .await
    .expect("list pending slot_sync_outbox rows")
}

#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq, sqlx::FromRow)]
struct HistoryRow {
    id: Uuid,
    outbox_id: Uuid,
    kind: String,
    epoch: i32,
    attempts: i32,
    actor_id: Option<Uuid>,
    detail: Option<String>,
    created_at: DateTime<Utc>,
}

async fn history_rows(pg: &support::Pg, outbox_id: Uuid) -> Vec<HistoryRow> {
    sqlx::query_as::<_, HistoryRow>(
        "SELECT id, outbox_id, kind, epoch, attempts, actor_id, detail, created_at
           FROM slot_sync_outbox_history
          WHERE outbox_id = $1
          ORDER BY created_at, id",
    )
    .bind(outbox_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("list slot_sync_outbox history rows")
}

async fn event_count(pg: &support::Pg, tenant: TenantId, event_type: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*)::bigint FROM event WHERE tenant_id = $1 AND type = $2")
        .bind(tenant.as_uuid())
        .bind(event_type)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count slot sync events")
}

async fn latest_event(pg: &support::Pg, tenant: TenantId, event_type: &str) -> (Uuid, Value) {
    sqlx::query_as(
        "SELECT aggregate_id, payload FROM event
          WHERE tenant_id = $1 AND type = $2
          ORDER BY seq DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(event_type)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the latest slot sync event")
}

async fn add_member(pg: &support::Pg, tenant: TenantId, login: &str, role: &str) -> String {
    let subject = format!("dev:{login}");
    let tenant_id = tenant.as_uuid();
    let user_id: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name)
         VALUES ($1, $2, $3)
         ON CONFLICT (oidc_subject) WHERE oidc_subject IS NOT NULL
         DO UPDATE SET display_name = excluded.display_name
         RETURNING id",
    )
    .bind(&subject)
    .bind(format!("{login}@dev.invalid"))
    .bind(login)
    .fetch_one(&pg.owner)
    .await
    .expect("insert the member user");
    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scoped tx");
    sqlx::query(
        "INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, $3)
         ON CONFLICT (tenant_id, user_id) DO UPDATE SET role = excluded.role",
    )
    .bind(tenant_id)
    .bind(user_id)
    .bind(role)
    .execute(&mut *tx)
    .await
    .expect("insert the member's membership");
    tx.commit().await.expect("commit the member");
    subject
}

async fn setup_embedding_rag(pg: &support::Pg, tenant: TenantId, base: &str) {
    support::seal_tenant_secret(pg, tenant, "strata_rag.token", "strata-platform-token").await;
    support::seal_tenant_secret(pg, tenant, "embedding.token", "sk-embed-secret").await;
    register_strata_owner(pg, tenant, "strata_rag", base).await;
    register_endpoint_row(
        pg,
        tenant,
        "embedding",
        "https://93.184.216.34/v1",
        "openai_embeddings",
        "embed-model",
    )
    .await;
    clear_outbox(pg, tenant).await;
}

async fn setup_asr_ingest(pg: &support::Pg, tenant: TenantId, base: &str) {
    support::seal_tenant_secret(pg, tenant, "strata_ingest.token", "strata-ingest-token").await;
    support::seal_tenant_secret(pg, tenant, "asr.token", "sk-asr-secret").await;
    register_strata_owner(pg, tenant, "strata_ingest", base).await;
    register_endpoint_row(
        pg,
        tenant,
        "asr",
        "https://93.184.216.34/v1",
        "/v1/audio/transcriptions",
        "whisper-1",
    )
    .await;
    clear_outbox(pg, tenant).await;
}

/// @verify=SLOT-SYNC-REPLAY.1.1 — replaying a failed row moves it to pending and the next
/// drainer tick pushes it and marks it succeeded.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn replayed_failed_row_becomes_pending_and_drains() {
    let _serial = SERIAL.lock().await;
    clear_envs();
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let (base, stub, task) = providers_stub().await;
    support::set_env(ALLOW_LOOPBACK, "1");
    setup_asr_ingest(&pg, alice.tenant, &base).await;
    let id = insert_failed_row(&pg, alice.tenant, "asr", 1, Some("strata outage")).await;

    let (status, body) = running
        .invoke(
            "tenant_services.slot_sync_replay",
            "dev:alice",
            json!({"id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["row"]["status"], "pending", "{body}");
    assert_eq!(body["output"]["row"]["id"], json!(id), "{body}");
    assert_eq!(body["output"]["replayed"], true, "{body}");
    assert_eq!(body["output"]["already_pending"], false, "{body}");
    assert_eq!(pending_ids(&pg, alice.tenant, "asr").await, vec![id]);

    let batch = slot_sync::drain_pending(&pg.runtime, alice.tenant, None)
        .await
        .expect("drain the replayed row");
    assert!(batch.failed.is_empty(), "{batch:?}");
    assert_eq!(batch.outcomes.len(), 1, "{batch:?}");
    let outcome = &batch.outcomes[0];
    assert!(!outcome.skipped, "the replayed asr row pushes: {outcome:?}");
    assert_eq!(outcome.owner, "strata_ingest");
    assert_eq!(outcome.slot, "transcribe");
    assert_eq!(stub.puts().len(), 1, "one provider-set PUT");
    assert_eq!(
        stub.puts()[0]["transcribe"]["base_url"],
        json!("https://93.184.216.34/v1")
    );
    let state = row_state(&pg, id).await;
    assert_eq!(state.status, "succeeded", "{state:?}");
    assert_eq!(
        state.attempts, 2,
        "replay preserved attempt 1, drain added 1"
    );
    assert!(state.last_error.is_none(), "{state:?}");
    assert!(state.replayed_by.is_some(), "{state:?}");
    assert!(state.replayed_at.is_some(), "{state:?}");

    task.abort();
    clear_envs();
}

/// @verify=SLOT-SYNC-REPLAY.1.2 — a replay folds into an existing pending row for the same
/// service: exactly one pending row remains and no unique-index violation is raised.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn replay_folds_into_existing_pending_row() {
    let _serial = SERIAL.lock().await;
    clear_envs();
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    clear_outbox(&pg, alice.tenant).await;
    let failed_id = insert_failed_row(&pg, alice.tenant, "asr", 2, Some("outage")).await;
    let pending_id = insert_pending_row(&pg, alice.tenant, "asr").await;

    let (status, body) = running
        .invoke(
            "tenant_services.slot_sync_replay",
            "dev:alice",
            json!({"id": failed_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["folded"], true, "{body}");
    assert_eq!(body["output"]["target_id"], json!(pending_id), "{body}");
    assert_eq!(body["output"]["row"]["status"], "folded", "{body}");
    assert_eq!(
        body["output"]["row"]["folded_into"],
        json!(pending_id),
        "{body}"
    );
    assert_eq!(
        pending_ids(&pg, alice.tenant, "asr").await,
        vec![pending_id],
        "exactly one pending row exists for the tenant and service"
    );
    let target = row_state(&pg, pending_id).await;
    assert_eq!(target.status, "pending", "{target:?}");
    assert_eq!(
        target.attempts, 2,
        "fold carries the failed attempts: {target:?}"
    );
    assert_eq!(target.last_error.as_deref(), Some("outage"), "{target:?}");
    let source = row_state(&pg, failed_id).await;
    assert_eq!(source.status, "folded", "{source:?}");
    assert_eq!(source.folded_into, Some(pending_id), "{source:?}");
}

/// @verify=SLOT-SYNC-REPLAY.1.3 — a succeeded row is refused 409 not_replayable and an unknown
/// id is refused 404 slot_sync_row_not_found.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn non_failed_and_unknown_rows_are_refused() {
    let _serial = SERIAL.lock().await;
    clear_envs();
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    clear_outbox(&pg, alice.tenant).await;
    let succeeded_id =
        insert_outbox_row(&pg, alice.tenant, "embedding", "succeeded", 1, None).await;
    let unknown_id = Uuid::now_v7();

    let (status, body) = running
        .invoke(
            "tenant_services.slot_sync_replay",
            "dev:alice",
            json!({"id": succeeded_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "not_replayable", "{body}");
    let succeeded = row_state(&pg, succeeded_id).await;
    assert_eq!(succeeded.status, "succeeded", "{succeeded:?}");
    assert_eq!(succeeded.attempts, 1, "{succeeded:?}");
    assert!(succeeded.replayed_by.is_none(), "{succeeded:?}");

    let (status, body) = running
        .invoke(
            "tenant_services.slot_sync_replay",
            "dev:alice",
            json!({"id": unknown_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{body}");
    assert_eq!(body["type"], "slot_sync_row_not_found", "{body}");
    assert_eq!(
        event_count(&pg, alice.tenant, REPLAYED_EVENT).await,
        0,
        "a refused replay writes no audit event"
    );
}

/// @verify=SLOT-SYNC-REPLAY.1.4 — replaying an already pending row is idempotent: the row stays
/// pending unchanged and no second pending row is created.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn replaying_pending_row_is_idempotent() {
    let _serial = SERIAL.lock().await;
    clear_envs();
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    clear_outbox(&pg, alice.tenant).await;
    let pending_id = insert_pending_row(&pg, alice.tenant, "asr").await;

    for input in [json!({"id": pending_id}), json!({"service": "asr"})] {
        let (status, body) = running
            .invoke(
                "tenant_services.slot_sync_replay",
                "dev:alice",
                input.clone(),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{input}: {body}");
        assert_eq!(body["output"]["row"]["id"], json!(pending_id), "{body}");
        assert_eq!(body["output"]["row"]["status"], "pending", "{body}");
        assert_eq!(body["output"]["already_pending"], true, "{body}");
        assert_eq!(body["output"]["replayed"], false, "{body}");
    }
    assert_eq!(
        pending_ids(&pg, alice.tenant, "asr").await,
        vec![pending_id],
        "no second pending row is created"
    );
    let state = row_state(&pg, pending_id).await;
    assert_eq!(state.status, "pending", "{state:?}");
    assert_eq!(state.attempts, 0, "{state:?}");
    assert!(state.replayed_at.is_none(), "{state:?}");
    assert!(state.replayed_by.is_none(), "{state:?}");
    assert_eq!(
        event_count(&pg, alice.tenant, REPLAYED_EVENT).await,
        0,
        "an idempotent replay writes no audit event"
    );
}

/// @verify=SLOT-SYNC-REPLAY.2.1 — a caller without the tenant-admin authority of
/// `service_endpoint.set` cannot list or replay, and no outbox row changes.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn replay_requires_tenant_admin_authority() {
    let _serial = SERIAL.lock().await;
    clear_envs();
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    clear_outbox(&pg, alice.tenant).await;
    let failed_id = insert_failed_row(&pg, alice.tenant, "embedding", 1, Some("outage")).await;
    let member = add_member(&pg, alice.tenant, "member", "member").await;
    let viewer = add_member(&pg, alice.tenant, "viewer", "viewer").await;

    for token in [member.as_str(), viewer.as_str()] {
        let (status, body) = running
            .invoke(
                "tenant_services.slot_sync_list",
                token,
                json!({}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 403, "{token}: {body}");
        assert_eq!(body["type"], "action-forbidden", "{token}: {body}");
        let (status, body) = running
            .invoke(
                "tenant_services.slot_sync_replay",
                token,
                json!({"id": failed_id}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 403, "{token}: {body}");
        assert_eq!(body["type"], "action-forbidden", "{token}: {body}");
    }
    let state = row_state(&pg, failed_id).await;
    assert_eq!(state.status, "failed", "{state:?}");
    assert_eq!(state.attempts, 1, "{state:?}");
    assert!(state.replayed_by.is_none(), "{state:?}");
    assert_eq!(
        event_count(&pg, alice.tenant, REPLAYED_EVENT).await,
        0,
        "a refused replay writes no audit event"
    );
}

/// @verify=SLOT-SYNC-REPLAY.2.2 — a replay records the actor on the row and one audit event
/// names the row, service, attempts and last_error without any secret.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn replay_records_actor_and_audit_without_secret() {
    let _serial = SERIAL.lock().await;
    clear_envs();
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    clear_outbox(&pg, alice.tenant).await;
    let secret = "sk-audit-secret-12345";
    let raw_error =
        format!("upstream refused: Bearer {secret} at https://user:pw123@example.test/v1");
    let failed_id = insert_failed_row(&pg, alice.tenant, "embedding", 2, Some(&raw_error)).await;

    let (status, body) = running
        .invoke(
            "tenant_services.slot_sync_replay",
            "dev:alice",
            json!({"id": failed_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let state = row_state(&pg, failed_id).await;
    assert_eq!(state.replayed_by, Some(alice.user_id), "{state:?}");
    assert!(state.replayed_at.is_some(), "{state:?}");
    assert_eq!(state.status, "pending", "{state:?}");

    assert_eq!(
        event_count(&pg, alice.tenant, REPLAYED_EVENT).await,
        1,
        "exactly one audit event for the transition"
    );
    let (aggregate_id, payload) = latest_event(&pg, alice.tenant, REPLAYED_EVENT).await;
    assert_eq!(aggregate_id, failed_id);
    assert_eq!(payload["row_id"], json!(failed_id), "{payload}");
    assert_eq!(payload["service"], "embedding", "{payload}");
    assert_eq!(payload["attempts"], 2, "{payload}");
    let audit_error = payload["last_error"].as_str().expect("audit last_error");
    assert!(!audit_error.contains(secret), "{audit_error}");
    assert!(!audit_error.contains("pw123"), "{audit_error}");
    assert!(!audit_error.contains("user:"), "{audit_error}");
    let text = payload.to_string();
    assert!(!text.contains(secret), "{payload}");
    assert!(!text.contains("pw123"), "{payload}");
}

/// @verify=SLOT-SYNC-REPLAY.2.3 — the outbox list is tenant-scoped and bounded.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn slot_sync_list_is_tenant_scoped_and_bounded() {
    let _serial = SERIAL.lock().await;
    clear_envs();
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let bob = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let running = support::Running::start(&pg).await;
    clear_outbox(&pg, alice.tenant).await;
    clear_outbox(&pg, bob.tenant).await;
    let alice_ids = [
        insert_failed_row(&pg, alice.tenant, "embedding", 1, Some("a")).await,
        insert_failed_row(&pg, alice.tenant, "asr", 2, Some("b")).await,
        insert_outbox_row(&pg, alice.tenant, "embedding", "succeeded", 1, None).await,
    ];
    let bob_ids = [
        insert_failed_row(&pg, bob.tenant, "embedding", 1, Some("c")).await,
        insert_pending_row(&pg, bob.tenant, "asr").await,
    ];

    let (status, body) = running
        .invoke(
            "tenant_services.slot_sync_list",
            "dev:alice",
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let rows = body["output"]["rows"].as_array().expect("rows array");
    assert_eq!(rows.len(), 3, "{body}");
    let returned: HashSet<Uuid> = rows
        .iter()
        .map(|row| Uuid::parse_str(row["id"].as_str().expect("row id")).expect("row uuid"))
        .collect();
    let expected: HashSet<Uuid> = alice_ids.iter().copied().collect();
    assert_eq!(
        returned, expected,
        "only tenant A's rows are returned: {body}"
    );
    for bob_id in bob_ids {
        assert!(!returned.contains(&bob_id), "{body}");
    }
    assert_eq!(body["output"]["limit"], 200, "{body}");
    assert_eq!(body["output"]["truncated"], false, "{body}");
    assert_eq!(body["output"]["counts"]["total"], 3, "{body}");

    let (status, body) = running
        .invoke(
            "tenant_services.slot_sync_list",
            "dev:bob",
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let rows = body["output"]["rows"].as_array().expect("rows array");
    assert_eq!(rows.len(), 2, "{body}");
    let returned: HashSet<Uuid> = rows
        .iter()
        .map(|row| Uuid::parse_str(row["id"].as_str().expect("row id")).expect("row uuid"))
        .collect();
    let expected: HashSet<Uuid> = bob_ids.iter().copied().collect();
    assert_eq!(
        returned, expected,
        "only tenant B's rows are returned: {body}"
    );
}

/// @verify=SLOT-SYNC-REPLAY.3.1 — a failed row is never retried automatically by the drainer:
/// several drainer ticks leave it failed with the same attempts and last_error and make no
/// strata push.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn failed_row_is_not_retried_automatically() {
    let _serial = SERIAL.lock().await;
    clear_envs();
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (base, stub, task) = providers_stub().await;
    support::set_env(ALLOW_LOOPBACK, "1");
    setup_embedding_rag(&pg, alice.tenant, &base).await;
    let id = insert_failed_row(&pg, alice.tenant, "embedding", 2, Some("boom")).await;

    for _ in 0..3 {
        let batch = slot_sync::drain_pending(&pg.runtime, alice.tenant, None)
            .await
            .expect("drain pass");
        assert!(batch.outcomes.is_empty(), "{batch:?}");
        assert!(batch.failed.is_empty(), "{batch:?}");
    }
    let state = row_state(&pg, id).await;
    assert_eq!(state.status, "failed", "{state:?}");
    assert_eq!(state.attempts, 2, "{state:?}");
    assert_eq!(state.last_error.as_deref(), Some("boom"), "{state:?}");
    assert_eq!(stub.hits(), 0, "no strata push is made for a failed row");
    assert!(stub.puts().is_empty());
    assert!(pending_ids(&pg, alice.tenant, "embedding").await.is_empty());

    task.abort();
    clear_envs();
}

/// @verify=SLOT-SYNC-REPLAY.3.2 — the replay preserves the attempt history and last_error
/// until the next outcome; the next successful push clears last_error and increments attempts.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn replay_preserves_attempt_history_and_last_error() {
    let _serial = SERIAL.lock().await;
    clear_envs();
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let (base, stub, task) = providers_stub().await;
    support::set_env(ALLOW_LOOPBACK, "1");
    setup_embedding_rag(&pg, alice.tenant, &base).await;
    let id = insert_pending_row(&pg, alice.tenant, "embedding").await;
    mark_failed(&pg, alice.tenant, id, "first failure").await;
    mark_failed(&pg, alice.tenant, id, "second failure").await;
    let state = row_state(&pg, id).await;
    assert_eq!(state.status, "failed", "{state:?}");
    assert_eq!(state.attempts, 2, "{state:?}");
    assert_eq!(
        state.last_error.as_deref(),
        Some("second failure"),
        "{state:?}"
    );

    let (status, body) = running
        .invoke(
            "tenant_services.slot_sync_replay",
            "dev:alice",
            json!({"id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let state = row_state(&pg, id).await;
    assert_eq!(state.status, "pending", "{state:?}");
    assert_eq!(state.attempts, 2, "attempts are preserved: {state:?}");
    assert_eq!(
        state.last_error.as_deref(),
        Some("second failure"),
        "last_error is kept until the next outcome: {state:?}"
    );
    let history = history_rows(&pg, id).await;
    let attempts: Vec<_> = history.iter().filter(|row| row.kind == "attempt").collect();
    assert_eq!(
        attempts.len(),
        2,
        "prior attempt history is preserved: {history:?}"
    );
    let replays: Vec<_> = history.iter().filter(|row| row.kind == "replay").collect();
    assert_eq!(replays.len(), 1, "{history:?}");
    assert_eq!(replays[0].actor_id, Some(alice.user_id), "{history:?}");

    let batch = slot_sync::drain_pending(&pg.runtime, alice.tenant, None)
        .await
        .expect("drain the replayed embedding row");
    assert!(batch.failed.is_empty(), "{batch:?}");
    assert_eq!(batch.outcomes.len(), 1, "{batch:?}");
    assert_eq!(stub.puts().len(), 1, "one provider-set PUT");
    let state = row_state(&pg, id).await;
    assert_eq!(state.status, "succeeded", "{state:?}");
    assert_eq!(
        state.attempts, 3,
        "the successful push increments attempts: {state:?}"
    );
    assert!(
        state.last_error.is_none(),
        "the success clears last_error: {state:?}"
    );

    task.abort();
    clear_envs();
}

/// @verify=SLOT-SYNC-REPLAY.4.1 — a replay racing an enqueue and a second replay stays
/// consistent: exactly one pending row, no unique-index violation, one audit event, and the
/// second replay returns the pending row unchanged.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn replay_races_enqueue_and_second_replay_safely() {
    let _serial = SERIAL.lock().await;
    clear_envs();
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    clear_outbox(&pg, alice.tenant).await;
    let failed_id = insert_failed_row(&pg, alice.tenant, "llm_medium", 1, Some("outage")).await;

    let first = running.invoke(
        "tenant_services.slot_sync_replay",
        "dev:alice",
        json!({"id": failed_id}),
        None,
        None,
        None,
    );
    let second = running.invoke(
        "tenant_services.slot_sync_replay",
        "dev:alice",
        json!({"id": failed_id}),
        None,
        None,
        None,
    );
    let enqueue = async {
        let mut tx = begin_scoped(&pg.runtime, alice.tenant)
            .await
            .expect("scoped transaction for enqueue");
        let id = conveyor_store::slot_sync::enqueue_tx(&mut tx, alice.tenant, "llm_medium")
            .await
            .expect("enqueue a pending row");
        tx.commit().await.expect("commit enqueue");
        id
    };
    let ((s1, b1), (s2, b2), enqueued) = tokio::join!(first, second, enqueue);
    assert_eq!(s1, 200, "{b1}");
    assert_eq!(s2, 200, "{b2}");

    let pending = pending_ids(&pg, alice.tenant, "llm_medium").await;
    assert_eq!(
        pending.len(),
        1,
        "exactly one pending row exists: {pending:?}"
    );
    let pending_id = pending[0];
    assert_eq!(
        enqueued, pending_id,
        "the enqueue returned the one pending row"
    );
    for body in [&b1, &b2] {
        let output = &body["output"];
        if output["folded"].as_bool() == Some(true) {
            assert_eq!(output["target_id"], json!(pending_id), "{body}");
        } else {
            assert_eq!(output["row"]["id"], json!(pending_id), "{body}");
            assert_eq!(output["row"]["status"], "pending", "{body}");
        }
    }
    assert_eq!(
        event_count(&pg, alice.tenant, REPLAYED_EVENT).await,
        1,
        "one transition writes exactly one audit event"
    );
}

/// @verify=SLOT-SYNC-REPLAY.4.2 — a fold links the source failed row to the pending target,
/// preserves the source history and writes one audit event naming both ids.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fold_links_source_and_target_rows() {
    let _serial = SERIAL.lock().await;
    clear_envs();
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    clear_outbox(&pg, alice.tenant).await;
    let failed_id = insert_pending_row(&pg, alice.tenant, "llm_medium").await;
    mark_failed(&pg, alice.tenant, failed_id, "first failure").await;
    mark_failed(&pg, alice.tenant, failed_id, "second failure").await;
    let before = history_rows(&pg, failed_id).await;
    assert_eq!(before.len(), 2, "two attempt rows: {before:?}");
    let target_id = insert_pending_row(&pg, alice.tenant, "llm_medium").await;

    let (status, body) = running
        .invoke(
            "tenant_services.slot_sync_replay",
            "dev:alice",
            json!({"id": failed_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["folded"], true, "{body}");
    assert_eq!(body["output"]["target_id"], json!(target_id), "{body}");
    assert_eq!(
        body["output"]["row"]["folded_into"],
        json!(target_id),
        "{body}"
    );

    let source = row_state(&pg, failed_id).await;
    assert_eq!(source.status, "folded", "{source:?}");
    assert_eq!(source.folded_into, Some(target_id), "{source:?}");
    assert_eq!(source.replayed_by, Some(alice.user_id), "{source:?}");
    let target = row_state(&pg, target_id).await;
    assert_eq!(target.status, "pending", "{target:?}");
    assert_eq!(target.attempts, 2, "{target:?}");
    assert_eq!(
        target.last_error.as_deref(),
        Some("second failure"),
        "{target:?}"
    );

    let after = history_rows(&pg, failed_id).await;
    let target_text = target_id.to_string();
    for prior in &before {
        let found = after
            .iter()
            .find(|row| row.id == prior.id)
            .expect("prior history row preserved");
        assert_eq!(found, prior, "prior history row is unchanged");
    }
    assert!(
        after
            .iter()
            .any(|row| row.kind == "fold" && row.detail.as_deref() == Some(target_text.as_str())),
        "the fold history row names the target: {after:?}"
    );
    let target_history = history_rows(&pg, target_id).await;
    assert!(
        target_history
            .iter()
            .any(|row| row.kind == "replay" && row.actor_id == Some(alice.user_id)),
        "the target records the replay: {target_history:?}"
    );

    let (aggregate_id, payload) = latest_event(&pg, alice.tenant, REPLAYED_EVENT).await;
    assert_eq!(aggregate_id, failed_id);
    assert_eq!(payload["row_id"], json!(failed_id), "{payload}");
    assert_eq!(payload["folded_into"], json!(target_id), "{payload}");
    assert_eq!(payload["target_id"], json!(target_id), "{payload}");
    assert_eq!(
        event_count(&pg, alice.tenant, REPLAYED_EVENT).await,
        1,
        "one fold writes one audit event"
    );
}

/// @verify=SLOT-SYNC-REPLAY.5.1 — list filters by status and service, paginates with a cursor
/// and reports counts over the full set including failures beyond the page.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn list_filters_paginates_and_counts_beyond_bound() {
    let _serial = SERIAL.lock().await;
    clear_envs();
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    clear_outbox(&pg, alice.tenant).await;
    sqlx::query(
        "INSERT INTO slot_sync_outbox (tenant_id, service, status, attempts, created_at)
         SELECT $1, 'embedding', 'failed', 1, now() + (n::text || ' milliseconds')::interval
           FROM generate_series(1, 205) AS g(n)",
    )
    .bind(alice.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("insert 205 failed embedding rows");
    sqlx::query(
        "INSERT INTO slot_sync_outbox (tenant_id, service, status, attempts)
         SELECT $1, 'embedding', 'succeeded', 1
           FROM generate_series(1, 25) AS g(n)",
    )
    .bind(alice.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("insert 25 succeeded embedding rows");
    sqlx::query(
        "INSERT INTO slot_sync_outbox (tenant_id, service, status, attempts, created_at)
         SELECT $1, 'asr', 'failed', 1, now() + (n::text || ' milliseconds')::interval
           FROM generate_series(1, 205) AS g(n)",
    )
    .bind(alice.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("insert 205 failed asr rows");

    let index: Option<String> = sqlx::query_scalar(
        "SELECT indexdef FROM pg_indexes
          WHERE schemaname = 'public' AND indexname = 'slot_sync_outbox_failed_idx'",
    )
    .fetch_optional(&pg.super_pool)
    .await
    .expect("read the failed partial index");
    let index = index.expect("slot_sync_outbox_failed_idx exists");
    assert!(index.contains("WHERE"), "{index}");
    assert!(index.contains("failed"), "{index}");

    let (status, first) = running
        .invoke(
            "tenant_services.slot_sync_list",
            "dev:alice",
            json!({"status": "failed", "service": "embedding"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{first}");
    let rows = first["output"]["rows"].as_array().expect("rows array");
    assert_eq!(rows.len(), 200, "the page holds the 200-row bound");
    assert_eq!(first["output"]["truncated"], true, "{first}");
    assert_eq!(first["output"]["counts"]["failed"], 205, "{first}");
    assert_eq!(first["output"]["counts"]["succeeded"], 25, "{first}");
    assert_eq!(first["output"]["counts"]["pending"], 0, "{first}");
    assert_eq!(first["output"]["counts"]["total"], 230, "{first}");
    assert!(
        rows.iter()
            .all(|row| row["status"] == "failed" && row["service"] == "embedding"),
        "the page carries only matching rows"
    );
    let cursor = first["output"]["next_cursor"]
        .as_str()
        .expect("next cursor")
        .to_owned();
    let first_ids: HashSet<String> = rows
        .iter()
        .map(|row| row["id"].as_str().expect("id").to_owned())
        .collect();

    let (status, second) = running
        .invoke(
            "tenant_services.slot_sync_list",
            "dev:alice",
            json!({"status": "failed", "service": "embedding", "cursor": cursor}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{second}");
    let rows = second["output"]["rows"].as_array().expect("rows array");
    assert_eq!(rows.len(), 5, "the remaining 5 failures are on page two");
    assert_eq!(second["output"]["truncated"], false, "{second}");
    assert!(second["output"]["next_cursor"].is_null(), "{second}");
    assert_eq!(second["output"]["counts"]["failed"], 205, "{second}");
    assert_eq!(second["output"]["counts"]["total"], 230, "{second}");
    for row in rows {
        let id = row["id"].as_str().expect("id");
        assert!(!first_ids.contains(id), "page two repeats no page-one row");
        assert_eq!(row["status"], "failed");
        assert_eq!(row["service"], "embedding");
    }
}

/// @verify=SLOT-SYNC-REPLAY.5.2 — a replay appends a history row with the replay epoch, actor
/// and time, and the prior attempt and replay rows stay unchanged.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn replay_appends_history_row() {
    let _serial = SERIAL.lock().await;
    clear_envs();
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    clear_outbox(&pg, alice.tenant).await;
    let id = insert_pending_row(&pg, alice.tenant, "asr").await;
    mark_failed(&pg, alice.tenant, id, "e1").await;
    mark_failed(&pg, alice.tenant, id, "e2").await;

    let (status, body) = running
        .invoke(
            "tenant_services.slot_sync_replay",
            "dev:alice",
            json!({"id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    mark_failed(&pg, alice.tenant, id, "e3").await;
    let before = history_rows(&pg, id).await;
    let counts = |rows: &[HistoryRow]| {
        (
            rows.iter().filter(|row| row.kind == "attempt").count(),
            rows.iter().filter(|row| row.kind == "replay").count(),
        )
    };
    assert_eq!(counts(&before), (3, 1), "{before:?}");
    let first_replay = before
        .iter()
        .find(|row| row.kind == "replay")
        .expect("previous replay row");
    assert_eq!(first_replay.epoch, 1, "{first_replay:?}");
    assert_eq!(
        first_replay.actor_id,
        Some(alice.user_id),
        "{first_replay:?}"
    );

    let (status, body) = running
        .invoke(
            "tenant_services.slot_sync_replay",
            "dev:alice",
            json!({"id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let after = history_rows(&pg, id).await;
    assert_eq!(counts(&after), (3, 2), "{after:?}");
    for prior in &before {
        let found = after
            .iter()
            .find(|row| row.id == prior.id)
            .expect("prior history row preserved");
        assert_eq!(found, prior, "prior attempt and replay rows are unchanged");
    }
    let second_replay = after
        .iter()
        .find(|row| row.kind == "replay" && row.epoch == 2)
        .expect("a new history row records the second replay epoch");
    assert_eq!(
        second_replay.actor_id,
        Some(alice.user_id),
        "{second_replay:?}"
    );
    assert_eq!(second_replay.attempts, 3, "{second_replay:?}");
    assert!(
        second_replay.created_at >= first_replay.created_at,
        "the new row records its time"
    );
    let state = row_state(&pg, id).await;
    assert_eq!(state.status, "pending", "{state:?}");
    assert_eq!(state.attempts, 3, "{state:?}");
    assert_eq!(state.replayed_by, Some(alice.user_id), "{state:?}");
}

/// @verify=SLOT-SYNC-REPLAY.6.1 — a strata failure carrying a bearer token, URL userinfo and a
/// long body is redacted and length-capped in the stored row and in the replay audit payload.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn last_error_secret_is_redacted_in_row_and_audit() {
    let _serial = SERIAL.lock().await;
    clear_envs();
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let (base, stub, task) = providers_stub().await;
    support::set_env(ALLOW_LOOPBACK, "1");
    setup_embedding_rag(&pg, alice.tenant, &base).await;
    let token = "sk-live-abc123456789";
    let userinfo_password = "supersecretpw";
    let query_key = "tok-xyz987654321";
    stub.fail_with(
        503,
        json!({
            "error": format!("upstream refused Bearer {token} for https://user:{userinfo_password}@strata.example/v1?api_key={query_key}"),
            "pad": "x".repeat(2000),
        }),
    );
    let id = insert_pending_row(&pg, alice.tenant, "embedding").await;

    let batch = slot_sync::drain_pending(&pg.runtime, alice.tenant, None)
        .await
        .expect("drain the failing push");
    assert_eq!(batch.failed.len(), 1, "{batch:?}");
    assert!(batch.outcomes.is_empty(), "{batch:?}");
    let batch_error = &batch.failed[0].error;
    assert!(!batch_error.contains(token), "{batch_error}");
    assert!(!batch_error.contains(userinfo_password), "{batch_error}");
    assert!(!batch_error.contains(query_key), "{batch_error}");
    assert!(
        batch_error.chars().count() <= ERROR_TEXT_MAX_CHARS,
        "{batch_error}"
    );

    let state = row_state(&pg, id).await;
    assert_eq!(state.status, "failed", "{state:?}");
    let stored = state.last_error.as_deref().expect("stored last_error");
    assert!(!stored.contains(token), "{stored}");
    assert!(!stored.contains(userinfo_password), "{stored}");
    assert!(!stored.contains("user:"), "{stored}");
    assert!(!stored.contains(query_key), "{stored}");
    assert!(
        stored.chars().count() <= ERROR_TEXT_MAX_CHARS,
        "stored last_error is length-capped: {}",
        stored.chars().count()
    );

    let (status, body) = running
        .invoke(
            "tenant_services.slot_sync_replay",
            "dev:alice",
            json!({"id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let (_, payload) = latest_event(&pg, alice.tenant, REPLAYED_EVENT).await;
    let audit_text = payload.to_string();
    assert!(!audit_text.contains(token), "{payload}");
    assert!(!audit_text.contains(userinfo_password), "{payload}");
    assert!(!audit_text.contains("user:"), "{payload}");
    assert!(!audit_text.contains(query_key), "{payload}");
    let audit_error = payload["last_error"].as_str().expect("audit last_error");
    assert!(
        audit_error.chars().count() <= ERROR_TEXT_MAX_CHARS,
        "{audit_error}"
    );
    assert!(audit_error.contains("[redacted]"), "{audit_error}");

    task.abort();
    clear_envs();
}

/// @verify=SLOT-SYNC-REPLAY.6.2 — a cross-tenant id returns 404 slot_sync_row_not_found and a
/// non-admin caller is denied; neither changes an outbox or audit row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cross_tenant_and_non_admin_are_refused() {
    let _serial = SERIAL.lock().await;
    clear_envs();
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let _bob = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let running = support::Running::start(&pg).await;
    clear_outbox(&pg, alice.tenant).await;
    let failed_id = insert_failed_row(&pg, alice.tenant, "embedding", 2, Some("outage")).await;
    let member = add_member(&pg, alice.tenant, "member", "member").await;

    let (status, body) = running
        .invoke(
            "tenant_services.slot_sync_replay",
            "dev:bob",
            json!({"id": failed_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{body}");
    assert_eq!(body["type"], "slot_sync_row_not_found", "{body}");

    let (status, body) = running
        .invoke(
            "tenant_services.slot_sync_replay",
            &member,
            json!({"id": failed_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 403, "{body}");
    assert_eq!(body["type"], "action-forbidden", "{body}");

    let state = row_state(&pg, failed_id).await;
    assert_eq!(state.status, "failed", "no outbox row changed: {state:?}");
    assert_eq!(state.attempts, 2, "{state:?}");
    assert_eq!(state.last_error.as_deref(), Some("outage"), "{state:?}");
    assert!(state.replayed_at.is_none(), "{state:?}");
    assert!(state.replayed_by.is_none(), "{state:?}");
    assert_eq!(
        event_count(&pg, alice.tenant, REPLAYED_EVENT).await,
        0,
        "no audit row changed"
    );
}

/// @verify=SLOT-SYNC-REPLAY.6.3 — an unknown service is refused 422 unknown_service and no row
/// is changed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unknown_service_is_422_unknown_service() {
    let _serial = SERIAL.lock().await;
    clear_envs();
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    clear_outbox(&pg, alice.tenant).await;
    let failed_id = insert_failed_row(&pg, alice.tenant, "embedding", 1, Some("outage")).await;

    for service in ["tts", "not_a_service", "llm"] {
        let (status, body) = running
            .invoke(
                "tenant_services.slot_sync_replay",
                "dev:alice",
                json!({"service": service}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 422, "{service}: {body}");
        assert_eq!(body["type"], "unknown_service", "{service}: {body}");
        assert_eq!(body["errors"][0]["field"], "service", "{service}: {body}");
    }
    let state = row_state(&pg, failed_id).await;
    assert_eq!(state.status, "failed", "{state:?}");
    assert_eq!(state.attempts, 1, "{state:?}");
    assert!(state.replayed_by.is_none(), "{state:?}");
    assert_eq!(
        event_count(&pg, alice.tenant, REPLAYED_EVENT).await,
        0,
        "a refused replay writes no audit event"
    );
}
