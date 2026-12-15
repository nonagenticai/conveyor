//! The two `coding_jobs.*` externals: the caller's tenant on the wire, and the caller's body
//! passed through verbatim (S09 §5.1/§5.3, build-order item 11).
//!
//! This lives in its own test binary because it sets `CONVEYOR_EXTERNAL_CODING_URL`: `set_var` is
//! process-wide and unsafe in edition 2024, and a second env-setting test in the same binary would
//! race `external_actions.rs`'s fixtures URL. One binary, one env key, one runtime.

mod support;

use std::sync::Arc;

use serde_json::{Value, json};

// @verify=EXT.PATH.3 — the coding-jobs stub routes its declared /api/jobs path explicitly
// (an undeclared path is 404) and the test asserts the path reached on the wire.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_coding_job_carries_the_callers_tenant_and_verbatim_body() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // A stub that records the coding call's headers and body. The engine passes the input
    // verbatim, so the body it receives is the caller's create document unchanged.
    type Seen = Arc<
        tokio::sync::Mutex<Option<(axum::http::Uri, axum::http::HeaderMap, serde_json::Value)>>,
    >;
    let seen: Seen = Arc::new(tokio::sync::Mutex::new(None));
    // Route the declared `/api/jobs` path explicitly: an undeclared path is 404, so the call's
    // path is proven by the route it reached rather than by a catch-all (#2594, EXT.PATH.3).
    let app = axum::Router::new()
        .route(
            "/api/jobs",
            axum::routing::post({
                let seen = Arc::clone(&seen);
                move |uri: axum::http::Uri,
                      headers: axum::http::HeaderMap,
                      axum::Json(body): axum::Json<serde_json::Value>| {
                    let seen = Arc::clone(&seen);
                    async move {
                        *seen.lock().await = Some((uri, headers, body));
                        axum::Json(json!({"id": "job-1", "status": "queued"}))
                    }
                }
            }),
        )
        .fallback(|| async {
            (
                axum::http::StatusCode::NOT_FOUND,
                axum::Json(json!({"error": "undeclared coding stub path"})),
            )
        });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let addr = listener.local_addr().expect("stub addr");
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    support::set_env("CONVEYOR_EXTERNAL_CODING_URL", &format!("http://{addr}"));

    let running = support::Running::start(&pg).await;
    let body = json!({
        "kind": "test",
        "input": {"source": {"kind": "inline", "files": [{"path": "src/lib.rs", "text": ""}]}},
        "timeout_seconds": 120,
    });
    let (status, response) = running
        .invoke(
            "coding_jobs.create",
            "dev:alice",
            body.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{response}");
    assert_eq!(
        response["output"],
        json!({"id": "job-1", "status": "queued"})
    );

    let expected = seeded.tenant.to_string();
    let (uri, headers, sent) = seen.lock().await.clone().expect("the stub was called");
    assert_eq!(
        uri.path(),
        "/api/jobs",
        "coding_jobs.create reaches its declared /api/jobs path"
    );
    assert_eq!(
        headers
            .get(conveyor_actions::invoke::TENANT_HEADER)
            .and_then(|value| value.to_str().ok()),
        Some(expected.as_str()),
        "the coding service sees the caller's tenant"
    );
    assert!(
        headers.get("x-actor-id").is_none(),
        "only model calls carry the billing actor: a coding job is not billed to a principal"
    );
    assert!(
        headers.get("x-project-id").is_none(),
        "only model calls carry the billing project"
    );
    assert_eq!(sent, body, "an external input is passed through verbatim");

    running.shutdown().await;
    task.abort();
}

