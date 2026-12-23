//! M4 — Marketing capability: campaign programmes, content governance, and measurement.
//!
//! @verify=M4-CAMPAIGN A campaign is created as a programme with projects and tranche membership
//! @verify=M4-CAMPAIGN-GATE A campaign cannot start without an authorised tranche
//! @verify=M4-CONTENT Campaign content is governed (document behind a review gate)
//! @verify=M4-MEASURE Campaign performance is measured against the benefit profile
//!
//! `cargo test -p conveyor-actions --test m4`.
// @verify=MAIN-RED.5 the M-tier capability tests (m3/m4/m6/m7) prove their scenarios

use crate::support;

use serde_json::{Value, json};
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

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

/// M4-CAMPAIGN: A campaign is created as a programme with a project and tranche membership.
///
/// Proves a campaign rolls up to a programme, and its project is assigned to one of the
/// programme's streams and tranches (the matrix cell then names it).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m4_campaign_as_programme() {
    let (pg, running, _seeded) = fixture().await;

    // The seeded conveyor programme carries its streams and tranches.
    conveyor_store::seed_programme::seed_programme(&pg.owner, Some("dev-a"))
        .await
        .expect("seed the programme");

    let (status, list) = running
        .invoke("programmes.list", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "{list}");
    let programme = output(&list)["items"]
        .as_array()
        .expect("items")
        .iter()
        .find(|row| row["name"] == "conveyor buildout")
        .unwrap_or_else(|| panic!("the seeded programme is missing from {list}"));
    let programme_id = text(programme, "id");

    let (status, stream) = running
        .invoke(
            "programmes.stream_create",
            TOKEN,
            json!({"programme_id": programme_id, "code": "mkt", "title": "Marketing"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{stream}");
    let stream_id = text(output(&stream), "id");

    let (status, matrix) = running
        .invoke(
            "programmes.stream_matrix",
            TOKEN,
            json!({"programme_id": programme_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{matrix}");
    let tranche_id = text(&output(&matrix)["tranches"][0], "id");

    let (status, project) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({
                "title": format!("Campaign Project {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery",
                "programme_id": programme_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{project}");
    let project_id = text(output(&project), "id");

    let (status, assigned) = running
        .invoke(
            "programmes.project_assign",
            TOKEN,
            json!({
                "project_id": project_id,
                "stream_id": stream_id,
                "tranche_id": tranche_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{assigned}");

    // The project rolls up to the programme and sits in the assigned stream × tranche cell.
    let (status, view) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    assert_eq!(
        output(&view)["project"]["programme_id"],
        programme_id.as_str(),
        "the project rolls up to the campaign programme: {view}"
    );

    let (status, after) = running
        .invoke(
            "programmes.stream_matrix",
            TOKEN,
            json!({"programme_id": programme_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{after}");
    let cell = output(&after)["cells"]
        .as_array()
        .expect("cells")
        .iter()
        .find(|cell| {
            cell["stream_id"] == stream_id.as_str() && cell["tranche_id"] == tranche_id.as_str()
        })
        .unwrap_or_else(|| panic!("the stream x tranche cell is missing in {after}"));
    assert!(
        cell["projects"]
            .as_array()
            .expect("projects")
            .iter()
            .any(|row| row["id"] == project_id.as_str()),
        "the campaign project holds the tranche membership: {after}"
    );
}

/// M4-CAMPAIGN-GATE: A campaign cannot start without an authorised tranche.
///
/// Proves the programme gate: a project under a programme that declares no tranche is refused
/// when it tries to start, with its typed code.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m4_campaign_gate_refusal() {
    let (_pg, running, _seeded) = fixture().await;

    let (status, programme) = running
        .invoke(
            "programmes.create",
            TOKEN,
            json!({"name": format!("Marketing Campaign {}", Uuid::now_v7().simple())}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{programme}");
    let programme_id = text(output(&programme), "id");

    let (status, project) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({
                "title": format!("Campaign Unit {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery",
                "programme_id": programme_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{project}");
    let project_id = text(output(&project), "id");

    let (status, refused) = running
        .invoke(
            "projects.activate",
            TOKEN,
            json!({"id": project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "tranche_not_authorised",
        "the refusal carries its typed code: {refused}"
    );
}

/// M4-CONTENT: Campaign content is governed — an output sits behind its review gate.
///
/// Proves a document created on the campaign project cannot enter the public window without its
/// approved `documents.publish` gate.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m4_content_governance() {
    let (_pg, running, _seeded) = fixture().await;

    let (status, project) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({"title": "Campaign Content Project", "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{project}");
    let project_id = text(output(&project), "id");

    // "Campaign brief" — text/plain, base64.
    let (status, document) = running
        .invoke(
            "documents.create",
            TOKEN,
            json!({
                "title": "Campaign brief",
                "project_id": project_id,
                "content_type": "text/plain",
                "content_base64": "Q2FtcGFpZ24gYnJpZWY=",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{document}");
    let document_id = text(output(&document), "id");

    let (status, refused) = running
        .invoke(
            "documents.publish",
            TOKEN,
            json!({"id": document_id, "publish": true, "_version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "approval_required",
        "publishing without the approved gate is refused, typed: {refused}"
    );
}

/// M4-MEASURE: campaign performance is measured against the benefit profile.
///
/// Proves a benefit profile is created on the campaign programme, a reading is recorded against
/// it, and the reading is read back on the profile.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m4_performance_measurement() {
    let (pg, running, seeded) = fixture().await;

    conveyor_store::seed_programme::seed_programme(&pg.owner, Some("dev-a"))
        .await
        .expect("seed the programme");

    let (status, list) = running
        .invoke("programmes.list", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "{list}");
    let programme_id = text(
        output(&list)["items"]
            .as_array()
            .expect("items")
            .iter()
            .find(|row| row["name"] == "conveyor buildout")
            .unwrap_or_else(|| panic!("the seeded programme is missing from {list}")),
        "id",
    );

    // A benefit profile carries four mandatory measurement fields and an owning job (D-T1-9).
    let industry: Uuid = sqlx::query_scalar(
        "INSERT INTO industry (tenant_id, key, name) VALUES ($1, 'software', 'Software')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("industry");
    // The tenant's catalogue seed already carries the BCM job; create one only when absent.
    let owner: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM job_catalogue WHERE tenant_id = $1 AND job_key = 'bcm' LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .fetch_optional(&pg.super_pool)
    .await
    .expect("read the BCM job");
    let owner: Uuid = match owner {
        Some(id) => id,
        None => sqlx::query_scalar(
            "INSERT INTO job_catalogue (tenant_id, job_key, industry_id, title)
             VALUES ($1, 'bcm', $2, 'Benefit owner') RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(industry)
        .fetch_one(&pg.super_pool)
        .await
        .expect("create the BCM job"),
    };

    let (status, benefit) = running
        .invoke(
            "benefits.create",
            TOKEN,
            json!({
                "programme_id": programme_id,
                "reference": format!("MKT-MEASURE-{}", Uuid::now_v7().simple()),
                "description": "Campaign reach",
                "category": "marketing",
                "objectives": ["grow campaign reach"],
                "observable_outcome": "measured reach improves",
                "kpis": ["campaign reach"],
                "baseline": {"value": 5, "measured_at": "2026-12-01"},
                "target": {"value": 10},
                "measurement_method": "campaign analytics, weekly",
                "cost": {"realization": "the existing campaign loop"},
                "preconditions": ["the campaign analytics keep running"],
                "risks": ["the campaign tracking stops"],
                "owner_job_id": owner,
                "benefit_owner_job_id": owner,
                "capabilities": ["marketing"],
                "operational_area": "marketing",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{benefit}");
    let benefit_id = text(output(&benefit), "id");

    let (status, reading) = running
        .invoke(
            "benefits.measure",
            TOKEN,
            json!({
                "benefit_id": benefit_id,
                "kind": "interim",
                "target_value": 10.0,
                "actual_value": 12.0,
                "unit": "reach",
                "measured_at": "2026-12-14T00:00:00Z",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{reading}");
    assert_eq!(
        output(&reading)["benefit_id"],
        benefit_id.as_str(),
        "{reading}"
    );
    assert_eq!(output(&reading)["kind"], "interim", "{reading}");

    let (status, readings) = running
        .invoke(
            "benefits.measurement_list",
            TOKEN,
            json!({"benefit_id": benefit_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{readings}");
    let rows = output(&readings)["items"]
        .as_array()
        .or_else(|| output(&readings).as_array())
        .unwrap_or_else(|| panic!("readings shape: {readings}"));
    assert!(
        rows.iter()
            .any(|row| row["benefit_id"] == benefit_id.as_str() && row["kind"] == "interim"),
        "the reading is recorded against the profile: {readings}"
    );
}
