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

#[path = "support/mod.rs"]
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
    let unique: std::collections::HashSet<Uuid> = nodes.iter().map(id_of).collect();
    assert_eq!(
        unique.len(),
        nodes.len(),
        "the chart returns each seat once"
    );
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
async fn the_chart_carries_the_raci_overlay_of_its_scope() {
    let fx = fixture().await;
    let programme_seat = create(
        &fx,
        json!({
            "chain": "change", "scope_kind": "programme", "scope_id": fx.programme,
            "title": "Accountable programme seat"
        }),
    )
    .await;
    call(
        &fx,
        "raci.assign",
        json!({
            "subject_kind": "programme",
            "subject_id": fx.programme,
            "letter": "A",
            "position_id": programme_seat
        }),
    )
    .await
    .expect("raci.assign");

    let scoped = call(
        &fx,
        "positions.chart",
        json!({"scope_kind": "programme", "scope_id": fx.programme}),
    )
    .await
    .expect("positions.chart at the programme");
    let overlay = scoped["overlay"].as_array().expect("the overlay array");
    assert_eq!(overlay.len(), 1, "the programme subject carries one letter");
    assert_eq!(uuid_of(&overlay[0]["position_id"]), programme_seat);
    assert_eq!(overlay[0]["letter"], "A");
    assert_eq!(overlay[0]["subject_kind"], "programme");
    assert_eq!(uuid_of(&overlay[0]["subject_id"]), fx.programme);

    // A scope with no letter carries an empty overlay, and the tenant chart carries none.
    let project_chart = call(
        &fx,
        "positions.chart",
        json!({"scope_kind": "project", "scope_id": fx.project}),
    )
    .await
    .expect("positions.chart at the project");
    assert!(
        project_chart["overlay"]
            .as_array()
            .map(Vec::is_empty)
            .unwrap_or(true),
        "the project subject has no letter"
    );
    let tenant_chart = call(&fx, "positions.chart", json!({"scope_kind": "tenant"}))
        .await
        .expect("positions.chart at the tenant");
    assert!(
        tenant_chart["overlay"]
            .as_array()
            .map(Vec::is_empty)
            .unwrap_or(true),
        "the tenant chart has no RACI subject"
    );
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

// ── T20 U2 (#1136): the seat resolves, escalates and is managed ──────────────────────────

/// One call without the 200 assertion; a refusal comes back for its code.
async fn refuse(fx: &Fixture, action: &str, input: Value) -> conveyor_actions::ActionError {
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
            request_id: Some(format!("rid-refuse-{action}")),
            trace_id: None,
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: None,
        },
    )
    .await
    .err()
    .unwrap_or_else(|| panic!("{action} was expected to refuse"))
}

/// One call on a chosen lane and actor, without the 200 assertion.
async fn refuse_as(
    fx: &Fixture,
    authority: conveyor_actions::Authority,
    actor_id: Uuid,
    action: &str,
    input: Value,
) -> conveyor_actions::ActionError {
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
            actor_id,
            actor_kind: "user".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority,
            request_id: Some(format!("rid-refuse-lane-{action}")),
            trace_id: None,
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: None,
        },
    )
    .await
    .err()
    .unwrap_or_else(|| panic!("{action} was expected to refuse on the chosen lane"))
}

/// Create a seat and move it to `active` — the state the resolver reads.
async fn create_active(fx: &Fixture, input: Value) -> Uuid {
    let id = create(fx, input).await;
    let detail = call(fx, "positions.get", json!({"id": id}))
        .await
        .expect("positions.get");
    let version = detail["version"].as_i64().expect("version");
    call(
        fx,
        "positions.update",
        json!({"id": id, "version": version, "status": "active"}),
    )
    .await
    .expect("positions.update activates");
    id
}

