//! T13 toolkit catalogue, #2092 slice B — TOOL.7: a closed `input_schema` refuses an extra field.
//!
//! `crates/actions/tests/tool_input_schema.rs::an_extra_input_field_is_refused` is the scenario's
//! `Verify:` target. The refusal happens in the broker's schema step, before any gate, spend check
//! or destination call, so this test needs no live destination.

// @verify=TOOL.7
mod support;

use conveyor_store::begin_scoped;
use serde_json::json;
use uuid::Uuid;

#[tokio::test(flavor = "multi_thread")]
async fn an_extra_input_field_is_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // One published toolkit with a CLOSED input schema, bound to a run. Inserted directly so the
    // scenario's subject is the schema refusal, not the publication gate.
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("TS-{}", Uuid::now_v7().simple()))
    .bind("Closed schema proof")
    .fetch_one(&mut *tx)
    .await
    .expect("insert the project");
    let run_id: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status) VALUES ($1, $2, 'running') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the run");
    let toolkit_id: Uuid = sqlx::query_scalar(
        "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, auth_adapter,
                              owner, status)
         VALUES ($1, 'closed', 1, 'Closed schema', 'closed', 'none', 'tenant', 'published')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the toolkit");
    sqlx::query(
        "INSERT INTO tool (tenant_id, toolkit_id, key, input_schema, effect, timeout_secs,
                           handler_action, status)
         VALUES ($1, $2, 'echo', $3, 'read', 30, 'coding_jobs.create', 'published')",
    )
    .bind(seeded.tenant_id)
    .bind(toolkit_id)
    .bind(json!({
        "type": "object",
        "properties": {"message": {"type": "string"}},
        "required": ["message"],
        "additionalProperties": false
    }))
    .execute(&mut *tx)
    .await
    .expect("insert the tool");
    sqlx::query(
        "INSERT INTO tool_binding (tenant_id, run_id, toolkit_id, effect_ceiling, enabled)
         VALUES ($1, $2, $3, 'read', true)",
    )
    .bind(seeded.tenant_id)
    .bind(run_id)
    .bind(toolkit_id)
    .execute(&mut *tx)
    .await
    .expect("insert the binding");
    tx.commit().await.expect("commit the fixture");

    let (status, body) = running
        .invoke(
            "tools.call",
            "dev:alice",
            json!({
                "run_id": run_id,
                "tool": "closed.echo",
                "input": {"message": "hi", "extra": true}
            }),
            None,
            None,
            None,
        )
        .await;

    assert_eq!(status, 422, "an extra field is refused: {body}");
    assert_eq!(body["type"], "tool_input_invalid", "{body}");
    let errors = body["errors"]
        .as_array()
        .unwrap_or_else(|| panic!("the refusal carries field errors: {body}"));
    assert!(
        errors.iter().any(|error| error["field"]
            .as_str()
            .is_some_and(|field| field == "extra" || field == "input.extra")
            && error["code"] == "unknown_field"),
        "the error names the offending field: {body}"
    );
}
