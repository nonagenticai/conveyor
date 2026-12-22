//! #1257 (U8, D78): the four `portfolios.*` actions and the scoped in-flight read.
//!
//! The store is proved in `conveyor-store`'s `portfolio` target; this proves the action surface:
//! the manifest's scope/effect, the `If-Match` refusal, the duplicate's `409`, and that the
//! in-flight read is one portfolio's programmes and solo projects.
//!
//! `cargo test -p conveyor-actions --test portfolio`.

use crate::support;

use conveyor_actions::{Authority, InvokeRequest, Precondition, invoke, registry};
use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

fn request(
    action: &str,
    input: Value,
    actor_id: Uuid,
    precondition: Option<Precondition>,
) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition,
        idempotency_key: None,
        approval_id: None,
        actor_id,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: Some("rid-portfolio".to_owned()),
        trace_id: Some("trace-portfolio".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_family_creates_reads_lists_and_updates_under_if_match() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let suffix = Uuid::now_v7().simple().to_string();
    let key = format!("alpha-{suffix}");
    let name = format!("Alpha {suffix}");

    let created = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "portfolios.create",
            json!({"key": key, "name": name}),
            seeded.user_id,
            None,
        ),
    )
    .await
    .expect("create the portfolio");
    assert_eq!(created.status, 201, "{}", created.body);
    let id = output(&created.body)["id"]
        .as_str()
        .expect("the portfolio id")
        .to_owned();
    assert_eq!(output(&created.body)["status"], "active");
    assert_eq!(output(&created.body)["version"], 1);

    let read = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request("portfolios.get", json!({"id": id}), seeded.user_id, None),
    )
    .await
    .expect("get the portfolio");
    assert_eq!(read.status, 200, "{}", read.body);
    assert_eq!(output(&read.body)["key"], key);

    let listed = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "portfolios.list",
            json!({"limit": 50}),
            seeded.user_id,
            None,
        ),
    )
    .await
    .expect("list portfolios");
    assert_eq!(listed.status, 200, "{}", listed.body);
    assert!(
        output(&listed.body)["items"]
            .as_array()
            .expect("items")
            .iter()
            .any(|row| row["id"] == id),
        "the created portfolio is listed: {}",
        listed.body
    );

    let updated = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "portfolios.update",
            json!({"id": id, "name": "Alpha renamed"}),
            seeded.user_id,
            Some(Precondition::Version(1)),
        ),
    )
    .await
    .expect("update the portfolio");
    assert_eq!(updated.status, 200, "{}", updated.body);
    assert_eq!(output(&updated.body)["name"], "Alpha renamed");
    assert_eq!(output(&updated.body)["version"], 2);

    let stale = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "portfolios.update",
            json!({"id": id, "name": "should not land"}),
            seeded.user_id,
            Some(Precondition::Version(1)),
        ),
    )
    .await
    .expect_err("a stale If-Match is a 412");
    assert_eq!(stale.status, 412, "{stale:?}");

    let duplicate = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "portfolios.create",
            json!({"key": key, "name": "Another name"}),
            seeded.user_id,
            None,
        ),
    )
    .await
    .expect_err("a duplicate key is a 409");
    assert_eq!(duplicate.status, 409, "{duplicate:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn in_flight_reads_one_portfolios_programmes_and_solo_projects() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    // `projects.create` builds its board from the catalogue's board_template; without the
    // seed it refuses with `409 board-template-missing`.
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let suffix = Uuid::now_v7().simple().to_string();

    let portfolio = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "portfolios.create",
            json!({"key": format!("p-{suffix}"), "name": format!("Portfolio {suffix}")}),
            seeded.user_id,
            None,
        ),
    )
    .await
    .expect("create the portfolio");
    assert_eq!(portfolio.status, 201, "{}", portfolio.body);
    let portfolio_id = output(&portfolio.body)["id"]
        .as_str()
        .expect("portfolio id")
        .to_owned();

    let programme = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "programmes.create",
            json!({
                "name": format!("Programme {suffix}"),
                "portfolio_id": portfolio_id,
            }),
            seeded.user_id,
            None,
        ),
    )
    .await
    .expect("create the programme");
    assert_eq!(programme.status, 201, "{}", programme.body);
    let programme_id = output(&programme.body)["id"]
        .as_str()
        .expect("programme id")
        .to_owned();

    let member = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "projects.create",
            json!({
                "title": format!("Member {suffix}"),
                "programme_id": programme_id,
            }),
            seeded.user_id,
            None,
        ),
    )
    .await
    .expect("create the member project");
    assert_eq!(member.status, 201, "{}", member.body);
    let member_id = output(&member.body)["id"]
        .as_str()
        .expect("member id")
        .to_owned();

    let solo = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "projects.create",
            json!({
                "title": format!("Solo {suffix}"),
                "portfolio_id": portfolio_id,
            }),
            seeded.user_id,
            None,
        ),
    )
    .await
    .expect("create the solo project");
    assert_eq!(solo.status, 201, "{}", solo.body);
    let solo_id = output(&solo.body)["id"]
        .as_str()
        .expect("solo id")
        .to_owned();

    let in_flight = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "portfolio.in_flight",
            json!({"portfolio_id": portfolio_id}),
            seeded.user_id,
            None,
        ),
    )
    .await
    .expect("read the portfolio in flight");
    assert_eq!(in_flight.status, 200, "{}", in_flight.body);
    let items = output(&in_flight.body)["items"]
        .as_array()
        .expect("in-flight projects");
    let programmes = output(&in_flight.body)["programmes"]
        .as_array()
        .expect("in-flight programmes");
    assert!(
        items.iter().any(|row| row["id"] == solo_id),
        "the solo project is in flight: {}",
        in_flight.body
    );
    assert!(
        !items.iter().any(|row| row["id"] == member_id),
        "a project under a programme is not a second entry"
    );
    assert!(
        programmes.iter().any(|row| row["id"] == programme_id),
        "the programme is in flight"
    );
    // SPEC_V2 §10.5.9: the owning read carries the derived `work.progress` document and each
    // project's observed activity window, so the delivery view reads the server's counts.
    let progress = &output(&in_flight.body)["progress"];
    assert!(
        progress["portfolio"].is_object(),
        "the portfolio progress entry is published: {}",
        in_flight.body
    );
    for level in ["programme", "tranche", "project", "card"] {
        assert!(
            progress[level].is_object(),
            "the {level} progress map is published: {}",
            in_flight.body
        );
    }
    assert!(
        progress["project"][solo_id.as_str()]["total"].is_number(),
        "the solo project carries its derived totals: {}",
        in_flight.body
    );
    assert!(
        progress["programme"][programme_id.as_str()]["state"].is_string(),
        "the programme carries its derived state: {}",
        in_flight.body
    );
    assert!(
        output(&in_flight.body)["project_activity"].is_array(),
        "the observed activity windows are published: {}",
        in_flight.body
    );

    let unknown = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "portfolio.in_flight",
            json!({"portfolio_id": Uuid::now_v7().to_string()}),
            seeded.user_id,
            None,
        ),
    )
    .await
    .expect_err("an unknown portfolio is a 404");
    assert_eq!(unknown.status, 404, "{unknown:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_portfolio_action_names_its_scope_and_effect() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    for (action, effect, scope) in [
        ("portfolios.create", "write", "portfolio:write"),
        ("portfolios.get", "read", "portfolio:read"),
        ("portfolios.list", "read", "portfolio:read"),
        ("portfolios.update", "write", "portfolio:write"),
    ] {
        let described = invoke(
            &pg.runtime,
            registry(),
            seeded.tenant,
            request(
                "actions.describe",
                json!({"name": action}),
                seeded.user_id,
                None,
            ),
        )
        .await
        .expect("describe the action");
        assert_eq!(described.status, 200, "{}", described.body);
        assert_eq!(
            output(&described.body)["effect"],
            effect,
            "{action} effect: {}",
            described.body
        );
        let scopes = output(&described.body)["scopes"]
            .as_array()
            .expect("scopes");
        assert!(
            scopes.iter().any(|value| value == scope),
            "{action} must name {scope}: {}",
            described.body
        );
    }
}

