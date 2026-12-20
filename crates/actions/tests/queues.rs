//! T20 U4 (#1169): the three computed queues through the real invoke surface.
//!
//! `cargo test -p conveyor-actions --test queues -- --nocapture`.
//!
//! U4.6/U4.7: each queue row resolves to a real card, run or lease, and the three reads are one
//! predicate — `queues.position` is the seat's assigned cards, `queues.working_set` narrows it
//! to leased-or-live-run cards, and `queues.team` applies it to the command-chain descendants
//! plus the R/A overlay. Archived cards and done lanes are excluded; vacant seats appear only
//! through `include_vacant`. The store suite proves the view membership; this file proves the
//! wire reads.

#[path = "support/mod.rs"]
mod support;

use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    programme: Uuid,
    project: Uuid,
    board: Uuid,
    list: Uuid,
    done_list: Uuid,
    card_type: Uuid,
    /// The seeded tenant admin (`dev:alice`).
    user: Uuid,
    /// `dev:reviewer`, a second member.
    reviewer: Uuid,
}

async fn fixture() -> Fixture {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let tenant = seeded.tenant_id;
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, owner_user_id)
         VALUES ($1, 'Queues programme', $2) RETURNING id",
    )
    .bind(tenant)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed programme");
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, 'QUEUE', 'Queues project', $2) RETURNING id",
    )
    .bind(tenant)
    .bind(programme)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed project");
    let board: Uuid = sqlx::query_scalar(
        "INSERT INTO board (tenant_id, project_id, name, position)
         VALUES ($1, $2, 'Queues board', 0) RETURNING id",
    )
    .bind(tenant)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed board");
    let list: Uuid = sqlx::query_scalar(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         VALUES ($1, $2, 'Active', 1024, 'active') RETURNING id",
    )
    .bind(tenant)
    .bind(board)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed list");
    let done_list: Uuid = sqlx::query_scalar(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         VALUES ($1, $2, 'Done', 2048, 'done') RETURNING id",
    )
    .bind(tenant)
    .bind(board)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the done lane");
    let card_type: Uuid = sqlx::query_scalar(
        "INSERT INTO card_type (tenant_id, code, label)
         VALUES ($1, 'feature', 'Feature') RETURNING id",
    )
    .bind(tenant)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed card type");
    let reviewer: Uuid =
        sqlx::query_scalar("SELECT id FROM app_user WHERE oidc_subject = 'dev:reviewer'")
            .fetch_one(&pg.super_pool)
            .await
            .expect("dev:reviewer");
    let user = seeded.user_id;
    Fixture {
        pg,
        seeded,
        programme,
        project,
        board,
        list,
        done_list,
        card_type,
        user,
        reviewer,
    }
}

/// The real action surface, as the fixture admin. Returns the status and the envelope body.
async fn call_raw(
    fx: &Fixture,
    action: &str,
    input: Value,
) -> Result<(u16, Value), conveyor_actions::ActionError> {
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
    .map(|outcome| (outcome.status, outcome.body))
}

/// A 200 call's output document.
async fn call(
    fx: &Fixture,
    action: &str,
    input: Value,
) -> Result<Value, conveyor_actions::ActionError> {
    let (status, body) = call_raw(fx, action, input).await?;
    assert_eq!(status, 200, "{action}: {body}");
    Ok(body["output"].clone())
}

async fn seat(fx: &Fixture, input: Value) -> Uuid {
    let out = call(fx, "positions.create", input)
        .await
        .expect("positions.create");
    serde_json::from_value(out["id"].clone()).expect("seat id")
}

/// A card on the fixture board in `list`, optionally assigned and archived.
async fn card_at(
    fx: &Fixture,
    list: Uuid,
    name: &str,
    position: i32,
    assignee: Option<Uuid>,
) -> Uuid {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO card
            (tenant_id, board_id, list_id, card_type_id, name, position, assignee_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING id",
    )
    .bind(fx.seeded.tenant_id)
    .bind(fx.board)
    .bind(list)
    .bind(fx.card_type)
    .bind(name)
    .bind(rust_decimal::Decimal::from(position))
    .bind(assignee)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("seed card");
    id
}