/// An active seat held by the fixture's user (or vacant when `holder` is false).
async fn seat(
    fx: &Fixture,
    scope_kind: &str,
    scope_id: Option<Uuid>,
    parent: Option<Uuid>,
    holder: bool,
    job: Option<Uuid>,
) -> Uuid {
    let mut input = json!({
        "chain": "change", "scope_kind": scope_kind, "title": format!("{scope_kind} seat")
    });
    if let Some(scope_id) = scope_id {
        input["scope_id"] = json!(scope_id);
    }
    if let Some(parent) = parent {
        input["parent_position_id"] = json!(parent);
    }
    if holder {
        input["holder_user_id"] = json!(fx.seeded.user_id);
    }
    if let Some(job) = job {
        input["job_id"] = json!(job);
    }
    create_active(fx, input).await
}

/// A `job_catalogue` row with the meta-role family the resolver reads.
async fn job_with_family(fx: &Fixture, family: &str) -> Uuid {
    let industry: Uuid = sqlx::query_scalar(
        "INSERT INTO industry (tenant_id, key, name)
         VALUES ($1, $2, 'T20 industry') RETURNING id",
    )
    .bind(fx.seeded.tenant_id)
    .bind(format!("t20_{}", Uuid::now_v7().simple()))
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("seed industry");
    sqlx::query_scalar(
        "INSERT INTO job_catalogue (tenant_id, job_key, industry_id, family, title, status)
         VALUES ($1, $2, $3, $4, 'T20 job', 'active') RETURNING id",
    )
    .bind(fx.seeded.tenant_id)
    .bind(format!("job_{}", Uuid::now_v7().simple()))
    .bind(industry)
    .bind(family)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("seed job")
}

/// Add one authority row without going through the action (the setup half of a scenario).
async fn authority_row(
    fx: &Fixture,
    seat: Uuid,
    action: &str,
    decision_class: &str,
    allowed: bool,
) {
    let mut tx = begin_scoped(&fx.pg.runtime, fx.seeded.tenant)
        .await
        .expect("scope the authority fixture");
    position_authority_set_tx(
        &mut tx,
        fx.seeded.tenant,
        &NewAuthority {
            position_id: seat,
            action: action.to_owned(),
            decision_class: decision_class.to_owned(),
            allowed,
            max_effect: None,
        },
        fx.seeded.user_id,
    )
    .await
    .expect("the authority row");
    tx.commit().await.expect("commit");
}

/// Add one authority row with an effect ceiling (the grant's own limit).
async fn authority_row_with_ceiling(
    fx: &Fixture,
    seat: Uuid,
    action: &str,
    decision_class: &str,
    allowed: bool,
    max_effect: &str,
) {
    let mut tx = begin_scoped(&fx.pg.runtime, fx.seeded.tenant)
        .await
        .expect("scope the ceiling fixture");
    position_authority_set_tx(
        &mut tx,
        fx.seeded.tenant,
        &NewAuthority {
            position_id: seat,
            action: action.to_owned(),
            decision_class: decision_class.to_owned(),
            allowed,
            max_effect: Some(max_effect.to_owned()),
        },
        fx.seeded.user_id,
    )
    .await
    .expect("the ceiling row");
    tx.commit().await.expect("commit");
}

/// An active seat held by a named member (the delegation scenarios need a non-actor holder).
async fn seat_held(fx: &Fixture, holder: Uuid, scope_kind: &str, scope_id: Option<Uuid>) -> Uuid {
    let mut input = json!({
        "chain": "change", "scope_kind": scope_kind,
        "title": format!("{scope_kind} seat (held)"),
        "holder_user_id": holder
    });
    if let Some(scope_id) = scope_id {
        input["scope_id"] = json!(scope_id);
    }
    create_active(fx, input).await
}

