//! S16 — `inference_calls.list` and `inference_usage.report` over a seeded ledger.

#[path = "support/mod.rs"]
mod support;

use serde_json::{Value, json};

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_list_filters_and_the_report_groups_on_the_served_model() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    sqlx::query(
        "INSERT INTO inference_call
             (tenant_id, caller_kind, model, served_model, prompt_tokens, completion_tokens,
              total_tokens, cache_creation_input_tokens, cache_read_input_tokens, cache_status)
         VALUES
             ($1, 'other', 'alias', 'served-a', 10, 2, 12, 0, 5, 'hit'),
             ($1, 'other', 'alias', NULL,       10, 2, 12, 3, 0, 'write'),
             ($1, 'other', 'alias', NULL,       10, 2, 12, 0, 0, 'miss')",
    )
    .bind(seeded.tenant.as_uuid())
    .execute(&pg.super_pool)
    .await
    .expect("seed the ledger");

    let (status, body) = running
        .invoke(
            "inference_calls.list",
            TOKEN,
            json!({"cache_status": "hit"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = output(&body)["items"].as_array().expect("items");
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["cache_status"].as_str(), Some("hit"));
    assert_eq!(items[0]["served_model"].as_str(), Some("served-a"));

    let (status, body) = running
        .invoke(
            "inference_usage.report",
            TOKEN,
            json!({
                "since": "2020-01-01T00:00:00Z",
                "until": "2030-01-01T00:00:00Z",
                "group_by": "model",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let rows = output(&body)["rows"].as_array().expect("rows");
    assert_eq!(rows.len(), 2, "served-a and the alias fallback: {body}");
    let served = rows
        .iter()
        .find(|row| row["bucket"] == "served-a")
        .expect("served bucket");
    assert_eq!(served["calls"].as_i64(), Some(1));
    assert_eq!(served["hits"].as_i64(), Some(1));
    assert_eq!(served["hit_ratio"].as_f64(), Some(1.0));
    assert_eq!(
        served["priced_calls"].as_i64(),
        Some(0),
        "no commercial price row names served-a"
    );
    assert_eq!(
        served["unpriced_calls"].as_i64(),
        Some(1),
        "an unpriced model is counted, never rendered as free-priced"
    );
    assert_eq!(
        served["cost_usd"]
            .as_str()
            .and_then(|raw| raw.parse::<f64>().ok()),
        Some(0.0),
        "money is a decimal STRING; an unpriced call contributes zero; row: {served}"
    );
    let alias = rows
        .iter()
        .find(|row| row["bucket"] == "alias")
        .expect("alias bucket");
    assert_eq!(alias["calls"].as_i64(), Some(2));
    assert_eq!(alias["writes"].as_i64(), Some(1));
    assert_eq!(alias["misses"].as_i64(), Some(1));

    // A window that starts after every row is empty, not an error.
    let (status, body) = running
        .invoke(
            "inference_usage.report",
            TOKEN,
            json!({
                "since": "2030-01-01T00:00:00Z",
                "until": "2030-01-02T00:00:00Z",
                "group_by": "day",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["rows"].as_array().map(Vec::len), Some(0));
}

/// @verify=REFVIEW.1 — a refused call's upstream status and cause class are readable through the
/// action, not only in psql.
///
/// The row is written by the #1660 writer's own shape (`insert_refusal_tx`), so the view is proven
/// against the producer it exists for.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_refused_rows_status_and_cause_are_listed() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the ledger write");
    conveyor_store::inference::insert_refusal_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::inference::NewRefusalCall {
            action_invocation_id: None,
            trace_id: Some("trace-view"),
            correlation_id: None,
            caller_kind: "other",
            run_id: None,
            run_step_id: None,
            conversation_turn_id: None,
            eval_run_id: None,
            prompt_ref: None,
            prompt_version: None,
            prompt_sha256: None,
            call_role: None,
            model: "local-llm",
            latency_ms: 12,
            outcome: "refused",
            status_code: Some(401),
            cause: "entitlement",
        },
    )
    .await
    .expect("insert the refusal");
    tx.commit().await.expect("commit the refusal");

    let (status, body) = running
        .invoke("inference_calls.list", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    let items = output(&body)["items"].as_array().expect("items");
    assert_eq!(items.len(), 1, "the refusal row: {body}");
    let row = &items[0];
    assert_eq!(row["outcome"].as_str(), Some("refused"));
    assert_eq!(row["status_code"].as_i64(), Some(401));
    assert_eq!(row["cause"].as_str(), Some("entitlement"));
    assert_eq!(row["model"].as_str(), Some("local-llm"));
}
