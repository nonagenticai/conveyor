//! Prompt preparation on every compile path, and with a decision model that cannot be reached
//! (SPEC_V2 §7.7, ADR 0041).
//!
//! These read the manifest each compile returns. Storing that manifest beside the model call is
//! the callers' work and is not checked here.

use crate::support;

use conveyor_actions::prompt::{
    compile_for_audit_with_manifest, compile_for_copilot_with_manifest,
    compile_for_eval_with_manifest, compile_for_run_with_manifest, compile_for_seat,
};
use conveyor_domain::organisation::parse_release_anatomy;
use conveyor_domain::prompt::PromptFacts;
use conveyor_store::copilot::{ConversationScope, ConversationSeat};
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

async fn invoke(
    running: &support::Running,
    action: &str,
    input: Value,
    if_match: Option<&str>,
    expected: u16,
) -> Value {
    let (status, body) = running
        .invoke(action, TOKEN, input, if_match, None, None)
        .await;
    assert_eq!(status, expected, "{action}: {body}");
    body.get("output").cloned().unwrap_or(body)
}

/// Create and activate a recipe with one literal section, the only kind every path compiles.
async fn active_recipe(running: &support::Running, key: &str, prepare: Value) {
    invoke(
        running,
        "prompt_recipes.create",
        json!({
            "key": key,
            "title": "Preparation paths",
            "prepare": prepare,
            "sections": [{"position": 1, "source_kind": "system", "required": true,
                          "template": "Answer briefly."}]
        }),
        None,
        201,
    )
    .await;
    invoke(
        running,
        "prompt_recipes.activate",
        json!({"key": key, "version": 1}),
        None,
        200,
    )
    .await;
}

/// @verify=PPARC.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn all_five_compile_paths_record_their_preparation() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    // A policy no default has, so a path that ignored the recipe's own policy is caught.
    active_recipe(
        &running,
        "every_path",
        json!({"mode": "deterministic", "compact": false, "max_compactions": 0,
               "procedure_budget_chars": 777}),
    )
    .await;
    let reference = "every_path@1";

    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, 'PATHS', 'Paths') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert project");
    let run: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status) VALUES ($1, $2, 'running') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert run");
    let conversation: Uuid = sqlx::query_scalar(
        "INSERT INTO conversation (tenant_id, user_id) VALUES ($1, $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert conversation");
    // The compiler takes a resolved seat; resolving one from a binding has its own tests.
    let seat = ConversationSeat {
        position_id: Uuid::now_v7(),
        position_title: "Seat".to_owned(),
        job_key: "paths".to_owned(),
        scope: ConversationScope {
            kind: "tenant".to_owned(),
            id: None,
        },
        binding_id: Uuid::now_v7(),
        release_id: Uuid::now_v7(),
        release_hash: "0".repeat(64),
        release_anatomy: parse_release_anatomy(
            &json!({"anatomy": {"job_key": "paths", "title": "Paths", "prompt_recipe": reference}}),
        )
        .expect("the release anatomy parses"),
        executor_kind: "internal_agent".to_owned(),
        capability_id: None,
        capability_agent_id: Uuid::now_v7(),
        agent_capability_id: Uuid::now_v7(),
        agent_key: "agent".to_owned(),
        agent_model_ref: "paths-model".to_owned(),
        agent_prompt_ref: None,
        agent_role: None,
        agent_params: json!({}),
        allowed_actions: Vec::new(),
        max_iterations: 1,
        timeout_secs: 60,
    };

    let (pool, tenant) = (&pg.runtime, seeded.tenant);
    let compiled = [
        (
            "run",
            compile_for_run_with_manifest(pool, tenant, run, None, reference, None).await,
        ),
        (
            "seat",
            compile_for_seat(pool, tenant, conversation, &seat).await,
        ),
        (
            "copilot",
            compile_for_copilot_with_manifest(pool, tenant, conversation, reference).await,
        ),
        (
            "audit",
            compile_for_audit_with_manifest(pool, tenant, reference).await,
        ),
        (
            "eval",
            compile_for_eval_with_manifest(pool, tenant, reference, PromptFacts::default()).await,
        ),
    ];
    for (path, compiled) in compiled {
        let compiled = compiled.unwrap_or_else(|error| panic!("{path} did not compile: {error}"));
        let budget = &compiled.manifest.budget;
        let preparation = &budget["preparation"];
        assert_eq!(
            preparation["policy"]["mode"], "deterministic",
            "{path}: {budget}"
        );
        assert_eq!(
            preparation["policy"]["procedure_budget_chars"], 777,
            "{path}: {budget}"
        );
        let decisions = preparation["decisions"]
            .as_array()
            .unwrap_or_else(|| panic!("{path} records no decisions: {budget}"));
        assert!(
            decisions.iter().any(|row| row["part"] == "procedure"
                && row["step"] == "validate"
                && row["decision"] == "validated"),
            "{path} did not validate its procedure part: {decisions:?}"
        );
        let parts = budget["parts"]
            .as_array()
            .unwrap_or_else(|| panic!("{path} records no parts: {budget}"));
        assert_eq!(parts.len(), 1, "{path}: {parts:?}");
        assert_eq!(parts[0]["part"], "procedure", "{path}: {parts:?}");
        assert_eq!(parts[0]["budget_chars"], 777, "{path}: {parts:?}");
        assert_eq!(
            parts[0]["after_chars"],
            compiled.prompt.text.chars().count(),
            "{path}: {parts:?}"
        );
    }
}

