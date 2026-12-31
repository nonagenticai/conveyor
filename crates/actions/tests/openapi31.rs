//! T15-R1 — an OpenAPI 3.1 document whose schema carries a typed `$ref` is refused with a
//! typed error, not silently imported and not reported as a parse failure.
//!
//! @verify=TOOL.10
//! Scenario: an OpenAPI 3.1 typed ref is refused with a typed error
//!
//! @verify=t15-wp0.2
//! Scenario: a 3.1 document the import cannot carry whole is refused and leaves no draft
//!
//! @verify=OAPAR.7
//! Scenario: what is still not carried is refused by name
//!
//! @verify=OAPAR.8
//! Scenario: a document expands within a fixed bound or is refused by name
//!
//! @verify=OAPAR.10
//! Scenario: a path item keeps its own members beside a reference or is refused by name

use crate::support;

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

/// A document with one importable operation beside `path`, whose item the import cannot carry.
fn beside_a_good_operation(path: &str, item: Value) -> Value {
    let mut paths = serde_json::Map::new();
    paths.insert(
        "/good".to_owned(),
        json!({"get": {"operationId": "good", "responses": {"200": {"description": "ok"}}}}),
    );
    paths.insert(path.to_owned(), item);
    json!({
        "openapi": "3.1.0",
        "info": {"title": "Partial", "version": "1.0.0"},
        "paths": paths,
        "components": {"schemas": {
            "Body": {
                "type": "object",
                "properties": {"m": {"$ref": "#/components/schemas/M", "type": "string"}},
                "additionalProperties": false
            },
            "M": {"type": "integer"}
        }, "securitySchemes": {
            "key": {"type": "apiKey", "in": "query", "name": "key"}
        }}
    })
}

