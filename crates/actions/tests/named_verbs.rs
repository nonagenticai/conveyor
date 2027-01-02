//! #2318 — the §10.4 named verbs: `jobs.create|update|release|retire` over the job catalogue's
//! store and `programme_config.get|set` over `programme.shared_config`.
//!
//! The owner decision on #1416 (2026-12-03) fixed the shape: build the four `jobs.*` actions
//! over `job_catalogue` and add the two `programme_config.*` actions over the programme's shared
//! configuration; the spec stays as written. These scenarios prove each action is served, does
//! the real job through the existing store path, and refuses with the family's typed errors —
//! including the tenant boundary.
//!
//! `cargo test -p conveyor-actions --test named_verbs`.

use crate::support;

use conveyor_domain::organisation::release_hash;
use conveyor_store::begin_scoped;
use conveyor_store::organisation::{NewIndustry, industry_create_tx};
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const REVIEWER: &str = "dev:reviewer";
const OTHER: &str = "dev:bob";

struct Fixture {
    pg: support::Pg,
    running: support::Running,
    seeded: support::Seeded,
    industry: Uuid,
    department: Uuid,
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

/// A tenant with an industry and its one department, a second tenant, and a running app.
async fn fixture() -> Fixture {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::seed(&pg, "dev-b", "bob", "Bob").await;
    let running = support::Running::start(&pg).await;
    let (industry, department) = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let industry = industry_create_tx(
            &mut tx,
            seeded.tenant,
            &NewIndustry {
                key: "software".to_owned(),
                name: "Software".to_owned(),
                meta: json!({}),
            },
        )
        .await
        .expect("industry");
        let department = conveyor_store::actions::department_create(
            &mut tx,
            seeded.tenant,
            &conveyor_store::actions::NewDepartment {
                name: "delivery",
                parent_id: None,
                industry_id: Some(industry.id),
                ordinal: Some(1),
                is_primary: true,
            },
        )
        .await
        .expect("department");
        tx.commit().await.expect("commit");
        (industry.id, department.id)
    };
    Fixture {
        pg,
        running,
        seeded,
        industry,
        department,
    }
}