/// P1.1 — a seat withholds an action the compiled role allows, and no handler runs.
#[tokio::test]
async fn a_seat_withholds_an_action_the_meta_role_allows() {
    let fx = fixture().await;
    let seat = seat(&fx, "tenant", None, None, true, None).await;
    authority_row(&fx, seat, "positions.create", "write", false).await;

    let before: i64 = sqlx::query_scalar("SELECT count(*) FROM position WHERE tenant_id = $1")
        .bind(fx.seeded.tenant_id)
        .fetch_one(&fx.pg.super_pool)
        .await
        .expect("count seats");
    let refused = refuse(
        &fx,
        "positions.create",
        json!({
            "chain": "change", "scope_kind": "tenant", "title": "Should not exist",
            "parent_position_id": seat
        }),
    )
    .await;
    assert_eq!(refused.status, 403, "{}", refused.detail);
    assert_eq!(refused.code, "authority_withheld");
    let after: i64 = sqlx::query_scalar("SELECT count(*) FROM position WHERE tenant_id = $1")
        .bind(fx.seeded.tenant_id)
        .fetch_one(&fx.pg.super_pool)
        .await
        .expect("count seats");
    assert_eq!(before, after, "the withheld call ran no handler");

    // The withhold is the whole difference: remove it and the same call lands.
    call(
        &fx,
        "authority.revoke",
        json!({"position_id": seat, "action": "positions.create", "decision_class": "write"}),
    )
    .await
    .expect("authority.revoke");
    call(
        &fx,
        "positions.create",
        json!({
            "chain": "change", "scope_kind": "tenant", "title": "Now it lands",
            "parent_position_id": seat
        }),
    )
    .await
    .expect("the grant path is unchanged by the revoked withhold");
}

/// P1.2 — a grant cannot add beyond the seat job's meta-role.
#[tokio::test]
async fn a_grant_cannot_add_beyond_the_meta_role() {
    let fx = fixture().await;
    let job = job_with_family(&fx, "delivery").await;
    let seat = seat(&fx, "tenant", None, None, true, Some(job)).await;

    let refused = refuse(
        &fx,
        "authority.grant",
        json!({
            "position_id": seat, "action": "projects.close",
            "decision_class": "write", "allowed": true
        }),
    )
    .await;
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(refused.code, "authority_escalation_denied");

    // A withhold subtracts, so the same row is always allowed.
    call(
        &fx,
        "authority.grant",
        json!({
            "position_id": seat, "action": "projects.close",
            "decision_class": "write", "allowed": false
        }),
    )
    .await
    .expect("a withhold never needs the meta-role's permission");
}

/// P1.3 — a vacant seat on the escalation path refuses; it never moves the vote upward.
#[tokio::test]
async fn a_vacant_seat_cannot_decide_on_the_escalation_path() {
    let fx = fixture().await;
    let root = seat(&fx, "tenant", None, None, false, None).await;
    let child = seat(&fx, "project", Some(fx.project), Some(root), true, None).await;
    authority_row(&fx, root, "projects.baseline", "approve", true).await;

    let refused = refuse(
        &fx,
        "positions.escalate_for",
        json!({"position_id": child, "decision_class": "approve"}),
    )
    .await;
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(refused.code, "position_vacant");
}

/// P1.4 — a caller with no active seat takes exactly the existing path.
#[tokio::test]
async fn a_caller_with_no_active_seat_is_unchanged() {
    let fx = fixture().await;
    // No seat at all.
    let listed = call(&fx, "positions.list", json!({}))
        .await
        .expect("the member read");
    assert!(listed.is_array());

    // A held but still `open` seat is not the caller's active seat.
    let _open = create(
        &fx,
        json!({
            "chain": "change", "scope_kind": "tenant", "title": "Open seat",
            "holder_user_id": fx.seeded.user_id
        }),
    )
    .await;
    call(&fx, "positions.list", json!({}))
        .await
        .expect("an open seat adds no refusal");

    // An active seat with no authority row resolves NoGrant — still no refusal.
    let _active = seat(&fx, "project", Some(fx.project), None, true, None).await;
    call(&fx, "positions.list", json!({}))
        .await
        .expect("a seat with no rows adds no refusal");
}

