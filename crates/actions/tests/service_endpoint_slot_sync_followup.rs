//! conveyor#3533 — tenant-services v1 followups (TSFU.1.1–TSFU.3.2).
//!
//! P1: slot sync skips internal, non-public and resolved-private destinations, and the estate
//! gateway in any form but https on the default port, and non-OpenAI chat formats instead of calling strata or failing the outbox.
//! P2: a sealed `<service>.token` change enqueues slot sync, and matching local state is not
//! proof that strata still holds the registration key.
//! P3: a catalogued external `strata_ingest` action follows the uniform dependency rule and
//! sends Bearer only; a tenant URL without a tenant token is refused before any request.

use crate::support;

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use conveyor_actions::integrations::slot_sync;
use conveyor_actions::integrations::strata_dependency;
use conveyor_actions::{
    ActionKind, ActionSpec, AgentHints, AgentTier, Authority, Confirm, Effect, HandlerRef,
    InvokeRequest, Registry, SchemaRef, Scope, Tenancy,
};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use serde_json::{Value, json};
use uuid::Uuid;

/// Process-global environment and stub serialization.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const INGEST_URL_ENV: &str = "CONVEYOR_EXTERNAL_STRATA_INGEST_URL";
const ALLOW_LOOPBACK: &str = "CONVEYOR_PROBE_ALLOW_LOOPBACK";
const SLOT_DNS_ENV: &str = "CONVEYOR_SLOT_SYNC_TEST_DNS";

/// Only touch this module's private DNS seam and the minted-token cache. The shared
/// `CONVEYOR_PROBE_ALLOW_LOOPBACK` stays armed (the suite baseline) so a concurrent module's
/// loopback stub is never refused; the strata fakes are reached through tenant override rows,
/// not process environment URLs, so no shared endpoint variable is mutated.
fn clear_envs() {
    support::unset_env(SLOT_DNS_ENV);
    strata_dependency::clear_minted_token_cache();
}

