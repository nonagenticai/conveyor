//! Data quality rules, read-time measures and data incidents — conveyor#2782 (C2 H1-D2).
//!
//! Data-GOV.3 scenario — a seeded quality rule is measured read time from the target rows
//! (no stored metric table; D37), the threshold is versioned, and a breach names the recorded
//! data incident.
//! Data-GOV.4 scenario — a systemic breach's incident closes linking a kata (the improvement
//! path) and the unit's catalogue/migration table set adds no metric table.

use crate::support;

use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

/// The catalogue embedded by the data reads; its 0203 entities are this unit's tables only.
const EMBEDDED_CATALOGUE: &str =
    include_str!("../../../docs/design/architecture/data-entities.json");

/// This unit's migration; its CREATE TABLE set is the tables this unit adds.
const MIGRATION: &str = include_str!("../../../migrations/0211_data_quality.sql");

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

/// The unit adds no stored metric/measure table (D37): the migration and the catalogue agree
/// on exactly the rule, threshold and incident tables, and no measure column is stored on the
/// rule row.
fn assert_no_stored_metric_table() {
    let mut migration_tables: Vec<String> = MIGRATION
        .lines()
        .filter_map(|line| {
            line.trim()
                .strip_prefix("CREATE TABLE ")
                .map(|rest| rest.trim().trim_end_matches('(').trim().to_owned())
        })
        .collect();
    migration_tables.sort();
    assert_eq!(
        migration_tables,
        vec![
            "data_incident".to_owned(),
            "data_quality_rule".to_owned(),
            "data_quality_threshold".to_owned(),
        ],
        "migration 0203 creates exactly the rule, threshold and incident tables"
    );
    for table in &migration_tables {
        assert!(
            !table.contains("metric") && !table.contains("measure"),
            "migration 0203 must not add a stored metric table: {table}"
        );
    }

    let catalogue: Value =
        serde_json::from_str(EMBEDDED_CATALOGUE).expect("embedded catalogue is valid JSON");
    let entities = catalogue["entities"].as_array().expect("entities array");
    let mut unit: Vec<String> = entities
        .iter()
        .filter(|entry| entry["created_in"] == "0211_data_quality.sql")
        .filter_map(|entry| entry["table"].as_str().map(str::to_owned))
        .collect();
    unit.sort();
    assert_eq!(
        unit, migration_tables,
        "the catalogue's 0203 table set equals the migration's table set"
    );
    for entry in entities
        .iter()
        .filter(|entry| entry["created_in"] == "0211_data_quality.sql")
    {
        let table = entry["table"].as_str().unwrap_or_default();
        assert!(
            !table.contains("metric") && !table.contains("measure"),
            "catalogue 0203 must not add a metric-like table: {table}"
        );
        if table == "data_quality_rule" {
            let columns: Vec<&str> = entry["columns"]
                .as_array()
                .expect("columns array")
                .iter()
                .filter_map(|column| column["name"].as_str())
                .collect();
            for forbidden in [
                "value",
                "measure",
                "measure_value",
                "measured_value",
                "score",
            ] {
                assert!(
                    !columns.contains(&forbidden),
                    "data_quality_rule must not store a computed measure column: {forbidden}"
                );
            }
        }
    }
}

async fn seed_project(pg: &support::Pg, seeded: &support::Seeded, repo_url: Option<&str>) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped project fixture tx");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, repo_url)
         VALUES ($1, $2, 'Quality project', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("dq_proj_{}", Uuid::now_v7().simple()))
    .bind(repo_url)
    .fetch_one(&mut *tx)
    .await
    .expect("insert project");
    tx.commit().await.expect("commit project fixture");
    id
}

async fn seed_project_register_item(
    pg: &support::Pg,
    seeded: &support::Seeded,
    project_id: Uuid,
) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped register item fixture tx");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO project_register_item (tenant_id, project_id, kind, title, status)
         VALUES ($1, $2, 'issue', 'Data quality defect tracker', 'open') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert project register item");
    tx.commit().await.expect("commit register item fixture");
    id
}