fn card_ids(rows: &Value) -> Vec<Uuid> {
    rows.as_array()
        .expect("a queue is an array")
        .iter()
        .map(|row| {
            serde_json::from_value(row["card_id"].clone()).expect("a queue row names its card")
        })
        .collect()
}

#[tokio::test]
async fn the_three_queues_follow_one_predicate() {
    let fx = fixture().await;
    // root -> branch (vacant) -> vacant project seat; root -> project seat held by the reviewer.
    let root = seat(
        &fx,
        json!({
            "chain": "change", "scope_kind": "programme", "scope_id": fx.programme,
            "title": "Team root seat", "holder_user_id": fx.user
        }),
    )
    .await;
    let branch = seat(
        &fx,
        json!({
            "chain": "change", "scope_kind": "programme", "scope_id": fx.programme,
            "title": "Branch seat", "parent_position_id": root
        }),
    )
    .await;
    let child = seat(
        &fx,
        json!({
            "chain": "change", "scope_kind": "project", "scope_id": fx.project,
            "title": "Project seat", "parent_position_id": root,
            "holder_user_id": fx.reviewer
        }),
    )
    .await;
    let vacant_child = seat(
        &fx,
        json!({
            "chain": "change", "scope_kind": "project", "scope_id": fx.project,
            "title": "Vacant project seat", "parent_position_id": branch
        }),
    )
    .await;

    let seat_card = card_at(&fx, fx.list, "Seat card", 10, Some(fx.user)).await;
    let leased_card = card_at(&fx, fx.list, "Leased card", 20, Some(fx.user)).await;
    sqlx::query(
        "UPDATE card SET lease_token = uuidv7(), lease_expires_at = now() + interval '1 hour'
          WHERE id = $1",
    )
    .bind(leased_card)
    .execute(&fx.pg.super_pool)
    .await
    .expect("lease the card");
    let run_card = card_at(&fx, fx.list, "Run card", 30, Some(fx.user)).await;
    sqlx::query(
        "INSERT INTO run (tenant_id, card_id, project_id, status, started_at)
         VALUES ($1, $2, $3, 'running', now())",
    )
    .bind(fx.seeded.tenant_id)
    .bind(run_card)
    .bind(fx.project)
    .execute(&fx.pg.super_pool)
    .await
    .expect("start a live run");
    let descendant_card = card_at(&fx, fx.list, "Descendant card", 40, Some(fx.reviewer)).await;
    let archived_card = card_at(&fx, fx.list, "Archived card", 50, Some(fx.user)).await;
    sqlx::query("UPDATE card SET archived_at = now() WHERE id = $1")
        .bind(archived_card)
        .execute(&fx.pg.super_pool)
        .await
        .expect("archive the card");
    let done_card = card_at(&fx, fx.done_list, "Done card", 60, Some(fx.user)).await;
    let project_card = card_at(&fx, fx.list, "Project card", 70, None).await;

    // The R/A overlay: the reviewer's seat is responsible, the vacant seat is accountable.
    call(
        &fx,
        "raci.assign",
        json!({
            "subject_kind": "project", "subject_id": fx.project,
            "letter": "A", "position_id": vacant_child
        }),
    )
    .await
    .expect("assign the accountable");
    call(
        &fx,
        "raci.assign",
        json!({
            "subject_kind": "project", "subject_id": fx.project,
            "letter": "R", "position_id": child
        }),
    )
    .await
    .expect("assign the responsible");

    // The position queue is the seat's assigned cards in board order; archived and done are out.
    let position = call(&fx, "queues.position", json!({"position_id": root}))
        .await
        .expect("queues.position");
    assert_eq!(card_ids(&position), vec![seat_card, leased_card, run_card]);
    for row in position.as_array().expect("rows") {
        assert_eq!(row["root_position_id"], json!(root));
        assert_eq!(row["position_id"], json!(root));
        assert_eq!(row["depth"], 0);
        assert_eq!(row["vacant"], false);
        assert_eq!(row["project_id"], json!(fx.project));
        assert_eq!(row["list_kind"], "active");
    }
    assert_eq!(position[0]["leased"], false);
    assert_eq!(position[1]["leased"], true);
    assert_eq!(position[2]["run_status"], "running");

    // The working set narrows to leased-or-live-run, the lease leading the order.
    let working = call(&fx, "queues.working_set", json!({"position_id": root}))
        .await
        .expect("queues.working_set");
    assert_eq!(card_ids(&working), vec![leased_card, run_card]);

    // The team queue reaches every descendant card plus the R/A overlay, depth first.
    let team = call(&fx, "queues.team", json!({"team_root_id": root}))
        .await
        .expect("queues.team");
    let team_ids = card_ids(&team);
    for expected in [
        seat_card,
        leased_card,
        run_card,
        descendant_card,
        project_card,
    ] {
        assert!(
            team_ids.contains(&expected),
            "the team queue reaches a descendant card: {team_ids:?}"
        );
    }
    assert!(
        !team_ids.contains(&archived_card) && !team_ids.contains(&done_card),
        "archived cards and done lanes are excluded: {team_ids:?}"
    );
    assert!(
        team.as_array()
            .expect("rows")
            .iter()
            .all(|row| row["vacant"] == false),
        "vacant seats are excluded by default: {team}"
    );
    let overlay = team
        .as_array()
        .expect("rows")
        .iter()
        .find(|row| row["card_id"] == json!(project_card))
        .expect("the R/A card is in the team queue");
    assert_eq!(overlay["raci_letter"], "R");
    assert_eq!(overlay["position_id"], json!(child));
    assert_eq!(overlay["depth"], 1);
    let depths: Vec<i64> = team
        .as_array()
        .expect("rows")
        .iter()
        .map(|row| row["depth"].as_i64().expect("depth"))
        .collect();
    assert!(
        depths.windows(2).all(|pair| pair[0] <= pair[1]),
        "the team queue leads with depth: {depths:?}"
    );

    // A vacant seat's A letter surfaces only when asked for.
    let inclusive = call(
        &fx,
        "queues.team",
        json!({"team_root_id": root, "include_vacant": true}),
    )
    .await
    .expect("the inclusive team queue");
    let vacant_rows: Vec<&Value> = inclusive
        .as_array()
        .expect("rows")
        .iter()
        .filter(|row| row["vacant"] == true)
        .collect();
    assert!(!vacant_rows.is_empty(), "{inclusive}");
    assert!(
        vacant_rows
            .iter()
            .all(|row| row["position_id"] == json!(vacant_child)
                && row["raci_letter"] == "A"
                && row["depth"] == 2),
        "{inclusive}"
    );

    // Every returned row resolves to a real card: the queues are reads, never a second store.
    let all_returned: Vec<Uuid> = team_ids
        .iter()
        .chain(card_ids(&inclusive).iter())
        .copied()
        .collect();
    for card_id in all_returned {
        let found: Option<i32> = sqlx::query_scalar("SELECT 1 FROM card WHERE id = $1")
            .bind(card_id)
            .fetch_optional(&fx.pg.super_pool)
            .await
            .expect("read the card");
        assert_eq!(found, Some(1), "queue row {card_id} exists in card");
    }
}

#[tokio::test]
async fn a_queue_for_an_unknown_seat_is_not_found() {
    let fx = fixture().await;
    for action in ["queues.position", "queues.working_set"] {
        let refused = call_raw(&fx, action, json!({"position_id": Uuid::now_v7()}))
            .await
            .expect_err("an unknown seat is not found");
        assert_eq!(refused.status, 404, "{action}: {}", refused.detail);
    }
    let refused = call_raw(&fx, "queues.team", json!({"team_root_id": Uuid::now_v7()}))
        .await
        .expect_err("an unknown team root is not found");
    assert_eq!(refused.status, 404, "{}", refused.detail);
}