fn clear_ingest_envs() {
    for var in [
        INGEST_URL_ENV,
        "CONVEYOR_STRATA_INGEST_URL",
        "STRATA_INGEST_URL",
    ] {
        support::unset_env(var);
    }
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
/// request and keeps the resulting provider set, modelling strata's stored `api_key`.
#[derive(Clone, Default)]
struct ProvidersStub {
    view: Arc<Mutex<Value>>,
    puts: Arc<Mutex<Vec<Value>>>,
    secrets: Arc<Mutex<HashMap<String, String>>>,
    headers: Arc<Mutex<Vec<HashMap<String, String>>>>,
    gets: Arc<AtomicUsize>,
    requests: Arc<AtomicUsize>,
}

impl ProvidersStub {
    fn set_view(&self, view: Value) {
        *self.view.lock().unwrap_or_else(|p| p.into_inner()) = view;
    }

    fn view(&self) -> Value {
        self.view.lock().unwrap_or_else(|p| p.into_inner()).clone()
    }

    fn puts(&self) -> Vec<Value> {
        self.puts.lock().unwrap_or_else(|p| p.into_inner()).clone()
    }

    fn last_put(&self) -> Value {
        self.puts
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .last()
            .cloned()
            .unwrap_or(Value::Null)
    }

    fn gets(&self) -> usize {
        self.gets.load(Ordering::SeqCst)
    }

    fn hits(&self) -> usize {
        self.requests.load(Ordering::SeqCst)
    }
}

async fn providers_get(State(state): State<ProvidersStub>, headers: HeaderMap) -> Json<Value> {
    state.requests.fetch_add(1, Ordering::SeqCst);
    state.gets.fetch_add(1, Ordering::SeqCst);
    state
        .headers
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .push(header_map(&headers));
    let view = state.view.lock().unwrap_or_else(|p| p.into_inner()).clone();
    Json(view)
}

async fn providers_put(
    State(state): State<ProvidersStub>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Json<Value> {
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
    Json(view.clone())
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

/// Register the tenant's destination override for the strata owner service, so slot sync's
/// uniform dependency rule reaches the fake provider-set server without touching shared env.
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

async fn pending_services(pg: &support::Pg, tenant: TenantId) -> Vec<String> {
    sqlx::query_scalar::<_, String>(
        "SELECT service FROM slot_sync_outbox
          WHERE tenant_id = $1 AND status = 'pending'
          ORDER BY service",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the slot_sync_outbox")
}

async fn latest_outbox_row(
    pg: &support::Pg,
    tenant: TenantId,
    service: &str,
) -> (String, Option<String>, Option<String>) {
    sqlx::query_as::<_, (String, Option<String>, Option<String>)>(
        "SELECT status, last_error, skip_reason FROM slot_sync_outbox
          WHERE tenant_id = $1 AND service = $2
          ORDER BY created_at DESC, id DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(service)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the slot_sync_outbox row")
}

async fn state_rows(pg: &support::Pg, tenant: TenantId, service: &str) -> i64 {
    sqlx::query_scalar::<_, i64>(
        "SELECT count(*)::bigint FROM slot_sync_state WHERE tenant_id = $1 AND service = $2",
    )
    .bind(tenant.as_uuid())
    .bind(service)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count slot_sync_state")
}

/// `@verify=TSFU.1.1`, `@verify=TSPG.1.3` — the estate gateway host (`api.nonagentic.ai`) on another
/// port is skipped with its reason recorded, never pushed, and never marked failed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn gateway_host_on_another_port_is_skipped_not_pushed() {
    let _serial = SERIAL.lock().await;
    clear_envs();
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (base, stub, task) = providers_stub().await;
    support::set_env(ALLOW_LOOPBACK, "1");
    support::seal_tenant_secret(
        &pg,
        alice.tenant,
        "strata_rag.token",
        "strata-platform-token",
    )
    .await;
    support::seal_tenant_secret(&pg, alice.tenant, "llm_medium.token", "sk-chat-secret").await;
    register_strata_owner(&pg, alice.tenant, "strata_rag", &base).await;
    register_endpoint_row(
        &pg,
        alice.tenant,
        "llm_medium",
        "https://api.nonagentic.ai:8443/inference-router/v1",
        "openai_chat",
        "router-model",
    )
    .await;

    let batch = slot_sync::drain_pending(&pg.runtime, alice.tenant, None)
        .await
        .expect("drain the slot outbox");
    assert!(batch.failed.is_empty(), "{batch:?}");
    assert_eq!(batch.outcomes.len(), 1, "{batch:?}");
    let outcome = &batch.outcomes[0];
    assert!(
        outcome.skipped,
        "must skip the gateway host on another port: {outcome:?}"
    );
    assert!(
        outcome
            .skip_reason
            .as_deref()
            .is_some_and(|reason| reason.contains("platform_gateway_url_not_https_default")),
        "{outcome:?}"
    );
    assert!(!outcome.api_key_sent, "{outcome:?}");
    assert_eq!(
        stub.hits(),
        0,
        "no strata providers GET/PUT for a skipped row"
    );
    assert!(stub.puts().is_empty(), "no PUT body was fabricated");
    assert!(pending_services(&pg, alice.tenant).await.is_empty());
    let (status, last_error, skip_reason) =
        latest_outbox_row(&pg, alice.tenant, "llm_medium").await;
    assert_eq!(
        status, "succeeded",
        "the outbox row completes as succeeded: {last_error:?}"
    );
    assert!(
        last_error.is_none(),
        "a skipped success must not store its reason as a failure: {last_error:?}"
    );
    assert!(
        skip_reason
            .as_deref()
            .is_some_and(|reason| reason.contains("platform_gateway_url_not_https_default")),
        "the outbox row records the skip reason: {skip_reason:?}"
    );
    assert_eq!(state_rows(&pg, alice.tenant, "llm_medium").await, 0);

    task.abort();
    clear_envs();
}

/// Seed a tenant whose strata_rag owner is the providers stub and whose gateway host resolves to a
/// non-public address.
async fn gateway_tenant(base: &str) -> (support::Pg, TenantId) {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::set_env(ALLOW_LOOPBACK, "1");
    support::set_env(SLOT_DNS_ENV, "api.nonagentic.ai=10.0.0.9");
    support::seal_tenant_secret(
        &pg,
        alice.tenant,
        "strata_rag.token",
        "strata-platform-token",
    )
    .await;
    register_strata_owner(&pg, alice.tenant, "strata_rag", base).await;
    (pg, alice.tenant)
}

/// @verify=TSPG.1.1 — the estate gateway over https on the default port is pushed with the
/// registration's own token, although the host resolves to a non-public address.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn estate_gateway_is_pushed_with_its_own_token() {
    let _serial = SERIAL.lock().await;
    clear_envs();
    let (base, stub, task) = providers_stub().await;
    let (pg, tenant) = gateway_tenant(&base).await;
    support::seal_tenant_secret(&pg, tenant, "embedding.token", "gateway-secret").await;
    let url = "https://api.nonagentic.ai/embedding/v1";
    register_endpoint_row(&pg, tenant, "embedding", url, "openai_embeddings", "bge-m3").await;

    let batch = slot_sync::drain_pending(&pg.runtime, tenant, None)
        .await
        .expect("drain the slot outbox");
    assert!(batch.failed.is_empty(), "{batch:?}");
    assert_eq!(batch.outcomes.len(), 1, "{batch:?}");
    assert!(!batch.outcomes[0].skipped, "{batch:?}");
    let put = stub.last_put();
    assert_eq!(put["embed"]["base_url"], url, "{put}");
    assert_eq!(put["embed"]["api_key"], "gateway-secret", "{put}");

    task.abort();
    clear_envs();
}

/// @verify=TSPG.1.2 — a gateway registration whose token the deployment minted is skipped with its
/// reason: the envelope is never pushed and the row never fails.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn minted_gateway_credential_is_skipped_not_failed() {
    let _serial = SERIAL.lock().await;
    clear_envs();
    let (base, stub, task) = providers_stub().await;
    let (pg, tenant) = gateway_tenant(&base).await;
    support::seal_tenant_secret(
        &pg,
        tenant,
        "llm_medium.token",
        r#"{"source":"licences","token":"minted-bearer"}"#,
    )
    .await;
    register_endpoint_row(
        &pg,
        tenant,
        "llm_medium",
        "https://api.nonagentic.ai/inference-router/v1",
        "openai_chat",
        "router-model",
    )
    .await;

    let batch = slot_sync::drain_pending(&pg.runtime, tenant, None)
        .await
        .expect("drain the slot outbox");
    assert!(batch.failed.is_empty(), "{batch:?}");
    assert_eq!(stub.hits(), 0, "no strata call for a minted credential");
    let (status, last_error, skip_reason) = latest_outbox_row(&pg, tenant, "llm_medium").await;
    assert_eq!(status, "succeeded", "{last_error:?}");
    assert!(
        skip_reason
            .as_deref()
            .is_some_and(|reason| reason.starts_with("minted_credential:")),
        "{skip_reason:?}"
    );

    task.abort();
    clear_envs();
}

/// @verify=TSPG.2.1 — a registration skipped under the old gateway rule is re-enqueued once and
/// pushed; a registration skipped for another reason is not.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn released_gateway_skips_are_requeued_once() {
    let _serial = SERIAL.lock().await;
    clear_envs();
    let (base, stub, task) = providers_stub().await;
    let (pg, tenant) = gateway_tenant(&base).await;
    let url = "https://api.nonagentic.ai/embedding/v1";
    let old = "platform_internal_destination: host api.nonagentic.ai is strata's own platform \
               endpoint";
    // `embedding` was skipped before migration 0336 (reason in last_error), `reranker` after it.
    for (service, format, destination, skip_reason, last_error) in [
        ("embedding", "openai_embeddings", url, None, Some(old)),
        ("reranker", "cohere_rerank", url, Some(old), None),
        (
            "llm_medium",
            "openai_chat",
            "https://10.0.0.5/v1",
            Some("non_public_destination: host 10.0.0.5 is not a public unicast address"),
            None,
        ),
    ] {
        let secret = format!("{service}.token");
        support::seal_tenant_secret(&pg, tenant, &secret, "gateway-secret").await;
        register_endpoint_row(&pg, tenant, service, destination, format, "m-1").await;
        sqlx::query(
            "UPDATE slot_sync_outbox
                SET status = 'succeeded', attempts = 1, skip_reason = $3, last_error = $4
              WHERE tenant_id = $1 AND service = $2",
        )
        .bind(tenant.as_uuid())
        .bind(service)
        .bind(skip_reason)
        .bind(last_error)
        .execute(&pg.super_pool)
        .await
        .expect("record the old skip");
    }

    let requeued = slot_sync::requeue_released_skips(&pg.runtime, tenant)
        .await
        .expect("requeue the released skips");
    assert_eq!(requeued, 2);
    assert_eq!(
        pending_services(&pg, tenant).await,
        ["embedding", "reranker"]
    );
    let batch = slot_sync::drain_pending(&pg.runtime, tenant, None)
        .await
        .expect("drain the requeued rows");
    assert!(batch.failed.is_empty(), "{batch:?}");
    assert_eq!(stub.puts().len(), 2, "{batch:?}");
    assert_eq!(stub.puts()[0]["embed"]["base_url"], url);
    assert_eq!(stub.puts()[1]["rerank"]["base_url"], url);

    let again = slot_sync::requeue_released_skips(&pg.runtime, tenant)
        .await
        .expect("requeue again");
    assert_eq!(again, 0, "a pushed registration is not requeued");
    assert!(pending_services(&pg, tenant).await.is_empty());

    task.abort();
    clear_envs();
}