/// P2.1 — `positions.chain` returns the recorded ancestors and their depths.
#[tokio::test]
async fn the_chain_read_returns_the_recorded_ancestors() {
    let fx = fixture().await;
    let root = seat(&fx, "tenant", None, None, true, None).await;
    let middle = seat(&fx, "programme", Some(fx.programme), Some(root), true, None).await;
    let leaf = seat(&fx, "project", Some(fx.project), Some(middle), true, None).await;

    let chain = call(&fx, "positions.chain", json!({"id": leaf}))
        .await
        .expect("positions.chain");
    let ancestors: Vec<(Uuid, i64)> = chain["ancestors"]
        .as_array()
        .expect("the leaf has ancestors")
        .iter()
        .map(|ancestor| {
            (
                uuid_of(&ancestor["position_id"]),
                ancestor["depth"].as_i64().expect("depth"),
            )
        })
        .collect();
    assert_eq!(ancestors, vec![(middle, 1), (root, 2)]);
}

/// P2.2 — escalation lands on the lowest ancestor holding the class.
#[tokio::test]
async fn escalation_lands_on_the_lowest_holder() {
    let fx = fixture().await;
    let root = seat(&fx, "tenant", None, None, true, None).await;
    let middle = seat(&fx, "programme", Some(fx.programme), Some(root), true, None).await;
    let leaf = seat(&fx, "project", Some(fx.project), Some(middle), true, None).await;
    authority_row(&fx, root, "projects.baseline", "approve", true).await;
    authority_row(&fx, middle, "projects.baseline", "approve", true).await;

    let resolved = call(
        &fx,
        "positions.escalate_for",
        json!({"position_id": leaf, "decision_class": "approve"}),
    )
    .await
    .expect("positions.escalate_for");
    assert_eq!(uuid_of(&resolved["ancestor_id"]), middle);
    assert_eq!(resolved["depth"], 1);
}

/// P2.3 — no ancestor holding the class refuses with the chain's own code.
#[tokio::test]
async fn no_holder_in_the_chain_refuses() {
    let fx = fixture().await;
    let root = seat(&fx, "tenant", None, None, true, None).await;
    let leaf = seat(&fx, "project", Some(fx.project), Some(root), true, None).await;

    let refused = refuse(
        &fx,
        "positions.escalate_for",
        json!({"position_id": leaf, "decision_class": "approve"}),
    )
    .await;
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(refused.code, "no_authority_in_chain");
    assert!(
        refused.detail.contains("approve"),
        "the refusal names the class: {}",
        refused.detail
    );
    assert!(
        refused.detail.contains(&root.to_string()),
        "the refusal names the chain's root: {}",
        refused.detail
    );
}

/// P2.4 — a lapsed delegation never resolves an escalation.
#[tokio::test]
async fn a_lapsed_delegation_is_ignored_by_the_escalation() {
    let fx = fixture().await;
    let root = seat(&fx, "tenant", None, None, true, None).await;
    let leaf = seat(&fx, "project", Some(fx.project), Some(root), true, None).await;
    let to_user = support::reviewer_id(&fx.pg).await;
    let now = chrono::Utc::now();
    let mut tx = begin_scoped(&fx.pg.runtime, fx.seeded.tenant)
        .await
        .expect("scope the lapsed delegation");
    position_delegation_create_tx(
        &mut tx,
        fx.seeded.tenant,
        &NewDelegation {
            position_id: root,
            from_user_id: fx.seeded.user_id,
            to_user_id: to_user,
            authority_class: "approve".to_owned(),
            starts_at: now - chrono::Duration::hours(2),
            ends_at: now - chrono::Duration::hours(1),
        },
    )
    .await
    .expect("the lapsed delegation");
    tx.commit().await.expect("commit");

    let refused = refuse(
        &fx,
        "positions.escalate_for",
        json!({"position_id": leaf, "decision_class": "approve"}),
    )
    .await;
    assert_eq!(refused.code, "no_authority_in_chain");
}

