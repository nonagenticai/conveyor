//! The four `fixtures.*` external actions (S04 §5.1): the happy path, a 4xx refusal, a 5xx
//! mapped to `502`, and the per-action circuit breaker. The stub is a real HTTP server; the
//! breaker counter (`hits`) is what proves an open breaker makes NO upstream call.

#[path = "support/mod.rs"]
mod support;

use conveyor_actions::ingest;
use serde_json::{Value, json};

const FIXTURE_SPEC: &[u8] = include_bytes!("fixtures/external/openapi.json");

/// @verify=UPR.1 an upstream entitlement refusal is typed
/// @verify=UPR.2 a caller-input refusal stays a 422
/// @verify=UPR.3 an entitlement refusal is an honest class, not a caller error
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_external_fixtures_behave_exactly_as_the_plan_states() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = support::Stub::start().await;
    support::set_env(support::STUB_ENV, &stub.base);
    let running = support::Running::start(&pg).await;

    // 1. echo: the happy path.
    let (status, body) = running
        .invoke(
            "fixtures.echo",
            "dev:alice",
            json!({"message": "hello"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body["output"],
        json!({"message": "hello", "service": "fixtures"})
    );

    // 2. fail: a 4xx is RFC 9457 `action-external-refused`, never a 500.
    let (status, body) = running
        .invoke(
            "fixtures.fail",
            "dev:alice",
            json!({"status": 404}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "action-external-refused");
    // The upstream's body is untrusted text (a prompt or a credential can be in it) and must be
    // logged, never echoed into the problem that the caller renders.
    let detail = body["detail"].as_str().expect("a problem detail");
    assert!(
        !detail.contains("{\"error\""),
        "the upstream body leaked into the detail: {detail}"
    );

    // 2a. an upstream entitlement refusal (401/402/403/407) is a typed 403, not a caller-error
    // 422: the service refused the engine's absent credential, not the caller's input (#2199).
    for code in [401_u64, 402, 403, 407] {
        let (status, body) = running
            .invoke(
                "fixtures.fail",
                "dev:alice",
                json!({"status": code}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 403, "{code}: {body}");
        assert_eq!(
            body["type"], "action-upstream-unauthenticated",
            "{code}: {body}"
        );
        // UPR.3: the honest entitlement class, never the caller-error class the old mapping
        // produced. The claim ledger reads this 403 as "grant gap", not "schema gate only".
        assert_ne!(
            status, 422,
            "{code}: an entitlement refusal is not a caller error"
        );
        let detail = body["detail"].as_str().expect("a problem detail");
        assert!(
            !detail.contains("{\"error\""),
            "{code}: the upstream body leaked into the detail: {detail}"
        );
    }

    // 2b. a genuine caller-input refusal still maps to `action-external-refused` 422.
    for code in [400_u64, 409, 422] {
        let (status, body) = running
            .invoke(
                "fixtures.fail",
                "dev:alice",
                json!({"status": code}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 422, "{code}: {body}");
        assert_eq!(body["type"], "action-external-refused", "{code}: {body}");
    }

    // 3. timeout: 504 upstream → 502 action-upstream-failed, five times.
    let before_timeouts = stub.hits.get();
    for attempt in 1..=5 {
        let (status, body) = running
            .invoke("fixtures.timeout", "dev:alice", json!({}), None, None, None)
            .await;
        assert_eq!(status, 502, "attempt {attempt}: {body}");
        assert_eq!(body["type"], "action-upstream-failed", "attempt {attempt}");
    }
    let after_five = stub.hits.get();
    assert_eq!(
        after_five,
        before_timeouts + 5,
        "each failure called upstream exactly once"
    );

    // 4. the breaker is open: 503 with NO upstream call.
    let (status, body) = running
        .invoke("fixtures.timeout", "dev:alice", json!({}), None, None, None)
        .await;
    assert_eq!(status, 503, "{body}");
    assert_eq!(body["type"], "action-circuit-open");
    assert_eq!(
        stub.hits.get(),
        after_five,
        "an open breaker must not reach the service"
    );

    // 5. the fixture document derives exactly the four compiled actions (no drift).
    let discovered = ingest::discover("fixtures", FIXTURE_SPEC, &[]).expect("parse");
    let names: Vec<&str> = discovered
        .iter()
        .map(|action| action.name.as_str())
        .collect();
    assert_eq!(
        names,
        vec![
            "fixtures.echo",
            "fixtures.fail",
            "fixtures.slow",
            "fixtures.timeout"
        ]
    );
    for action in &discovered {
        let compiled = conveyor_actions::registry::registry()
            .get(&action.name)
            .unwrap_or_else(|| panic!("{} is not compiled", action.name));
        assert_eq!(
            action.method,
            match &compiled.handler {
                conveyor_actions::HandlerRef::External { method, .. } => method.as_ref(),
                _ => panic!("{} is not external", action.name),
            }
        );
        assert_eq!(
            compiled.timeout_ms,
            if action.name == "fixtures.slow" {
                200
            } else {
                30_000
            }
        );
    }

    running.shutdown().await;
}

/// @verify=UPR.4 the six measured reads share the affected shape
/// #2199: the six read actions the 2026-12-10 Tier-A sweep measured refusing their upstream 401s
/// as 422 all send **no** tenant credential (`auth: None`), so their upstream entitlement refusal
/// reaches the typed arm in `invoke.rs` instead of the generic caller-input 422.
#[test]
fn the_six_measured_read_actions_send_no_credential() {
    let registry = conveyor_actions::registry::registry();
    for name in [
        "retrieval.query",
        "scientific_formal.translate",
        "scientific_formal.verify",
        "scientific_stats.confidence_interval",
        "scientific_stats.meta_analysis",
        "scientific_stats.trend",
    ] {
        let spec = registry
            .get(name)
            .unwrap_or_else(|| panic!("{name} is not registered"));
        match &spec.handler {
            conveyor_actions::HandlerRef::External { auth, .. } => assert!(
                auth.is_none(),
                "{name} must send no credential to reach the entitlement arm"
            ),
            _ => panic!("{name} is not an external action"),
        }
    }
}

/// The two coding actions are the only externals that submit a job rather than read a display:
/// their bodies are the coding service's own documents. The schema is what an agent or a flow
/// reads to know what to send.
///
/// @verify=CODET.1 (#2334): `input` is typed. It was `serde_json::Value`, which served an
/// untyped schema; the broker validated nothing, the model sent `input` as a quoted JSON string,
/// and the coding service answered 422.
///
/// @verify=CODET.6 (#2410): the served schema types `read` as the destination's closed
/// `ReadSpec` (repo, ref, path, prefix, limit) and the kind enum names the two read kinds.
#[test]
fn the_coding_actions_document_the_body_a_caller_sends() {
    let registry = conveyor_actions::registry::registry();

    let create = registry.get("coding_jobs.create").expect("declared");
    let schema = create.input_schema();
    let properties = schema["properties"]
        .as_object()
        .unwrap_or_else(|| panic!("no properties in {schema}"));
    for field in ["kind", "input", "idempotency_key", "timeout_seconds"] {
        assert!(
            properties.contains_key(field),
            "{field} missing from {schema}"
        );
    }
    let required: Vec<&str> = schema["required"]
        .as_array()
        .expect("required")
        .iter()
        .filter_map(|value| value.as_str())
        .collect();
    assert!(
        required.contains(&"kind") && required.contains(&"input"),
        "kind and input are required: {schema}"
    );
    assert!(
        !properties.contains_key("workspace_id") && !properties.contains_key("workspace"),
        "the dropped workspace fields are gone: {schema}"
    );

    // CODET.1: `kind` names the coding service's kinds, and `input` is an object naming the
    // source discriminator rather than an unconstrained value.
    let kind = deref(&schema, &schema["properties"]["kind"]);
    let kinds = enum_values(kind);
    assert!(
        kinds.iter().any(|kind| kind == "check") && kinds.iter().any(|kind| kind == "github_op"),
        "kind is the coding service's JobKind: {kind}"
    );
    // CODET.6: the read kinds are part of the enum the model sees.
    for read_kind in ["repo_tree", "repo_file"] {
        assert!(
            kinds.iter().any(|kind| kind == read_kind),
            "kind names the read kind {read_kind}: {kind}"
        );
    }

    // #2822: the schema names a nested example so the projected tool description shows the
    // required object shape instead of letting a model flatten it.
    let example = &schema["examples"][0];
    assert_eq!(
        example["kind"], "check",
        "the example names a kind: {schema}"
    );
    assert_eq!(example["input"]["source"]["kind"], "git");
    assert_eq!(example["input"]["source"]["ref"], "main");
    assert_eq!(
        example["input"]["source"]["url"], "https://github.com/owner/repo",
        "the example keeps input.source nested: {example}"
    );

    let input = deref(&schema, &schema["properties"]["input"]);
    assert_eq!(
        input["type"], "object",
        "input is a typed object, not any value: {input}"
    );
    for field in ["profile", "source", "sources", "output", "parity", "read"] {
        assert!(
            input["properties"].get(field).is_some(),
            "input.{field} is documented: {input}"
        );
    }
    let source = non_null(&schema, &input["properties"]["source"]);
    let mut kinds: Vec<String> = source["oneOf"]
        .as_array()
        .unwrap_or_else(|| panic!("source is not a oneOf in {source}"))
        .iter()
        .filter_map(|variant| {
            let variant = non_null(&schema, variant);
            let kind = &variant["properties"]["kind"];
            kind["const"]
                .as_str()
                .or_else(|| kind["enum"].as_array()?.first()?.as_str())
                .map(str::to_owned)
        })
        .collect();
    kinds.sort();
    assert_eq!(
        kinds,
        vec!["git", "inline", "upload", "workspace"],
        "source is discriminated by kind: {source}"
    );

    // CODET.6: `read` mirrors the destination's `ReadSpec` — a closed object the broker can
    // validate — rather than an unconstrained value.
    let read = non_null(&schema, &input["properties"]["read"]);
    assert_eq!(read["type"], "object", "read is a typed object: {read}");
    for field in ["repo", "ref", "path", "prefix", "limit"] {
        assert!(
            read["properties"].get(field).is_some(),
            "read.{field} is documented: {read}"
        );
    }
    assert_eq!(
        read["additionalProperties"],
        json!(false),
        "read is closed, as the destination's deny_unknown_fields is: {read}"
    );
    let read_required: Vec<&str> = read["required"]
        .as_array()
        .expect("read required")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(
        read_required.contains(&"repo") && read_required.contains(&"ref"),
        "read requires repo and ref: {read}"
    );

    let get = registry.get("coding_jobs.get").expect("declared");
    let get_schema = get.input_schema();
    assert!(
        get_schema["properties"]["id"].is_object(),
        "coding_jobs.get documents the id: {get_schema}"
    );
}

/// The string values of a unit enum's schema (`enum`, or a `oneOf` of consts, whichever
/// schemars emits for the shape).
fn enum_values(schema: &Value) -> Vec<String> {
    if let Some(values) = schema["enum"].as_array() {
        return values
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect();
    }
    schema["oneOf"]
        .as_array()
        .map(|variants| {
            variants
                .iter()
                .filter_map(|variant| variant["const"].as_str())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

/// Follow one `$ref` into the document's `$defs`; schemars inlines nothing it must name.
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

/// Resolve a ref and strip the `null` branch an `Option<T>` field adds (`anyOf: [T, null]`).
fn non_null<'a>(root: &'a Value, schema: &'a Value) -> &'a Value {
    let schema = deref(root, schema);
    if let Some(variants) = schema["anyOf"].as_array() {
        for variant in variants {
            if variant["type"] != "null" {
                return non_null(root, variant);
            }
        }
    }
    schema
}

/// @verify=CODET.2 (#2334): the failure the ladder measured. A model sent `input` as a quoted
/// JSON string; the untyped schema accepted it and the coding service answered 422. The typed
/// schema must refuse it at the broker, before any destination call.
#[test]
fn a_string_coding_input_is_refused_before_the_destination() {
    let registry = conveyor_actions::registry::registry();
    let schema = registry
        .get("coding_jobs.create")
        .expect("declared")
        .input_schema();
    let body = json!({
        "kind": "check",
        "input": "{\"source\": {\"kind\": \"git\", \"url\": \"https://github.com/a/b\"}}",
    });
    let errors = conveyor_actions::spec::validate_input(&schema, &body);
    assert!(
        errors.iter().any(|error| error.field == "input"),
        "the string input is refused at input: {errors:?}"
    );
}

/// @verify=CODET.3 (#2334): the body the agent must be able to send validates unchanged.
#[test]
fn an_object_coding_input_with_a_git_source_validates() {
    let registry = conveyor_actions::registry::registry();
    let schema = registry
        .get("coding_jobs.create")
        .expect("declared")
        .input_schema();
    let body = json!({
        "kind": "check",
        "input": {
            "source": {
                "kind": "git",
                "url": "https://github.com/nonagenticai/template-rust-service",
                "ref": "main"
            }
        }
    });
    let errors = conveyor_actions::spec::validate_input(&schema, &body);
    assert!(
        errors.is_empty(),
        "the git-source body validates: {errors:?}"
    );

    // The destination's closed contract is copied: an unknown input field is refused here too.
    let mut unknown = body.clone();
    unknown["input"]["unexpected"] = json!(true);
    let errors = conveyor_actions::spec::validate_input(&schema, &unknown);
    assert!(
        !errors.is_empty(),
        "an unknown input field is refused by the copied deny_unknown_fields"
    );
}

/// @verify=CODET.7 (#2410): the repo read body validates at the broker, and a typo inside `read`
/// is refused there — before any coding call — because the copied `ReadSpec` is closed.
#[test]
fn a_repo_read_body_validates_and_a_typo_is_refused() {
    let registry = conveyor_actions::registry::registry();
    let schema = registry
        .get("coding_jobs.create")
        .expect("declared")
        .input_schema();
    let body = json!({
        "kind": "repo_tree",
        "input": {
            "read": {
                "repo": "nonagenticai/conveyor",
                "ref": "main"
            }
        }
    });
    let errors = conveyor_actions::spec::validate_input(&schema, &body);
    assert!(
        errors.is_empty(),
        "the repo_tree read body validates: {errors:?}"
    );

    // The destination refuses an unknown member inside `read`; the broker must too, at the same
    // boundary, so a mis-shaped read never reaches the service.
    let mut typo = body.clone();
    typo["input"]["read"]["typo"] = json!(true);
    let errors = conveyor_actions::spec::validate_input(&schema, &typo);
    assert!(
        errors.iter().any(|error| error.field == "input.read"),
        "the unknown read field is refused at input.read: {errors:?}"
    );
}