/// @verify=TSFU.1.2 — a non-public literal destination (`10.0.0.5`) is skipped while a public
/// literal destination syncs its `embed` slot (one GET, one PUT).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn non_public_destination_is_skipped_public_syncs() {
    let _serial = SERIAL.lock().await;
    clear_envs();
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let bob = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let (base, stub, task) = providers_stub().await;
    support::set_env(ALLOW_LOOPBACK, "1");
    for (tenant, token) in [
        (alice.tenant, "sk-embed-alice"),
        (bob.tenant, "sk-embed-bob"),
    ] {
        support::seal_tenant_secret(&pg, tenant, "strata_rag.token", "strata-platform-token").await;
        support::seal_tenant_secret(&pg, tenant, "embedding.token", token).await;
        register_strata_owner(&pg, tenant, "strata_rag", &base).await;
    }
    register_endpoint_row(
        &pg,
        alice.tenant,
        "embedding",
        "https://10.0.0.5/v1",
        "openai_embeddings",
        "embed-model",
    )
    .await;
    register_endpoint_row(
        &pg,
        bob.tenant,
        "embedding",
        "https://93.184.216.34/v1",
        "openai_embeddings",
        "embed-model",
    )
    .await;

    let skipped = slot_sync::drain_pending(&pg.runtime, alice.tenant, None)
        .await
        .expect("drain alice");
    assert!(skipped.failed.is_empty(), "{skipped:?}");
    assert_eq!(skipped.outcomes.len(), 1, "{skipped:?}");
    assert!(skipped.outcomes[0].skipped, "{skipped:?}");
    assert!(
        skipped.outcomes[0]
            .skip_reason
            .as_deref()
            .is_some_and(|reason| reason.contains("non_public")),
        "{skipped:?}"
    );
    assert_eq!(stub.hits(), 0, "the non-public row never calls strata");
    let (status, last_error, skip_reason) = latest_outbox_row(&pg, alice.tenant, "embedding").await;
    assert_eq!(status, "succeeded");
    assert!(last_error.is_none(), "{last_error:?}");
    assert!(
        skip_reason
            .as_deref()
            .is_some_and(|reason| reason.contains("non_public")),
        "{skip_reason:?}"
    );

    let synced = slot_sync::drain_pending(&pg.runtime, bob.tenant, None)
        .await
        .expect("drain bob");
    assert!(synced.failed.is_empty(), "{synced:?}");
    assert_eq!(synced.outcomes.len(), 1, "{synced:?}");
    let outcome = &synced.outcomes[0];
    assert!(!outcome.skipped, "the public row syncs: {outcome:?}");
    assert_eq!(outcome.owner, "strata_rag");
    assert_eq!(outcome.slot, "embed");
    assert!(outcome.api_key_sent, "{outcome:?}");
    assert_eq!(stub.gets(), 1);
    let puts = stub.puts();
    assert_eq!(puts.len(), 1, "one PUT for the public row");
    assert_eq!(
        puts[0]["embed"]["base_url"],
        json!("https://93.184.216.34/v1")
    );
    assert_eq!(puts[0]["embed"]["api_key"], json!("sk-embed-bob"));
    assert_eq!(puts[0]["embed"]["dialect"], json!("openai"));

    task.abort();
    clear_envs();
}

