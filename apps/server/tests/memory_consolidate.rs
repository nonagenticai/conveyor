//! S15 step 10 — `memory.consolidate`: one digest, ingested once, the covered rows stamped, the
//! old run pruned, and a replay a no-op.
//!
//! The upstream is a scripted HTTP stub; the real-service proof is the ignored
//! `knowledge_live` test against the compose `strata` profile.

use crate::common;

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use conveyor_domain::TenantId;
use conveyor_domain::memory::{MAX_BODY_CHARS, MAX_DIGEST_BYTES, TRUNCATION_MARKER};
use conveyor_server::memory_consolidate;
use serde_json::{Value, json};
use uuid::Uuid;

const STORE: Uuid = Uuid::from_u128(0x5157_0000_0000_0000_0000_0000_0000_0001);

type IngestLog = Arc<Mutex<Vec<Value>>>;
type PruneLog = Arc<Mutex<Vec<(String, Option<String>)>>>;

#[derive(Clone)]
struct Stub {
    ingested: IngestLog,
    attempts: IngestLog,
    pruned: PruneLog,
    prune_attempts: Arc<AtomicUsize>,
    documents: Arc<Mutex<Vec<(String, String)>>>,
    block_first_prune: Arc<AtomicBool>,
    first_prune_entered: Arc<tokio::sync::Notify>,
    release_first_prune: Arc<tokio::sync::Semaphore>,
    store_available: Arc<AtomicBool>,
    create_calls: Arc<AtomicUsize>,
    fail_next_ingest: Arc<AtomicBool>,
    fail_prune: Arc<AtomicBool>,
    bare_ingest_response: Arc<AtomicBool>,
    refuse_ingest_status: Arc<AtomicUsize>,
    mismatched_ingest_source_id: Arc<AtomicBool>,
    mismatched_ingest_source_run: Arc<AtomicBool>,
}

impl Default for Stub {
    fn default() -> Self {
        Self {
            ingested: Arc::new(Mutex::new(Vec::new())),
            attempts: Arc::new(Mutex::new(Vec::new())),
            pruned: Arc::new(Mutex::new(Vec::new())),
            prune_attempts: Arc::new(AtomicUsize::new(0)),
            documents: Arc::new(Mutex::new(Vec::new())),
            block_first_prune: Arc::new(AtomicBool::new(false)),
            first_prune_entered: Arc::new(tokio::sync::Notify::new()),
            release_first_prune: Arc::new(tokio::sync::Semaphore::new(0)),
            store_available: Arc::new(AtomicBool::new(true)),
            create_calls: Arc::new(AtomicUsize::new(0)),
            fail_next_ingest: Arc::new(AtomicBool::new(false)),
            fail_prune: Arc::new(AtomicBool::new(false)),
            bare_ingest_response: Arc::new(AtomicBool::new(false)),
            refuse_ingest_status: Arc::new(AtomicUsize::new(0)),
            mismatched_ingest_source_id: Arc::new(AtomicBool::new(false)),
            mismatched_ingest_source_run: Arc::new(AtomicBool::new(false)),
        }
    }
}

fn set_kek() {
    // SAFETY: set before the first `sealer()` call in this binary; the keystore caches it once.
    unsafe {
        std::env::set_var(
            "CONVEYOR_SECRET_KEK",
            "Y29udmV5b3ItdGVzdC1rZWstMzJieXRlcy1sb25nISE=",
        );
    }
}

fn set_env(base: &str) {
    // SAFETY: every caller holds `common::STRATA_ENV_LOCK` while this variable is written and
    // read, so no sibling test in this binary mutates or reads it concurrently.
    unsafe {
        std::env::set_var("CONVEYOR_EXTERNAL_STRATA_RAG_URL", base);
        // The test stub is loopback; the guarded transport opens it only in the test build.
        std::env::set_var("CONVEYOR_PROBE_ALLOW_LOOPBACK", "1");
    }
}

async fn stub() -> (String, Stub) {
    stub_with(false).await
}

async fn stub_with(empty_store: bool) -> (String, Stub) {
    let state = Stub {
        store_available: Arc::new(AtomicBool::new(!empty_store)),
        ..Stub::default()
    };
    let app = axum::Router::new()
        .route("/api/stores", get(stores).post(create_store))
        .route("/api/stores/{id}/documents", post(ingest))
        .route(
            "/api/sources/{source}/documents",
            axum::routing::delete(prune),
        )
        .route("/api/query", post(query))
        .with_state(state.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, state)
}

async fn stores(State(state): State<Stub>) -> axum::Json<Value> {
    if state.store_available.load(Ordering::SeqCst) {
        axum::Json(json!({"stores": [{
            "id": STORE, "parent_id": null, "kind": "leaf", "name": "conveyor-memory", "description": ""
        }]}))
    } else {
        axum::Json(json!({"stores": []}))
    }
}

async fn create_store(State(state): State<Stub>) -> axum::Json<Value> {
    state.create_calls.fetch_add(1, Ordering::SeqCst);
    state.store_available.store(true, Ordering::SeqCst);
    axum::Json(json!({"id": STORE, "parent_id": null, "kind": "leaf", "name": "conveyor-memory"}))
}

async fn ingest(
    State(state): State<Stub>,
    Path(_id): Path<Uuid>,
    axum::Json(body): axum::Json<Value>,
) -> (StatusCode, axum::Json<Value>) {
    state.attempts.lock().expect("lock").push(body.clone());
    if state.fail_next_ingest.swap(false, Ordering::SeqCst) {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            axum::Json(json!({"error": "transient ingest failure"})),
        );
    }
    let refused_status = state.refuse_ingest_status.load(Ordering::SeqCst);
    if refused_status != 0 {
        let status = StatusCode::from_u16(u16::try_from(refused_status).expect("fits u16"))
            .expect("a valid HTTP status");
        return (
            status,
            axum::Json(json!({"error": "the store refused the document"})),
        );
    }
    state.ingested.lock().expect("lock").push(body.clone());
    state.documents.lock().expect("lock").push((
        body["source_id"].as_str().unwrap_or_default().to_owned(),
        body["source_run"].as_str().unwrap_or_default().to_owned(),
    ));
    if state.bare_ingest_response.load(Ordering::SeqCst) {
        return (
            StatusCode::CREATED,
            axum::Json(json!({"status": "created"})),
        );
    }
    let source_id = if state.mismatched_ingest_source_id.load(Ordering::SeqCst) {
        json!("conveyor:work:some-other-card")
    } else {
        body["source_id"].clone()
    };
    let source_run = if state.mismatched_ingest_source_run.load(Ordering::SeqCst) {
        json!("a-different-source-run")
    } else {
        body["source_run"].clone()
    };
    (
        StatusCode::CREATED,
        axum::Json(json!({
            "status": "created",
            "id": Uuid::now_v7(),
            "source_id": source_id,
            "source_run": source_run,
            "chunk_count": 1,
        })),
    )
}

async fn query(
    State(state): State<Stub>,
    axum::Json(_body): axum::Json<Value>,
) -> axum::Json<Value> {
    let docs = state.ingested.lock().expect("lock");
    let results: Vec<Value> = docs
        .iter()
        .rev()
        .take(1)
        .map(|document| {
            json!({
                "id": "digest-hit",
                "text": document["text"].clone(),
                "source_id": document["source_id"].clone(),
                "source_run": document["source_run"].clone(),
            })
        })
        .collect();
    axum::Json(json!({"results": results}))
}

async fn prune(
    State(state): State<Stub>,
    Path(source): Path<String>,
    Query(query): Query<std::collections::HashMap<String, String>>,
) -> (StatusCode, axum::Json<Value>) {
    state.prune_attempts.fetch_add(1, Ordering::SeqCst);
    if state.fail_prune.swap(false, Ordering::SeqCst) {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            axum::Json(json!({"error": "prune failed"})),
        );
    }
    if state.block_first_prune.swap(false, Ordering::SeqCst) {
        state.first_prune_entered.notify_one();
        if state.release_first_prune.acquire().await.is_err() {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                axum::Json(json!({"error": "prune barrier was closed"})),
            );
        }
    }
    let except_run = query.get("except_run").cloned();
    {
        let mut documents = state.documents.lock().expect("lock");
        // strata_rag: a leaf with documents must name an `except_run` that is present
        // (`empty_sync_run`); a prune deletes every document of the source except that run.
        let leaf_has_documents = documents.iter().any(|(id, _)| id == &source);
        let leaf_has_except_run = except_run.as_deref().is_some_and(|except_run| {
            documents
                .iter()
                .any(|(id, run)| id == &source && run == except_run)
        });
        if leaf_has_documents && !leaf_has_except_run {
            return (
                StatusCode::CONFLICT,
                axum::Json(json!({"error": "empty_sync_run"})),
            );
        }
        documents.retain(|(id, run)| id != &source || except_run.as_deref() == Some(run.as_str()));
    }
    state
        .pruned
        .lock()
        .expect("lock")
        .push((source, except_run));
    (
        StatusCode::OK,
        axum::Json(json!({"deleted": 1, "kept": 1, "stores": [], "refused_stores": []})),
    )
}

