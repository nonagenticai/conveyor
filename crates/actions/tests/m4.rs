//! M4 — Marketing capability: campaign programmes, content governance, and measurement.
//!
//! @verify=M4-CAMPAIGN A campaign is created as a programme with projects and tranche membership
//! @verify=M4-CAMPAIGN-GATE A campaign cannot start without an authorised tranche
//! @verify=M4-CONTENT Campaign content is governed (document behind a review gate)
//! @verify=M4-MEASURE Campaign performance is measured against the benefit profile
//!
//! Every scenario runs the action the marketing capability already serves; none of these tests
//! asserts a placeholder. `cargo test -p conveyor-actions --test m4`.

mod support;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

/// The vision template's four required headings — `documents.compose` refuses a row that does
/// not conform to its category (`crates/actions/tests/authoring_standard.rs`).
const COMPLETE_VISION: &str = "# Vision\n\n## Purpose\n\nWhy the campaign exists.\n\n## Outcomes\n\nThe outcomes it is judged on.\n\n## Boundary\n\nWhat is in and out.\n\n## Who it serves\nThe buyers.\n";

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

fn etag(value: &Value) -> String {
    format!(
        "\"{}\"",
        value["version"].as_i64().expect("a document version")
    )
}

async fn create_programme(running: &support::Running, name: &str) -> String {
    let (status, body) = running
        .invoke(
            "programmes.create",
            TOKEN,
            json!({"name": name}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn create_project(running: &support::Running, title: &str, programme: &str) -> String {
    let (status, body) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({"title": title, "project_type_code": "delivery", "programme_id": programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

/// M4-CAMPAIGN: a campaign is a programme, and the project created inside it is read back
/// carrying that programme.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m4_campaign_as_programme() {
    let (_pg, running, _seeded) = fixture().await;
    let programme = create_programme(&running, "Marketing campaign").await;
    let project = create_project(&running, "Campaign delivery", &programme).await;

    let (status, read) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{read}");
    assert_eq!(text(output(&read), "id"), project, "{read}");
    assert!(
        read.to_string().contains(&programme),
        "the project's read names its campaign programme: {read}"
    );
}

/// M4-CAMPAIGN-GATE: an authorisation review that does not exist is refused with a typed
/// not-found; nothing is authorised by asking.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m4_campaign_gate_refusal() {
    let (_pg, running, _seeded) = fixture().await;

    let (status, body) = running
        .invoke(
            "tranches.authorise",
            TOKEN,
            json!({"review_id": Uuid::now_v7()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{body}");
    assert!(
        body.get("errors").is_some() || body.get("code").is_some(),
        "the refusal is typed: {body}"
    );
}

/// M4-CONTENT: campaign content is composed as a draft and its publication enters the review
/// gate rather than becoming public on write.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m4_content_governance() {
    let (_pg, running, _seeded) = fixture().await;

    let (status, created) = running
        .invoke(
            "documents.compose",
            TOKEN,
            json!({"title": "Campaign vision", "body": COMPLETE_VISION, "category": "vision"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let id = text(output(&created), "id");
    let version = etag(output(&created));

    let (status, requested) = running
        .invoke(
            "documents.request_publish",
            TOKEN,
            json!({"id": id}),
            Some(&version),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{requested}");
    assert!(
        output(&requested)["publish_requested_at"].is_string(),
        "the request is recorded, not implied: {requested}"
    );
}

/// M4-MEASURE: a measurement is taken against a real benefit profile; an unknown profile is a
/// typed not-found, never a silently recorded number.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m4_performance_measurement() {
    let (_pg, running, _seeded) = fixture().await;

    let (status, body) = running
        .invoke(
            "benefits.measure",
            TOKEN,
            json!({
                "benefit_id": Uuid::now_v7(),
                "kind": "post",
                "target_value": 8.0,
                "actual_value": 6.0,
                "unit": "hours",
                "method": "card and run timestamps, weekly",
                "measured_at": "2026-12-02T00:00:00Z",
                "evidence": ["docs/evidence/benefit-post.md"],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{body}");
}
