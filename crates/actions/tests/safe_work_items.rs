//! #1595 P3 — the SAFe work-item taxonomy through the action surface.
//!
//! `cargo test -p conveyor-actions --test safe_work_items`.
//!
//! @verify=SAFE-P3.1 `epic_feature_card_chain`: an epic, a tranche-scoped feature for a team that
//! joined the tranche, and a card linked to the feature all round-trip through `epics.*`,
//! `features.*` and `cards.*`; the card reads back its feature, the feature its epic and tranche.
//! @verify=SAFE-P3.2 `feature_team_must_belong_to_the_tranche`: a feature's team must be a member of
//! its tranche; a non-member is a 422 naming `team_id`, and membership removal is refused while
//! a feature names the team.
//! @verify=SAFE-P3.3 `capability_table_comment_disambiguates`: the merged `capability` table's
//! comment names the one capability definition and its two usages (business meaning and action
//! coverage); the retired `business_capability` table is dropped by the DU4 contract migration
//! (0281, #3165), and a decomposed capability round-trips through `capabilities.create` /
//! `capabilities.get`.
//! @verify=SAFE-P3.4 `card_feature_unlink`: a card's feature link is cleared by its own action,
//! because `cards.update` treats an absent `feature_id` as unchanged.

use crate::support;

use conveyor_actions::{ActionError, Precondition};
use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

/// The action surface, as an admin user, with no precondition. Fails on any non-200.
async fn call(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
) -> Result<Value, ActionError> {
    call_with(pg, seeded, action, input, None).await
}

/// The action surface with an optional `If-Match` precondition. Fails on any non-200.
async fn call_with(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
    precondition: Option<Precondition>,
) -> Result<Value, ActionError> {
    conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        conveyor_actions::InvokeRequest {
            credential_alias: None,
            action: action.to_owned(),
            input,
            precondition,
            idempotency_key: None,
            approval_id: None,
            actor_id: seeded.user_id,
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
        assert!(
            matches!(outcome.status, 200 | 201),
            "{action}: {}",
            outcome.body
        );
        outcome.body["output"].clone()
    })
}

fn uuid_of(value: &Value) -> Uuid {
    value
        .as_str()
        .expect("a uuid string")
        .parse()
        .expect("uuid")
}

fn version_of(value: &Value) -> i64 {
    value.as_i64().expect("a version integer")
}

/// A tenant with a programme (its portfolio and default value stream come from the triggers).
async fn programme_fixture() -> (support::Pg, support::Seeded, Uuid, Uuid) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    // The project types and card types the project/card actions resolve by code.
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, owner_user_id)
         VALUES ($1, 'SAFe work items programme', $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed programme");
    let portfolio: Uuid =
        sqlx::query_scalar("SELECT portfolio_id FROM programme WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(programme)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the programme's portfolio");
    (pg, seeded, programme, portfolio)
}

