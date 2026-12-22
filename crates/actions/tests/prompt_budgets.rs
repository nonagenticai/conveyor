//! Unit 6 — `prompt_budgets.report`: grouped by compiled prompt identity, joined to the FIRST
//! inference call per `(run_id, run_step_id, prompt_sha256)`, and flagging only section-budget
//! miscalibration (measured rendered chars vs authored section budgets), never comparing tokens
//! with characters.

use crate::support;

use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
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

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn report_groups_by_identity_joins_the_first_call_and_flags_section_miscalibration() {
    let (pg, seeded, running) = fixture().await;
    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({
                "title": format!("Budget {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id =
        Uuid::parse_str(output(&created)["id"].as_str().expect("project id")).expect("uuid");

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let run_id: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status)
         VALUES ($1, $2, 'succeeded') RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(project_id)
    .fetch_one(&mut *tx)
    .await
    .expect("run");
    let manifest_id: Uuid = sqlx::query_scalar(
        "INSERT INTO run_context_manifest (tenant_id, run_id)
         VALUES ($1, $2) RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(run_id)
    .fetch_one(&mut *tx)
    .await
    .expect("manifest");
    let sha = "a".repeat(64);
    let budget = json!({
        "prompt_budget_chars": 60_000,
        "rendered_chars": 1_500,
        "sections": [
            {"position": 1, "source_kind": "system", "required": true, "budget_chars": 100},
            {"position": 2, "source_kind": "knowledge", "required": false, "budget_chars": 500}
        ],
        "blocks": [
            {"source": "system", "position": 1, "chars": 120, "volatile": false},
            {"source": "knowledge", "position": 2, "chars": 300, "volatile": true}
        ]
    });
    sqlx::query(
        "INSERT INTO run_context_call
             (tenant_id, manifest_id, call_index, run_step_id, action, prompt_ref,
              prompt_version, prompt_sha256, model_ref, budget)
         VALUES ($1, $2, 1, NULL, 'agent.run', 'probe@1', '1', $3, 'm', $4)",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(manifest_id)
    .bind(&sha)
    .bind(&budget)
    .execute(&mut *tx)
    .await
    .expect("manifest call");
    // Two turns for the one compiled call: the first (earlier) is the joined row.
    sqlx::query(
        "INSERT INTO inference_call
             (tenant_id, caller_kind, run_id, run_step_id, prompt_ref, prompt_version,
              prompt_sha256, call_role, model, prompt_tokens, completion_tokens, total_tokens,
              cache_read_input_tokens, created_at)
         VALUES ($1, 'agent_run', $2, NULL, 'probe@1', '1', $3, 'subject', 'm', 100, 10, 110,
                 40, now() - interval '2 minutes')",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(run_id)
    .bind(&sha)
    .execute(&mut *tx)
    .await
    .expect("first turn");
    sqlx::query(
        "INSERT INTO inference_call
             (tenant_id, caller_kind, run_id, run_step_id, prompt_ref, prompt_version,
              prompt_sha256, call_role, model, prompt_tokens, completion_tokens, total_tokens,
              cache_read_input_tokens, created_at)
         VALUES ($1, 'agent_run', $2, NULL, 'probe@1', '1', $3, 'subject', 'm', 90, 10, 100,
                 0, now() - interval '1 minute')",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(run_id)
    .bind(&sha)
    .execute(&mut *tx)
    .await
    .expect("second turn");
    tx.commit().await.expect("commit");

    let (status, body) = running
        .invoke("prompt_budgets.report", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    let rows = output(&body)["rows"].as_array().expect("rows");
    let row = rows
        .iter()
        .find(|row| row["prompt_ref"] == "probe@1")
        .unwrap_or_else(|| panic!("no probe row in {body}"));
    assert_eq!(row["prompt_version"], "1");
    assert_eq!(row["prompt_sha256"], sha);
    assert_eq!(row["budget_ceiling_chars"], 60_000);
    assert_eq!(row["rendered_chars"], 1_500);
    assert_eq!(
        row["first_turn_prompt_tokens"], 100,
        "joined to the FIRST inference_call by created_at: {row}"
    );
    assert_eq!(row["turn_count"], 2, "{row}");
    let ratio = row["cache_ratio"].as_f64().expect("cache ratio");
    assert!((ratio - 0.4).abs() < 1e-9, "40/100: {row}");
    assert_eq!(row["calls"], 1, "{row}");
    let miscalibrated = row["miscalibrated_sections"]
        .as_array()
        .expect("miscalibrated_sections");
    assert_eq!(miscalibrated.len(), 1, "{row}");
    assert_eq!(miscalibrated[0]["source_kind"], "system");
    assert_eq!(miscalibrated[0]["budget_chars"], 100);
    assert_eq!(miscalibrated[0]["rendered_chars"], 120);

    // The prompt_ref filter narrows the report.
    let (status, body) = running
        .invoke(
            "prompt_budgets.report",
            TOKEN,
            json!({"prompt_ref": "other@1"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["rows"].as_array().map(Vec::len), Some(0));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
// @verify=PROMPT-U6
async fn retried_manifest_calls_do_not_multiply_step_turn_or_token_metrics() {
    let (pg, seeded, running) = fixture().await;
    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({
                "title": format!("Budget retry {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id =
        Uuid::parse_str(output(&created)["id"].as_str().expect("project id")).expect("uuid");

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let run_id: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status)
         VALUES ($1, $2, 'succeeded') RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(project_id)
    .fetch_one(&mut *tx)
    .await
    .expect("run");
    let manifest_id: Uuid = sqlx::query_scalar(
        "INSERT INTO run_context_manifest (tenant_id, run_id)
         VALUES ($1, $2) RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(run_id)
    .fetch_one(&mut *tx)
    .await
    .expect("manifest");
    let sha = "b".repeat(64);
    // Two manifest calls for the same retried step: the earlier budget would flag the system
    // section, the later (latest) budget is calibrated and must be the one reported.
    let earlier_budget = json!({
        "prompt_budget_chars": 60_000,
        "rendered_chars": 1_600,
        "sections": [
            {"position": 1, "source_kind": "system", "required": true, "budget_chars": 100}
        ],
        "blocks": [
            {"source": "system", "position": 1, "chars": 120, "volatile": false}
        ]
    });
    let latest_budget = json!({
        "prompt_budget_chars": 60_000,
        "rendered_chars": 1_500,
        "sections": [
            {"position": 1, "source_kind": "system", "required": true, "budget_chars": 500}
        ],
        "blocks": [
            {"source": "system", "position": 1, "chars": 120, "volatile": false}
        ]
    });
    for (call_index, budget, minutes_ago) in [
        (1_i32, &earlier_budget, 2_i32),
        (2_i32, &latest_budget, 1_i32),
    ] {
        sqlx::query(
            "INSERT INTO run_context_call
                 (tenant_id, manifest_id, call_index, run_step_id, action, prompt_ref,
                  prompt_version, prompt_sha256, model_ref, budget, created_at)
             VALUES ($1, $2, $3, NULL, 'agent.run', 'retry@1', '1', $4, 'm', $5,
                     now() - ($6::int * interval '1 minute'))",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(manifest_id)
        .bind(call_index)
        .bind(&sha)
        .bind(budget)
        .bind(minutes_ago)
        .execute(&mut *tx)
        .await
        .expect("manifest call");
    }
    // Two turns for the one step identity. They must count once, not once per manifest call.
    sqlx::query(
        "INSERT INTO inference_call
             (tenant_id, caller_kind, run_id, run_step_id, prompt_ref, prompt_version,
              prompt_sha256, call_role, model, prompt_tokens, completion_tokens, total_tokens,
              cache_read_input_tokens, created_at)
         VALUES ($1, 'agent_run', $2, NULL, 'retry@1', '1', $3, 'subject', 'm', 100, 10, 110,
                 40, now() - interval '2 minutes')",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(run_id)
    .bind(&sha)
    .execute(&mut *tx)
    .await
    .expect("first turn");
    sqlx::query(
        "INSERT INTO inference_call
             (tenant_id, caller_kind, run_id, run_step_id, prompt_ref, prompt_version,
              prompt_sha256, call_role, model, prompt_tokens, completion_tokens, total_tokens,
              cache_read_input_tokens, created_at)
         VALUES ($1, 'agent_run', $2, NULL, 'retry@1', '1', $3, 'subject', 'm', 90, 10, 100,
                 0, now() - interval '1 minute')",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(run_id)
    .bind(&sha)
    .execute(&mut *tx)
    .await
    .expect("second turn");
    tx.commit().await.expect("commit");

    let (status, body) = running
        .invoke(
            "prompt_budgets.report",
            TOKEN,
            json!({"prompt_ref": "retry@1"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let rows = output(&body)["rows"].as_array().expect("rows");
    assert_eq!(rows.len(), 1, "{body}");
    let row = &rows[0];
    assert_eq!(
        row["calls"], 2,
        "every manifest call is still counted: {row}"
    );
    assert_eq!(
        row["turn_count"], 2,
        "the two step turns are joined once, not once per manifest call: {row}"
    );
    assert_eq!(row["first_turn_prompt_tokens"], 100, "{row}");
    let ratio = row["cache_ratio"].as_f64().expect("cache ratio");
    assert!((ratio - 0.4).abs() < 1e-9, "40/100: {row}");
    assert_eq!(row["rendered_chars"], 1_500, "latest budget: {row}");
    assert_eq!(
        row["miscalibrated_sections"].as_array().map(Vec::len),
        Some(0),
        "the latest manifest budget is calibrated: {row}"
    );
}

/// Failed and refused inference rows share `(run_id, run_step_id, prompt_sha256)` with the
/// successful call, and an errored call may still carry billed usage; they must not be joined as
/// the first turn or counted as turns. Without the `outcome = 'ok'` filter the token-bearing
/// error row would be joined as the first turn and counted in `turn_count`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn failed_and_refused_inference_calls_do_not_corrupt_budget_metrics() {
    let (pg, seeded, running) = fixture().await;
    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({
                "title": format!("Budget outcomes {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id =
        Uuid::parse_str(output(&created)["id"].as_str().expect("project id")).expect("uuid");

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let run_id: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status)
         VALUES ($1, $2, 'succeeded') RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(project_id)
    .fetch_one(&mut *tx)
    .await
    .expect("run");
    let manifest_id: Uuid = sqlx::query_scalar(
        "INSERT INTO run_context_manifest (tenant_id, run_id)
         VALUES ($1, $2) RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(run_id)
    .fetch_one(&mut *tx)
    .await
    .expect("manifest");
    let sha = "c".repeat(64);
    let budget = json!({
        "prompt_budget_chars": 60_000,
        "rendered_chars": 1_500,
        "sections": [],
        "blocks": []
    });
    sqlx::query(
        "INSERT INTO run_context_call
             (tenant_id, manifest_id, call_index, run_step_id, action, prompt_ref,
              prompt_version, prompt_sha256, model_ref, budget)
         VALUES ($1, $2, 1, NULL, 'agent.run', 'failed@1', '1', $3, 'm', $4)",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(manifest_id)
    .bind(&sha)
    .bind(&budget)
    .execute(&mut *tx)
    .await
    .expect("manifest call");
    // A refused call and an errored call precede the two successful turns of the same step.
    // Both share the prompt identity; the errored call carries billed prompt tokens and must
    // still stay out of the report's successful-turn metrics.
    for (outcome, prompt_tokens, minutes_ago) in
        [("error", 777_i32, 4_i32), ("refused", 0_i32, 3_i32)]
    {
        sqlx::query(
            "INSERT INTO inference_call
                 (tenant_id, caller_kind, run_id, run_step_id, prompt_ref, prompt_version,
                  prompt_sha256, call_role, model, prompt_tokens, completion_tokens,
                  total_tokens, cache_read_input_tokens, outcome, created_at)
             VALUES ($1, 'agent_run', $2, NULL, 'failed@1', '1', $3, 'subject', 'm', $4, 0,
                     $4, 0, $5, now() - ($6::int * interval '1 minute'))",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(run_id)
        .bind(&sha)
        .bind(prompt_tokens)
        .bind(outcome)
        .bind(minutes_ago)
        .execute(&mut *tx)
        .await
        .expect("failed turn");
    }
    for (prompt_tokens, cache_read, minutes_ago) in [(100_i32, 40_i32, 1_i32), (90, 0, 0)] {
        sqlx::query(
            "INSERT INTO inference_call
                 (tenant_id, caller_kind, run_id, run_step_id, prompt_ref, prompt_version,
                  prompt_sha256, call_role, model, prompt_tokens, completion_tokens,
                  total_tokens, cache_read_input_tokens, outcome, created_at)
             VALUES ($1, 'agent_run', $2, NULL, 'failed@1', '1', $3, 'subject', 'm', $4, 10,
                     $4 + 10, $5, 'ok', now() - ($6::int * interval '1 minute'))",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(run_id)
        .bind(&sha)
        .bind(prompt_tokens)
        .bind(cache_read)
        .bind(minutes_ago)
        .execute(&mut *tx)
        .await
        .expect("ok turn");
    }
    tx.commit().await.expect("commit");

    let (status, body) = running
        .invoke(
            "prompt_budgets.report",
            TOKEN,
            json!({"prompt_ref": "failed@1"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let rows = output(&body)["rows"].as_array().expect("rows");
    assert_eq!(rows.len(), 1, "{body}");
    let row = &rows[0];
    assert_eq!(row["calls"], 1, "{row}");
    assert_eq!(
        row["first_turn_prompt_tokens"], 100,
        "only the first successful call is joined; the token-bearing error row is excluded: {row}"
    );
    assert_ne!(
        row["first_turn_prompt_tokens"], 777,
        "the errored call's billed prompt tokens are not reported: {row}"
    );
    assert_eq!(
        row["turn_count"], 2,
        "failed and refused rows are not model turns: {row}"
    );
    let ratio = row["cache_ratio"].as_f64().expect("cache ratio");
    assert!((ratio - 0.4).abs() < 1e-9, "40/100: {row}");
}

/// Non-run anchors join their own ledger edge once (no double count on retried manifest calls or
/// multiple eval cases sharing one prompt hash), and a prompt audit's own `audit`-role call is
/// excluded from token metrics while its manifest call is still counted.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn non_run_anchors_join_once_without_double_counting_and_audit_tokens_are_excluded() {
    let (pg, seeded, running) = fixture().await;

    let conversation: Uuid = sqlx::query_scalar(
        "INSERT INTO conversation (tenant_id, user_id) VALUES ($1, $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("conversation");
    let turn: Uuid = sqlx::query_scalar(
        "INSERT INTO conversation_turn (tenant_id, conversation_id, seq, role, body)
         VALUES ($1, $2, 1, 'assistant', '') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(conversation)
    .fetch_one(&pg.super_pool)
    .await
    .expect("conversation turn");
    let eval_id: Uuid = sqlx::query_scalar(
        "INSERT INTO eval (tenant_id, name, subject_kind, entry_action)
         VALUES ($1, 'budget non-run eval', 'completions', 'completions.create') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("eval");
    let version_id: Uuid = sqlx::query_scalar(
        "INSERT INTO eval_version (tenant_id, eval_id, version, digest)
         VALUES ($1, $2, 1, 'budget-digest') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(eval_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("eval version");
    let eval_run: Uuid = sqlx::query_scalar(
        "INSERT INTO eval_run (tenant_id, eval_id, version_id, variant)
         VALUES ($1, $2, $3, 'baseline') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(eval_id)
    .bind(version_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("eval run");
    let mut case_ids = Vec::new();
    for ordinal in [0_i32, 1] {
        let case_id: Uuid = sqlx::query_scalar(
            "INSERT INTO eval_case (tenant_id, version_id, ordinal, input)
             VALUES ($1, $2, $3, '{}') RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(version_id)
        .bind(ordinal)
        .fetch_one(&pg.super_pool)
        .await
        .expect("eval case");
        case_ids.push(case_id);
    }
    let audit: Uuid = sqlx::query_scalar(
        "INSERT INTO prompt_audit (tenant_id, scope, target_model, prompt_ref, status)
         VALUES ($1, '{}'::jsonb, 'audit-model', 'prompt_audit@1', 'queued') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("prompt audit");

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let turn_manifest: Uuid = sqlx::query_scalar(
        "INSERT INTO run_context_manifest (tenant_id, conversation_turn_id)
         VALUES ($1, $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(turn)
    .fetch_one(&mut *tx)
    .await
    .expect("turn manifest");
    let eval_manifest: Uuid = sqlx::query_scalar(
        "INSERT INTO run_context_manifest (tenant_id, eval_run_id)
         VALUES ($1, $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(eval_run)
    .fetch_one(&mut *tx)
    .await
    .expect("eval manifest");
    let audit_manifest: Uuid = sqlx::query_scalar(
        "INSERT INTO run_context_manifest (tenant_id, prompt_audit_id)
         VALUES ($1, $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(audit)
    .fetch_one(&mut *tx)
    .await
    .expect("audit manifest");

    let turn_sha = "e".repeat(64);
    let eval_sha = "f".repeat(64);
    let audit_sha = "1".repeat(64);
    let budget = json!({"prompt_budget_chars": 60_000, "rendered_chars": 1_000});

    // Turn: two manifest calls for one retried compile, two model rounds on the turn.
    for call_index in [1_i32, 2] {
        sqlx::query(
            "INSERT INTO run_context_call
                 (tenant_id, manifest_id, call_index, action, prompt_ref, prompt_version,
                  prompt_sha256, model_ref, budget)
             VALUES ($1, $2, $3, 'copilot.turn', 'turn_join@1', '1', $4, 'm', $5)",
        )
        .bind(seeded.tenant_id)
        .bind(turn_manifest)
        .bind(call_index)
        .bind(&turn_sha)
        .bind(&budget)
        .execute(&mut *tx)
        .await
        .expect("turn manifest call");
    }
    for (tokens, cache_read, minutes_ago) in [(100_i32, 40_i32, 2_i32), (90, 0, 1)] {
        sqlx::query(
            "INSERT INTO inference_call
                 (tenant_id, caller_kind, conversation_turn_id, prompt_ref, prompt_version,
                  prompt_sha256, call_role, model, prompt_tokens, completion_tokens,
                  total_tokens, cache_read_input_tokens, outcome, created_at)
             VALUES ($1, 'copilot', $2, 'turn_join@1', '1', $3, 'subject', 'm', $4, 10,
                     $4 + 10, $5, 'ok', now() - ($6::int * interval '1 minute'))",
        )
        .bind(seeded.tenant_id)
        .bind(turn)
        .bind(&turn_sha)
        .bind(tokens)
        .bind(cache_read)
        .bind(minutes_ago)
        .execute(&mut *tx)
        .await
        .expect("turn inference call");
    }

    // Eval: two cases (same prompt hash) in one run; two manifest calls, two model calls.
    for (call_index, case_id, attempt) in [(1_i32, case_ids[0], 1_i32), (2, case_ids[1], 1)] {
        sqlx::query(
            "INSERT INTO run_context_call
                 (tenant_id, manifest_id, call_index, action, prompt_ref, prompt_version,
                  prompt_sha256, model_ref, budget, eval_case_id, eval_rep, eval_attempt)
             VALUES ($1, $2, $3, 'eval.prompt_subject', 'eval_join@1', '1', $4, 'm', $5,
                     $6, 0, $7)",
        )
        .bind(seeded.tenant_id)
        .bind(eval_manifest)
        .bind(call_index)
        .bind(&eval_sha)
        .bind(&budget)
        .bind(case_id)
        .bind(attempt)
        .execute(&mut *tx)
        .await
        .expect("eval manifest call");
    }
    for (tokens, cache_read, minutes_ago) in [(200_i32, 100_i32, 2_i32), (150, 50, 1)] {
        sqlx::query(
            "INSERT INTO inference_call
                 (tenant_id, caller_kind, eval_run_id, prompt_ref, prompt_version,
                  prompt_sha256, call_role, model, prompt_tokens, completion_tokens,
                  total_tokens, cache_read_input_tokens, outcome, created_at)
             VALUES ($1, 'eval', $2, 'eval_join@1', '1', $3, 'subject', 'm', $4, 10,
                     $4 + 10, $5, 'ok', now() - ($6::int * interval '1 minute'))",
        )
        .bind(seeded.tenant_id)
        .bind(eval_run)
        .bind(&eval_sha)
        .bind(tokens)
        .bind(cache_read)
        .bind(minutes_ago)
        .execute(&mut *tx)
        .await
        .expect("eval inference call");
    }

    // Audit: one manifest call for the audit's own instruction and an audit-role model call.
    sqlx::query(
        "INSERT INTO run_context_call
             (tenant_id, manifest_id, call_index, action, prompt_ref, prompt_version,
              prompt_sha256, model_ref, budget)
         VALUES ($1, $2, 1, 'prompt_audit.run', 'audit_join@1', '1', $3, 'm', $4)",
    )
    .bind(seeded.tenant_id)
    .bind(audit_manifest)
    .bind(&audit_sha)
    .bind(&budget)
    .execute(&mut *tx)
    .await
    .expect("audit manifest call");
    sqlx::query(
        "INSERT INTO inference_call
             (tenant_id, caller_kind, correlation_id, prompt_ref, prompt_version,
              prompt_sha256, call_role, model, prompt_tokens, completion_tokens,
              total_tokens, cache_read_input_tokens, outcome)
         VALUES ($1, 'other', $2, 'audit_join@1', '1', $3, 'audit', 'm', 50, 5, 55, 0, 'ok')",
    )
    .bind(seeded.tenant_id)
    .bind(format!("prompt_audit:{audit}"))
    .bind(&audit_sha)
    .execute(&mut *tx)
    .await
    .expect("audit inference call");
    tx.commit().await.expect("commit");

    let (status, body) = running
        .invoke("prompt_budgets.report", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    let rows = output(&body)["rows"].as_array().expect("rows");
    let row_index = |prompt_ref: &str| {
        rows.iter()
            .position(|row| row["prompt_ref"] == prompt_ref)
            .unwrap_or_else(|| panic!("no {prompt_ref} row in {body}"))
    };

    let turn_row = &rows[row_index("turn_join@1")];
    assert_eq!(
        turn_row["calls"], 2,
        "every manifest call is counted: {turn_row}"
    );
    assert_eq!(
        turn_row["turn_count"], 2,
        "two manifest calls for one turn join its rounds once: {turn_row}"
    );
    assert_eq!(turn_row["first_turn_prompt_tokens"], 100, "{turn_row}");
    let ratio = turn_row["cache_ratio"].as_f64().expect("turn cache ratio");
    assert!((ratio - 0.4).abs() < 1e-9, "40/100: {turn_row}");

    let eval_row = &rows[row_index("eval_join@1")];
    assert_eq!(eval_row["calls"], 2, "{eval_row}");
    assert_eq!(
        eval_row["turn_count"], 2,
        "two eval cases sharing one hash do not multiply turns: {eval_row}"
    );
    assert_eq!(
        eval_row["first_turn_prompt_tokens"], 200,
        "the first eval model call is joined once: {eval_row}"
    );
    let ratio = eval_row["cache_ratio"].as_f64().expect("eval cache ratio");
    assert!((ratio - 0.5).abs() < 1e-9, "100/200: {eval_row}");

    let audit_row = &rows[row_index("audit_join@1")];
    assert_eq!(audit_row["calls"], 1, "{audit_row}");
    assert_eq!(
        audit_row["turn_count"], 0,
        "the audit's own call is not a subject turn: {audit_row}"
    );
    assert!(
        audit_row.get("first_turn_prompt_tokens").is_none()
            || audit_row["first_turn_prompt_tokens"].is_null(),
        "audit token metrics are excluded: {audit_row}"
    );
}
