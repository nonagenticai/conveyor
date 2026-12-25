#![forbid(unsafe_code)]
//! WP-PRARCH — PR-ARCH-10 architecture runway acceptance tests.
//!
//! Source-complete integration tests against the served action surface and a real Postgres
//! database. Status: locally authored source; preflight pending; live-pending.
//!
//! @verify=proc-PR-ARCH-10-1 enabler_beside_user_features
//! @verify=proc-PR-ARCH-10-2 measurable_nfr
//! @verify=proc-PR-ARCH-10-3 trace_to_artefact
//! @verify=proc-PR-ARCH-10-4 refusals

use crate::arch;

use serde_json::{Value, json};
use uuid::Uuid;

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

fn uuid_of(value: &Value, field: &str) -> Uuid {
    text(value, field).parse().expect("a uuid field")
}

struct RunwayFixture {
    f: arch::Fixture,
    programme: Uuid,
    tranche: Uuid,
    project: String,
}

async fn fixture() -> RunwayFixture {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let programme = arch::created(
        &f.running,
        "programmes.create",
        json!({ "name": "RCDA runway programme" }),
        None,
    )
    .await;
    let programme_id = uuid_of(&programme, "id");
    let tranche = arch::created(
        &f.running,
        "tranches.create",
        json!({
            "programme_id": programme_id,
            "number": 0,
            "name": "Runway ART 0",
            "entry_criteria": [],
            "exit_criteria": [],
        }),
        None,
    )
    .await;
    let tranche_id = uuid_of(&tranche, "id");
    let project = arch::created(
        &f.running,
        "projects.create",
        json!({
            "title": "RCDA runway project",
            "project_type_code": "delivery",
            "programme_id": programme_id,
            "tranche_id": tranche_id,
        }),
        None,
    )
    .await;
    RunwayFixture {
        f,
        programme: programme_id,
        tranche: tranche_id,
        project: text(&project, "id"),
    }
}

async fn user_feature(f: &RunwayFixture, key: &str) -> Value {
    arch::created(
        &f.f.running,
        "features.create",
        json!({
            "tranche_id": f.tranche,
            "key": key,
            "name": format!("User feature {key}"),
        }),
        None,
    )
    .await
}

async fn enabler_feature(f: &RunwayFixture, key: &str) -> Value {
    arch::created(
        &f.f.running,
        "features.create",
        json!({
            "tranche_id": f.tranche,
            "key": key,
            "name": "RCDA architecture runway increment",
            "description": "The architecture runway enabler delivered beside user features.",
            "enabler_kind": "architecture",
        }),
        None,
    )
    .await
}

async fn runway_artifact(f: &RunwayFixture) -> Value {
    let artifact_type_id = arch::type_id(&f.f.running, "requirements_catalog").await;
    let mut extra = arch::artifact_extra(
        &f.f,
        &f.project,
        "requirements_catalog",
        "catalog",
        artifact_type_id,
    )
    .await;
    extra["entries"] = json!([{
        "axis_a": "RUNWAY-1",
        "axis_b": "increment",
        "value": "Architecture runway increment",
        "position": 0
    }]);
    arch::artifact(
        &f.f.running,
        "a",
        "psa",
        "catalog",
        "RCDA architecture runway catalogue",
        extra,
    )
    .await
}

/// proc-PR-ARCH-10-1 — an architecture-runway enabler is carried beside user features in the
/// product backlog.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn enabler_beside_user_features() {
    let fx = fixture().await;
    let user = user_feature(&fx, "FE-USER-1").await;
    let enabler = enabler_feature(&fx, "FE-ARCH-1").await;
    let user_id = text(&user, "id");
    let enabler_id = text(&enabler, "id");

    assert_eq!(text(&enabler, "enabler_kind"), "architecture");
    assert_eq!(text(&enabler, "tranche_id"), fx.tranche.to_string());
    assert!(
        user["enabler_kind"].is_null(),
        "a business feature carries no enabler_kind: {user}"
    );

    let read = arch::ok(
        &fx.f.running,
        "features.get",
        json!({ "id": enabler_id }),
        None,
    )
    .await;
    assert_eq!(text(&read, "enabler_kind"), "architecture");
    assert_eq!(text(&read, "id"), enabler_id);
    let listed = arch::ok(
        &fx.f.running,
        "features.list",
        json!({ "tranche_id": fx.tranche }),
        None,
    )
    .await;
    let items = listed["items"].as_array().expect("features.list items");
    assert_eq!(
        items.len(),
        2,
        "the enabler sits beside the user feature in the same product backlog: {listed}"
    );
    assert!(items.iter().any(|row| row["id"] == enabler_id.as_str()));
    assert!(items.iter().any(|row| row["id"] == user_id.as_str()));
}