/// @verify=PBF-01.3 — AS-01 svc-01.3: an update without its precondition is refused with 409
/// and the stored row keeps version 3.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_update_without_if_match_is_refused_with_409() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let suffix = Uuid::now_v7().simple().to_string();

    let created = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "portfolios.create",
            json!({"key": format!("pre-{suffix}"), "name": format!("Precondition {suffix}")}),
            seeded.user_id,
            None,
        ),
    )
    .await
    .expect("create the portfolio");
    assert_eq!(created.status, 201, "{}", created.body);
    let id = output(&created.body)["id"]
        .as_str()
        .expect("the portfolio id")
        .to_owned();

    // Bring the row to version 3 through the guarded update path.
    for version in [1_i64, 2_i64] {
        let updated = invoke(
            &pg.runtime,
            registry(),
            seeded.tenant,
            request(
                "portfolios.update",
                json!({"id": id, "name": format!("Portfolio at version {}", version + 1)}),
                seeded.user_id,
                Some(Precondition::Version(version)),
            ),
        )
        .await
        .expect("a matching If-Match updates the portfolio");
        assert_eq!(updated.status, 200, "{}", updated.body);
        assert_eq!(output(&updated.body)["version"], version + 1);
    }

    let refused = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "portfolios.update",
            json!({"id": id, "name": "should not land"}),
            seeded.user_id,
            None,
        ),
    )
    .await
    .expect_err("an update without its precondition is refused with 409");
    assert_eq!(refused.status, 409, "{refused:?}");

    let read = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request("portfolios.get", json!({"id": id}), seeded.user_id, None),
    )
    .await
    .expect("read the portfolio");
    assert_eq!(read.status, 200, "{}", read.body);
    assert_eq!(
        output(&read.body)["version"],
        3,
        "the refused update left the stored row at version 3: {}",
        read.body
    );
    assert_eq!(
        output(&read.body)["name"],
        "Portfolio at version 3",
        "the refused update wrote no name: {}",
        read.body
    );
}