/// @verify=TSFU.1.3 — a chat-slot registration whose format is not `openai_chat`
/// (`anthropic_messages`, `google_generate_content`, `inference_router`) is skipped, calls no
/// strata at all, and leaves the owner's other slots untouched; `openai_chat` still syncs.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unsupported_chat_format_is_skipped_not_pushed() {
    let _serial = SERIAL.lock().await;
    clear_envs();
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (base, stub, task) = providers_stub().await;
    support::set_env(ALLOW_LOOPBACK, "1");
    support::seal_tenant_secret(
        &pg,
        alice.tenant,
        "strata_rag.token",
        "strata-platform-token",
    )
    .await;
    support::seal_tenant_secret(&pg, alice.tenant, "llm_medium.token", "sk-chat-secret").await;
    register_strata_owner(&pg, alice.tenant, "strata_rag", &base).await;
    let initial_view = json!({
        "embed": {
            "source": "tenant", "base_url": "https://93.184.216.34/v1",
            "dialect": "openai", "model": "embed-model", "has_api_key": true
        },
        "rerank": {
            "source": "tenant", "base_url": "https://93.184.216.34/v1",
            "dialect": "cohere", "model": "rerank-model", "has_api_key": true
        },
        "chat": {"source": "default", "dialect": "openai", "model": "local"}
    });
    stub.set_view(initial_view.clone());
    register_endpoint_row(
        &pg,
        alice.tenant,
        "llm_medium",
        "https://93.184.216.34/v1",
        "openai_chat",
        "chat-model",
    )
    .await;

    for format in [
        "anthropic_messages",
        "google_generate_content",
        "inference_router",
    ] {
        sqlx::query(
            "UPDATE tenant_service_endpoint SET api_format = $3
              WHERE tenant_id = $1 AND service = $2",
        )
        .bind(alice.tenant_id)
        .bind("llm_medium")
        .bind(format)
        .execute(&pg.super_pool)
        .await
        .expect("update the chat format");
        let batch = slot_sync::drain_pending(&pg.runtime, alice.tenant, None)
            .await
            .expect("drain the chat slot");
        assert!(batch.failed.is_empty(), "{format}: {batch:?}");
        assert_eq!(batch.outcomes.len(), 1, "{format}: {batch:?}");
        assert!(batch.outcomes[0].skipped, "{format}: {batch:?}");
        assert!(
            batch.outcomes[0]
                .skip_reason
                .as_deref()
                .is_some_and(|reason| reason.contains("unsupported_chat_format")),
            "{format}: {batch:?}"
        );
        assert_eq!(stub.hits(), 0, "{format} must not call strata at all");
        assert_eq!(
            stub.view(),
            initial_view,
            "{format} must leave the owner's other slots untouched"
        );
        assert!(pending_services(&pg, alice.tenant).await.is_empty());
        let (status, last_error, skip_reason) =
            latest_outbox_row(&pg, alice.tenant, "llm_medium").await;
        assert_eq!(status, "succeeded");
        assert!(last_error.is_none(), "{last_error:?}");
        assert!(
            skip_reason
                .as_deref()
                .is_some_and(|reason| reason.contains("unsupported_chat_format")),
            "{skip_reason:?}"
        );
    }

    // Control: openai_chat is the one chat format strata holds.
    sqlx::query(
        "UPDATE tenant_service_endpoint SET api_format = 'openai_chat'
          WHERE tenant_id = $1 AND service = 'llm_medium'",
    )
    .bind(alice.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("restore openai_chat");
    let control = slot_sync::drain_pending(&pg.runtime, alice.tenant, None)
        .await
        .expect("drain openai_chat");
    assert!(control.failed.is_empty(), "{control:?}");
    assert!(!control.outcomes[0].skipped, "{control:?}");
    assert_eq!(control.outcomes[0].slot, "chat");
    let puts = stub.puts();
    assert_eq!(puts.len(), 1, "openai_chat syncs one chat connection");
    assert_eq!(
        puts[0]["chat"]["base_url"],
        json!("https://93.184.216.34/v1")
    );
    assert_eq!(puts[0]["chat"]["api_key"], json!("sk-chat-secret"));
    assert_eq!(
        puts[0]["embed"]["base_url"],
        json!("https://93.184.216.34/v1"),
        "the sibling embed slot stays untouched and keyless"
    );
    assert!(puts[0]["embed"].get("api_key").is_none());

    task.abort();
    clear_envs();
}