/// One tenant with one card and two hot memory rows.
async fn seed(db: &common::TestDb) -> (TenantId, Uuid) {
    let tenant: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ('s15-mem-job', 'S15') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("tenant");
    let user: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (display_name) VALUES ('s15-mem-user') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("user");
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, owner_user_id) VALUES ($1, 'P', $2) RETURNING id",
    )
    .bind(tenant)
    .bind(user)
    .fetch_one(&db.super_pool)
    .await
    .expect("programme");
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id, project_type_code, owner_user_id)
         VALUES ($1, 'p', 'P', $2, 'delivery', $3) RETURNING id",
    )
    .bind(tenant)
    .bind(programme)
    .bind(user)
    .fetch_one(&db.super_pool)
    .await
    .expect("project");
    let board: Uuid = sqlx::query_scalar(
        "INSERT INTO board (tenant_id, project_id, name, position) VALUES ($1, $2, 'B', 0) RETURNING id",
    )
    .bind(tenant)
    .bind(project)
    .fetch_one(&db.super_pool)
    .await
    .expect("board");
    let list: Uuid = sqlx::query_scalar(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         VALUES ($1, $2, 'Active', 1024, 'active') RETURNING id",
    )
    .bind(tenant)
    .bind(board)
    .fetch_one(&db.super_pool)
    .await
    .expect("list");
    let card_type: Uuid = sqlx::query_scalar(
        "INSERT INTO card_type (tenant_id, code, label) VALUES ($1, 'feature', 'Feature') RETURNING id",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("card type");
    let card: Uuid = sqlx::query_scalar(
        "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, position)
         VALUES ($1, $2, $3, $4, 'Card', 1024) RETURNING id",
    )
    .bind(tenant)
    .bind(board)
    .bind(list)
    .bind(card_type)
    .fetch_one(&db.super_pool)
    .await
    .expect("card");
    for (kind, body) in [("fact", "found the cause"), ("attempt", "tried a fix")] {
        sqlx::query(
            "INSERT INTO work_package_memory (tenant_id, project_id, card_id, kind, source, body)
             VALUES ($1, $2, $3, $4, 'agent', $5)",
        )
        .bind(tenant)
        .bind(project)
        .bind(card)
        .bind(kind)
        .bind(body)
        .execute(&db.super_pool)
        .await
        .expect("memory row");
    }
    // The tenant's own upstream token, sealed through the store.
    let mut tx =
        conveyor_store::begin_scoped(&db.runtime, TenantId::from_uuid(tenant).expect("non-nil"))
            .await
            .expect("scope");
    conveyor_store::secret::create_secret_tx(
        &mut tx,
        TenantId::from_uuid(tenant).expect("non-nil"),
        "strata_rag.token",
        b"stub-token",
        "tenant",
    )
    .await
    .expect("seed secret");
    tx.commit().await.expect("commit");
    (TenantId::from_uuid(tenant).expect("non-nil"), card)
}

async fn seeded_user(db: &common::TestDb) -> Uuid {
    sqlx::query_scalar("SELECT id FROM app_user WHERE display_name = 's15-mem-user'")
        .fetch_one(&db.super_pool)
        .await
        .expect("seeded user")
}

async fn invoke_action(
    db: &common::TestDb,
    tenant: TenantId,
    actor_id: Uuid,
    action: &str,
    input: Value,
) -> conveyor_actions::InvokeOutcome {
    conveyor_actions::invoke(
        &db.runtime,
        conveyor_actions::registry::registry(),
        tenant,
        conveyor_actions::InvokeRequest {
            credential_alias: None,
            action: action.to_owned(),
            input,
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id,
            actor_kind: "user".to_owned(),
            role: conveyor_auth::Role::Admin,
            policy: Default::default(),
            authority: conveyor_actions::Authority::Role,
            request_id: Some("memory-consolidate-test".to_owned()),
            trace_id: None,
            depth: 0,
            app_key: "conveyor".to_owned(),
            usage: None,
        },
    )
    .await
    .unwrap_or_else(|error| panic!("{action} refused: {} {}", error.status, error.detail))
}

