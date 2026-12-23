//! T9 / conveyor#1575 — an approved artefact carries its standard type.
//!
//! P2: `architecture.artifacts_approve` refuses an artefact whose `artifact_type_id` is null;
//! a typed artefact still approves.
//!
//! WP-EXTENT — the TOGAF chart core-vs-extension extent on diagram `artifact_type` rows
//! (`chart_extent`, migration 0263): the 64-row seed carries the committed chart's 13 core and
//! 6 extension diagrams, leaves the 20 unclassified diagrams and 25 non-diagrams NULL, the read
//! actions expose the column, and an invalid extent is refused by the action and the database.
//!
//! `cargo test -p conveyor-actions --test architecture_artifact_type`.

use crate::arch;

use serde_json::json;

const CORE_DIAGRAM_KEYS: [&str; 13] = [
    "solution_concept",
    "project_context_diagram",
    "benefits_diagram",
    "business_footprint",
    "functional_decomposition",
    "business_capability_map",
    "conceptual_data",
    "logical_data",
    "data_dissemination",
    "application_communication",
    "application_use_case",
    "platform_decomposition",
    "environments_locations",
];

const EXTENSION_DIAGRAM_KEYS: [&str; 6] = [
    "business_use_case",
    "process_flow",
    "process_application_realization",
    "application_migration",
    "software_distribution",
    "processing",
];

const UNMEASURED_DIAGRAM_KEYS: [&str; 20] = [
    "principle_derivation",
    "principle_realization",
    "class_diagram",
    "sequence_diagram",
    "value_stream_stages",
    // migration 0275 (2026-12-23): two UML diagram families and the thirteen ArchiMate 3.2
    // standard viewpoints, none classified by the committed TOGAF chart.
    "component_diagram",
    "package_diagram",
    "organization",
    "business_process_cooperation",
    "product",
    "application_cooperation",
    "application_structure",
    "application_usage",
    "service_realization",
    "physical",
    "requirements_realization",
    "strategy",
    "outcome_realization",
    "resource",
    "layered",
];

async fn create_typed(f: &arch::Fixture, project: &str) -> String {
    let artifact_type_id = arch::type_id(&f.running, "compliance_review").await;
    let created = arch::artifact(
        &f.running,
        "g",
        "hld",
        "catalog",
        "compliance_review",
        arch::artifact_extra(f, project, "compliance_review", "catalog", artifact_type_id).await,
    )
    .await;
    arch::id_of(&created)
}

#[tokio::test]
async fn approve_requires_a_type() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let project = arch::project(&f.running, "architecture").await;
    let id = create_typed(&f, &project).await;

    // The live record carries legacy untyped rows created before the create-time requirement;
    // the approve is the gate that must refuse them.
    sqlx::query("UPDATE architecture_artifact SET artifact_type_id = NULL WHERE id = $1")
        .bind(id.parse::<uuid::Uuid>().expect("the artefact id"))
        .execute(&f.pg.super_pool)
        .await
        .expect("clear the type");

    let (status, refused) = arch::call_as(
        &f.running,
        crate::support::REVIEWER,
        "architecture.artifacts_approve",
        json!({ "id": id }),
        Some("\"1\""),
    )
    .await;
    assert_eq!(status, 409, "an untyped artefact approved: {refused}");
    assert_eq!(
        refused["type"], "architecture_artifact_type_required",
        "{refused}"
    );
}

#[tokio::test]
async fn approve_with_type_succeeds() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let project = arch::project(&f.running, "architecture").await;
    let id = create_typed(&f, &project).await;

    let out = arch::approve_artifact(&f, &id).await;
    assert_eq!(out["status"], "approved", "{out}");
    assert!(
        out["artifact_type_id"]
            .as_str()
            .is_some_and(|v| !v.is_empty()),
        "the approved artefact lost its type: {out}"
    );
}

/// `@verify=EXTENT.2` — the seeded standard records the committed TOGAF chart's extent for every
/// classified diagram and leaves every non-diagram and unclassified diagram NULL.
#[tokio::test]
async fn the_standard_records_the_togaf_chart_extent() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let read = arch::ok(&f.running, "architecture.profile_get", json!({}), None).await;
    let standard = read["standard"].as_array().expect("the standard");
    assert_eq!(standard.len(), 64, "the seeded standard row count: {read}");

    let extent_of = |key: &str| {
        let row = standard
            .iter()
            .find(|row| row["key"] == key)
            .unwrap_or_else(|| panic!("the standard is missing {key}: {read}"));
        assert!(
            row.get("chart_extent").is_some(),
            "profile_get standard row {key} has no chart_extent field: {row}"
        );
        row["chart_extent"].as_str().map(str::to_owned)
    };
    for key in CORE_DIAGRAM_KEYS {
        assert_eq!(
            extent_of(key).as_deref(),
            Some("core"),
            "{key} must be a core diagram"
        );
    }
    for key in EXTENSION_DIAGRAM_KEYS {
        assert_eq!(
            extent_of(key).as_deref(),
            Some("extension"),
            "{key} must be an extension diagram"
        );
    }
    for key in UNMEASURED_DIAGRAM_KEYS {
        assert_eq!(
            extent_of(key),
            None,
            "{key} is not classified by the committed TOGAF chart and must stay unmeasured"
        );
    }
    for key in [
        "principles_catalog",
        "stakeholder_map",
        "driver_goal_objective",
        "data_entity_catalog",
        "technology_standards",
        "data_entity_business_function",
        "application_technology_matrix",
        "system_technology_matrix",
    ] {
        assert_eq!(
            extent_of(key),
            None,
            "{key} is a catalogue or matrix, not a core/extension diagram"
        );
    }
    let core = standard
        .iter()
        .filter(|row| row["chart_extent"].as_str() == Some("core"))
        .count();
    let extension = standard
        .iter()
        .filter(|row| row["chart_extent"].as_str() == Some("extension"))
        .count();
    let unmeasured = standard
        .iter()
        .filter(|row| row["chart_extent"].is_null())
        .count();
    assert_eq!(
        (core, extension, unmeasured),
        (13, 6, 45),
        "the seeded standard extent counts: {read}"
    );
}