/// proc-PR-ARCH-10-2 — the enabler carries a measurable nonfunctional requirement scoped to it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn measurable_nfr() {
    let fx = fixture().await;
    let enabler = enabler_feature(&fx, "FE-ARCH-NFR").await;
    let enabler_id = uuid_of(&enabler, "id");

    let nfr = arch::created(
        &fx.f.running,
        "nonfunctional_requirements.create",
        json!({
            "feature_id": enabler_id,
            "key": "NFR-RUNWAY-1",
            "name": "Runway enabler carries a measurable artefact trace",
            "description": "Every runway enabler has a measurable target and a trace.",
            "quality_attribute": "maintainability",
            "target": "100% of architecture enablers trace to an approved architecture_artifact",
            "measurement": "trace_links.list from_type=feature to_type=architecture_artifact count",
            "status": "proposed",
            "meta": { "concern": "PR-ARCH-10 runway" },
        }),
        None,
    )
    .await;
    assert_eq!(text(&nfr, "feature_id"), enabler_id.to_string());
    assert_eq!(text(&nfr, "quality_attribute"), "maintainability");
    assert!(
        nfr["programme_id"].is_null() && nfr["project_id"].is_null(),
        "exactly one scope, the enabler feature: {nfr}"
    );

    let listed = arch::ok(
        &fx.f.running,
        "nonfunctional_requirements.list",
        json!({ "feature_id": enabler_id }),
        None,
    )
    .await;
    let items = listed["items"].as_array().expect("nfr items");
    assert_eq!(items.len(), 1, "{listed}");
    assert_eq!(text(&items[0], "id"), text(&nfr, "id"));
    assert_eq!(
        text(&items[0], "target"),
        "100% of architecture enablers trace to an approved architecture_artifact"
    );
    assert!(!text(&items[0], "measurement").is_empty());
}

/// proc-PR-ARCH-10-3 — the enabler traces to its typed architecture artefact.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn trace_to_artefact() {
    let fx = fixture().await;
    let enabler = enabler_feature(&fx, "FE-ARCH-TRACE").await;
    let enabler_id = uuid_of(&enabler, "id");
    let artifact = runway_artifact(&fx).await;
    let artifact_id = uuid_of(&artifact, "id");

    let link = arch::created(
        &fx.f.running,
        "trace_links.create",
        json!({
            "from_type": "feature",
            "from_id": enabler_id,
            "to_type": "architecture_artifact",
            "to_id": artifact_id,
            "kind": "traces",
            "meta": { "concern": "PR-ARCH-10 runway" },
        }),
        None,
    )
    .await;
    assert_eq!(text(&link, "from_type"), "feature");
    assert_eq!(text(&link, "to_type"), "architecture_artifact");
    assert_eq!(text(&link, "kind"), "traces");

    let from_feature = arch::ok(
        &fx.f.running,
        "trace_links.list",
        json!({ "from_type": "feature", "from_id": enabler_id }),
        None,
    )
    .await;
    let from_rows = from_feature["items"].as_array().expect("trace links");
    assert_eq!(from_rows.len(), 1, "{from_feature}");
    assert_eq!(text(&from_rows[0], "to_id"), artifact_id.to_string());
    let to_artifact = arch::ok(
        &fx.f.running,
        "trace_links.list",
        json!({ "to_type": "architecture_artifact", "to_id": artifact_id }),
        None,
    )
    .await;
    let to_rows = to_artifact["items"].as_array().expect("trace links");
    assert_eq!(to_rows.len(), 1, "{to_artifact}");
    assert_eq!(
        text(&to_rows[0], "id"),
        text(&from_rows[0], "id"),
        "the chain reads back from both ends: {to_artifact}"
    );
}

