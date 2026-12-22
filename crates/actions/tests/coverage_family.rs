//! WP-M6M2 — the `coverage.*` read family (`coverage.census`, `coverage.read`, `coverage.diff`).
//!
//! Source-complete integration tests; runtime execution is pending preflight
//! (`cargo test -p conveyor-actions --test integration coverage_family`).
//!
//! @verify=COVR.1 `coverage.census` reports the served action registry, the embedded table and
//!                 coverage-register snapshots and the tenant project/tranche rows, tenant-scoped
//!                 and with an explicit empty state where the tenant has no rows.
//! @verify=COVR.2 `coverage.read` reads one project's declared state beside the embedded coverage
//!                 record, architecture counts and latest tranche review, naming every unmeasured
//!                 source explicitly and refusing foreign/unknown projects.
//! @verify=COVR.3 `coverage.diff` compares declared tenant state with the embedded record by
//!                 tranche number, reports observed match/differ/unrecorded/missing counts without
//!                 inventing a figure, and keeps criteria evaluation explicitly unmeasured.

use crate::support;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const BOB: &str = "dev:bob";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

fn error_code(body: &Value) -> &str {
    body["errors"][0]["code"]
        .as_str()
        .or_else(|| body["type"].as_str())
        .unwrap_or_else(|| panic!("no error code in {body}"))
}

struct CoverageFixture {
    pg: support::Pg,
    running: support::Running,
    programme: Uuid,
    tranche: Uuid,
    m6_project: String,
    m7_project: String,
    t13_project: String,
    local_project: String,
    orphan_project: String,
}

async fn insert_project(
    pg: &support::Pg,
    tenant_id: Uuid,
    key: &str,
    status: &str,
    programme: Uuid,
    tranche: Option<Uuid>,
    meta: Value,
) -> String {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, status, programme_id, tranche_id, meta)
         VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING id",
    )
    .bind(tenant_id)
    .bind(key)
    .bind(format!("Project {key}"))
    .bind(status)
    .bind(programme)
    .bind(tranche)
    .bind(meta)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert project");
    id.to_string()
}

async fn fixture() -> CoverageFixture {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, owner_user_id)
         VALUES ($1, 'Coverage programme', $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert programme");
    let tranche: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche
             (tenant_id, programme_id, number, name, state, entry_criteria, exit_criteria)
         VALUES ($1, $2, 3, 'Tranche 3', 'in_review', $3, $4) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme)
    .bind(json!([{"name": "entry criterion"}]))
    .bind(json!([{"name": "exit criterion"}]))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert tranche");

    let m6_project = insert_project(
        &pg,
        seeded.tenant_id,
        "M6",
        "paused",
        programme,
        Some(tranche),
        json!({"measured_status": "unproven", "plan": "docs/plans/merqi/M6/growth.md"}),
    )
    .await;
    let m7_project = insert_project(
        &pg,
        seeded.tenant_id,
        "M7",
        "draft",
        programme,
        Some(tranche),
        json!({"measured_status": "unproven"}),
    )
    .await;
    let t13_project = insert_project(
        &pg,
        seeded.tenant_id,
        "T13",
        "closed",
        programme,
        Some(tranche),
        json!({"measured_status": "unproven"}),
    )
    .await;
    let local_project = insert_project(
        &pg,
        seeded.tenant_id,
        "LOCAL-1",
        "active",
        programme,
        Some(tranche),
        json!({}),
    )
    .await;
    let orphan_project = insert_project(
        &pg,
        seeded.tenant_id,
        "ORPHAN-1",
        "active",
        programme,
        None,
        json!({"measured_status": "active"}),
    )
    .await;

    let m6_id = Uuid::parse_str(&m6_project).expect("m6 id");
    sqlx::query(
        "INSERT INTO architecture_artifact
             (tenant_id, project_id, phase_code, plateau, artifact_kind, title, status)
         VALUES ($1, $2, 'b', 'hld', 'catalog', 'M6 capability map', 'approved')",
    )
    .bind(seeded.tenant_id)
    .bind(m6_id)
    .execute(&pg.super_pool)
    .await
    .expect("insert architecture artefact");
    sqlx::query(
        "INSERT INTO programme_tranche_review
             (tenant_id, tranche_id, decision, evidence, reviewed_by)
         VALUES ($1, $2, 'continue', $3, $4)",
    )
    .bind(seeded.tenant_id)
    .bind(tranche)
    .bind(json!({"baseline": "fixture"}))
    .bind(seeded.user_id)
    .execute(&pg.super_pool)
    .await
    .expect("insert tranche review");

    CoverageFixture {
        pg,
        running,
        programme,
        tranche,
        m6_project,
        m7_project,
        t13_project,
        local_project,
        orphan_project,
    }
}