/// `@verify=EXTENT.2` — `architecture.types_create` accepts a valid extent on a diagram, keeps
/// a diagram without evidence unmeasured, and refuses an extent on a non-diagram or an unknown
/// value naming `chart_extent`.
#[tokio::test]
async fn types_create_validates_the_chart_extent() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;

    let created = arch::created(
        &f.running,
        "architecture.types_create",
        json!({
            "key": "custom_extension_diagram",
            "name": "Custom Extension Diagram",
            "artifact_kind": "diagram",
            "phase_code": "c",
            "plateau": "hld",
            "chart_extent": "extension",
        }),
        None,
    )
    .await;
    assert_eq!(created["chart_extent"], "extension", "{created}");
    let id = arch::id_of(&created);
    let read = arch::ok(&f.running, "architecture.profile_get", json!({}), None).await;
    let row = read["standard"]
        .as_array()
        .expect("the standard")
        .iter()
        .find(|row| row["key"] == "custom_extension_diagram")
        .unwrap_or_else(|| panic!("the created type is absent from the standard: {read}"));
    assert_eq!(row["id"], id, "{row}");
    assert_eq!(
        row["chart_extent"], "extension",
        "profile_get did not expose the created extent: {row}"
    );

    let unmeasured = arch::created(
        &f.running,
        "architecture.types_create",
        json!({
            "key": "custom_unmeasured_diagram",
            "name": "Custom Unmeasured Diagram",
            "artifact_kind": "diagram",
        }),
        None,
    )
    .await;
    assert!(
        unmeasured["chart_extent"].is_null(),
        "a diagram without a committed classification must stay unmeasured: {unmeasured}"
    );

    let (status, refused) = arch::call(
        &f.running,
        "architecture.types_create",
        json!({
            "key": "custom_extent_catalog",
            "name": "Custom Extent Catalog",
            "artifact_kind": "catalog",
            "chart_extent": "core",
        }),
        None,
    )
    .await;
    assert_eq!(
        status, 422,
        "a catalogue accepted a core/extension extent: {refused}"
    );
    assert_eq!(refused["errors"][0]["field"], "chart_extent", "{refused}");
    assert_eq!(refused["errors"][0]["code"], "invalid_value", "{refused}");

    let (status, refused) = arch::call(
        &f.running,
        "architecture.types_create",
        json!({
            "key": "custom_unknown_extent_diagram",
            "name": "Custom Unknown Extent Diagram",
            "artifact_kind": "diagram",
            "chart_extent": "outer",
        }),
        None,
    )
    .await;
    assert_eq!(status, 422, "an unknown extent was accepted: {refused}");
    assert_eq!(refused["errors"][0]["field"], "chart_extent", "{refused}");
    assert_eq!(refused["errors"][0]["code"], "invalid_value", "{refused}");
}

/// `@verify=EXTENT.1` — the schema check refuses an extent on a non-diagram and an unknown
/// value on a diagram, while a valid extent on a diagram is accepted.
#[tokio::test]
async fn the_database_refuses_an_invalid_chart_extent() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;

    let refused = sqlx::query(
        "UPDATE artifact_type SET chart_extent = 'core'
          WHERE tenant_id = $1 AND key = 'data_entity_catalog'",
    )
    .bind(f.seeded.tenant_id)
    .execute(&f.pg.super_pool)
    .await
    .expect_err("a catalogue accepted a chart extent");
    assert_eq!(
        refused
            .as_database_error()
            .and_then(|database| database.constraint()),
        Some("artifact_type_chart_extent_check"),
        "{refused}"
    );

    let refused = sqlx::query(
        "UPDATE artifact_type SET chart_extent = 'outer'
          WHERE tenant_id = $1 AND key = 'solution_concept'",
    )
    .bind(f.seeded.tenant_id)
    .execute(&f.pg.super_pool)
    .await
    .expect_err("a diagram accepted an unknown chart extent");
    assert_eq!(
        refused
            .as_database_error()
            .and_then(|database| database.constraint()),
        Some("artifact_type_chart_extent_check"),
        "{refused}"
    );

    sqlx::query(
        "UPDATE artifact_type SET chart_extent = 'core'
          WHERE tenant_id = $1 AND key = 'class_diagram'",
    )
    .bind(f.seeded.tenant_id)
    .execute(&f.pg.super_pool)
    .await
    .expect("a diagram refused a valid chart extent");
}
