//! conveyor#3155 (WP-2 P2) — the RCDA architecture-runway enabler backlog through the actions.
//!
//! `cargo test -p conveyor-actions --test architecture_runway`.
//!
//! @verify=RCDAP.2 `architecture_runway_enabler_nfr_and_artifact_trace`: a user feature and an
//! `architecture` enabler feature are carried in the same tranche (the product backlog); the
//! enabler carries a measurable `nonfunctional_requirement` scoped to it (ISO/IEC 25010
//! `quality_attribute`, non-blank `target` and `measurement`) and a `trace_link` from the enabler
//! `feature` to the typed `architecture_artifact` it builds (`architecture.artifacts_create`),
//! read back through `features.get`, `nonfunctional_requirements.list` and `trace_links.list`;
//! blank target/measurement, multi-scope and unknown-artifact writes are refused with no row
//! stored.

mod support;

use conveyor_actions::ActionError;
use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

/// The action surface, as an admin user, with no precondition. A success is asserted.
async fn call(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
) -> Result<Value, ActionError> {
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

struct Runway {
    pg: support::Pg,
    seeded: support::Seeded,
    programme: Uuid,
    tranche: Uuid,
}

/// A tenant with a programme (and its portfolio) and one tranche (the ART), seeded as
/// `safe_work_items.rs` does.
async fn fixture() -> Runway {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, owner_user_id)
         VALUES ($1, 'RCDA runway programme', $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the programme");
    let tranche: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche
             (tenant_id, programme_id, number, name, entry_criteria, exit_criteria)
         VALUES ($1, $2, 0, 'ART 0', '[]'::jsonb, '[]'::jsonb) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the tranche (the ART)");
    Runway {
        pg,
        seeded,
        programme,
        tranche,
    }
}

/// One seeded standard artefact type (`principles_catalog`, preliminary / PSA) so the typed
/// artefact is created through the action against a real `artifact_type` row.
async fn artifact_type_row(pg: &support::Pg, tenant_id: Uuid) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO artifact_type
             (tenant_id, key, name, artifact_kind, phase_code, plateau, mandatory)
         VALUES ($1, 'principles_catalog', 'Principles Catalog', 'principles_catalog',
                 'preliminary', 'psa', true)
         RETURNING id",
    )
    .bind(tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the artifact_type")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn architecture_runway_enabler_nfr_and_artifact_trace() {
    let f = fixture().await;
    let project = call(
        &f.pg,
        &f.seeded,
        "projects.create",
        json!({
            "title": "RCDA runway project",
            "project_type_code": "delivery",
            "programme_id": f.programme,
            "tranche_id": f.tranche,
        }),
    )
    .await
    .expect("projects.create");
    let project_id = uuid_of(&project["id"]);

    // A user feature and an architecture enabler are carried in the same tranche (the product
    // backlog), never in a separate shadow backlog.
    let user = call(
        &f.pg,
        &f.seeded,
        "features.create",
        json!({
            "tranche_id": f.tranche,
            "key": "FE-USER-1",
            "name": "User-facing capability",
        }),
    )
    .await
    .expect("features.create for the user feature");
    let user_feature_id = uuid_of(&user["id"]);
    assert!(
        user["enabler_kind"].is_null(),
        "a business feature has no enabler_kind: {user}"
    );

    let enabler = call(
        &f.pg,
        &f.seeded,
        "features.create",
        json!({
            "tranche_id": f.tranche,
            "key": "FE-ARCH-1",
            "name": "RCDA architecture runway increment",
            "description": "The architecture runway enabler delivered beside user features.",
            "enabler_kind": "architecture",
        }),
    )
    .await
    .expect("features.create for the architecture enabler");
    let enabler_id = uuid_of(&enabler["id"]);
    assert_eq!(enabler["enabler_kind"], "architecture");
    assert_eq!(enabler["tranche_id"], f.tranche.to_string());

    // Read both features back: the enabler carries enabler_kind=architecture and sits in the
    // same tranche as the user feature.
    let enabler_read = call(&f.pg, &f.seeded, "features.get", json!({"id": enabler_id}))
        .await
        .expect("features.get for the enabler");
    assert_eq!(enabler_read["enabler_kind"], "architecture");
    assert_eq!(enabler_read["id"], enabler_id.to_string());
    let user_read = call(
        &f.pg,
        &f.seeded,
        "features.get",
        json!({"id": user_feature_id}),
    )
    .await
    .expect("features.get for the user feature");
    assert!(user_read["enabler_kind"].is_null(), "{user_read}");
    let carried = call(
        &f.pg,
        &f.seeded,
        "features.list",
        json!({"tranche_id": f.tranche}),
    )
    .await
    .expect("features.list");
    let carried_items = carried["items"].as_array().expect("items");
    assert_eq!(
        carried_items.len(),
        2,
        "the enabler is carried beside the user feature: {carried}"
    );
    assert!(
        carried_items
            .iter()
            .any(|row| row["id"] == enabler_id.to_string())
    );
    assert!(
        carried_items
            .iter()
            .any(|row| row["id"] == user_feature_id.to_string())
    );

    // The typed architecture_artifact the enabler builds.
    let artifact_type_id = artifact_type_row(&f.pg, f.seeded.tenant_id).await;
    let artifact = call(
        &f.pg,
        &f.seeded,
        "architecture.artifacts_create",
        json!({
            "project_id": project_id,
            "artifact_type_id": artifact_type_id,
            "phase_code": "preliminary",
            "plateau": "psa",
            "artifact_kind": "catalog",
            "title": "RCDA architecture runway catalogue",
            "change_initiative": "RCDA architecture runway",
            "purpose": "The typed architecture artefact the runway enabler builds",
            "stakeholders": ["programme architect", "architecture board"],
            "scope": "Architecture runway",
            "entries": [{
                "axis_a": "RUNWAY-1",
                "axis_b": "",
                "value": "Architecture runway increment",
                "position": 0,
            }],
        }),
    )
    .await
    .expect("architecture.artifacts_create");
    let artifact_id = uuid_of(&artifact["id"]);
    assert_eq!(artifact["title"], "RCDA architecture runway catalogue");
    assert_eq!(artifact["project_id"], project_id.to_string());

    // A measurable NFR scoped to the enabler feature: ISO/IEC 25010 attribute, non-blank target
    // and measurement.
    let nfr = call(
        &f.pg,
        &f.seeded,
        "nonfunctional_requirements.create",
        json!({
            "feature_id": enabler_id,
            "key": "NFR-RUNWAY-1",
            "name": "Runway enabler carries a measurable artefact trace",
            "description": "Every architecture runway enabler has a measurable target and a trace to its typed architecture artefact.",
            "quality_attribute": "maintainability",
            "target": "100% of architecture enablers trace to an approved architecture_artifact",
            "measurement": "trace_links.list from_type=feature to_type=architecture_artifact count equals the architecture enabler count",
            "status": "proposed",
            "meta": {"concern": "ART.16 duplicate maturity group"},
        }),
    )
    .await
    .expect("nonfunctional_requirements.create");
    let nfr_id = uuid_of(&nfr["id"]);
    assert_eq!(nfr["feature_id"], enabler_id.to_string());
    assert_eq!(nfr["quality_attribute"], "maintainability");
    assert_eq!(
        nfr["target"],
        "100% of architecture enablers trace to an approved architecture_artifact"
    );
    assert!(nfr["programme_id"].is_null(), "{nfr}");
    assert!(nfr["project_id"].is_null(), "{nfr}");

    // Read the NFR back through the list scoped to the enabler feature.
    let listed_nfr = call(
        &f.pg,
        &f.seeded,
        "nonfunctional_requirements.list",
        json!({"feature_id": enabler_id}),
    )
    .await
    .expect("nonfunctional_requirements.list");
    let nfr_items = listed_nfr["items"].as_array().expect("items");
    assert_eq!(nfr_items.len(), 1, "{listed_nfr}");
    assert_eq!(nfr_items[0]["id"], nfr_id.to_string());
    assert_eq!(
        nfr_items[0]["target"],
        "100% of architecture enablers trace to an approved architecture_artifact"
    );
    assert_eq!(
        nfr_items[0]["measurement"],
        "trace_links.list from_type=feature to_type=architecture_artifact count equals the architecture enabler count"
    );

    // Trace the enabler feature to the typed architecture_artifact it builds.
    let link = call(
        &f.pg,
        &f.seeded,
        "trace_links.create",
        json!({
            "from_type": "feature",
            "from_id": enabler_id,
            "to_type": "architecture_artifact",
            "to_id": artifact_id,
            "kind": "traces",
            "meta": {"concern": "ART.16 duplicate maturity group"},
        }),
    )
    .await
    .expect("trace_links.create feature -> architecture_artifact");
    assert_eq!(link["from_type"], "feature");
    assert_eq!(link["from_id"], enabler_id.to_string());
    assert_eq!(link["to_type"], "architecture_artifact");
    assert_eq!(link["to_id"], artifact_id.to_string());
    assert_eq!(link["kind"], "traces");

    // Read the chain back from the enabler end and from the artefact end.
    let from = call(
        &f.pg,
        &f.seeded,
        "trace_links.list",
        json!({"from_type": "feature", "from_id": enabler_id}),
    )
    .await
    .expect("trace_links.list from the feature end");
    let from_items = from["items"].as_array().expect("items");
    assert_eq!(from_items.len(), 1, "{from}");
    assert_eq!(from_items[0]["to_type"], "architecture_artifact");
    assert_eq!(from_items[0]["to_id"], artifact_id.to_string());
    let to = call(
        &f.pg,
        &f.seeded,
        "trace_links.list",
        json!({"to_type": "architecture_artifact", "to_id": artifact_id}),
    )
    .await
    .expect("trace_links.list from the artefact end");
    let to_items = to["items"].as_array().expect("items");
    assert_eq!(to_items.len(), 1, "{to}");
    assert_eq!(to_items[0]["id"], from_items[0]["id"]);

    // Refusals: blank target, blank measurement, multi-scope and unknown artefact.
    let blank_target = call(
        &f.pg,
        &f.seeded,
        "nonfunctional_requirements.create",
        json!({
            "feature_id": enabler_id,
            "key": "NFR-BLANK-TARGET",
            "name": "No target",
            "quality_attribute": "maintainability",
            "target": "   ",
            "measurement": "weekly read-back",
        }),
    )
    .await
    .expect_err("a blank target is refused");
    assert_eq!(blank_target.status, 422, "{}", blank_target.detail);
    assert!(
        blank_target
            .errors
            .iter()
            .any(|error| error.field == "target"),
        "{}",
        blank_target.detail
    );

    let blank_measurement = call(
        &f.pg,
        &f.seeded,
        "nonfunctional_requirements.create",
        json!({
            "feature_id": enabler_id,
            "key": "NFR-BLANK-MEASUREMENT",
            "name": "No measurement",
            "quality_attribute": "maintainability",
            "target": "every enabler traced",
            "measurement": " \t ",
        }),
    )
    .await
    .expect_err("a blank measurement is refused");
    assert_eq!(
        blank_measurement.status, 422,
        "{}",
        blank_measurement.detail
    );
    assert!(
        blank_measurement
            .errors
            .iter()
            .any(|error| error.field == "measurement"),
        "{}",
        blank_measurement.detail
    );

    let multi_scope = call(
        &f.pg,
        &f.seeded,
        "nonfunctional_requirements.create",
        json!({
            "programme_id": f.programme,
            "feature_id": enabler_id,
            "key": "NFR-MULTI-SCOPE",
            "name": "Two scopes",
            "quality_attribute": "maintainability",
            "target": "every enabler traced",
            "measurement": "weekly read-back",
        }),
    )
    .await
    .expect_err("two scopes are refused");
    assert_eq!(multi_scope.status, 422, "{}", multi_scope.detail);
    assert!(
        multi_scope
            .errors
            .iter()
            .any(|error| error.field == "scope"),
        "{}",
        multi_scope.detail
    );

    let unknown_artifact = call(
        &f.pg,
        &f.seeded,
        "trace_links.create",
        json!({
            "from_type": "feature",
            "from_id": enabler_id,
            "to_type": "architecture_artifact",
            "to_id": Uuid::now_v7(),
        }),
    )
    .await
    .expect_err("an unknown architecture_artifact is refused");
    assert_eq!(unknown_artifact.status, 404, "{}", unknown_artifact.detail);
    assert_eq!(
        unknown_artifact.code, "not_found",
        "{}",
        unknown_artifact.detail
    );

    // The refused writes left the stored chain unchanged: one NFR and one trace edge remain.
    let final_nfr = call(
        &f.pg,
        &f.seeded,
        "nonfunctional_requirements.list",
        json!({"feature_id": enabler_id}),
    )
    .await
    .expect("nonfunctional_requirements.list after the refusals");
    assert_eq!(final_nfr["items"].as_array().expect("items").len(), 1);
    let final_links = call(
        &f.pg,
        &f.seeded,
        "trace_links.list",
        json!({"from_type": "feature", "from_id": enabler_id}),
    )
    .await
    .expect("trace_links.list after the refusals");
    assert_eq!(final_links["items"].as_array().expect("items").len(), 1);
}
