//! T13 — a tenant's BYO OpenAPI toolkit imports, passes the publication gate and publishes end
//! to end, leaving a real toolkit row.
//!
//! @verify=TOOL.11
//! Scenario: the BYO publication surface is satisfied or waived

#[path = "support/mod.rs"]
mod support;

use serde_json::{Value, json};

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

    let mut request = json!({ "draft_id": draft_id });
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
                request = json!({ "draft_id": draft_id, "approval_id": approval_id });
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
