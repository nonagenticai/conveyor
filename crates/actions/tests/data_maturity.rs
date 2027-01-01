//! C2 H3-D1/H3-D2 — data maturity read model, systemic incident C1 baseline link and the
//! assurance-calendar review reference (WP-S2).
//!
//! @verify=DATA-MAT.1 every dimension level is recomputed read time from rows and no maturity
//!                     level is stored; changing governance/quality rows changes the next read.
//! @verify=DATA-MAT.2 a systemic breach links a C1 improvement baseline and kata, the read model
//!                     reports the loop, and retention/access reviews are recorded on the
//!                     existing assurance-calendar rows without a second calendar store.

use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::support;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn dimension<'a>(maturity: &'a Value, key: &str) -> &'a Value {
    maturity["dimensions"]
        .as_array()
        .expect("dimensions array")
        .iter()
        .find(|item| item["key"] == key)
        .unwrap_or_else(|| panic!("dimension {key} missing from {maturity}"))
}

async fn read_maturity(running: &support::Running, token: &str) -> Value {
    let (status, body) = running
        .invoke("metrics.data_maturity", token, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "metrics.data_maturity: {body}");
    output(&body).clone()
}

/// @verify=DATA-MAT.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn data_mat_1_read_time_levels_recomputed_and_never_stored() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let first = read_maturity(&running, TOKEN).await;
    assert_eq!(first["mode"], "read_time", "{first}");
    let dimensions = first["dimensions"].as_array().expect("dimensions");
    assert_eq!(
        dimensions.len(),
        10,
        "ten data-maturity dimensions: {first}"
    );
    let keys: Vec<&str> = dimensions
        .iter()
        .filter_map(|item| item["key"].as_str())
        .collect();
    assert_eq!(
        keys,
        vec![
            "data_architecture_and_modelling",
            "metadata_management",
            "data_governance_and_ownership",
            "data_lineage_and_provenance",
            "master_and_reference_data",
            "data_quality",
            "security_tenancy_and_classification",
            "lifecycle_and_retention",
            "integration_and_dissemination",
            "measurement_and_improvement",
        ],
        "the ten roadmap dimensions: {first}"
    );
    assert_eq!(
        dimension(&first, "data_governance_and_ownership")["level"],
        2
    );
    assert_eq!(dimension(&first, "data_quality")["level"], 1);
    assert_eq!(dimension(&first, "measurement_and_improvement")["level"], 1);
    assert_eq!(dimension(&first, "lifecycle_and_retention")["level"], 3);

    // No stored level exists in the database: no data maturity table or level column.
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT table_name::text FROM information_schema.tables \
          WHERE table_schema = current_schema() AND table_name LIKE 'data_maturity%' \
          ORDER BY table_name",
    )
    .fetch_all(&pg.runtime)
    .await
    .expect("maturity tables");
    assert!(
        tables.is_empty(),
        "the read model adds no stored data maturity table: {tables:?}"
    );
    let columns: Vec<String> = sqlx::query_scalar(
        "SELECT table_name::text || '.' || column_name::text \
           FROM information_schema.columns \
          WHERE table_schema = current_schema() \
            AND column_name IN ('data_maturity_level', 'maturity_level', 'data_maturity_score') \
          ORDER BY table_name, column_name",
    )
    .fetch_all(&pg.runtime)
    .await
    .expect("maturity columns");
    assert!(
        columns.is_empty(),
        "no stored data maturity level column exists: {columns:?}"
    );

    // Add approved governance rows, an access/retention review and a systemic quality rule.
    let (status, body) = running
        .invoke(
            "data.ownership_set",
            TOKEN,
            json!({
                "scope_kind": "table",
                "scope_name": "tenant",
                "owner": "platform-data-owner",
                "steward": "platform-data-steward",
                "approval_state": "approved",
                "approved_by": "owner",
                "approved_at": "2026-12-22T00:00:00Z",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "ownership_set: {body}");
    let (status, body) = running
        .invoke(
            "data.classification_set",
            TOKEN,
            json!({
                "table": "tenant",
                "classification": "internal",
                "approval_state": "approved",
                "approved_by": "owner",
                "approved_at": "2026-12-22T00:00:00Z",
                "review": {"review_at": "2027-01-15"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "classification_set: {body}");
    assert_eq!(output(&body)["review_at"], "2027-01-15", "{body}");
    let (status, body) = running
        .invoke(
            "data.retention_set",
            TOKEN,
            json!({
                "policy": "retention.tenant",
                "subject_kind": "table",
                "subject_name": "tenant",
                "retention_class": "tenant-lifetime",
                "enforcing_path": "src/retention.rs prune_tenant_rows",
                "evidence": "tests/retention_test.rs",
                "approval_state": "approved",
                "approved_by": "owner",
                "approved_at": "2026-12-22T00:00:00Z",
                "review": {"review_at": "2027-01-15"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "retention_set: {body}");
    assert_eq!(output(&body)["review_at"], "2027-01-15", "{body}");
    let (status, body) = running
        .invoke(
            "data.quality_rule_set",
            TOKEN,
            json!({
                "key": "project_row_count_min",
                "kind": "row_count",
                "target_table": "project",
                "owner": "conveyor-operations-data-owner",
                "systemic": true,
                "threshold": {"comparison": "gte", "value": 5.0},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "quality_rule_set: {body}");

    // The same read now computes higher levels from the new rows (nothing cached or stored).
    let second = read_maturity(&running, TOKEN).await;
    assert_eq!(
        dimension(&second, "data_governance_and_ownership")["level"],
        4
    );
    assert_eq!(dimension(&second, "data_quality")["level"], 4);
    assert_eq!(dimension(&second, "lifecycle_and_retention")["level"], 4);
    assert_eq!(
        dimension(&second, "security_tenancy_and_classification")["level"],
        4
    );
    assert_eq!(dimension(&second, "metadata_management")["level"], 4);
    assert_ne!(
        first["dimensions"], second["dimensions"],
        "the levels are recomputed from the rows at read time"
    );
    let third = read_maturity(&running, TOKEN).await;
    assert_eq!(second, third, "a repeated read recomputes the same profile");
}

/// @verify=DATA-MAT.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn data_mat_2_systemic_breach_links_baseline_and_assurance_review() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let other = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let instrument = support::kata::instrument(&pg, &seeded, &[1.0], &[0.0], &[0.5], &[1.0]).await;
    let running = support::Running::start(&pg).await;

    // A metric threshold and a C1 improvement baseline pinned to it.
    let (status, body) = running
        .invoke(
            "metrics.threshold_update",
            TOKEN,
            json!({
                "level": "C0",
                "metrics": {"runs.total": 0.0},
                "note": "H3-D2 baseline threshold",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "threshold_update: {body}");
    let threshold_version = output(&body)["version"]
        .as_i64()
        .expect("threshold version");
    let (status, body) = running
        .invoke(
            "improvements.baseline_upsert",
            TOKEN,
            json!({
                "subject_kind": "procedure",
                "subject_ref": "process:data-quality-review",
                "instrument_kind": "eval",
                "instrument_version_id": instrument.version_id,
                "baseline_measurement": 0.42,
                "noise_band": 0.25,
                "split_digest": instrument.split_sha256,
                "pinned_refs": {"procedure": {"key": "data-quality-review", "version": 1}},
                "threshold_level": "C0",
                "threshold_version": threshold_version,
                "reasoning": "standing process-performance baseline for the data quality review",
                "source_evidence": {"instrument_version_id": instrument.version_id.to_string()},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "baseline_upsert: {body}");
    let baseline_id = output(&body)["id"]
        .as_str()
        .expect("baseline id")
        .to_owned();

    // A non-systemic incident cannot join the C1 improvement loop through a baseline.
    let (status, body) = running
        .invoke(
            "data.incident_open",
            TOKEN,
            json!({
                "title": "non-systemic defect",
                "owner": "conveyor-operations-data-owner",
                "kind": "defect",
                "systemic": false,
                "improvement_baseline_id": baseline_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "non-systemic baseline link: {body}");
    assert_eq!(
        body["type"], "improvement_baseline_requires_systemic",
        "{body}"
    );

    // An unknown baseline, and another tenant's baseline, are refused.
    let missing = Uuid::now_v7();
    let (status, body) = running
        .invoke(
            "data.incident_open",
            TOKEN,
            json!({
                "title": "systemic breach missing baseline",
                "owner": "conveyor-operations-data-owner",
                "systemic": true,
                "improvement_baseline_id": missing,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "unknown baseline: {body}");
    let (status, body) = running
        .invoke(
            "data.incident_open",
            "dev:bob",
            json!({
                "title": "cross-tenant systemic breach",
                "owner": "conveyor-operations-data-owner",
                "systemic": true,
                "improvement_baseline_id": baseline_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 404,
        "another tenant's baseline is invisible: {body}"
    );

    // The migration's trigger refuses a direct write naming another tenant's baseline.
    let mut tx = begin_scoped(&pg.owner, other.tenant)
        .await
        .expect("scoped dev-b tx");
    let direct = sqlx::query(
        "INSERT INTO data_incident \
             (tenant_id, kind, title, owner, systemic, evidence) \
         VALUES ($1, 'defect', 'direct trigger probe', 'owner', true, \
                 jsonb_build_object('improvement_baseline_id', $2::text))",
    )
    .bind(other.tenant_id)
    .bind(baseline_id.as_str())
    .execute(&mut *tx)
    .await;
    assert!(
        direct.is_err(),
        "the 0252 trigger refuses a cross-tenant improvement_baseline_id"
    );
    tx.rollback().await.expect("rollback probe");

    // A systemic incident opened with the baseline records and returns the link.
    let (status, body) = running
        .invoke(
            "data.incident_open",
            TOKEN,
            json!({
                "title": "systemic quality breach with baseline",
                "owner": "conveyor-operations-data-owner",
                "systemic": true,
                "severity": "high",
                "improvement_baseline_id": baseline_id,
                "evidence": {"observed": "row shortage"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "systemic incident open: {body}");
    let opened = output(&body);
    assert_eq!(opened["improvement_baseline_id"], baseline_id, "{opened}");
    assert_eq!(opened["systemic"], true, "{opened}");
    let incident_id = opened["id"].as_str().expect("incident id").to_owned();

    // Closing it requires the improvement kata; the baseline link is preserved.
    let (status, body) = running
        .invoke(
            "data.incident_close",
            TOKEN,
            json!({"incident_id": incident_id, "resolution": "fixed"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "systemic close without kata: {body}");
    assert_eq!(body["type"], "systemic_incident_requires_kata", "{body}");
    let kata_id = crate::data_quality::seed_kata(&pg, &seeded).await;
    let (status, body) = running
        .invoke(
            "data.incident_close",
            TOKEN,
            json!({
                "incident_id": incident_id,
                "resolution": "systemic breach closed through the C1 improvement loop",
                "kata_id": kata_id,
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
    assert_eq!(closed["improvement_baseline_id"], baseline_id, "{closed}");

    // A systemic quality rule with a threshold pins the measured loop.
    let (status, body) = running
        .invoke(
            "data.quality_rule_set",
            TOKEN,
            json!({
                "key": "project_row_count_min",
                "kind": "row_count",
                "target_table": "project",
                "owner": "conveyor-operations-data-owner",
                "systemic": true,
                "threshold": {"comparison": "gte", "value": 5.0},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "systemic quality rule: {body}");

    // The read model reports the linked baseline and closed loop at level 5.
    let profile = read_maturity(&running, TOKEN).await;
    let measurement = dimension(&profile, "measurement_and_improvement");
    assert_eq!(measurement["level"], 5, "{measurement}");
    assert_eq!(
        measurement["evidence"]["systemic_incidents_linked_baseline"], 1,
        "{measurement}"
    );
    assert_eq!(
        measurement["evidence"]["systemic_incidents_linked_kata"], 1,
        "{measurement}"
    );
    assert_eq!(
        measurement["evidence"]["systemic_incidents_closed"], 1,
        "{measurement}"
    );
    assert_eq!(dimension(&profile, "data_quality")["level"], 5);
    assert_eq!(dimension(&profile, "lifecycle_and_retention")["level"], 3);

    // Retention and access review references are recorded on the existing assurance calendar.
    let (status, body) = running
        .invoke(
            "data.retention_set",
            TOKEN,
            json!({
                "policy": "retention.tenant",
                "subject_kind": "table",
                "subject_name": "tenant",
                "retention_class": "tenant-lifetime",
                "enforcing_path": "src/retention.rs prune_tenant_rows",
                "evidence": "tests/retention_test.rs",
                "approval_state": "approved",
                "approved_by": "owner",
                "approved_at": "2026-12-22T00:00:00Z",
                "review": {
                    "review_at": "2027-01-15",
                    "note": "annual retention review on the assurance calendar",
                },
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "retention_set with review: {body}");
    assert_eq!(output(&body)["review_at"], "2027-01-15", "{body}");
    let (status, body) = running
        .invoke(
            "data.classification_set",
            TOKEN,
            json!({
                "table": "tenant",
                "classification": "internal",
                "approval_state": "approved",
                "approved_by": "owner",
                "approved_at": "2026-12-22T00:00:00Z",
                "review": {
                    "review_at": "2027-02-01",
                    "note": "access review on the assurance calendar",
                },
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "classification_set with review: {body}");
    assert_eq!(output(&body)["review_at"], "2027-02-01", "{body}");

    let (status, body) = running
        .invoke(
            "data.retention_list",
            TOKEN,
            json!({"subject_name": "tenant"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "retention_list: {body}");
    let items = output(&body)["items"].as_array().expect("items");
    assert!(
        items
            .iter()
            .any(|item| item["policy"] == "retention.tenant" && item["review_at"] == "2027-01-15"),
        "the retention list returns the recorded review reference: {items:?}"
    );
    let (status, body) = running
        .invoke(
            "data.classification_list",
            TOKEN,
            json!({"table": "tenant"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "classification_list: {body}");
    let items = output(&body)["items"].as_array().expect("items");
    assert!(
        items
            .iter()
            .any(|item| item["table"] == "tenant" && item["review_at"] == "2027-02-01"),
        "the classification list returns the access review reference: {items:?}"
    );

    // Both review references are rows in the existing compliance obligation calendar model.
    let rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT clause, review_at::text FROM compliance_obligation \
          WHERE tenant_id = $1 AND framework = 'data-governance' ORDER BY clause",
    )
    .bind(seeded.tenant_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("data-governance compliance obligations");
    assert_eq!(
        rows,
        vec![
            ("classification:tenant".to_owned(), "2027-02-01".to_owned()),
            (
                "retention:retention.tenant".to_owned(),
                "2027-01-15".to_owned()
            ),
        ],
        "no second calendar store: the review references are compliance_obligation rows"
    );

    // The read model reports the review references and recomputes the two levels to 4.
    let reviewed = read_maturity(&running, TOKEN).await;
    assert_eq!(
        dimension(&reviewed, "lifecycle_and_retention")["level"],
        4,
        "{reviewed}"
    );
    assert_eq!(
        dimension(&reviewed, "lifecycle_and_retention")["evidence"]["retention_review_refs"],
        1
    );
    assert_eq!(
        dimension(&reviewed, "security_tenancy_and_classification")["level"],
        4
    );
    assert_eq!(
        dimension(&reviewed, "security_tenancy_and_classification")["evidence"]["access_review_refs"],
        1
    );
}
