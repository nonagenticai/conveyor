//! conveyor#2671 — the knowledge workbench's three recorded read models.
//!
//! U4.1: an internal_agent run records the compiled context manifest at call time; `runs.context_get`
//!       returns the included and excluded entries with reason and budget, `prompt_sha256`, and
//!       never the compiled prompt text.
//! U4.2: `memory.record_get` returns both the original and its successor, and the exclusion reason.
//! U4.3: an imported source that nobody reviewed or published reports only imported/extracted.

mod support;

use std::sync::{Arc, Mutex};

use axum::Json;
use axum::routing::get;
use conveyor_domain::TenantId;
use conveyor_domain::executor::ExecutorKind;
use conveyor_store::begin_scoped;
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
    support::set_env("CONVEYOR_EXTERNAL_INFERENCE_URL", &router);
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
            json!({"name": "inference.token", "value": "test-inference-token"}),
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

/// U4.1 reconstruction honesty — memory entries excluded or truncated by policy and a knowledge
/// query capped at 2,000 characters make the manifest non-reconstructable and are named in
/// `missing`.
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
    assert_eq!(manifest.missing.len(), 3, "{:?}", manifest.missing);
    for expected in [
        "knowledge_query_truncated".to_owned(),
        format!("memory_excluded:{}", ids[1]),
        format!("memory_truncated:{}", ids[2]),
    ] {
        assert!(
            manifest.missing.iter().any(|missing| missing == &expected),
            "missing {expected:?} in {:?}",
            manifest.missing
        );
    }
    let entries = manifest.entries.as_array().expect("entries");
    assert!(
        entries.iter().any(|entry| entry["kind"] == "knowledge"
            && entry["id"] == "query"
            && entry["decision"] == "truncated"),
        "the truncated query is recorded as an entry: {entries:?}"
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

/// Unit 7 + Unit 6 — the context manifest records the rendered block layout, the cache-hostile
/// verdict, the effective context budget and the context-call correlation id; memory is not
/// selected (or recorded) when the recipe has no Memory section.
#[tokio::test]
async fn context_manifest_records_layout_cache_hostile_budget_and_gates_memory() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (router, _prompts) = stub_router().await;
    support::set_env("CONVEYOR_EXTERNAL_INFERENCE_URL", &router);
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
