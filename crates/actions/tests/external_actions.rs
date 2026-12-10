//! The four `fixtures.*` external actions (S04 §5.1): the happy path, a 4xx refusal, a 5xx
//! mapped to `502`, and the per-action circuit breaker. The stub is a real HTTP server; the
//! breaker counter (`hits`) is what proves an open breaker makes NO upstream call.

mod support;

use conveyor_actions::ingest;
use serde_json::json;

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
#[test]
fn the_coding_actions_document_the_body_a_caller_sends() {
    let registry = conveyor_actions::registry::registry();

    let create = registry.get("coding_jobs.create").expect("declared");
    let schema = create.input_schema();
    let properties = schema["properties"]
        .as_object()
        .unwrap_or_else(|| panic!("no properties in {schema}"));
    for field in [
        "kind",
        "input",
        "workspace_id",
        "workspace",
        "idempotency_key",
        "timeout_seconds",
    ] {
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

    let get = registry.get("coding_jobs.get").expect("declared");
    let get_schema = get.input_schema();
    assert!(
        get_schema["properties"]["id"].is_object(),
        "coding_jobs.get documents the id: {get_schema}"
    );
}