/// @verify=TSFU.1.4 — a hostname resolving only to private addresses is skipped before any
/// strata provider call.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn resolved_private_destination_is_skipped() {
    let _serial = SERIAL.lock().await;
    clear_envs();
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (base, stub, task) = providers_stub().await;
    support::set_env(ALLOW_LOOPBACK, "1");
    support::set_env(SLOT_DNS_ENV, "vlm.example.com=10.0.0.5");
    support::seal_tenant_secret(
        &pg,
        alice.tenant,
        "strata_ingest.token",
        "strata-ingest-token",
    )
    .await;
    support::seal_tenant_secret(&pg, alice.tenant, "vlm.token", "sk-vision-secret").await;
    register_strata_owner(&pg, alice.tenant, "strata_ingest", &base).await;
    register_endpoint_row(
        &pg,
        alice.tenant,
        "vlm",
        "https://vlm.example.com/v1",
        "openai_chat",
        "vision-model",
    )
    .await;

    let batch = slot_sync::drain_pending(&pg.runtime, alice.tenant, None)
        .await
        .expect("drain the vlm slot");
    assert!(batch.failed.is_empty(), "{batch:?}");
    assert_eq!(batch.outcomes.len(), 1, "{batch:?}");
    let outcome = &batch.outcomes[0];
    assert!(
        outcome.skipped,
        "the resolved-private host must be skipped: {outcome:?}"
    );
    assert!(
        outcome
            .skip_reason
            .as_deref()
            .is_some_and(|reason| reason.contains("non_public_resolved_address")),
        "{outcome:?}"
    );
    assert_eq!(
        stub.hits(),
        0,
        "no strata provider PUT/GET after the resolved-address refusal"
    );
    assert!(stub.puts().is_empty());
    assert!(pending_services(&pg, alice.tenant).await.is_empty());
    let (status, last_error, skip_reason) = latest_outbox_row(&pg, alice.tenant, "vlm").await;
    assert_eq!(status, "succeeded");
    assert!(last_error.is_none(), "{last_error:?}");
    assert!(
        skip_reason
            .as_deref()
            .is_some_and(|reason| reason.contains("non_public_resolved_address")),
        "{skip_reason:?}"
    );
    assert_eq!(state_rows(&pg, alice.tenant, "vlm").await, 0);

    task.abort();
    clear_envs();
}

