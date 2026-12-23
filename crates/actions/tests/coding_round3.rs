//! The round-3 `coding_*` externals: workload history/blob, static job list/files and
//! checkpoint actions reach the coding service's static paths with the caller's tenant and body
//! verbatim, and the compiled schemas mirror the merged coding contract (issue #2715).

use crate::support;

use std::sync::Arc;

use axum::http::Uri;
use conveyor_actions::Effect;
use conveyor_actions::spec::{ActionKind, HandlerRef};
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

/// One running run in the tenant, the target of the broker's coding toolkit binding.
async fn seed_run(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope the run fixture");
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(format!("R3-{}", Uuid::now_v7().simple()))
    .bind("Coding round3 proof")
    .fetch_one(&mut *tx)
    .await
    .expect("insert project");
    let run_id: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status) VALUES ($1, $2, 'running') RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(project_id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert run");
    tx.commit().await.expect("commit the run fixture");
    run_id
}

/// @verify=CR3-P1.1 — every round-3 action is a declared external POST with the right effect.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn coding_round3_actions_dispatch() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let registry = conveyor_actions::registry::registry();
    for (name, path, effect) in [
        ("coding_jobs.list", "/api/jobs/list", Effect::Read),
        ("coding_jobs.files", "/api/jobs/files", Effect::Read),
        (
            "coding_workspaces.blob",
            "/api/workspaces/blob",
            Effect::Read,
        ),
        (
            "coding_workspaces.revisions",
            "/api/workspaces/revisions",
            Effect::Read,
        ),
        (
            "coding_workspaces.checkpoint",
            "/api/workspaces/checkpoint",
            Effect::Write,
        ),
    ] {
        let spec = registry
            .get(name)
            .unwrap_or_else(|| panic!("{name} registered"));
        assert_eq!(spec.kind, ActionKind::External, "{name}");
        assert_eq!(spec.effect, effect, "{name}");
        match &spec.handler {
            HandlerRef::External {
                service,
                method,
                path: got_path,
                ..
            } => {
                assert_eq!(&**service, "coding", "{name}");
                assert_eq!(&**method, "POST", "{name}");
                assert_eq!(&**got_path, path, "{name}");
            }
            other => panic!("{name} is not an external handler: {other:?}"),
        }
    }

    type Seen = Arc<tokio::sync::Mutex<Vec<(String, String, Option<String>, Value)>>>;
    let seen: Seen = Arc::new(tokio::sync::Mutex::new(Vec::new()));
    let app = axum::Router::new().fallback({
        let seen = Arc::clone(&seen);
        move |uri: Uri, headers: axum::http::HeaderMap, axum::Json(body): axum::Json<Value>| {
            let seen = Arc::clone(&seen);
            async move {
                let tenant = headers
                    .get(conveyor_actions::invoke::TENANT_HEADER)
                    .and_then(|value| value.to_str().ok())
                    .map(str::to_owned);
                seen.lock()
                    .await
                    .push((uri.path().to_owned(), "POST".to_owned(), tenant, body));
                axum::Json(json!({"id": "job-1", "revision": 2}))
            }
        }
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
    let (status, published) = running
        .invoke("toolkits.publish", "dev:alice", json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "publish the toolkits: {published}");
    let run_id = seed_run(&pg, &seeded).await;
    let (status, binding) = running
        .invoke(
            "tool_bindings.create",
            "dev:alice",
            json!({
                "run_id": run_id,
                "toolkit_key": "coding",
                "effect_ceiling": "write",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "bind the coding toolkit: {binding}");
    let cases = [
        (
            "coding_jobs.list",
            "jobs_list",
            "/api/jobs/list",
            json!({"limit": 10}),
        ),
        (
            "coding_jobs.files",
            "jobs_files",
            "/api/jobs/files",
            json!({"id": "job-1"}),
        ),
        (
            "coding_workspaces.blob",
            "workspace_blob",
            "/api/workspaces/blob",
            json!({"id": "ws-1", "path": "img.png", "offset": 0, "length": 1024}),
        ),
        (
            "coding_workspaces.revisions",
            "workspace_revisions",
            "/api/workspaces/revisions",
            json!({"id": "ws-1", "limit": 50}),
        ),
        (
            "coding_workspaces.checkpoint",
            "workspace_checkpoint",
            "/api/workspaces/checkpoint",
            json!({"id": "ws-1", "label": "good-state"}),
        ),
    ];
    for (index, (action, tool_key, path, body)) in cases.into_iter().enumerate() {
        let key = format!("round3-call-{index}");
        let (status, response) = running
            .invoke(
                "tools.call",
                "dev:alice",
                json!({
                    "run_id": run_id,
                    "tool": format!("coding.{tool_key}"),
                    "input": body.clone(),
                }),
                None,
                Some(key.as_str()),
                None,
            )
            .await;
        assert_eq!(status, 200, "{action} through tools.call: {response}");
        let calls = seen.lock().await.clone();
        let (got_path, got_method, got_tenant, got_body) = calls
            .last()
            .unwrap_or_else(|| panic!("{action} never reached the stub"));
        assert_eq!(got_path, path, "{action}");
        assert_eq!(got_method, "POST", "{action}");
        assert_eq!(
            got_body, &body,
            "{action}: the body is passed through verbatim"
        );
        assert_eq!(
            got_tenant.as_deref(),
            Some(seeded.tenant.to_string().as_str()),
            "{action}: the coding service sees the caller's tenant"
        );
    }

    running.shutdown().await;
    task.abort();
}

/// @verify=CR3-P1.2 — the create schema mirrors the round-3 job kinds, profiles and fields.
#[test]
fn coding_round3_create_schema() {
    let registry = conveyor_actions::registry::registry();
    let schema = registry
        .get("coding_jobs.create")
        .expect("declared")
        .input_schema()
        .to_string();
    for needle in [
        "\"command\"",
        "\"github\"",
        "\"analyze\"",
        "\"outputs\"",
        "\"prune\"",
        "\"root\"",
        "\"argv\"",
        "\"operation\"",
        "\"families\"",
        "\"js\"",
        "\"go\"",
        "\"c\"",
        "\"java\"",
        "\"csharp\"",
        "\"paths\"",
        "\"result_files\"",
    ] {
        assert!(
            schema.contains(needle),
            "{needle} missing from create schema"
        );
    }
}

/// @verify=CONV.COD.1 — the create schema validates the java/csharp profiles, the
/// coverage/list_tests/race options, the graph/diagram/architecture kinds and the
/// parity_schema/parity_behaviour contracts.
/// @verify=CMIR-2 — the create schema mirrors the Java/CSharp profiles, the three new job
/// options, the parity_schema/parity_behaviour contracts and input.intelligence.
#[test]
fn coding_round4_create_schema() {
    let registry = conveyor_actions::registry::registry();
    let schema = registry
        .get("coding_jobs.create")
        .expect("declared")
        .input_schema()
        .to_string();
    for needle in [
        "\"parity_schema\"",
        "\"parity_behaviour\"",
        "\"graph\"",
        "\"diagram\"",
        "\"architecture\"",
        "\"traceability\"",
        "\"impact\"",
        "\"coverage\"",
        "\"list_tests\"",
        "\"race\"",
        "\"intelligence\"",
        "\"analyses\"",
        "\"diagrams\"",
        "\"anchors\"",
        "\"include_workspace_diff\"",
        "\"schema\"",
        "\"behaviour\"",
        "\"mapping\"",
        "\"ignore\"",
        "\"table_prefix\"",
        "\"cases\"",
        "\"ignore_paths\"",
        "\"compare_stderr\"",
        "\"sides\"",
        "\"expected_status\"",
        "\"expected_body\"",
        "\"recording\"",
        "\"path_prefix\"",
        "\"languages\"",
    ] {
        assert!(
            schema.contains(needle),
            "{needle} missing from round-4 create schema"
        );
    }
}

/// @verify=CR3-P1.3 — workspace action schemas mirror the round-3 workspace contract.
#[test]
fn coding_round3_workspace_schemas() {
    let registry = conveyor_actions::registry::registry();
    let checks: &[(&str, &[&str])] = &[
        ("coding_workspaces.blob", &["\"offset\"", "\"length\""]),
        ("coding_workspaces.revisions", &["\"limit\"", "\"after\""]),
        (
            "coding_workspaces.checkpoint",
            &["\"revision\"", "\"label\""],
        ),
        ("coding_workspaces.restore", &["\"revision\"", "\"paths\""]),
        (
            "coding_workspaces.read",
            &["\"start_line\"", "\"end_line\"", "\"paths\""],
        ),
    ];
    for (action, needles) in checks {
        let schema = registry
            .get(action)
            .unwrap_or_else(|| panic!("{action} registered"))
            .input_schema()
            .to_string();
        for needle in *needles {
            assert!(
                schema.contains(needle),
                "{action}: {needle} missing from {schema}"
            );
        }
    }
}