/// Create one draft position through `jobs.create`; return its id and version.
async fn create_job(fixture: &Fixture, key: &str) -> (String, i64) {
    let (status, body) = fixture
        .running
        .invoke(
            "jobs.create",
            TOKEN,
            json!({
                "job_key": key,
                "industry_id": fixture.industry,
                "family": "engineering",
                "title": format!("{key} position"),
                "departments": [{
                    "department_id": fixture.department,
                    "ordinal": 1,
                    "is_primary": true
                }],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], "draft", "{body}");
    let id = output(&body)["id"].as_str().expect("id").to_owned();
    let version = output(&body)["version"].as_i64().expect("version");
    (id, version)
}

/// Ask for activation through `jobs.update` and approve the gate as the distinct reviewer;
/// return the active version.
async fn activate(fixture: &Fixture, job_id: &str, version: i64) -> i64 {
    let (status, body) = fixture
        .running
        .invoke(
            "jobs.update",
            TOKEN,
            json!({"id": job_id, "version": version, "status": "active"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output(&body)["status"],
        "draft",
        "activation waits for another principal: {body}"
    );

    let (status, gates) = fixture
        .running
        .invoke(
            "approvals.list",
            TOKEN,
            json!({"status": "pending", "limit": 50}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{gates}");
    let gate = gates["output"]["items"]
        .as_array()
        .expect("items")
        .iter()
        .find(|item| item["kind"] == "job_activation")
        .cloned()
        .expect("an activation gate");

    let (status, decided) = fixture
        .running
        .invoke(
            "approvals.decide",
            REVIEWER,
            json!({"approval_id": gate["id"], "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{decided}");

    let (status, read) = fixture
        .running
        .invoke(
            "job_catalogue.get",
            TOKEN,
            json!({"id": job_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{read}");
    assert_eq!(output(&read)["status"], "active", "{read}");
    output(&read)["version"].as_i64().expect("version")
}

/// @verify=named-verbs.1
#[tokio::test(flavor = "multi_thread")]
async fn jobs_create_creates_the_catalogue_position() {
    let fixture = fixture().await;
    let (job_id, version) = create_job(&fixture, "backend_engineer").await;
    assert!(version >= 1, "a created position carries a version");

    // The placement landed in order under the new name; the catalogue read sees it.
    let (status, read) = fixture
        .running
        .invoke(
            "job_catalogue.get",
            TOKEN,
            json!({"id": job_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{read}");
    let out = output(&read);
    assert_eq!(out["key"], "backend_engineer", "{read}");
    assert_eq!(out["status"], "draft", "{read}");
    assert_eq!(
        out["departments"][0]["department_id"],
        fixture.department.to_string(),
        "{read}"
    );
    assert_eq!(out["departments"][0]["ordinal"], json!(1), "{read}");
    assert_eq!(out["departments"][0]["is_primary"], json!(true), "{read}");

    // A duplicate key is the store's 409, never a second row.
    let (status, duplicate) = fixture
        .running
        .invoke(
            "jobs.create",
            TOKEN,
            json!({
                "job_key": "backend_engineer",
                "industry_id": fixture.industry,
                "title": "Duplicate",
                "departments": [{
                    "department_id": fixture.department,
                    "ordinal": 1,
                    "is_primary": true
                }],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{duplicate}");

    // The schema refuses an empty body at the edge.
    let (status, empty) = fixture
        .running
        .invoke("jobs.create", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 422, "{empty}");
}

/// @verify=T0MODEL.1 — a job exists once: the first create stores a draft in its department, the
/// second is refused and leaves that one job as it was.
#[tokio::test(flavor = "multi_thread")]
async fn a_job_is_created_once_as_a_draft() {
    let fixture = fixture().await;
    let (job_id, _version) = create_job(&fixture, "backend_engineer").await;

    // The same job again, under another title, so an overwrite would show as well as a second row.
    let (status, refused) = fixture
        .running
        .invoke(
            "jobs.create",
            TOKEN,
            json!({
                "job_key": "backend_engineer",
                "industry_id": fixture.industry,
                "family": "engineering",
                "title": "The second create",
                "departments": [{
                    "department_id": fixture.department,
                    "ordinal": 1,
                    "is_primary": true
                }],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");

    let stored: Vec<(Uuid, String, String, Uuid)> = sqlx::query_as(
        "SELECT j.id, j.title, j.status, d.department_id
           FROM job_catalogue j
           JOIN job_department d ON d.tenant_id = j.tenant_id AND d.job_id = j.id
          WHERE j.tenant_id = $1 AND j.job_key = 'backend_engineer'",
    )
    .bind(fixture.seeded.tenant_id)
    .fetch_all(&fixture.pg.super_pool)
    .await
    .expect("read the stored jobs");
    assert_eq!(
        stored,
        vec![(
            Uuid::parse_str(&job_id).expect("the job id"),
            "backend_engineer position".to_owned(),
            "draft".to_owned(),
            fixture.department,
        )],
        "one draft job in its department, untouched by the refused create"
    );
}

/// @verify=named-verbs.2
#[tokio::test(flavor = "multi_thread")]
async fn jobs_update_edits_under_the_version_and_requests_activation() {
    let fixture = fixture().await;
    let (job_id, version) = create_job(&fixture, "updated_job").await;

    let (status, body) = fixture
        .running
        .invoke(
            "jobs.update",
            TOKEN,
            json!({"id": job_id, "version": version, "title": "Renamed position"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["title"], "Renamed position", "{body}");
    let after = output(&body)["version"].as_i64().expect("version");
    assert_eq!(after, version + 1, "the write advances the version: {body}");

    // A stale version writes nothing (412 precondition-failed).
    let (status, stale) = fixture
        .running
        .invoke(
            "jobs.update",
            TOKEN,
            json!({"id": job_id, "version": version, "title": "Stale"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 412, "{stale}");

    // Activation is the gate, never a direct flip.
    let (status, activation) = fixture
        .running
        .invoke(
            "jobs.update",
            TOKEN,
            json!({"id": job_id, "version": after, "status": "active"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{activation}");
    assert_eq!(output(&activation)["status"], "draft", "{activation}");
    let (status, gates) = fixture
        .running
        .invoke(
            "approvals.list",
            TOKEN,
            json!({"status": "pending", "limit": 50}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{gates}");
    assert!(
        gates["output"]["items"]
            .as_array()
            .expect("items")
            .iter()
            .any(|item| item["kind"] == "job_activation"),
        "the activation gate is the only path to active: {gates}"
    );
}

/// @verify=named-verbs.3
#[tokio::test(flavor = "multi_thread")]
async fn jobs_retire_retires_the_position() {
    let fixture = fixture().await;
    let (job_id, version) = create_job(&fixture, "retired_job").await;
    let active = activate(&fixture, &job_id, version).await;

    // Another tenant's id matches no row: the update writes nothing and is the same 412 a
    // stale version gets, never a cross-tenant write (the store's tenant-scoped UPDATE).
    let (status, foreign) = fixture
        .running
        .invoke(
            "jobs.retire",
            OTHER,
            json!({"id": job_id, "version": active}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 412, "{foreign}");

    // A stale version writes nothing.
    let (status, stale) = fixture
        .running
        .invoke(
            "jobs.retire",
            TOKEN,
            json!({"id": job_id, "version": active - 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 412, "{stale}");

    let (status, body) = fixture
        .running
        .invoke(
            "jobs.retire",
            TOKEN,
            json!({"id": job_id, "version": active}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], "retired", "{body}");
}

/// @verify=named-verbs.4
#[tokio::test(flavor = "multi_thread")]
async fn jobs_release_publishes_an_immutable_release() {
    let fixture = fixture().await;
    let (job_id, version) = create_job(&fixture, "released_job").await;

    // A draft never compiles into a pinned release.
    let (status, refused) = fixture
        .running
        .invoke(
            "jobs.release",
            TOKEN,
            json!({"job_id": job_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"].as_str().unwrap_or_default(),
        "job_not_live",
        "an uncurated draft never compiles into a pinned release: {refused}"
    );

    // An unknown job is a 404, not an internal error.
    let (status, missing) = fixture
        .running
        .invoke(
            "jobs.release",
            TOKEN,
            json!({"job_id": Uuid::now_v7()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{missing}");

    activate(&fixture, &job_id, version).await;
    let (status, published) = fixture
        .running
        .invoke(
            "jobs.release",
            TOKEN,
            json!({"job_id": job_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{published}");
    let out = output(&published);
    assert_eq!(out["job_id"], job_id.as_str(), "{published}");
    assert_eq!(out["status"], "published", "{published}");
    assert!(
        out["release_hash"]
            .as_str()
            .is_some_and(|hash| !hash.is_empty()),
        "{published}"
    );
    assert!(out["release_snapshot"].is_object(), "{published}");
}

/// Publish the job through `jobs.release`.
async fn release(fixture: &Fixture, job_id: &str) -> (u16, Value) {
    fixture
        .running
        .invoke(
            "jobs.release",
            TOKEN,
            json!({"job_id": job_id}),
            None,
            None,
            None,
        )
        .await
}

/// The job's published versions, newest first, as `job_releases.list` returns them.
async fn releases(fixture: &Fixture, job_id: &str) -> Vec<Value> {
    let (status, listed) = fixture
        .running
        .invoke(
            "job_releases.list",
            TOKEN,
            json!({"job_id": job_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{listed}");
    output(&listed).as_array().expect("releases").clone()
}

/// @verify=T0MODEL.2 — a draft is not published; an active job is, as a version whose code is the
/// hash of its content and which a later change of the job does not touch.
#[tokio::test(flavor = "multi_thread")]
async fn only_an_active_job_is_published_as_a_fixed_version() {
    let fixture = fixture().await;
    let (job_id, version) = create_job(&fixture, "released_job").await;

    let (status, refused) = release(&fixture, &job_id).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "job_not_live", "{refused}");
    assert!(
        releases(&fixture, &job_id).await.is_empty(),
        "the refused publish stored no version"
    );

    let version = activate(&fixture, &job_id, version).await;
    let (status, published) = release(&fixture, &job_id).await;
    assert_eq!(status, 200, "{published}");
    let first = output(&published).clone();
    assert_eq!(first["status"], "published", "{published}");
    assert_eq!(
        first["release_snapshot"]["title"], "released_job position",
        "{published}"
    );
    assert_eq!(
        first["release_hash"],
        release_hash(&first["release_snapshot"]),
        "the code is the hash of the published content: {published}"
    );

    // The job moves on; the published version does not.
    let (status, renamed) = fixture
        .running
        .invoke(
            "jobs.update",
            TOKEN,
            json!({"id": job_id, "version": version, "title": "Renamed position"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{renamed}");
    assert_eq!(releases(&fixture, &job_id).await, vec![first.clone()]);

    // Publishing the changed job adds a version with another code beside the first.
    let (status, republished) = release(&fixture, &job_id).await;
    assert_eq!(status, 200, "{republished}");
    let second = output(&republished).clone();
    assert_ne!(second["release_hash"], first["release_hash"]);
    let all = releases(&fixture, &job_id).await;
    assert_eq!(all.len(), 2, "{all:?}");
    assert!(all.contains(&first), "the first version changed: {all:?}");
    assert!(all.contains(&second), "{all:?}");
}

/// Create one programme through `programmes.create`; return its id.
async fn create_programme(fixture: &Fixture, name: &str) -> String {
    let (status, created) = fixture
        .running
        .invoke(
            "programmes.create",
            TOKEN,
            json!({"name": name}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    output(&created)["id"].as_str().expect("id").to_owned()
}

/// @verify=named-verbs.5
#[tokio::test(flavor = "multi_thread")]
async fn programme_config_get_reads_the_shared_config() {
    let fixture = fixture().await;
    let programme = create_programme(&fixture, "Config programme").await;
    let config = json!({"values": {"pi_length_weeks": 8}, "locked": ["pi_length_weeks"]});

    let (status, written) = fixture
        .running
        .invoke(
            "programme_config.set",
            TOKEN,
            json!({"id": programme, "shared_config": config}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{written}");

    let (status, read) = fixture
        .running
        .invoke(
            "programme_config.get",
            TOKEN,
            json!({"id": programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{read}");
    let out = output(&read);
    assert_eq!(out["programme_id"], programme.as_str(), "{read}");
    assert_eq!(out["shared_config"], config, "{read}");
    assert_eq!(out["version"], 2, "{read}");

    // Another tenant's programme is invisible: 404, never a cross-tenant read.
    let (status, foreign) = fixture
        .running
        .invoke(
            "programme_config.get",
            OTHER,
            json!({"id": programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{foreign}");
}

/// @verify=named-verbs.6
#[tokio::test(flavor = "multi_thread")]
async fn programme_config_set_writes_under_the_precondition() {
    let fixture = fixture().await;
    let programme = create_programme(&fixture, "Precondition programme").await;
    let config = json!({"values": {"wip_limit": 5}, "locked": []});

    let (status, body) = fixture
        .running
        .invoke(
            "programme_config.set",
            TOKEN,
            json!({"id": programme, "shared_config": config}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["shared_config"], config, "{body}");
    assert_eq!(
        output(&body)["version"],
        2,
        "the write advances the version exactly once: {body}"
    );

    // A stale If-Match writes nothing (412, with the current representation).
    let (status, stale) = fixture
        .running
        .invoke(
            "programme_config.set",
            TOKEN,
            json!({"id": programme, "shared_config": config}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 412, "{stale}");

    // A document the column cannot hold is a 422 at the edge, never a 500.
    for malformed in [
        json!([1, 2, 3]),
        json!({"values": 3}),
        json!({"locked": "pi_length_weeks"}),
    ] {
        let (status, refused) = fixture
            .running
            .invoke(
                "programme_config.set",
                TOKEN,
                json!({"id": programme, "shared_config": malformed}),
                Some("\"2\""),
                None,
                None,
            )
            .await;
        assert_eq!(status, 422, "{malformed} was not refused: {refused}");
        assert!(
            refused.to_string().contains("shared_config_invalid"),
            "{malformed} did not name shared_config_invalid: {refused}"
        );
    }

    // Another tenant cannot write it: 404.
    let (status, foreign) = fixture
        .running
        .invoke(
            "programme_config.set",
            OTHER,
            json!({"id": programme, "shared_config": config}),
            Some("\"2\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{foreign}");

    // The write path is the family's: `programmes.get` reads the same column.
    let (status, read) = fixture
        .running
        .invoke(
            "programmes.get",
            TOKEN,
            json!({"id": programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{read}");
    assert_eq!(output(&read)["shared_config"], config, "{read}");
}

/// @verify=named-verbs.7
#[tokio::test]
async fn the_six_named_verbs_are_registered() {
    let registry = conveyor_actions::registry::registry();
    for name in [
        "jobs.create",
        "jobs.update",
        "jobs.release",
        "jobs.retire",
        "programme_config.get",
        "programme_config.set",
    ] {
        assert!(registry.get(name).is_some(), "missing action {name}");
    }
    // The run-queue family is untouched: the new names extend `jobs.*`, they do not replace it.
    assert!(registry.get("jobs.list").is_some());
}
