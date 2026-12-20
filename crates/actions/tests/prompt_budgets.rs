//! Unit 6 — `prompt_budgets.report`: grouped by compiled prompt identity, joined to the FIRST
//! inference call per `(run_id, run_step_id, prompt_sha256)`, and flagging only section-budget
//! miscalibration (measured rendered chars vs authored section budgets), never comparing tokens
//! with characters.

mod support;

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
