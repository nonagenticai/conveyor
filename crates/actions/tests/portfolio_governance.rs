//! #1595 P5 — the portfolio governance instruments through the action surface.
//!
//! `cargo test -p conveyor-actions --test portfolio_governance`.
//!
//! @verify=SAFE-P5.1 `funding_guardrail`: a value-stream budget is the guardrail; funding an epic so
//! that the stream's funded total would exceed it is a 422 naming the guardrail and writes
//! nothing; the remainder fits, and a stale `If-Match` is a 412.
//! @verify=SAFE-P5.2 `epic_transitions`: an epic moves funnel -> reviewing -> analyzing ->
//! portfolio_backlog (and on to implementing and done) one legal edge at a time; a skip and a
//! backward edge are 422 and write nothing; a stale `If-Match` is a 412.

#[path = "support/mod.rs"]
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

/// The action surface with an optional `If-Match` precondition. A success is asserted; a
/// refusal is returned for the test to inspect.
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

/// A tenant with a programme; its portfolio and default value stream come from the triggers.
async fn programme_fixture() -> (support::Pg, support::Seeded, Uuid) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, owner_user_id)
         VALUES ($1, 'SAFe portfolio governance programme', $2) RETURNING id",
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
    (pg, seeded, portfolio)
}

/// The portfolio's default value stream (the programme trigger creates it).
async fn default_value_stream(pg: &support::Pg, seeded: &support::Seeded, portfolio: Uuid) -> Uuid {
    let streams = call(
        pg,
        seeded,
        "value_streams.list",
        json!({"portfolio_id": portfolio}),
    )
    .await
    .expect("value_streams.list");
    uuid_of(&streams["items"][0]["id"])
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn funding_guardrail() {
    let (pg, seeded, portfolio) = programme_fixture().await;
    let stream_id = default_value_stream(&pg, &seeded, portfolio).await;

    // The strategic theme round-trips through its own family.
    let theme = call(
        &pg,
        &seeded,
        "strategic_themes.create",
        json!({
            "key": "THEME-1",
            "name": "Operational excellence",
            "description": "Invest in the platform's reliability",
            "portfolio_id": portfolio,
        }),
    )
    .await
    .expect("strategic_themes.create");
    assert_eq!(theme["status"], "active");
    let theme_id = uuid_of(&theme["id"]);
    let retired = call_with(
        &pg,
        &seeded,
        "strategic_themes.update",
        json!({"id": theme_id, "status": "retired"}),
        Some(Precondition::Version(version_of(&theme["version"]))),
    )
    .await
    .expect("strategic_themes.update");
    assert_eq!(retired["status"], "retired");
    assert_eq!(version_of(&retired["version"]), 2);

    // The budget is the guardrail: 1000 cents for this value stream.
    let budget = call(
        &pg,
        &seeded,
        "value_stream_budgets.create",
        json!({"value_stream_id": stream_id, "label": "FY27", "amount_cents": 1000}),
    )
    .await
    .expect("value_stream_budgets.create");
    assert_eq!(budget["amount_cents"], 1000);
    assert_eq!(budget["value_stream_id"], stream_id.to_string());

    // Epic A takes 600 of the 1000.
    let epic_a = call(
        &pg,
        &seeded,
        "epics.create",
        json!({"key": "EPIC-A", "name": "Epic A", "portfolio_id": portfolio}),
    )
    .await
    .expect("epics.create A");
    let a_id = uuid_of(&epic_a["id"]);
    let funded_a = call_with(
        &pg,
        &seeded,
        "epics.update",
        json!({
            "id": a_id,
            "value_stream_id": stream_id,
            "funding_state": "funded",
            "funded_cents": 600,
        }),
        Some(Precondition::Version(version_of(&epic_a["version"]))),
    )
    .await
    .expect("fund epic A");
    assert_eq!(funded_a["funding_state"], "funded");
    assert_eq!(funded_a["funded_cents"], 600);
    assert_eq!(funded_a["value_stream_id"], stream_id.to_string());
    assert_eq!(funded_a["horizon"], "now");

    // Epic B asking for 500 would take the stream to 1100: refused, and nothing is written.
    let epic_b = call(
        &pg,
        &seeded,
        "epics.create",
        json!({"key": "EPIC-B", "name": "Epic B", "portfolio_id": portfolio}),
    )
    .await
    .expect("epics.create B");
    let b_id = uuid_of(&epic_b["id"]);
    let over = call_with(
        &pg,
        &seeded,
        "epics.update",
        json!({
            "id": b_id,
            "value_stream_id": stream_id,
            "funding_state": "funded",
            "funded_cents": 500,
        }),
        Some(Precondition::Version(version_of(&epic_b["version"]))),
    )
    .await
    .expect_err("funding over the guardrail is refused");
    assert_eq!(over.status, 422, "{}", over.detail);
    assert!(
        over.errors.iter().any(|error| error.field == "guardrail"),
        "{:?}",
        over.errors
    );
    let untouched = call(&pg, &seeded, "epics.get", json!({"id": b_id}))
        .await
        .expect("epics.get B");
    assert_eq!(untouched["funding_state"], "unfunded");
    assert!(untouched["funded_cents"].is_null());
    assert_eq!(
        version_of(&untouched["version"]),
        version_of(&epic_b["version"]),
        "a refused funding writes nothing"
    );

    // The remainder fits.
    let funded_b = call_with(
        &pg,
        &seeded,
        "epics.update",
        json!({
            "id": b_id,
            "value_stream_id": stream_id,
            "funding_state": "funded",
            "funded_cents": 400,
        }),
        Some(Precondition::Version(version_of(&epic_b["version"]))),
    )
    .await
    .expect("the remainder fits");
    assert_eq!(funded_b["funded_cents"], 400);

    // Unfunding frees the guardrail.
    let unfunded_a = call_with(
        &pg,
        &seeded,
        "epics.update",
        json!({"id": a_id, "funding_state": "unfunded"}),
        Some(Precondition::Version(version_of(&funded_a["version"]))),
    )
    .await
    .expect("unfund epic A");
    assert_eq!(unfunded_a["funding_state"], "unfunded");
    assert!(unfunded_a["funded_cents"].is_null());

    // The budget list reads the one row; raising the guardrail is a normal update.
    let budgets = call(
        &pg,
        &seeded,
        "value_stream_budgets.list",
        json!({"value_stream_id": stream_id}),
    )
    .await
    .expect("value_stream_budgets.list");
    assert_eq!(budgets["items"].as_array().expect("items").len(), 1);
    let budget_id = uuid_of(&budget["id"]);
    let raised = call_with(
        &pg,
        &seeded,
        "value_stream_budgets.update",
        json!({"id": budget_id, "amount_cents": 2000}),
        Some(Precondition::Version(version_of(&budget["version"]))),
    )
    .await
    .expect("raise the guardrail");
    assert_eq!(raised["amount_cents"], 2000);

    // A stale If-Match on the funding path is a 412, not a funding.
    let stale = call_with(
        &pg,
        &seeded,
        "epics.update",
        json!({"id": a_id, "funded_cents": 100, "funding_state": "unfunded"}),
        Some(Precondition::Version(
            version_of(&unfunded_a["version"]) + 1,
        )),
    )
    .await
    .expect_err("a stale funding update is refused");
    assert_eq!(stale.status, 412, "{}", stale.detail);

    // A value stream with no budget cannot be funded (the guardrail is not optional).
    let bare_stream = call(
        &pg,
        &seeded,
        "value_streams.create",
        json!({"key": "bare", "name": "No budget stream", "portfolio_id": portfolio}),
    )
    .await
    .expect("value_streams.create");
    let bare_stream_id = uuid_of(&bare_stream["id"]);
    let no_budget = call_with(
        &pg,
        &seeded,
        "epics.update",
        json!({
            "id": a_id,
            "value_stream_id": bare_stream_id,
            "funding_state": "funded",
            "funded_cents": 100,
        }),
        Some(Precondition::Version(version_of(&unfunded_a["version"]))),
    )
    .await
    .expect_err("funding without a budget is refused");
    assert_eq!(no_budget.status, 422, "{}", no_budget.detail);
    assert!(
        no_budget
            .errors
            .iter()
            .any(|error| error.field == "value_stream_id"),
        "{:?}",
        no_budget.errors
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn epic_transitions() {
    let (pg, seeded, portfolio) = programme_fixture().await;
    let epic = call(
        &pg,
        &seeded,
        "epics.create",
        json!({"key": "EPIC-K", "name": "Kanban epic", "portfolio_id": portfolio}),
    )
    .await
    .expect("epics.create");
    assert_eq!(epic["state"], "funnel");
    let id = uuid_of(&epic["id"]);
    let mut version = version_of(&epic["version"]);

    // A skip from the funnel is refused and writes nothing.
    let skip = call_with(
        &pg,
        &seeded,
        "epics.transition",
        json!({"id": id, "state": "implementing"}),
        Some(Precondition::Version(version)),
    )
    .await
    .expect_err("a skipped state is refused");
    assert_eq!(skip.status, 422, "{}", skip.detail);
    assert!(
        skip.errors.iter().any(|error| error.field == "state"),
        "{:?}",
        skip.errors
    );
    let unchanged = call(&pg, &seeded, "epics.get", json!({"id": id}))
        .await
        .expect("epics.get");
    assert_eq!(unchanged["state"], "funnel");
    assert_eq!(version_of(&unchanged["version"]), version);

    // Each legal forward edge is accepted.
    for next in ["reviewing", "analyzing", "portfolio_backlog"] {
        let moved = call_with(
            &pg,
            &seeded,
            "epics.transition",
            json!({"id": id, "state": next}),
            Some(Precondition::Version(version)),
        )
        .await
        .unwrap_or_else(|error| panic!("{next}: {}", error.detail));
        assert_eq!(moved["state"], next);
        version = version_of(&moved["version"]);
    }

    // A backward edge and a stale If-Match are both refused.
    let backwards = call_with(
        &pg,
        &seeded,
        "epics.transition",
        json!({"id": id, "state": "funnel"}),
        Some(Precondition::Version(version)),
    )
    .await
    .expect_err("a backward edge is refused");
    assert_eq!(backwards.status, 422, "{}", backwards.detail);
    let stale = call_with(
        &pg,
        &seeded,
        "epics.transition",
        json!({"id": id, "state": "implementing"}),
        Some(Precondition::Version(version + 1)),
    )
    .await
    .expect_err("a stale If-Match is refused");
    assert_eq!(stale.status, 412, "{}", stale.detail);

    // The kanban completes one edge at a time.
    for next in ["implementing", "done"] {
        let moved = call_with(
            &pg,
            &seeded,
            "epics.transition",
            json!({"id": id, "state": next}),
            Some(Precondition::Version(version)),
        )
        .await
        .unwrap_or_else(|error| panic!("{next}: {}", error.detail));
        assert_eq!(moved["state"], next);
        version = version_of(&moved["version"]);
    }
    // `done` is terminal.
    let terminal = call_with(
        &pg,
        &seeded,
        "epics.transition",
        json!({"id": id, "state": "funnel"}),
        Some(Precondition::Version(version)),
    )
    .await
    .expect_err("done is terminal");
    assert_eq!(terminal.status, 422, "{}", terminal.detail);
}