/// @verify=COVR.1 the coverage census is read-time, tenant-scoped and explicit when empty.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn coverage_census_counts_catalogue_and_tenant_rows() {
    let fx = fixture().await;
    let (status, body) = fx
        .running
        .invoke("coverage.census", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "coverage.census: {body}");
    let out = output(&body);
    assert_eq!(out["mode"], "read_time", "{body}");
    let registry_total = i64::try_from(conveyor_actions::registry().len()).expect("registry len");
    assert_eq!(out["actions"]["total"], registry_total, "{body}");
    let families = out["actions"]["families"].as_array().expect("families");
    let family_sum: i64 = families
        .iter()
        .map(|row| row["count"].as_i64().expect("count"))
        .sum();
    assert_eq!(family_sum, registry_total, "{body}");
    let coverage_family = families
        .iter()
        .find(|row| row["family"] == "coverage")
        .unwrap_or_else(|| panic!("coverage family absent: {body}"));
    assert!(
        coverage_family["count"].as_i64().unwrap_or_default() >= 3,
        "{body}"
    );
    assert!(
        out["tables"]["total"].as_i64().unwrap_or_default() > 0,
        "table catalogue census: {body}"
    );
    assert_eq!(
        out["register"]["schema"], "merqi.coverage-register/1",
        "{body}"
    );
    assert!(
        out["register"]["row_count"].as_i64().unwrap_or_default() > 0,
        "{body}"
    );
    assert_eq!(out["tenant"]["empty"], false, "{body}");
    assert!(
        out["tenant"]["projects_total"].as_i64().unwrap_or_default() >= 5,
        "{body}"
    );
    let tranche_states = out["tenant"]["by_tranche_state"]
        .as_array()
        .expect("tranche states");
    assert!(
        tranche_states
            .iter()
            .any(|row| row["label"] == "in_review" && row["count"] == 1),
        "{body}"
    );

    let (status, scoped) = fx
        .running
        .invoke(
            "coverage.census",
            TOKEN,
            json!({"programme_id": fx.programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{scoped}");
    let tenant = &output(&scoped)["tenant"];
    assert_eq!(tenant["projects_total"], 5, "{scoped}");
    assert_eq!(tenant["projects_with_measured_status"], 4, "{scoped}");
    assert_eq!(tenant["projects_without_measured_status"], 1, "{scoped}");

    let (status, missing) = fx
        .running
        .invoke(
            "coverage.census",
            TOKEN,
            json!({"programme_id": Uuid::now_v7()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{missing}");
    let (status, closed) = fx
        .running
        .invoke(
            "coverage.census",
            TOKEN,
            json!({"invented": "metric"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{closed}");
    assert_eq!(error_code(&closed), "unknown_field", "{closed}");

    let spec = conveyor_actions::registry()
        .get("coverage.census")
        .expect("coverage.census is registered");
    assert_eq!(spec.effect, conveyor_actions::Effect::Read);
    assert_eq!(spec.input.json()["additionalProperties"], json!(false));

    // A foreign programme is not visible, and an empty tenant reports empty explicitly.
    support::seed(&fx.pg, "dev-b", "bob", "Bob").await;
    let (status, foreign) = fx
        .running
        .invoke(
            "coverage.census",
            BOB,
            json!({"programme_id": fx.programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{foreign}");
    let (status, empty) = fx
        .running
        .invoke("coverage.census", BOB, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "{empty}");
    assert_eq!(output(&empty)["empty"], true, "{empty}");
    assert_eq!(output(&empty)["tenant"]["empty"], true, "{empty}");
    assert_eq!(output(&empty)["tenant"]["projects_total"], 0, "{empty}");
    assert!(
        output(&empty)["notes"].as_array().is_some_and(|notes| notes
            .iter()
            .any(|note| note.as_str().is_some_and(|text| text.contains("empty")))),
        "{empty}"
    );
}

/// @verify=COVR.2 coverage.read projects declared state beside the record and evidence.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn coverage_read_reports_declared_and_recorded_state() {
    let fx = fixture().await;
    let (status, body) = fx
        .running
        .invoke(
            "coverage.read",
            TOKEN,
            json!({"project_id": fx.m6_project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "coverage.read: {body}");
    let out = output(&body);
    assert_eq!(out["declared"]["key"], "M6", "{body}");
    assert_eq!(out["declared"]["status"], "paused", "{body}");
    assert_eq!(out["declared"]["measured_status"], "unproven", "{body}");
    assert_eq!(out["declared"]["tranche_number"], 3, "{body}");
    assert_eq!(out["declared"]["tranche_state"], "in_review", "{body}");
    assert_eq!(out["record"]["found"], true, "{body}");
    assert_eq!(out["record"]["project_status"], "paused", "{body}");
    assert_eq!(out["record"]["status"], "unproven", "{body}");
    assert_eq!(out["architecture"]["total"], 1, "{body}");
    assert_eq!(out["architecture"]["approved"], 1, "{body}");
    assert_eq!(
        out["latest_tranche_review"]["decision"], "continue",
        "{body}"
    );
    assert!(
        out["latest_tranche_review"]["evidence_keys"]
            .as_array()
            .is_some_and(|keys| keys.iter().any(|key| key == "baseline")),
        "{body}"
    );
    assert_eq!(out["empty"], false, "{body}");
    for field in [
        "coverage_record_sha256",
        "coverage_register_sha256",
        "data_entities_sha256",
    ] {
        let hash = out["snapshots"][field]
            .as_str()
            .unwrap_or_else(|| panic!("{field} missing in {body}"));
        assert_eq!(hash.len(), 64, "{field} is a sha256: {body}");
    }

    // A project with no record entry names every unmeasured source instead of inventing one.
    let (status, local) = fx
        .running
        .invoke(
            "coverage.read",
            TOKEN,
            json!({"project_id": fx.local_project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{local}");
    let local_out = output(&local);
    assert_eq!(local_out["record"]["found"], false, "{local}");
    let unmeasured: Vec<&str> = local_out["unmeasured"]
        .as_array()
        .expect("unmeasured")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(
        unmeasured
            .iter()
            .any(|item| item.starts_with("coverage_record:")),
        "{local}"
    );
    assert!(
        unmeasured
            .iter()
            .any(|item| item.starts_with("declared.measured_status:")),
        "{local}"
    );
    assert!(
        unmeasured
            .iter()
            .any(|item| item.starts_with("architecture_artifacts:")),
        "{local}"
    );

    let (status, missing) = fx
        .running
        .invoke(
            "coverage.read",
            TOKEN,
            json!({"project_id": Uuid::now_v7()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{missing}");
    let (status, closed) = fx
        .running
        .invoke(
            "coverage.read",
            TOKEN,
            json!({"project_id": fx.m6_project, "invented": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{closed}");
    assert_eq!(error_code(&closed), "unknown_field", "{closed}");

    support::seed(&fx.pg, "dev-b", "bob", "Bob").await;
    let (status, foreign) = fx
        .running
        .invoke(
            "coverage.read",
            BOB,
            json!({"project_id": fx.m6_project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{foreign}");
}

/// @verify=COVR.3 coverage.diff compares declared vs recorded without inventing a figure.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn coverage_diff_compares_declared_and_recorded_state() {
    let fx = fixture().await;
    let (status, body) = fx
        .running
        .invoke(
            "coverage.diff",
            TOKEN,
            json!({"programme_id": fx.programme, "tranche_id": fx.tranche}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "coverage.diff: {body}");
    let out = output(&body);
    assert_eq!(out["mode"], "read_time", "{body}");
    assert_eq!(out["programme_name"], "Coverage programme", "{body}");
    let tranches = out["tranches"].as_array().expect("tranches");
    assert_eq!(tranches.len(), 1, "{body}");
    let tranche = &tranches[0];
    assert_eq!(tranche["number"], 3, "{body}");
    assert_eq!(tranche["declared_state"], "in_review", "{body}");
    assert_eq!(tranche["criteria_evaluation"], "unmeasured", "{body}");
    let unmeasured: Vec<&str> = tranche["unmeasured"]
        .as_array()
        .expect("unmeasured")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(
        unmeasured
            .iter()
            .any(|item| item.starts_with("entry_criteria_evaluation:")),
        "{body}"
    );
    assert!(
        unmeasured
            .iter()
            .any(|item| item.starts_with("exit_criteria_evaluation:")),
        "{body}"
    );
    assert_eq!(tranche["latest_review"]["decision"], "continue", "{body}");

    let projects = tranche["projects"].as_array().expect("projects");
    assert_eq!(projects.len(), 4, "{body}");
    let verdict = |key: &str| -> String {
        projects
            .iter()
            .find(|row| row["key"] == key)
            .unwrap_or_else(|| panic!("project {key} missing: {body}"))["verdict"]
            .as_str()
            .expect("verdict")
            .to_owned()
    };
    assert_eq!(verdict("M6"), "match", "{body}");
    assert_eq!(verdict("M7"), "match", "{body}");
    assert_eq!(verdict("T13"), "differs", "{body}");
    assert_eq!(verdict("LOCAL-1"), "unrecorded", "{body}");

    let recorded_only = tranche["recorded_only"].as_array().expect("recorded_only");
    assert!(
        recorded_only.iter().all(|row| {
            let key = row["key"].as_str().unwrap_or_default();
            key != "M6" && key != "M7" && key != "T13" && key != "LOCAL-1"
        }),
        "{body}"
    );
    assert!(recorded_only.iter().any(|row| row["key"] == "M8"), "{body}");
    assert_eq!(tranche["declared_count"], 4, "{body}");
    assert_eq!(tranche["matched_count"], 2, "{body}");
    assert_eq!(tranche["differed_count"], 1, "{body}");
    assert_eq!(tranche["unrecorded_count"], 1, "{body}");
    assert_eq!(
        tranche["missing_in_tenant_count"].as_i64().expect("count"),
        i64::try_from(recorded_only.len()).expect("recorded_only len"),
        "{body}"
    );
    // Counts are observed: they add up and no figure is invented.
    assert_eq!(
        tranche["matched_count"].as_i64().expect("matched")
            + tranche["differed_count"].as_i64().expect("differed")
            + tranche["unrecorded_count"].as_i64().expect("unrecorded"),
        tranche["declared_count"].as_i64().expect("declared"),
        "{body}"
    );
    assert_eq!(
        tranche["matched_count"].as_i64().expect("matched")
            + tranche["differed_count"].as_i64().expect("differed")
            + tranche["missing_in_tenant_count"]
                .as_i64()
                .expect("missing"),
        tranche["recorded_count"].as_i64().expect("recorded"),
        "{body}"
    );
    let orphans = out["projects_without_tranche"]
        .as_array()
        .expect("projects_without_tranche");
    assert_eq!(orphans, &vec![json!("ORPHAN-1")], "{body}");
    assert_eq!(out["empty"], false, "{body}");

    // All tranches of the programme without the filter.
    let (status, all) = fx
        .running
        .invoke(
            "coverage.diff",
            TOKEN,
            json!({"programme_id": fx.programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{all}");
    assert_eq!(
        output(&all)["tranches"].as_array().expect("tranches").len(),
        1,
        "{all}"
    );
    assert_eq!(output(&all)["declared_count"], 4, "{all}");

    // An empty programme is explicit, not a zero invented by the action.
    let empty_programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name)
         SELECT tenant_id, 'Empty coverage programme' FROM tenant WHERE slug = 'dev-a'
         RETURNING id",
    )
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("insert empty programme");
    let (status, empty) = fx
        .running
        .invoke(
            "coverage.diff",
            TOKEN,
            json!({"programme_id": empty_programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{empty}");
    assert_eq!(output(&empty)["empty"], true, "{empty}");
    assert!(
        output(&empty)["tranches"]
            .as_array()
            .is_some_and(|rows| rows.is_empty()),
        "{empty}"
    );
    assert!(
        output(&empty)["unmeasured"]
            .as_array()
            .is_some_and(|items| items.iter().any(|item| item
                .as_str()
                .is_some_and(|text| text.starts_with("tranches:")))),
        "{empty}"
    );

    let (status, missing_programme) = fx
        .running
        .invoke(
            "coverage.diff",
            TOKEN,
            json!({"programme_id": Uuid::now_v7()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{missing_programme}");
    let (status, missing_tranche) = fx
        .running
        .invoke(
            "coverage.diff",
            TOKEN,
            json!({"programme_id": fx.programme, "tranche_id": Uuid::now_v7()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{missing_tranche}");
    let (status, closed) = fx
        .running
        .invoke(
            "coverage.diff",
            TOKEN,
            json!({"programme_id": fx.programme, "score": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{closed}");
    assert_eq!(error_code(&closed), "unknown_field", "{closed}");

    support::seed(&fx.pg, "dev-b", "bob", "Bob").await;
    let (status, foreign) = fx
        .running
        .invoke(
            "coverage.diff",
            BOB,
            json!({"programme_id": fx.programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{foreign}");
    let _ = (fx.m7_project, fx.t13_project, fx.orphan_project);
}