/// The laya decisions a system-only compile recorded, as `(decision, reason_code)`.
async fn laya_decisions(
    pg: &support::Pg,
    seeded: &support::Seeded,
    reference: &str,
) -> Vec<(String, String)> {
    let compiled = compile_for_audit_with_manifest(&pg.runtime, seeded.tenant, reference)
        .await
        .unwrap_or_else(|error| panic!("{reference} did not compile: {error}"));
    compiled.manifest.budget["preparation"]["decisions"]
        .as_array()
        .expect("decisions array")
        .iter()
        .filter(|row| row["step"] == "laya")
        .map(|row| {
            let field = |name: &str| row[name].as_str().unwrap_or_default().to_owned();
            (field("decision"), field("reason_code"))
        })
        .collect()
}

async fn decision_rows(pg: &support::Pg, seeded: &support::Seeded) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM decision WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count decisions")
}

/// @verify=PPLAD.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unreachable_decision_model_is_recorded_as_skipped_and_never_as_a_pass() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    invoke(
        &running,
        "laya_configs.create",
        json!({"model_ref": "jev-latest", "timeout_ms": 2500}),
        None,
        201,
    )
    .await;
    invoke(
        &running,
        "decision_policies.create",
        json!({"kind": "prompt_prepare", "threshold": 0.8, "fail_policy": "closed",
               "action": "block"}),
        None,
        201,
    )
    .await;
    let options = invoke(
        &running,
        "decision_options.create",
        json!({"kind": "prompt_prepare", "options": [
            {"key": "sufficient", "label": "Sufficient", "criteria": "the parts are sufficient"},
            {"key": "refuse", "label": "Refuse", "criteria": "refuse the prepared prompt"}
        ]}),
        None,
        201,
    )
    .await;
    invoke(
        &running,
        "decision_options.publish",
        json!({"id": options["id"]}),
        Some("1"),
        200,
    )
    .await;
    support::seal_tenant_secret(
        &pg,
        seeded.tenant,
        "decision_model.token",
        "test-laya-token",
    )
    .await;
    // Two recipes, so the second compile asks a new question instead of replaying an answer.
    active_recipe(&running, "model_up", json!({})).await;
    active_recipe(&running, "model_down", json!({})).await;

    // Control: with the model answering, the same setup records a real decision. Without this,
    // a broken setup would also read as "unavailable".
    let stub = support::LayaStub::start(json!({
        "answers": {"decision": {"choice": "sufficient", "confidence": 0.95}}
    }))
    .await;
    support::register_service_endpoint(&pg, seeded.tenant, "decision_model", &stub.base, None)
        .await;
    let up = laya_decisions(&pg, &seeded, "model_up@1").await;
    assert_eq!(up.len(), 1, "{up:?}");
    assert_eq!(up[0].0, "sufficient", "{up:?}");
    assert!(up[0].1.starts_with("laya_decision:"), "{up:?}");
    assert!(stub.calls() >= 1, "the control never reached the model");
    let decided = decision_rows(&pg, &seeded).await;
    assert!(decided >= 1, "the control wrote no decision row");

    // A port that was free a moment ago and has no listener: the connection is refused.
    let closed = {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind a port to close");
        format!("http://{}", listener.local_addr().expect("addr"))
    };
    support::register_service_endpoint(&pg, seeded.tenant, "decision_model", &closed, None).await;
    let down = laya_decisions(&pg, &seeded, "model_down@1").await;
    assert_eq!(
        down,
        [("skipped".to_owned(), "laya_unavailable".to_owned())]
    );
    assert_eq!(
        decision_rows(&pg, &seeded).await,
        decided,
        "an unreachable model must leave no decision row"
    );
}
