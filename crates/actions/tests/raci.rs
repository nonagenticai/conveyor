//! T20 U3 (#1141): the RACI actions through the real invoke surface.
//!
//! `cargo test -p conveyor-actions --test raci -- --nocapture`.
//!
//! P1.1 the four letters round-trip through `raci.list` and `raci.matrix` reports the subject's
//! completeness, and a revoke moves with its version; P2.1 a second accountable is
//! `409 accountable_exists`; P2.2 a responsible seat with no accountable is
//! `422 responsible_required`; P2.3 one holder as both is `422 dual_control_same_holder`; P3.1
//! the project's implementer cannot be its accountable. P3.2 (the pre-T20 path unchanged) is the
//! `development_project` suite this file does not touch.

use crate::support;

use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    programme: Uuid,
    project: Uuid,
    work_package: Uuid,
    /// The seeded tenant admin (`dev:alice`).
    user: Uuid,
    /// `dev:reviewer`, a second member.
    reviewer: Uuid,
}

async fn fixture() -> Fixture {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, owner_user_id)
         VALUES ($1, 'RACI programme', $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed programme");
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, 'RACI', 'RACI project', $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed project");
    let board: Uuid = sqlx::query_scalar(
        "INSERT INTO board (tenant_id, project_id, name, position)
         VALUES ($1, $2, 'RACI board', 0) RETURNING id",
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
         VALUES ($1, $2, $3, $4, 'RACI card', 1024, $5) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(board)
    .bind(list)
    .bind(card_type)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed card");
    let work_package: Uuid = sqlx::query_scalar(
        "INSERT INTO wbs_node (tenant_id, project_id, kind, title, card_id)
         VALUES ($1, $2, 'work_package', 'RACI work package', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(card)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed work package");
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
        work_package,
        user,
        reviewer,
    }
}

/// The real action surface, as an admin user. Returns the status and the envelope body.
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

async fn assign(
    fx: &Fixture,
    subject_kind: &str,
    subject_id: Uuid,
    letter: &str,
    position_id: Uuid,
) -> Result<Value, conveyor_actions::ActionError> {
    call(
        fx,
        "raci.assign",
        json!({
            "subject_kind": subject_kind,
            "subject_id": subject_id,
            "letter": letter,
            "position_id": position_id
        }),
    )
    .await
}

async fn seats(fx: &Fixture) -> (Uuid, Uuid, Uuid, Uuid) {
    let tenant = seat(
        fx,
        json!({"chain": "line", "scope_kind": "tenant", "title": "Tenant seat"}),
    )
    .await;
    let programme = seat(
        fx,
        json!({
            "chain": "change", "scope_kind": "programme", "scope_id": fx.programme,
            "title": "Programme seat", "holder_user_id": fx.user
        }),
    )
    .await;
    let project = seat(
        fx,
        json!({
            "chain": "change", "scope_kind": "project", "scope_id": fx.project,
            "title": "Project seat", "holder_user_id": fx.reviewer
        }),
    )
    .await;
    let work_package = seat(
        fx,
        json!({
            "chain": "change", "scope_kind": "work_package", "scope_id": fx.work_package,
            "title": "Work-package seat", "holder_user_id": fx.user
        }),
    )
    .await;
    (tenant, programme, project, work_package)
}

#[tokio::test]
async fn raci_letters_round_trip_and_matrix_reports_completeness() {
    let fx = fixture().await;
    let (tenant_seat, programme_seat, project_seat, work_package_seat) = seats(&fx).await;

    assign(&fx, "project", fx.project, "A", programme_seat)
        .await
        .expect("assign the accountable");
    assign(&fx, "project", fx.project, "R", project_seat)
        .await
        .expect("assign the responsible");
    assign(&fx, "project", fx.project, "C", work_package_seat)
        .await
        .expect("assign the consulted");
    let informed = assign(&fx, "project", fx.project, "I", tenant_seat)
        .await
        .expect("assign the informed");

    let listed = call(
        &fx,
        "raci.list",
        json!({"subject_kind": "project", "subject_id": fx.project}),
    )
    .await
    .expect("raci.list");
    assert_eq!(listed.as_array().map(Vec::len), Some(4), "{listed}");

    let matrix = call(
        &fx,
        "raci.matrix",
        json!({"subject_kind": "project", "subject_id": fx.project}),
    )
    .await
    .expect("raci.matrix");
    assert_eq!(matrix["positions"].as_array().map(Vec::len), Some(4));
    let rows = matrix["rows"].as_array().expect("rows");
    assert_eq!(rows.len(), 1, "{matrix}");
    assert_eq!(rows[0]["complete"], true, "{matrix}");
    assert_eq!(rows[0]["cells"].as_array().map(Vec::len), Some(4));

    // A revoke moves with its version; a replay is not found.
    let id = informed["id"].as_str().expect("id");
    let version = informed["version"].as_i64().expect("version");
    let (status, _) = call_raw(&fx, "raci.revoke", json!({"id": id, "version": version}))
        .await
        .unwrap_or_else(|error| panic!("a revoke is free: {error:?}"));
    assert_eq!(status, 204, "a revoke is a no-content write");
    let replay = call_raw(&fx, "raci.revoke", json!({"id": id, "version": version}))
        .await
        .expect_err("a replayed revoke is not found");
    assert_eq!(replay.status, 404, "{}", replay.detail);
}

#[tokio::test]
async fn a_second_accountable_is_refused() {
    let fx = fixture().await;
    let (_, programme_seat, project_seat, _) = seats(&fx).await;
    assign(&fx, "project", fx.project, "A", programme_seat)
        .await
        .expect("the first accountable");
    let refused = assign(&fx, "project", fx.project, "A", project_seat)
        .await
        .expect_err("a second accountable is refused");
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(refused.code, "accountable_exists");
}

#[tokio::test]
async fn a_responsible_without_an_accountable_is_refused() {
    let fx = fixture().await;
    let (_, _, project_seat, _) = seats(&fx).await;
    let refused = assign(&fx, "project", fx.project, "R", project_seat)
        .await
        .expect_err("an R with no A is refused");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "responsible_required");
}

#[tokio::test]
async fn one_holder_as_accountable_and_responsible_is_refused() {
    let fx = fixture().await;
    let (_, programme_seat, _, work_package_seat) = seats(&fx).await;
    assign(&fx, "project", fx.project, "A", programme_seat)
        .await
        .expect("the accountable");
    // `programme_seat` and `work_package_seat` are different seats held by the same user.
    let refused = assign(&fx, "project", fx.project, "R", work_package_seat)
        .await
        .expect_err("one holder as A and R is refused");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "dual_control_same_holder");
}

