//! conveyor#2671 — the knowledge workbench's three recorded read models.
//!
//! U4.1: an internal_agent run records the compiled context manifest at call time; `runs.context_get`
//!       returns the included and excluded entries with reason and budget, `prompt_sha256`, and
//!       never the compiled prompt text.
//! U4.2: `memory.record_get` returns both the original and its successor, and the exclusion reason.
//! U4.3: an imported source that nobody reviewed or published reports only imported/extracted.

use crate::support;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use axum::Json;
use axum::routing::get;
use conveyor_domain::TenantId;
use conveyor_domain::executor::ExecutorKind;
use conveyor_domain::prompt::MemorySelector;
use conveyor_store::begin_scoped;
use conveyor_store::memory::select_for_prompt_with_manifest_tx;
use conveyor_store::organisation::{
    NewIndustry, NewJob, PlacementIn, industry_create_tx, job_binding_create_tx, job_create_tx,
    job_release_publish_tx,
};
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const APP_KEY: &str = "conveyor";
const LEAF: &str = "0195f48b-d000-7000-8000-0000000000aa";

static STUBS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn fixture() -> (support::Pg, support::Seeded, support::Running) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, seeded, running)
}

async fn board_lane_card(running: &support::Running) -> (String, String, String, String) {
    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({"title": format!("Knowledge {}", Uuid::now_v7().simple()), "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = text(output(&created), "id");
    let (status, view) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let board_id = text(&output(&view)["boards"][0], "id");
    let (status, board) = running
        .invoke(
            "boards.get",
            TOKEN,
            json!({"id": board_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{board}");
    let lane = output(&board)["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .unwrap_or_else(|| panic!("no active lane in {board}"));
    let lane_id = text(&lane["list"], "id");
    let (status, created) = running
        .invoke(
            "cards.create",
            TOKEN,
            json!({"board_id": board_id, "list_id": lane_id,
                   "name": "Explain the header", "card_type_code": "feature"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    (project_id, board_id, lane_id, text(output(&created), "id"))
}

async fn create_recipe(running: &support::Running, key: &str, query: &str) {
    let (status, body) = running
        .invoke(
            "prompt_recipes.create",
            TOKEN,
            json!({
                "key": key,
                "title": "Knowledge read test",
                "sections": [
                    {"position": 1, "source_kind": "system", "required": true,
                     "template": "CONTEXT MANIFEST SENTINEL: never store this system prompt text."},
                    {"position": 2, "source_kind": "knowledge",
                     "selector": {"query": query, "top_k": 4}},
                    {"position": 3, "source_kind": "memory",
                     "selector": {"limit": 1, "include_digest": false}},
                    {"position": 4, "source_kind": "project_card"}
                ]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": key, "version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
}

async fn seed_agent(
    pg: &support::Pg,
    seeded: &support::Seeded,
    prompt_ref: &str,
    model_ref: &str,
) -> (Uuid, Uuid) {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let (capability_id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, 'cap.knowledge_read', 'Knowledge read', 'active') RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("capability");
    let (agent_id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, status, model_ref, prompt_ref, allowed_actions,
              max_iterations, timeout_secs)
         VALUES ($1, $2, 'reader', 'tool_agent', 'active', $3, $4, '{}', 3, 60)
         RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(capability_id)
    .bind(model_ref)
    .bind(prompt_ref)
    .fetch_one(&mut *tx)
    .await
    .expect("agent");
    sqlx::query(
        "INSERT INTO capability_knowledge
             (tenant_id, capability_id, pack_key, pack_version, required)
         VALUES ($1, $2, 'devpack', 1, true)",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(capability_id)
    .execute(&mut *tx)
    .await
    .expect("bind the pack");
    tx.commit().await.expect("commit");
    (capability_id, agent_id)
}

async fn seed_job(
    pg: &support::Pg,
    seeded: &support::Seeded,
    key: &str,
    recipe: &str,
) -> (Uuid, Uuid) {
    let definition = json!({
        "executor_kind": "internal_agent",
        "prompt_recipe": recipe,
        "model_ref": "router/release",
        "title": "Knowledge job",
        "charter": "write a draft",
        "limits": {"cost_budget_usd": 100},
    });
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let industry = industry_create_tx(
        &mut tx,
        seeded.tenant,
        &NewIndustry {
            key: format!("ind-{key}"),
            name: "Industry".to_owned(),
            meta: json!({}),
        },
    )
    .await
    .expect("industry");
    let department = conveyor_store::actions::department_create(
        &mut tx,
        seeded.tenant,
        &conveyor_store::actions::NewDepartment {
            name: "delivery",
            parent_id: None,
            industry_id: Some(industry.id),
            ordinal: Some(1),
            is_primary: true,
        },
    )
    .await
    .expect("department");
    let job = job_create_tx(
        &mut tx,
        seeded.tenant,
        &NewJob {
            job_key: key.to_owned(),
            industry_id: industry.id,
            family: "engineering".to_owned(),
            title: "Knowledge job".to_owned(),
            status: "active".to_owned(),
            definition,
            meta: json!({}),
            departments: vec![PlacementIn {
                department_id: department.id,
                ordinal: 1,
                is_primary: true,
            }],
        },
    )
    .await
    .expect("job");
    let release = job_release_publish_tx(&mut tx, seeded.tenant, job.id)
        .await
        .expect("release");
    tx.commit().await.expect("commit");
    (job.id, release.id)
}

async fn bind(
    pg: &support::Pg,
    seeded: &support::Seeded,
    job: Uuid,
    release: Uuid,
    agent: Uuid,
    capability: Uuid,
) -> Uuid {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let binding = job_binding_create_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::organisation::NewBinding {
            job_id: job,
            release_id: release,
            executor_kind: ExecutorKind::internal_agent(),
            process_id: None,
            capability_agent_id: Some(agent),
            capability_id: Some(capability),
            meta: json!({"limits": {"cost_budget_usd": 1.0}}),
            status: conveyor_domain::organisation::BindingStatus::Active,
        },
        &conveyor_domain::executor::Registry::builtin(),
    )
    .await
    .expect("binding");
    tx.commit().await.expect("commit");
    binding.id
}

async fn stub_router() -> (String, Arc<Mutex<Vec<String>>>) {
    let prompts: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let state = prompts.clone();
    let app = axum::Router::new().route(
        "/api/chat/completions",
        axum::routing::post(move |axum::Json(body): axum::Json<Value>| {
            let state = state.clone();
            async move {
                if let Some(messages) = body.get("messages").and_then(Value::as_array) {
                    for message in messages {
                        let role = message.get("role").and_then(Value::as_str);
                        let content = message.get("content").and_then(Value::as_str);
                        if role == Some("system")
                            && let Some(content) = content
                        {
                            state.lock().expect("prompts").push(content.to_owned());
                        }
                    }
                }
                axum::Json(json!({
                    "id": "chatcmpl-knowledge",
                    "choices": [{
                        "index": 0,
                        "message": {"role": "assistant", "content": "the knowledge draft"},
                        "finish_reason": "stop"
                    }],
                    "usage": {"total_tokens": 7}
                }))
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind router stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, prompts)
}

async fn strata_stub(
    included_source: Uuid,
    included_passage: Uuid,
    excluded_source: Uuid,
    excluded_passage: Uuid,
) -> String {
    let app = axum::Router::new()
        .route(
            "/api/platform/packs/{key}/{version}/stores",
            get(|| async { Json(json!({"stores": [{"kind": "leaf", "id": LEAF}]})) }),
        )
        .route(
            "/api/query",
            axum::routing::post(move || async move {
                Json(json!({
                    "results": [
                        {
                            "id": "hit-included",
                            "text": "included passage secret text",
                            "metadata": {
                                "source_id": included_source.to_string(),
                                "passage_id": included_passage.to_string()
                            }
                        },
                        {
                            "id": "hit-excluded",
                            "text": "excluded passage secret text",
                            "metadata": {
                                "source_id": excluded_source.to_string(),
                                "passage_id": excluded_passage.to_string()
                            }
                        }
                    ]
                }))
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind strata stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    base
}

/// A strata stub returning a fixed hit list for the compiler's pack retrieval.
async fn strata_hits_stub(results: Vec<Value>) -> String {
    let app = axum::Router::new()
        .route(
            "/api/platform/packs/{key}/{version}/stores",
            get(|| async { Json(json!({"stores": [{"kind": "leaf", "id": LEAF}]})) }),
        )
        .route(
            "/api/query",
            axum::routing::post(move || {
                let results = results.clone();
                async move { Json(json!({"results": results})) }
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind strata hits stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    base
}

async fn scalar<T>(pg: &support::Pg, tenant: TenantId, sql: &str, id: Uuid) -> T
where
    T: for<'r> sqlx::Decode<'r, sqlx::Postgres> + sqlx::Type<sqlx::Postgres> + Send + Unpin,
{
    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
    let value = sqlx::query_scalar(sqlx::AssertSqlSafe(sql.to_owned()))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_one(&mut *tx)
        .await
        .expect("scalar");
    tx.commit().await.expect("commit");
    value
}

/// U4.1 — a run's compiled context is readable after the call.
#[tokio::test]
async fn context_manifest_lists_included_and_excluded_entries() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (router, prompts) = stub_router().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    let (project, _board, _lane, card) = board_lane_card(&running).await;
    let (capability, agent) = seed_agent(&pg, &seeded, "knowledge_read@1", "router/medium").await;
    create_recipe(&running, "knowledge_read", "the header").await;

    let (status, body) = running
        .invoke(
            "secrets.create",
            TOKEN,
            json!({"name": "strata_rag.token", "value": "test-token-not-a-credential"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let (status, body) = running
        .invoke(
            "secrets.create",
            TOKEN,
            json!({"name": "llm_medium.token", "value": "test-inference-token"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    // Two local sources: one passage reviewed, one disabled so retrieval excludes it.
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let (source_included, passage_included): (Uuid, Uuid) = sqlx::query_as(
        "WITH source AS (
             INSERT INTO source
                 (tenant_id, key, title, kind, origin, imported_at, extracted_at, extraction_state,
                  reviewed_at)
             VALUES ($1, 'source-included', 'Included source', 'document', '{}'::jsonb,
                     now(), now(), 'extracted', now())
             RETURNING id
         )
         INSERT INTO source_passage
             (tenant_id, source_id, ordinal, locator, content, extract_state, review_state, enabled)
         SELECT $1, source.id, 0, 'p.1', 'the included source content', 'extracted', 'reviewed', true
           FROM source
         RETURNING source_id, id",
    )
    .bind(seeded.tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("included source and passage");
    let (source_excluded, passage_excluded): (Uuid, Uuid) = sqlx::query_as(
        "WITH source AS (
             INSERT INTO source
                 (tenant_id, key, title, kind, origin, imported_at, extracted_at, extraction_state)
             VALUES ($1, 'source-excluded', 'Excluded source', 'document', '{}'::jsonb,
                     now(), now(), 'extracted')
             RETURNING id
         )
         INSERT INTO source_passage
             (tenant_id, source_id, ordinal, locator, content, extract_state, review_state, enabled)
         SELECT $1, source.id, 0, 'p.2', 'the excluded source content', 'extracted', 'reviewed', false
           FROM source
         RETURNING source_id, id",
    )
    .bind(seeded.tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("excluded source and passage");

    // Three memory rows: one selected, one excluded with a reason, one truncated by the limit.
    let (memory_included, memory_excluded, memory_truncated): (Uuid, Uuid, Uuid) = {
        let mut ids = Vec::new();
        for (index, (kind, body)) in [
            ("fact", "the current claim"),
            ("fact", "the stale claim"),
            ("fact", "the overflow claim"),
        ]
        .into_iter()
        .enumerate()
        {
            let id: Uuid = sqlx::query_scalar(
                "INSERT INTO work_package_memory
                     (tenant_id, project_id, card_id, capability_id, kind, source, body, meta,
                      created_at)
                 VALUES ($1, $2, $3, $4, $5, 'human', $6, '{}',
                         now() - ($7::int * interval '1 minute'))
                 RETURNING id",
            )
            .bind(seeded.tenant.as_uuid())
            .bind(Uuid::parse_str(&project).expect("project"))
            .bind(Uuid::parse_str(&card).expect("card"))
            .bind(capability)
            .bind(kind)
            .bind(body)
            .bind(i32::try_from(index).expect("index"))
            .fetch_one(&mut *tx)
            .await
            .expect("memory row");
            ids.push(id);
        }
        sqlx::query(
            "INSERT INTO memory_record_exclusion
                 (tenant_id, record_kind, record_id, reason)
             VALUES ($1, 'work_package_memory', $2, 'superseded by a later claim')",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(ids[1])
        .execute(&mut *tx)
        .await
        .expect("exclude the stale memory row");
        (ids[0], ids[1], ids[2])
    };
    tx.commit().await.expect("commit sources and memory");

    let strata = strata_stub(
        source_included,
        passage_included,
        source_excluded,
        passage_excluded,
    )
    .await;
    support::set_env("CONVEYOR_EXTERNAL_STRATA_RAG_URL", &strata);

    let (job, release) = seed_job(&pg, &seeded, "knowledge_job", "knowledge_read@1").await;
    let binding = bind(&pg, &seeded, job, release, agent, capability).await;
    let (status, created) = running
        .invoke(
            "runs.create",
            TOKEN,
            json!({"card_id": card, "job_binding_id": binding}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let run_id = Uuid::parse_str(&text(output(&created), "id")).expect("run id");

    conveyor_actions::executor::execute_run(&pg.runtime, seeded.tenant, APP_KEY, run_id)
        .await
        .expect("run.execute");

    let run_status: String = scalar(
        &pg,
        seeded.tenant,
        "SELECT status FROM run WHERE tenant_id = $1 AND id = $2",
        run_id,
    )
    .await;
    assert_eq!(run_status, "succeeded", "the internal_agent run completes");

    let (status, body) = running
        .invoke(
            "runs.context_get",
            TOKEN,
            json!({"id": run_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let manifest = output(&body);
    assert_eq!(manifest["has_manifest"], true, "{manifest}");
    let calls = manifest["calls"].as_array().expect("calls");
    assert_eq!(calls.len(), 1, "{manifest}");
    let call = &calls[0];
    assert_eq!(call["prompt_ref"], "knowledge_read@1");
    assert_eq!(call["prompt_version"], "1");
    assert!(
        call["prompt_sha256"]
            .as_str()
            .is_some_and(|hash| hash.len() == 64),
        "prompt_sha256 is a 64-char hash: {call}"
    );
    assert!(
        call["eligible_sources"]
            .as_array()
            .is_some_and(|pins| pins.iter().any(|pin| pin["pin"] == "devpack@1")),
        "the eligible source pin is recorded: {call}"
    );
    assert!(
        call["eligible_memory"]
            .as_array()
            .is_some_and(|rows| !rows.is_empty()),
        "the eligible memory selector is recorded: {call}"
    );
    let entries = call["entries"].as_array().expect("entries");
    fn find_entry(entries: &[Value], predicate: impl Fn(&Value) -> bool) -> &Value {
        entries
            .iter()
            .find(|entry| predicate(entry))
            .unwrap_or_else(|| panic!("no matching manifest entry in {entries:?}"))
    }
    let included_source = find_entry(entries, |entry| {
        entry["source_id"] == source_included.to_string()
    });
    assert_eq!(included_source["decision"], "included", "{included_source}");
    assert_eq!(included_source["reason"], "passage_reviewed");
    assert!(included_source["budget"].is_object(), "{included_source}");
    let excluded_source = find_entry(entries, |entry| {
        entry["source_id"] == source_excluded.to_string()
    });
    assert_eq!(excluded_source["decision"], "excluded", "{excluded_source}");
    assert_eq!(excluded_source["reason"], "passage_disabled");
    assert!(excluded_source["budget"].is_object(), "{excluded_source}");
    let included_memory = find_entry(entries, |entry| entry["id"] == memory_included.to_string());
    assert_eq!(included_memory["decision"], "included", "{included_memory}");
    assert!(included_memory["reason"].is_string(), "{included_memory}");
    assert!(included_memory["budget"].is_object(), "{included_memory}");
    let excluded_memory = find_entry(entries, |entry| entry["id"] == memory_excluded.to_string());
    assert_eq!(excluded_memory["decision"], "excluded", "{excluded_memory}");
    assert_eq!(excluded_memory["reason"], "superseded by a later claim");
    assert!(excluded_memory["budget"].is_object(), "{excluded_memory}");
    let truncated_memory = find_entry(entries, |entry| entry["id"] == memory_truncated.to_string());
    assert_eq!(
        truncated_memory["decision"], "truncated",
        "{truncated_memory}"
    );
    assert_eq!(truncated_memory["reason"], "memory_limit");
    assert!(truncated_memory["budget"].is_object(), "{truncated_memory}");

    // The manifest never stores the compiled prompt text, the system template, or entry bodies.
    let manifest_text = serde_json::to_string(manifest).expect("manifest json");
    for forbidden in [
        "CONTEXT MANIFEST SENTINEL",
        "included passage secret text",
        "excluded passage secret text",
        "the current claim",
        "the stale claim",
    ] {
        assert!(
            !manifest_text.contains(forbidden),
            "the manifest must not carry {forbidden:?}: {manifest_text}"
        );
    }
    // The actual compiled prompt did carry the included passage and excluded the disabled one.
    let sent = prompts.lock().expect("prompts");
    let compiled = sent.first().expect("one compiled prompt was sent");
    assert!(compiled.contains("CONTEXT MANIFEST SENTINEL"), "{compiled}");
    assert!(
        compiled.contains("included passage secret text"),
        "{compiled}"
    );
    assert!(
        !compiled.contains("excluded passage secret text"),
        "{compiled}"
    );
}

/// U4.2 — a superseded record keeps its history and names the exclusion reason.
#[tokio::test]
async fn memory_record_lifecycle_keeps_history_and_exclusion_reason() {
    let (_pg, _seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;

    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "the original claim", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let original = Uuid::parse_str(&text(output(&body), "id")).expect("original id");

    let (status, body) = running
        .invoke(
            "memory.record_supersede",
            TOKEN,
            json!({
                "record_id": original,
                "body": "the corrected claim",
                "reason": "new evidence supersedes the claim"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let successor = Uuid::parse_str(&text(output(&body), "id")).expect("successor id");
    assert_eq!(
        output(&body)["supersession"]["supersedes_id"],
        original.to_string(),
        "{body}"
    );

    let (status, body) = running
        .invoke(
            "memory.record_exclude",
            TOKEN,
            json!({"record_id": original, "reason": "the original claim is stale"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(output(&body)["reason"], "the original claim is stale");

    let (status, body) = running
        .invoke(
            "memory.record_get",
            TOKEN,
            json!({"record_id": original}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let got = output(&body);
    assert_eq!(got["record"]["id"], original.to_string());
    assert_eq!(got["record"]["taxonomy"], "claim");
    assert_eq!(got["record"]["status"], "excluded");
    assert_eq!(got["record"]["body"], "the original claim");
    assert_eq!(
        got["record"]["exclusion"]["reason"],
        "the original claim is stale"
    );
    assert_eq!(got["exclusion_reason"], "the original claim is stale");
    assert_eq!(got["successor"]["id"], successor.to_string());
    assert_eq!(got["successor"]["body"], "the corrected claim");
    assert_eq!(got["successor"]["taxonomy"], "claim");
    assert_eq!(got["successor"]["status"], "active");
    assert_eq!(
        got["successor"]["supersession"]["supersedes_id"],
        original.to_string()
    );
    assert_eq!(
        got["successor"]["supersession"]["supersedes_reason"],
        "new evidence supersedes the claim"
    );

    // Recall honours the exclusion: the original is out, its successor is in.
    let (status, body) = running
        .invoke(
            "memory.recall",
            TOKEN,
            json!({"card_id": card}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let hot = output(&body)["hot"].as_array().expect("hot rows");
    assert!(
        hot.iter().all(|row| row["id"] != original.to_string()),
        "the excluded row must not be recalled: {body}"
    );
    assert!(
        hot.iter().any(|row| row["id"] == successor.to_string()),
        "the successor is recalled: {body}"
    );

    let (status, body) = running
        .invoke(
            "memory.records_list",
            TOKEN,
            json!({"card_id": card, "taxonomy": "claim"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = output(&body)["items"].as_array().expect("items");
    assert_eq!(items.len(), 2, "{body}");
}

/// U4.3 — an imported source is not shown as reviewed, published or included.
#[tokio::test]
async fn imported_source_is_not_reviewed_or_published() {
    let (pg, seeded, running) = fixture().await;
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let source_id: Uuid = sqlx::query_scalar(
        "INSERT INTO source
             (tenant_id, key, title, kind, origin, imported_at, extracted_at, extraction_state)
         VALUES ($1, 'imported-source', 'Imported source', 'document',
                 '{\"filename\":\"handbook.pdf\"}'::jsonb, now(), now(), 'extracted')
         RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("source");
    for (ordinal, locator, content) in [
        (0, "p.1", "the first extracted passage"),
        (1, "p.2", "the second extracted passage"),
    ] {
        sqlx::query(
            "INSERT INTO source_passage
                 (tenant_id, source_id, ordinal, locator, content, extract_state, review_state, enabled)
             VALUES ($1, $2, $3, $4, $5, 'extracted', 'unreviewed', true)",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(source_id)
        .bind(ordinal)
        .bind(locator)
        .bind(content)
        .execute(&mut *tx)
        .await
        .expect("passage");
    }
    tx.commit().await.expect("commit");

    let (status, body) = running
        .invoke(
            "sources.get",
            TOKEN,
            json!({"id": source_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let source = output(&body);
    assert_eq!(source["id"], source_id.to_string());
    let passages = source["passages"].as_array().expect("passages");
    assert_eq!(passages.len(), 2, "{source}");
    assert_eq!(passages[0]["locator"], "p.1");
    assert_eq!(passages[0]["review_state"], "unreviewed");
    assert_eq!(passages[1]["locator"], "p.2");
    let chain = &source["chain"];
    assert_eq!(chain["imported"], true, "{chain}");
    assert_eq!(chain["extracted"], true, "{chain}");
    assert_eq!(chain["reviewed"], false, "{chain}");
    assert_eq!(chain["published"], false, "{chain}");
    assert_eq!(chain["eligible"], false, "{chain}");
    assert_eq!(chain["retrieved"], false, "{chain}");
    assert_eq!(chain["included"], false, "{chain}");

    let (status, body) = running
        .invoke(
            "sources.list",
            TOKEN,
            json!({"kind": "document"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = output(&body)["items"].as_array().expect("items");
    assert!(
        items.iter().any(|item| {
            item["id"] == source_id.to_string() && item["chain"]["imported"] == true
        }),
        "{body}"
    );
}

/// MEM-1: `memory.record_expire` updates validity, the record becomes expired, recall hides it
/// and the history keeps it; a blank reason is refused.
// @verify=memdef.2
#[tokio::test]
async fn record_expire_hides_the_record_with_expired_status() {
    let (pg, seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;

    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "the time-bound claim", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let record_id = Uuid::parse_str(&text(output(&body), "id")).expect("record id");

    // A blank reason is refused.
    let (status, body) = running
        .invoke(
            "memory.record_expire",
            TOKEN,
            json!({
                "record_id": record_id,
                "valid_until": (chrono::Utc::now() - chrono::Duration::hours(1)).to_rfc3339(),
                "reason": "   "
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");

    let valid_until =
        chrono::DateTime::<chrono::Utc>::from_timestamp(chrono::Utc::now().timestamp() - 3600, 0)
            .expect("valid_until");
    let (status, body) = running
        .invoke(
            "memory.record_expire",
            TOKEN,
            json!({
                "record_id": record_id,
                "valid_until": valid_until.to_rfc3339(),
                "reason": "the claim no longer holds"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["id"], record_id.to_string(), "{body}");
    assert_eq!(output(&body)["status"], "expired", "{body}");
    let resulting_valid_from = output(&body)["validity"]["valid_from"]
        .as_str()
        .unwrap_or_else(|| panic!("validity.valid_from is a string: {body}"))
        .to_owned();
    let parsed_valid_from = chrono::DateTime::parse_from_rfc3339(&resulting_valid_from)
        .expect("validity.valid_from is rfc3339")
        .with_timezone(&chrono::Utc);
    assert_eq!(
        parsed_valid_from, valid_until,
        "a fresh retroactive expire with omitted valid_from clamps to valid_until: {body}"
    );
    assert!(
        output(&body)["validity"]["valid_until"].is_string(),
        "the validity window is returned: {body}"
    );

    // The audit event records the resulting `valid_from` even though the caller omitted it.
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let events: Vec<Value> = sqlx::query_scalar(
        "SELECT payload FROM event
          WHERE tenant_id = $1 AND type = 'memory.recorded'
            AND payload->>'action' = 'memory.record_expire'
            AND payload->>'memory_id' = $2
          ORDER BY seq",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(record_id.to_string())
    .fetch_all(&mut *tx)
    .await
    .expect("memory.recorded events");
    tx.commit().await.expect("commit");
    assert_eq!(events.len(), 1, "one expiry audit event: {events:?}");
    assert!(
        !events[0]["valid_from"].is_null(),
        "the omitted valid_from is recorded as the resulting value: {events:?}"
    );
    assert_eq!(
        events[0]["valid_from"].as_str(),
        Some(resulting_valid_from.as_str()),
        "the event's valid_from equals the output validity.valid_from: {events:?}"
    );

    // Recall hides the expired row.
    let (status, body) = running
        .invoke(
            "memory.recall",
            TOKEN,
            json!({"card_id": card}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let hot = output(&body)["hot"].as_array().expect("hot rows");
    assert!(
        hot.is_empty(),
        "the expired row must not be recalled: {body}"
    );

    // The read model keeps the row and reports the derived status.
    let (status, body) = running
        .invoke(
            "memory.record_get",
            TOKEN,
            json!({"record_id": record_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["record"]["status"], "expired", "{body}");
    assert_eq!(
        output(&body)["record"]["body"],
        "the time-bound claim",
        "the body is untouched"
    );

    let (status, body) = running
        .invoke(
            "memory.records_list",
            TOKEN,
            json!({"card_id": card, "status": "expired"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = output(&body)["items"].as_array().expect("items");
    assert!(
        items
            .iter()
            .any(|item| item["id"] == record_id.to_string() && item["status"] == "expired"),
        "the expired record is listed as history: {body}"
    );
}

/// MEM-1: `memory.record_expire` with a future `valid_from` records the reason in meta and the
/// audit event, reports `not_yet_valid`, and recall hides the row until it becomes valid.
#[tokio::test]
async fn record_expire_records_the_reason_in_meta_and_event_and_sets_valid_from() {
    let (pg, seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;

    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({
                "card_id": card,
                "body": "a scheduled claim",
                "kind": "fact",
                "meta": {"origin": "test"}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let record_id = Uuid::parse_str(&text(output(&body), "id")).expect("record id");
    assert_eq!(output(&body)["meta"]["origin"], "test", "{body}");

    let now = chrono::Utc::now().timestamp();
    let valid_from =
        chrono::DateTime::<chrono::Utc>::from_timestamp(now + 3600, 0).expect("valid_from");
    let valid_until =
        chrono::DateTime::<chrono::Utc>::from_timestamp(now + 7200, 0).expect("valid_until");
    let (status, body) = running
        .invoke(
            "memory.record_expire",
            TOKEN,
            json!({
                "record_id": record_id,
                "valid_from": valid_from.to_rfc3339(),
                "valid_until": valid_until.to_rfc3339(),
                "reason": "scheduled validity"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let out = output(&body);
    assert_eq!(out["id"], record_id.to_string(), "{body}");
    assert_eq!(out["status"], "not_yet_valid", "{body}");
    let got_from = chrono::DateTime::parse_from_rfc3339(
        out["validity"]["valid_from"]
            .as_str()
            .expect("validity.valid_from is a string"),
    )
    .expect("valid_from is rfc3339")
    .with_timezone(&chrono::Utc);
    assert_eq!(got_from, valid_from, "{body}");
    let got_until = chrono::DateTime::parse_from_rfc3339(
        out["validity"]["valid_until"]
            .as_str()
            .expect("validity.valid_until is a string"),
    )
    .expect("valid_until is rfc3339")
    .with_timezone(&chrono::Utc);
    assert_eq!(got_until, valid_until, "{body}");
    assert_eq!(
        out["meta"]["origin"], "test",
        "existing meta is preserved: {body}"
    );
    assert_eq!(
        out["meta"]["expiry_reason"], "scheduled validity",
        "the reason is recorded in meta: {body}"
    );

    // Hot recall excludes a not-yet-valid row.
    let (status, body) = running
        .invoke(
            "memory.recall",
            TOKEN,
            json!({"card_id": card}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let hot = output(&body)["hot"].as_array().expect("hot rows");
    assert!(
        hot.is_empty(),
        "the not-yet-valid row must not be recalled: {body}"
    );

    // The read model reports the derived status.
    let (status, body) = running
        .invoke(
            "memory.record_get",
            TOKEN,
            json!({"record_id": record_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["record"]["status"], "not_yet_valid", "{body}");

    // The audit event names the action, the record and the reason.
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let events: Vec<Value> = sqlx::query_scalar(
        "SELECT payload FROM event
          WHERE tenant_id = $1 AND type = 'memory.recorded'
            AND payload->>'action' = 'memory.record_expire'
            AND payload->>'memory_id' = $2",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(record_id.to_string())
    .fetch_all(&mut *tx)
    .await
    .expect("memory.recorded events");
    tx.commit().await.expect("commit");
    assert_eq!(events.len(), 1, "one expiry audit event: {events:?}");
    assert_eq!(events[0]["action"], "memory.record_expire", "{events:?}");
    assert_eq!(events[0]["memory_id"], record_id.to_string(), "{events:?}");
    assert_eq!(events[0]["reason"], "scheduled validity", "{events:?}");
    let event_from = chrono::DateTime::parse_from_rfc3339(
        events[0]["valid_from"]
            .as_str()
            .expect("the event's valid_from is a string"),
    )
    .expect("the event's valid_from is rfc3339")
    .with_timezone(&chrono::Utc);
    assert_eq!(
        event_from, valid_from,
        "the event records the resulting valid_from: {events:?}"
    );
}

/// MEM-1: `memory.record_expire` refuses a lesson with the 422 `invalid_input` refusal naming the
/// lesson lifecycle.
#[tokio::test]
async fn record_expire_rejects_a_lesson_with_422_invalid_input() {
    let (pg, seeded, running) = fixture().await;
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let lesson_id: Uuid = sqlx::query_scalar(
        "INSERT INTO lesson (tenant_id, statement, state, source)
         VALUES ($1, 'a lesson about the header', 'proposed', 'propose') RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("lesson");
    tx.commit().await.expect("commit");

    let valid_until = chrono::Utc::now() - chrono::Duration::hours(1);
    let (status, body) = running
        .invoke(
            "memory.record_expire",
            TOKEN,
            json!({
                "record_id": lesson_id,
                "valid_until": valid_until.to_rfc3339(),
                "reason": "not a work-package record"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "invalid_input", "{body}");
    assert_eq!(
        body["detail"],
        format!(
            "memory.record_expire: record {lesson_id} is a lesson; lessons use the lesson \
             lifecycle, not work-package memory lifecycle actions"
        ),
        "{body}"
    );
}

/// A derived digest row cannot be expired through the action: it is refused with 422
/// `invalid_input` and the digest stays active.
#[tokio::test]
async fn record_expire_refuses_a_derived_digest_row() {
    let (pg, seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;
    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "a fact with a derived digest", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let (status, body) = running
        .invoke(
            "memory.digest_rebuild",
            TOKEN,
            json!({"card_id": card, "dry_run": false, "confirm": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let digest_id = Uuid::parse_str(output(&body)["digest_id"].as_str().expect("digest id"))
        .expect("digest uuid");

    let valid_until = chrono::Utc::now() - chrono::Duration::hours(1);
    let (status, body) = running
        .invoke(
            "memory.record_expire",
            TOKEN,
            json!({
                "record_id": digest_id,
                "valid_until": valid_until.to_rfc3339(),
                "reason": "trying to expire the derived digest"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "invalid_input", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("derived digest")),
        "the refusal names the derived digest: {body}"
    );
    let card_uuid = Uuid::parse_str(&card).expect("card uuid");
    let stored = scalar::<Option<String>>(
        &pg,
        seeded.tenant,
        "SELECT valid_until::text FROM work_package_memory
          WHERE tenant_id = $1 AND id = $2",
        digest_id,
    )
    .await;
    assert!(
        stored.is_none(),
        "the refused expire leaves the digest open-ended: {stored:?}"
    );
    assert_eq!(
        digest_row_count(&pg, seeded.tenant, card_uuid).await,
        1,
        "the digest row remains"
    );
}

/// MEM-1: a superseded record is reported as `superseded` with `superseded_by` in the read model,
/// while `records_list` keeps both rows and `record_get` returns the successor.
#[tokio::test]
async fn supersession_status_and_history_in_records_list() {
    let (_pg, _seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;

    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "the first claim", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let original = Uuid::parse_str(&text(output(&body), "id")).expect("original id");

    let (status, body) = running
        .invoke(
            "memory.record_supersede",
            TOKEN,
            json!({
                "record_id": original,
                "body": "the second claim",
                "reason": "new evidence"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let successor = Uuid::parse_str(&text(output(&body), "id")).expect("successor id");

    let (status, body) = running
        .invoke(
            "memory.records_list",
            TOKEN,
            json!({"card_id": card, "taxonomy": "claim"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = output(&body)["items"].as_array().expect("items");
    assert_eq!(items.len(), 2, "history keeps both rows: {body}");
    let original_row = items
        .iter()
        .find(|item| item["id"] == original.to_string())
        .unwrap_or_else(|| panic!("the original is listed: {body}"));
    assert_eq!(original_row["status"], "superseded", "{original_row}");
    assert_eq!(
        original_row["supersession"]["superseded_by"],
        successor.to_string(),
        "{original_row}"
    );
    assert_eq!(original_row["body"], "the first claim", "{original_row}");
    let successor_row = items
        .iter()
        .find(|item| item["id"] == successor.to_string())
        .unwrap_or_else(|| panic!("the successor is listed: {body}"));
    assert_eq!(successor_row["status"], "active", "{successor_row}");

    let (status, body) = running
        .invoke(
            "memory.record_get",
            TOKEN,
            json!({"record_id": original}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["record"]["status"], "superseded", "{body}");
    assert_eq!(
        output(&body)["record"]["supersession"]["superseded_by"],
        successor.to_string(),
        "{body}"
    );
    assert_eq!(
        output(&body)["successor"]["id"],
        successor.to_string(),
        "{body}"
    );
}

/// U4.2 — a supersede hides the original from recall hot rows; `records_list` keeps both rows and
/// names the successor.
#[tokio::test]
async fn record_supersede_hides_original_from_recall_hot() {
    let (_pg, _seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;

    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "original fact", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let original = Uuid::parse_str(&text(output(&body), "id")).expect("original id");

    let (status, body) = running
        .invoke(
            "memory.record_supersede",
            TOKEN,
            json!({
                "record_id": original,
                "body": "corrected",
                "reason": "new evidence"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let successor = Uuid::parse_str(&text(output(&body), "id")).expect("successor id");

    let (status, body) = running
        .invoke(
            "memory.recall",
            TOKEN,
            json!({"card_id": card}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let hot_ids: Vec<String> = output(&body)["hot"]
        .as_array()
        .expect("hot rows")
        .iter()
        .map(|row| row["id"].as_str().expect("hot row id").to_owned())
        .collect();
    assert_eq!(
        hot_ids,
        vec![successor.to_string()],
        "recall hot carries only the successor: {body}"
    );

    let (status, body) = running
        .invoke(
            "memory.records_list",
            TOKEN,
            json!({"card_id": card}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = output(&body)["items"].as_array().expect("items");
    assert_eq!(items.len(), 2, "history keeps both rows: {body}");
    let original_row = items
        .iter()
        .find(|item| item["id"] == original.to_string())
        .unwrap_or_else(|| panic!("the original is listed: {body}"));
    assert_eq!(original_row["status"], "superseded", "{original_row}");
    assert_eq!(
        original_row["supersession"]["superseded_by"],
        successor.to_string(),
        "{original_row}"
    );
}

/// MEM-6: cold recall validates a hit against the current digest row and the live active rows;
/// a hit from an older `source_run` (or after the live memory changed) is dropped with a
/// `digest_stale` diagnostic rather than served.
// @verify=memdef.7
#[tokio::test]
async fn recall_drops_stale_cold_hits_with_a_digest_stale_diagnostic() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;

    let (status, body) = running
        .invoke(
            "secrets.create",
            TOKEN,
            json!({"name": "strata_rag.token", "value": "test-token-not-a-credential"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "the live fact", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    let card_uuid = Uuid::parse_str(&card).expect("card uuid");
    let store_id = Uuid::from_u128(0x0195_f48b_d000_7000_8000_0000_0000_00aa);
    let source_id = conveyor_domain::memory::digest_source_id(card_uuid);
    {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let rows = conveyor_store::memory::active_for_consolidation_tx(
            &mut tx,
            seeded.tenant,
            card_uuid,
            chrono::Utc::now(),
        )
        .await
        .expect("active rows");
        let built = conveyor_domain::memory::digest(card_uuid, &rows).expect("digest");
        conveyor_store::memory::write_digest_with_provenance_tx(
            &mut tx,
            seeded.tenant,
            card_uuid,
            &built,
            Some(&source_id),
            Some("current-run"),
        )
        .await
        .expect("write digest");
        conveyor_store::memory::set_tenant_memory_store_tx(&mut tx, seeded.tenant, store_id)
            .await
            .expect("cache store id");
        tx.commit().await.expect("commit");
    }

    let results = json!([
        {
            "id": "hit-current",
            "text": "the live fact",
            "source_id": source_id,
            "source_run": "current-run"
        },
        {
            "id": "hit-old-run",
            "text": "an older digest",
            "source_id": source_id,
            "source_run": "older-run"
        },
        {
            "id": "hit-wrong-source",
            "text": "another card's digest",
            "source_id": "conveyor:work:00000000-0000-0000-0000-000000000000",
            "source_run": "current-run"
        },
        {
            "id": "hit-nested",
            "text": "the live fact from metadata",
            "metadata": {
                "source_id": source_id,
                "source_run": "current-run"
            }
        }
    ]);
    let strata = recall_query_stub(results).await;
    support::set_env("CONVEYOR_EXTERNAL_STRATA_RAG_URL", &strata);

    let (status, body) = running
        .invoke(
            "memory.recall",
            TOKEN,
            json!({"card_id": card, "query": "the live fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let cold = output(&body)["cold"].as_array().expect("cold hits");
    let cold_ids: Vec<&str> = cold.iter().filter_map(|hit| hit["id"].as_str()).collect();
    assert_eq!(
        cold_ids,
        vec!["hit-current", "hit-nested"],
        "the current-run hit and the nested-metadata hit survive; wrong source_id and old \
         source_run are dropped: {body}"
    );
    let warnings = output(&body)["warnings"].as_array().expect("warnings");
    assert!(
        warnings.iter().any(|warning| warning
            .as_str()
            .is_some_and(|text| text.contains("digest_stale"))),
        "the stale hit is reported with digest_stale: {body}"
    );

    // A new live row changes the active digest hash: even the current-run hit is now stale.
    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "a fact learned later", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let (status, body) = running
        .invoke(
            "memory.recall",
            TOKEN,
            json!({"card_id": card, "query": "the live fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let cold = output(&body)["cold"].as_array().expect("cold hits");
    assert!(
        cold.is_empty(),
        "the digest no longer matches live memory: {body}"
    );
    let warnings = output(&body)["warnings"].as_array().expect("warnings");
    assert!(
        warnings.iter().any(|warning| warning
            .as_str()
            .is_some_and(|text| text.contains("digest_stale"))),
        "the dropped hit is reported with digest_stale: {body}"
    );
}

/// Cold recall validates the digest with `rows_content_hash` of the live active rows: a digest
/// row whose metadata carries the card's `source_id`, a `source_run` and that content hash (with
/// no other digest metadata) serves both top-level and nested-metadata hits.
#[tokio::test]
async fn recall_serves_hits_against_a_digest_whose_content_hash_matches_the_active_rows() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;

    let (status, body) = running
        .invoke(
            "secrets.create",
            TOKEN,
            json!({"name": "strata_rag.token", "value": "test-token-not-a-credential"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "the live fact", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    let card_uuid = Uuid::parse_str(&card).expect("card uuid");
    let project_id = card_project(&pg, seeded.tenant, &card).await;
    let store_id = Uuid::from_u128(0x0195_f48b_d000_7000_8000_0000_0000_00aa);
    let source_id = conveyor_domain::memory::digest_source_id(card_uuid);
    {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let rows = conveyor_store::memory::active_for_consolidation_tx(
            &mut tx,
            seeded.tenant,
            card_uuid,
            chrono::Utc::now(),
        )
        .await
        .expect("active rows");
        let current_hash = conveyor_domain::memory::rows_content_hash(&rows);
        sqlx::query(
            "INSERT INTO work_package_memory
                 (tenant_id, project_id, card_id, kind, source, body, consolidated_at, meta)
             VALUES ($1, $2, $3, 'digest', 'system', 'a digest body', now(), $4)",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(Uuid::parse_str(&project_id).expect("project uuid"))
        .bind(card_uuid)
        .bind(json!({
            "source_id": source_id,
            "source_run": "manual-run",
            "content_hash": current_hash,
        }))
        .execute(&mut *tx)
        .await
        .expect("insert digest meta");
        conveyor_store::memory::set_tenant_memory_store_tx(&mut tx, seeded.tenant, store_id)
            .await
            .expect("cache store id");
        tx.commit().await.expect("commit");
    }

    let results = json!([
        {
            "id": "hit-top",
            "text": "the live fact",
            "source_id": source_id,
            "source_run": "manual-run"
        },
        {
            "id": "hit-nested",
            "text": "the live fact",
            "metadata": {"source_id": source_id, "source_run": "manual-run"}
        }
    ]);
    let strata = recall_query_stub(results).await;
    support::set_env("CONVEYOR_EXTERNAL_STRATA_RAG_URL", &strata);

    let (status, body) = running
        .invoke(
            "memory.recall",
            TOKEN,
            json!({"card_id": card, "query": "the live fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let cold = output(&body)["cold"].as_array().expect("cold hits");
    let cold_ids: Vec<&str> = cold.iter().filter_map(|hit| hit["id"].as_str()).collect();
    assert_eq!(
        cold_ids,
        vec!["hit-top", "hit-nested"],
        "a digest whose content_hash is rows_content_hash(active rows) serves the cold hits: {body}"
    );
    let warnings = output(&body)["warnings"].as_array().expect("warnings");
    assert!(
        warnings.iter().all(|warning| !warning
            .as_str()
            .is_some_and(|text| text.contains("digest_stale"))),
        "no digest_stale warning for a matching digest: {body}"
    );
}

/// MEM-6: a recall with a query on a card with no current digest reports `digest_stale` even
/// when strata returned no hits: no digest exists to serve a cold hit from.
#[tokio::test]
async fn recall_with_no_current_digest_reports_digest_stale() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;

    let (status, body) = running
        .invoke(
            "secrets.create",
            TOKEN,
            json!({"name": "strata_rag.token", "value": "test-token-not-a-credential"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "the live fact", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    let store_id = Uuid::from_u128(0x0195_f48b_d000_7000_8000_0000_0000_00aa);
    {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        conveyor_store::memory::set_tenant_memory_store_tx(&mut tx, seeded.tenant, store_id)
            .await
            .expect("cache store id");
        tx.commit().await.expect("commit");
    }

    let strata = recall_query_stub(json!([])).await;
    support::set_env("CONVEYOR_EXTERNAL_STRATA_RAG_URL", &strata);

    let (status, body) = running
        .invoke(
            "memory.recall",
            TOKEN,
            json!({"card_id": card, "query": "the live fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let cold = output(&body)["cold"].as_array().expect("cold hits");
    assert!(cold.is_empty(), "no digest means no cold hits: {body}");
    assert_eq!(output(&body)["degraded"], false, "{body}");
    let warnings = output(&body)["warnings"].as_array().expect("warnings");
    assert!(
        warnings.iter().any(|warning| warning
            .as_str()
            .is_some_and(|text| text.contains("digest_stale"))),
        "the missing digest is reported with digest_stale: {body}"
    );
}

/// MEM-6 control: a card with a current, ingested, hash-matching digest and an empty strata
/// result emits no `digest_stale` warning.
#[tokio::test]
async fn recall_with_a_current_digest_and_no_hits_has_no_digest_stale_warning() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;

    let (status, body) = running
        .invoke(
            "secrets.create",
            TOKEN,
            json!({"name": "strata_rag.token", "value": "test-token-not-a-credential"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "the live fact", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    let card_uuid = Uuid::parse_str(&card).expect("card uuid");
    let store_id = Uuid::from_u128(0x0195_f48b_d000_7000_8000_0000_0000_00aa);
    let source_id = conveyor_domain::memory::digest_source_id(card_uuid);
    {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let rows = conveyor_store::memory::active_for_consolidation_tx(
            &mut tx,
            seeded.tenant,
            card_uuid,
            chrono::Utc::now(),
        )
        .await
        .expect("active rows");
        let built = conveyor_domain::memory::digest(card_uuid, &rows).expect("digest");
        conveyor_store::memory::write_digest_with_provenance_tx(
            &mut tx,
            seeded.tenant,
            card_uuid,
            &built,
            Some(&source_id),
            Some("current-run"),
        )
        .await
        .expect("write digest");
        conveyor_store::memory::set_tenant_memory_store_tx(&mut tx, seeded.tenant, store_id)
            .await
            .expect("cache store id");
        tx.commit().await.expect("commit");
    }

    let strata = recall_query_stub(json!([])).await;
    support::set_env("CONVEYOR_EXTERNAL_STRATA_RAG_URL", &strata);

    let (status, body) = running
        .invoke(
            "memory.recall",
            TOKEN,
            json!({"card_id": card, "query": "the live fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let cold = output(&body)["cold"].as_array().expect("cold hits");
    assert!(cold.is_empty(), "the empty stub serves no hits: {body}");
    assert_eq!(output(&body)["degraded"], false, "{body}");
    let warnings = output(&body)["warnings"].as_array().expect("warnings");
    assert!(
        warnings.iter().all(|warning| !warning
            .as_str()
            .is_some_and(|text| text.contains("digest_stale"))),
        "a current digest with no hits has no digest_stale warning: {body}"
    );
}

/// MEM-6: a digest that matches the live active rows by content hash but has not been ingested
/// yet (no recorded `source_run`) reports a distinct `digest_stale` warning saying it has not
/// been ingested, not the no-current-digest warning.
#[tokio::test]
async fn recall_with_an_un_ingested_digest_reports_a_distinct_digest_stale_warning() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;

    let (status, body) = running
        .invoke(
            "secrets.create",
            TOKEN,
            json!({"name": "strata_rag.token", "value": "test-token-not-a-credential"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "the live fact", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    let card_uuid = Uuid::parse_str(&card).expect("card uuid");
    let store_id = Uuid::from_u128(0x0195_f48b_d000_7000_8000_0000_0000_00aa);
    let source_id = conveyor_domain::memory::digest_source_id(card_uuid);
    {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let rows = conveyor_store::memory::active_for_consolidation_tx(
            &mut tx,
            seeded.tenant,
            card_uuid,
            chrono::Utc::now(),
        )
        .await
        .expect("active rows");
        let built = conveyor_domain::memory::digest(card_uuid, &rows).expect("digest");
        conveyor_store::memory::write_digest_with_provenance_tx(
            &mut tx,
            seeded.tenant,
            card_uuid,
            &built,
            Some(&source_id),
            None,
        )
        .await
        .expect("write a locally rebuilt digest");
        conveyor_store::memory::set_tenant_memory_store_tx(&mut tx, seeded.tenant, store_id)
            .await
            .expect("cache store id");
        tx.commit().await.expect("commit");
    }

    let strata = recall_query_stub(json!([])).await;
    support::set_env("CONVEYOR_EXTERNAL_STRATA_RAG_URL", &strata);

    let (status, body) = running
        .invoke(
            "memory.recall",
            TOKEN,
            json!({"card_id": card, "query": "the live fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let cold = output(&body)["cold"].as_array().expect("cold hits");
    assert!(
        cold.is_empty(),
        "an un-ingested digest serves no cold hits: {body}"
    );
    assert_eq!(output(&body)["degraded"], false, "{body}");
    let warnings = output(&body)["warnings"].as_array().expect("warnings");
    assert!(
        warnings
            .iter()
            .any(|warning| warning.as_str().is_some_and(|text| {
                text.contains("digest_stale") && text.contains("has not been ingested yet")
            })),
        "the un-ingested digest is reported with its own digest_stale warning: {body}"
    );
    assert!(
        warnings.iter().all(|warning| !warning
            .as_str()
            .is_some_and(|text| text.contains("no current digest matching"))),
        "the no-current-digest warning is not used for an un-ingested digest: {body}"
    );
}

/// MEM-6: stale hits dropped against an un-ingested digest report both the dropped-hits warning
/// and the distinct not-ingested `digest_stale` warning, and no cold hit is served.
#[tokio::test]
async fn recall_dropping_stale_hits_on_an_un_ingested_digest_still_reports_it_was_not_ingested() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;

    let (status, body) = running
        .invoke(
            "secrets.create",
            TOKEN,
            json!({"name": "strata_rag.token", "value": "test-token-not-a-credential"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "the live fact", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    let card_uuid = Uuid::parse_str(&card).expect("card uuid");
    let store_id = Uuid::from_u128(0x0195_f48b_d000_7000_8000_0000_0000_00aa);
    let source_id = conveyor_domain::memory::digest_source_id(card_uuid);
    {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let rows = conveyor_store::memory::active_for_consolidation_tx(
            &mut tx,
            seeded.tenant,
            card_uuid,
            chrono::Utc::now(),
        )
        .await
        .expect("active rows");
        let built = conveyor_domain::memory::digest(card_uuid, &rows).expect("digest");
        conveyor_store::memory::write_digest_with_provenance_tx(
            &mut tx,
            seeded.tenant,
            card_uuid,
            &built,
            Some(&source_id),
            None,
        )
        .await
        .expect("write a locally rebuilt digest");
        conveyor_store::memory::set_tenant_memory_store_tx(&mut tx, seeded.tenant, store_id)
            .await
            .expect("cache store id");
        tx.commit().await.expect("commit");
    }

    let results = json!([{
        "id": "hit-stale",
        "text": "the live fact",
        "source_id": source_id,
        "source_run": "older-run"
    }]);
    let strata = recall_query_stub(results).await;
    support::set_env("CONVEYOR_EXTERNAL_STRATA_RAG_URL", &strata);

    let (status, body) = running
        .invoke(
            "memory.recall",
            TOKEN,
            json!({"card_id": card, "query": "the live fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let cold = output(&body)["cold"].as_array().expect("cold hits");
    assert!(
        cold.is_empty(),
        "an un-ingested digest serves no cold hits: {body}"
    );
    assert_eq!(output(&body)["degraded"], false, "{body}");
    let warnings = output(&body)["warnings"].as_array().expect("warnings");
    assert!(
        warnings.iter().any(|warning| warning
            .as_str()
            .is_some_and(|text| text.contains("dropped"))),
        "the dropped stale hit is reported: {body}"
    );
    assert!(
        warnings.iter().any(|warning| warning
            .as_str()
            .is_some_and(|text| text.contains("has not been ingested yet"))),
        "the un-ingested digest warning is still emitted when hits are dropped: {body}"
    );
}

/// MEM-6: a digest whose `source_id` is not the card's canonical source is not treated as an
/// un-ingested current digest.
#[tokio::test]
async fn recall_with_a_digest_of_another_source_id_does_not_report_not_ingested() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;

    let (status, body) = running
        .invoke(
            "secrets.create",
            TOKEN,
            json!({"name": "strata_rag.token", "value": "test-token-not-a-credential"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "the live fact", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    let card_uuid = Uuid::parse_str(&card).expect("card uuid");
    let store_id = Uuid::from_u128(0x0195_f48b_d000_7000_8000_0000_0000_00aa);
    let wrong_source_id = conveyor_domain::memory::digest_source_id(Uuid::from_u128(
        0x0195_f48b_d000_7000_8000_0000_0000_00bb,
    ));
    {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let rows = conveyor_store::memory::active_for_consolidation_tx(
            &mut tx,
            seeded.tenant,
            card_uuid,
            chrono::Utc::now(),
        )
        .await
        .expect("active rows");
        let built = conveyor_domain::memory::digest(card_uuid, &rows).expect("digest");
        conveyor_store::memory::write_digest_with_provenance_tx(
            &mut tx,
            seeded.tenant,
            card_uuid,
            &built,
            Some(&wrong_source_id),
            None,
        )
        .await
        .expect("write a digest with the wrong source_id");
        conveyor_store::memory::set_tenant_memory_store_tx(&mut tx, seeded.tenant, store_id)
            .await
            .expect("cache store id");
        tx.commit().await.expect("commit");
    }

    let strata = recall_query_stub(json!([])).await;
    support::set_env("CONVEYOR_EXTERNAL_STRATA_RAG_URL", &strata);

    let (status, body) = running
        .invoke(
            "memory.recall",
            TOKEN,
            json!({"card_id": card, "query": "the live fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let cold = output(&body)["cold"].as_array().expect("cold hits");
    assert!(
        cold.is_empty(),
        "a wrong-source digest serves no cold hits: {body}"
    );
    let warnings = output(&body)["warnings"].as_array().expect("warnings");
    assert!(
        warnings.iter().any(|warning| warning
            .as_str()
            .is_some_and(|text| text.contains("no current digest matching"))),
        "a wrong-source digest is reported as no current digest: {body}"
    );
    assert!(
        warnings.iter().all(|warning| !warning
            .as_str()
            .is_some_and(|text| text.contains("has not been ingested yet"))),
        "a wrong-source digest is not labelled not-ingested: {body}"
    );
}

/// MEM-6: a cold query when the tenant has no `strata_rag.token` secret degrades to the hot
/// rows with a warning instead of failing.
#[tokio::test]
async fn recall_without_a_strata_token_degrades_to_hot_rows_with_a_warning() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;
    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "the hot fact", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let fact_id = text(output(&body), "id");

    // A tenant destination URL without the tenant's own sealed token is refused under the
    // token-scope rule; recall degrades to the hot rows and names the missing credential.
    let strata = recall_query_stub(json!([])).await;
    support::register_service_endpoint(&pg, seeded.tenant, "strata_rag", &strata, None).await;

    let (status, body) = running
        .invoke(
            "memory.recall",
            TOKEN,
            json!({"card_id": card, "query": "the hot fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let out = output(&body);
    let hot = out["hot"].as_array().expect("hot rows");
    assert!(
        hot.iter()
            .any(|row| row["id"].as_str() == Some(fact_id.as_str())),
        "the hot row is still returned: {body}"
    );
    let cold = out["cold"].as_array().expect("cold hits");
    assert!(cold.is_empty(), "no cold hits without a token: {body}");
    assert_eq!(out["degraded"], true, "{body}");
    let warnings = out["warnings"].as_array().expect("warnings");
    assert!(
        warnings.iter().any(|warning| warning
            .as_str()
            .is_some_and(|text| text.contains("strata_rag.token"))),
        "the warning names the missing strata token: {body}"
    );
    assert!(
        warnings.iter().all(|warning| !warning
            .as_str()
            .is_some_and(|text| text.contains("digest_stale"))),
        "degraded recall adds no digest_stale warning: {body}"
    );
}

/// MEM-6: with a token and URL but no cached `tenant_memory_store` and no parentless leaf on
/// the upstream, a cold query degrades to the hot rows with a warning.
#[tokio::test]
async fn recall_with_no_memory_store_degrades_to_hot_rows_with_a_warning() {
    let _guard = STUBS.lock().await;
    let (_pg, _seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;
    let (status, body) = running
        .invoke(
            "secrets.create",
            TOKEN,
            json!({"name": "strata_rag.token", "value": "test-token-not-a-credential"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "the hot fact", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let fact_id = text(output(&body), "id");

    let strata = empty_stores_stub().await;
    support::set_env("CONVEYOR_EXTERNAL_STRATA_RAG_URL", &strata);
    let (status, body) = running
        .invoke(
            "memory.recall",
            TOKEN,
            json!({"card_id": card, "query": "the hot fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let out = output(&body);
    let hot = out["hot"].as_array().expect("hot rows");
    assert!(
        hot.iter()
            .any(|row| row["id"].as_str() == Some(fact_id.as_str())),
        "the hot row is still returned: {body}"
    );
    let cold = out["cold"].as_array().expect("cold hits");
    assert!(cold.is_empty(), "no store means no cold hits: {body}");
    assert_eq!(out["degraded"], true, "{body}");
    let warnings = out["warnings"].as_array().expect("warnings");
    assert!(
        warnings.iter().any(|warning| warning
            .as_str()
            .is_some_and(|text| text.contains("no memory store"))),
        "the warning names the missing memory store: {body}"
    );
}

/// A strata stub whose `/api/stores` reports no existing store.
async fn empty_stores_stub() -> String {
    let app =
        axum::Router::new().route("/api/stores", get(|| async { Json(json!({"stores": []})) }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind empty-stores stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    base
}

async fn recall_query_stub(results: Value) -> String {
    let app = axum::Router::new().route(
        "/api/query",
        axum::routing::post(move || {
            let results = results.clone();
            async move { Json(json!({"results": results})) }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind recall stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    base
}

/// A recall stub that counts every `/api/query` request it receives.
async fn recall_counting_stub(counter: Arc<AtomicUsize>) -> String {
    let app = axum::Router::new().route(
        "/api/query",
        axum::routing::post(move || {
            let counter = counter.clone();
            async move {
                counter.fetch_add(1, Ordering::SeqCst);
                Json(json!({"results": []}))
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind counting recall stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    base
}

/// A recall stub that records every requested `top_k` and answers the request at index `n` with
/// the `n`-th scripted result list (empty once the script is exhausted).
async fn recall_scripted_stub(top_ks: Arc<Mutex<Vec<i64>>>, responses: Vec<Value>) -> String {
    let app = axum::Router::new().route(
        "/api/query",
        axum::routing::post(move |axum::Json(body): axum::Json<Value>| {
            let top_ks = top_ks.clone();
            let responses = responses.clone();
            async move {
                let top_k = body
                    .get("top_k")
                    .and_then(Value::as_i64)
                    .expect("the query body carries an integer top_k");
                let index = {
                    let mut recorded = top_ks.lock().expect("top_ks");
                    recorded.push(top_k);
                    recorded.len() - 1
                };
                let results = responses.get(index).cloned().unwrap_or_else(|| json!([]));
                Json(json!({"results": results}))
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind scripted recall stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    base
}

/// Seed a `memory.recall` cold fixture: the tenant's strata token secret, one live active fact,
/// a digest matching that active row with `source_run = "current-run"`, and the cached tenant
/// memory store. Returns the card's canonical digest `source_id`.
async fn seed_recall_digest(
    pg: &support::Pg,
    tenant: TenantId,
    running: &support::Running,
    card: &str,
) -> String {
    let (status, body) = running
        .invoke(
            "secrets.create",
            TOKEN,
            json!({"name": "strata_rag.token", "value": "test-token-not-a-credential"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "the live fact", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    let card_uuid = Uuid::parse_str(card).expect("card uuid");
    let store_id = Uuid::from_u128(0x0195_f48b_d000_7000_8000_0000_0000_00aa);
    let source_id = conveyor_domain::memory::digest_source_id(card_uuid);
    {
        let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
        let rows = conveyor_store::memory::active_for_consolidation_tx(
            &mut tx,
            tenant,
            card_uuid,
            chrono::Utc::now(),
        )
        .await
        .expect("active rows");
        let built = conveyor_domain::memory::digest(card_uuid, &rows).expect("digest");
        conveyor_store::memory::write_digest_with_provenance_tx(
            &mut tx,
            tenant,
            card_uuid,
            &built,
            Some(&source_id),
            Some("current-run"),
        )
        .await
        .expect("write digest");
        conveyor_store::memory::set_tenant_memory_store_tx(&mut tx, tenant, store_id)
            .await
            .expect("cache store id");
        tx.commit().await.expect("commit");
    }
    source_id
}

/// `memory.recall` over-fetches when older-run digest hits fill the requested `top_k` and would
/// otherwise hide current-run hits: the retry doubles `top_k`, returns the current hits, drops
/// the stale ones, and reports only the stale hits dropped from the final examined page.
#[tokio::test]
async fn recall_retries_with_a_larger_top_k_when_stale_hits_fill_the_first_page() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;
    let source_id = seed_recall_digest(&pg, seeded.tenant, &running, &card).await;

    let top_ks = Arc::new(Mutex::new(Vec::new()));
    let strata = recall_scripted_stub(
        top_ks.clone(),
        vec![
            json!([
                {
                    "id": "stale-1",
                    "text": "old digest",
                    "source_id": source_id,
                    "source_run": "older-run"
                },
                {
                    "id": "stale-2",
                    "text": "old digest",
                    "source_id": source_id,
                    "source_run": "older-run"
                }
            ]),
            json!([
                {
                    "id": "stale-3",
                    "text": "old digest",
                    "source_id": source_id,
                    "source_run": "older-run"
                },
                {
                    "id": "current-1",
                    "text": "the live fact",
                    "source_id": source_id,
                    "source_run": "current-run"
                },
                {
                    "id": "current-2",
                    "text": "the live fact",
                    "source_id": source_id,
                    "source_run": "current-run"
                },
                {
                    "id": "stale-4",
                    "text": "old digest",
                    "source_id": source_id,
                    "source_run": "older-run"
                }
            ]),
        ],
    )
    .await;
    support::set_env("CONVEYOR_EXTERNAL_STRATA_RAG_URL", &strata);

    let (status, body) = running
        .invoke(
            "memory.recall",
            TOKEN,
            json!({"card_id": card, "query": "the live fact", "limit": 2}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let cold = output(&body)["cold"].as_array().expect("cold hits");
    let cold_ids: Vec<&str> = cold.iter().filter_map(|hit| hit["id"].as_str()).collect();
    assert_eq!(
        cold_ids,
        vec!["current-1", "current-2"],
        "the retry reaches the current hits hidden behind the stale first page: {body}"
    );
    let warnings = output(&body)["warnings"].as_array().expect("warnings");
    assert!(
        warnings.iter().any(|warning| warning
            .as_str()
            .is_some_and(|text| text.contains("dropped 2 stale cold hit(s)"))),
        "the two stale hits of the final page are reported: {body}"
    );
    let recorded = top_ks.lock().expect("top_ks").clone();
    assert_eq!(
        recorded,
        vec![2, 4],
        "one retry at double top_k is issued: {body}"
    );
}

/// When strata returns fewer hits than the requested `top_k`, the upstream is exhausted: recall
/// does not retry even when the page holds fewer current hits than `limit`.
#[tokio::test]
async fn recall_does_not_retry_a_short_upstream_page() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;
    let source_id = seed_recall_digest(&pg, seeded.tenant, &running, &card).await;

    let top_ks = Arc::new(Mutex::new(Vec::new()));
    let strata = recall_scripted_stub(
        top_ks.clone(),
        vec![json!([{
            "id": "current-only",
            "text": "the live fact",
            "source_id": source_id,
            "source_run": "current-run"
        }])],
    )
    .await;
    support::set_env("CONVEYOR_EXTERNAL_STRATA_RAG_URL", &strata);

    let (status, body) = running
        .invoke(
            "memory.recall",
            TOKEN,
            json!({"card_id": card, "query": "the live fact", "limit": 2}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let cold = output(&body)["cold"].as_array().expect("cold hits");
    let cold_ids: Vec<&str> = cold.iter().filter_map(|hit| hit["id"].as_str()).collect();
    assert_eq!(cold_ids, vec!["current-only"], "{body}");
    let warnings = output(&body)["warnings"].as_array().expect("warnings");
    assert!(
        warnings.is_empty(),
        "a short page of current hits adds no warning: {body}"
    );
    let recorded = top_ks.lock().expect("top_ks").clone();
    assert_eq!(
        recorded,
        vec![2],
        "a result shorter than top_k ends the search without a retry: {body}"
    );
}

/// Cold hits are truncated to the caller's `limit` even when strata returns more current hits
/// than requested, and no surplus triggers a retry.
#[tokio::test]
async fn recall_truncates_cold_hits_to_limit() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;
    let source_id = seed_recall_digest(&pg, seeded.tenant, &running, &card).await;

    let top_ks = Arc::new(Mutex::new(Vec::new()));
    let strata = recall_scripted_stub(
        top_ks.clone(),
        vec![json!([
            {
                "id": "current-1",
                "text": "the live fact",
                "source_id": source_id,
                "source_run": "current-run"
            },
            {
                "id": "current-2",
                "text": "the live fact",
                "source_id": source_id,
                "source_run": "current-run"
            }
        ])],
    )
    .await;
    support::set_env("CONVEYOR_EXTERNAL_STRATA_RAG_URL", &strata);

    let (status, body) = running
        .invoke(
            "memory.recall",
            TOKEN,
            json!({"card_id": card, "query": "the live fact", "limit": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let cold = output(&body)["cold"].as_array().expect("cold hits");
    let cold_ids: Vec<&str> = cold.iter().filter_map(|hit| hit["id"].as_str()).collect();
    assert_eq!(
        cold_ids,
        vec!["current-1"],
        "cold is truncated to the caller's limit: {body}"
    );
    let recorded = top_ks.lock().expect("top_ks").clone();
    assert_eq!(
        recorded,
        vec![1],
        "enough current hits end the search without a retry: {body}"
    );
}

/// MEM-6: exclude, supersede and expire each enqueue a digest rebuild keyed by card + trigger,
/// with the consolidation identity in the payload and retries enabled.
#[tokio::test]
async fn memory_record_lifecycle_enqueues_a_digest_rebuild_per_trigger() {
    let (pg, seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;

    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "the original fact", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let original = Uuid::parse_str(&text(output(&body), "id")).expect("original id");
    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "the excluded fact", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let excluded = Uuid::parse_str(&text(output(&body), "id")).expect("excluded id");

    let (status, body) = running
        .invoke(
            "memory.record_supersede",
            TOKEN,
            json!({"record_id": original, "body": "the corrected fact", "reason": "new evidence"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let successor = Uuid::parse_str(&text(output(&body), "id")).expect("successor id");

    let (status, body) = running
        .invoke(
            "memory.record_exclude",
            TOKEN,
            json!({"record_id": excluded, "reason": "no longer true"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    let (status, body) = running
        .invoke(
            "memory.record_expire",
            TOKEN,
            json!({
                "record_id": successor,
                "valid_until": (chrono::Utc::now() - chrono::Duration::hours(1)).to_rfc3339(),
                "reason": "expired by a newer decision"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let jobs: Vec<(String, Value, i32)> = sqlx::query_as(
        "SELECT dedupe_key, payload, max_attempts FROM job
          WHERE tenant_id = $1 AND kind = 'memory.consolidate'
          ORDER BY created_at, id",
    )
    .bind(seeded.tenant.as_uuid())
    .fetch_all(&mut *tx)
    .await
    .expect("rebuild jobs");
    tx.commit().await.expect("commit");
    assert_eq!(
        jobs.len(),
        3,
        "supersede, exclude and expire each enqueue a rebuild: {jobs:?}"
    );
    let prefix = format!("memory.consolidate:{card}:");
    let mut keys = std::collections::BTreeSet::new();
    for (key, payload, max_attempts) in &jobs {
        assert!(
            key.starts_with(&prefix),
            "{key} does not start with {prefix}"
        );
        assert!(keys.insert(key.clone()), "duplicate dedupe key {key}");
        assert_eq!(*max_attempts, 5);
        assert_eq!(payload["card_id"], json!(card));
        let consolidation = Uuid::parse_str(
            payload["consolidation_id"]
                .as_str()
                .expect("consolidation_id"),
        )
        .expect("uuid");
        let expected = conveyor_domain::memory::digest_source_run(consolidation);
        assert_eq!(payload["source_run"].as_str(), Some(expected.as_str()));
    }
}

/// MEM-11: `memory.digest_rebuild` is a dry run by default, requires confirm to write, writes
/// one digest row atomically, and a second write is a content-hash no-op.
// @verify=memdef.12
#[tokio::test]
async fn digest_rebuild_dry_run_then_confirmed_write_and_no_op() {
    let (pg, seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;
    for body in ["first fact", "second fact"] {
        let (status, response) = running
            .invoke(
                "memory.remember",
                TOKEN,
                json!({"card_id": card, "body": body, "kind": "fact"}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "{response}");
    }

    // Default is a dry run: a full summary, no write.
    let (status, body) = running
        .invoke(
            "memory.digest_rebuild",
            TOKEN,
            json!({"card_id": card}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let summary = output(&body);
    assert_eq!(summary["dry_run"], true, "{summary}");
    assert_eq!(summary["changed"], true, "{summary}");
    assert_eq!(summary["written"], false, "{summary}");
    assert_eq!(summary["rows_offered"], 2, "{summary}");
    assert_eq!(summary["rows_kept"], 2, "{summary}");
    assert_eq!(summary["truncated"], false, "{summary}");
    assert_eq!(
        summary["content_hash"].as_str().map(str::len),
        Some(64),
        "{summary}"
    );
    assert!(summary["digest_id"].is_null(), "{summary}");

    // Writing without the explicit confirm is refused and writes nothing.
    for input in [
        json!({"card_id": card, "dry_run": false}),
        json!({"card_id": card, "dry_run": false, "confirm": false}),
    ] {
        let (status, body) = running
            .invoke("memory.digest_rebuild", TOKEN, input, None, None, None)
            .await;
        assert_eq!(status, 422, "{body}");
    }
    let card_uuid = Uuid::parse_str(&card).expect("card uuid");
    assert_eq!(digest_row_count(&pg, seeded.tenant, card_uuid).await, 0);

    let (status, body) = running
        .invoke(
            "memory.digest_rebuild",
            TOKEN,
            json!({"card_id": card, "dry_run": false, "confirm": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let written = output(&body);
    assert_eq!(written["dry_run"], false, "{written}");
    assert_eq!(written["changed"], true, "{written}");
    assert_eq!(written["written"], true, "{written}");
    let first_digest = Uuid::parse_str(
        written["digest_id"]
            .as_str()
            .expect("a written digest has an id"),
    )
    .expect("uuid");
    assert_eq!(digest_row_count(&pg, seeded.tenant, card_uuid).await, 1);

    // Same active rows: content hash unchanged, so a second write is a no-op.
    let (status, body) = running
        .invoke(
            "memory.digest_rebuild",
            TOKEN,
            json!({"card_id": card, "dry_run": false, "confirm": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let again = output(&body);
    assert_eq!(again["changed"], false, "{again}");
    assert_eq!(again["written"], false, "{again}");
    assert_eq!(again["digest_id"], json!(first_digest));
    assert_eq!(
        digest_row_count(&pg, seeded.tenant, card_uuid).await,
        1,
        "the unchanged rebuild wrote no second digest row"
    );
}

/// A locally rebuilt (un-ingested) digest is recoverable: a second confirmed rebuild reports
/// `changed: false`/`written: false` but re-enqueues consolidation for that digest; once the
/// digest records an ingested `source_run`, a third rebuild is a no-op and enqueues nothing.
#[tokio::test]
async fn digest_rebuild_retry_enqueues_consolidation_until_the_digest_is_ingested() {
    async fn job_rows(pg: &support::Pg, tenant: TenantId, key: &str) -> Vec<(String, Value)> {
        let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
        let rows: Vec<(String, Value)> = sqlx::query_as(
            "SELECT status, payload FROM job
              WHERE tenant_id = $1 AND kind = 'memory.consolidate' AND dedupe_key = $2
              ORDER BY created_at, id",
        )
        .bind(tenant.as_uuid())
        .bind(key)
        .fetch_all(&mut *tx)
        .await
        .expect("job rows");
        tx.commit().await.expect("commit");
        rows
    }

    let (pg, seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;
    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "a durable fact", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let card_uuid = Uuid::parse_str(&card).expect("card uuid");

    // First confirmed rebuild writes the digest locally (no source_run) and enqueues consolidation.
    let (status, body) = running
        .invoke(
            "memory.digest_rebuild",
            TOKEN,
            json!({"card_id": card, "dry_run": false, "confirm": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let first = output(&body);
    assert_eq!(first["changed"], true, "{first}");
    assert_eq!(first["written"], true, "{first}");
    let digest_id = first["digest_id"].as_str().expect("digest id").to_owned();
    assert_eq!(digest_row_count(&pg, seeded.tenant, card_uuid).await, 1);
    let dedupe_key = format!("memory.consolidate:{card}:{digest_id}");

    let jobs = job_rows(&pg, seeded.tenant, &dedupe_key).await;
    assert_eq!(
        jobs.len(),
        1,
        "one consolidation job for the new digest: {jobs:?}"
    );
    assert_eq!(jobs[0].0, "pending");
    assert_eq!(jobs[0].1["card_id"], json!(card));

    // Close the first job without an ingest (the locally written digest has no source_run), so
    // the retry's re-enqueue is observable rather than deduped against the live job.
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    sqlx::query(
        "UPDATE job SET status = 'succeeded'
          WHERE tenant_id = $1 AND kind = 'memory.consolidate' AND dedupe_key = $2
            AND status IN ('pending', 'running')",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(&dedupe_key)
    .execute(&mut *tx)
    .await
    .expect("close first job");
    tx.commit().await.expect("commit");

    // Second confirmed rebuild: unchanged hash, so changed/written stay false, but the digest is
    // not ingested and consolidation is re-enqueued under the same key.
    let (status, body) = running
        .invoke(
            "memory.digest_rebuild",
            TOKEN,
            json!({"card_id": card, "dry_run": false, "confirm": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let second = output(&body);
    assert_eq!(second["changed"], false, "{second}");
    assert_eq!(second["written"], false, "{second}");
    assert_eq!(second["digest_id"], json!(digest_id));
    assert_eq!(digest_row_count(&pg, seeded.tenant, card_uuid).await, 1);
    let jobs = job_rows(&pg, seeded.tenant, &dedupe_key).await;
    assert_eq!(
        jobs.len(),
        2,
        "the retry re-enqueued consolidation: {jobs:?}"
    );
    assert_eq!(jobs[0].0, "succeeded");
    assert_eq!(jobs[1].0, "pending");
    assert_eq!(jobs[1].1["card_id"], json!(card));

    // Simulate the consolidation job ingesting the digest to strata: the active digest meta now
    // records a source_run for this content hash.
    let source_id = conveyor_domain::memory::digest_source_id(card_uuid);
    let digest_uuid = Uuid::parse_str(&digest_id).expect("digest uuid");
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    sqlx::query(
        "UPDATE work_package_memory
            SET meta = meta || jsonb_build_object('source_id', $3::text, 'source_run', $4::text)
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(digest_uuid)
    .bind(&source_id)
    .bind("run-ingested")
    .execute(&mut *tx)
    .await
    .expect("record the ingest source_run");
    sqlx::query(
        "UPDATE job SET status = 'succeeded'
          WHERE tenant_id = $1 AND kind = 'memory.consolidate' AND dedupe_key = $2
            AND status IN ('pending', 'running')",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(&dedupe_key)
    .execute(&mut *tx)
    .await
    .expect("close the retry job");
    tx.commit().await.expect("commit");

    // Third confirmed rebuild: the digest is now ingested, so nothing is written or enqueued.
    let (status, body) = running
        .invoke(
            "memory.digest_rebuild",
            TOKEN,
            json!({"card_id": card, "dry_run": false, "confirm": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let third = output(&body);
    assert_eq!(third["changed"], false, "{third}");
    assert_eq!(third["written"], false, "{third}");
    assert_eq!(third["digest_id"], json!(digest_id));
    assert_eq!(digest_row_count(&pg, seeded.tenant, card_uuid).await, 1);
    let jobs = job_rows(&pg, seeded.tenant, &dedupe_key).await;
    assert_eq!(
        jobs.len(),
        2,
        "no consolidation job is enqueued once ingested: {jobs:?}"
    );
    assert!(jobs.iter().all(|(status, _)| status == "succeeded"));
}

/// Defect 4: `memory.remember` carrying `supersedes_id` enqueues a `memory.consolidate` job in
/// the same transaction, keyed by the trigger row like `memory.record_supersede`.
#[tokio::test]
async fn memory_remember_with_supersedes_id_enqueues_consolidation() {
    let (pg, seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;
    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "the original fact", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let original = text(output(&body), "id");
    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({
                "card_id": card,
                "body": "the replacement fact",
                "kind": "fact",
                "supersedes_id": original
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let successor = text(output(&body), "id");

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let jobs: Vec<(String, Value, i32)> = sqlx::query_as(
        "SELECT dedupe_key, payload, max_attempts FROM job
          WHERE tenant_id = $1 AND kind = 'memory.consolidate'
          ORDER BY created_at, id",
    )
    .bind(seeded.tenant.as_uuid())
    .fetch_all(&mut *tx)
    .await
    .expect("jobs");
    tx.commit().await.expect("commit");
    assert_eq!(
        jobs.len(),
        1,
        "one consolidation enqueued for the superseding remember: {jobs:?}"
    );
    let (key, payload, max_attempts) = &jobs[0];
    assert_eq!(key, &format!("memory.consolidate:{card}:{successor}"));
    assert_eq!(*max_attempts, 5);
    assert_eq!(payload["card_id"], json!(card));
    let consolidation = Uuid::parse_str(
        payload["consolidation_id"]
            .as_str()
            .expect("consolidation_id"),
    )
    .expect("uuid");
    let expected = conveyor_domain::memory::digest_source_run(consolidation);
    assert_eq!(payload["source_run"].as_str(), Some(expected.as_str()));
}

/// Defect 2: with no active memory rows, a confirmed `memory.digest_rebuild` retires the stale
/// active digest, reports `changed`, and a second call is a no-op.
#[tokio::test]
async fn digest_rebuild_retires_the_digest_when_no_active_memory_remains() {
    let (pg, seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;
    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "excluded fact", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let fact_id = Uuid::parse_str(&text(output(&body), "id")).expect("fact id");
    let (status, body) = running
        .invoke(
            "memory.digest_rebuild",
            TOKEN,
            json!({"card_id": card, "dry_run": false, "confirm": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["written"], true, "{body}");
    let first_digest = Uuid::parse_str(
        output(&body)["digest_id"]
            .as_str()
            .expect("first digest id"),
    )
    .expect("first digest uuid");
    let (status, body) = running
        .invoke(
            "memory.record_exclude",
            TOKEN,
            json!({"record_id": fact_id, "reason": "excluded"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    // Dry run: an active digest exists that would be superseded, so `changed` is true and the
    // reported digest_id is that active digest.
    let (status, body) = running
        .invoke(
            "memory.digest_rebuild",
            TOKEN,
            json!({"card_id": card}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["changed"], true, "{body}");
    assert_eq!(output(&body)["written"], false, "{body}");
    assert_eq!(
        output(&body)["digest_id"],
        json!(first_digest),
        "the dry run reports the active digest it would retire: {body}"
    );

    // Confirmed: write the empty-state marker, retiring the stale digest.
    let (status, body) = running
        .invoke(
            "memory.digest_rebuild",
            TOKEN,
            json!({"card_id": card, "dry_run": false, "confirm": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["changed"], true, "{body}");
    assert_eq!(output(&body)["written"], true, "{body}");
    let marker_id = Uuid::parse_str(
        output(&body)["digest_id"]
            .as_str()
            .expect("empty-state marker id"),
    )
    .expect("marker uuid");

    // No active digest remains, so a second confirmed rebuild is a no-op.
    let (status, body) = running
        .invoke(
            "memory.digest_rebuild",
            TOKEN,
            json!({"card_id": card, "dry_run": false, "confirm": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["changed"], false, "{body}");
    assert_eq!(output(&body)["written"], false, "{body}");
    let card_uuid = Uuid::parse_str(&card).expect("card uuid");
    assert_eq!(
        digest_row_count(&pg, seeded.tenant, card_uuid).await,
        2,
        "the first digest plus the empty-state marker; the second call wrote none"
    );
    let marker: Option<(bool, bool, bool)> = sqlx::query_as(
        "SELECT COALESCE(meta->>'empty' = 'true', false),
                valid_from = valid_until,
                COALESCE(supersedes_id = $3, false)
           FROM work_package_memory
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(marker_id)
    .bind(first_digest)
    .fetch_optional(&pg.super_pool)
    .await
    .expect("read the empty-state marker row");
    let (is_empty, bounds_equal, supersedes_first) =
        marker.expect("the empty-state marker row exists");
    assert!(is_empty, "the marker row records meta.empty = true");
    assert!(
        bounds_equal,
        "the marker row has an empty validity window (valid_from = valid_until)"
    );
    assert!(
        supersedes_first,
        "the marker row supersedes the first digest {first_digest}"
    );
}

/// MEM-6: `documents.ingest` refuses a caller-supplied `conveyor:`-prefixed source_id while the
/// server-side default path is unaffected.
#[tokio::test]
async fn documents_ingest_rejects_reserved_conveyor_source_id() {
    let (pg, seeded, running) = fixture().await;
    let (status, created) = running
        .invoke(
            "documents.create",
            TOKEN,
            json!({
                "title": "Reserved source document",
                "content_type": "text/plain",
                "content_base64": "aGVsbG8="
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let document_id = text(output(&created), "id");

    let (status, body) = running
        .invoke(
            "documents.ingest",
            TOKEN,
            json!({
                "id": document_id,
                "store_id": LEAF,
                "source_id": "conveyor:work:forged-card"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "invalid_input", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("conveyor:")),
        "{body}"
    );

    // A tenant endpoint destination makes dependency resolution reach the tenant-token check:
    // the uniform rule resolves the URL before the token, so an absent URL would refuse earlier
    // with `ingest_unavailable`. With the row present and no secret the refusal is
    // `ingest_not_configured`, proving the default source_id passed validation.
    sqlx::query(
        "INSERT INTO tenant_service_endpoint (tenant_id, service, destination_url)
         VALUES ($1, 'strata_ingest', 'https://ingest.example')",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("seed the strata_ingest endpoint row");

    // The absent caller source_id keeps the server-side default: it proceeds past validation
    // and fails only on the missing tenant token.
    let (status, body) = running
        .invoke(
            "documents.ingest",
            TOKEN,
            json!({"id": document_id, "store_id": LEAF}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_ne!(
        body["type"], "invalid_input",
        "the default source_id was not rejected: {body}"
    );
}

/// `documents.ingest` refuses a blank caller-supplied `source_id` with 422 `invalid_input`.
#[tokio::test]
async fn documents_ingest_rejects_blank_source_id() {
    let (_pg, _seeded, running) = fixture().await;
    let (status, created) = running
        .invoke(
            "documents.create",
            TOKEN,
            json!({
                "title": "Blank source document",
                "content_type": "text/plain",
                "content_base64": "aGVsbG8="
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let document_id = text(output(&created), "id");

    let (status, body) = running
        .invoke(
            "documents.ingest",
            TOKEN,
            json!({
                "id": document_id,
                "store_id": LEAF,
                "source_id": "   "
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "invalid_input", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("must not be blank")),
        "the refusal names the blank source_id: {body}"
    );
}

/// MEM-7: `memory.remember` accepts an optional client_key (a retry returns the same row and
/// writes one event), refuses non-object meta with 422, and refuses a foreign-card run_id.
// @verify=memdef.8
#[tokio::test]
async fn remember_is_idempotent_by_client_key_and_validates_meta_and_run() {
    let (pg, seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;

    let first = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({
                "card_id": card,
                "body": "idempotent memory",
                "kind": "fact",
                "client_key": "remember-key-1"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(first.0, 201, "{}", first.1);
    let row_id = text(output(&first.1), "id");
    let retry = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({
                "card_id": card,
                "body": "a different retry body that must be ignored",
                "kind": "decision",
                "source": "agent",
                "client_key": "  remember-key-1  "
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(retry.0, 201, "{}", retry.1);
    let first_out = output(&first.1);
    let retry_out = output(&retry.1);
    assert_eq!(
        text(retry_out, "id"),
        row_id,
        "the retry returns the existing row"
    );
    assert_eq!(
        retry_out["body"], "idempotent memory",
        "the retry returns the original body, not the retry body: {}",
        retry.1
    );
    assert_eq!(
        retry_out["kind"], "fact",
        "the retry returns the original kind: {}",
        retry.1
    );
    assert_eq!(
        retry_out["source"], first_out["source"],
        "the retry returns the original source: {}",
        retry.1
    );
    assert_eq!(
        retry_out["created_at"], first_out["created_at"],
        "the retry returns the original created_at: {}",
        retry.1
    );

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM work_package_memory WHERE tenant_id = $1 AND card_id = $2",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(Uuid::parse_str(&card).expect("card uuid"))
    .fetch_one(&mut *tx)
    .await
    .expect("memory rows");
    let events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event
          WHERE tenant_id = $1 AND type = 'memory.recorded'
            AND payload->>'memory_id' = $2",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(&row_id)
    .fetch_one(&mut *tx)
    .await
    .expect("memory events");
    tx.commit().await.expect("commit");
    assert_eq!(rows, 1, "the retry inserted no duplicate row");
    assert_eq!(
        events, 1,
        "the retry emitted no duplicate memory.recorded event"
    );

    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "bad meta", "meta": ["not", "an", "object"]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "invalid_input", "{body}");

    // A run on another card is refused as invalid provenance (422).
    let (status, created) = running
        .invoke(
            "cards.create",
            TOKEN,
            json!({
                "board_id": card_board(&pg, seeded.tenant, &card).await,
                "list_id": card_lane(&pg, seeded.tenant, &card).await,
                "name": "Another card",
                "card_type_code": "feature"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let other_card = Uuid::parse_str(&text(output(&created), "id")).expect("other card id");
    let project = Uuid::parse_str(&card_project(&pg, seeded.tenant, &card).await).expect("project");
    let foreign_run: Uuid = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO run (tenant_id, card_id, project_id) VALUES ($1, $2, $3) RETURNING id",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(other_card)
        .bind(project)
        .fetch_one(&mut *tx)
        .await
        .expect("foreign run");
        tx.commit().await.expect("commit");
        id
    };
    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "wrong run", "run_id": foreign_run}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "invalid_input", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("does not belong to card")),
        "the refusal names RunOtherCard: {body}"
    );
}

/// MEM-4: a digest that had to shorten rows records `truncated` in its row metadata, and
/// `memory.recall` surfaces that flag for the card's current digest; an intact digest is false.
#[tokio::test]
async fn recall_surfaces_digest_truncation() {
    let (_pg, _seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;

    // Five 16,000-character rows exceed the 64 KiB digest cap, so the builder shortens bodies.
    let long = "x".repeat(16_000);
    for _ in 0..5 {
        let (status, body) = running
            .invoke(
                "memory.remember",
                TOKEN,
                json!({"card_id": card, "body": long, "kind": "fact"}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "{body}");
    }
    let (status, body) = running
        .invoke(
            "memory.digest_rebuild",
            TOKEN,
            json!({"card_id": card, "dry_run": false, "confirm": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let built = output(&body);
    assert_eq!(built["truncated"], true, "{built}");
    assert_eq!(built["rows_offered"], 5, "{built}");
    assert_eq!(built["rows_kept"], 5, "{built}");

    let (status, body) = running
        .invoke(
            "memory.recall",
            TOKEN,
            json!({"card_id": card}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output(&body)["truncated"],
        true,
        "recall reports the current digest was truncated: {body}"
    );
    assert_eq!(
        output(&body)["hot"].as_array().map(Vec::len),
        Some(5),
        "{body}"
    );

    // Control: a card whose digest fits the cap reports truncated: false.
    let (_project2, _board2, _lane2, small_card) = board_lane_card(&running).await;
    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": small_card, "body": "a short fact", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let (status, body) = running
        .invoke(
            "memory.digest_rebuild",
            TOKEN,
            json!({"card_id": small_card, "dry_run": false, "confirm": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["truncated"], false, "{body}");
    let (status, body) = running
        .invoke(
            "memory.recall",
            TOKEN,
            json!({"card_id": small_card}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output(&body)["truncated"],
        false,
        "an intact digest is not reported as truncated: {body}"
    );
}

/// MEM-7: `memory.remember` names its action-layer refusals: a blank client_key, a client_key
/// held by another card's row, and a run that belongs to another project.
#[tokio::test]
async fn remember_names_blank_client_key_client_key_taken_and_foreign_project_run() {
    let (pg, seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;

    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "blank key write", "client_key": "   "}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "invalid_input", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("client_key must not be blank")),
        "the refusal names the blank key: {body}"
    );

    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "keyed fact", "client_key": "shared-key"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let (status, created) = running
        .invoke(
            "cards.create",
            TOKEN,
            json!({
                "board_id": card_board(&pg, seeded.tenant, &card).await,
                "list_id": card_lane(&pg, seeded.tenant, &card).await,
                "name": "Second card for the key",
                "card_type_code": "feature"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let other_card = text(output(&created), "id");
    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": other_card, "body": "duplicate key", "client_key": "shared-key"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "invalid_input", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("already used by another card")),
        "the refusal names ClientKeyTaken: {body}"
    );

    let other_project: Uuid = {
        let mut tx = begin_scoped(&pg.owner, seeded.tenant).await.expect("scope");
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name)
             VALUES ($1, $2, 'Other project') RETURNING id",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(format!("OTHER-{}", Uuid::now_v7().simple()))
        .fetch_one(&mut *tx)
        .await
        .expect("other project");
        tx.commit().await.expect("commit");
        id
    };
    let foreign_project_run: Uuid = {
        let mut tx = begin_scoped(&pg.owner, seeded.tenant).await.expect("scope");
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO run (tenant_id, card_id, project_id) VALUES ($1, $2, $3) RETURNING id",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(Uuid::parse_str(&card).expect("card uuid"))
        .bind(other_project)
        .fetch_one(&mut *tx)
        .await
        .expect("foreign project run");
        tx.commit().await.expect("commit");
        id
    };
    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "wrong project", "run_id": foreign_project_run}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "invalid_input", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("does not belong to the memory row's project")),
        "the refusal names RunOtherProject: {body}"
    );

    // Only the first keyed fact was written; every refusal above stored nothing.
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM work_package_memory WHERE tenant_id = $1 AND kind <> 'digest'",
    )
    .bind(seeded.tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("memory rows");
    tx.commit().await.expect("commit");
    assert_eq!(rows, 1, "only the first keyed fact was written");
}

/// MEM-1 follow-up: `memory.remember` cannot supersede a derived digest row; the refusal is a
/// 422 `invalid_input` and the digest remains the card's active leaf.
#[tokio::test]
async fn remember_refuses_to_supersede_a_digest_row() {
    let (pg, seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;
    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "the fact behind the digest", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    let (status, body) = running
        .invoke(
            "memory.digest_rebuild",
            TOKEN,
            json!({"card_id": card, "dry_run": false, "confirm": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let digest_id = Uuid::parse_str(&text(output(&body), "digest_id")).expect("digest id");
    let card_uuid = Uuid::parse_str(&card).expect("card uuid");
    assert_eq!(digest_row_count(&pg, seeded.tenant, card_uuid).await, 1);

    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({
                "card_id": card,
                "body": "trying to replace a digest",
                "kind": "fact",
                "supersedes_id": digest_id
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "invalid_input", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("digest")),
        "the refusal names the digest row: {body}"
    );

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let latest = conveyor_store::memory::latest_digest_id_tx(
        &mut tx,
        seeded.tenant,
        card_uuid,
        chrono::Utc::now(),
    )
    .await
    .expect("latest digest");
    tx.commit().await.expect("commit");
    assert_eq!(
        latest,
        Some(digest_id),
        "the digest remains the active leaf"
    );
    assert_eq!(digest_row_count(&pg, seeded.tenant, card_uuid).await, 1);
    let memory_rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM work_package_memory
          WHERE tenant_id = $1 AND card_id = $2 AND kind <> 'digest'",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(card_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("memory rows");
    assert_eq!(memory_rows, 1, "the refused remember wrote no row");
}

/// MEM-1 follow-up: `memory.record_expire` refuses an empty or inverted validity window
/// (`valid_from >= valid_until`) with 422 `invalid_input` and leaves the record unchanged.
#[tokio::test]
async fn record_expire_refuses_an_inverted_or_empty_validity_window() {
    let (_pg, _seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;
    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "a claim with a valid window", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let record_id = Uuid::parse_str(&text(output(&body), "id")).expect("record id");

    let now = chrono::Utc::now().timestamp();
    let at = |offset: i64| {
        chrono::DateTime::<chrono::Utc>::from_timestamp(now + offset, 0).expect("timestamp")
    };
    for (from, until) in [(at(3600), at(3600)), (at(7200), at(3600))] {
        let (status, body) = running
            .invoke(
                "memory.record_expire",
                TOKEN,
                json!({
                    "record_id": record_id,
                    "valid_from": from.to_rfc3339(),
                    "valid_until": until.to_rfc3339(),
                    "reason": "invalid window"
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 422, "{body}");
        assert_eq!(body["type"], "action-invalid-input", "{body}");
        assert_eq!(body["errors"][0]["field"], "valid_from", "{body}");
        assert_eq!(body["errors"][0]["code"], "invalid_value", "{body}");
    }

    let (status, body) = running
        .invoke(
            "memory.record_get",
            TOKEN,
            json!({"record_id": record_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let record = &output(&body)["record"];
    assert_eq!(record["status"], "active", "{record}");
    assert!(
        record["validity"]["valid_until"].is_null(),
        "the validity window is unchanged: {record}"
    );
    assert_eq!(record["body"], "a claim with a valid window", "{record}");
}

/// The `memory.records_list` status filter is a closed vocabulary: an unknown value is a 422
/// field error and every valid lifecycle status is accepted.
#[tokio::test]
async fn records_list_refuses_an_unknown_status_filter() {
    let (_pg, _seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;
    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "a fact for the status filter", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    let (status, body) = running
        .invoke(
            "memory.records_list",
            TOKEN,
            json!({"status": "bogus"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "action-invalid-input", "{body}");
    assert_eq!(body["errors"][0]["field"], "status", "{body}");
    assert_eq!(body["errors"][0]["code"], "invalid_value", "{body}");
    assert!(
        body["errors"][0]["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("bogus")),
        "{body}"
    );

    for status_filter in [
        "active",
        "superseded",
        "excluded",
        "expired",
        "not_yet_valid",
        "proposed",
        "reviewed",
        "promoted",
        "rejected",
    ] {
        let (status, body) = running
            .invoke(
                "memory.records_list",
                TOKEN,
                json!({"card_id": card, "status": status_filter}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{status_filter}: {body}");
    }
}

/// `memory.digest_rebuild` refuses an unknown card with 404 and an empty card's unconfirmed
/// write with 422 (writing requires both `dry_run: false` and `confirm: true`).
#[tokio::test]
async fn digest_rebuild_refuses_an_unknown_card_and_an_unconfirmed_empty_card_write() {
    let (_pg, _seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;

    let missing = Uuid::now_v7();
    let (status, body) = running
        .invoke(
            "memory.digest_rebuild",
            TOKEN,
            json!({"card_id": missing}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{body}");
    assert_eq!(body["type"], "not_found", "{body}");

    for input in [
        json!({"card_id": card, "dry_run": false}),
        json!({"card_id": card, "dry_run": false, "confirm": false}),
    ] {
        let (status, body) = running
            .invoke("memory.digest_rebuild", TOKEN, input, None, None, None)
            .await;
        assert_eq!(status, 422, "{body}");
        assert_eq!(body["type"], "invalid_input", "{body}");
    }
}

/// `memory.record_supersede` refuses a lesson (it has the lesson lifecycle) with 422
/// `invalid_input` and a blank reason with 422 `invalid_value`.
#[tokio::test]
async fn record_supersede_refuses_a_lesson_and_a_blank_reason() {
    let (pg, seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;
    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "a record to correct", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let record_id = Uuid::parse_str(&text(output(&body), "id")).expect("record id");

    let (status, body) = running
        .invoke(
            "memory.record_supersede",
            TOKEN,
            json!({"record_id": record_id, "body": "a corrected record", "reason": "   "}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "action-invalid-input", "{body}");
    assert_eq!(body["errors"][0]["field"], "reason", "{body}");
    assert_eq!(body["errors"][0]["code"], "invalid_value", "{body}");

    let lesson_id: Uuid = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO lesson (tenant_id, statement, state, source)
             VALUES ($1, 'a lesson record', 'proposed', 'propose') RETURNING id",
        )
        .bind(seeded.tenant.as_uuid())
        .fetch_one(&mut *tx)
        .await
        .expect("lesson");
        tx.commit().await.expect("commit");
        id
    };
    let (status, body) = running
        .invoke(
            "memory.record_supersede",
            TOKEN,
            json!({
                "record_id": lesson_id,
                "body": "a successor to a lesson",
                "reason": "lessons use the lesson lifecycle"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "invalid_input", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("is a lesson")),
        "the refusal names the lesson lifecycle: {body}"
    );
}

/// The prompt manifest explains a superseded row as excluded/superseded (while `records_list`
/// keeps both rows) and an expired row as excluded/expired after the lifecycle actions.
#[tokio::test]
async fn manifest_explains_superseded_and_expired_memory_after_lifecycle_actions() {
    let (pg, seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;
    let card_uuid = Uuid::parse_str(&card).expect("card uuid");

    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "the original claim", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let original = Uuid::parse_str(&text(output(&body), "id")).expect("original id");
    let (status, body) = running
        .invoke(
            "memory.record_supersede",
            TOKEN,
            json!({
                "record_id": original,
                "body": "the corrected claim",
                "reason": "new evidence"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let successor = Uuid::parse_str(&text(output(&body), "id")).expect("successor id");

    let selector = MemorySelector {
        include_digest: false,
        ..MemorySelector::default()
    };
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let selection =
        select_for_prompt_with_manifest_tx(&mut tx, seeded.tenant, card_uuid, &selector)
            .await
            .expect("prompt selection");
    tx.commit().await.expect("commit");
    let line_ids: Vec<Uuid> = selection.lines.iter().map(|line| line.id).collect();
    assert_eq!(
        line_ids,
        vec![successor],
        "only the successor is selected: {line_ids:?}"
    );
    let superseded_entry = selection
        .entries
        .iter()
        .find(|entry| entry["id"] == json!(original))
        .unwrap_or_else(|| {
            panic!(
                "no manifest entry for the superseded row: {:?}",
                selection.entries
            )
        });
    assert_eq!(
        superseded_entry["decision"], "excluded",
        "{superseded_entry}"
    );
    assert_eq!(superseded_entry["code"], "superseded", "{superseded_entry}");

    let (status, body) = running
        .invoke(
            "memory.records_list",
            TOKEN,
            json!({"card_id": card}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output(&body)["items"].as_array().map(Vec::len),
        Some(2),
        "records_list still returns both rows: {body}"
    );

    let (status, body) = running
        .invoke(
            "memory.record_expire",
            TOKEN,
            json!({
                "record_id": successor,
                "valid_until": (chrono::Utc::now() - chrono::Duration::hours(1)).to_rfc3339(),
                "reason": "the correction no longer holds"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let selection =
        select_for_prompt_with_manifest_tx(&mut tx, seeded.tenant, card_uuid, &selector)
            .await
            .expect("prompt selection");
    tx.commit().await.expect("commit");
    assert!(
        selection.lines.is_empty(),
        "no active row remains: {:?}",
        selection.lines
    );
    let expired_entry = selection
        .entries
        .iter()
        .find(|entry| entry["id"] == json!(successor))
        .unwrap_or_else(|| {
            panic!(
                "no manifest entry for the expired row: {:?}",
                selection.entries
            )
        });
    assert_eq!(expired_entry["decision"], "excluded", "{expired_entry}");
    assert_eq!(expired_entry["code"], "expired", "{expired_entry}");
}

/// A second `memory.record_expire` that omits `valid_from` cannot produce an empty/inverted
/// window against a previously set `valid_from`: it is refused with 422 field `valid_from` and
/// the stored window is unchanged.
#[tokio::test]
async fn record_expire_omitting_valid_from_cannot_invert_a_previous_window() {
    let (_pg, _seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;
    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "a scheduled fact", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let record_id = Uuid::parse_str(&text(output(&body), "id")).expect("record id");

    let now = chrono::Utc::now().timestamp();
    let at = |offset: i64| {
        chrono::DateTime::<chrono::Utc>::from_timestamp(now + offset, 0).expect("timestamp")
    };
    let first_from = at(3600);
    let first_until = at(7200);
    let (status, body) = running
        .invoke(
            "memory.record_expire",
            TOKEN,
            json!({
                "record_id": record_id,
                "valid_from": first_from.to_rfc3339(),
                "valid_until": first_until.to_rfc3339(),
                "reason": "scheduled validity"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], "not_yet_valid", "{body}");

    // A second expiry with no valid_from asks for valid_until before the stored valid_from.
    let (status, body) = running
        .invoke(
            "memory.record_expire",
            TOKEN,
            json!({
                "record_id": record_id,
                "valid_until": at(1800).to_rfc3339(),
                "reason": "shorten the window below valid_from"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "action-invalid-input", "{body}");
    assert_eq!(body["errors"][0]["field"], "valid_from", "{body}");
    assert_eq!(body["errors"][0]["code"], "invalid_value", "{body}");

    let (status, body) = running
        .invoke(
            "memory.record_get",
            TOKEN,
            json!({"record_id": record_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let record = &output(&body)["record"];
    assert_eq!(record["status"], "not_yet_valid", "{record}");
    let stored_from = chrono::DateTime::parse_from_rfc3339(
        record["validity"]["valid_from"]
            .as_str()
            .expect("validity.valid_from is a string"),
    )
    .expect("valid_from is rfc3339")
    .with_timezone(&chrono::Utc);
    assert_eq!(stored_from, first_from, "{record}");
    let stored_until = chrono::DateTime::parse_from_rfc3339(
        record["validity"]["valid_until"]
            .as_str()
            .expect("validity.valid_until is a string"),
    )
    .expect("valid_until is rfc3339")
    .with_timezone(&chrono::Utc);
    assert_eq!(stored_until, first_until, "{record}");
}

/// A second `memory.record_expire` that omits `valid_from` keeps the first stored `valid_from`,
/// and both audit events record the resulting value.
#[tokio::test]
async fn record_expire_omitting_valid_from_keeps_the_first_valid_from_in_row_and_event() {
    let (pg, seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;
    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "a rescheduled fact", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let record_id = Uuid::parse_str(&text(output(&body), "id")).expect("record id");

    let now = chrono::Utc::now().timestamp();
    let at = |offset: i64| {
        chrono::DateTime::<chrono::Utc>::from_timestamp(now + offset, 0).expect("timestamp")
    };
    let first_from = at(3600);
    let first_until = at(7200);
    let (status, body) = running
        .invoke(
            "memory.record_expire",
            TOKEN,
            json!({
                "record_id": record_id,
                "valid_from": first_from.to_rfc3339(),
                "valid_until": first_until.to_rfc3339(),
                "reason": "scheduled validity"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let second_until = at(10800);
    let (status, body) = running
        .invoke(
            "memory.record_expire",
            TOKEN,
            json!({
                "record_id": record_id,
                "valid_until": second_until.to_rfc3339(),
                "reason": "extended validity"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let out = output(&body);
    assert_eq!(out["status"], "not_yet_valid", "{body}");
    assert_eq!(
        out["meta"]["expiry_reason"], "extended validity",
        "the latest reason is recorded: {body}"
    );
    let out_from = chrono::DateTime::parse_from_rfc3339(
        out["validity"]["valid_from"]
            .as_str()
            .expect("validity.valid_from is a string"),
    )
    .expect("valid_from is rfc3339")
    .with_timezone(&chrono::Utc);
    assert_eq!(
        out_from, first_from,
        "omitting valid_from preserves the first stored valid_from: {body}"
    );
    let out_until = chrono::DateTime::parse_from_rfc3339(
        out["validity"]["valid_until"]
            .as_str()
            .expect("validity.valid_until is a string"),
    )
    .expect("valid_until is rfc3339")
    .with_timezone(&chrono::Utc);
    assert_eq!(out_until, second_until, "{body}");

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let events: Vec<Value> = sqlx::query_scalar(
        "SELECT payload FROM event
          WHERE tenant_id = $1 AND type = 'memory.recorded'
            AND payload->>'action' = 'memory.record_expire'
            AND payload->>'memory_id' = $2
          ORDER BY seq",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(record_id.to_string())
    .fetch_all(&mut *tx)
    .await
    .expect("memory.recorded events");
    tx.commit().await.expect("commit");
    assert_eq!(events.len(), 2, "both expiries emit an event: {events:?}");
    for event in &events {
        assert!(!event["valid_from"].is_null(), "{event}");
        let event_from = chrono::DateTime::parse_from_rfc3339(
            event["valid_from"]
                .as_str()
                .expect("event valid_from is a string"),
        )
        .expect("event valid_from is rfc3339")
        .with_timezone(&chrono::Utc);
        assert_eq!(
            event_from, first_from,
            "each event records the resulting valid_from: {event}"
        );
    }
    assert_eq!(events[0]["reason"], "scheduled validity", "{events:?}");
    assert_eq!(events[1]["reason"], "extended validity", "{events:?}");
    let second_event_until = chrono::DateTime::parse_from_rfc3339(
        events[1]["valid_until"]
            .as_str()
            .expect("event valid_until is a string"),
    )
    .expect("event valid_until is rfc3339")
    .with_timezone(&chrono::Utc);
    assert_eq!(second_event_until, second_until, "{events:?}");
}

/// Repeating `memory.record_expire` on one record without draining jobs enqueues two
/// `memory.consolidate` jobs: the second uses the random trigger fallback and carries a distinct
/// dedupe key, consolidation identity and source run.
#[tokio::test]
async fn repeated_record_expire_enqueues_two_distinct_consolidation_jobs() {
    let (pg, seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;
    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "a fact expiring twice", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let record_id = Uuid::parse_str(&text(output(&body), "id")).expect("record id");

    let now = chrono::Utc::now().timestamp();
    let at = |offset: i64| {
        chrono::DateTime::<chrono::Utc>::from_timestamp(now + offset, 0).expect("timestamp")
    };
    let (status, body) = running
        .invoke(
            "memory.record_expire",
            TOKEN,
            json!({
                "record_id": record_id,
                "valid_from": at(3600).to_rfc3339(),
                "valid_until": at(7200).to_rfc3339(),
                "reason": "first expiry"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke(
            "memory.record_expire",
            TOKEN,
            json!({
                "record_id": record_id,
                "valid_until": at(10800).to_rfc3339(),
                "reason": "second expiry before the first job is drained"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let jobs: Vec<(String, Value)> = sqlx::query_as(
        "SELECT dedupe_key, payload FROM job
          WHERE tenant_id = $1 AND kind = 'memory.consolidate'
          ORDER BY created_at, id",
    )
    .bind(seeded.tenant.as_uuid())
    .fetch_all(&mut *tx)
    .await
    .expect("consolidation jobs");
    tx.commit().await.expect("commit");
    assert_eq!(
        jobs.len(),
        2,
        "the second expire is not swallowed by the pending first job: {jobs:?}"
    );

    let prefix = format!("memory.consolidate:{card}:");
    let keys: std::collections::BTreeSet<&str> = jobs.iter().map(|(key, _)| key.as_str()).collect();
    assert_eq!(keys.len(), 2, "the dedupe keys are distinct: {jobs:?}");
    for (key, payload) in &jobs {
        assert!(
            key.starts_with(&prefix),
            "{key} does not start with {prefix}"
        );
        assert_eq!(payload["card_id"], json!(card), "{payload}");
    }

    let record_key = format!("{prefix}{record_id}");
    let (_, first_payload) = jobs
        .iter()
        .find(|(key, _)| key == &record_key)
        .unwrap_or_else(|| panic!("the first expire uses the record id as trigger: {jobs:?}"));
    assert_eq!(
        first_payload["trigger_id"],
        json!(record_id.to_string()),
        "{first_payload}"
    );
    let (second_key, second_payload) = jobs
        .iter()
        .find(|(_, payload)| payload["trigger_id"] != json!(record_id.to_string()))
        .unwrap_or_else(|| panic!("the second expire falls back to a random trigger id: {jobs:?}"));
    let second_trigger = second_payload["trigger_id"]
        .as_str()
        .expect("second trigger_id is a string");
    Uuid::parse_str(second_trigger).expect("second trigger_id is a uuid");
    assert_ne!(second_trigger, record_id.to_string());
    assert_eq!(
        second_key,
        &format!("{prefix}{second_trigger}"),
        "the fallback trigger keys the job: {jobs:?}"
    );

    let consolidations: std::collections::BTreeSet<&str> = jobs
        .iter()
        .map(|(_, payload)| {
            payload["consolidation_id"]
                .as_str()
                .expect("consolidation_id is a string")
        })
        .collect();
    assert_eq!(
        consolidations.len(),
        2,
        "the two jobs carry distinct consolidation identities: {jobs:?}"
    );
    let source_runs: std::collections::BTreeSet<&str> = jobs
        .iter()
        .map(|(_, payload)| {
            payload["source_run"]
                .as_str()
                .expect("source_run is a string")
        })
        .collect();
    assert_eq!(source_runs.len(), 2, "{jobs:?}");
    for (_, payload) in &jobs {
        let consolidation = Uuid::parse_str(
            payload["consolidation_id"]
                .as_str()
                .expect("consolidation_id"),
        )
        .expect("consolidation uuid");
        let expected = conveyor_domain::memory::digest_source_run(consolidation);
        assert_eq!(payload["source_run"].as_str(), Some(expected.as_str()));
    }
}

/// `memory.record_supersede` refuses a derived digest row (the digest stays the active leaf) and
/// a non-object `meta` with 422 `invalid_input`.
#[tokio::test]
async fn record_supersede_refuses_a_digest_row_and_non_object_meta() {
    let (pg, seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;
    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "the fact behind the digest", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let fact_id = Uuid::parse_str(&text(output(&body), "id")).expect("fact id");

    let (status, body) = running
        .invoke(
            "memory.digest_rebuild",
            TOKEN,
            json!({"card_id": card, "dry_run": false, "confirm": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let digest_id = Uuid::parse_str(&text(output(&body), "digest_id")).expect("digest id");
    let card_uuid = Uuid::parse_str(&card).expect("card uuid");
    assert_eq!(digest_row_count(&pg, seeded.tenant, card_uuid).await, 1);

    for kind in [None, Some("fact")] {
        let mut input = json!({
            "record_id": digest_id,
            "body": "trying to replace a derived digest",
            "reason": "digest rows are rebuilt"
        });
        if let Some(kind) = kind {
            input["kind"] = json!(kind);
        }
        let (status, body) = running
            .invoke("memory.record_supersede", TOKEN, input, None, None, None)
            .await;
        assert_eq!(status, 422, "{body}");
        assert_eq!(body["type"], "invalid_input", "{body}");
        assert!(
            body["detail"]
                .as_str()
                .is_some_and(|detail| detail.contains("derived digest")),
            "the refusal names the derived digest: {body}"
        );
    }

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let latest = conveyor_store::memory::latest_digest_id_tx(
        &mut tx,
        seeded.tenant,
        card_uuid,
        chrono::Utc::now(),
    )
    .await
    .expect("latest digest");
    tx.commit().await.expect("commit");
    assert_eq!(
        latest,
        Some(digest_id),
        "the digest remains the active leaf"
    );
    assert_eq!(digest_row_count(&pg, seeded.tenant, card_uuid).await, 1);

    // Non-object meta is refused on an ordinary record and writes no successor.
    let (status, body) = running
        .invoke(
            "memory.record_supersede",
            TOKEN,
            json!({
                "record_id": fact_id,
                "body": "a corrected fact",
                "reason": "meta must be an object",
                "meta": ["not", "an", "object"]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "invalid_input", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("meta must be a JSON object")),
        "the refusal names the meta shape: {body}"
    );
    let memory_rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM work_package_memory
          WHERE tenant_id = $1 AND card_id = $2 AND kind <> 'digest'",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(card_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("memory rows");
    assert_eq!(memory_rows, 1, "the refused supersedes wrote no row");
}

/// Unknown record ids answer 404 `not_found` across the record lifecycle actions, and a blank
/// exclusion reason is a 422 field error on `reason`.
#[tokio::test]
async fn record_lifecycle_refuses_unknown_ids_and_blank_exclusion_reason() {
    let (_pg, _seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;
    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "a known record", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let record_id = Uuid::parse_str(&text(output(&body), "id")).expect("record id");
    let missing = Uuid::now_v7();
    let valid_until = (chrono::Utc::now() - chrono::Duration::hours(1)).to_rfc3339();

    let cases = [
        ("memory.record_get", json!({"record_id": missing})),
        (
            "memory.record_supersede",
            json!({"record_id": missing, "body": "a successor", "reason": "unknown record"}),
        ),
        (
            "memory.record_expire",
            json!({"record_id": missing, "valid_until": valid_until, "reason": "unknown record"}),
        ),
        (
            "memory.record_exclude",
            json!({"record_id": missing, "reason": "unknown record"}),
        ),
    ];
    for (action, input) in cases {
        let (status, body) = running.invoke(action, TOKEN, input, None, None, None).await;
        assert_eq!(status, 404, "{action}: {body}");
        assert_eq!(body["type"], "not_found", "{action}: {body}");
    }

    let (status, body) = running
        .invoke(
            "memory.record_exclude",
            TOKEN,
            json!({"record_id": record_id, "reason": "   "}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "action-invalid-input", "{body}");
    assert_eq!(body["errors"][0]["field"], "reason", "{body}");
    assert_eq!(body["errors"][0]["code"], "invalid_value", "{body}");
}

/// `memory.recall` without a query returns hot rows only: no cold hits, no degradation, no
/// warnings, and no strata request even when a token and memory store exist.
#[tokio::test]
async fn recall_without_query_skips_the_cold_lookup() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;
    let (status, body) = running
        .invoke(
            "secrets.create",
            TOKEN,
            json!({"name": "strata_rag.token", "value": "test-token-not-a-credential"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "the hot fact", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let fact_id = text(output(&body), "id");

    let store_id = Uuid::from_u128(0x0195_f48b_d000_7000_8000_0000_0000_00aa);
    {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        conveyor_store::memory::set_tenant_memory_store_tx(&mut tx, seeded.tenant, store_id)
            .await
            .expect("cache store id");
        tx.commit().await.expect("commit");
    }
    let counter = Arc::new(AtomicUsize::new(0));
    let strata = recall_counting_stub(counter.clone()).await;
    support::set_env("CONVEYOR_EXTERNAL_STRATA_RAG_URL", &strata);

    let (status, body) = running
        .invoke(
            "memory.recall",
            TOKEN,
            json!({"card_id": card}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let out = output(&body);
    let hot = out["hot"].as_array().expect("hot rows");
    assert!(
        hot.iter()
            .any(|row| row["id"].as_str() == Some(fact_id.as_str())),
        "the hot row is returned: {body}"
    );
    let cold = out["cold"].as_array().expect("cold hits");
    assert!(cold.is_empty(), "no cold hits without a query: {body}");
    assert_eq!(out["degraded"], false, "{body}");
    let warnings = out["warnings"].as_array().expect("warnings");
    assert!(warnings.is_empty(), "no warnings without a query: {body}");
    assert_eq!(
        counter.load(Ordering::SeqCst),
        0,
        "no strata query is issued without a query"
    );
}

/// `memory.remember` refuses the derived `digest` kind and a `supersedes_id` belonging to
/// another card.
#[tokio::test]
async fn remember_refuses_the_derived_kind_and_a_cross_card_supersedes_id() {
    let (pg, seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;
    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "a derived digest write", "kind": "digest"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "invalid_input", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("derived")),
        "the refusal names the derived kind: {body}"
    );

    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "a fact on the first card", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    let (status, created) = running
        .invoke(
            "cards.create",
            TOKEN,
            json!({
                "board_id": card_board(&pg, seeded.tenant, &card).await,
                "list_id": card_lane(&pg, seeded.tenant, &card).await,
                "name": "Second card for supersede",
                "card_type_code": "feature"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let other_card = text(output(&created), "id");
    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": other_card, "body": "a fact on the second card", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let other_record = text(output(&body), "id");

    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({
                "card_id": card,
                "body": "a cross-card successor",
                "kind": "fact",
                "supersedes_id": other_record
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "invalid_input", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("same card")),
        "the refusal names the same-card rule: {body}"
    );
}

/// A `memory.remember` carrying `supersedes_id` makes the successor the only recalled row and
/// the manifest records the superseded original as `excluded/superseded`.
#[tokio::test]
async fn remember_with_supersedes_id_shows_only_successor_and_manifest_entry() {
    let (pg, seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;

    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "the original claim", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let original = Uuid::parse_str(&text(output(&body), "id")).expect("original id");
    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({
                "card_id": card,
                "body": "the replacement claim",
                "kind": "fact",
                "supersedes_id": original
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let successor = Uuid::parse_str(&text(output(&body), "id")).expect("successor id");

    let (status, body) = running
        .invoke(
            "memory.recall",
            TOKEN,
            json!({"card_id": card}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let hot_ids: Vec<&str> = output(&body)["hot"]
        .as_array()
        .expect("hot rows")
        .iter()
        .filter_map(|row| row["id"].as_str())
        .collect();
    let successor_text = successor.to_string();
    assert_eq!(
        hot_ids,
        vec![successor_text.as_str()],
        "only the successor is recalled: {body}"
    );

    let (status, body) = running
        .invoke(
            "memory.records_list",
            TOKEN,
            json!({"card_id": card}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = output(&body)["items"].as_array().expect("items");
    let original_row = items
        .iter()
        .find(|item| item["id"] == original.to_string())
        .unwrap_or_else(|| panic!("the original is listed: {body}"));
    assert_eq!(original_row["status"], "superseded", "{original_row}");
    assert_eq!(
        original_row["supersession"]["superseded_by"],
        successor.to_string(),
        "{original_row}"
    );
    let successor_row = items
        .iter()
        .find(|item| item["id"] == successor.to_string())
        .unwrap_or_else(|| panic!("the successor is listed: {body}"));
    assert_eq!(successor_row["status"], "active", "{successor_row}");

    let card_uuid = Uuid::parse_str(&card).expect("card uuid");
    let selector = MemorySelector {
        include_digest: false,
        ..MemorySelector::default()
    };
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let selection =
        select_for_prompt_with_manifest_tx(&mut tx, seeded.tenant, card_uuid, &selector)
            .await
            .expect("prompt selection");
    tx.commit().await.expect("commit");
    assert_eq!(
        selection
            .lines
            .iter()
            .map(|line| line.id)
            .collect::<Vec<_>>(),
        vec![successor],
        "the manifest selection carries only the successor: {:?}",
        selection.lines
    );
    let original_entry = selection
        .entries
        .iter()
        .find(|entry| entry["id"] == json!(original))
        .unwrap_or_else(|| {
            panic!(
                "no manifest entry for the superseded row: {:?}",
                selection.entries
            )
        });
    assert_eq!(original_entry["decision"], "excluded", "{original_entry}");
    assert_eq!(original_entry["code"], "superseded", "{original_entry}");
    let successor_entry = selection
        .entries
        .iter()
        .find(|entry| entry["id"] == json!(successor))
        .unwrap_or_else(|| {
            panic!(
                "no manifest entry for the successor: {:?}",
                selection.entries
            )
        });
    assert_eq!(successor_entry["decision"], "included", "{successor_entry}");
    assert_eq!(successor_entry["code"], "selected", "{successor_entry}");
}

/// The `truncated` flag reported by `memory.recall` belongs to a digest whose content hash still
/// matches the live active rows: a later active row makes the truncated digest stale, so recall
/// reports `truncated: false`.
#[tokio::test]
async fn recall_reports_truncated_false_when_the_truncated_digest_is_stale() {
    let (_pg, _seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;

    let oversized = "😀".repeat(conveyor_domain::memory::MAX_BODY_CHARS);
    for _ in 0..2 {
        let (status, body) = running
            .invoke(
                "memory.remember",
                TOKEN,
                json!({"card_id": card, "body": oversized, "kind": "fact"}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "{body}");
    }
    let (status, body) = running
        .invoke(
            "memory.digest_rebuild",
            TOKEN,
            json!({"card_id": card, "dry_run": false, "confirm": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["truncated"], true, "{body}");

    let (status, body) = running
        .invoke(
            "memory.recall",
            TOKEN,
            json!({"card_id": card}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output(&body)["truncated"],
        true,
        "the current truncated digest is reported: {body}"
    );

    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "a newer fact", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let (status, body) = running
        .invoke(
            "memory.recall",
            TOKEN,
            json!({"card_id": card}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output(&body)["truncated"],
        false,
        "a stale truncated digest is not reported as the current memory's state: {body}"
    );
}

/// Expiring a row that already has a successor keeps its `superseded` status: supersession takes
/// precedence over the expiry window in the read model.
#[tokio::test]
async fn record_expire_superseded_row_keeps_superseded_status() {
    let (_pg, _seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;

    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "the original claim", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let original = Uuid::parse_str(&text(output(&body), "id")).expect("original id");
    let (status, body) = running
        .invoke(
            "memory.record_supersede",
            TOKEN,
            json!({
                "record_id": original,
                "body": "the corrected claim",
                "reason": "new evidence"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let successor = Uuid::parse_str(&text(output(&body), "id")).expect("successor id");

    let valid_until =
        chrono::DateTime::<chrono::Utc>::from_timestamp(chrono::Utc::now().timestamp() - 3600, 0)
            .expect("valid_until");
    let (status, body) = running
        .invoke(
            "memory.record_expire",
            TOKEN,
            json!({
                "record_id": original,
                "valid_until": valid_until.to_rfc3339(),
                "reason": "the original no longer holds"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let out = output(&body);
    assert_eq!(
        out["status"], "superseded",
        "a superseded row stays superseded after expire: {body}"
    );
    assert_eq!(
        out["supersession"]["superseded_by"],
        successor.to_string(),
        "{body}"
    );
    let got_until = chrono::DateTime::parse_from_rfc3339(
        out["validity"]["valid_until"]
            .as_str()
            .expect("validity.valid_until is a string"),
    )
    .expect("valid_until is rfc3339")
    .with_timezone(&chrono::Utc);
    assert_eq!(
        got_until, valid_until,
        "the expiry window is still recorded: {body}"
    );

    let (status, body) = running
        .invoke(
            "memory.record_get",
            TOKEN,
            json!({"record_id": original}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["record"]["status"], "superseded", "{body}");
}

/// A rebuild after a new fact writes a new digest that supersedes the previous leaf and renders
/// both active facts.
#[tokio::test]
async fn digest_rebuild_after_a_new_fact_supersedes_the_previous_digest_and_keeps_both_facts() {
    let (pg, seeded, running) = fixture().await;
    let (_project, _board, _lane, card) = board_lane_card(&running).await;

    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "the first fact", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let first_fact = Uuid::parse_str(&text(output(&body), "id")).expect("first fact id");
    let (status, body) = running
        .invoke(
            "memory.digest_rebuild",
            TOKEN,
            json!({"card_id": card, "dry_run": false, "confirm": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["written"], true, "{body}");
    let first_digest = Uuid::parse_str(
        output(&body)["digest_id"]
            .as_str()
            .expect("first digest id"),
    )
    .expect("first digest uuid");

    let (status, body) = running
        .invoke(
            "memory.remember",
            TOKEN,
            json!({"card_id": card, "body": "the second fact", "kind": "fact"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let second_fact = Uuid::parse_str(&text(output(&body), "id")).expect("second fact id");
    let (status, body) = running
        .invoke(
            "memory.digest_rebuild",
            TOKEN,
            json!({"card_id": card, "dry_run": false, "confirm": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["changed"], true, "{body}");
    assert_eq!(output(&body)["written"], true, "{body}");
    let second_digest = Uuid::parse_str(
        output(&body)["digest_id"]
            .as_str()
            .expect("second digest id"),
    )
    .expect("second digest uuid");
    assert_ne!(first_digest, second_digest);

    let card_uuid = Uuid::parse_str(&card).expect("card uuid");
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let digest_rows: Vec<(Uuid, String, Option<Uuid>, Value)> = sqlx::query_as(
        "SELECT id, body, supersedes_id, meta FROM work_package_memory
          WHERE tenant_id = $1 AND card_id = $2 AND kind = 'digest'
          ORDER BY created_at, id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(card_uuid)
    .fetch_all(&mut *tx)
    .await
    .expect("digest rows");
    tx.commit().await.expect("commit");
    assert_eq!(
        digest_rows.len(),
        2,
        "one digest per rebuild: {digest_rows:?}"
    );
    let second = digest_rows
        .iter()
        .find(|(id, _, _, _)| *id == second_digest)
        .unwrap_or_else(|| panic!("the second digest row: {digest_rows:?}"));
    assert_eq!(
        second.2,
        Some(first_digest),
        "the new digest supersedes the previous leaf"
    );
    assert!(
        second.1.contains("the first fact") && second.1.contains("the second fact"),
        "both active facts render in the rebuilt digest: {}",
        second.1
    );
    let row_ids = second.3["row_ids"].as_array().expect("digest meta row_ids");
    assert!(
        row_ids.contains(&json!(first_fact)) && row_ids.contains(&json!(second_fact)),
        "both facts are in the digest metadata: {}",
        second.3
    );

    let (status, body) = running
        .invoke(
            "memory.recall",
            TOKEN,
            json!({"card_id": card}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let hot = output(&body)["hot"].as_array().expect("hot rows");
    assert_eq!(hot.len(), 2, "both facts stay active: {body}");
}

async fn card_board(pg: &support::Pg, tenant: TenantId, card: &str) -> String {
    let card = Uuid::parse_str(card).expect("card uuid");
    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
    let board: Uuid =
        sqlx::query_scalar("SELECT board_id FROM card WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(card)
            .fetch_one(&mut *tx)
            .await
            .expect("board");
    tx.commit().await.expect("commit");
    board.to_string()
}

async fn card_lane(pg: &support::Pg, tenant: TenantId, card: &str) -> String {
    let card = Uuid::parse_str(card).expect("card uuid");
    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
    let list: Uuid =
        sqlx::query_scalar("SELECT list_id FROM card WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(card)
            .fetch_one(&mut *tx)
            .await
            .expect("list");
    tx.commit().await.expect("commit");
    list.to_string()
}

async fn card_project(pg: &support::Pg, tenant: TenantId, card: &str) -> String {
    let card = Uuid::parse_str(card).expect("card uuid");
    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
    let project: Uuid = sqlx::query_scalar(
        "SELECT b.project_id FROM card c JOIN board b ON b.id = c.board_id
          WHERE c.tenant_id = $1 AND c.id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(card)
    .fetch_one(&mut *tx)
    .await
    .expect("project");
    tx.commit().await.expect("commit");
    project.to_string()
}

async fn digest_row_count(pg: &support::Pg, tenant: TenantId, card: Uuid) -> i64 {
    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM work_package_memory
          WHERE tenant_id = $1 AND card_id = $2 AND kind = 'digest'",
    )
    .bind(tenant.as_uuid())
    .bind(card)
    .fetch_one(&mut *tx)
    .await
    .expect("digest count");
    tx.commit().await.expect("commit");
    count
}

/// U4.1 reconstruction honesty — a truncated memory selection and a knowledge query capped at
/// 2,000 characters make the manifest non-reconstructable and are named in `missing`. Policy
/// exclusions (`excluded_from_recall` here) stay manifest entries but are not missing inputs.
#[tokio::test]
async fn context_manifest_reports_reconstructable_false_naming_memory_and_truncated_query() {
    let (pg, seeded, running) = fixture().await;
    let (project, _board, _lane, card) = board_lane_card(&running).await;
    let (capability, agent) =
        seed_agent(&pg, &seeded, "reconstruct_probe@1", "router/medium").await;

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    // No bound pack: the 2,000-char query cap still applies, and retrieval needs no network.
    sqlx::query("DELETE FROM capability_knowledge WHERE tenant_id = $1 AND capability_id = $2")
        .bind(seeded.tenant.as_uuid())
        .bind(capability)
        .execute(&mut *tx)
        .await
        .expect("unbind pack");
    // Three memory rows: one selected, one excluded, one truncated by the selector limit of 1.
    let mut ids = Vec::new();
    for (index, (kind, body)) in [
        ("fact", "the selected claim"),
        ("fact", "the excluded claim"),
        ("fact", "the overflow claim"),
    ]
    .into_iter()
    .enumerate()
    {
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO work_package_memory
                 (tenant_id, project_id, card_id, capability_id, kind, source, body, meta,
                  created_at)
             VALUES ($1, $2, $3, $4, $5, 'human', $6, '{}',
                     now() - ($7::int * interval '1 minute'))
             RETURNING id",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(Uuid::parse_str(&project).expect("project"))
        .bind(Uuid::parse_str(&card).expect("card"))
        .bind(capability)
        .bind(kind)
        .bind(body)
        .bind(i32::try_from(index).expect("index"))
        .fetch_one(&mut *tx)
        .await
        .expect("memory row");
        ids.push(id);
    }
    sqlx::query(
        "INSERT INTO memory_record_exclusion
             (tenant_id, record_kind, record_id, reason)
         VALUES ($1, 'work_package_memory', $2, 'superseded by a later claim')",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(ids[1])
    .execute(&mut *tx)
    .await
    .expect("exclude the stale memory row");
    tx.commit().await.expect("commit");

    let long_query = format!("{} overflow", "q".repeat(2_100));
    create_recipe(&running, "reconstruct_probe", &long_query).await;

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let run_id: Uuid = sqlx::query_scalar(
        "INSERT INTO run
             (tenant_id, project_id, card_id, capability_id, capability_agent_id, status)
         VALUES ($1, $2, $3, $4, $5, 'succeeded') RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(Uuid::parse_str(&project).expect("project"))
    .bind(Uuid::parse_str(&card).expect("card"))
    .bind(capability)
    .bind(agent)
    .fetch_one(&mut *tx)
    .await
    .expect("run");
    tx.commit().await.expect("commit");

    let compiled = conveyor_actions::prompt::compile_for_run_with_manifest(
        &pg.runtime,
        seeded.tenant,
        run_id,
        None,
        "reconstruct_probe@1",
        None,
    )
    .await
    .expect("compile with manifest");
    let manifest = compiled.manifest;
    assert!(
        !manifest.reconstructable,
        "missing entries make the manifest non-reconstructable: {:?}",
        manifest.missing
    );
    assert_eq!(manifest.missing.len(), 2, "{:?}", manifest.missing);
    for expected in [
        "knowledge_query_truncated".to_owned(),
        format!("memory_truncated:{}", ids[2]),
    ] {
        assert!(
            manifest.missing.iter().any(|missing| missing == &expected),
            "missing {expected:?} in {:?}",
            manifest.missing
        );
    }
    assert!(
        !manifest
            .missing
            .iter()
            .any(|missing| missing.contains(&ids[1].to_string())),
        "a policy exclusion is not a missing input: {:?}",
        manifest.missing
    );
    let entries = manifest.entries.as_array().expect("entries");
    assert!(
        entries.iter().any(|entry| entry["kind"] == "knowledge"
            && entry["id"] == "query"
            && entry["decision"] == "truncated"),
        "the truncated query is recorded as an entry: {entries:?}"
    );
    let excluded_entry = entries
        .iter()
        .find(|entry| entry["id"] == ids[1].to_string())
        .unwrap_or_else(|| panic!("the excluded memory entry is kept: {entries:?}"));
    assert_eq!(excluded_entry["decision"], "excluded", "{excluded_entry}");
    assert_eq!(
        excluded_entry["reason"], "superseded by a later claim",
        "{excluded_entry}"
    );
}

/// Ordinary policy exclusions (kind filter, recall exclusion, expiry) stay in the manifest with
/// their decisions and reasons but do not make an otherwise complete compile non-reconstructable.
#[tokio::test]
async fn context_manifest_stays_reconstructable_for_policy_exclusions() {
    let (pg, seeded, running) = fixture().await;
    let (project, _board, _lane, card) = board_lane_card(&running).await;
    let (capability, agent) = seed_agent(&pg, &seeded, "policy_probe@1", "router/medium").await;

    let (status, body) = running
        .invoke(
            "prompt_recipes.create",
            TOKEN,
            json!({
                "key": "policy_probe",
                "title": "Policy probe",
                "sections": [
                    {"position": 1, "source_kind": "system", "required": true,
                     "template": "Policy probe system."},
                    {"position": 2, "source_kind": "memory",
                     "selector": {"kinds": ["fact"], "limit": 8, "include_digest": false}},
                    {"position": 3, "source_kind": "project_card"}
                ]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": "policy_probe", "version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let rows: Vec<(Uuid, String)> = sqlx::query_as(
        "INSERT INTO work_package_memory
             (tenant_id, project_id, card_id, capability_id, kind, source, body, meta,
              created_at, valid_until)
         VALUES
             ($1, $2, $3, $4, 'fact', 'human', 'active fact', '{}', now(), NULL),
             ($1, $2, $3, $4, 'decision', 'human', 'filtered claim', '{}',
              now() - interval '1 minute', NULL),
             ($1, $2, $3, $4, 'fact', 'human', 'excluded claim', '{}',
              now() - interval '2 minutes', NULL),
             ($1, $2, $3, $4, 'fact', 'human', 'expired claim', '{}',
              now() - interval '3 minutes', now() - interval '1 hour')
         RETURNING id, body",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(Uuid::parse_str(&project).expect("project"))
    .bind(Uuid::parse_str(&card).expect("card"))
    .bind(capability)
    .fetch_all(&mut *tx)
    .await
    .expect("memory rows");
    let excluded_id = rows
        .iter()
        .find(|(_, body)| body == "excluded claim")
        .map(|(id, _)| *id)
        .expect("excluded row id");
    sqlx::query(
        "INSERT INTO memory_record_exclusion
             (tenant_id, record_kind, record_id, reason)
         VALUES ($1, 'work_package_memory', $2, 'no longer trusted')",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(excluded_id)
    .execute(&mut *tx)
    .await
    .expect("exclude the memory row");
    let run_id: Uuid = sqlx::query_scalar(
        "INSERT INTO run
             (tenant_id, project_id, card_id, capability_id, capability_agent_id, status)
         VALUES ($1, $2, $3, $4, $5, 'succeeded') RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(Uuid::parse_str(&project).expect("project"))
    .bind(Uuid::parse_str(&card).expect("card"))
    .bind(capability)
    .bind(agent)
    .fetch_one(&mut *tx)
    .await
    .expect("run");
    tx.commit().await.expect("commit");

    let compiled = conveyor_actions::prompt::compile_for_run_with_manifest(
        &pg.runtime,
        seeded.tenant,
        run_id,
        None,
        "policy_probe@1",
        None,
    )
    .await
    .expect("compile with manifest");
    let manifest = compiled.manifest;
    assert!(
        manifest.reconstructable,
        "policy exclusions are not missing inputs: {:?}",
        manifest.missing
    );
    assert!(manifest.missing.is_empty(), "{:?}", manifest.missing);
    let entries = manifest.entries.as_array().expect("entries");
    for code in ["kind_filter", "excluded_from_recall", "expired"] {
        assert!(
            entries
                .iter()
                .any(|entry| entry["decision"] == "excluded" && entry["code"] == code),
            "the policy exclusion {code:?} is recorded as a manifest entry: {entries:?}"
        );
    }
}

/// Prior-step truncation: when the memory selector's `step_limit` omits eligible prior steps,
/// the manifest is not reconstructable and names the omission beside the store's `step_limit`
/// entry; a selector that keeps every prior step stays reconstructable.
#[tokio::test]
async fn context_manifest_records_prior_step_limit_truncation() {
    let (pg, seeded, running) = fixture().await;
    let (project, _board, _lane, card) = board_lane_card(&running).await;
    let (capability, agent) = seed_agent(&pg, &seeded, "step_limit_probe@1", "router/medium").await;

    for (key, step_limit) in [("step_limit_probe", 1_u32), ("step_limit_control", 8_u32)] {
        let (status, body) = running
            .invoke(
                "prompt_recipes.create",
                TOKEN,
                json!({
                    "key": key,
                    "title": "Step limit probe",
                    "sections": [
                        {"position": 1, "source_kind": "system", "required": true,
                         "template": "Step limit probe system."},
                        {"position": 2, "source_kind": "memory",
                         "selector": {
                             "limit": 1,
                             "include_digest": false,
                             "include_steps": true,
                             "step_limit": step_limit
                         }},
                        {"position": 3, "source_kind": "project_card"}
                    ]
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "{body}");
        let (status, body) = running
            .invoke(
                "prompt_recipes.activate",
                TOKEN,
                json!({"key": key, "version": 1}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{body}");
    }

    // Two terminal prior steps and the running current step: with `step_limit: 1` the older
    // prior step is omitted by the selector.
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let run_id: Uuid = sqlx::query_scalar(
        "INSERT INTO run
             (tenant_id, project_id, card_id, capability_id, capability_agent_id, status)
         VALUES ($1, $2, $3, $4, $5, 'running') RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(Uuid::parse_str(&project).expect("project"))
    .bind(Uuid::parse_str(&card).expect("card"))
    .bind(capability)
    .bind(agent)
    .fetch_one(&mut *tx)
    .await
    .expect("run");
    for (position, step_text) in [(1_i32, "prior step one"), (2_i32, "prior step two")] {
        sqlx::query(
            "INSERT INTO run_step
                 (tenant_id, run_id, position, attempt, action, status, input, output)
             VALUES ($1, $2, $3, 1, 'agent.run', 'succeeded', '{}'::jsonb, $4)",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(run_id)
        .bind(position)
        .bind(json!({"text": step_text}))
        .execute(&mut *tx)
        .await
        .expect("insert prior step");
    }
    let current_step: Uuid = sqlx::query_scalar(
        "INSERT INTO run_step
             (tenant_id, run_id, position, attempt, action, status, input, output)
         VALUES ($1, $2, 3, 1, 'agent.run', 'running', '{}'::jsonb, '{}'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(run_id)
    .fetch_one(&mut *tx)
    .await
    .expect("current step");
    tx.commit().await.expect("commit");

    let truncated = conveyor_actions::prompt::compile_for_run_with_manifest(
        &pg.runtime,
        seeded.tenant,
        run_id,
        Some(current_step),
        "step_limit_probe@1",
        None,
    )
    .await
    .expect("compile with manifest");
    let manifest = truncated.manifest;
    assert!(
        !manifest.reconstructable,
        "an omitted prior step makes the manifest non-reconstructable: {:?}",
        manifest.missing
    );
    assert_eq!(
        manifest.missing,
        vec!["prior_steps_step_limit".to_owned()],
        "the step_limit omission is named in missing"
    );
    let entries = manifest.entries.as_array().expect("entries");
    let capped = entries
        .iter()
        .find(|entry| entry["kind"] == "step" && entry["decision"] == "truncated")
        .unwrap_or_else(|| panic!("the step_limit entry is recorded: {entries:?}"));
    assert_eq!(capped["code"], "step_limit", "{capped}");
    assert_eq!(capped["reason"], "step_limit", "{capped}");
    assert_eq!(capped["step_limit"], json!(1), "{capped}");
    assert_eq!(capped["omitted"], json!(1), "{capped}");
    assert_eq!(
        capped["budget"],
        json!({"unit": "steps", "limit": 1, "used": 1}),
        "{capped}"
    );
    assert!(
        truncated.prompt.text.contains("prior step two"),
        "the newest prior step renders: {}",
        truncated.prompt.text
    );
    assert!(
        !truncated.prompt.text.contains("prior step one"),
        "the omitted prior step stays out of the prompt: {}",
        truncated.prompt.text
    );

    let complete = conveyor_actions::prompt::compile_for_run_with_manifest(
        &pg.runtime,
        seeded.tenant,
        run_id,
        Some(current_step),
        "step_limit_control@1",
        None,
    )
    .await
    .expect("compile with manifest");
    assert!(
        complete.manifest.reconstructable,
        "a step_limit that keeps every prior step stays reconstructable: {:?}",
        complete.manifest.missing
    );
    assert!(
        complete.manifest.missing.is_empty(),
        "{:?}",
        complete.manifest.missing
    );
    let entries = complete.manifest.entries.as_array().expect("entries");
    let included = entries
        .iter()
        .filter(|entry| entry["kind"] == "step" && entry["decision"] == "included")
        .count();
    assert_eq!(included, 2, "both prior steps are included: {entries:?}");
    assert!(
        !entries
            .iter()
            .any(|entry| entry["kind"] == "step" && entry["decision"] == "truncated"),
        "no truncation entry when the step limit is not exceeded: {entries:?}"
    );
}

/// Knowledge retrieval truncates the combined hits to `top_k`; the manifest names the dropped
/// hits and records the truncation as a missing input instead of dropping them silently.
#[tokio::test]
async fn context_manifest_records_knowledge_hit_truncation() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (project, _board, _lane, card) = board_lane_card(&running).await;
    let (capability, agent) = seed_agent(&pg, &seeded, "truncation_probe@1", "router/medium").await;

    let (status, body) = running
        .invoke(
            "secrets.create",
            TOKEN,
            json!({"name": "strata_rag.token", "value": "test-token-not-a-credential"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let results: Vec<Value> = (1..=6)
        .map(|n| json!({"id": format!("hit-{n}"), "text": format!("passage number {n}")}))
        .collect();
    let base = strata_hits_stub(results).await;
    support::set_env("CONVEYOR_EXTERNAL_STRATA_RAG_URL", &base);
    // create_recipe sets knowledge top_k = 4.
    create_recipe(&running, "truncation_probe", "the header").await;

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let run_id: Uuid = sqlx::query_scalar(
        "INSERT INTO run
             (tenant_id, project_id, card_id, capability_id, capability_agent_id, status)
         VALUES ($1, $2, $3, $4, $5, 'succeeded') RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(Uuid::parse_str(&project).expect("project"))
    .bind(Uuid::parse_str(&card).expect("card"))
    .bind(capability)
    .bind(agent)
    .fetch_one(&mut *tx)
    .await
    .expect("run");
    tx.commit().await.expect("commit");

    let compiled = conveyor_actions::prompt::compile_for_run_with_manifest(
        &pg.runtime,
        seeded.tenant,
        run_id,
        None,
        "truncation_probe@1",
        None,
    )
    .await
    .expect("compile with manifest");
    let manifest = compiled.manifest;
    assert!(
        manifest
            .missing
            .iter()
            .any(|missing| missing == "knowledge_hits_truncated"),
        "the dropped knowledge hits are named in missing: {:?}",
        manifest.missing
    );
    assert!(
        !manifest.reconstructable,
        "truncated hits are not reconstructable"
    );
    let entries = manifest.entries.as_array().expect("entries");
    let truncated = entries
        .iter()
        .find(|entry| entry["kind"] == "knowledge" && entry["code"] == "knowledge_hits_truncated")
        .unwrap_or_else(|| panic!("the hit truncation is recorded as an entry: {entries:?}"));
    assert_eq!(truncated["decision"], "truncated", "{truncated}");
    assert_eq!(truncated["omitted"], 2, "{truncated}");
    assert_eq!(
        truncated["budget"],
        json!({"unit": "hits", "limit": 4, "used": 4}),
        "{truncated}"
    );
    assert!(
        compiled.prompt.text.contains("passage number 4"),
        "the top_k ranked hits stay in the prompt: {}",
        compiled.prompt.text
    );
    assert!(
        !compiled.prompt.text.contains("passage number 5"),
        "hits past top_k stay out of the prompt: {}",
        compiled.prompt.text
    );
}

/// Unit 7 + Unit 6 — the context manifest records the rendered block layout, the cache-hostile
/// verdict, the effective context budget and the context-call correlation id; memory is not
/// selected (or recorded) when the recipe has no Memory section.
#[tokio::test]
async fn context_manifest_records_layout_cache_hostile_budget_and_gates_memory() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (router, _prompts) = stub_router().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    let (project, _board, _lane, card) = board_lane_card(&running).await;

    let (status, body) = running
        .invoke(
            "prompt_recipes.create",
            TOKEN,
            json!({
                "key": "layout_probe",
                "title": "Layout probe",
                "sections": [
                    {"position": 1, "source_kind": "system", "required": true,
                     "template": "Write a short layout test note."},
                    {"position": 2, "source_kind": "process"},
                    {"position": 3, "source_kind": "capability"},
                    {"position": 4, "source_kind": "role"},
                    {"position": 5, "source_kind": "project_card"}
                ]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": "layout_probe", "version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let (capability, agent) = seed_agent(&pg, &seeded, "layout_probe@1", "router/medium").await;
    // A long declared role is the stable tail after the volatile Process block.
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    sqlx::query("UPDATE capability_agent SET params = $1::jsonb WHERE tenant_id = $2 AND id = $3")
        .bind(json!({"role": "r".repeat(1200)}))
        .bind(seeded.tenant.as_uuid())
        .bind(agent)
        .execute(&mut *tx)
        .await
        .expect("role params");
    // A card memory row: the recipe has no Memory section, so it must not be selected.
    sqlx::query(
        "INSERT INTO work_package_memory
             (tenant_id, project_id, card_id, capability_id, kind, source, body, meta)
         VALUES ($1, $2, $3, $4, 'fact', 'human', 'a memory row the recipe never renders', '{}')",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(Uuid::parse_str(&project).expect("project id"))
    .bind(Uuid::parse_str(&card).expect("card id"))
    .bind(capability)
    .execute(&mut *tx)
    .await
    .expect("memory row");
    tx.commit().await.expect("commit");

    let (job, release) = seed_job(&pg, &seeded, "layout_job", "layout_probe@1").await;
    let binding = bind(&pg, &seeded, job, release, agent, capability).await;
    let (status, created) = running
        .invoke(
            "runs.create",
            TOKEN,
            json!({"card_id": card, "job_binding_id": binding}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let run_id = Uuid::parse_str(&text(output(&created), "id")).expect("run id");
    conveyor_actions::executor::execute_run(&pg.runtime, seeded.tenant, APP_KEY, run_id)
        .await
        .expect("run.execute");
    let run_status: String = scalar(
        &pg,
        seeded.tenant,
        "SELECT status FROM run WHERE tenant_id = $1 AND id = $2",
        run_id,
    )
    .await;
    assert_eq!(run_status, "succeeded", "the internal_agent run completes");

    let (status, body) = running
        .invoke(
            "runs.context_get",
            TOKEN,
            json!({"id": run_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let manifest = output(&body);
    let calls = manifest["calls"].as_array().expect("calls");
    assert_eq!(calls.len(), 1, "{manifest}");
    let call = &calls[0];
    let budget = &call["budget"];
    let blocks = budget["blocks"].as_array().expect("blocks");
    let sources: Vec<&str> = blocks
        .iter()
        .filter_map(|block| block["source"].as_str())
        .collect();
    assert_eq!(
        sources,
        ["system", "process", "capability", "role", "project_card"]
    );
    assert!(
        blocks
            .iter()
            .any(|block| block["source"] == "process" && block["volatile"] == true),
        "the Process block is volatile when a step is executing: {budget}"
    );
    assert!(
        blocks
            .iter()
            .any(|block| block["source"] == "role" && block["volatile"] == false),
        "Role is stable: {budget}"
    );
    let hostile = &budget["cache_hostile"];
    assert_eq!(
        hostile["source"], "process",
        "a volatile Process before a long stable Role is cache-hostile: {budget}"
    );
    assert!(
        hostile["tail_chars"]
            .as_u64()
            .is_some_and(|tail| tail >= 1024),
        "{budget}"
    );
    assert_eq!(budget["context_budget_chars"], 60_000, "{budget}");
    assert!(
        budget["compiled_prompt_chars"].as_u64().is_some(),
        "{budget}"
    );
    assert!(
        budget["memory_limit"].is_null(),
        "no Memory section: {budget}"
    );
    assert_eq!(call["eligible_memory"].as_array().map(Vec::len), Some(0));
    assert!(
        call["entries"]
            .as_array()
            .is_some_and(|entries| entries.iter().all(|entry| entry["kind"] != "memory")),
        "memory is not materialized into the manifest: {call}"
    );
    assert_eq!(call["reconstructable"], true, "{call}");

    // The context-call id is the correlation id the model call carried.
    let call_id = call["id"].as_str().expect("call id");
    let correlation: Option<String> = sqlx::query_scalar(
        "SELECT correlation_id FROM inference_call
          WHERE tenant_id = $1 AND run_id = $2
          ORDER BY created_at LIMIT 1",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(run_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("inference call correlation");
    let expected = format!("run:{run_id}:context_call:{call_id}");
    assert_eq!(correlation.as_deref(), Some(expected.as_str()));
}
