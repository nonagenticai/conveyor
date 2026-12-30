//! #170 P2 — the six `ops.*` reads: a caller without the scope is refused, an unconfigured
//! client refuses visibly, and — since T7 (#958) — the five cluster reads are broker-only while
//! `ops.git_ci_status` (GitHub, not the cluster) stays an ordinary direct read.
//!
//! These tests drive the engine's own read family, so their requests carry
//! [`conveyor_actions::Authority::Internal`]; the direct HTTP/MCP door is asserted closed by
//! [`a_direct_caller_is_refused_the_cluster_reads`].

use crate::support;

use std::collections::BTreeMap;

use conveyor_actions::{InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

/// A request in the engine's lane (the broker, the operator CLI) with the given role and stored
/// scope policy. A direct caller is [`direct`], and is refused for every cluster verb.
fn request(tenant_role: Role, policy: conveyor_auth::ScopePolicy, input: Value) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: "ops.k8s_pods".to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: Uuid::now_v7(),
        actor_kind: "user".to_owned(),
        role: tenant_role,
        policy,
        authority: conveyor_actions::Authority::Internal,
        request_id: Some("rid-ops".to_owned()),
        trace_id: Some("trace-ops".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

/// The same request as a direct HTTP/MCP caller (a human role lane).
fn direct(action: &str, input: Value) -> InvokeRequest {
    InvokeRequest {
        action: action.to_owned(),
        authority: conveyor_actions::Authority::Role,
        ..request(Role::Admin, Default::default(), input)
    }
}

/// P2.1 — a role the scope has been withdrawn from is refused before the handler runs.
///
/// `integrations:read` is granted to every built-in role, so "a role without it" is expressed the
/// way a tenant expresses it: a stored policy override. A `403` here is proof the refusal came
/// before the handler — an unconfigured client would have answered `503` instead.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_caller_without_the_scope_is_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let mut overrides = BTreeMap::new();
    overrides.insert("integrations:read".to_owned(), false);

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            Role::Viewer,
            conveyor_auth::ScopePolicy::new(overrides),
            json!({"namespace": "conveyor"}),
        ),
    )
    .await
    .expect_err("the scope was withdrawn");

    assert_eq!(error.status, 403, "{}", error.detail);
    assert_eq!(error.code, "action-forbidden");
}

/// P2.2 — no credential means a typed `503`, never a guessed default or an empty list.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unconfigured_client_refuses() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // No address and no credential: the client refuses to be built. The empty token would fall
    // back to the mounted service account, which is absent on a normal machine — and where one
    // IS mounted this test must still exercise the refusal, not a transport error.
    //
    // ⛔ THE ESTATE'S ARC RUNNERS RUN INSIDE A KUBERNETES POD: KUBERNETES_SERVICE_HOST/_PORT are
    // always set there and the pod's own service account provides the token FILE, so the old
    // setup (OPS_API_URL=127.0.0.1:1) built a client and failed on the address instead of
    // refusing (measured on conveyor #1123). Remove every address source so the refusal is what
    // runs on any machine; the token stays empty for the same reason.
    support::unset_env("OPS_API_URL");
    support::unset_env("KUBERNETES_SERVICE_HOST");
    support::unset_env("KUBERNETES_SERVICE_PORT");
    support::set_env("OPS_TOKEN", "");

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            Role::Admin,
            Default::default(),
            json!({"namespace": "conveyor"}),
        ),
    )
    .await
    .expect_err("there is no credential");

    assert_eq!(error.status, 503, "{}", error.detail);
    assert_eq!(error.code, "action-service-unconfigured");
}

/// P2.3 — the five cluster reads are broker-only (T7, #958), so no copilot surface offers them;
/// `ops.git_ci_status` reads GitHub, not the cluster, and keeps its direct `read` class.
#[test]
fn the_cluster_reads_are_off_the_agent_surface_and_ci_status_stays() {
    const CLUSTER: [&str; 5] = [
        "ops.k8s_pods",
        "ops.k8s_deployments",
        "ops.k8s_events",
        "ops.k8s_logs",
        "ops.k8s_flux_status",
    ];

    let surface = conveyor_actions::agent_surface::entries(
        registry(),
        conveyor_auth::PrincipalKind::Human,
        Role::Member,
        None,
    );

    for name in CLUSTER {
        assert!(
            !surface.iter().any(|entry| entry.name == name),
            "{name} is a cluster verb dispatched by the broker; it must not be a direct tool"
        );
    }
    let ci = surface
        .iter()
        .find(|entry| entry.name == "ops.git_ci_status")
        .expect("ops.git_ci_status is not a cluster call and stays on the surface");
    assert_eq!(ci.effect, "read");
    assert_eq!(ci.kind, "internal");
    assert!(ci.idempotent);
    assert_eq!(ci.scopes, vec!["integrations:read".to_owned()]);
}

/// P2.4 — a direct HTTP/MCP caller cannot reach a cluster read at all. The refusal is typed and
/// happens before the handler: a configured client would answer 200 and an unconfigured one 503,
/// so a 403 named `internal_action` is proof the transport lane was closed first.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_direct_caller_is_refused_the_cluster_reads() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    for name in ["ops.k8s_pods", "ops.k8s_flux_status"] {
        let error = invoke(
            &pg.runtime,
            registry(),
            seeded.tenant,
            direct(name, json!({"namespace": "kube-system"})),
        )
        .await
        .expect_err("the cluster reads are not directly callable");
        assert_eq!(error.status, 403, "{name}: {}", error.detail);
        assert_eq!(error.code, "internal_action", "{name}");
        assert!(
            error.detail.contains(name),
            "the refusal names the action: {}",
            error.detail
        );
    }
}

/// The callers a read serves are the ones who can see it: a machine caller without a channel has
/// no surface at all, which is the engine's existing rule and must not be special-cased here.
#[test]
fn a_machine_caller_without_a_channel_sees_no_ops_reads() {
    let surface = conveyor_actions::agent_surface::surface(
        registry(),
        conveyor_auth::PrincipalKind::Agent,
        Role::Admin,
        None,
    );
    assert!(
        surface.iter().all(|spec| !spec.name.starts_with("ops.")),
        "an unchannelled machine caller must not reach ops.*"
    );
}

/// P3.1 — the live read. It needs `OPS_API_URL`, `OPS_TOKEN` (a token minted for
/// `conveyor-worker`) and `OPS_CA_PATH`, which CI does not have, and nothing builds it on a local
/// machine (CON-08).
///
/// The same action is read on the deployed service with the operator CLI in the
/// `conveyor-worker` pod, the only pod that mounts a service-account token:
///
/// ```text
/// conveyor admin action invoke --tenant <slug> --name ops.k8s_pods --input /dev/stdin
/// ```
///
/// The recorded read is `docs/evidence/t7/pod-list-read.json`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "needs a live cluster: OPS_API_URL, OPS_TOKEN and OPS_CA_PATH"]
async fn the_live_read_returns_the_pod_list() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            Role::Admin,
            Default::default(),
            json!({"namespace": "conveyor", "limit": 20}),
        ),
    )
    .await
    .expect("the cluster answers");

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    assert_eq!(output["namespace"], json!("conveyor"));
    assert_eq!(output["resource"], json!("pods"));
    let items = output["items"].as_array().expect("items[]");
    assert!(!items.is_empty(), "the conveyor namespace has pods");
    for item in items {
        assert!(
            item["metadata"]["namespace"] == json!("conveyor"),
            "the API's objects pass through unmodified"
        );
    }
    println!("{}", serde_json::to_string_pretty(output).expect("json"));
}