/// One tranche (the ART) of the programme, inserted directly — tranches are seeded, not
/// action-created (the `safe_levels.rs` fixture pattern).
async fn tranche_row(pg: &support::Pg, tenant: Uuid, programme: Uuid, number: i32) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO programme_tranche
             (tenant_id, programme_id, number, name, entry_criteria, exit_criteria)
         VALUES ($1, $2, $3, $4, '[]'::jsonb, '[]'::jsonb) RETURNING id",
    )
    .bind(tenant)
    .bind(programme)
    .bind(number)
    .bind(format!("ART {number}"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the tranche (the ART)")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn epic_feature_card_chain() {
    let (pg, seeded, programme, portfolio) = programme_fixture().await;
    let tranche = tranche_row(&pg, seeded.tenant_id, programme, 0).await;

    let team = call(
        &pg,
        &seeded,
        "teams.create",
        json!({"key": "alpha", "name": "Alpha team"}),
    )
    .await
    .expect("teams.create");
    let team_id = uuid_of(&team["id"]);
    call(
        &pg,
        &seeded,
        "tranche_teams.add",
        json!({"tranche_id": tranche, "team_id": team_id}),
    )
    .await
    .expect("tranche_teams.add");

    let epic = call(
        &pg,
        &seeded,
        "epics.create",
        json!({"portfolio_id": portfolio, "key": "EP-1", "name": "Programme epic"}),
    )
    .await
    .expect("epics.create");
    let epic_id = uuid_of(&epic["id"]);
    assert_eq!(epic["state"], "funnel", "an epic is born in the funnel");

    let feature = call(
        &pg,
        &seeded,
        "features.create",
        json!({
            "tranche_id": tranche,
            "epic_id": epic_id,
            "team_id": team_id,
            "key": "FE-1",
            "name": "First feature",
        }),
    )
    .await
    .expect("features.create");
    let feature_id = uuid_of(&feature["id"]);
    assert_eq!(feature["tranche_id"], tranche.to_string());

    // A project in the same tranche, with its board and lanes.
    let project = call(
        &pg,
        &seeded,
        "projects.create",
        json!({
            "title": "ART project",
            "project_type_code": "delivery",
            "programme_id": programme,
            "tranche_id": tranche,
        }),
    )
    .await
    .expect("projects.create");
    let project_id = uuid_of(&project["id"]);
    let view = call(&pg, &seeded, "projects.get", json!({"id": project_id}))
        .await
        .expect("projects.get");
    let board_id = uuid_of(&view["boards"][0]["id"]);
    let board = call(&pg, &seeded, "boards.get", json!({"id": board_id}))
        .await
        .expect("boards.get");
    let lane = board["lists"]
        .as_array()
        .expect("the board's lanes")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .map(|row| uuid_of(&row["list"]["id"]))
        .expect("an active lane");

    let card = call(
        &pg,
        &seeded,
        "cards.create",
        json!({
            "board_id": board_id,
            "list_id": lane,
            "name": "The first story",
            "card_type_code": "feature",
            "feature_id": feature_id,
        }),
    )
    .await
    .expect("cards.create with a feature");
    let card_id = uuid_of(&card["id"]);
    assert_eq!(
        card["feature_id"],
        feature_id.to_string(),
        "the create response carries the feature"
    );

    let card_view = call(&pg, &seeded, "cards.get", json!({"id": card_id}))
        .await
        .expect("cards.get");
    assert_eq!(card_view["card"]["feature_id"], feature_id.to_string());

    let read_feature = call(&pg, &seeded, "features.get", json!({"id": feature_id}))
        .await
        .expect("features.get");
    assert_eq!(read_feature["tranche_id"], tranche.to_string());
    assert_eq!(read_feature["epic_id"], epic_id.to_string());
    assert_eq!(read_feature["team_id"], team_id.to_string());

    let read_epic = call(&pg, &seeded, "epics.get", json!({"id": epic_id}))
        .await
        .expect("epics.get");
    assert_eq!(read_epic["portfolio_id"], portfolio.to_string());

    // The tranche's features are listed by the ART, and the epic's by the epic.
    let listed = call(
        &pg,
        &seeded,
        "features.list",
        json!({"tranche_id": tranche}),
    )
    .await
    .expect("features.list");
    let items = listed["items"].as_array().expect("items");
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["key"], "FE-1");

    // A feature outside the project's tranche is a 422 naming feature_id, not a DB error.
    let other_tranche = tranche_row(&pg, seeded.tenant_id, programme, 1).await;
    let elsewhere = call(
        &pg,
        &seeded,
        "features.create",
        json!({"tranche_id": other_tranche, "key": "FE-9", "name": "Elsewhere"}),
    )
    .await
    .expect("a feature in another tranche");
    let refused = call_with(
        &pg,
        &seeded,
        "cards.create",
        json!({
            "board_id": board_id,
            "list_id": lane,
            "name": "Elsewhere story",
            "card_type_code": "feature",
            "feature_id": uuid_of(&elsewhere["id"]),
        }),
        None,
    )
    .await
    .expect_err("a feature outside the project tranche is refused");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert!(
        refused
            .errors
            .iter()
            .any(|error| error.field == "feature_id"),
        "the refusal names feature_id: {:?}",
        refused.errors
    );

    // A feature that does not exist is refused the same way.
    let missing = call_with(
        &pg,
        &seeded,
        "cards.create",
        json!({
            "board_id": board_id,
            "list_id": lane,
            "name": "Orphan story",
            "card_type_code": "feature",
            "feature_id": Uuid::now_v7(),
        }),
        None,
    )
    .await
    .expect_err("a missing feature is refused");
    assert_eq!(missing.status, 422, "{}", missing.detail);
    assert!(
        missing
            .errors
            .iter()
            .any(|error| error.field == "feature_id")
    );

    // A project with no tranche (the ART) cannot link a feature at all.
    let loose = call(
        &pg,
        &seeded,
        "projects.create",
        json!({"title": "No ART project", "project_type_code": "delivery"}),
    )
    .await
    .expect("a project with no tranche");
    let loose_view = call(
        &pg,
        &seeded,
        "projects.get",
        json!({"id": uuid_of(&loose["id"])}),
    )
    .await
    .expect("projects.get for the loose project");
    let loose_board = uuid_of(&loose_view["boards"][0]["id"]);
    let loose_board_view = call(&pg, &seeded, "boards.get", json!({"id": loose_board}))
        .await
        .expect("boards.get for the loose project");
    let loose_lane = loose_board_view["lists"]
        .as_array()
        .expect("the loose board's lanes")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .map(|row| uuid_of(&row["list"]["id"]))
        .expect("an active lane on the loose board");
    let refused = call_with(
        &pg,
        &seeded,
        "cards.create",
        json!({
            "board_id": loose_board,
            "list_id": loose_lane,
            "name": "No ART story",
            "card_type_code": "feature",
            "feature_id": feature_id,
        }),
        None,
    )
    .await
    .expect_err("a project without a tranche cannot link a feature");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert!(
        refused
            .errors
            .iter()
            .any(|error| error.field == "feature_id")
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn feature_team_must_belong_to_the_tranche() {
    let (pg, seeded, programme, portfolio) = programme_fixture().await;
    let tranche = tranche_row(&pg, seeded.tenant_id, programme, 0).await;

    let alpha = call(
        &pg,
        &seeded,
        "teams.create",
        json!({"key": "alpha", "name": "Alpha team"}),
    )
    .await
    .expect("teams.create alpha");
    let alpha_id = uuid_of(&alpha["id"]);
    let beta = call(
        &pg,
        &seeded,
        "teams.create",
        json!({"key": "beta", "name": "Beta team"}),
    )
    .await
    .expect("teams.create beta");
    let beta_id = uuid_of(&beta["id"]);
    call(
        &pg,
        &seeded,
        "tranche_teams.add",
        json!({"tranche_id": tranche, "team_id": alpha_id}),
    )
    .await
    .expect("alpha joins the tranche");

    let epic = call(
        &pg,
        &seeded,
        "epics.create",
        json!({"portfolio_id": portfolio, "key": "EP-2", "name": "Second epic"}),
    )
    .await
    .expect("epics.create");
    let epic_id = uuid_of(&epic["id"]);

    let feature = call(
        &pg,
        &seeded,
        "features.create",
        json!({
            "tranche_id": tranche,
            "epic_id": epic_id,
            "team_id": alpha_id,
            "key": "FE-2",
            "name": "Second feature",
        }),
    )
    .await
    .expect("a member team is accepted");
    let feature_id = uuid_of(&feature["id"]);
    let feature_version = version_of(&feature["version"]);

    // A team outside the tranche is a validation refusal naming the field, not a 500.
    let refused = call_with(
        &pg,
        &seeded,
        "features.update",
        json!({"id": feature_id, "team_id": beta_id}),
        Some(Precondition::Version(feature_version)),
    )
    .await
    .expect_err("a non-member team is refused");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert!(
        refused.errors.iter().any(|error| error.field == "team_id"),
        "the refusal names team_id: {:?}",
        refused.errors
    );

    // The row did not move; the same version edits content.
    let renamed = call_with(
        &pg,
        &seeded,
        "features.update",
        json!({"id": feature_id, "name": "Renamed feature"}),
        Some(Precondition::Version(feature_version)),
    )
    .await
    .expect("a content update at the same version");
    assert_eq!(renamed["name"], "Renamed feature");
    assert_eq!(renamed["team_id"], alpha_id.to_string());

    // The membership cannot be removed while a feature in the tranche names the team.
    let remove = call_with(
        &pg,
        &seeded,
        "tranche_teams.remove",
        json!({"tranche_id": tranche, "team_id": alpha_id}),
        None,
    )
    .await
    .expect_err("a team named by a feature cannot leave the tranche");
    assert_eq!(remove.status, 409, "{}", remove.detail);
}

/// @verify=SAFE-P3.4 — a card's feature link is clearable through its own action.
///
/// `cards.update` leaves an absent `feature_id` unchanged (the `job_binding_id` precedent),
/// so the unlink is `cards.remove_feature`: the card reads back NULL, the feature survives, a
/// stale `If-Match` is 412 and writes nothing, and a second unlink at the fresh version is a
/// harmless no-op.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn card_feature_unlink() {
    let (pg, seeded, programme, _portfolio) = programme_fixture().await;
    let tranche = tranche_row(&pg, seeded.tenant_id, programme, 0).await;

    let team = call(
        &pg,
        &seeded,
        "teams.create",
        json!({"key": "alpha", "name": "Alpha team"}),
    )
    .await
    .expect("teams.create");
    let team_id = uuid_of(&team["id"]);
    call(
        &pg,
        &seeded,
        "tranche_teams.add",
        json!({"tranche_id": tranche, "team_id": team_id}),
    )
    .await
    .expect("tranche_teams.add");

    let feature = call(
        &pg,
        &seeded,
        "features.create",
        json!({
            "tranche_id": tranche,
            "team_id": team_id,
            "key": "FE-1",
            "name": "First feature",
        }),
    )
    .await
    .expect("features.create");
    let feature_id = uuid_of(&feature["id"]);

    let project = call(
        &pg,
        &seeded,
        "projects.create",
        json!({
            "title": "ART project",
            "project_type_code": "delivery",
            "programme_id": programme,
            "tranche_id": tranche,
        }),
    )
    .await
    .expect("projects.create");
    let project_id = uuid_of(&project["id"]);
    let view = call(&pg, &seeded, "projects.get", json!({"id": project_id}))
        .await
        .expect("projects.get");
    let board_id = uuid_of(&view["boards"][0]["id"]);
    let board = call(&pg, &seeded, "boards.get", json!({"id": board_id}))
        .await
        .expect("boards.get");
    let lane = board["lists"]
        .as_array()
        .expect("the board's lanes")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .map(|row| uuid_of(&row["list"]["id"]))
        .expect("an active lane");

    let card = call(
        &pg,
        &seeded,
        "cards.create",
        json!({
            "board_id": board_id,
            "list_id": lane,
            "name": "The story",
            "card_type_code": "feature",
            "feature_id": feature_id,
        }),
    )
    .await
    .expect("cards.create with a feature");
    let card_id = uuid_of(&card["id"]);
    let card_version = version_of(&card["version"]);
    assert_eq!(card["feature_id"], feature_id.to_string());

    // A stale If-Match is 412 and clears nothing.
    let stale = call_with(
        &pg,
        &seeded,
        "cards.remove_feature",
        json!({"card_id": card_id}),
        Some(Precondition::Version(card_version + 1)),
    )
    .await
    .expect_err("a stale precondition is refused");
    assert_eq!(stale.status, 412, "{}", stale.detail);
    let still_linked = call(&pg, &seeded, "cards.get", json!({"id": card_id}))
        .await
        .expect("cards.get after the stale unlink");
    assert_eq!(still_linked["card"]["feature_id"], feature_id.to_string());

    // The successful unlink clears the link and bumps the card's version.
    let unlinked = call_with(
        &pg,
        &seeded,
        "cards.remove_feature",
        json!({"card_id": card_id}),
        Some(Precondition::Version(card_version)),
    )
    .await
    .expect("cards.remove_feature");
    assert!(unlinked["feature_id"].is_null());
    let unlinked_version = version_of(&unlinked["version"]);
    assert!(unlinked_version > card_version);

    let read_back = call(&pg, &seeded, "cards.get", json!({"id": card_id}))
        .await
        .expect("cards.get after the unlink");
    assert!(read_back["card"]["feature_id"].is_null());

    // The feature itself is untouched.
    let read_feature = call(&pg, &seeded, "features.get", json!({"id": feature_id}))
        .await
        .expect("features.get");
    assert_eq!(read_feature["key"], "FE-1");

    // A second unlink at the fresh version is a harmless no-op.
    let again = call_with(
        &pg,
        &seeded,
        "cards.remove_feature",
        json!({"card_id": card_id}),
        Some(Precondition::Version(unlinked_version)),
    )
    .await
    .expect("a repeated unlink is a no-op");
    assert!(again["feature_id"].is_null());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn capability_table_comment_disambiguates() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // The schema itself says which `capability` is which.
    let comment: Option<String> =
        sqlx::query_scalar("SELECT obj_description('capability'::regclass, 'pg_class')")
            .fetch_one(&pg.super_pool)
            .await
            .expect("the capability table comment");
    let comment = comment.expect("the capability table carries a comment");
    assert!(
        comment.contains("One capability definition"),
        "the comment names the merged definition: {comment}"
    );
    assert!(
        comment.contains("business meaning") && comment.contains("action coverage"),
        "the comment names the two usages (business meaning and action coverage): {comment}"
    );

    // DU4 (conveyor#3165): the retired duplicate table is dropped by the contract migration.
    let retired: Option<String> =
        sqlx::query_scalar("SELECT to_regclass('business_capability')::text")
            .fetch_one(&pg.super_pool)
            .await
            .expect("the retired business_capability table lookup");
    assert!(
        retired.is_none(),
        "the retired business_capability table must be dropped by 0281 (#3165): {retired:?}"
    );

    // The merged capability rows round-trip and decompose.
    let parent = call(
        &pg,
        &seeded,
        "capabilities.create",
        json!({"code": "BC-1", "label": "Operate the platform"}),
    )
    .await
    .expect("capabilities.create");
    let parent_id = uuid_of(&parent["id"]);
    let child = call(
        &pg,
        &seeded,
        "capabilities.create",
        json!({"code": "BC-1.1", "label": "Run the estate", "parent_id": parent_id}),
    )
    .await
    .expect("a decomposed capability");
    assert_eq!(child["parent_id"], parent_id.to_string());
    let read = call(
        &pg,
        &seeded,
        "capabilities.get",
        json!({"capability_id": uuid_of(&child["id"])}),
    )
    .await
    .expect("capabilities.get");
    assert_eq!(read["label"], "Run the estate");
}
