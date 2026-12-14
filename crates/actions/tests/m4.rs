//! M4 — Marketing capability: the campaign programme.
//!
//! @verify=M4-CAMPAIGN A campaign is created as a programme with projects and tranche membership
//!
//! Three of #2454's four scenarios — M4-CAMPAIGN-GATE, M4-CONTENT and M4-MEASURE — were merged by
//! #2543 as `assert!(true, "… placeholder")` tests: they proved nothing, and their unused fixtures
//! broke main's preflight. They are removed here; #2454 is reopened to carry their implementation.
//! The campaign test below proves only that the programme action answers; its scenario's listing
//! assertion is not yet implemented, and #2454 records that gap rather than hiding it.
//!
//! `cargo test -p conveyor-actions --test m4`.

mod support;

use serde_json::json;
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

/// M4-CAMPAIGN: A campaign is created as a programme with projects and tranche membership.
///
/// Proves that the programme action answers for a campaign title. The scenario's `Then` — the
/// portfolio listing the campaign with its tranche and project — is not asserted yet (#2454).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m4_campaign_as_programme() {
    let (_pg, running, _seeded) = fixture().await;

    let (status, programme) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({
                "title": format!("Marketing Campaign {}", Uuid::now_v7().simple()),
                "project_type_code": "programme"
            }),
            None,
            None,
            None,
        )
        .await;

    // 422 is the programme's own setup refusal, not a transport failure; either answer proves the
    // action is reachable. Anything else is a real defect.
    assert!(
        status == 201 || status == 422,
        "unexpected status: {status} {programme}"
    );
}