/// proc-PR-ARCH-10-4 — unmeasurable, multi-scope and unknown-artefact runway writes are refused.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn refusals() {
    let fx = fixture().await;
    let user = user_feature(&fx, "FE-USER-REFUSE").await;
    let enabler = enabler_feature(&fx, "FE-ARCH-REFUSE").await;
    let enabler_id = uuid_of(&enabler, "id");
    assert!(
        user["enabler_kind"].is_null(),
        "a business feature carries no enabler_kind: {user}"
    );
    assert_eq!(text(&enabler, "enabler_kind"), "architecture");

    let (status, blank_target) = arch::call(
        &fx.f.running,
        "nonfunctional_requirements.create",
        json!({
            "feature_id": enabler_id,
            "key": "NFR-BLANK-TARGET",
            "name": "No target",
            "quality_attribute": "maintainability",
            "target": "   ",
            "measurement": "weekly read-back",
        }),
        None,
    )
    .await;
    assert_eq!(status, 422, "a blank target is refused: {blank_target}");
    assert_eq!(
        text(&blank_target["errors"][0], "field"),
        "target",
        "{blank_target}"
    );

    let (status, blank_measurement) = arch::call(
        &fx.f.running,
        "nonfunctional_requirements.create",
        json!({
            "feature_id": enabler_id,
            "key": "NFR-BLANK-MEASUREMENT",
            "name": "No measurement",
            "quality_attribute": "maintainability",
            "target": "every enabler traced",
            "measurement": " \t ",
        }),
        None,
    )
    .await;
    assert_eq!(
        status, 422,
        "a blank measurement is refused: {blank_measurement}"
    );
    assert_eq!(
        text(&blank_measurement["errors"][0], "field"),
        "measurement",
        "{blank_measurement}"
    );

    let (status, multi_scope) = arch::call(
        &fx.f.running,
        "nonfunctional_requirements.create",
        json!({
            "programme_id": fx.programme,
            "feature_id": enabler_id,
            "key": "NFR-MULTI-SCOPE",
            "name": "Two scopes",
            "quality_attribute": "maintainability",
            "target": "every enabler traced",
            "measurement": "weekly read-back",
        }),
        None,
    )
    .await;
    assert_eq!(status, 422, "two scopes are refused: {multi_scope}");
    assert_eq!(
        text(&multi_scope["errors"][0], "field"),
        "scope",
        "{multi_scope}"
    );

    let (status, unknown_artifact) = arch::call(
        &fx.f.running,
        "trace_links.create",
        json!({
            "from_type": "feature",
            "from_id": enabler_id,
            "to_type": "architecture_artifact",
            "to_id": Uuid::now_v7(),
        }),
        None,
    )
    .await;
    assert_eq!(
        status, 404,
        "an unknown architecture_artifact is refused: {unknown_artifact}"
    );
    assert_eq!(text(&unknown_artifact, "type"), "not_found");

    let nfrs = arch::ok(
        &fx.f.running,
        "nonfunctional_requirements.list",
        json!({ "feature_id": enabler_id }),
        None,
    )
    .await;
    assert_eq!(
        nfrs["items"].as_array().map(Vec::len),
        Some(0),
        "no refused NFR row is stored: {nfrs}"
    );
    let links = arch::ok(
        &fx.f.running,
        "trace_links.list",
        json!({ "from_type": "feature", "from_id": enabler_id }),
        None,
    )
    .await;
    assert_eq!(
        links["items"].as_array().map(Vec::len),
        Some(0),
        "no refused trace edge is stored: {links}"
    );
    let carried = arch::ok(
        &fx.f.running,
        "features.list",
        json!({ "tranche_id": fx.tranche }),
        None,
    )
    .await;
    let items = carried["items"].as_array().expect("features.list items");
    assert_eq!(
        items.len(),
        2,
        "the enabler stays a feature beside user features: {carried}"
    );
    assert_eq!(text(&enabler, "enabler_kind"), "architecture");
}
