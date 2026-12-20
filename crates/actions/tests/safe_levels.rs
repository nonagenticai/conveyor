//! #1595 P2 — the SAFe levels above and below the programme, through the action surface.
//!
//! `cargo test -p conveyor-actions --test safe_levels`.
//!
//! @verify=SAFE-P2.1 `levels_and_membership_roundtrip`: a value stream under the programme's
//! portfolio, a persistent team, and the team joined to the tranche (the ART) all round-trip
//! through `value_streams.*`, `teams.*` and `tranche_teams.*`.
//! @verify=SAFE-P2.2 `project_tranche_backfill_covers_the_seed`: after `programmes.refresh`, every
//! seeded project whose `meta.tranche` names a tranche carries that tranche; a project whose
//! `meta.tranche` names none keeps a null `tranche_id`.

#[path = "support/mod.rs"]
mod support;

use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

/// The action surface, as an admin user. Fails on any non-200.
async fn call(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
) -> Result<Value, conveyor_actions::ActionError> {
    conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        conveyor_actions::InvokeRequest {
            credential_alias: None,
            action: action.to_owned(),
            input,
            precondition: None,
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
async fn programme_fixture() -> (support::Pg, support::Seeded, Uuid, Uuid) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, owner_user_id)
         VALUES ($1, 'SAFe levels programme', $2) RETURNING id",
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

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn levels_and_membership_roundtrip() {
    let (pg, seeded, programme, portfolio) = programme_fixture().await;

    // The programme's default value stream was created by the migration's trigger, and the
    // programme read names it.
    let read_programme = call(&pg, &seeded, "programmes.get", json!({"id": programme}))
        .await
        .expect("programmes.get");
    let default_stream = uuid_of(&read_programme["value_stream_id"]);

    let stream = call(
        &pg,
        &seeded,
        "value_streams.create",
        json!({
            "key": "platform",
            "name": "Platform value stream",
            "portfolio_id": portfolio,
        }),
    )
    .await
    .expect("value_streams.create");
    let stream_id = uuid_of(&stream["id"]);
    assert_ne!(
        stream_id, default_stream,
        "a named value stream is its own row"
    );
    let read_stream = call(&pg, &seeded, "value_streams.get", json!({"id": stream_id}))
        .await
        .expect("value_streams.get");
    assert_eq!(read_stream["name"], "Platform value stream");
    assert_eq!(read_stream["portfolio_id"], portfolio.to_string());
    let listed = call(
        &pg,
        &seeded,
        "value_streams.list",
        json!({"portfolio_id": portfolio}),
    )
    .await
    .expect("value_streams.list");
    assert_eq!(
        listed["items"].as_array().expect("items").len(),
        2,
        "the default and the named value stream"
    );

    let team = call(
        &pg,
        &seeded,
        "teams.create",
        json!({"key": "alpha", "name": "Alpha team"}),
    )
    .await
    .expect("teams.create");
    let team_id = uuid_of(&team["id"]);

    let tranche: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche
             (tenant_id, programme_id, number, name, entry_criteria, exit_criteria)
         VALUES ($1, $2, 0, 'Platform ART', '[]'::jsonb, '[]'::jsonb) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the tranche (the ART)");

    let added = call(
        &pg,
        &seeded,
        "tranche_teams.add",
        json!({"tranche_id": tranche, "team_id": team_id}),
    )
    .await
    .expect("tranche_teams.add");
    assert_eq!(uuid_of(&added["tranche_id"]), tranche);

    let members = call(
        &pg,
        &seeded,
        "tranche_teams.list",
        json!({"tranche_id": tranche}),
    )
    .await
    .expect("tranche_teams.list");
    let members = members["items"].as_array().expect("items");
    assert_eq!(members.len(), 1, "one team joined the ART");
    assert_eq!(members[0]["team_key"], "alpha");
    assert_eq!(members[0]["team_name"], "Alpha team");

    // A second add is the same membership, not a conflict.
    let again = call(
        &pg,
        &seeded,
        "tranche_teams.add",
        json!({"tranche_id": tranche, "team_id": team_id}),
    )
    .await
    .expect("the repeated add");
    assert_eq!(again["id"], added["id"]);

    // A team read and the membership removal close the loop.
    let read_team = call(&pg, &seeded, "teams.get", json!({"id": team_id}))
        .await
        .expect("teams.get");
    assert_eq!(read_team["key"], "alpha");
    call(
        &pg,
        &seeded,
        "tranche_teams.remove",
        json!({"tranche_id": tranche, "team_id": team_id}),
    )
    .await
    .expect("tranche_teams.remove");
    let empty = call(
        &pg,
        &seeded,
        "tranche_teams.list",
        json!({"tranche_id": tranche}),
    )
    .await
    .expect("the emptied list");
    assert!(empty["items"].as_array().expect("items").is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn project_tranche_backfill_covers_the_seed() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");

    // A project that names no tranche row is left alone (the rule's negative half).
    let odd: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, meta)
         VALUES ($1, 'ODD', 'Odd project', '{\"tranche\": \"none\"}'::jsonb) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the unmatched project");

    call(&pg, &seeded, "programmes.refresh", json!({}))
        .await
        .expect("programmes.refresh");

    // Every seeded project whose meta names a tranche resolves to a real tranche row.
    let unresolved: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM project
          WHERE tenant_id = $1 AND tranche_id IS NULL
            AND meta->>'tranche' ~ '^[0-9]+$'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the unresolved seeded projects");
    assert_eq!(unresolved, 0, "every seeded project resolves its tranche");

    let linked: i64 = sqlx::query_scalar(
        "SELECT count(*)
           FROM project p
           JOIN programme_tranche t
             ON t.tenant_id = p.tenant_id AND t.id = p.tranche_id
          WHERE p.tenant_id = $1",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the linked projects");
    // The expectation is the seed document's own count, so it cannot drift from the seed.
    let seed = serde_json::from_str::<conveyor_store::seed_programme::ProgrammeExport>(
        conveyor_store::seed_programme::PROGRAMME_EXPORT,
    )
    .expect("the programme seed document");
    let seeded_with_tranche = seed
        .projects
        .iter()
        .filter(|project| project.meta["tranche"].is_number())
        .count() as i64;
    assert_eq!(
        linked, seeded_with_tranche,
        "every seeded project whose meta names a tranche carries one"
    );
    assert_eq!(linked, 75, "all 75 seeded projects carry a tranche");

    let odd_tranche: Option<Uuid> =
        sqlx::query_scalar("SELECT tranche_id FROM project WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(odd)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the unmatched project");
    assert!(
        odd_tranche.is_none(),
        "a project whose meta names no tranche keeps a null tranche_id"
    );

    // The seeded tranches carry a name; the ART is not an anonymous number.
    let name: String = sqlx::query_scalar(
        "SELECT name FROM programme_tranche WHERE tenant_id = $1 AND number = 0",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the first tranche's name");
    assert_eq!(name, "Tranche 0");
}