/// A second card on the same board with one memory row (same text as the first card's first
/// row when `body` matches), for cross-card and concurrent-store proofs.
async fn add_card(db: &common::TestDb, tenant: TenantId, body: &str) -> Uuid {
    let (project, board, list, card_type): (Uuid, Uuid, Uuid, Uuid) = sqlx::query_as(
        "SELECT b.project_id, c.board_id, c.list_id, c.card_type_id
           FROM card c JOIN board b ON b.id = c.board_id
          WHERE c.tenant_id = $1 LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("the fixture card's parents");
    let card: Uuid = sqlx::query_scalar(
        "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, position)
         VALUES ($1, $2, $3, $4, 'Second card', 2048) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(board)
    .bind(list)
    .bind(card_type)
    .fetch_one(&db.super_pool)
    .await
    .expect("second card");
    sqlx::query(
        "INSERT INTO work_package_memory (tenant_id, project_id, card_id, kind, source, body)
         VALUES ($1, $2, $3, 'fact', 'agent', $4)",
    )
    .bind(tenant.as_uuid())
    .bind(project)
    .bind(card)
    .bind(body)
    .execute(&db.super_pool)
    .await
    .expect("second card memory");
    card
}

/// A second card on the same board with no memory rows yet.
async fn add_bare_card(db: &common::TestDb, tenant: TenantId) -> Uuid {
    let (board, list, card_type): (Uuid, Uuid, Uuid) = sqlx::query_as(
        "SELECT c.board_id, c.list_id, c.card_type_id
           FROM card c
          WHERE c.tenant_id = $1 LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("the fixture card's parents");
    sqlx::query_scalar(
        "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, position)
         VALUES ($1, $2, $3, $4, 'Bare card', 3072) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(board)
    .bind(list)
    .bind(card_type)
    .fetch_one(&db.super_pool)
    .await
    .expect("bare card")
}

#[tokio::test]
async fn a_digest_is_ingested_once_and_an_old_run_is_pruned() {
    let _guard = common::STRATA_ENV_LOCK.lock().await;
    set_kek();
    let db = common::TestDb::fresh().await;
    let (tenant, card) = seed(&db).await;
    let (base, stub) = stub().await;
    set_env(&base);

    memory_consolidate::run(&db.runtime, tenant, &json!({"card_id": card}))
        .await
        .expect("consolidate");
    assert_eq!(
        stub.create_calls.load(Ordering::SeqCst),
        0,
        "existing parentless leaf must be adopted, not created"
    );
    let ingested = stub.ingested.lock().expect("lock").clone();
    assert_eq!(ingested.len(), 1, "one document per consolidation");
    let document = &ingested[0];
    let text = document["text"].as_str().expect("text");
    assert!(text.starts_with(&format!("work-package: {card}")), "{text}");
    assert_eq!(
        document["source_id"],
        json!(format!("conveyor:work:{card}"))
    );
    assert!(document["source_run"].is_string());
    assert_eq!(document["metadata"]["card_id"], json!(card));

    let digest_rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM work_package_memory WHERE tenant_id = $1 AND card_id = $2 AND kind = 'digest'",
    )
    .bind(tenant.as_uuid())
    .bind(card)
    .fetch_one(&db.super_pool)
    .await
    .expect("digest rows");
    assert_eq!(digest_rows, 1);
    let unstamped: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM work_package_memory WHERE tenant_id = $1 AND card_id = $2
           AND kind <> 'digest' AND consolidated_at IS NULL",
    )
    .bind(tenant.as_uuid())
    .bind(card)
    .fetch_one(&db.super_pool)
    .await
    .expect("unconsolidated");
    assert_eq!(unstamped, 0, "every covered row is stamped");

    let prunes = stub.pruned.lock().expect("lock").clone();
    assert_eq!(prunes.len(), 1);
    assert_eq!(prunes[0].0, format!("conveyor:work:{card}"));
    assert_eq!(prunes[0].1.as_deref(), document["source_run"].as_str());

    // Replay: nothing un-consolidated, so no second document; the no-op path retries the
    // best-effort prune with the recorded source_run.
    memory_consolidate::run(&db.runtime, tenant, &json!({"card_id": card}))
        .await
        .expect("replay");
    assert_eq!(stub.ingested.lock().expect("lock").len(), 1);
    let prunes = stub.pruned.lock().expect("lock").clone();
    assert_eq!(prunes.len(), 2, "the no-op path retries the prune");
    assert_eq!(prunes[0], prunes[1], "the retry keeps the same except_run");
}

/// MEM-4: a second consolidation is cumulative over every active row (including rows already
/// stamped) and its digest row supersedes the first digest; an unchanged replay is a no-op.
#[tokio::test]
async fn a_second_consolidation_is_cumulative_and_supersedes_the_old_digest() {
    let _guard = common::STRATA_ENV_LOCK.lock().await;
    set_kek();
    let db = common::TestDb::fresh().await;
    let (tenant, card) = seed(&db).await;
    let (base, stub) = stub().await;
    set_env(&base);

    memory_consolidate::run(&db.runtime, tenant, &json!({"card_id": card}))
        .await
        .expect("first consolidate");
    assert_eq!(stub.ingested.lock().expect("lock").len(), 1);

    // New active memory arrives after the first consolidation.
    sqlx::query(
        "INSERT INTO work_package_memory (tenant_id, project_id, card_id, kind, source, body)
         SELECT $1, m.project_id, $2, 'decision', 'human', 'learned later'
           FROM work_package_memory m
          WHERE m.tenant_id = $1 AND m.card_id = $2
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(card)
    .execute(&db.super_pool)
    .await
    .expect("new active memory row");

    memory_consolidate::run(&db.runtime, tenant, &json!({"card_id": card}))
        .await
        .expect("second consolidate");

    let ingested = stub.ingested.lock().expect("lock").clone();
    assert_eq!(ingested.len(), 2, "one document per changed consolidation");
    assert_ne!(
        ingested[0]["source_run"], ingested[1]["source_run"],
        "each consolidation writes a new source_run"
    );
    let second = &ingested[1];
    let text = second["text"].as_str().expect("text");
    assert!(text.contains("found the cause"), "cumulative: {text}");
    assert!(text.contains("tried a fix"), "cumulative: {text}");
    assert!(text.contains("learned later"), "new row included: {text}");
    assert_eq!(second["metadata"]["rows_kept"], 3, "{second}");
    assert_eq!(second["metadata"]["truncated"], false, "{second}");

    let digests: Vec<(Uuid, Option<Uuid>, String)> = sqlx::query_as(
        "SELECT id, supersedes_id, body FROM work_package_memory
          WHERE tenant_id = $1 AND card_id = $2 AND kind = 'digest'
          ORDER BY created_at, id",
    )
    .bind(tenant.as_uuid())
    .bind(card)
    .fetch_all(&db.super_pool)
    .await
    .expect("digest rows");
    assert_eq!(digests.len(), 2, "two digest rows kept as history");
    assert_eq!(digests[0].1, None, "the first digest supersedes nothing");
    assert_eq!(
        digests[1].1,
        Some(digests[0].0),
        "the second digest supersedes the first"
    );
    assert!(digests[1].2.contains("found the cause"), "{}", digests[1].2);
    assert!(digests[1].2.contains("tried a fix"), "{}", digests[1].2);
    assert!(digests[1].2.contains("learned later"), "{}", digests[1].2);

    // Replay with the same active memory: the content hash matches, so no third document and no
    // third prune beyond the no-op path's best-effort retry.
    memory_consolidate::run(&db.runtime, tenant, &json!({"card_id": card}))
        .await
        .expect("replay");
    assert_eq!(stub.ingested.lock().expect("lock").len(), 2);
    assert_eq!(stub.pruned.lock().expect("lock").len(), 3);

    // Prompt selection after the second consolidation sees all active memory: the current digest
    // carries every cumulative row.
    let selection = {
        let mut tx = conveyor_store::begin_scoped(&db.runtime, tenant)
            .await
            .expect("scope");
        let selection = conveyor_store::memory::select_for_prompt_with_manifest_tx(
            &mut tx,
            tenant,
            card,
            &conveyor_domain::prompt::MemorySelector::default(),
        )
        .await
        .expect("prompt selection");
        tx.commit().await.expect("commit");
        selection
    };
    let selected: String = selection
        .lines
        .iter()
        .map(|line| line.body.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    for expected in ["found the cause", "tried a fix", "learned later"] {
        assert!(
            selected.contains(expected),
            "prompt memory after the second consolidation carries {expected:?}: {selected}"
        );
    }
}

/// MEM-5: a retry of the same job payload reuses the consolidation identity and its source_run;
/// a transient ingest failure is retryable and writes nothing.
#[tokio::test]
async fn a_retry_reuses_the_payload_consolidation_identity() {
    let _guard = common::STRATA_ENV_LOCK.lock().await;
    set_kek();
    let db = common::TestDb::fresh().await;
    let (tenant, card) = seed(&db).await;
    let (base, stub) = stub().await;
    set_env(&base);
    stub.fail_next_ingest.store(true, Ordering::SeqCst);

    let consolidation_id = Uuid::now_v7();
    let expected_run = conveyor_domain::memory::digest_source_run(consolidation_id);
    let payload = json!({
        "card_id": card,
        "consolidation_id": consolidation_id,
        "source_run": expected_run,
    });
    let failure = memory_consolidate::run(&db.runtime, tenant, &payload)
        .await
        .expect_err("a 5xx ingest is a retryable failure");
    assert!(
        !failure.permanent,
        "a 5xx ingest must be retried: {failure}"
    );

    memory_consolidate::run(&db.runtime, tenant, &payload)
        .await
        .expect("the retry succeeds");
    let attempts = stub.attempts.lock().expect("lock").clone();
    assert_eq!(attempts.len(), 2, "one failed attempt and one retry");
    for attempt in &attempts {
        assert_eq!(
            attempt["source_run"].as_str(),
            Some(expected_run.as_str()),
            "the retry reuses the payload's source_run: {attempt}"
        );
    }
    assert_eq!(stub.ingested.lock().expect("lock").len(), 1);
    let stored_run: Option<String> = sqlx::query_scalar(
        "SELECT meta->>'source_run' FROM work_package_memory
          WHERE tenant_id = $1 AND card_id = $2 AND kind = 'digest'",
    )
    .bind(tenant.as_uuid())
    .bind(card)
    .fetch_one(&db.super_pool)
    .await
    .expect("digest row");
    assert_eq!(stored_run.as_deref(), Some(expected_run.as_str()));
}

/// MEM-5: identical text on two cards yields two distinct documents (the card header is
/// load-bearing); the stored metadata names the documented provenance fields.
#[tokio::test]
async fn identical_card_text_yields_two_distinct_documents() {
    let _guard = common::STRATA_ENV_LOCK.lock().await;
    set_kek();
    let db = common::TestDb::fresh().await;
    let (tenant, card_a) = seed(&db).await;
    let card_b = add_card(&db, tenant, "found the cause").await;
    let (base, stub) = stub().await;
    set_env(&base);

    memory_consolidate::run(&db.runtime, tenant, &json!({"card_id": card_a}))
        .await
        .expect("card a");
    memory_consolidate::run(&db.runtime, tenant, &json!({"card_id": card_b}))
        .await
        .expect("card b");

    let ingested = stub.ingested.lock().expect("lock").clone();
    assert_eq!(ingested.len(), 2, "one document per card");
    assert_ne!(ingested[0]["source_id"], ingested[1]["source_id"]);
    let text_a = ingested[0]["text"].as_str().expect("text a");
    let text_b = ingested[1]["text"].as_str().expect("text b");
    assert!(
        text_a.starts_with(&format!("work-package: {card_a}")),
        "{text_a}"
    );
    assert!(
        text_b.starts_with(&format!("work-package: {card_b}")),
        "{text_b}"
    );
    for (document, card) in [(&ingested[0], card_a), (&ingested[1], card_b)] {
        let project: Uuid = sqlx::query_scalar(
            "SELECT b.project_id FROM card c \
             JOIN board b ON b.id = c.board_id AND b.tenant_id = c.tenant_id \
             WHERE c.tenant_id = $1 AND c.id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(card)
        .fetch_one(&db.super_pool)
        .await
        .expect("the card's project");
        let meta = {
            let mut tx = conveyor_store::begin_scoped(&db.runtime, tenant)
                .await
                .expect("scope");
            let meta = conveyor_store::memory::latest_digest_meta_tx(
                &mut tx,
                tenant,
                card,
                chrono::Utc::now(),
            )
            .await
            .expect("digest meta")
            .expect("an active digest exists");
            tx.commit().await.expect("commit");
            meta
        };
        let metadata = &document["metadata"];
        assert_eq!(metadata["card_id"], json!(card), "{document}");
        assert_eq!(metadata["project_id"], json!(project), "{document}");
        assert!(
            metadata["run_ids"].is_array(),
            "run_ids is an array: {document}"
        );
        assert!(
            metadata["capability_ids"].is_array(),
            "capability_ids is an array: {document}"
        );
        assert_eq!(
            metadata["consolidation_id"], document["source_run"],
            "the consolidation identity is the document's source_run: {document}"
        );
        assert_eq!(
            meta["source_run"], metadata["consolidation_id"],
            "the committed digest records the same consolidation identity: {meta}"
        );
        assert_eq!(
            metadata["rows_offered"], meta["rows_offered"],
            "rows_offered matches the committed digest: {document} {meta}"
        );
        assert_eq!(
            metadata["rows_kept"], meta["rows_kept"],
            "rows_kept matches the committed digest: {document} {meta}"
        );
        assert_eq!(
            metadata["content_hash"], meta["content_hash"],
            "content_hash matches the committed digest: {document} {meta}"
        );
        assert!(metadata["truncated"].is_boolean(), "{document}");
        let last = metadata["last_consolidated_at"]
            .as_str()
            .unwrap_or_else(|| panic!("last_consolidated_at is a string: {document}"));
        chrono::DateTime::parse_from_rfc3339(last)
            .unwrap_or_else(|error| panic!("last_consolidated_at is RFC3339: {error}: {last}"));
    }
}

/// MEM-5: a prune failure after the DB commit neither fails the job nor rolls back the digest.
#[tokio::test]
async fn a_prune_failure_after_commit_does_not_fail_the_job_or_roll_back() {
    let _guard = common::STRATA_ENV_LOCK.lock().await;
    set_kek();
    let db = common::TestDb::fresh().await;
    let (tenant, card) = seed(&db).await;
    let (base, stub) = stub().await;
    set_env(&base);
    stub.fail_prune.store(true, Ordering::SeqCst);

    memory_consolidate::run(&db.runtime, tenant, &json!({"card_id": card}))
        .await
        .expect("a prune failure is best-effort");
    assert_eq!(stub.ingested.lock().expect("lock").len(), 1);
    assert!(stub.pruned.lock().expect("lock").is_empty());
    assert_eq!(
        stub.prune_attempts.load(Ordering::SeqCst),
        1,
        "the post-commit prune was attempted"
    );
    let digest_rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM work_package_memory
          WHERE tenant_id = $1 AND card_id = $2 AND kind = 'digest'",
    )
    .bind(tenant.as_uuid())
    .bind(card)
    .fetch_one(&db.super_pool)
    .await
    .expect("digest rows");
    assert_eq!(
        digest_rows, 1,
        "the digest row is committed despite the prune failure"
    );
}

/// MEM-5 follow-up: a prune failure after commit is retried on the next consolidation's no-op
/// path with the recorded `source_run`; no second ingest happens and recall serves the current
/// run (never the stale one).
#[tokio::test]
async fn a_prune_failure_after_commit_is_retried_on_the_next_consolidation() {
    let _guard = common::STRATA_ENV_LOCK.lock().await;
    set_kek();
    let db = common::TestDb::fresh().await;
    let (tenant, card) = seed(&db).await;
    let user = seeded_user(&db).await;
    let (base, stub) = stub().await;
    set_env(&base);
    stub.fail_prune.store(true, Ordering::SeqCst);

    memory_consolidate::run(&db.runtime, tenant, &json!({"card_id": card}))
        .await
        .expect("a prune failure is best-effort");
    assert_eq!(stub.ingested.lock().expect("lock").len(), 1);
    assert!(
        stub.pruned.lock().expect("lock").is_empty(),
        "the first prune failed and was not recorded"
    );
    let source_run = stub.ingested.lock().expect("lock")[0]["source_run"]
        .as_str()
        .expect("ingested source_run")
        .to_owned();

    // Unchanged memory: the second run performs no ingest, yet retries the prune with the
    // recorded source_run so the older strata run is retired.
    memory_consolidate::run(&db.runtime, tenant, &json!({"card_id": card}))
        .await
        .expect("the no-op retry");
    assert_eq!(
        stub.ingested.lock().expect("lock").len(),
        1,
        "the no-op path must not ingest again"
    );
    assert_eq!(
        stub.attempts.lock().expect("lock").len(),
        1,
        "no second ingest attempt was made"
    );
    let prunes = stub.pruned.lock().expect("lock").clone();
    assert_eq!(prunes.len(), 1, "the prune was retried on the no-op path");
    assert_eq!(prunes[0].0, format!("conveyor:work:{card}"));
    assert_eq!(
        prunes[0].1.as_deref(),
        Some(source_run.as_str()),
        "the retry prunes every run except the recorded source_run"
    );

    // Recall serves the current digest run and flags no stale hit.
    let recalled = invoke_action(
        &db,
        tenant,
        user,
        "memory.recall",
        json!({"card_id": card, "query": "found the cause"}),
    )
    .await;
    assert_eq!(recalled.status, 200, "{}", recalled.body);
    let out = recalled.body.get("output").unwrap_or(&recalled.body);
    let cold = out["cold"].as_array().expect("cold hits");
    assert_eq!(cold.len(), 1, "the current digest run is served: {out}");
    assert_eq!(cold[0]["source_run"], source_run);
    let warnings = out["warnings"].as_array().expect("warnings");
    assert!(
        warnings.iter().all(|warning| !warning
            .as_str()
            .is_some_and(|text| text.contains("digest_stale"))),
        "no digest_stale after the prune retry: {out}"
    );
}

/// MEM-5: an ingest response that names neither the document nor the source_run is refused
/// before any prune; the transaction writes no digest row.
#[tokio::test]
async fn an_unconfirmed_ingest_response_is_not_pruned() {
    let _guard = common::STRATA_ENV_LOCK.lock().await;
    set_kek();
    let db = common::TestDb::fresh().await;
    let (tenant, card) = seed(&db).await;
    let (base, stub) = stub().await;
    set_env(&base);
    stub.bare_ingest_response.store(true, Ordering::SeqCst);

    let failure = memory_consolidate::run(&db.runtime, tenant, &json!({"card_id": card}))
        .await
        .expect_err("an unconfirmable ingest response is refused");
    assert!(failure.permanent, "{failure}");
    assert!(
        stub.pruned.lock().expect("lock").is_empty(),
        "no prune before verification"
    );
    let digest_rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM work_package_memory
          WHERE tenant_id = $1 AND card_id = $2 AND kind = 'digest'",
    )
    .bind(tenant.as_uuid())
    .bind(card)
    .fetch_one(&db.super_pool)
    .await
    .expect("digest rows");
    assert_eq!(digest_rows, 0, "no digest row is committed");
}

/// MEM-5: an ingest response that names a different `source_run` is a permanent failure; no
/// prune is sent and no digest row is committed.
#[tokio::test]
async fn a_mismatched_ingest_source_run_is_a_permanent_failure() {
    let _guard = common::STRATA_ENV_LOCK.lock().await;
    set_kek();
    let db = common::TestDb::fresh().await;
    let (tenant, card) = seed(&db).await;
    let (base, stub) = stub().await;
    set_env(&base);
    stub.mismatched_ingest_source_run
        .store(true, Ordering::SeqCst);

    let failure = memory_consolidate::run(&db.runtime, tenant, &json!({"card_id": card}))
        .await
        .expect_err("a mismatched source_run is refused");
    assert!(failure.permanent, "{failure:?}");
    assert!(
        failure.message.contains("source_run"),
        "the refusal names the mismatched field: {}",
        failure.message
    );
    assert!(
        stub.pruned.lock().expect("lock").is_empty(),
        "no prune before verification"
    );
    let digest_rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM work_package_memory
          WHERE tenant_id = $1 AND card_id = $2 AND kind = 'digest'",
    )
    .bind(tenant.as_uuid())
    .bind(card)
    .fetch_one(&db.super_pool)
    .await
    .expect("digest rows");
    assert_eq!(digest_rows, 0, "no digest row is committed");
}

/// MEM-5: an ingest response that names a different `source_id` is a permanent failure; no
/// prune is sent and no digest row is committed.
#[tokio::test]
async fn a_mismatched_ingest_source_id_is_a_permanent_failure() {
    let _guard = common::STRATA_ENV_LOCK.lock().await;
    set_kek();
    let db = common::TestDb::fresh().await;
    let (tenant, card) = seed(&db).await;
    let (base, stub) = stub().await;
    set_env(&base);
    stub.mismatched_ingest_source_id
        .store(true, Ordering::SeqCst);

    let failure = memory_consolidate::run(&db.runtime, tenant, &json!({"card_id": card}))
        .await
        .expect_err("a mismatched source_id is refused");
    assert!(failure.permanent, "{failure:?}");
    assert!(
        failure.message.contains("source_id"),
        "the refusal names the mismatched field: {}",
        failure.message
    );
    assert!(
        stub.pruned.lock().expect("lock").is_empty(),
        "no prune before verification"
    );
    let digest_rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM work_package_memory
          WHERE tenant_id = $1 AND card_id = $2 AND kind = 'digest'",
    )
    .bind(tenant.as_uuid())
    .bind(card)
    .fetch_one(&db.super_pool)
    .await
    .expect("digest rows");
    assert_eq!(digest_rows, 0, "no digest row is committed");
}

/// MEM-5: a strata refusal (409 or 422 → `StrataError::Refused`) is retryable, prunes nothing
/// and commits no digest row.
#[tokio::test]
async fn a_refused_ingest_is_retryable_and_writes_nothing() {
    let _guard = common::STRATA_ENV_LOCK.lock().await;
    set_kek();
    let db = common::TestDb::fresh().await;
    let (tenant, card) = seed(&db).await;
    let (base, stub) = stub().await;
    set_env(&base);

    for status in [409usize, 422usize] {
        stub.refuse_ingest_status.store(status, Ordering::SeqCst);
        let failure = memory_consolidate::run(&db.runtime, tenant, &json!({"card_id": card}))
            .await
            .expect_err("a refused ingest is a failure");
        assert!(
            !failure.permanent,
            "a strata refusal (HTTP {status}) must be retried: {failure:?}"
        );
        assert!(
            failure.message.contains("refused"),
            "the failure names the strata refusal: {}",
            failure.message
        );
        assert!(
            stub.pruned.lock().expect("lock").is_empty(),
            "no prune after a refused ingest"
        );
        let digest_rows: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM work_package_memory
              WHERE tenant_id = $1 AND card_id = $2 AND kind = 'digest'",
        )
        .bind(tenant.as_uuid())
        .bind(card)
        .fetch_one(&db.super_pool)
        .await
        .expect("digest rows");
        assert_eq!(digest_rows, 0, "no digest row is committed");
    }
}