/// T15-R1 — each of these imported on main at `ccadabac0b` with the construct silently dropped,
/// and `tool_authoring.validate` called the draft valid.
#[tokio::test]
async fn an_openapi31_document_imports_whole_or_leaves_no_draft() {
    let pg = support::Pg::fresh().await;
    let _ = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let ok = json!({"200": {"description": "ok"}});

    let cases = [
        (
            "nested_typed_ref",
            "openapi_typed_ref",
            beside_a_good_operation(
                "/x",
                json!({"post": {
                    "operationId": "x",
                    "requestBody": {"content": {"application/json": {
                        "schema": {"$ref": "#/components/schemas/Body"}
                    }}},
                    "responses": ok
                }}),
            ),
        ),
        (
            "external_path_item",
            "openapi_unresolved_ref",
            beside_a_good_operation(
                "/lost",
                json!({"$ref": "https://example.com/paths.json#/lost"}),
            ),
        ),
        (
            "head_operation",
            "openapi_method_unsupported",
            beside_a_good_operation(
                "/lost",
                json!({"head": {"operationId": "lost", "responses": ok}}),
            ),
        ),
        (
            "required_header",
            "openapi_parameter_unsupported",
            beside_a_good_operation(
                "/items",
                json!({"get": {
                    "operationId": "items",
                    "parameters": [{
                        "name": "X-Region", "in": "header", "required": true,
                        "schema": {"type": "string"}
                    }],
                    "responses": ok
                }}),
            ),
        ),
        (
            "object_query",
            "openapi_parameter_unsupported",
            beside_a_good_operation(
                "/items",
                json!({"get": {
                    "operationId": "items",
                    "parameters": [{
                        "name": "filter", "in": "query", "style": "deepObject",
                        "schema": {"type": "object"}
                    }],
                    "responses": ok
                }}),
            ),
        ),
        (
            "unresolved_parameter",
            "openapi_unresolved_ref",
            beside_a_good_operation(
                "/items",
                json!({"get": {
                    "operationId": "items",
                    "parameters": [{"$ref": "#/components/parameters/Absent"}],
                    "responses": ok
                }}),
            ),
        ),
        (
            "api_key",
            "openapi_security_unsupported",
            beside_a_good_operation(
                "/items",
                json!({"get": {
                    "operationId": "items",
                    "security": [{"key": []}],
                    "responses": ok
                }}),
            ),
        ),
        (
            "multipart_body",
            "openapi_request_body_unsupported",
            beside_a_good_operation(
                "/upload",
                json!({"post": {
                    "operationId": "upload",
                    "requestBody": {"content": {"multipart/form-data": {
                        "schema": {"type": "object"}
                    }}},
                    "responses": ok
                }}),
            ),
        ),
    ];
    for (key, code, document) in cases {
        let (status, body) = running
            .invoke(
                "toolkits.import_openapi",
                "dev:alice",
                json!({
                    "key": key,
                    "title": key,
                    "document": document,
                    "base_url": "https://partial.example.com",
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 422, "{key} is refused: {body}");
        assert_eq!(body["errors"][0]["code"], code, "{key}: {body}");
    }

    let drafts: i64 =
        sqlx::query_scalar("SELECT count(*) FROM governed_asset WHERE kind = 'tool_draft'")
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the drafts");
    assert_eq!(drafts, 0, "a refused document leaves no draft");
}

/// The status and body of one import.
async fn import(running: &support::Running, key: &str, document: &Value) -> (u16, Value) {
    running
        .invoke(
            "toolkits.import_openapi",
            "dev:alice",
            json!({
                "key": key,
                "title": key,
                "document": document,
                "base_url": "https://whole.example.com",
            }),
            None,
            None,
            None,
        )
        .await
}

async fn draft_count(pg: &support::Pg) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM governed_asset WHERE kind = 'tool_draft'")
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the drafts")
}

/// `POST /x` whose body refers to six levels of components, four references each, that end in a
/// description of `leaf` bytes. It expands to 4096 copies of that description.
fn six_levels(leaf: usize) -> Value {
    let mut schemas = serde_json::Map::new();
    for level in 0..6 {
        let next = json!({"$ref": format!("#/components/schemas/L{}", level + 1)});
        schemas.insert(
            format!("L{level}"),
            json!({
                "type": "object",
                "properties": {"a": next, "b": next, "c": next, "d": next},
                "additionalProperties": false
            }),
        );
    }
    schemas.insert(
        "L6".to_owned(),
        json!({"type": "string", "description": "d".repeat(leaf)}),
    );
    json!({
        "openapi": "3.1.0",
        "info": {"title": "Levels", "version": "1.0.0"},
        "paths": {"/x": {"post": {
            "operationId": "x",
            "requestBody": {"content": {"application/json": {
                "schema": {"$ref": "#/components/schemas/L0"}
            }}},
            "responses": {"200": {"description": "ok"}}
        }}},
        "components": {"schemas": schemas}
    })
}

#[tokio::test]
async fn a_document_expands_within_a_fixed_bound_or_is_refused() {
    let pg = support::Pg::fresh().await;
    let _ = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = import(&running, "past_the_bound", &six_levels(20 * 1024)).await;
    // The code alone: an unexpected answer holds the whole expansion.
    let code = body["errors"][0]["code"].as_str().unwrap_or_default();
    assert_eq!((status, code), (422, "openapi_too_large"));
    assert_eq!(draft_count(&pg).await, 0, "a refused document leaves none");

    // The same shape with a short description stays importable.
    let (status, _) = import(&running, "within_the_bound", &six_levels(8)).await;
    assert_eq!(status, 201);
    assert_eq!(draft_count(&pg).await, 1);
}

#[tokio::test]
async fn a_path_item_keeps_its_members_beside_a_reference_or_is_refused() {
    let pg = support::Pg::fresh().await;
    let _ = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let document = |version: &str, item: Value| {
        json!({
            "openapi": version,
            "info": {"title": "Shared", "version": "1.0.0"},
            "paths": {"/x": item},
            "components": {
                "x-items": {
                    "Shared": {"get": {
                        "operationId": "shared",
                        "responses": {"200": {"description": "ok"}}
                    }},
                    "Linked": {
                        "$ref": "#/components/x-items/Shared",
                        "parameters": [
                            {"name": "q", "in": "query", "schema": {"type": "string"}}
                        ]
                    }
                },
                "x-operations": {"Read": {
                    "operationId": "read",
                    "responses": {"200": {"description": "ok"}}
                }}
            }
        })
    };
    let shared = "#/components/x-items/Shared";
    let read = "#/components/x-operations/Read";
    let parameters = json!([{"name": "q", "in": "query", "schema": {"type": "string"}}]);
    let operation = json!({"operationId": "own", "responses": {"200": {"description": "ok"}}});

    let mut answers = Vec::new();
    let mut expected = Vec::new();
    for version in ["3.0.3", "3.1.0"] {
        for (name, item, refused) in [
            (
                "parameters",
                json!({"$ref": shared, "parameters": parameters}),
                true,
            ),
            (
                "operation",
                json!({"$ref": shared, "post": operation}),
                true,
            ),
            (
                "linked",
                json!({"$ref": "#/components/x-items/Linked"}),
                true,
            ),
            (
                "operation_parameters",
                json!({"get": {"$ref": read, "parameters": parameters}}),
                true,
            ),
            // The import reads the effect class, so it is a member like any other.
            (
                "operation_effect",
                json!({"get": {"$ref": read, "x-effect": "destructive"}}),
                true,
            ),
            // An annotation changes nothing about the calls.
            (
                "annotated",
                json!({"$ref": shared, "summary": "Shared"}),
                false,
            ),
        ] {
            let key = format!("{name}_{}", version.replace('.', "_"));
            let (status, body) = import(&running, &key, &document(version, item)).await;
            let code = body["errors"][0]["code"].as_str().unwrap_or_default();
            answers.push(format!("{key}: {status} {code}"));
            expected.push(if refused {
                format!("{key}: 422 openapi_ref_sibling")
            } else {
                format!("{key}: 201 ")
            });
        }
    }
    assert_eq!(answers, expected);
}
