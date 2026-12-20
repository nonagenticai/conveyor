//! T13 — `tools.call` refuses an input field the tool's closed `input_schema` does not declare
//! (SPEC_V2 §11.3 step 3; issue #2092).
//!
//! @verify=TOOL.7
//!
//! The broker validates the tool's `input` document with [`validate_input`] against the pinned
//! version's schema and maps any error to `422 tool_input_invalid`, naming the offending field.
//! These tests prove the closed-schema half directly on that same function, so a schema change
//! that silently widens the input is caught here rather than at a destination.

#[path = "support/mod.rs"]
mod support;

use conveyor_actions::spec::validate_input;
use conveyor_actions::{Authority, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_store::begin_scoped;
use serde_json::json;
use uuid::Uuid;

/// A published tool's closed input schema: one declared field and no others.
fn closed_tool_schema() -> serde_json::Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["query"],
        "properties": {"query": {"type": "string"}}
    })
}

#[test]
fn an_extra_input_field_is_refused() {
    let errors = validate_input(
        &closed_tool_schema(),
        &json!({"query": "select 1", "password": "hunter2"}),
    );

    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].field, "password", "{errors:?}");
    assert_eq!(errors[0].code, "unknown_field", "{errors:?}");
    assert!(
        errors[0].detail.contains("not a member"),
        "the refusal must say the field is undeclared: {errors:?}"
    );
}

#[test]
fn the_declared_input_still_passes() {
    let errors = validate_input(&closed_tool_schema(), &json!({"query": "select 1"}));
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn a_closed_schema_with_no_properties_refuses_every_member() {
    // A closed object that declares no members accepts nothing. The refusal must not depend on a
    // `properties` map being present.
    let schema = json!({"type": "object", "additionalProperties": false});
    let errors = validate_input(&schema, &json!({"surprise": true}));

    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].field, "surprise", "{errors:?}");
    assert_eq!(errors[0].code, "unknown_field", "{errors:?}");
}

/// @verify=PBF-25.2 — AS-25 svc-25.2: schema-invalid input is refused with 422 before the
/// backend and writes no `tool_call` row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_schema_invalid_call_is_refused_and_writes_no_tool_call_row() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let schema = json!({
        "type": "object",
        "properties": {"message": {"type": "string"}},
        "required": ["message"],
        "additionalProperties": false
    });

    let run_id: Uuid = {
        let mut tx = begin_scoped(&pg.owner, seeded.tenant)
            .await
            .expect("scope the run fixture");
        let project_id: Uuid = sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, $3) RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(format!("WIT-{}", Uuid::now_v7().simple()))
        .bind("Proof bridge witness")
        .fetch_one(&mut *tx)
        .await
        .expect("insert project");
        let run_id: Uuid = sqlx::query_scalar(
            "INSERT INTO run (tenant_id, project_id, status)
             VALUES ($1, $2, 'running') RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(project_id)
        .fetch_one(&mut *tx)
        .await
        .expect("insert run");
        let toolkit_id: Uuid = sqlx::query_scalar(
            "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, owner, status,
                                  auth_adapter)
             VALUES ($1, 'fixtures', 1, 'fixtures toolkit', 'fixtures', 'platform', 'published',
                     'none') RETURNING id",
        )
        .bind(seeded.tenant_id)
        .fetch_one(&mut *tx)
        .await
        .expect("insert toolkit");
        sqlx::query(
            "INSERT INTO tool (tenant_id, toolkit_id, key, input_schema, effect, timeout_secs,
                               handler_action, status)
             VALUES ($1, $2, 'echo', $3, 'read', 30, 'fixtures.echo', 'published')",
        )
        .bind(seeded.tenant_id)
        .bind(toolkit_id)
        .bind(&schema)
        .execute(&mut *tx)
        .await
        .expect("insert tool");
        sqlx::query(
            "INSERT INTO tool_binding (tenant_id, run_id, toolkit_id, effect_ceiling, enabled)
             VALUES ($1, $2, $3, 'read', true)",
        )
        .bind(seeded.tenant_id)
        .bind(run_id)
        .bind(toolkit_id)
        .execute(&mut *tx)
        .await
        .expect("insert tool binding");
        tx.commit().await.expect("commit the tool fixture");
        run_id
    };

    let request = InvokeRequest {
        credential_alias: None,
        action: "tools.call".to_owned(),
        input: json!({"run_id": run_id, "tool": "fixtures.echo", "input": {"message": 42}}),
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: seeded.user_id,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Role,
        request_id: Some(format!("rid-proof-{}", Uuid::now_v7())),
        trace_id: Some("trace-proof-bridge".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    };
    let refused = invoke(&pg.runtime, registry(), seeded.tenant, request)
        .await
        .expect_err("schema-invalid input is refused with 422");
    assert_eq!(refused.status, 422, "{refused:?}");

    let rows: i64 =
        sqlx::query_scalar("SELECT count(*) FROM tool_call WHERE tenant_id = $1 AND run_id = $2")
            .bind(seeded.tenant_id)
            .bind(run_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count tool_call rows");
    assert_eq!(rows, 0, "a refused call writes no tool_call row");
}
