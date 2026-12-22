//! T13 — a tenant's BYO OpenAPI toolkit imports, passes the publication gate and publishes end
//! to end, leaving a real toolkit row.
//!
//! @verify=TOOL.11
//! Scenario: the BYO publication surface is satisfied or waived

use crate::support;

use serde_json::{Value, json};
use uuid::Uuid;

/// A live authoring-job grant binding (ceiling write) for `tools.publish`.
async fn authoring_grant(
    pg: &support::Pg,
    tenant: conveyor_domain::TenantId,
    tenant_id: Uuid,
) -> Uuid {
    let mut tx = conveyor_store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scoped tx");
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, 'BYO authoring')
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(format!("BYO-{}", Uuid::now_v7().simple()))
    .fetch_one(&mut *tx)
    .await
    .expect("insert the project");
    let run_id: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status) VALUES ($1, $2, 'running')
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(project_id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the run");
    let key = format!("grant_{}", Uuid::now_v7().simple());
    let toolkit_id: Uuid = sqlx::query_scalar(
        "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, auth_adapter,
                              owner, status, meta)
         VALUES ($1, $2, 1, 'Authoring grant', $2, 'none', 'tenant', 'published',
                 '{\"catalog\":\"tenant\"}'::jsonb)
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(&key)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the grant toolkit");
    let binding_id: Uuid = sqlx::query_scalar(
        "INSERT INTO tool_binding (tenant_id, run_id, toolkit_id, effect_ceiling)
         VALUES ($1, $2, $3, 'write') RETURNING id",
    )
    .bind(tenant_id)
    .bind(run_id)
    .bind(toolkit_id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the grant binding");
    tx.commit().await.expect("commit the grant");
    binding_id
}

/// One read-only BYO operation: no write contract, so the publication gate's effect ceiling is
/// satisfied without a binding.
fn byo_document() -> Value {
    json!({
        "openapi": "3.1.0",
        "info": {"title": "BYO weather", "version": "1.0.0"},
        "paths": {
            "/forecast": {
                "get": {
                    "operationId": "byo_weather.forecast",
                    "summary": "Read the forecast",
                    "responses": {
                        "200": {
                            "description": "the forecast",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "type": "object",
                                        "properties": {"summary": {"type": "string"}},
                                        "additionalProperties": false
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    })
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

#[tokio::test]
async fn a_byo_toolkit_publishes_or_is_waived() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, imported) = running
        .invoke(
            "toolkits.import_openapi",
            "dev:alice",
            json!({
                "key": "byo_weather",
                "title": "BYO weather",
                "document": byo_document(),
                "base_url": "https://byo-weather.example.com",
            }),
            None,
            None,
            None,
        )
        .await;
    assert!(
        (200..300).contains(&status),
        "the BYO draft imports: {imported}"
    );
    let draft_id = output(&imported)["draft_id"]
        .as_str()
        .expect("the imported draft id")
        .to_owned();

    // §11.5 item 1: a passing recorded replay for the operation admits publication.
    let (status, body) = running
        .invoke(
            "tool_authoring.test",
            "dev:alice",
            json!({
                "draft_id": draft_id,
                "replay": {
                    "operation": "byo_weather.forecast",
                    "request": {},
                    "response": {"status": 200, "body": {}}
                }
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "the recorded replay: {body}");
    assert_eq!(output(&body)["passed"], true, "the replay passes: {body}");
    let binding_id = authoring_grant(&pg, seeded.tenant, seeded.tenant_id).await;

    let mut request = json!({ "draft_id": draft_id, "binding_id": binding_id });
    // At most two distinct human decisions: publish, decide a pending gate, and publish again.
    let reviewers = [support::REVIEWER, support::REVIEWER_TWO];
    let mut published = None;
    for attempt in 0..=reviewers.len() {
        let (status, body) = running
            .invoke(
                "tools.publish",
                "dev:alice",
                request.clone(),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "the publish request: {body}");
        let answer = output(&body).clone();
        match answer["outcome"].as_str() {
            Some("published") => {
                published = Some(answer);
                break;
            }
            Some("pending_approval") => {
                let approval_id = answer["approval_id"]
                    .as_str()
                    .expect("the pending publication gate id")
                    .to_owned();
                let reviewer = *reviewers
                    .get(attempt)
                    .expect("a distinct human decides each pending gate");
                let (status, decided) = running
                    .invoke(
                        "approvals.decide",
                        reviewer,
                        json!({"approval_id": approval_id, "decision": "approve"}),
                        None,
                        None,
                        None,
                    )
                    .await;
                assert_eq!(status, 200, "decide the publication gate: {decided}");
                request = json!({
                    "draft_id": draft_id,
                    "approval_id": approval_id,
                    "binding_id": binding_id
                });
            }
            other => panic!("unexpected publication outcome {other:?}: {answer}"),
        }
    }
    let published = published.unwrap_or_else(|| panic!("the BYO toolkit did not publish"));
    assert!(
        published["toolkit_id"].as_str().is_some(),
        "the published toolkit id: {published}"
    );

    // The row reads back: exactly one published tenant toolkit under the key.
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped read");
    let (rows,): (i64,) = sqlx::query_as(
        "SELECT count(*) FROM toolkit
          WHERE tenant_id = $1 AND key = 'byo_weather' AND status = 'published'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&mut *tx)
    .await
    .expect("count the published toolkit");
    tx.commit().await.expect("commit the read");
    assert_eq!(rows, 1, "the BYO toolkit is a live published row");
}