/// MEM-5: two concurrent consolidations of one tenant create exactly one memory store; the
/// store id is cached in `tenant_memory_store` under the advisory lock.
// @verify=memdef.6
#[tokio::test]
async fn concurrent_consolidations_create_one_tenant_store() {
    let _guard = common::STRATA_ENV_LOCK.lock().await;
    set_kek();
    let db = common::TestDb::fresh().await;
    let (tenant, card_a) = seed(&db).await;
    let card_b = add_card(&db, tenant, "another card").await;
    let (base, stub) = stub_with(true).await;
    set_env(&base);

    let payload_a = json!({"card_id": card_a});
    let payload_b = json!({"card_id": card_b});
    let (result_a, result_b) = tokio::join!(
        memory_consolidate::run(&db.runtime, tenant, &payload_a),
        memory_consolidate::run(&db.runtime, tenant, &payload_b),
    );
    result_a.expect("card a consolidation");
    result_b.expect("card b consolidation");

    assert_eq!(
        stub.create_calls.load(Ordering::SeqCst),
        1,
        "one root leaf is created, never two"
    );
    let stores: Vec<Uuid> =
        sqlx::query_scalar("SELECT store_id FROM tenant_memory_store WHERE tenant_id = $1")
            .bind(tenant.as_uuid())
            .fetch_all(&db.super_pool)
            .await
            .expect("tenant memory store rows");
    assert_eq!(stores, vec![STORE], "exactly one cached store id");
    assert_eq!(
        stub.ingested.lock().expect("lock").len(),
        2,
        "both consolidations ingested once"
    );
}

