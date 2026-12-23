//! #3136 OPSP3.2 — `ops.metrics` is a registered read returning concrete metrics, and the
//! operations family uses the SPEC_V2 §10.4 names (`ops.k8s_*` for cluster reads/writes,
//! `ops.git_*` for git/CI reads).

use crate::support;

use std::collections::BTreeMap;

use conveyor_actions::{Authority, InvokeRequest, invoke, registry};
use conveyor_auth::{Role, ScopePolicy};
use conveyor_domain::ListKind;
use conveyor_store as store;
use rust_decimal::Decimal;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

/// A project with a board and one active lane, and the `incident` card type.
async fn fixture() -> (
    support::Pg,
    support::Running,
    support::Seeded,
    String,
    String,
) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let export = store::seed::catalogue_export().expect("the catalogue export");
    let incident: Vec<_> = export
        .card_types
        .into_iter()
        .filter(|card_type| card_type.code == "incident")
        .collect();
    assert_eq!(incident.len(), 1, "the catalogue seed carries `incident`");
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    store::catalogue::import_card_types_tx(&mut tx, seeded.tenant, &incident)
        .await
        .expect("import the incident card type");
    tx.commit().await.expect("commit the card type");

    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let project = store::project::insert_project_tx(
        &mut tx,
        seeded.tenant,
        &store::project::NewProject::new(format!("M{}", Uuid::now_v7().simple()), "Ops metrics"),
    )
    .await
    .expect("the project");
    let board = store::board::insert_board_tx(
        &mut tx,
        seeded.tenant,
        &store::board::NewBoard::new(project.id, "Board"),
    )
    .await
    .expect("the board");
    let active = store::list::insert_list_tx(
        &mut tx,
        seeded.tenant,
        &store::list::NewList::new(board.id, "Active", Decimal::ZERO, ListKind::Active),
    )
    .await
    .expect("the active lane");
    tx.commit().await.expect("commit the fixture board");
    let running = support::Running::start(&pg).await;
    (
        pg,
        running,
        seeded,
        board.id.to_string(),
        active.id.to_string(),
    )
}

fn request(
    actor: Uuid,
    role: Role,
    policy: ScopePolicy,
    action: &str,
    input: Value,
) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role,
        policy,
        authority: Authority::Role,
        request_id: Some("rid-ops-metrics-action".to_owned()),
        trace_id: Some("trace-ops-metrics-action".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

/// @verify=OPSP3.2 — `ops.metrics` is a registered internal read action returning concrete
/// counts from the tenant's incident rows, and the operations family carries the §10.4 names.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ops_metrics_returns_concrete_metrics_and_family_names_match_spec() {
    let (pg, running, seeded, board, lane) = fixture().await;

    // The registry declares ops.metrics as a read, not a stub.
    let spec = registry()
        .get("ops.metrics")
        .expect("ops.metrics is registered");
    assert_eq!(spec.kind, conveyor_actions::ActionKind::Internal);
    assert_eq!(spec.effect, conveyor_actions::spec::Effect::Read);
    assert!(
        spec.scopes.iter().any(|scope| scope.as_str() == "ops:read"),
        "ops.metrics requires ops:read: {:?}",
        spec.scopes
    );

    // The operations family uses the §10.4 names: cluster verbs under ops.k8s_*, git/CI under
    // ops.git_*, and no legacy cluster/git name remains registered.
    let names = registry().names();
    for (prefix, suffix) in [
        ("k8s", "pods"),
        ("k8s", "deployments"),
        ("k8s", "events"),
        ("k8s", "logs"),
        ("k8s", "flux_status"),
        ("k8s", "restart"),
        ("k8s", "scale"),
        ("k8s", "rollback"),
        ("k8s", "flag_flip"),
        ("git", "ci_status"),
    ] {
        let expected = format!("ops.{prefix}_{suffix}");
        assert!(
            names.contains(&expected.as_str()),
            "{expected} is not registered"
        );
    }
    for suffix in [
        "pods",
        "deployments",
        "events",
        "logs",
        "flux_status",
        "ci_status",
        "restart",
        "scale",
        "rollback",
        "flag_flip",
    ] {
        let legacy = format!("ops.{suffix}");
        assert!(
            !names.contains(&legacy.as_str()),
            "the legacy action name {legacy} is still registered"
        );
    }

    // Open one incident; the metrics read counts it from the card row.
    let (status, body) = running
        .invoke(
            "ops.incident",
            TOKEN,
            json!({
                "board_id": board,
                "list_id": lane,
                "service": "conveyor",
                "severity": "sev2",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            seeded.user_id,
            Role::Admin,
            ScopePolicy::default(),
            "ops.metrics",
            json!({}),
        ),
    )
    .await
    .expect("ops.metrics runs for a caller holding ops:read");

    let out = output(&outcome.body);
    assert!(
        out["generated_at"]
            .as_str()
            .is_some_and(|value| value.len() > 10),
        "the read carries its generated_at timestamp: {out}"
    );
    assert_eq!(out["incidents"]["total"], json!(1), "{out}");
    assert_eq!(out["incidents"]["open"], json!(1), "{out}");
    assert_eq!(out["incidents"]["triaged"], json!(0), "{out}");
    assert_eq!(out["incidents"]["mitigated"], json!(0), "{out}");
    assert_eq!(out["incidents"]["resolved"], json!(0), "{out}");
    assert_eq!(
        out["incidents"]["by_severity"][0]["severity"],
        json!("sev2")
    );
    assert_eq!(out["incidents"]["by_severity"][0]["count"], json!(1));
    assert_eq!(out["approvals"]["total"], json!(0), "{out}");

    // A role without ops:read is refused before the handler.
    let mut overrides = BTreeMap::new();
    overrides.insert("ops:read".to_owned(), false);
    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            seeded.user_id,
            Role::Viewer,
            ScopePolicy::new(overrides),
            "ops.metrics",
            json!({}),
        ),
    )
    .await
    .expect_err("the ops:read scope was withdrawn");
    assert_eq!(error.status, 403, "{}", error.detail);
    assert_eq!(error.code, "action-forbidden");
}
