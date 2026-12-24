//! S16 W7 — the copilot's ledger row names the recipe it actually executed.
//!
//! The copilot compiles `copilot_system@1` from the tenant catalogue, but used to record the
//! literal `copilot`/`1` and the hash of the whole request. These tests prove the row now carries
//! the compiled recipe's key, version and sha256 — the same identity the prompt audit compiles —
//! and that a missing recipe refuses before the model call with the typed readiness error.

use crate::copilot;

use conveyor_store::begin_scoped;
use serde_json::json;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_copilot_records_the_compiled_recipe_identity() {
    let pg = copilot::support::Pg::fresh().await;
    let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    copilot::catalogue(&pg).await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;
    model.text("hello");

    let conversation = copilot::conversation(&running, "dev:alice").await;
    let (status, body) = copilot::turn(&running, "dev:alice", conversation, "hi").await;
    assert_eq!(status, 201, "{body}");

    // The audit's compile path with no run facts. `copilot_system@1` is one literal section, so
    // this is byte-identical to what the copilot compiled with the conversation's facts — which
    // is what makes the two callers share one identity.
    let compiled =
        conveyor_actions::prompt::compile_for_audit(&pg.runtime, seeded.tenant, "copilot_system@1")
            .await
            .expect("the seeded copilot recipe compiles");

    let (prompt_ref, prompt_version, prompt_sha256, call_role): (
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
    ) = sqlx::query_as(
        "SELECT prompt_ref, prompt_version, prompt_sha256, call_role
           FROM inference_call
          WHERE tenant_id = $1 AND caller_kind = 'copilot'
          ORDER BY created_at DESC
          LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the copilot's ledger row");

    assert_eq!(
        prompt_ref.as_deref(),
        Some("copilot_system@1"),
        "the ledger names the compiled recipe pin, not a bare key"
    );
    assert_eq!(prompt_version.as_deref(), Some("1"));
    assert_eq!(
        prompt_sha256.as_deref(),
        Some(compiled.sha256.as_str()),
        "the ledger carries the compiled text's hash; the audit compiles the same identity"
    );
    assert_eq!(
        call_role.as_deref(),
        Some("subject"),
        "the copilot's compiled model call is the subject call"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_missing_recipe_refuses_before_the_model_call_with_a_typed_409() {
    let pg = copilot::support::Pg::fresh().await;
    let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    copilot::catalogue(&pg).await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    let mut tx = begin_scoped(&pg.owner, seeded.tenant).await.expect("scope");
    sqlx::query("DELETE FROM prompt WHERE key = 'copilot_system'")
        .execute(&mut *tx)
        .await
        .expect("remove the tenant's recipe");
    tx.commit().await.expect("commit");

    let conversation = copilot::conversation(&running, "dev:alice").await;
    let (status, body) = copilot::turn(&running, "dev:alice", conversation, "hi").await;

    assert_eq!(
        status, 409,
        "a readiness refusal is typed, not a 500: {body}"
    );
    assert_eq!(body["type"], "capability_not_ready", "{body}");
    assert_eq!(model.hits(), 0, "the refusal precedes every model call");
}

/// P1 (W7's "every usage-capturing action"): a tool the copilot runs is a real invocation.
///
/// The copilot surface includes model-capturing actions, so a tool call can be a paid model call.
/// It must carry the turn's context into `inference_call` rather than vanish from the ledger.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_copilot_tool_that_is_a_model_call_still_reaches_the_ledger() {
    let pg = copilot::support::Pg::fresh().await;
    let _seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    copilot::catalogue(&pg).await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    // Round 1 asks for the tool; the tool itself calls the model (the stub answers it); round 2
    // finishes the turn.
    model.tool_call(
        "completions_create",
        json!({
            "model": "alias-model",
            "messages": [{"role": "user", "content": "a call inside a tool"}]
        }),
    );
    model.text("the tool answered");
    model.text("done");

    let conversation = copilot::conversation(&running, "dev:alice").await;
    let (status, body) = copilot::turn(&running, "dev:alice", conversation, "use the tool").await;
    assert_eq!(status, 201, "{body}");

    let rows: Vec<(String, Option<uuid::Uuid>)> = sqlx::query_as(
        "SELECT caller_kind, conversation_turn_id
           FROM inference_call
          WHERE tenant_id = $1
          ORDER BY created_at",
    )
    .bind(_seeded.tenant_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("the ledger rows");
    assert_eq!(
        rows.len(),
        3,
        "round 1, the tool's own model call, and round 2: {rows:?}"
    );
    assert!(
        rows.iter().all(|(kind, _)| kind == "copilot"),
        "every call in the turn names the copilot: {rows:?}"
    );
    assert!(
        rows.iter().all(|(_, turn)| turn.is_some()),
        "every row joins the conversation turn: {rows:?}"
    );
}

/// The copilot turn records its compiled context manifest anchored to the assistant turn before
/// any model call, and `context.manifest_get` reads it back.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_copilot_turn_records_its_context_manifest_before_the_model_call() {
    let pg = copilot::support::Pg::fresh().await;
    let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    copilot::catalogue(&pg).await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;
    model.text("hello");

    let conversation = copilot::conversation(&running, "dev:alice").await;
    let (status, body) = copilot::turn(&running, "dev:alice", conversation, "hi").await;
    assert_eq!(status, 201, "{body}");

    let compiled =
        conveyor_actions::prompt::compile_for_audit(&pg.runtime, seeded.tenant, "copilot_system@1")
            .await
            .expect("the seeded copilot recipe compiles");
    let turn_id: uuid::Uuid = sqlx::query_scalar(
        "SELECT id FROM conversation_turn
          WHERE tenant_id = $1 AND conversation_id = $2 AND role = 'assistant'
          ORDER BY seq DESC LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(conversation)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the assistant turn");

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let manifest = conveyor_store::context_manifest::get_for_anchor_tx(
        &mut tx,
        seeded.tenant,
        conveyor_store::context_manifest::ContextAnchor::ConversationTurn(turn_id),
    )
    .await
    .expect("read the turn manifest")
    .expect("the turn manifest exists");
    tx.commit().await.expect("commit");

    assert_eq!(
        manifest.anchor,
        conveyor_store::context_manifest::ContextAnchor::ConversationTurn(turn_id)
    );
    assert_eq!(manifest.calls.len(), 1, "{:?}", manifest.calls);
    let call = &manifest.calls[0];
    assert_eq!(call.action, "copilot.turn");
    assert_eq!(call.prompt_ref, "copilot_system@1");
    assert_eq!(call.prompt_version, "1");
    assert_eq!(call.prompt_sha256, compiled.sha256);
    assert_eq!(
        call.model_ref, None,
        "the generic copilot sends no model pin"
    );
    assert!(call.reconstructable, "{call:?}");
    assert_eq!(call.eval_case_id, None);
    assert_eq!(call.eval_rep, None);
    assert_eq!(call.eval_attempt, None);

    let (run_id, turn_anchor): (Option<uuid::Uuid>, Option<uuid::Uuid>) = sqlx::query_as(
        "SELECT run_id, conversation_turn_id FROM run_context_manifest
          WHERE tenant_id = $1 AND conversation_turn_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(turn_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the manifest anchor row");
    assert_eq!(run_id, None, "a turn manifest is not a run manifest");
    assert_eq!(turn_anchor, Some(turn_id));

    let (status, body) = running
        .invoke(
            "context.manifest_get",
            "dev:alice",
            json!({"anchor_kind": "conversation_turn", "anchor_id": turn_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["anchor_kind"], "conversation_turn", "{body}");
    assert_eq!(body["output"]["anchor_id"], turn_id.to_string(), "{body}");
    assert_eq!(body["output"]["has_manifest"], true, "{body}");
    assert_eq!(
        body["output"]["calls"].as_array().map(Vec::len),
        Some(1),
        "{body}"
    );
}

/// AP-07 fail closed: a manifest write failure aborts the turn before any model call and leaves
/// no half-written manifest.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_context_manifest_write_failure_aborts_the_turn_before_any_model_call() {
    let pg = copilot::support::Pg::fresh().await;
    let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    copilot::catalogue(&pg).await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    sqlx::query(
        "CREATE OR REPLACE FUNCTION fail_context_manifest_write() RETURNS trigger
         LANGUAGE plpgsql AS $$
         BEGIN
             RAISE EXCEPTION 'context manifest write fault';
         END $$",
    )
    .execute(&pg.owner)
    .await
    .expect("create the fault-injection function");
    sqlx::query(
        "CREATE TRIGGER fail_context_manifest_write
         BEFORE INSERT ON run_context_call
         FOR EACH ROW EXECUTE FUNCTION fail_context_manifest_write()",
    )
    .execute(&pg.owner)
    .await
    .expect("create the fault-injection trigger");

    let conversation = copilot::conversation(&running, "dev:alice").await;
    let (status, body) = copilot::turn(&running, "dev:alice", conversation, "hi").await;
    assert_eq!(status, 500, "a manifest write failure is a 500: {body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("context manifest")),
        "the refusal names the manifest write: {body}"
    );
    assert_eq!(model.hits(), 0, "no model call was made without a manifest");
    let manifests: i64 =
        sqlx::query_scalar("SELECT count(*) FROM run_context_manifest WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count manifests");
    assert_eq!(manifests, 0, "the failed manifest transaction rolled back");
}