/// A minimal valid improvement kata row (requires the job binding/release chain it pins).
pub(crate) async fn seed_kata(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped kata fixture tx");
    let marker = Uuid::now_v7().simple().to_string();
    let industry: Uuid = sqlx::query_scalar(
        "INSERT INTO industry (tenant_id, key, name)
         VALUES ($1, $2, 'Data quality industry') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("dq_ind_{marker}"))
    .fetch_one(&mut *tx)
    .await
    .expect("insert industry");
    let process: Uuid = sqlx::query_scalar(
        "INSERT INTO process (tenant_id, key, title)
         VALUES ($1, $2, 'Data quality process') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("dq_proc_{marker}"))
    .fetch_one(&mut *tx)
    .await
    .expect("insert process");
    let job: Uuid = sqlx::query_scalar(
        "INSERT INTO job_catalogue
             (tenant_id, job_key, industry_id, family, title, status, definition)
         VALUES ($1, $2, $3, 'delivery', 'Data quality job', 'active', '{}'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("dq_job_{marker}"))
    .bind(industry)
    .fetch_one(&mut *tx)
    .await
    .expect("insert job catalogue");
    let release_hash = "b".repeat(64);
    let release: Uuid = sqlx::query_scalar(
        "INSERT INTO job_release (tenant_id, job_id, release_hash, release_snapshot)
         VALUES ($1, $2, $3, '{}'::jsonb) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(job)
    .bind(&release_hash)
    .fetch_one(&mut *tx)
    .await
    .expect("insert job release");
    let binding: Uuid = sqlx::query_scalar(
        "INSERT INTO job_binding
             (tenant_id, job_id, release_id, release_hash, release_snapshot, process_id,
              executor_kind, status)
         VALUES ($1, $2, $3, $4, '{}'::jsonb, $5, 'procedure', 'active')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(job)
    .bind(release)
    .bind(&release_hash)
    .bind(process)
    .fetch_one(&mut *tx)
    .await
    .expect("insert job binding");
    let kata: Uuid = sqlx::query_scalar(
        "INSERT INTO kata
             (tenant_id, job_binding_id, release_hash, signature, title, target_surface,
              target_ref, status, created_by, threshold)
         VALUES ($1, $2, $3, $4, 'Data quality systemic breach improvement', 'job_config',
                 'data_quality_rule:project_row_count_min', 'open', $5, 0.1)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(binding)
    .bind(&release_hash)
    .bind(format!("dq-systemic-{marker}"))
    .bind(seeded.user_id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert kata");
    tx.commit().await.expect("commit kata fixture");
    kata
}

/// Data-GOV.3 scenario
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn data_gov_3_rule_measured_read_time_and_breach_names_recorded_incident() {
    assert_no_stored_metric_table();
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let _project = seed_project(&pg, &seeded, None).await;
    let running = support::Running::start(&pg).await;

    // Seed the rule and its first threshold version.
    let (status, body) = running
        .invoke(
            "data.quality_rule_set",
            "dev:alice",
            json!({
                "key": "project_repo_url_not_null",
                "kind": "not_null",
                "target_table": "project",
                "target_column": "repo_url",
                "owner": "conveyor-operations-data-owner",
                "description": "every project carries a repository url",
                "threshold": {
                    "comparison": "lte",
                    "value": 0.0,
                    "note": "no null repository url tolerated"
                }
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "data.quality_rule_set: {body}");
    let rule = output(&body);
    assert_eq!(rule["key"], "project_repo_url_not_null", "{rule}");
    assert_eq!(rule["threshold_version"], 1, "{rule}");
    assert_eq!(rule["comparison"], "lte", "{rule}");
    let rule_id = rule["id"].as_str().expect("rule id").to_owned();

    // The list read carries the rule for the governance screen.
    let (status, body) = running
        .invoke(
            "data.quality_rule_list",
            "dev:alice",
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "data.quality_rule_list: {body}");
    let rules = output(&body)["rules"].as_array().expect("rules array");
    assert!(
        rules
            .iter()
            .any(|row| row["id"] == rule_id && row["threshold_version"] == 1),
        "listed rule: {rules:?}"
    );

    // Measure read time: one project with a null repo_url, so the not_null count is 1 and the
    // lte 0 threshold breaches. The breach names the recorded data incident.
    let (status, body) = running
        .invoke(
            "data.quality_rule_measure",
            "dev:alice",
            json!({"rule_id": rule_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "data.quality_rule_measure: {body}");
    let measured = &output(&body)["measures"][0];
    assert_eq!(measured["value"], 1.0, "{measured}");
    assert_eq!(measured["breached"], true, "{measured}");
    assert_eq!(measured["threshold_version"], 1, "{measured}");
    let incident_id = measured["incident_id"]
        .as_str()
        .expect("the breach names a recorded data incident")
        .to_owned();
    assert_eq!(measured["incident"]["id"], incident_id, "{measured}");
    assert_eq!(measured["incident"]["rule_id"], rule_id, "{measured}");
    assert_eq!(measured["incident"]["status"], "open", "{measured}");
    assert_eq!(
        measured["incident"]["owner"], "conveyor-operations-data-owner",
        "{measured}"
    );

    // The incident is a stored row the incident list returns.
    let (status, body) = running
        .invoke(
            "data.incident_list",
            "dev:alice",
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "data.incident_list: {body}");
    let incidents = output(&body)["incidents"]
        .as_array()
        .expect("incidents array");
    assert!(
        incidents.iter().any(|incident| {
            incident["id"] == incident_id
                && incident["rule_id"] == rule_id
                && incident["status"] == "open"
                && incident["kind"] == "quality_breach"
        }),
        "the recorded incident is listed: {incidents:?}"
    );

    // The value is computed from the current rows: a second null project changes it to 2, and
    // the existing open incident is reused rather than duplicated.
    let _second = seed_project(&pg, &seeded, None).await;
    let (status, body) = running
        .invoke(
            "data.quality_rule_measure",
            "dev:alice",
            json!({"key": "project_repo_url_not_null"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "measure by key: {body}");
    let measured = &output(&body)["measures"][0];
    assert_eq!(
        measured["value"], 2.0,
        "the measure is recomputed from rows at read time, not stored: {measured}"
    );
    assert_eq!(
        measured["incident_id"], incident_id,
        "open incident is reused"
    );
    let (status, body) = running
        .invoke(
            "data.incident_list",
            "dev:alice",
            json!({"rule_id": rule_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "incident list by rule: {body}");
    assert_eq!(
        output(&body)["incidents"]
            .as_array()
            .expect("incidents")
            .len(),
        1,
        "one open incident per rule breach"
    );

    // A threshold change is a new version (never an edit); version 2 passes value 2. It is
    // looser than version 1, so it names the breach measured above (RQ-09, C2.LOOSEN).
    let (status, body) = running
        .invoke(
            "data.quality_rule_set",
            "dev:alice",
            json!({
                "key": "project_repo_url_not_null",
                "kind": "not_null",
                "target_table": "project",
                "target_column": "repo_url",
                "owner": "conveyor-operations-data-owner",
                "threshold": {
                    "comparison": "lte",
                    "value": 5.0,
                    "evidence_incident_id": incident_id
                }
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "rule threshold v2: {body}");
    assert_eq!(
        output(&body)["threshold_version"],
        2,
        "a threshold change appends a new version: {body}"
    );
    let (status, body) = running
        .invoke(
            "data.quality_rule_measure",
            "dev:alice",
            json!({"rule_id": rule_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "measure against v2: {body}");
    let measured = &output(&body)["measures"][0];
    assert_eq!(measured["threshold_version"], 2, "{measured}");
    assert_eq!(
        measured["breached"], false,
        "v2 threshold lte 5 passes: {measured}"
    );
    assert!(measured["incident_id"].is_null(), "{measured}");

    // The database confirms no computed measure column is stored on the rule row and no
    // data_* metric/measure table exists (D37).
    let columns: Vec<String> = sqlx::query_scalar(
        "SELECT column_name::text FROM information_schema.columns \
          WHERE table_schema = current_schema() AND table_name = 'data_quality_rule' \
          ORDER BY column_name",
    )
    .fetch_all(&pg.runtime)
    .await
    .expect("rule columns");
    for forbidden in [
        "value",
        "measure",
        "measure_value",
        "measured_value",
        "score",
    ] {
        assert!(
            !columns.iter().any(|column| column == forbidden),
            "data_quality_rule must not store {forbidden}: {columns:?}"
        );
    }
    let metric_tables: Vec<String> = sqlx::query_scalar(
        "SELECT table_name::text FROM information_schema.tables \
          WHERE table_schema = current_schema() AND table_name LIKE 'data_%' \
            AND (table_name ILIKE '%metric%' OR table_name ILIKE '%measure%') \
          ORDER BY table_name",
    )
    .fetch_all(&pg.runtime)
    .await
    .expect("data metric tables");
    assert!(
        metric_tables.is_empty(),
        "the unit adds no data_* metric table: {metric_tables:?}"
    );
}

/// Data-GOV.4 scenario
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn data_gov_4_systemic_breach_closes_linking_kata_and_adds_no_metric_table() {
    assert_no_stored_metric_table();
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let project = seed_project(&pg, &seeded, Some("https://example.invalid/repo")).await;
    let running = support::Running::start(&pg).await;

    // A systemic table-level rule whose floor (5 rows) the single project breaches.
    let (status, body) = running
        .invoke(
            "data.quality_rule_set",
            "dev:alice",
            json!({
                "key": "project_row_count_min",
                "kind": "row_count",
                "target_table": "project",
                "owner": "conveyor-operations-data-owner",
                "systemic": true,
                "threshold": {"comparison": "gte", "value": 5.0}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "systemic rule set: {body}");
    let rule = output(&body);
    assert_eq!(rule["systemic"], true, "{rule}");
    let rule_id = rule["id"].as_str().expect("rule id").to_owned();

    let (status, body) = running
        .invoke(
            "data.quality_rule_measure",
            "dev:alice",
            json!({"rule_id": rule_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "systemic measure: {body}");
    let measured = &output(&body)["measures"][0];
    assert_eq!(measured["value"], 1.0, "{measured}");
    assert_eq!(measured["breached"], true, "{measured}");
    assert_eq!(measured["systemic"], true, "{measured}");
    let incident_id = measured["incident_id"]
        .as_str()
        .expect("the systemic breach opens an incident")
        .to_owned();
    assert_eq!(measured["incident"]["systemic"], true, "{measured}");
    assert_eq!(measured["incident"]["status"], "open", "{measured}");

    // Closing a systemic incident without a kata is refused by name.
    let (status, body) = running
        .invoke(
            "data.incident_close",
            "dev:alice",
            json!({"incident_id": incident_id, "resolution": "fixed"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "systemic close without kata: {body}");
    assert_eq!(body["type"], "systemic_incident_requires_kata", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("kata")),
        "the refusal names the kata: {body}"
    );

    // Closing through the improvement path links the existing kata.
    let kata_id = seed_kata(&pg, &seeded).await;
    let (status, body) = running
        .invoke(
            "data.incident_close",
            "dev:alice",
            json!({
                "incident_id": incident_id,
                "resolution": "systemic row shortage addressed through the improvement kata",
                "kata_id": kata_id
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "systemic close with kata: {body}");
    let closed = output(&body);
    assert_eq!(closed["status"], "closed", "{closed}");
    assert_eq!(closed["kata_id"], kata_id.to_string(), "{closed}");
    assert_eq!(
        closed["resolution"], "systemic row shortage addressed through the improvement kata",
        "{closed}"
    );
    assert_eq!(closed["closed_by"], seeded.user_id.to_string(), "{closed}");
    assert!(closed["closed_at"].is_string(), "{closed}");

    let (status, body) = running
        .invoke(
            "data.incident_list",
            "dev:alice",
            json!({"status": "closed", "systemic": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "closed incident list: {body}");
    let listed = output(&body)["incidents"].as_array().expect("incidents");
    assert!(
        listed.iter().any(|incident| {
            incident["id"] == incident_id && incident["kata_id"] == kata_id.to_string()
        }),
        "the resolved incident links the kata: {listed:?}"
    );

    // A defect incident may link the existing project_register_item row rather than a second
    // incident store.
    let item_id = seed_project_register_item(&pg, &seeded, project).await;
    let (status, body) = running
        .invoke(
            "data.incident_open",
            "dev:alice",
            json!({
                "title": "orphaned project key defect",
                "owner": "conveyor-operations-data-owner",
                "kind": "defect",
                "project_register_item_id": item_id
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "defect incident open: {body}");
    let opened = output(&body);
    assert_eq!(opened["project_register_item_id"], item_id.to_string());
    let defect_id = opened["id"].as_str().expect("defect id").to_owned();
    let (status, body) = running
        .invoke(
            "data.incident_close",
            "dev:alice",
            json!({"incident_id": defect_id, "resolution": "key repaired"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "defect incident close: {body}");
    assert_eq!(output(&body)["status"], "closed", "{body}");
    assert!(output(&body)["kata_id"].is_null(), "{body}");

    // The record database carries exactly the unit's three tables and no metric table (D37).
    assert_no_stored_metric_table();
    let data_tables: Vec<String> = sqlx::query_scalar(
        "SELECT table_name::text FROM information_schema.tables \
          WHERE table_schema = current_schema() \
            AND table_name IN ('data_quality_rule', 'data_quality_threshold', \
                               'data_incident', 'data_quality_measure', 'data_metric') \
          ORDER BY table_name",
    )
    .fetch_all(&pg.runtime)
    .await
    .expect("unit table set");
    assert_eq!(
        data_tables,
        vec![
            "data_incident".to_owned(),
            "data_quality_rule".to_owned(),
            "data_quality_threshold".to_owned(),
        ],
        "the unit adds no data metric/measure table"
    );
}

/// Store one threshold version for the loosening test's rule.
async fn set_threshold(running: &support::Running, threshold: Value) -> (u16, Value) {
    running
        .invoke(
            "data.quality_rule_set",
            "dev:alice",
            json!({
                "key": "project_repo_url_not_null",
                "kind": "not_null",
                "target_table": "project",
                "target_column": "repo_url",
                "owner": "conveyor-operations-data-owner",
                "threshold": threshold,
            }),
            None,
            None,
            None,
        )
        .await
}

/// @verify=C2.LOOSEN — a looser threshold with no measured evidence is refused by name and the
/// version in force stays; the same change is stored, with its reference, once a breach is
/// recorded and still measured.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_threshold_is_not_loosened_without_measured_evidence() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let _project = seed_project(&pg, &seeded, None).await;
    let running = support::Running::start(&pg).await;

    let (status, body) = set_threshold(&running, json!({"comparison": "lte", "value": 0.0})).await;
    assert_eq!(status, 200, "the first version needs no evidence: {body}");
    let rule_id = output(&body)["id"].as_str().expect("rule id").to_owned();

    // The measurement breaches and records the incident a loosening must name.
    let (status, body) = running
        .invoke(
            "data.quality_rule_measure",
            "dev:alice",
            json!({"rule_id": rule_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let measured = &output(&body)["measures"][0];
    assert_eq!(measured["breached"], true, "{measured}");
    let incident_id = measured["incident_id"]
        .as_str()
        .expect("incident")
        .to_owned();

    // A breach nobody tied to this rule is no evidence for it.
    let (status, body) = running
        .invoke(
            "data.incident_open",
            "dev:alice",
            json!({"title": "unrelated", "owner": "conveyor-operations-data-owner"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let unrelated = output(&body)["id"].as_str().expect("incident").to_owned();

    let assert_refused = |status: u16, body: &Value| {
        assert_eq!(status, 409, "{body}");
        assert_eq!(body["type"], "threshold_unmeasured", "{body}");
        assert!(
            body["detail"]
                .as_str()
                .is_some_and(|detail| detail.contains("project_repo_url_not_null")),
            "the refusal names the rule: {body}"
        );
    };
    for looser in [
        json!({"comparison": "lte", "value": 5.0}),
        json!({"comparison": "gte", "value": 0.0}),
        json!({"comparison": "lte", "value": 5.0, "evidence_incident_id": unrelated}),
    ] {
        let (status, body) = set_threshold(&running, looser).await;
        assert_refused(status, &body);
    }
    let versions = || async {
        sqlx::query_as::<_, (i64, String, f64, Option<Uuid>)>(
            "SELECT version, comparison, threshold_value, evidence_incident_id
               FROM data_quality_threshold WHERE tenant_id = $1 ORDER BY version",
        )
        .bind(seeded.tenant_id)
        .fetch_all(&pg.super_pool)
        .await
        .expect("threshold versions")
    };
    assert_eq!(
        versions().await,
        vec![(1, "lte".to_owned(), 0.0, None)],
        "version 1 stays in force"
    );

    // With the recorded breach, and the rule still breached, the change is a measured one.
    let (status, body) = set_threshold(
        &running,
        json!({"comparison": "lte", "value": 5.0, "evidence_incident_id": incident_id}),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["threshold_version"], 2, "{body}");
    let evidence = Uuid::parse_str(&incident_id).expect("incident uuid");
    assert_eq!(
        versions().await[1],
        (2, "lte".to_owned(), 5.0, Some(evidence)),
        "the version keeps the evidence it was loosened on"
    );

    // Tightening needs none. An old incident does not carry a second loosening while the rule
    // measures within the threshold in force.
    let (status, body) = set_threshold(&running, json!({"comparison": "lte", "value": 3.0})).await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = set_threshold(
        &running,
        json!({"comparison": "lte", "value": 9.0, "evidence_incident_id": incident_id}),
    )
    .await;
    assert_refused(status, &body);
    assert_eq!(versions().await.len(), 3);

    running.shutdown().await;
}