/// @verify=TSFU.2.1 — inserting, updating or deleting a slot-synced `<service>.token` secret
/// enqueues a pending outbox row for that service only; an unrelated secret enqueues nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn secret_change_enqueues_slot_sync() {
    let _serial = SERIAL.lock().await;
    clear_envs();
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;

    support::seal_tenant_secret(&pg, alice.tenant, "llm_medium.token", "sk-chat-first").await;
    assert_eq!(
        pending_services(&pg, alice.tenant).await,
        vec!["llm_medium".to_owned()],
        "creating llm_medium.token enqueues llm_medium"
    );

    support::seal_tenant_secret(&pg, alice.tenant, "tts.token", "tok-tts-unrelated").await;
    assert_eq!(
        pending_services(&pg, alice.tenant).await,
        vec!["llm_medium".to_owned()],
        "an unrelated secret must not enqueue slot sync"
    );

    sqlx::query("DELETE FROM slot_sync_outbox WHERE tenant_id = $1")
        .bind(alice.tenant_id)
        .execute(&pg.super_pool)
        .await
        .expect("clear the outbox");
    sqlx::query(
        "UPDATE secret SET ciphertext = ciphertext, version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND name = 'llm_medium.token'",
    )
    .bind(alice.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("rotate the llm_medium secret");
    assert_eq!(
        pending_services(&pg, alice.tenant).await,
        vec!["llm_medium".to_owned()],
        "updating llm_medium.token enqueues llm_medium"
    );

    sqlx::query(
        "UPDATE secret SET version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND name = 'tts.token'",
    )
    .bind(alice.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("update the unrelated secret");
    assert_eq!(
        pending_services(&pg, alice.tenant).await,
        vec!["llm_medium".to_owned()],
        "updating an unrelated secret must not enqueue slot sync"
    );

    sqlx::query("DELETE FROM slot_sync_outbox WHERE tenant_id = $1")
        .bind(alice.tenant_id)
        .execute(&pg.super_pool)
        .await
        .expect("clear the outbox");
    sqlx::query("DELETE FROM secret WHERE tenant_id = $1 AND name = 'llm_medium.token'")
        .bind(alice.tenant_id)
        .execute(&pg.super_pool)
        .await
        .expect("delete the llm_medium secret");
    assert_eq!(
        pending_services(&pg, alice.tenant).await,
        vec!["llm_medium".to_owned()],
        "deleting llm_medium.token enqueues llm_medium"
    );

    clear_envs();
}

/// @verify=TSFU.2.2 — when local state matches but strata's current chat entry lacks the
/// registration (no tenant base URL), the next PUT re-sends `api_key` and the base URL.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn state_without_strata_registration_resends_api_key() {
    let _serial = SERIAL.lock().await;
    clear_envs();
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (base, stub, task) = providers_stub().await;
    support::set_env(ALLOW_LOOPBACK, "1");
    support::seal_tenant_secret(
        &pg,
        alice.tenant,
        "strata_rag.token",
        "strata-platform-token",
    )
    .await;
    support::seal_tenant_secret(&pg, alice.tenant, "llm_medium.token", "sk-chat-secret").await;
    register_strata_owner(&pg, alice.tenant, "strata_rag", &base).await;
    register_endpoint_row(
        &pg,
        alice.tenant,
        "llm_medium",
        "https://93.184.216.34/v1",
        "openai_chat",
        "chat-model",
    )
    .await;

    let first = slot_sync::drain_pending(&pg.runtime, alice.tenant, None)
        .await
        .expect("first sync");
    assert!(first.failed.is_empty(), "{first:?}");
    assert!(first.outcomes[0].api_key_sent, "{first:?}");
    assert_eq!(
        stub.last_put()["chat"]["base_url"],
        json!("https://93.184.216.34/v1")
    );
    assert_eq!(state_rows(&pg, alice.tenant, "llm_medium").await, 1);

    // Local state (token fingerprint + base URL) still matches, but strata has lost the
    // registration: the current chat entry is a default without the tenant base URL/key.
    stub.set_view(json!({
        "chat": {"source": "default", "dialect": "openai", "model": "local"}
    }));
    sqlx::query(
        "UPDATE tenant_service_endpoint SET model = 'chat-model-2'
          WHERE tenant_id = $1 AND service = 'llm_medium'",
    )
    .bind(alice.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("trigger another slot sync");

    let second = slot_sync::drain_pending(&pg.runtime, alice.tenant, None)
        .await
        .expect("second sync");
    assert!(second.failed.is_empty(), "{second:?}");
    assert_eq!(second.outcomes.len(), 1, "{second:?}");
    assert!(
        second.outcomes[0].api_key_sent,
        "matching local state is not proof strata holds the key: {second:?}"
    );
    let put = stub.last_put();
    assert_eq!(
        put["chat"]["api_key"],
        json!("sk-chat-secret"),
        "the PUT must carry api_key again: {put}"
    );
    assert_eq!(
        put["chat"]["base_url"],
        json!("https://93.184.216.34/v1"),
        "the PUT must carry the base URL again: {put}"
    );
    assert_eq!(put["chat"]["model"], json!("chat-model-2"));

    task.abort();
    clear_envs();
}

// ── the catalogued external strata_ingest action fixture (no production action added) ─────

fn empty_input_schema() -> schemars::Schema {
    schemars::schema_for!(conveyor_actions::views::EmptyIn)
}

fn passthrough_output_schema() -> schemars::Schema {
    schemars::json_schema!({
        "type": "object",
        "description": "The upstream service's document, passed through unchanged.",
        "additionalProperties": true
    })
}

fn strata_ingest_probe_spec() -> ActionSpec {
    ActionSpec {
        name: Cow::Borrowed("ingest.probe"),
        version: 1,
        kind: ActionKind::External,
        input: SchemaRef::Compiled(empty_input_schema),
        output: SchemaRef::Compiled(passthrough_output_schema),
        scopes: Cow::Borrowed(&[Scope::ActionsRead]),
        idempotent: true,
        timeout_ms: 10_000,
        effect: Effect::Read,
        confirm: Confirm::None,
        tenancy: Tenancy::Tenant,
        agent: AgentHints {
            tier: AgentTier::None,
            proposal_required: false,
        },
        task_capable: false,
        captures_usage: false,
        artefact: None,
        approval_target: None,
        handler: HandlerRef::External {
            service: Cow::Borrowed("strata_ingest"),
            method: Cow::Borrowed("POST"),
            path: Cow::Borrowed("/api/ingest/jobs"),
            auth: None,
            auth_optional: false,
            upload: None,
        },
    }
}

fn invoke_request(actor: Uuid, action: &str) -> InvokeRequest {
    InvokeRequest {
        action: action.to_owned(),
        input: json!({}),
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: conveyor_auth::ScopePolicy::default(),
        authority: Authority::Role,
        request_id: None,
        trace_id: None,
        depth: 0,
        app_key: "conveyor".to_owned(),
        usage: None,
        credential_alias: None,
    }
}

type CapturedRequest = (String, HashMap<String, String>, Value);

#[derive(Clone, Default)]
struct Capture {
    hits: Arc<AtomicUsize>,
    requests: Arc<Mutex<Vec<CapturedRequest>>>,
}

async fn capture_stub() -> (String, Capture, tokio::task::JoinHandle<()>) {
    let capture = Capture::default();
    let recorded = capture.clone();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the ingest stub");
    let base = format!("http://{}", listener.local_addr().expect("stub address"));
    let app = axum::Router::new().fallback(
        move |uri: axum::http::Uri, headers: HeaderMap, Json(body): Json<Value>| {
            let recorded = recorded.clone();
            async move {
                recorded.hits.fetch_add(1, Ordering::SeqCst);
                recorded
                    .requests
                    .lock()
                    .unwrap_or_else(|p| p.into_inner())
                    .push((uri.path().to_owned(), header_map(&headers), body));
                Json(json!({"accepted": true}))
            }
        },
    );
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, capture, task)
}

