//! T20 U1 (#1130): the position actions through the real invoke surface, and the decision
//! primitive they leave for U2.
//!
//! `cargo test -p conveyor-actions --test positions -- --nocapture`.
//!
//! P2.1 `chain_of_command` (via `positions.get`'s ancestors) and `positions.chart` read the
//! same graph; P2.2 a lapsed delegation stops resolving; P2.3 a vacant seat cannot decide
//! (`409 position_vacant`). P2.2/P2.3 exercise the store's decision primitive in this file —
//! the issue's Verify line — because U2 owns the `precheck` wiring (T20 plan §5.1); U1 ships
//! and proves the primitive, and the action layer maps its `Vacant` to `409 position_vacant`.

mod support;

use conveyor_auth::Role;
use conveyor_store::begin_scoped;
use conveyor_store::positions::{
    NewAuthority, NewDelegation, PositionDecision, PositionStoreError, position_authority_set_tx,
    position_decision_tx, position_delegation_create_tx,
};
use serde_json::{Value, json};
use uuid::Uuid;

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    programme: Uuid,
    project: Uuid,
    work_package: Uuid,
}

async fn fixture() -> Fixture {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, owner_user_id)
         VALUES ($1, 'T20 programme', $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed programme");
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, 'T20', 'T20 project', $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed project");
    let board: Uuid = sqlx::query_scalar(
        "INSERT INTO board (tenant_id, project_id, name, position)
         VALUES ($1, $2, 'T20 board', 0) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed board");
    let list: Uuid = sqlx::query_scalar(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         VALUES ($1, $2, 'Active', 1024, 'active') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(board)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed list");
    let card_type: Uuid = sqlx::query_scalar(
        "INSERT INTO card_type (tenant_id, code, label)
         VALUES ($1, 'feature', 'Feature') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed card type");
    let card: Uuid = sqlx::query_scalar(
        "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, position, created_by)
         VALUES ($1, $2, $3, $4, 'T20 card', 1024, $5) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(board)
    .bind(list)
    .bind(card_type)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed card");
    // A work-package wbs_node carries the card it is (wbs_node_work_package_card_required).
    let work_package: Uuid = sqlx::query_scalar(
        "INSERT INTO wbs_node (tenant_id, project_id, kind, title, card_id)
         VALUES ($1, $2, 'work_package', 'T20 work package', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(card)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed work package");
    Fixture {
        pg,
        seeded,
        programme,
        project,
        work_package,
    }
}

/// The real action surface, as an admin user (no run attribution). Returns the action output
/// (`body.output`) and fails on any non-200.
async fn call(
    fx: &Fixture,
    action: &str,
    input: Value,
) -> Result<Value, conveyor_actions::ActionError> {
    conveyor_actions::invoke(
        &fx.pg.runtime,
        conveyor_actions::registry(),
        fx.seeded.tenant,
        conveyor_actions::InvokeRequest {
            credential_alias: None,
            action: action.to_owned(),
            input,
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: fx.seeded.user_id,
            actor_kind: "user".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: conveyor_actions::Authority::Role,
            request_id: Some(format!("rid-{action}")),
            trace_id: None,
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: None,
        },
    )
    .await
    .map(|outcome| {
        assert_eq!(outcome.status, 200, "{action}: {}", outcome.body);
        outcome.body["output"].clone()
    })
}

async fn create(fx: &Fixture, input: Value) -> Uuid {
    let out = call(fx, "positions.create", input)
        .await
        .expect("positions.create");
    serde_json::from_value(out["id"].clone()).expect("seat id")
}

fn id_of(node: &Value) -> Uuid {
    uuid_of(&node["id"])
}

fn uuid_of(value: &Value) -> Uuid {
    value
        .as_str()
        .expect("a uuid string")
        .parse()
        .expect("uuid")
}

fn parent_of(node: &Value) -> Option<Uuid> {
    node["parent_position_id"]
        .as_str()
        .map(|raw| raw.parse().expect("uuid"))
}

#[tokio::test]
async fn the_chain_and_the_chart_read_the_same_graph() {
    let fx = fixture().await;
    let tenant_seat = create(
        &fx,
        json!({"chain": "change", "scope_kind": "tenant", "title": "Portfolio seat"}),
    )
    .await;
    let programme_seat = create(
        &fx,
        json!({
            "chain": "change", "scope_kind": "programme", "scope_id": fx.programme,
            "parent_position_id": tenant_seat, "title": "Programme seat"
        }),
    )
    .await;
    let middle = create(
        &fx,
        json!({
            "chain": "change", "scope_kind": "project", "scope_id": fx.project,
            "parent_position_id": programme_seat, "title": "Project seat"
        }),
    )
    .await;
    let leaf = create(
        &fx,
        json!({
            "chain": "change", "scope_kind": "work_package", "scope_id": fx.work_package,
            "parent_position_id": middle, "title": "Work-package seat"
        }),
    )
    .await;

    let detail = call(&fx, "positions.get", json!({"id": middle}))
        .await
        .expect("positions.get");
    let ancestors: Vec<Uuid> = detail["ancestors"]
        .as_array()
        .expect("the middle seat has ancestors")
        .iter()
        .map(|ancestor| {
            serde_json::from_value(ancestor["position_id"].clone()).expect("ancestor id")
        })
        .collect();
    assert_eq!(ancestors, vec![programme_seat, tenant_seat]);

    let chart = call(&fx, "positions.chart", json!({"scope_kind": "tenant"}))
        .await
        .expect("positions.chart");
    let nodes = chart["nodes"].as_array().expect("nodes");
    for id in [tenant_seat, programme_seat, middle, leaf] {
        assert!(
            nodes.iter().any(|node| id_of(node) == id),
            "the tenant chart carries every seat"
        );
    }
    let edge = |parent: Uuid, child: Uuid| {
        chart["edges"]
            .as_array()
            .expect("edges")
            .iter()
            .any(|edge| {
                uuid_of(&edge["parent_id"]) == parent && uuid_of(&edge["child_id"]) == child
            })
    };
    assert!(edge(tenant_seat, programme_seat));
    assert!(edge(programme_seat, middle));
    assert!(edge(middle, leaf));

    // The chart's path for the middle seat names the same ancestors as the view.
    let mut path = Vec::new();
    let mut cursor = middle;
    while let Some(node) = nodes.iter().find(|node| id_of(node) == cursor) {
        match parent_of(node) {
            Some(parent) => {
                path.push(parent);
                cursor = parent;
            }
            None => break,
        }
    }
    assert_eq!(path, ancestors, "chart and chain_of_command agree");
}

#[tokio::test]
async fn a_lapsed_delegation_stops_resolving() {
    let fx = fixture().await;
    let seat = create(
        &fx,
        json!({
            "chain": "change", "scope_kind": "tenant", "title": "Delegating seat",
            "holder_user_id": fx.seeded.user_id
        }),
    )
    .await;
    let to_user = support::reviewer_id(&fx.pg).await;
    let now = chrono::Utc::now();

    {
        let mut tx = begin_scoped(&fx.pg.runtime, fx.seeded.tenant)
            .await
            .expect("scope the delegation fixture");
        position_delegation_create_tx(
            &mut tx,
            fx.seeded.tenant,
            &NewDelegation {
                position_id: seat,
                from_user_id: fx.seeded.user_id,
                to_user_id: to_user,
                authority_class: "approve".to_owned(),
                starts_at: now - chrono::Duration::hours(2),
                ends_at: now - chrono::Duration::hours(1),
            },
        )
        .await
        .expect("the lapsed delegation");
        let decision = position_decision_tx(
            &mut tx,
            fx.seeded.tenant,
            seat,
            "projects.baseline",
            "approve",
        )
        .await
        .expect("the decision read");
        assert_eq!(
            decision,
            PositionDecision::NoGrant,
            "a delegation that ended an hour ago resolves nothing"
        );
        tx.commit().await.expect("commit");
    }

    {
        let mut tx = begin_scoped(&fx.pg.runtime, fx.seeded.tenant)
            .await
            .expect("scope the live delegation");
        position_delegation_create_tx(
            &mut tx,
            fx.seeded.tenant,
            &NewDelegation {
                position_id: seat,
                from_user_id: fx.seeded.user_id,
                to_user_id: to_user,
                authority_class: "approve".to_owned(),
                starts_at: now - chrono::Duration::minutes(1),
                ends_at: now + chrono::Duration::hours(1),
            },
        )
        .await
        .expect("the live delegation");
        let decision = position_decision_tx(
            &mut tx,
            fx.seeded.tenant,
            seat,
            "projects.baseline",
            "approve",
        )
        .await
        .expect("the decision read");
        assert_eq!(
            decision,
            PositionDecision::Granted { via: "delegation" },
            "a live delegation resolves"
        );
        tx.commit().await.expect("commit");
    }
}

#[tokio::test]
async fn a_vacant_seat_cannot_decide() {
    let fx = fixture().await;
    // No holder: the seat is vacant at creation.
    let seat = create(
        &fx,
        json!({"chain": "change", "scope_kind": "tenant", "title": "Vacant seat"}),
    )
    .await;

    {
        let mut tx = begin_scoped(&fx.pg.runtime, fx.seeded.tenant)
            .await
            .expect("scope the vacancy fixture");
        position_authority_set_tx(
            &mut tx,
            fx.seeded.tenant,
            &NewAuthority {
                position_id: seat,
                action: "projects.baseline".to_owned(),
                decision_class: "approve".to_owned(),
                allowed: true,
                max_effect: None,
            },
            fx.seeded.user_id,
        )
        .await
        .expect("the authority row");
        let refused = position_decision_tx(
            &mut tx,
            fx.seeded.tenant,
            seat,
            "projects.baseline",
            "approve",
        )
        .await;
        let error = refused.expect_err("a vacant seat refuses even when its authority allows");
        assert!(
            matches!(error, PositionStoreError::Vacant),
            "the refusal is the vacancy, got {error:?}"
        );
        assert!(
            error.to_string().contains("position_vacant"),
            "the refusal carries the code the action maps to 409: {error}"
        );
        tx.commit().await.expect("commit");
    }

    // Give the seat its holder; the same authority now grants — the vacancy was the refusal.
    let detail = call(&fx, "positions.get", json!({"id": seat}))
        .await
        .expect("positions.get");
    let version = detail["version"].as_i64().expect("version");
    call(
        &fx,
        "positions.update",
        json!({"id": seat, "version": version, "holder_user_id": fx.seeded.user_id}),
    )
    .await
    .expect("positions.update");

    let mut tx = begin_scoped(&fx.pg.runtime, fx.seeded.tenant)
        .await
        .expect("scope the filled seat");
    let decision = position_decision_tx(
        &mut tx,
        fx.seeded.tenant,
        seat,
        "projects.baseline",
        "approve",
    )
    .await
    .expect("the decision read");
    assert_eq!(
        decision,
        PositionDecision::Granted { via: "position" },
        "a held seat with an allowing authority row decides"
    );
    tx.commit().await.expect("commit");
}

/// P1.2 and P1.3 at the wire: the store's refusals must reach the caller as the issue's codes.
#[tokio::test]
async fn the_scope_and_cycle_refusals_reach_the_wire() {
    let fx = fixture().await;
    let programme = create(
        &fx,
        json!({
            "chain": "change", "scope_kind": "programme", "scope_id": fx.programme,
            "title": "Programme seat"
        }),
    )
    .await;
    let project = create(
        &fx,
        json!({
            "chain": "change", "scope_kind": "project", "scope_id": fx.project,
            "parent_position_id": programme, "title": "Project seat"
        }),
    )
    .await;
    let work_package = create(
        &fx,
        json!({
            "chain": "change", "scope_kind": "work_package", "scope_id": fx.work_package,
            "parent_position_id": project, "title": "Work-package seat"
        }),
    )
    .await;

    // P1.2: a project-scoped seat under a work-package parent widens the scope.
    let widening = call(
        &fx,
        "positions.create",
        json!({
            "chain": "change", "scope_kind": "project", "scope_id": fx.project,
            "parent_position_id": work_package, "title": "Widening seat"
        }),
    )
    .await
    .expect_err("a wider child under a narrower parent is refused");
    assert_eq!(widening.status, 422, "{}", widening.detail);
    assert_eq!(widening.code, "position_scope_violation");

    // P1.3: re-parent the project seat to its own descendant.
    let detail = call(&fx, "positions.get", json!({"id": project}))
        .await
        .expect("positions.get");
    let version = detail["version"].as_i64().expect("version");
    let looped = call(
        &fx,
        "positions.update",
        json!({"id": project, "version": version, "parent_position_id": work_package}),
    )
    .await
    .expect_err("a re-parent to a descendant is refused");
    assert_eq!(looped.status, 422, "{}", looped.detail);
    assert_eq!(looped.code, "position_cycle");
}