/// P3.1 — a delegation is created, resolves, and stops resolving after its revoke.
#[tokio::test]
async fn a_delegation_is_created_revoked_and_ignored() {
    let fx = fixture().await;
    let seat = seat(&fx, "tenant", None, None, true, None).await;
    let to_user = support::reviewer_id(&fx.pg).await;
    let now = chrono::Utc::now();
    let created = call(
        &fx,
        "positions.delegate",
        json!({
            "position_id": seat, "to_user_id": to_user, "authority_class": "approve",
            "starts_at": now - chrono::Duration::seconds(60),
            "ends_at": now + chrono::Duration::hours(1)
        }),
    )
    .await
    .expect("positions.delegate");
    let delegation = uuid_of(&created["id"]);
    assert_eq!(uuid_of(&created["from_user_id"]), fx.seeded.user_id);

    let resolved = call(
        &fx,
        "authority.resolve",
        json!({
            "position_id": seat, "action": "projects.baseline", "decision_class": "approve"
        }),
    )
    .await
    .expect("authority.resolve");
    assert_eq!(resolved["decision"], "granted");
    assert_eq!(resolved["via"], "delegation");

    call(
        &fx,
        "positions.revoke_delegation",
        json!({"id": delegation}),
    )
    .await
    .expect("positions.revoke_delegation");
    let after = call(
        &fx,
        "authority.resolve",
        json!({
            "position_id": seat, "action": "projects.baseline", "decision_class": "approve"
        }),
    )
    .await
    .expect("authority.resolve after the revoke");
    assert_eq!(after["decision"], "none");
}

/// P3.2 — a grant is written, listed and resolved by name.
#[tokio::test]
async fn authority_is_granted_listed_and_resolved() {
    let fx = fixture().await;
    let seat = seat(&fx, "tenant", None, None, true, None).await;
    let granted = call(
        &fx,
        "authority.grant",
        json!({
            "position_id": seat, "action": "projects.baseline",
            "decision_class": "approve", "allowed": true
        }),
    )
    .await
    .expect("authority.grant");
    assert_eq!(granted["allowed"], true);

    let rows = call(&fx, "authority.list", json!({"position_id": seat}))
        .await
        .expect("authority.list");
    assert!(
        rows.as_array()
            .expect("rows")
            .iter()
            .any(|row| row["action"] == "projects.baseline" && row["allowed"] == true),
        "the list carries the grant it just wrote"
    );

    let resolved = call(
        &fx,
        "authority.resolve",
        json!({
            "position_id": seat, "action": "projects.baseline", "decision_class": "approve"
        }),
    )
    .await
    .expect("authority.resolve");
    assert_eq!(resolved["decision"], "granted");
    assert_eq!(resolved["via"], "position");
}

/// The grant's ceiling: an allowed row still cannot carry an effect above `max_effect`.
#[tokio::test]
async fn a_grant_ceiling_caps_the_effect() {
    let fx = fixture().await;
    let seat = seat(&fx, "tenant", None, None, true, None).await;
    authority_row_with_ceiling(&fx, seat, "positions.create", "write", true, "read").await;

    let refused = refuse(
        &fx,
        "positions.create",
        json!({
            "chain": "change", "scope_kind": "tenant", "title": "Above the ceiling",
            "parent_position_id": seat
        }),
    )
    .await;
    assert_eq!(refused.status, 403, "{}", refused.detail);
    assert_eq!(refused.code, "authority_withheld");
    assert!(
        refused.detail.contains("ceiling"),
        "the refusal names the ceiling: {}",
        refused.detail
    );
}

/// The seat job's meta-role is the §6.7 default the compiled role does not override.
#[tokio::test]
async fn a_seat_job_meta_role_refuses_at_the_gate() {
    let fx = fixture().await;
    let job = job_with_family(&fx, "delivery").await;
    let _seat = seat(&fx, "tenant", None, None, true, Some(job)).await;

    // §6.7: delivery does not close projects, though an Admin's compiled scope does. The seat's
    // job meta-role is the default; the position grant is the only refinement on top of it.
    let refused = refuse(&fx, "projects.close", json!({})).await;
    assert_eq!(refused.status, 403, "{}", refused.detail);
    assert_eq!(refused.code, "job_authority_forbidden");
}

