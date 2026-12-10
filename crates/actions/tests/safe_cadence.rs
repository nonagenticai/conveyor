//! #1595 P4 — the PI timebox and the commitment half through the action surface.
//!
//! `cargo test -p conveyor-actions --test safe_cadence`.
//!
//! @verify=SAFE-P4.1 `pi_commitments_roundtrip`: a PI cadence in a tranche with two member teams
//! records per-team objectives (planned and actual business value), a ROAM risk and a
//! confidence vote, and reads them all back; a re-vote updates the one vote.
//! @verify=SAFE-P4.2 `pi_requires_a_tranche`: a PI create without a tranche (or without a timebox)
//! is a 422 naming the field; a sprint without a tranche is accepted; a team outside the PI's
//! tranche cannot record an objective.
//! @verify=SAFE-P4.3 `release_kind_and_window_check`: `release` is a cadence kind, and an end before
//! the start is refused by the action and by the table's CHECK for a raw writer.

mod support;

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

/// A tenant with a programme (its portfolio and default value stream come from the triggers).
async fn programme_fixture() -> (support::Pg, support::Seeded, Uuid) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, owner_user_id)
         VALUES ($1, 'SAFe cadence programme', $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed programme");
    (pg, seeded, programme)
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
async fn pi_commitments_roundtrip() {
    let (pg, seeded, programme) = programme_fixture().await;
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
    for team in [alpha_id, beta_id] {
        call(
            &pg,
            &seeded,
            "tranche_teams.add",
            json!({"tranche_id": tranche, "team_id": team}),
        )
        .await
        .expect("a team joins the tranche");
    }

    let pi = call(
        &pg,
        &seeded,
        "cadences.create",
        json!({
            "programme_id": programme,
            "kind": "pi",
            "period": "PI-2027.1",
            "tranche_id": tranche,
            "starts_on": "2027-01-04",
            "ends_on": "2027-02-12",
        }),
    )
    .await
    .expect("cadences.create kind=pi");
    assert_eq!(pi["kind"], "pi");
    assert_eq!(pi["tranche_id"], tranche.to_string());
    assert_eq!(pi["starts_on"], "2027-01-04");
    let pi_id = uuid_of(&pi["id"]);

    let alpha_objective = call(
        &pg,
        &seeded,
        "pi_objectives.create",
        json!({
            "cadence_id": pi_id,
            "team_id": alpha_id,
            "key": "OBJ-1",
            "name": "Ship the first increment",
            "planned_value": 10,
            "actual_value": 8,
        }),
    )
    .await
    .expect("pi_objectives.create alpha");
    assert_eq!(alpha_objective["planned_value"], 10);
    assert_eq!(alpha_objective["actual_value"], 8);
    assert_eq!(alpha_objective["status"], "planned");

    call(
        &pg,
        &seeded,
        "pi_objectives.create",
        json!({
            "cadence_id": pi_id,
            "team_id": beta_id,
            "key": "OBJ-1",
            "name": "Beta's objective",
            "planned_value": 5,
            "status": "committed",
        }),
    )
    .await
    .expect("pi_objectives.create beta");

    let risk = call(
        &pg,
        &seeded,
        "pi_risks.create",
        json!({
            "cadence_id": pi_id,
            "team_id": alpha_id,
            "key": "RISK-1",
            "description": "The dependency may slip",
            "roam": "owned",
            "mitigation": "Weekly check with the dependency owner",
        }),
    )
    .await
    .expect("pi_risks.create");
    assert_eq!(risk["roam"], "owned");

    let alpha_vote = call(
        &pg,
        &seeded,
        "pi_confidence_votes.cast",
        json!({"cadence_id": pi_id, "team_id": alpha_id, "vote": 4}),
    )
    .await
    .expect("alpha votes");
    assert_eq!(alpha_vote["vote"], 4);
    call(
        &pg,
        &seeded,
        "pi_confidence_votes.cast",
        json!({"cadence_id": pi_id, "team_id": beta_id, "vote": 2}),
    )
    .await
    .expect("beta votes");

    let objectives = call(
        &pg,
        &seeded,
        "pi_objectives.list",
        json!({"cadence_id": pi_id}),
    )
    .await
    .expect("pi_objectives.list");
    let items = objectives["items"].as_array().expect("items");
    assert_eq!(items.len(), 2, "two teams, two objectives");
    let alpha_read = call(
        &pg,
        &seeded,
        "pi_objectives.get",
        json!({"id": uuid_of(&alpha_objective["id"])}),
    )
    .await
    .expect("pi_objectives.get");
    assert_eq!(alpha_read["actual_value"], 8);

    let risks = call(&pg, &seeded, "pi_risks.list", json!({"cadence_id": pi_id}))
        .await
        .expect("pi_risks.list");
    assert_eq!(risks["items"].as_array().expect("items").len(), 1);
    let votes = call(
        &pg,
        &seeded,
        "pi_confidence_votes.list",
        json!({"cadence_id": pi_id}),
    )
    .await
    .expect("pi_confidence_votes.list");
    assert_eq!(votes["items"].as_array().expect("items").len(), 2);

    // A re-vote updates the one row: still two votes, beta now at 3, version bumped.
    let beta_vote_id = votes["items"]
        .as_array()
        .expect("items")
        .iter()
        .find(|row| row["team_id"] == beta_id.to_string())
        .map(|row| uuid_of(&row["id"]))
        .expect("beta's vote");
    call(
        &pg,
        &seeded,
        "pi_confidence_votes.cast",
        json!({"cadence_id": pi_id, "team_id": beta_id, "vote": 3}),
    )
    .await
    .expect("beta re-votes");
    let votes = call(
        &pg,
        &seeded,
        "pi_confidence_votes.list",
        json!({"cadence_id": pi_id}),
    )
    .await
    .expect("pi_confidence_votes.list after the re-vote");
    let items = votes["items"].as_array().expect("items");
    assert_eq!(items.len(), 2, "a re-vote updates, never appends");
    let beta_read = items
        .iter()
        .find(|row| uuid_of(&row["id"]) == beta_vote_id)
        .expect("the same vote row");
    assert_eq!(beta_read["vote"], 3);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pi_requires_a_tranche() {
    let (pg, seeded, programme) = programme_fixture().await;
    let tranche = tranche_row(&pg, seeded.tenant_id, programme, 0).await;

    let refused = call_with(
        &pg,
        &seeded,
        "cadences.create",
        json!({
            "programme_id": programme,
            "kind": "pi",
            "period": "PI-2027.2",
            "starts_on": "2027-03-01",
            "ends_on": "2027-04-01",
        }),
        None,
    )
    .await
    .expect_err("a PI without a tranche is refused");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert!(
        refused
            .errors
            .iter()
            .any(|error| error.field == "tranche_id"),
        "the refusal names tranche_id: {:?}",
        refused.errors
    );

    let refused = call_with(
        &pg,
        &seeded,
        "cadences.create",
        json!({
            "programme_id": programme,
            "kind": "pi",
            "period": "PI-2027.2",
            "tranche_id": tranche,
            "starts_on": "2027-03-01",
        }),
        None,
    )
    .await
    .expect_err("a PI without an end date is refused");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert!(
        refused.errors.iter().any(|error| error.field == "ends_on"),
        "the refusal names ends_on: {:?}",
        refused.errors
    );

    // Another kind may carry no tranche and no timebox.
    let sprint = call(
        &pg,
        &seeded,
        "cadences.create",
        json!({
            "programme_id": programme,
            "kind": "sprint",
            "period": "Sprint 1",
        }),
    )
    .await
    .expect("a sprint without a tranche");
    assert_eq!(sprint["kind"], "sprint");
    assert!(sprint["tranche_id"].is_null());

    // A team outside the PI's tranche cannot record an objective.
    let pi = call(
        &pg,
        &seeded,
        "cadences.create",
        json!({
            "programme_id": programme,
            "kind": "pi",
            "period": "PI-2027.2",
            "tranche_id": tranche,
            "starts_on": "2027-03-01",
            "ends_on": "2027-04-01",
        }),
    )
    .await
    .expect("the PI");
    let outsider = call(
        &pg,
        &seeded,
        "teams.create",
        json!({"key": "outsider", "name": "Outsider team"}),
    )
    .await
    .expect("teams.create outsider");
    let refused = call_with(
        &pg,
        &seeded,
        "pi_objectives.create",
        json!({
            "cadence_id": uuid_of(&pi["id"]),
            "team_id": uuid_of(&outsider["id"]),
            "key": "OBJ-1",
            "name": "Not a member",
            "planned_value": 1,
        }),
        None,
    )
    .await
    .expect_err("a non-member team is refused");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert!(
        refused.errors.iter().any(|error| error.field == "team_id"),
        "the refusal names team_id: {:?}",
        refused.errors
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn release_kind_and_window_check() {
    let (pg, seeded, programme) = programme_fixture().await;

    let refused = call_with(
        &pg,
        &seeded,
        "cadences.create",
        json!({
            "programme_id": programme,
            "kind": "release",
            "period": "Release 2027.1",
            "starts_on": "2027-03-01",
            "ends_on": "2027-02-01",
        }),
        None,
    )
    .await
    .expect_err("an end before the start is refused");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert!(
        refused.errors.iter().any(|error| error.field == "ends_on"),
        "the refusal names ends_on: {:?}",
        refused.errors
    );

    let release = call(
        &pg,
        &seeded,
        "cadences.create",
        json!({
            "programme_id": programme,
            "kind": "release",
            "period": "Release 2027.1",
            "starts_on": "2027-02-01",
            "ends_on": "2027-03-01",
        }),
    )
    .await
    .expect("a release window is accepted");
    assert_eq!(release["kind"], "release");
    assert_eq!(release["starts_on"], "2027-02-01");

    // The table's CHECK, not only the action, refuses a raw writer.
    let raw = sqlx::query(
        "INSERT INTO programme_cadence
             (tenant_id, programme_id, kind, period, starts_on, ends_on)
         VALUES ($1, $2, 'release', 'bad window', '2027-03-01', '2027-02-01')",
    )
    .bind(seeded.tenant_id)
    .bind(programme)
    .execute(&pg.super_pool)
    .await
    .expect_err("the table refuses an inverted window");
    assert_eq!(
        raw.as_database_error().and_then(|error| error.code()),
        Some("23514".into()),
        "{raw}"
    );
}