/// @verify=CW-1.2 — the create schema mirrors the coding job contract: the kinds the service
/// accepts, the workspace source, the evaluate/repo_create/options/upgrade fields, the delivery
/// options, and neither the dropped top-level workspace fields nor the rejected parity stubs.
#[test]
fn the_create_schema_mirrors_the_coding_contract() {
    let registry = conveyor_actions::registry::registry();
    let schema = registry
        .get("coding_jobs.create")
        .expect("declared")
        .input_schema();
    let properties = schema["properties"].as_object().expect("properties");
    assert!(!properties.contains_key("workspace_id"), "{schema}");
    assert!(!properties.contains_key("workspace"), "{schema}");

    let kind = deref(&schema, &schema["properties"]["kind"]);
    let kinds: Vec<String> = if let Some(values) = kind["enum"].as_array() {
        values
            .iter()
            .filter_map(serde_json::Value::as_str)
            .map(str::to_owned)
            .collect()
    } else {
        kind["oneOf"]
            .as_array()
            .map(|variants| {
                variants
                    .iter()
                    .filter_map(|variant| variant["const"].as_str())
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default()
    };
    for expected in [
        "evaluate",
        "format",
        "lock",
        "repo_create",
        "sbom",
        "image_scan",
    ] {
        assert!(
            kinds.iter().any(|value| value == expected),
            "kind {expected} missing: {kinds:?}"
        );
    }
    for rejected in ["parity_schema", "parity_behaviour", "parity_perf"] {
        assert!(
            !kinds.iter().any(|value| value == rejected),
            "rejected kind {rejected} must not be offered: {kinds:?}"
        );
    }

    let input = deref(&schema, &schema["properties"]["input"]);
    let input_props = input["properties"].as_object().expect("input properties");
    for field in [
        "options",
        "evaluate",
        "repo_create",
        "upgrade",
        "read",
        "source",
    ] {
        assert!(
            input_props.contains_key(field),
            "input.{field} missing from {input}"
        );
    }

    // The source discriminator names the workspace kind and the output spec carries the
    // iterative-delivery options.
    let source = deref(&schema, non_null(&schema, &input_props["source"]));
    let source_text = serde_json::to_string(source).expect("serialise");
    assert!(
        source_text.contains("\"workspace\""),
        "source names the workspace kind: {source_text}"
    );
    let output = deref(&schema, non_null(&schema, &input_props["output"]));
    let output_text = serde_json::to_string(output).expect("serialise");
    for field in ["branch", "commit_message", "draft"] {
        assert!(
            output_text.contains(field),
            "output.{field} missing: {output_text}"
        );
    }

    // A workspace-source evaluate body validates at the broker.
    let body = json!({
        "kind": "evaluate",
        "input": {
            "source": {"kind": "workspace", "id": "ws-1"},
            "evaluate": {
                "changes": [{"op": "write", "path": "a.txt", "text": "x\n"}],
                "expected_revision": 2
            },
            "options": {"test_filter": "test(needle)"}
        }
    });
    let errors = conveyor_actions::spec::validate_input(&schema, &body);
    assert!(errors.is_empty(), "the evaluate body validates: {errors:?}");
}

/// Resolve a local `$ref` against the schema root (schemars emits definitions under `$defs`).
fn deref<'a>(root: &'a Value, schema: &'a Value) -> &'a Value {
    let Some(reference) = schema.get("$ref").and_then(Value::as_str) else {
        return schema;
    };
    let path = reference
        .strip_prefix("#/")
        .unwrap_or_else(|| panic!("not a local ref: {reference}"));
    let mut current = root;
    for segment in path.split('/') {
        let segment = segment.replace("~1", "/").replace("~0", "~");
        current = current
            .get(&segment)
            .unwrap_or_else(|| panic!("unresolved ref {reference}"));
    }
    current
}

/// Resolve an `Option<T>` schema's non-null branch (`anyOf: [T, null]`).
fn non_null<'a>(root: &'a Value, schema: &'a Value) -> &'a Value {
    let Some(branches) = schema.get("anyOf").and_then(Value::as_array) else {
        return schema;
    };
    let chosen = branches
        .iter()
        .find(|branch| branch.get("type").and_then(Value::as_str) != Some("null"))
        .unwrap_or_else(|| panic!("no non-null branch in {schema}"));
    deref(root, chosen)
}