/// The exact-scope seat governs the action, never a wider seat held by the same caller.
#[tokio::test]
async fn the_exact_scope_seat_governs_the_action() {
    let fx = fixture().await;
    let tenant_seat = seat(&fx, "tenant", None, None, true, None).await;
    let project_seat = seat(&fx, "project", Some(fx.project), None, true, None).await;
    authority_row(&fx, tenant_seat, "positions.create", "write", false).await;

    // The project-scoped call resolves the project seat, so the tenant withhold never fires.
    call(
        &fx,
        "positions.create",
        json!({
            "chain": "change", "scope_kind": "project", "scope_id": fx.project,
            "parent_position_id": project_seat, "title": "Child of the project seat"
        }),
    )
    .await
    .expect("the exact-scope seat governs the project call");

    // The same withhold on the project seat now refuses the same call.
    authority_row(&fx, project_seat, "positions.create", "write", false).await;
    let refused = refuse(
        &fx,
        "positions.create",
        json!({
            "chain": "change", "scope_kind": "project", "scope_id": fx.project,
            "parent_position_id": project_seat, "title": "A second child"
        }),
    )
    .await;
    assert_eq!(refused.code, "authority_withheld");
}

/// A closed seat keeps its rows but holds no authority; the escalation walks past it.
#[tokio::test]
async fn a_closed_ancestor_does_not_hold_the_class() {
    let fx = fixture().await;
    let root = seat(&fx, "tenant", None, None, true, None).await;
    let child = seat(&fx, "project", Some(fx.project), Some(root), true, None).await;
    authority_row(&fx, root, "projects.baseline", "approve", true).await;

    let detail = call(&fx, "positions.get", json!({"id": root}))
        .await
        .expect("positions.get");
    let version = detail["version"].as_i64().expect("version");
    call(
        &fx,
        "positions.close",
        json!({"id": root, "version": version}),
    )
    .await
    .expect("positions.close");

    let refused = refuse(
        &fx,
        "positions.escalate_for",
        json!({"position_id": child, "decision_class": "approve"}),
    )
    .await;
    assert_eq!(refused.code, "no_authority_in_chain");
}

/// A seat's holder is a principal, human or agent (§4.7): every lane resolves the seat.
#[tokio::test]
async fn a_non_session_lane_resolves_the_seat() {
    let fx = fixture().await;
    let seat = seat(&fx, "tenant", None, None, true, None).await;
    authority_row(&fx, seat, "positions.create", "write", false).await;

    let refused = refuse_as(
        &fx,
        conveyor_actions::Authority::Internal,
        fx.seeded.user_id,
        "positions.create",
        json!({
            "chain": "change", "scope_kind": "tenant", "title": "Internal lane",
            "parent_position_id": seat
        }),
    )
    .await;
    assert_eq!(refused.status, 403, "{}", refused.detail);
    assert_eq!(refused.code, "authority_withheld");
}

/// An explicit withhold beats a live delegation for the same class, as the decision read says.
#[tokio::test]
async fn a_withhold_beats_a_delegation_at_escalation() {
    let fx = fixture().await;
    let root = seat(&fx, "tenant", None, None, true, None).await;
    let leaf = seat(&fx, "project", Some(fx.project), Some(root), true, None).await;
    authority_row(&fx, root, "projects.baseline", "approve", false).await;
    let to_user = support::reviewer_id(&fx.pg).await;
    let now = chrono::Utc::now();
    let mut tx = begin_scoped(&fx.pg.runtime, fx.seeded.tenant)
        .await
        .expect("scope the delegation fixture");
    position_delegation_create_tx(
        &mut tx,
        fx.seeded.tenant,
        &NewDelegation {
            position_id: root,
            from_user_id: fx.seeded.user_id,
            to_user_id: to_user,
            authority_class: "approve".to_owned(),
            starts_at: now - chrono::Duration::minutes(1),
            ends_at: now + chrono::Duration::hours(1),
        },
    )
    .await
    .expect("the live delegation");
    tx.commit().await.expect("commit");

    let refused = refuse(
        &fx,
        "positions.escalate_for",
        json!({"position_id": leaf, "decision_class": "approve"}),
    )
    .await;
    assert_eq!(refused.code, "no_authority_in_chain");
}