/// Defect 1: a confirmed `memory.digest_rebuild` is not a dead end. Consolidation does not
/// no-op against a digest with no recorded `source_run`; it ingests the rebuilt body once,
/// records the run on the active digest, and cold recall accepts that run without `digest_stale`.
#[tokio::test]
async fn a_rebuilt_digest_is_ingested_once_and_cold_recall_is_current() {
    let _guard = common::STRATA_ENV_LOCK.lock().await;
    set_kek();
    let db = common::TestDb::fresh().await;
    let (tenant, card) = seed(&db).await;
    let user = seeded_user(&db).await;
    let (base, stub) = stub().await;
    set_env(&base);

    let rebuilt = invoke_action(
        &db,
        tenant,
        user,
        "memory.digest_rebuild",
        json!({"card_id": card, "dry_run": false, "confirm": true}),
    )
    .await;
    assert_eq!(rebuilt.status, 200, "{}", rebuilt.body);
    let rebuilt_out = rebuilt.body.get("output").unwrap_or(&rebuilt.body);
    assert_eq!(rebuilt_out["changed"], true, "{rebuilt_out}");
    assert_eq!(rebuilt_out["written"], true, "{rebuilt_out}");
    assert_eq!(
        stub.ingested.lock().expect("lock").len(),
        0,
        "the rebuild action itself does not ingest"
    );

    memory_consolidate::run(&db.runtime, tenant, &json!({"card_id": card}))
        .await
        .expect("consolidation after rebuild");
    let ingested = stub.ingested.lock().expect("lock").clone();
    assert_eq!(
        ingested.len(),
        1,
        "consolidation ingests the rebuilt digest once: {ingested:?}"
    );
    let run = ingested[0]["source_run"]
        .as_str()
        .expect("ingested source_run")
        .to_owned();

    // The active digest now records the ingest run and the rebuilt content hash.
    let meta = {
        let mut tx = conveyor_store::begin_scoped(&db.runtime, tenant)
            .await
            .expect("scope");
        let meta = conveyor_store::memory::latest_digest_meta_tx(
            &mut tx,
            tenant,
            card,
            chrono::Utc::now(),
        )
        .await
        .expect("digest meta")
        .expect("an active digest exists");
        tx.commit().await.expect("commit");
        meta
    };
    assert_eq!(meta["source_run"].as_str(), Some(run.as_str()));
    assert_eq!(
        meta["content_hash"], ingested[0]["metadata"]["content_hash"],
        "the digest hash matches the ingested document"
    );

    // Cold recall accepts the ingested run: the hit is served with no digest_stale warning.
    let recalled = invoke_action(
        &db,
        tenant,
        user,
        "memory.recall",
        json!({"card_id": card, "query": "found the cause"}),
    )
    .await;
    assert_eq!(recalled.status, 200, "{}", recalled.body);
    let out = recalled.body.get("output").unwrap_or(&recalled.body);
    let cold = out["cold"].as_array().expect("cold hits");
    assert_eq!(cold.len(), 1, "the current digest run is served: {out}");
    assert_eq!(cold[0]["id"], "digest-hit");
    let warnings = out["warnings"].as_array().expect("warnings");
    assert!(
        warnings.iter().all(|warning| !warning
            .as_str()
            .is_some_and(|text| text.contains("digest_stale"))),
        "no digest_stale after consolidation: {out}"
    );
}

/// Defect 2: when the last active row is excluded, consolidation retires the stale digest, so
/// the compiled prompt memory drops it and cold recall serves no stale hits.
#[tokio::test]
async fn an_empty_active_set_retires_the_stale_digest_for_prompt_and_recall() {
    let _guard = common::STRATA_ENV_LOCK.lock().await;
    set_kek();
    let db = common::TestDb::fresh().await;
    let (tenant, _card) = seed(&db).await;
    let user = seeded_user(&db).await;
    let card_f = add_bare_card(&db, tenant).await;
    let remembered = invoke_action(
        &db,
        tenant,
        user,
        "memory.remember",
        json!({"card_id": card_f, "body": "secret fact F", "kind": "fact"}),
    )
    .await;
    assert_eq!(remembered.status, 201, "{}", remembered.body);
    let (base, stub) = stub().await;
    set_env(&base);

    memory_consolidate::run(&db.runtime, tenant, &json!({"card_id": card_f}))
        .await
        .expect("consolidate F");
    let ingested = stub.ingested.lock().expect("lock").clone();
    assert_eq!(ingested.len(), 1);
    assert!(
        ingested[0]["text"]
            .as_str()
            .expect("digest text")
            .contains("secret fact F"),
        "the first digest contains F: {ingested:?}"
    );
    let old_digest_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM work_package_memory
          WHERE tenant_id = $1 AND card_id = $2 AND kind = 'digest'",
    )
    .bind(tenant.as_uuid())
    .bind(card_f)
    .fetch_one(&db.super_pool)
    .await
    .expect("digest row");
    let fact_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM work_package_memory
          WHERE tenant_id = $1 AND card_id = $2 AND kind <> 'digest'",
    )
    .bind(tenant.as_uuid())
    .bind(card_f)
    .fetch_one(&db.super_pool)
    .await
    .expect("fact row");

    let excluded = invoke_action(
        &db,
        tenant,
        user,
        "memory.record_exclude",
        json!({"record_id": fact_id, "reason": "no longer true"}),
    )
    .await;
    assert_eq!(excluded.status, 201, "{}", excluded.body);

    memory_consolidate::run(&db.runtime, tenant, &json!({"card_id": card_f}))
        .await
        .expect("consolidate empty active set");
    assert_eq!(
        stub.ingested.lock().expect("lock").len(),
        1,
        "an empty active set ingests nothing"
    );

    let selection = {
        let mut tx = conveyor_store::begin_scoped(&db.runtime, tenant)
            .await
            .expect("scope");
        let selection = conveyor_store::memory::select_for_prompt_with_manifest_tx(
            &mut tx,
            tenant,
            card_f,
            &conveyor_domain::prompt::MemorySelector::default(),
        )
        .await
        .expect("prompt selection");
        tx.commit().await.expect("commit");
        selection
    };
    assert!(
        selection
            .lines
            .iter()
            .all(|line| !line.body.contains("secret fact F")),
        "the excluded fact is not in the prompt memory: {:?}",
        selection.lines
    );
    assert!(
        selection.lines.iter().all(|line| line.id != old_digest_id),
        "the old digest is not selected: {:?}",
        selection.lines
    );
    assert!(
        selection.lines.is_empty(),
        "no active memory means no prompt memory line: {:?}",
        selection.lines
    );
    let marker: Option<(Uuid, bool, bool, Option<Uuid>)> = sqlx::query_as(
        "SELECT id,
                COALESCE(meta->>'empty' = 'true', false),
                valid_from = valid_until,
                supersedes_id
           FROM work_package_memory
          WHERE tenant_id = $1 AND card_id = $2 AND kind = 'digest'
            AND meta->>'empty' = 'true'",
    )
    .bind(tenant.as_uuid())
    .bind(card_f)
    .fetch_optional(&db.super_pool)
    .await
    .expect("read the empty-state marker row");
    let (marker_id, is_empty, bounds_equal, marker_supersedes) =
        marker.expect("the empty-state marker row exists");
    assert!(is_empty, "the marker row records meta.empty = true");
    assert!(
        bounds_equal,
        "the marker row has an empty validity window (valid_from = valid_until)"
    );
    assert_ne!(marker_id, old_digest_id, "the marker is a new digest row");
    assert_eq!(
        marker_supersedes,
        Some(old_digest_id),
        "the marker row supersedes the stale digest"
    );
    let latest_meta = {
        let mut tx = conveyor_store::begin_scoped(&db.runtime, tenant)
            .await
            .expect("scope");
        let meta = conveyor_store::memory::latest_digest_meta_tx(
            &mut tx,
            tenant,
            card_f,
            chrono::Utc::now(),
        )
        .await
        .expect("latest digest meta");
        tx.commit().await.expect("commit");
        meta
    };
    assert!(
        latest_meta.is_none(),
        "the retired marker is not an active digest: {latest_meta:?}"
    );
    assert!(
        selection
            .entries
            .iter()
            .all(|entry| entry["id"] != json!(old_digest_id)),
        "no prompt manifest entry names the retired digest: {:?}",
        selection.entries
    );

    let recalled = invoke_action(
        &db,
        tenant,
        user,
        "memory.recall",
        json!({"card_id": card_f, "query": "secret fact F"}),
    )
    .await;
    assert_eq!(recalled.status, 200, "{}", recalled.body);
    let out = recalled.body.get("output").unwrap_or(&recalled.body);
    let cold = out["cold"].as_array().expect("cold hits");
    assert!(
        cold.is_empty(),
        "no stale cold hit is served for the retired digest: {out}"
    );
}