/// T20 U7 (#1194): leave exactly one active human member — the sole-holder mode.
async fn only_human(fx: &Fixture) {
    sqlx::query("DELETE FROM membership WHERE tenant_id = $1 AND user_id <> $2")
        .bind(fx.seeded.tenant_id)
        .bind(fx.user)
        .execute(&fx.pg.super_pool)
        .await
        .expect("leave exactly one human member");
}

/// T20 U7 (#1194): leave exactly two active human members.
async fn two_humans(fx: &Fixture) {
    sqlx::query("DELETE FROM membership WHERE tenant_id = $1 AND user_id NOT IN ($2, $3)")
        .bind(fx.seeded.tenant_id)
        .bind(fx.user)
        .bind(fx.reviewer)
        .execute(&fx.pg.super_pool)
        .await
        .expect("leave exactly two human members");
}

/// U7.1 — a one-human tenant completes a subject with two seats.
#[tokio::test]
async fn a_one_human_tenant_completes_a_subject_with_two_seats() {
    let fx = fixture().await;
    // Both seats are held by `dev:alice`, the sole member once the others are removed.
    let (_, programme_seat, _, work_package_seat) = seats(&fx).await;
    only_human(&fx).await;

    assign(&fx, "project", fx.project, "A", programme_seat)
        .await
        .expect("the sole member may be accountable on one seat");
    assign(&fx, "project", fx.project, "R", work_package_seat)
        .await
        .expect("and responsible on another");

    let matrix = call(
        &fx,
        "raci.matrix",
        json!({"subject_kind": "project", "subject_id": fx.project}),
    )
    .await
    .expect("raci.matrix");
    assert_eq!(matrix["sole_holder"], true, "{matrix}");
    assert_eq!(matrix["rows"][0]["complete"], true, "{matrix}");
}

/// U7.2 — a two-human tenant keeps the holder-level rule.
#[tokio::test]
async fn a_two_human_tenant_keeps_the_holder_level_rule() {
    let fx = fixture().await;
    let (_, programme_seat, _, work_package_seat) = seats(&fx).await;
    two_humans(&fx).await;

    assign(&fx, "project", fx.project, "A", programme_seat)
        .await
        .expect("the accountable");
    // Two different seats, one holder: refused while the tenant has two humans.
    let refused = assign(&fx, "project", fx.project, "R", work_package_seat)
        .await
        .expect_err("a two-human tenant keeps the holder-level rule");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "dual_control_same_holder");

    let matrix = call(
        &fx,
        "raci.matrix",
        json!({"subject_kind": "project", "subject_id": fx.project}),
    )
    .await
    .expect("raci.matrix");
    assert_eq!(matrix["sole_holder"], false, "{matrix}");
}

/// U7.3 — one seat is never both accountable and responsible, even in a one-human tenant.
#[tokio::test]
async fn one_seat_is_never_both_letters_in_a_one_human_tenant() {
    let fx = fixture().await;
    let (_, programme_seat, _, _) = seats(&fx).await;
    only_human(&fx).await;

    assign(&fx, "project", fx.project, "A", programme_seat)
        .await
        .expect("the accountable");
    let refused = assign(&fx, "project", fx.project, "R", programme_seat)
        .await
        .expect_err("the same seat cannot wear both letters");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "dual_control_same_holder");
}