/// A live delegation is how an escalation lands when the ancestor holds no authority row.
#[tokio::test]
async fn a_live_delegation_resolves_the_escalation() {
    let fx = fixture().await;
    let root = seat(&fx, "tenant", None, None, true, None).await;
    let leaf = seat(&fx, "project", Some(fx.project), Some(root), true, None).await;
    let to_user = support::reviewer_id(&fx.pg).await;
    let now = chrono::Utc::now();
    let mut tx = begin_scoped(&fx.pg.runtime, fx.seeded.tenant)
        .await
        .expect("scope the delegation fixture");
    position_delegation_create_tx(
        &mut tx,
        fx.seeded.tenant,
        &NewDelegation {
            position_id: root,
            from_user_id: fx.seeded.user_id,
            to_user_id: to_user,
            authority_class: "approve".to_owned(),
            starts_at: now - chrono::Duration::minutes(1),
            ends_at: now + chrono::Duration::hours(1),
        },
    )
    .await
    .expect("the live delegation");
    tx.commit().await.expect("commit");

    let resolved = call(
        &fx,
        "positions.escalate_for",
        json!({"position_id": leaf, "decision_class": "approve"}),
    )
    .await
    .expect("a live delegation holds the class");
    assert_eq!(uuid_of(&resolved["ancestor_id"]), root);
    assert_eq!(resolved["depth"], 1);
}

/// A delegation is the holder's act: another principal cannot mint or revoke one.
#[tokio::test]
async fn a_delegation_is_only_the_holders_act() {
    let fx = fixture().await;
    let holder = support::reviewer_id(&fx.pg).await;
    let seat = seat_held(&fx, holder, "tenant", None).await;
    let now = chrono::Utc::now();

    let refused = refuse(
        &fx,
        "positions.delegate",
        json!({
            "position_id": seat, "to_user_id": fx.seeded.user_id, "authority_class": "write",
            "starts_at": now - chrono::Duration::seconds(60),
            "ends_at": now + chrono::Duration::hours(1)
        }),
    )
    .await;
    assert_eq!(refused.status, 403, "{}", refused.detail);
    assert_eq!(refused.code, "not_seat_holder");

    let mut tx = begin_scoped(&fx.pg.runtime, fx.seeded.tenant)
        .await
        .expect("scope the delegation fixture");
    let delegation = position_delegation_create_tx(
        &mut tx,
        fx.seeded.tenant,
        &NewDelegation {
            position_id: seat,
            from_user_id: holder,
            to_user_id: fx.seeded.user_id,
            authority_class: "write".to_owned(),
            starts_at: now - chrono::Duration::minutes(1),
            ends_at: now + chrono::Duration::hours(1),
        },
    )
    .await
    .expect("the holder's delegation");
    tx.commit().await.expect("commit");

    let refused = refuse(
        &fx,
        "positions.revoke_delegation",
        json!({"id": delegation.id}),
    )
    .await;
    assert_eq!(refused.status, 403, "{}", refused.detail);
    assert_eq!(refused.code, "not_seat_holder");
}

/// A holder with several active seats and no target scope takes the existing path.
#[tokio::test]
async fn an_ambiguous_seat_set_takes_the_existing_path() {
    let fx = fixture().await;
    let tenant_seat = seat(&fx, "tenant", None, None, true, None).await;
    let _project_seat = seat(&fx, "project", Some(fx.project), None, true, None).await;
    authority_row(&fx, tenant_seat, "positions.list", "read", false).await;

    call(&fx, "positions.list", json!({}))
        .await
        .expect("two active seats and no target scope resolve no seat");
}