/// Defect 3: excluding the active digest row removes it from recall's cold identity and from
/// consolidation's no-op check: recall serves no cold hits and consolidation re-ingests.
#[tokio::test]
async fn excluding_the_active_digest_is_not_served_or_used_as_a_no_op() {
    let _guard = common::STRATA_ENV_LOCK.lock().await;
    set_kek();
    let db = common::TestDb::fresh().await;
    let (tenant, card) = seed(&db).await;
    let user = seeded_user(&db).await;
    let (base, stub) = stub().await;
    set_env(&base);

    memory_consolidate::run(&db.runtime, tenant, &json!({"card_id": card}))
        .await
        .expect("consolidate");
    assert_eq!(stub.ingested.lock().expect("lock").len(), 1);
    let digest_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM work_package_memory
          WHERE tenant_id = $1 AND card_id = $2 AND kind = 'digest'",
    )
    .bind(tenant.as_uuid())
    .bind(card)
    .fetch_one(&db.super_pool)
    .await
    .expect("digest row");

    let excluded = invoke_action(
        &db,
        tenant,
        user,
        "memory.record_exclude",
        json!({"record_id": digest_id, "reason": "digest is stale"}),
    )
    .await;
    assert_eq!(excluded.status, 201, "{}", excluded.body);

    let recalled = invoke_action(
        &db,
        tenant,
        user,
        "memory.recall",
        json!({"card_id": card, "query": "found the cause"}),
    )
    .await;
    assert_eq!(recalled.status, 200, "{}", recalled.body);
    let out = recalled.body.get("output").unwrap_or(&recalled.body);
    let cold = out["cold"].as_array().expect("cold hits");
    assert!(
        cold.is_empty(),
        "an excluded digest cannot serve cold hits: {out}"
    );

    memory_consolidate::run(&db.runtime, tenant, &json!({"card_id": card}))
        .await
        .expect("consolidate after digest exclusion");
    assert_eq!(
        stub.ingested.lock().expect("lock").len(),
        2,
        "the excluded digest did not satisfy consolidation's no-op check"
    );
    let active_meta = {
        let mut tx = conveyor_store::begin_scoped(&db.runtime, tenant)
            .await
            .expect("scope");
        let meta = conveyor_store::memory::latest_digest_meta_tx(
            &mut tx,
            tenant,
            card,
            chrono::Utc::now(),
        )
        .await
        .expect("digest meta")
        .expect("a fresh active digest exists");
        tx.commit().await.expect("commit");
        meta
    };
    assert!(
        active_meta
            .get("source_run")
            .and_then(Value::as_str)
            .is_some_and(|run| !run.is_empty()),
        "the fresh digest records its source_run: {active_meta}"
    );
}

/// MEM-1: expiring a row leaves the next digest and makes the cold state current; recall serves
/// the fresh digest with no digest_stale warning and prompt selection explains the expired row.
#[tokio::test]
async fn an_expired_row_leaves_the_next_digest_and_recall() {
    let _guard = common::STRATA_ENV_LOCK.lock().await;
    set_kek();
    let db = common::TestDb::fresh().await;
    let (tenant, _seed_card) = seed(&db).await;
    let user = seeded_user(&db).await;
    let card = add_bare_card(&db, tenant).await;

    let forgotten = invoke_action(
        &db,
        tenant,
        user,
        "memory.remember",
        json!({"card_id": card, "body": "expires after consolidation", "kind": "fact"}),
    )
    .await;
    assert_eq!(forgotten.status, 201, "{}", forgotten.body);
    let forgotten_out = forgotten.body.get("output").unwrap_or(&forgotten.body);
    let forgotten_id = Uuid::parse_str(forgotten_out["id"].as_str().expect("remembered record id"))
        .expect("record uuid");
    let kept = invoke_action(
        &db,
        tenant,
        user,
        "memory.remember",
        json!({"card_id": card, "body": "stays after expiry", "kind": "attempt"}),
    )
    .await;
    assert_eq!(kept.status, 201, "{}", kept.body);

    let (base, stub) = stub().await;
    set_env(&base);
    memory_consolidate::run(&db.runtime, tenant, &json!({"card_id": card}))
        .await
        .expect("first consolidate");
    let first_ingested = stub.ingested.lock().expect("lock").clone();
    assert_eq!(first_ingested.len(), 1);
    let first_text = first_ingested[0]["text"].as_str().expect("text");
    assert!(
        first_text.contains("expires after consolidation"),
        "{first_text}"
    );
    assert!(first_text.contains("stays after expiry"), "{first_text}");

    let expired = invoke_action(
        &db,
        tenant,
        user,
        "memory.record_expire",
        json!({
            "record_id": forgotten_id,
            "valid_until": (chrono::Utc::now() - chrono::Duration::hours(1)).to_rfc3339(),
            "reason": "no longer true",
        }),
    )
    .await;
    assert_eq!(expired.status, 200, "{}", expired.body);
    let expired_out = expired.body.get("output").unwrap_or(&expired.body);
    assert_eq!(expired_out["status"], "expired", "{}", expired.body);

    memory_consolidate::run(&db.runtime, tenant, &json!({"card_id": card}))
        .await
        .expect("consolidate after expiry");
    let ingested = stub.ingested.lock().expect("lock").clone();
    assert_eq!(
        ingested.len(),
        2,
        "expiry changes the active set so a new digest is ingested"
    );
    let second = &ingested[1];
    let second_text = second["text"].as_str().expect("digest text");
    assert!(
        !second_text.contains("expires after consolidation"),
        "the expired row left the digest: {second_text}"
    );
    assert!(
        second_text.contains("stays after expiry"),
        "the active row stayed in the digest: {second_text}"
    );
    assert_ne!(
        ingested[0]["metadata"]["content_hash"], second["metadata"]["content_hash"],
        "the content hash changes when a row expires"
    );
    assert_eq!(second["metadata"]["rows_kept"], 1, "{second}");

    let recalled = invoke_action(
        &db,
        tenant,
        user,
        "memory.recall",
        json!({"card_id": card, "query": "stays after expiry"}),
    )
    .await;
    assert_eq!(recalled.status, 200, "{}", recalled.body);
    let out = recalled.body.get("output").unwrap_or(&recalled.body);
    let hot = out["hot"].as_array().expect("hot rows");
    assert!(
        hot.iter().all(|row| row["id"] != forgotten_id.to_string()),
        "the expired row is not hot: {out}"
    );
    let cold = out["cold"].as_array().expect("cold hits");
    assert_eq!(cold.len(), 1, "the current digest run is served: {out}");
    assert_eq!(cold[0]["source_run"], second["source_run"]);
    let warnings = out["warnings"].as_array().expect("warnings");
    assert!(
        warnings.iter().all(|warning| !warning
            .as_str()
            .is_some_and(|text| text.contains("digest_stale"))),
        "no digest_stale after the second consolidation: {out}"
    );

    let selection = {
        let mut tx = conveyor_store::begin_scoped(&db.runtime, tenant)
            .await
            .expect("scope");
        let selection = conveyor_store::memory::select_for_prompt_with_manifest_tx(
            &mut tx,
            tenant,
            card,
            &conveyor_domain::prompt::MemorySelector::default(),
        )
        .await
        .expect("prompt selection");
        tx.commit().await.expect("commit");
        selection
    };
    assert!(
        selection
            .lines
            .iter()
            .all(|line| line.id != forgotten_id
                && !line.body.contains("expires after consolidation")),
        "the expired row is not selected: {:?}",
        selection.lines
    );
    assert!(
        selection
            .lines
            .iter()
            .any(|line| line.body.contains("stays after expiry")),
        "the active row survives in the selected digest: {:?}",
        selection.lines
    );
    let expired_entry = selection
        .entries
        .iter()
        .find(|entry| entry["id"] == json!(forgotten_id))
        .expect("expired manifest entry");
    assert_eq!(expired_entry["decision"], "excluded", "{expired_entry}");
    assert_eq!(expired_entry["code"], "expired", "{expired_entry}");
}