async fn hit_stub() -> (String, Arc<AtomicUsize>, tokio::task::JoinHandle<()>) {
    let hits = Arc::new(AtomicUsize::new(0));
    let counter = hits.clone();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the hit stub");
    let base = format!("http://{}", listener.local_addr().expect("stub address"));
    let app = axum::Router::new().fallback(move || {
        let counter = counter.clone();
        async move {
            counter.fetch_add(1, Ordering::SeqCst);
            Json(json!({"ok": true}))
        }
    });
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, hits, task)
}

/// @verify=TSFU.3.1 — an external action naming `strata_ingest` sends the tenant token to the
/// tenant override URL, Bearer only (no `X-Tenant-Id`, `X-App-Id` or `X-Actor-Id`), and never
/// dials the deployment URL.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn external_strata_ingest_uses_uniform_dependency_rule() {
    let _serial = SERIAL.lock().await;
    clear_ingest_envs();
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (tenant_base, capture, tenant_task) = capture_stub().await;
    let (deployment_base, deployment_hits, deployment_task) = hit_stub().await;
    support::register_service_endpoint(&pg, alice.tenant, "strata_ingest", &tenant_base, None)
        .await;
    support::seal_tenant_secret(
        &pg,
        alice.tenant,
        "strata_ingest.token",
        "tenant-ingest-token",
    )
    .await;
    support::set_env(INGEST_URL_ENV, &deployment_base);
    support::set_env(ALLOW_LOOPBACK, "1");
    strata_dependency::clear_minted_token_cache();

    let registry = Registry::new(vec![strata_ingest_probe_spec()]);
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        &registry,
        alice.tenant,
        invoke_request(alice.user_id, "ingest.probe"),
    )
    .await
    .expect("the external strata_ingest action");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(
        deployment_hits.load(Ordering::SeqCst),
        0,
        "the tenant row destination wins; the deployment URL is never dialled"
    );
    assert_eq!(capture.hits.load(Ordering::SeqCst), 1);
    let requests = capture
        .requests
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    assert_eq!(requests.len(), 1);
    let (path, headers, _body) = &requests[0];
    assert_eq!(path, "/api/ingest/jobs");
    assert_eq!(
        headers.get("authorization").map(String::as_str),
        Some("Bearer tenant-ingest-token"),
        "the tenant token is the request bearer: {headers:?}"
    );
    assert_eq!(headers.get("x-tenant-id"), None, "Bearer only: {headers:?}");
    assert_eq!(headers.get("x-app-id"), None, "Bearer only: {headers:?}");
    assert_eq!(headers.get("x-actor-id"), None, "Bearer only: {headers:?}");

    tenant_task.abort();
    deployment_task.abort();
    clear_ingest_envs();
}