/// A live delegation makes the seat eligible for the delegate, and its withhold binds.
#[tokio::test]
async fn a_delegated_seat_resolves_for_the_delegate() {
    let fx = fixture().await;
    let holder = support::reviewer_id(&fx.pg).await;
    let seat = seat_held(&fx, holder, "tenant", None).await;
    authority_row(&fx, seat, "positions.create", "write", false).await;
    let now = chrono::Utc::now();
    let mut tx = begin_scoped(&fx.pg.runtime, fx.seeded.tenant)
        .await
        .expect("scope the delegation fixture");
    position_delegation_create_tx(
        &mut tx,
        fx.seeded.tenant,
        &NewDelegation {
            position_id: seat,
            from_user_id: holder,
            to_user_id: fx.seeded.user_id,
            authority_class: "write".to_owned(),
            starts_at: now - chrono::Duration::minutes(1),
            ends_at: now + chrono::Duration::hours(1),
        },
    )
    .await
    .expect("the live delegation");
    tx.commit().await.expect("commit");

    // Alice holds no seat of her own; the delegated seat is eligible, and its withhold binds.
    let refused = refuse(
        &fx,
        "positions.create",
        json!({"chain": "change", "scope_kind": "tenant", "title": "Through the delegation"}),
    )
    .await;
    assert_eq!(refused.status, 403, "{}", refused.detail);
    assert_eq!(refused.code, "authority_withheld");
}

/// @verify=SAFE-P2.3 — an RTE seat on the tranche (the ART) is accepted, and a wrongly shaped or
/// wrongly addressed tranche seat is refused.
#[tokio::test]
async fn tranche_scope_roundtrip() {
    let fx = fixture().await;
    let tranche: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche
             (tenant_id, programme_id, number, name, entry_criteria, exit_criteria)
         VALUES ($1, $2, 0, 'T20 ART', '[]'::jsonb, '[]'::jsonb) RETURNING id",
    )
    .bind(fx.seeded.tenant_id)
    .bind(fx.programme)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("seed the tranche");
    let industry: Uuid = sqlx::query_scalar(
        "INSERT INTO industry (tenant_id, key, name)
         VALUES ($1, 't20', 'T20') RETURNING id",
    )
    .bind(fx.seeded.tenant_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("seed the industry");
    let job: Uuid = sqlx::query_scalar(
        "INSERT INTO job_catalogue (tenant_id, job_key, industry_id, family, title, status)
         VALUES ($1, 'rte', $2, 'release', 'Release Train Engineer', 'active') RETURNING id",
    )
    .bind(fx.seeded.tenant_id)
    .bind(industry)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("seed the RTE job");

    let seat = create(
        &fx,
        json!({
            "chain": "change",
            "scope_kind": "tranche",
            "scope_id": tranche,
            "job_id": job,
            "title": "Release Train Engineer"
        }),
    )
    .await;

    let read = call(&fx, "positions.get", json!({"id": seat}))
        .await
        .expect("positions.get");
    assert_eq!(read["scope_kind"], "tranche");
    assert_eq!(
        uuid_of(&read["scope_id"]),
        tranche,
        "the seat names the ART"
    );
    assert_eq!(uuid_of(&read["job_id"]), job, "the seat is the RTE job");

    let chart = call(
        &fx,
        "positions.chart",
        json!({"scope_kind": "tranche", "scope_id": tranche}),
    )
    .await
    .expect("positions.chart");
    let ids: Vec<Uuid> = chart["nodes"]
        .as_array()
        .expect("chart nodes")
        .iter()
        .map(id_of)
        .collect();
    assert!(ids.contains(&seat), "the tranche chart carries the seat");

    // A tranche kind with no scope row is refused at the edge; a non-tranche id is a miss.
    let missing = refuse(
        &fx,
        "positions.create",
        json!({"chain": "change", "scope_kind": "tranche", "title": "No ART"}),
    )
    .await;
    assert_eq!(missing.status, 422, "{}", missing.detail);

    let wrong = refuse(
        &fx,
        "positions.create",
        json!({
            "chain": "change",
            "scope_kind": "tranche",
            "scope_id": fx.programme,
            "title": "Wrong ART"
        }),
    )
    .await;
    assert_eq!(wrong.status, 404, "{}", wrong.detail);
}