/// U4.2 / MEM-1: superseding a row leaves the next digest and the prompt memory: the corrected
/// successor replaces the original, the digest covers only the survivor, and the digest meta
/// lists only that row.
#[tokio::test]
async fn a_superseded_row_leaves_the_next_digest() {
    let _guard = common::STRATA_ENV_LOCK.lock().await;
    set_kek();
    let db = common::TestDb::fresh().await;
    let (tenant, _seed_card) = seed(&db).await;
    let user = seeded_user(&db).await;
    let card = add_bare_card(&db, tenant).await;

    let original = invoke_action(
        &db,
        tenant,
        user,
        "memory.remember",
        json!({"card_id": card, "body": "original fact", "kind": "fact"}),
    )
    .await;
    assert_eq!(original.status, 201, "{}", original.body);
    let original_out = original.body.get("output").unwrap_or(&original.body);
    let original_id = Uuid::parse_str(original_out["id"].as_str().expect("original record id"))
        .expect("original uuid");

    let superseded = invoke_action(
        &db,
        tenant,
        user,
        "memory.record_supersede",
        json!({
            "record_id": original_id,
            "body": "corrected fact",
            "reason": "new evidence",
        }),
    )
    .await;
    assert_eq!(superseded.status, 201, "{}", superseded.body);
    let superseded_out = superseded.body.get("output").unwrap_or(&superseded.body);
    let successor_id = Uuid::parse_str(superseded_out["id"].as_str().expect("successor record id"))
        .expect("successor uuid");

    let (base, stub) = stub().await;
    set_env(&base);
    memory_consolidate::run(&db.runtime, tenant, &json!({"card_id": card}))
        .await
        .expect("consolidate after supersede");

    let ingested = stub.ingested.lock().expect("lock").clone();
    assert_eq!(ingested.len(), 1, "one document per consolidation");
    let text = ingested[0]["text"].as_str().expect("digest text");
    assert!(
        text.contains("corrected fact"),
        "the successor is in the digest: {text}"
    );
    assert!(
        !text.contains("original fact"),
        "the superseded original left the digest: {text}"
    );
    assert_eq!(ingested[0]["metadata"]["rows_kept"], 1, "{}", ingested[0]);

    let meta = {
        let mut tx = conveyor_store::begin_scoped(&db.runtime, tenant)
            .await
            .expect("scope");
        let meta = conveyor_store::memory::latest_digest_meta_tx(
            &mut tx,
            tenant,
            card,
            chrono::Utc::now(),
        )
        .await
        .expect("digest meta")
        .expect("an active digest exists");
        tx.commit().await.expect("commit");
        meta
    };
    let row_ids: Vec<Uuid> = meta["row_ids"]
        .as_array()
        .expect("row_ids array")
        .iter()
        .map(|value| Uuid::parse_str(value.as_str().expect("row id string")).expect("row id uuid"))
        .collect();
    assert_eq!(
        row_ids,
        vec![successor_id],
        "the digest meta covers only the successor: {meta}"
    );
}

/// MEM-5 / MEM-1: two concurrent consolidations of one card serialise on the per-card advisory
/// lock, so the digest is ingested once, one digest row is written, and the prune still happens.
#[tokio::test]
async fn concurrent_consolidations_of_one_card_ingest_once() {
    let _guard = common::STRATA_ENV_LOCK.lock().await;
    set_kek();
    let db = common::TestDb::fresh().await;
    let (tenant, card) = seed(&db).await;
    let (base, stub) = stub().await;
    set_env(&base);

    let payload = json!({"card_id": card});
    let (first, second) = tokio::join!(
        memory_consolidate::run(&db.runtime, tenant, &payload),
        memory_consolidate::run(&db.runtime, tenant, &payload),
    );
    first.expect("first concurrent consolidation");
    second.expect("second concurrent consolidation");

    let ingested = stub.ingested.lock().expect("lock").clone();
    assert_eq!(
        ingested.len(),
        1,
        "the advisory lock serialises the pair; only one document is ingested"
    );
    let source_run = ingested[0]["source_run"]
        .as_str()
        .expect("ingested source_run")
        .to_owned();
    let digest_rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM work_package_memory
          WHERE tenant_id = $1 AND card_id = $2 AND kind = 'digest'",
    )
    .bind(tenant.as_uuid())
    .bind(card)
    .fetch_one(&db.super_pool)
    .await
    .expect("digest rows");
    assert_eq!(digest_rows, 1, "one digest row for the card");

    let prunes = stub.pruned.lock().expect("lock").clone();
    assert_eq!(
        prunes.len(),
        2,
        "the ingest path prunes once and the no-op path retries the prune"
    );
    let expected_source = format!("conveyor:work:{card}");
    for (source, except_run) in &prunes {
        assert_eq!(source, &expected_source);
        assert_eq!(except_run.as_deref(), Some(source_run.as_str()));
    }
}

