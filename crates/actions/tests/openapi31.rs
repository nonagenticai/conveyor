//! T13 toolkit catalogue, #2092 slice B — TOOL.10: an OpenAPI 3.1 typed `$ref` is refused with a
//! typed error (T15-R1).
//!
//! `crates/actions/tests/openapi31.rs::an_openapi31_typed_ref_is_refused` is the scenario's
//! `Verify:` target. `crate::ingest::resolve` drops a `$ref`'s siblings; the import may not
//! resolve a document whose meaning it cannot preserve, so `parse_openapi` refuses it with
//! `unsupported_ref_siblings` instead of silently importing a partial operation. T15-R1 is
//! recorded closed by this fixture.

// @verify=TOOL.10
mod support;

use conveyor_store::begin_scoped;
use serde_json::json;

#[tokio::test(flavor = "multi_thread")]
async fn an_openapi31_typed_ref_is_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // The 3.1 fixture: `$ref` with a sibling `type` — a typed reference. Resolving it would drop
    // the sibling, so the import must refuse rather than silently narrow the schema.
    let document = json!({
        "openapi": "3.1.0",
        "info": {"title": "Typed ref", "version": "1.0.0"},
        "paths": {
            "/echo": {
                "post": {
                    "operationId": "echo",
                    "summary": "Echo a message",
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": {
                                    "$ref": "#/components/schemas/Echo",
                                    "type": "object"
                                }
                            }
                        }
                    },
                    "responses": {"200": {"description": "ok"}}
                }
            }
        },
        "components": {
            "schemas": {
                "Echo": {
                    "type": "object",
                    "properties": {"message": {"type": "string"}},
                    "additionalProperties": false
                }
            }
        }
    });

    let (status, body) = running
        .invoke(
            "toolkits.import_openapi",
            "dev:alice",
            json!({
                "key": "typed_ref",
                "title": "Typed ref",
                "document": document,
                "base_url": "https://typed-ref.example.test"
            }),
            None,
            None,
            None,
        )
        .await;

    assert_eq!(
        status, 422,
        "the typed refusal, not a parse failure: {body}"
    );
    assert_eq!(body["type"], "action-invalid-input", "{body}");
    let errors = body["errors"]
        .as_array()
        .unwrap_or_else(|| panic!("the refusal carries field errors: {body}"));
    assert!(
        errors
            .iter()
            .any(|error| error["code"] == "unsupported_ref_siblings"
                && error["detail"]
                    .as_str()
                    .unwrap_or_default()
                    .contains("$ref")),
        "the error names the unsupported construct: {body}"
    );

    // Never a silent partial import: the refusal wrote no draft.
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let drafts: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM governed_asset
          WHERE tenant_id = $1 AND kind = 'tool_draft'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&mut *tx)
    .await
    .expect("count the drafts");
    tx.commit().await.expect("commit");
    assert_eq!(drafts, 0, "a refused import writes no draft");
}