/// @verify=TSFU.3.2 — a tenant `strata_ingest` override URL with no sealed tenant token is
/// refused with the dependency's tenant-token-missing error and sends no request anywhere.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn external_strata_ingest_tenant_url_requires_tenant_token() {
    let _serial = SERIAL.lock().await;
    clear_ingest_envs();
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (tenant_base, tenant_hits, tenant_task) = hit_stub().await;
    let (deployment_base, deployment_hits, deployment_task) = hit_stub().await;
    support::register_service_endpoint(&pg, alice.tenant, "strata_ingest", &tenant_base, None)
        .await;
    support::set_env(INGEST_URL_ENV, &deployment_base);
    support::set_env(ALLOW_LOOPBACK, "1");
    strata_dependency::clear_minted_token_cache();

    let registry = Registry::new(vec![strata_ingest_probe_spec()]);
    let error = conveyor_actions::invoke(
        &pg.runtime,
        &registry,
        alice.tenant,
        invoke_request(alice.user_id, "ingest.probe"),
    )
    .await
    .expect_err("the tenant override URL requires a tenant token");
    assert_eq!(error.status, 422, "{error:?}");
    assert_eq!(error.code, "knowledge_not_configured", "{error:?}");
    assert!(
        error.detail.contains("strata_ingest.token"),
        "the refusal names the missing tenant secret: {}",
        error.detail
    );
    assert_eq!(
        tenant_hits.load(Ordering::SeqCst),
        0,
        "no request reaches the tenant URL without a tenant token"
    );
    assert_eq!(
        deployment_hits.load(Ordering::SeqCst),
        0,
        "the deployment URL is never dialled for a tenant override"
    );

    tenant_task.abort();
    deployment_task.abort();
    clear_ingest_envs();
}