/// Defect 1 regression: a stale post-commit prune never races a newer consolidation. The first
/// job's prune is held open inside its guarded transaction; a second consolidation started while
/// it is blocked must wait on the per-card advisory lock instead of ingesting and committing a
/// newer run that the first job's prune would then delete (or that would delete the first run
/// under the unguarded order).
#[tokio::test]
async fn a_stale_prune_never_deletes_a_newer_digest() {
    let _guard = common::STRATA_ENV_LOCK.lock().await;
    set_kek();
    let db = common::TestDb::fresh().await;
    let (tenant, card) = seed(&db).await;
    let (base, stub) = stub().await;
    set_env(&base);
    stub.block_first_prune.store(true, Ordering::SeqCst);

    let first_runtime = db.runtime.clone();
    let first = tokio::spawn(async move {
        memory_consolidate::run(&first_runtime, tenant, &json!({"card_id": card})).await
    });
    tokio::time::timeout(Duration::from_secs(10), stub.first_prune_entered.notified())
        .await
        .expect("the first consolidation reached its prune");

    // New active memory arrives after the first digest was built and committed.
    sqlx::query(
        "INSERT INTO work_package_memory (tenant_id, project_id, card_id, kind, source, body)
         SELECT $1, m.project_id, $2, 'decision', 'human', 'learned later'
           FROM work_package_memory m
          WHERE m.tenant_id = $1 AND m.card_id = $2 AND m.kind <> 'digest'
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(card)
    .execute(&db.super_pool)
    .await
    .expect("a newer active memory row");

    let second_runtime = db.runtime.clone();
    let second = tokio::spawn(async move {
        memory_consolidate::run(&second_runtime, tenant, &json!({"card_id": card})).await
    });

    // Give the second consolidation a bounded window to make progress. With the guarded prune
    // the first job still holds the per-card advisory lock around its blocked prune, so the
    // second job cannot ingest its newer run until the first prune returns.
    let second_progressed = tokio::time::timeout(Duration::from_millis(500), async {
        loop {
            if stub.ingested.lock().expect("lock").len() > 1 {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .is_ok();
    assert!(
        !second_progressed,
        "the second consolidation must block on the per-card lock while the first prune holds it"
    );
    assert_eq!(
        stub.ingested.lock().expect("lock").len(),
        1,
        "only the first run was ingested while its prune is blocked"
    );

    stub.release_first_prune.add_permits(1);
    first
        .await
        .expect("first task")
        .expect("first consolidation succeeds");
    second
        .await
        .expect("second task")
        .expect("second consolidation succeeds");

    let ingested = stub.ingested.lock().expect("lock").clone();
    assert_eq!(ingested.len(), 2, "two runs were ingested");
    let first_run = ingested[0]["source_run"]
        .as_str()
        .expect("first source_run")
        .to_owned();
    let second_run = ingested[1]["source_run"]
        .as_str()
        .expect("second source_run")
        .to_owned();
    assert_ne!(first_run, second_run);
    let source = format!("conveyor:work:{card}");

    let documents = stub.documents.lock().expect("lock").clone();
    assert_eq!(
        documents,
        vec![(source.clone(), second_run.clone())],
        "only the newest run survives in strata"
    );
    let prunes = stub.pruned.lock().expect("lock").clone();
    assert_eq!(
        prunes,
        vec![
            (source.clone(), Some(first_run)),
            (source, Some(second_run.clone())),
        ],
        "the first job pruned for its own run before the second job pruned for the newer run"
    );

    let meta = {
        let mut tx = conveyor_store::begin_scoped(&db.runtime, tenant)
            .await
            .expect("scope");
        let meta = conveyor_store::memory::latest_digest_meta_tx(
            &mut tx,
            tenant,
            card,
            chrono::Utc::now(),
        )
        .await
        .expect("digest meta")
        .expect("an active digest exists");
        tx.commit().await.expect("commit");
        meta
    };
    assert_eq!(
        meta["source_run"].as_str(),
        Some(second_run.as_str()),
        "the committed digest records the newest run: {meta}"
    );
}

/// MEM-4: a digest that must shorten rows is still bounded by `MAX_DIGEST_BYTES`, carries the
/// truncation marker, records `truncated` metadata and is surfaced by `memory.recall`.
#[tokio::test]
async fn a_truncated_card_ingests_a_bounded_marked_document() {
    let _guard = common::STRATA_ENV_LOCK.lock().await;
    set_kek();
    let db = common::TestDb::fresh().await;
    let (tenant, _seed_card) = seed(&db).await;
    let user = seeded_user(&db).await;
    let card = add_bare_card(&db, tenant).await;
    let project: Uuid = sqlx::query_scalar(
        "SELECT b.project_id
           FROM card c JOIN board b ON b.id = c.board_id
          WHERE c.tenant_id = $1 AND c.id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(card)
    .fetch_one(&db.super_pool)
    .await
    .expect("project for the bare card");
    // Two 16 KiB 4-byte UTF-8 bodies: 131,072 bytes exceed the 64 KiB digest cap while each
    // row is still within MAX_BODY_CHARS, so both rows are kept and shortened.
    let oversized = "😀".repeat(MAX_BODY_CHARS);
    for _ in 0..2 {
        sqlx::query(
            "INSERT INTO work_package_memory (tenant_id, project_id, card_id, kind, source, body)
             VALUES ($1, $2, $3, 'fact', 'agent', $4)",
        )
        .bind(tenant.as_uuid())
        .bind(project)
        .bind(card)
        .bind(&oversized)
        .execute(&db.super_pool)
        .await
        .expect("oversized memory row");
    }

    let (base, stub) = stub().await;
    set_env(&base);
    memory_consolidate::run(&db.runtime, tenant, &json!({"card_id": card}))
        .await
        .expect("consolidate truncated card");
    let ingested = stub.ingested.lock().expect("lock").clone();
    assert_eq!(ingested.len(), 1);
    let document = &ingested[0];
    let text = document["text"].as_str().expect("digest text");
    assert!(
        text.len() <= MAX_DIGEST_BYTES,
        "digest body {} bytes exceeds the {MAX_DIGEST_BYTES}-byte cap",
        text.len()
    );
    assert!(
        text.contains(TRUNCATION_MARKER),
        "a truncated digest carries the marker"
    );
    assert_eq!(document["metadata"]["truncated"], true, "{document}");
    assert_eq!(document["metadata"]["rows_kept"], 2, "{document}");
    assert_eq!(document["metadata"]["rows_offered"], 2, "{document}");

    let recalled =
        invoke_action(&db, tenant, user, "memory.recall", json!({"card_id": card})).await;
    assert_eq!(recalled.status, 200, "{}", recalled.body);
    let out = recalled.body.get("output").unwrap_or(&recalled.body);
    assert_eq!(
        out["truncated"], true,
        "recall reports the current digest was truncated: {out}"
    );
}

/// The `truncated` flag reported by `memory.recall` belongs to the digest whose `content_hash`
/// matches the live active rows; a stale digest left behind by later memory must not report its
/// old truncation as current.
#[tokio::test]
async fn recall_reports_truncated_false_when_the_digest_is_stale() {
    let _guard = common::STRATA_ENV_LOCK.lock().await;
    set_kek();
    let db = common::TestDb::fresh().await;
    let (tenant, _seed_card) = seed(&db).await;
    let user = seeded_user(&db).await;
    let card = add_bare_card(&db, tenant).await;
    let project: Uuid = sqlx::query_scalar(
        "SELECT b.project_id
           FROM card c JOIN board b ON b.id = c.board_id
          WHERE c.tenant_id = $1 AND c.id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(card)
    .fetch_one(&db.super_pool)
    .await
    .expect("project for the bare card");
    let oversized = "😀".repeat(MAX_BODY_CHARS);
    for _ in 0..2 {
        sqlx::query(
            "INSERT INTO work_package_memory (tenant_id, project_id, card_id, kind, source, body)
             VALUES ($1, $2, $3, 'fact', 'agent', $4)",
        )
        .bind(tenant.as_uuid())
        .bind(project)
        .bind(card)
        .bind(&oversized)
        .execute(&db.super_pool)
        .await
        .expect("oversized memory row");
    }
    let (base, _stub) = stub().await;
    set_env(&base);
    memory_consolidate::run(&db.runtime, tenant, &json!({"card_id": card}))
        .await
        .expect("consolidate truncated card");

    let recalled =
        invoke_action(&db, tenant, user, "memory.recall", json!({"card_id": card})).await;
    assert_eq!(recalled.status, 200, "{}", recalled.body);
    let out = recalled.body.get("output").unwrap_or(&recalled.body);
    assert_eq!(
        out["truncated"], true,
        "the current truncated digest is reported: {out}"
    );

    // A later active row changes the live set, so the digest's recorded hash (and its
    // truncation flag) is stale relative to the rows recall now serves.
    sqlx::query(
        "INSERT INTO work_package_memory (tenant_id, project_id, card_id, kind, source, body)
         VALUES ($1, $2, $3, 'fact', 'agent', 'a newer fact')",
    )
    .bind(tenant.as_uuid())
    .bind(project)
    .bind(card)
    .execute(&db.super_pool)
    .await
    .expect("a newer active row");
    let recalled =
        invoke_action(&db, tenant, user, "memory.recall", json!({"card_id": card})).await;
    assert_eq!(recalled.status, 200, "{}", recalled.body);
    let out = recalled.body.get("output").unwrap_or(&recalled.body);
    assert_eq!(
        out["truncated"], false,
        "the stale digest's truncation flag is not reported: {out}"
    );
}

/// The unchanged-memory no-op path (first without a cached store while the token exists, then
/// without a token too) and the empty-active-set path must succeed without attempting ingest,
/// prune or store creation.
#[tokio::test]
async fn a_no_op_consolidation_without_store_or_token_still_succeeds() {
    let _guard = common::STRATA_ENV_LOCK.lock().await;
    set_kek();
    let db = common::TestDb::fresh().await;
    let (tenant, card) = seed(&db).await;

    // First consolidate normally so the card has an active digest with a recorded ingested run.
    let (base, first) = stub().await;
    set_env(&base);
    memory_consolidate::run(&db.runtime, tenant, &json!({"card_id": card}))
        .await
        .expect("initial consolidation");
    assert_eq!(
        first.ingested.lock().expect("lock").len(),
        1,
        "the first consolidation ingests the digest"
    );
    let digest_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM work_package_memory
          WHERE tenant_id = $1 AND card_id = $2 AND kind = 'digest'",
    )
    .bind(tenant.as_uuid())
    .bind(card)
    .fetch_one(&db.super_pool)
    .await
    .expect("the initial digest row");

    // Phase 1: keep the token, delete the cached tenant memory store, and point at a stub that
    // reports no existing store. The unchanged-memory no-op path resolves the store read-only
    // (`create_if_missing = false`), finds none, warns and still succeeds without creating a
    // store or attempting any ingest/prune.
    let (base2, second) = stub_with(true).await;
    set_env(&base2);
    sqlx::query("DELETE FROM tenant_memory_store WHERE tenant_id = $1")
        .bind(tenant.as_uuid())
        .execute(&db.super_pool)
        .await
        .expect("remove the cached tenant memory store");
    memory_consolidate::run(&db.runtime, tenant, &json!({"card_id": card}))
        .await
        .expect("no-op consolidation without a memory store");
    assert!(
        second.attempts.lock().expect("lock").is_empty(),
        "no ingest was attempted without a memory store"
    );
    assert!(
        second.ingested.lock().expect("lock").is_empty(),
        "nothing was ingested without a memory store"
    );
    assert!(
        second.pruned.lock().expect("lock").is_empty(),
        "nothing was pruned without a memory store"
    );
    assert_eq!(
        second.create_calls.load(Ordering::SeqCst),
        0,
        "no memory store was created"
    );
    let cached_store_rows: i64 =
        sqlx::query_scalar("SELECT count(*) FROM tenant_memory_store WHERE tenant_id = $1")
            .bind(tenant.as_uuid())
            .fetch_one(&db.super_pool)
            .await
            .expect("tenant memory store rows");
    assert_eq!(
        cached_store_rows, 0,
        "no cached tenant memory store row is written without an existing store"
    );

    // Phase 2: remove the token too. The no-op path cannot resolve its prune prerequisites at
    // all, so it warns and still succeeds without ingest, prune or store creation.
    sqlx::query("DELETE FROM secret WHERE tenant_id = $1 AND name = 'strata_rag.token'")
        .bind(tenant.as_uuid())
        .execute(&db.super_pool)
        .await
        .expect("remove the tenant strata token");
    memory_consolidate::run(&db.runtime, tenant, &json!({"card_id": card}))
        .await
        .expect("no-op consolidation without token or store");
    assert!(
        second.attempts.lock().expect("lock").is_empty(),
        "no ingest was attempted without a token"
    );
    assert!(
        second.ingested.lock().expect("lock").is_empty(),
        "nothing was ingested without a token"
    );
    assert!(
        second.pruned.lock().expect("lock").is_empty(),
        "nothing was pruned without a token"
    );
    assert_eq!(
        second.create_calls.load(Ordering::SeqCst),
        0,
        "no memory store was created without a token"
    );
    let digest_rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM work_package_memory
          WHERE tenant_id = $1 AND card_id = $2 AND kind = 'digest'",
    )
    .bind(tenant.as_uuid())
    .bind(card)
    .fetch_one(&db.super_pool)
    .await
    .expect("digest rows");
    assert_eq!(digest_rows, 1, "the unchanged digest was not rewritten");
    let current: Uuid = sqlx::query_scalar(
        "SELECT id FROM work_package_memory
          WHERE tenant_id = $1 AND card_id = $2 AND kind = 'digest'",
    )
    .bind(tenant.as_uuid())
    .bind(card)
    .fetch_one(&db.super_pool)
    .await
    .expect("the digest row");
    assert_eq!(current, digest_id, "the same digest row stayed active");

    // Empty-active-set path: a bare card also succeeds without touching token or store.
    let bare = add_bare_card(&db, tenant).await;
    for _ in 0..2 {
        memory_consolidate::run(&db.runtime, tenant, &json!({"card_id": bare}))
            .await
            .expect("empty-active-set consolidation without token or store");
    }
    let bare_digest_rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM work_package_memory
          WHERE tenant_id = $1 AND card_id = $2 AND kind = 'digest'",
    )
    .bind(tenant.as_uuid())
    .bind(bare)
    .fetch_one(&db.super_pool)
    .await
    .expect("bare-card digest rows");
    assert_eq!(bare_digest_rows, 0, "no digest row was written");
}
