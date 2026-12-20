//! T15-R1 — an OpenAPI 3.1 document whose schema carries a typed `$ref` is refused with a
//! typed error, not silently imported and not reported as a parse failure.
//!
//! @verify=TOOL.10
//! Scenario: an OpenAPI 3.1 typed ref is refused with a typed error

#[path = "support/mod.rs"]
mod support;

use serde_json::{Value, json};

/// One OpenAPI 3.1 operation whose request schema is `{"$ref": …, "type": …}` — legal in JSON
/// Schema 2020-12, but not in the conveyor's resolved draft schema.
fn typed_ref_document() -> Value {
    json!({
        "openapi": "3.1.0",
        "info": {"title": "Typed ref", "version": "1.0.0"},
        "paths": {
            "/echo": {
                "post": {
                    "operationId": "typed_ref.echo",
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
                    "responses": {
                        "200": {"description": "the echo"}
                    }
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
    })
}

#[tokio::test]
async fn an_openapi31_typed_ref_is_refused() {
    let pg = support::Pg::fresh().await;
    let _ = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "toolkits.import_openapi",
            "dev:alice",
            json!({
                "key": "typed_ref",
                "title": "Typed ref",
                "document": typed_ref_document(),
                "base_url": "https://typed-ref.example.com",
            }),
            None,
            None,
            None,
        )
        .await;

    assert_eq!(status, 422, "the typed $ref is refused: {body}");
    let text = body.to_string();
    assert!(
        text.contains("openapi_typed_ref"),
        "the refusal is a typed error, not a parse failure: {text}"
    );
}
