//! SPEC_V2 §7.7 — prompt preparation over the real compile surfaces.
//!
//! The manifest records per-part budgets and the preparation decisions without carrying any
//! prompt text; a deterministic recipe prunes under its authored part ceiling; and an authored
//! `prompt_prepare` laya policy whose answer is `refuse` refuses the compile with the
//! `prompt_prepare_refused` field error.

use crate::support;

use axum::Json;
use axum::routing::get;
use conveyor_actions::prompt::{
    PromptError, compile_for_audit_with_manifest, compile_for_run_with_manifest,
};
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const SYSTEM_TEMPLATE: &str = "You answer from the pinned knowledge.";
const LEAF: &str = "0195f48b-d000-7000-8000-0000000000aa";

/// Serialises tests that set process-wide environment values (`CONVEYOR_EXTERNAL_STRATA_RAG_URL`
/// and the loopback probe hatch).
static ENV_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn create_recipe(running: &support::Running, body: Value) -> Value {
    let (status, response) = running
        .invoke("prompt_recipes.create", TOKEN, body, None, None, None)
        .await;
    assert_eq!(status, 201, "{response}");
    output(&response).clone()
}

async fn activate(running: &support::Running, key: &str) {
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

async fn board_lane_card(running: &support::Running) -> (String, String, String) {
    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({"title": format!("Prompt prepare {}", Uuid::now_v7().simple()), "project_type_code": "delivery"}),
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
    (project_id, board_id, text(output(&created), "id"))
}

async fn seed_capability(pg: &support::Pg, seeded: &support::Seeded) -> (Uuid, Uuid) {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let (capability_id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, 'cap.prompt_prepare', 'Prompt prepare', 'active') RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("insert capability");
    let (agent_id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, process_key, status, model_ref, prompt_ref,
              params, allowed_actions, max_iterations, timeout_secs)
         VALUES ($1, $2, 'agent', 'process_agent', 'prompt-prepare', 'active',
                 'resolved-model', 'agent@1', '{\"role\": \"researcher\"}'::jsonb,
                 ARRAY['workflows.list'], 3, 60)
         RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(capability_id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert executor");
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

/// The one `strata_rag` path the compiler uses: pack leaves, then the query.
async fn strata_stub() -> String {
    let app = axum::Router::new()
        .route(
            "/api/platform/packs/{key}/{version}/stores",
            get(|| async { Json(json!({"stores": [{"kind": "leaf", "id": LEAF}]})) }),
        )
        .route(
            "/api/query",
            axum::routing::post(|| async {
                Json(json!({
                    "results": [
                        {"id": "hit-1", "text": "the pinned knowledge"},
                        {"id": "hit-2", "text": "the second passage"}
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

async fn seed_run_with_prior_step(
    pg: &support::Pg,
    seeded: &support::Seeded,
    project: &str,
    card: &str,
    capability: Uuid,
    agent: Uuid,
    prior_text: &str,
) -> (Uuid, Uuid) {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let (run_id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO run
             (tenant_id, card_id, project_id, status, capability_id, capability_agent_id, inputs)
         VALUES ($1, $2, $3, 'running', $4, $5, '{}')
         RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(Uuid::parse_str(card).expect("card"))
    .bind(Uuid::parse_str(project).expect("project"))
    .bind(capability)
    .bind(agent)
    .fetch_one(&mut *tx)
    .await
    .expect("insert run");
    sqlx::query(
        "INSERT INTO run_step
             (tenant_id, run_id, position, attempt, action, status, input, output)
         VALUES ($1, $2, 1, 1, 'agent.run', 'succeeded', '{}'::jsonb, $3)",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(run_id)
    .bind(json!({"text": prior_text}))
    .execute(&mut *tx)
    .await
    .expect("insert prior step");
    let current_step: Uuid = sqlx::query_scalar(
        "INSERT INTO run_step
             (tenant_id, run_id, position, attempt, action, status, input, output)
         VALUES ($1, $2, 2, 1, 'agent.run', 'running', '{}'::jsonb, '{}'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(run_id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert current step");
    tx.commit().await.expect("commit");
    (run_id, current_step)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn recipe_create_and_get_echo_the_prepare_policy() {
    let (pg, running, seeded) = fixture().await;

    let expected = json!({
        "mode": "deterministic",
        "compact": false,
        "laya": true,
        "max_compactions": 0,
        "knowledge_budget_chars": null,
        "procedure_budget_chars": null,
        "context_budget_chars": null,
    });
    let created = create_recipe(
        &running,
        json!({
            "key": "prep_echo",
            "title": "Prepare echo",
            "prepare": {"mode": "deterministic", "compact": false, "max_compactions": 0},
            "sections": [{
                "position": 1,
                "source_kind": "system",
                "required": true,
                "template": "You are the tenant's agent."
            }]
        }),
    )
    .await;
    assert_eq!(created["prepare"], expected, "{created}");

    let (status, body) = running
        .invoke(
            "prompt_recipes.get",
            TOKEN,
            json!({"key": "prep_echo", "version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["prepare"], expected, "{body}");

    activate(&running, "prep_echo").await;
    let (status, body) = running
        .invoke(
            "prompt_recipes.get",
            TOKEN,
            json!({"key": "prep_echo"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["prepare"], expected, "{body}");

    let stored: Value = sqlx::query_scalar(
        "SELECT prepare FROM prompt
          WHERE tenant_id = $1 AND key = 'prep_echo' AND version = 1",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the stored prepare policy");
    assert_eq!(stored["mode"], "deterministic");
    assert_eq!(stored["compact"], false);
    assert_eq!(stored["max_compactions"], 0);

    // An invalid policy is refused at create and writes no row.
    let (status, body) = running
        .invoke(
            "prompt_recipes.create",
            TOKEN,
            json!({
                "key": "prep_bad",
                "title": "Prepare bad",
                "prepare": {"mode": "bogus"},
                "sections": [{
                    "position": 1,
                    "source_kind": "system",
                    "required": true,
                    "template": "You are the tenant's agent."
                }]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(
        body["errors"]
            .as_array()
            .is_some_and(|rows| rows.iter().any(|row| row["detail"]
                .as_str()
                .is_some_and(|detail| detail.contains("deterministic or auto")))),
        "{body}"
    );
    let rows: i64 =
        sqlx::query_scalar("SELECT count(*) FROM prompt WHERE tenant_id = $1 AND key = 'prep_bad'")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count refused recipes");
    assert_eq!(rows, 0);
}

/// @verify=PMP.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_deterministic_recipe_records_parts_preparation_and_prunes_knowledge() {
    let _guard = ENV_LOCK.lock().await;
    let (pg, running, seeded) = fixture().await;
    let (project, _board, card) = board_lane_card(&running).await;
    let (capability, agent) = seed_capability(&pg, &seeded).await;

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
    support::set_env("CONVEYOR_EXTERNAL_STRATA_RAG_URL", &strata_stub().await);

    let created = create_recipe(
        &running,
        json!({
            "key": "prep_manifest",
            "title": "Prepare manifest",
            "prepare": {"mode": "deterministic", "knowledge_budget_chars": 75},
            "sections": [
                {"position": 1, "source_kind": "system", "required": true,
                 "template": SYSTEM_TEMPLATE},
                {"position": 2, "source_kind": "knowledge",
                 "selector": {"query": "the header", "top_k": 4}},
                {"position": 3, "source_kind": "memory", "selector": {"limit": 8}},
                {"position": 4, "source_kind": "project_card"}
            ]
        }),
    )
    .await;
    assert_eq!(created["prepare"]["mode"], "deterministic");
    assert_eq!(created["prepare"]["knowledge_budget_chars"], 75);
    activate(&running, "prep_manifest").await;

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    for (kind, body) in [
        ("fact", "the header regressed before"),
        ("decision", "we chose a CSS fix"),
    ] {
        sqlx::query(
            "INSERT INTO work_package_memory
                 (tenant_id, project_id, card_id, capability_id, kind, source, body, meta)
             VALUES ($1, $2, $3, $4, $5, 'human', $6, '{}')",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(Uuid::parse_str(&project).expect("project"))
        .bind(Uuid::parse_str(&card).expect("card"))
        .bind(capability)
        .bind(kind)
        .bind(body)
        .execute(&mut *tx)
        .await
        .expect("insert memory");
    }
    tx.commit().await.expect("commit");

    let (run_id, current_step) = seed_run_with_prior_step(
        &pg,
        &seeded,
        &project,
        &card,
        capability,
        agent,
        "the draft plan",
    )
    .await;

    let compiled = compile_for_run_with_manifest(
        &pg.runtime,
        seeded.tenant,
        run_id,
        Some(current_step),
        "prep_manifest@1",
        None,
    )
    .await
    .expect("compile");

    let budget = &compiled.manifest.budget;
    let parts = budget["parts"]
        .as_array()
        .expect("manifest budget.parts is an array");
    assert_eq!(parts.len(), 3, "three parts: {parts:?}");
    let names: Vec<&str> = parts
        .iter()
        .map(|part| part["part"].as_str().expect("part name"))
        .collect();
    assert_eq!(names, ["procedure", "knowledge", "context"]);
    for part in parts {
        for key in [
            "part",
            "source_kinds",
            "before_chars",
            "after_chars",
            "budget_chars",
            "pruned",
            "over_budget",
            "compacted",
        ] {
            assert!(part.get(key).is_some(), "part lacks {key}: {part}");
        }
    }

    let procedure = parts
        .iter()
        .find(|part| part["part"] == "procedure")
        .expect("procedure part");
    assert_eq!(procedure["source_kinds"], json!(["system"]));
    assert_eq!(procedure["budget_chars"], Value::Null);
    assert_eq!(
        procedure["before_chars"], 53,
        "the procedure part is the system heading plus the template"
    );
    assert_eq!(procedure["after_chars"], 53);
    assert_eq!(procedure["pruned"], 0);
    assert_eq!(procedure["over_budget"], false);
    assert_eq!(procedure["compacted"], false);

    let knowledge = parts
        .iter()
        .find(|part| part["part"] == "knowledge")
        .expect("knowledge part");
    assert_eq!(knowledge["source_kinds"], json!(["knowledge"]));
    assert_eq!(knowledge["budget_chars"], 75);
    assert_eq!(knowledge["before_chars"], 87, "two hits render 87 chars");
    assert_eq!(knowledge["after_chars"], 59, "one hit renders 59 chars");
    assert_eq!(knowledge["pruned"], 1);
    assert_eq!(knowledge["over_budget"], false);
    assert_eq!(knowledge["compacted"], false);

    let context = parts
        .iter()
        .find(|part| part["part"] == "context")
        .expect("context part");
    assert_eq!(context["source_kinds"], json!(["memory", "project_card"]));
    assert_eq!(context["budget_chars"], Value::Null);
    assert_eq!(context["pruned"], 0);
    assert_eq!(context["over_budget"], false);
    assert_eq!(context["after_chars"], context["before_chars"]);
    assert!(context["before_chars"].as_u64().expect("chars") > 0);

    let preparation = &budget["preparation"];
    assert_eq!(
        preparation["policy"],
        json!({
            "mode": "deterministic",
            "compact": true,
            "laya": true,
            "max_compactions": 2,
            "knowledge_budget_chars": 75,
            "procedure_budget_chars": null,
            "context_budget_chars": null,
        })
    );
    assert_eq!(preparation["over_budget"], json!([]));
    let decisions = preparation["decisions"]
        .as_array()
        .expect("decisions array");
    assert!(
        decisions.iter().all(|decision| decision["step"] != "laya"),
        "deterministic mode makes no laya decision: {decisions:?}"
    );
    for part in ["procedure", "knowledge", "context"] {
        assert!(
            decisions.iter().any(|decision| {
                decision["part"] == part
                    && decision["step"] == "validate"
                    && decision["decision"] == "validated"
            }),
            "validate decision for {part}: {decisions:?}"
        );
    }
    let prune = decisions
        .iter()
        .find(|decision| decision["part"] == "knowledge" && decision["step"] == "prune")
        .expect("knowledge prune decision");
    assert_eq!(prune["decision"], "pruned");
    assert_eq!(prune["reason_code"], "budget");
    assert_eq!(prune["before_chars"], 87);
    assert_eq!(prune["after_chars"], 59);
    assert_eq!(prune["pruned_count"], 1);
    assert_eq!(prune["dropped_ids"], json!(["knowledge:hit-2"]));
    assert_eq!(prune["kept_ids"], json!(["knowledge:hit-1"]));

    assert!(
        compiled
            .prompt
            .text
            .contains("- hit-1: the pinned knowledge"),
        "{}",
        compiled.prompt.text
    );
    assert!(!compiled.prompt.text.contains("hit-2"));
    assert!(!compiled.prompt.text.contains("the second passage"));
    assert!(compiled.prompt.text.contains("the header regressed before"));

    // The manifest records decisions, ids and sizes — never the prompt or item text.
    let manifest_text = format!(
        "{}\n{}\n{}\n{}\n{}",
        compiled.manifest.eligible_sources,
        compiled.manifest.eligible_memory,
        compiled.manifest.entries,
        compiled.manifest.policy,
        compiled.manifest.budget,
    );
    assert!(
        !manifest_text.contains(&compiled.prompt.text),
        "the manifest must not carry the compiled prompt text"
    );
    for secret in [
        SYSTEM_TEMPLATE,
        "the pinned knowledge",
        "the second passage",
        "the header regressed before",
        "the draft plan",
        "## Instructions",
        "## Knowledge",
    ] {
        assert!(
            !manifest_text.contains(secret),
            "manifest leaked prompt text {secret:?}: {manifest_text}"
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn audit_system_only_recipe_compiles_with_procedure_parts_and_skips_laya_without_policy() {
    let (pg, running, seeded) = fixture().await;
    create_recipe(
        &running,
        json!({
            "key": "prep_audit",
            "title": "Prepare audit",
            "sections": [{
                "position": 1,
                "source_kind": "system",
                "required": true,
                "template": "You audit prompts."
            }]
        }),
    )
    .await;
    activate(&running, "prep_audit").await;

    let compiled = compile_for_audit_with_manifest(&pg.runtime, seeded.tenant, "prep_audit@1")
        .await
        .expect("a system-only recipe compiles through the audit path");
    assert_eq!(compiled.prompt.text, "## Instructions\nYou audit prompts.");

    let budget = &compiled.manifest.budget;
    let parts = budget["parts"]
        .as_array()
        .expect("manifest budget.parts is an array");
    assert_eq!(parts.len(), 1, "only the procedure part: {parts:?}");
    let procedure = &parts[0];
    assert_eq!(procedure["part"], "procedure");
    assert_eq!(procedure["source_kinds"], json!(["system"]));
    assert_eq!(
        procedure["before_chars"],
        compiled.prompt.text.chars().count()
    );
    assert_eq!(procedure["after_chars"], procedure["before_chars"]);
    assert_eq!(procedure["budget_chars"], Value::Null);
    assert_eq!(procedure["pruned"], 0);
    assert_eq!(procedure["over_budget"], false);
    assert_eq!(procedure["compacted"], false);

    let preparation = &budget["preparation"];
    assert_eq!(preparation["policy"]["mode"], "auto");
    assert_eq!(preparation["over_budget"], json!([]));
    let decisions = preparation["decisions"]
        .as_array()
        .expect("decisions array");
    assert!(
        decisions
            .iter()
            .any(|decision| decision["part"] == "procedure"
                && decision["step"] == "validate"
                && decision["decision"] == "validated")
    );
    assert!(
        decisions
            .iter()
            .any(|decision| decision["part"] == "procedure"
                && decision["step"] == "laya"
                && decision["decision"] == "skipped"
                && decision["reason_code"] == "laya_no_policy"),
        "no authored policy skips laya with laya_no_policy: {decisions:?}"
    );

    let manifest_text = format!(
        "{}\n{}\n{}\n{}\n{}",
        compiled.manifest.eligible_sources,
        compiled.manifest.eligible_memory,
        compiled.manifest.entries,
        compiled.manifest.policy,
        compiled.manifest.budget,
    );
    assert!(!manifest_text.contains("You audit prompts."));
    assert!(!manifest_text.contains("## Instructions"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_laya_refuse_decision_refuses_the_compile_with_prompt_prepare_refused() {
    let _guard = ENV_LOCK.lock().await;
    let (pg, running, seeded) = fixture().await;

    let (status, body) = running
        .invoke(
            "laya_configs.create",
            TOKEN,
            json!({"model_ref": "jev-latest", "timeout_ms": 2500}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    let (status, body) = running
        .invoke(
            "decision_policies.create",
            TOKEN,
            json!({
                "kind": "prompt_prepare",
                "threshold": 0.8,
                "fail_policy": "closed",
                "action": "block"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    let (status, created) = running
        .invoke(
            "decision_options.create",
            TOKEN,
            json!({
                "kind": "prompt_prepare",
                "options": [
                    {"key": "sufficient", "label": "Sufficient",
                     "criteria": "the prepared parts are sufficient"},
                    {"key": "refuse", "label": "Refuse",
                     "criteria": "refuse the prepared prompt"}
                ]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let set_id = text(output(&created), "id");
    let (status, published) = running
        .invoke(
            "decision_options.publish",
            TOKEN,
            json!({"id": set_id}),
            Some("1"),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{published}");

    let stub = support::LayaStub::start(json!({
        "answers": {"decision": {"choice": "refuse", "confidence": 0.95}}
    }))
    .await;
    support::register_service_endpoint(&pg, seeded.tenant, "decision_model", &stub.base, None)
        .await;
    support::seal_tenant_secret(
        &pg,
        seeded.tenant,
        "decision_model.token",
        "test-laya-token",
    )
    .await;

    create_recipe(
        &running,
        json!({
            "key": "laya_refuse",
            "title": "Laya refuse",
            "sections": [{
                "position": 1,
                "source_kind": "system",
                "required": true,
                "template": "You audit prompts."
            }]
        }),
    )
    .await;
    activate(&running, "laya_refuse").await;

    let refused = compile_for_audit_with_manifest(&pg.runtime, seeded.tenant, "laya_refuse@1")
        .await
        .expect_err("a laya refuse answer refuses the compile");
    match &refused {
        PromptError::PrepareRefused { reference, reason } => {
            assert_eq!(reference, "laya_refuse@1");
            assert!(reason.contains("laya decision"), "{reason}");
        }
        other => panic!("expected PrepareRefused, got {other:?}"),
    }
    assert!(
        stub.calls() >= 1,
        "laya.classify was reached through the ladder"
    );

    let action_error = refused.into_action_error("prompt.compile");
    assert_eq!(action_error.status, 409);
    assert_eq!(action_error.code, "capability_not_ready");
    assert_eq!(action_error.errors.len(), 1);
    assert_eq!(action_error.errors[0].field, "prompt_ref");
    assert_eq!(action_error.errors[0].code, "prompt_prepare_refused");
    assert!(
        action_error.errors[0].detail.contains("laya_refuse@1"),
        "{}",
        action_error.errors[0].detail
    );
}

/// The one `strata_rag` path with one long knowledge hit (60 chars) so a knowledge part with a
/// cap between one and two hits keeps one compactable item.
async fn strata_stub_long_hit() -> String {
    let long_text = "k".repeat(60);
    let app = axum::Router::new()
        .route(
            "/api/platform/packs/{key}/{version}/stores",
            get(|| async { Json(json!({"stores": [{"kind": "leaf", "id": LEAF}]})) }),
        )
        .route(
            "/api/query",
            axum::routing::post(move || {
                let long_text = long_text.clone();
                async move {
                    Json(json!({
                        "results": [
                            {"id": "hit-1", "text": long_text},
                            {"id": "hit-2", "text": "b".repeat(60)}
                        ]
                    }))
                }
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

/// A stub inference router that answers one compaction body with the supplied `items` JSON.
async fn compaction_router(items: Value) -> String {
    let app = axum::Router::new().route(
        "/api/chat/completions",
        axum::routing::post(move || {
            let content = json!({"items": items.clone()}).to_string();
            async move {
                axum::Json(json!({
                    "id": "chatcmpl-compact",
                    "choices": [{
                        "index": 0,
                        "message": {"role": "assistant", "content": content},
                        "finish_reason": "stop"
                    }],
                    "usage": {"total_tokens": 3}
                }))
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind compaction stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    base
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_over_budget_prompt_compacts_a_part_with_the_agent_and_records_the_call() {
    let _guard = ENV_LOCK.lock().await;
    let (pg, running, seeded) = fixture().await;
    let (project, _board, card) = board_lane_card(&running).await;
    let (capability, agent) = seed_capability(&pg, &seeded).await;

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
    support::set_env(
        "CONVEYOR_EXTERNAL_STRATA_RAG_URL",
        &strata_stub_long_hit().await,
    );
    let router = compaction_router(json!([
        {"id": "knowledge:hit-1", "text": "brief"}
    ]))
    .await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;

    let created = create_recipe(
        &running,
        json!({
            "key": "prep_compact",
            "title": "Prepare compact",
            "budget_chars": 120,
            "prepare": {
                "mode": "auto",
                "laya": false,
                "compact": true,
                "max_compactions": 2,
                "knowledge_budget_chars": 100
            },
            "sections": [
                {"position": 1, "source_kind": "system", "required": true,
                 "template": "Keep answers short."},
                {"position": 2, "source_kind": "knowledge",
                 "selector": {"query": "the header", "top_k": 4}}
            ]
        }),
    )
    .await;
    assert_eq!(created["prepare"]["max_compactions"], 2);
    activate(&running, "prep_compact").await;

    let (run_id, current_step) =
        seed_run_with_prior_step(&pg, &seeded, &project, &card, capability, agent, "prior").await;

    let compiled = compile_for_run_with_manifest(
        &pg.runtime,
        seeded.tenant,
        run_id,
        Some(current_step),
        "prep_compact@1",
        None,
    )
    .await
    .expect("the compacted prompt fits the whole-prompt ceiling");

    let preparation = &compiled.manifest.budget["preparation"];
    let decisions = preparation["decisions"]
        .as_array()
        .expect("decisions array");
    let compacted = decisions
        .iter()
        .find(|row| row["step"] == "compact" && row["decision"] == "compacted")
        .unwrap_or_else(|| panic!("no compacted decision in {decisions:?}"));
    assert_eq!(compacted["part"], "knowledge");
    assert_eq!(compacted["kept_ids"], json!(["knowledge:hit-1"]));
    assert!(
        compacted["after_chars"].as_u64().unwrap_or(u64::MAX)
            < compacted["before_chars"].as_u64().unwrap_or(0),
        "compaction shortened the part: {compacted}"
    );
    let parts = compiled.manifest.budget["parts"]
        .as_array()
        .expect("parts array");
    let knowledge = parts
        .iter()
        .find(|part| part["part"] == "knowledge")
        .expect("knowledge part");
    assert_eq!(knowledge["compacted"], true);

    // The compaction call is an ordinary inference_call row carrying the prompt_compact@1 pin.
    let calls: Vec<(String, Option<String>)> = sqlx::query_as(
        "SELECT prompt_ref, call_role FROM inference_call
          WHERE tenant_id = $1 AND prompt_ref = 'prompt_compact@1'",
    )
    .bind(seeded.tenant.as_uuid())
    .fetch_all(&pg.super_pool)
    .await
    .expect("read inference_call");
    assert_eq!(calls.len(), 1, "one compaction call: {calls:?}");
    assert_eq!(calls[0].1.as_deref(), Some("compaction"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_compaction_answer_with_an_invented_id_is_refused_and_the_prompt_still_refuses_budget() {
    let _guard = ENV_LOCK.lock().await;
    let (pg, running, seeded) = fixture().await;
    let (project, _board, card) = board_lane_card(&running).await;
    let (capability, agent) = seed_capability(&pg, &seeded).await;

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
    support::set_env(
        "CONVEYOR_EXTERNAL_STRATA_RAG_URL",
        &strata_stub_long_hit().await,
    );
    let router = compaction_router(json!([
        {"id": "knowledge:invented", "text": "brief"}
    ]))
    .await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;

    let _created = create_recipe(
        &running,
        json!({
            "key": "prep_compact_bad",
            "title": "Prepare compact bad",
            "budget_chars": 120,
            "prepare": {
                "mode": "auto",
                "laya": false,
                "compact": true,
                "max_compactions": 1,
                "knowledge_budget_chars": 100
            },
            "sections": [
                {"position": 1, "source_kind": "system", "required": true,
                 "template": "Keep answers short."},
                {"position": 2, "source_kind": "knowledge",
                 "selector": {"query": "the header", "top_k": 4}}
            ]
        }),
    )
    .await;
    activate(&running, "prep_compact_bad").await;

    let (run_id, current_step) =
        seed_run_with_prior_step(&pg, &seeded, &project, &card, capability, agent, "prior").await;

    let outcome = compile_for_run_with_manifest(
        &pg.runtime,
        seeded.tenant,
        run_id,
        Some(current_step),
        "prep_compact_bad@1",
        None,
    )
    .await;
    match outcome {
        Err(PromptError::BudgetExceeded { .. }) => {}
        other => panic!("expected the measured budget refusal, got {other:?}"),
    }
}