/// U7.4 — the sole member may be accountable for the project they implement, and the assignment
/// records that exception. @verify=T20.SOLE
#[tokio::test]
async fn the_sole_member_may_account_for_the_project_they_implement() {
    let fx = fixture().await;
    // `programme_seat` is held by `dev:alice`, the project's implementer below.
    let (_, programme_seat, _, _) = seats(&fx).await;
    only_human(&fx).await;
    sqlx::query(
        "INSERT INTO development_project
            (tenant_id, project_id, repo, lane, implementer_id, acceptance_command)
         VALUES ($1, $2, 'nonagenticai/conveyor', 'issue/1194-accountable-seat', $3, 'cargo test')",
    )
    .bind(fx.seeded.tenant_id)
    .bind(fx.project)
    .bind(fx.user)
    .execute(&fx.pg.super_pool)
    .await
    .expect("charter the project");

    let assigned = assign(&fx, "project", fx.project, "A", programme_seat)
        .await
        .expect("the sole member may be accountable for what they implement");
    assert_eq!(
        assigned["meta"]["sole_holder_waiver"], true,
        "the exception is recorded on the assignment: {assigned}"
    );
    let stored = call(
        &fx,
        "raci.list",
        json!({"subject_kind": "project", "subject_id": fx.project}),
    )
    .await
    .expect("raci.list");
    assert_eq!(stored[0]["id"], assigned["id"], "{stored}");
    assert_eq!(
        stored[0]["meta"]["sole_holder_waiver"], true,
        "a reader sees the exception: {stored}"
    );
}

/// The published record carries the seats and the letters that `scripts/verify-project.py` judges
/// for T20.ROLES and T20.DECISIONS, and never a seat's holder.
#[tokio::test]
async fn the_published_record_carries_the_seats_and_letters_without_the_holder() {
    let fx = fixture().await;
    let (_, programme_seat, project_seat, _) = seats(&fx).await;
    let assigned = assign(&fx, "project", fx.project, "A", programme_seat)
        .await
        .expect("the accountable");

    let mut tx = conveyor_store::begin_scoped_read_only(&fx.pg.runtime, fx.seeded.tenant)
        .await
        .expect("scope the read");
    let record = conveyor_store::organisation::organisation_json_tx(&mut tx, fx.seeded.tenant)
        .await
        .expect("the organisation record");
    let _ = tx.rollback().await;

    let position = |id: Uuid| {
        record["positions"]
            .as_array()
            .expect("positions")
            .iter()
            .find(|row| row["id"] == json!(id))
            .cloned()
            .expect("the seat is published")
    };
    let programme = position(programme_seat);
    assert_eq!(programme["scope_kind"], "programme", "{programme}");
    assert_eq!(programme["scope_id"], json!(fx.programme), "{programme}");
    assert_eq!(programme["vacant"], false, "{programme}");
    assert!(programme.get("holder_user_id").is_none(), "{programme}");
    assert_eq!(position(project_seat)["title"], "Project seat");
    assert_eq!(
        record["raci_assignments"],
        json!([{
            "id": assigned["id"],
            "subject_kind": "project",
            "subject_id": fx.project,
            "letter": "A",
            "position_id": programme_seat,
        }])
    );
}

/// RQ-06 — the exception is recorded where it was used and nowhere else: a normal assignment
/// carries no marker, a caller cannot write one, and the responsible seat of a shared holder
/// carries it beside the caller's own metadata. @verify=T20.SOLE
#[tokio::test]
async fn the_sole_holder_exception_is_recorded_only_where_it_was_used() {
    let fx = fixture().await;
    let (_, programme_seat, _, work_package_seat) = seats(&fx).await;
    only_human(&fx).await;

    let claimed = json!({"note": "kept", "sole_holder_waiver": true});
    let mut stored = Vec::new();
    for (letter, seat) in [("A", programme_seat), ("R", work_package_seat)] {
        stored.push(
            call(
                &fx,
                "raci.assign",
                json!({
                    "subject_kind": "project",
                    "subject_id": fx.project,
                    "letter": letter,
                    "position_id": seat,
                    "meta": claimed,
                }),
            )
            .await
            .expect("the assignment"),
        );
    }
    assert_eq!(
        stored[0]["meta"],
        json!({"note": "kept"}),
        "nobody was responsible yet, so no exception applied and the claim is dropped"
    );
    assert_eq!(
        stored[1]["meta"],
        json!({"note": "kept", "sole_holder_waiver": true}),
        "the responsible seat shares the accountable's holder"
    );
}

#[tokio::test]
async fn the_implementer_cannot_be_the_accountable() {
    let fx = fixture().await;
    sqlx::query(
        "INSERT INTO development_project
            (tenant_id, project_id, repo, lane, implementer_id, acceptance_command)
         VALUES ($1, $2, 'nonagenticai/conveyor', 'issue/1141-raci', $3, 'cargo test')",
    )
    .bind(fx.seeded.tenant_id)
    .bind(fx.project)
    .bind(fx.user)
    .execute(&fx.pg.super_pool)
    .await
    .expect("charter the project");
    let (_, programme_seat, _, _) = seats(&fx).await;
    // `programme_seat` is held by the project's implementer.
    let refused = assign(&fx, "project", fx.project, "A", programme_seat)
        .await
        .expect_err("the implementer cannot be the accountable");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "dual_control_same_holder");
}
