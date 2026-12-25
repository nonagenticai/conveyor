#![forbid(unsafe_code)]
//! WP-PRARCH — PR-ARCH-01 capability modelling acceptance tests.
//!
//! Source-complete integration tests against the served action surface and a real Postgres
//! database. Status: locally authored source; preflight pending; live-pending.
//!
//! @verify=proc-PR-ARCH-01-1 request_and_baseline
//! @verify=proc-PR-ARCH-01-2 capability_and_resources
//! @verify=proc-PR-ARCH-01-3 validate_and_publish
//! @verify=proc-PR-ARCH-01-4 approval_records_the_approver

use crate::arch;
use crate::support;

use serde_json::{Value, json};

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn seed_cards(f: &arch::Fixture) {
    conveyor_store::seed::catalogue(&f.pg.owner)
        .await
        .expect("seed the card types and board template");
    conveyor_actions::board::matrix::clear_cache_for(f.seeded.tenant);
}

/// A delivery project with one active-lane modelling card.
async fn project_with_card(f: &arch::Fixture, name: &str) -> (String, Value) {
    seed_cards(f).await;
    let project = arch::project(&f.running, "delivery").await;
    let view = arch::ok(&f.running, "projects.get", json!({ "id": project }), None).await;
    let board_id = text(&view["boards"][0], "id");
    let board = arch::ok(&f.running, "boards.get", json!({ "id": board_id }), None).await;
    let lane = board["lists"]
        .as_array()
        .expect("boards.get lists")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .unwrap_or_else(|| panic!("no active lane in {board}"));
    let list_id = text(&lane["list"], "id");
    let card = arch::created(
        &f.running,
        "cards.create",
        json!({
            "board_id": board_id,
            "list_id": list_id,
            "name": name,
            "card_type_code": "feature",
        }),
        None,
    )
    .await;
    (project, card)
}

async fn create_model(f: &arch::Fixture, title: &str) -> Value {
    arch::created(
        &f.running,
        "models.create",
        json!({
            "title": title,
            "language": "archimate",
            "language_version": "3.2",
            "description": "PR-ARCH-01 capability model",
        }),
        None,
    )
    .await
}

async fn create_capability(f: &arch::Fixture, code: &str) -> Value {
    arch::created(
        &f.running,
        "capabilities.create",
        json!({
            "code": code,
            "label": "Capability modelling",
            "description": "Model the programme's business capabilities",
            "status": "active",
        }),
        None,
    )
    .await
}

/// proc-PR-ARCH-01-1 — the request and the baseline are loaded.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn request_and_baseline() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let (project, card) = project_with_card(&f, "PR-ARCH-01 modelling card").await;
    create_capability(&f, "PR-ARCH-01-CAP").await;
    let model = create_model(&f, "Programme capability model").await;
    let model_id = text(&model, "id");

    let card_id = text(&card, "id");
    let card_view = arch::ok(&f.running, "cards.get", json!({ "id": card_id }), None).await;
    assert_eq!(
        text(&card_view["card"], "id"),
        card_id,
        "one card row exists: {card_view}"
    );

    let listed = arch::ok(&f.running, "capabilities.list", json!({}), None).await;
    assert!(
        listed["items"]
            .as_array()
            .expect("capabilities.list items")
            .iter()
            .any(|row| row["code"] == "PR-ARCH-01-CAP"),
        "the capability register names the capability: {listed}"
    );
    let capability = arch::ok(
        &f.running,
        "capabilities.get",
        json!({ "code": "PR-ARCH-01-CAP" }),
        None,
    )
    .await;
    assert_eq!(text(&capability, "code"), "PR-ARCH-01-CAP");

    let read = arch::ok(&f.running, "models.get", json!({ "id": model_id }), None).await;
    assert_eq!(text(&read, "id"), model_id, "{read}");
    assert_eq!(
        read["head_revision"].as_i64(),
        Some(0),
        "the current model revision is named before the first publish: {read}"
    );
    let completeness = arch::ok(
        &f.running,
        "models.completeness",
        json!({ "model_id": model_id }),
        None,
    )
    .await;
    assert_eq!(completeness["elements"].as_i64(), Some(0), "{completeness}");
    assert_eq!(text(&view_project(&f, &project).await, "id"), project);
}

async fn view_project(f: &arch::Fixture, project: &str) -> Value {
    let view = arch::ok(&f.running, "projects.get", json!({ "id": project }), None).await;
    view["project"].clone()
}

/// proc-PR-ARCH-01-2 — the capability and its resources are drafted as typed rows.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn capability_and_resources() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let (project, _card) = project_with_card(&f, "PR-ARCH-01 resource card").await;

    let capability = create_capability(&f, "PR-ARCH-01-RES-CAP").await;
    let capability_id = text(&capability, "id");
    let updated = arch::ok(
        &f.running,
        "capabilities.update",
        json!({
            "capability_id": capability_id,
            "description": "One outcome and one accountable seat",
        }),
        Some("\"1\""),
    )
    .await;
    assert_eq!(
        text(&updated, "description"),
        "One outcome and one accountable seat",
        "{updated}"
    );

    let model = create_model(&f, "Capability and resources").await;
    let model_id = text(&model, "id");
    let capability_element = arch::created(
        &f.running,
        "model_elements.create",
        json!({
            "model_id": model_id,
            "kind": "capability",
            "name": "Capability modelling",
            "meta": { "key": "C-02" },
        }),
        None,
    )
    .await;
    let resource_element = arch::created(
        &f.running,
        "model_elements.create",
        json!({
            "model_id": model_id,
            "kind": "resource",
            "name": "Programme architect seat",
            "meta": { "key": "R-H04" },
        }),
        None,
    )
    .await;
    let capability_el = text(&capability_element, "id");
    let resource_el = text(&resource_element, "id");
    assert_eq!(text(&capability_element, "kind"), "capability");
    assert_eq!(text(&resource_element, "kind"), "resource");

    let link = arch::created(
        &f.running,
        "model_relationships.create",
        json!({
            "model_id": model_id,
            "kind": "assignment",
            "source_id": resource_el,
            "target_id": capability_el,
        }),
        None,
    )
    .await;
    assert_eq!(text(&link, "kind"), "assignment");
    assert_eq!(text(&link, "source_id"), resource_el);
    assert_eq!(text(&link, "target_id"), capability_el);

    let read = arch::ok(
        &f.running,
        "capabilities.get",
        json!({ "capability_id": capability_id }),
        None,
    )
    .await;
    assert_eq!(text(&read, "id"), capability_id);
    assert_eq!(text(&read, "code"), "PR-ARCH-01-RES-CAP");
    let project_read = arch::ok(&f.running, "projects.get", json!({ "id": project }), None).await;
    assert_eq!(text(&project_read["project"], "id"), project);
}

/// proc-PR-ARCH-01-3 — the model validates and a revision is published.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn validate_and_publish() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let (_project, _card) = project_with_card(&f, "PR-ARCH-01 validate card").await;

    let model = create_model(&f, "Validated capability model").await;
    let model_id = text(&model, "id");
    let capability = arch::created(
        &f.running,
        "model_elements.create",
        json!({ "model_id": model_id, "kind": "capability", "name": "Initiative delivery" }),
        None,
    )
    .await;
    let resource = arch::created(
        &f.running,
        "model_elements.create",
        json!({ "model_id": model_id, "kind": "resource", "name": "Architect seat" }),
        None,
    )
    .await;
    let capability_id = text(&capability, "id");
    let resource_id = text(&resource, "id");
    for (kind, source, target) in [
        ("realization", resource_id.as_str(), capability_id.as_str()),
        ("serving", capability_id.as_str(), resource_id.as_str()),
    ] {
        let relationship = arch::created(
            &f.running,
            "model_relationships.create",
            json!({
                "model_id": model_id,
                "kind": kind,
                "source_id": source,
                "target_id": target,
            }),
            None,
        )
        .await;
        assert_eq!(text(&relationship, "kind"), kind);
    }

    let profile = arch::ok(&f.running, "architecture.profile_get", json!({}), None).await;
    assert!(
        profile["standard"].is_array(),
        "the tenant profile and standard resolve: {profile}"
    );
    let validated = arch::created(
        &f.running,
        "models.validate",
        json!({ "id": model_id }),
        None,
    )
    .await;
    let validated_hash = text(&validated, "content_hash");
    assert_eq!(validated_hash.len(), 64, "{validated}");

    let render = arch::ok(
        &f.running,
        "models.render",
        json!({ "model_id": model_id, "format": "svg" }),
        None,
    )
    .await;
    assert_eq!(
        text(&render, "content_sha256").len(),
        64,
        "the render carries the content hash: {render}"
    );

    let version = model["version"].as_i64().expect("model version");
    let published = arch::created(
        &f.running,
        "models.publish",
        json!({ "id": model_id }),
        Some(&format!("\"{version}\"")),
    )
    .await;
    assert_eq!(published["seq"].as_i64(), Some(1), "{published}");
    assert_eq!(
        text(&published, "content_hash"),
        validated_hash,
        "the published revision is the validated graph: {published}"
    );
    let read = arch::ok(&f.running, "models.get", json!({ "id": model_id }), None).await;
    assert_eq!(read["head_revision"].as_i64(), Some(1), "{read}");
    assert_eq!(
        text(&read, "published_revision_id"),
        text(&published, "revision_id"),
        "exactly one model revision is published: {read}"
    );
}

/// proc-PR-ARCH-01-4 — a distinct approver approves the artefact.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn approval_records_the_approver() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let (project, _card) = project_with_card(&f, "PR-ARCH-01 approval card").await;

    let artifact_type_id = arch::type_id(&f.running, "requirements_catalog").await;
    let source = arch::artifact(
        &f.running,
        "a",
        "psa",
        "catalog",
        "capability-sources",
        arch::artifact_extra(
            &f,
            &project,
            "requirements_catalog",
            "catalog",
            artifact_type_id.clone(),
        )
        .await,
    )
    .await;
    let capability = arch::artifact(
        &f.running,
        "a",
        "psa",
        "catalog",
        "capability-catalog",
        arch::artifact_extra(
            &f,
            &project,
            "requirements_catalog",
            "catalog",
            artifact_type_id,
        )
        .await,
    )
    .await;
    let source_id = arch::id_of(&source);
    let artifact_id = arch::id_of(&capability);

    let link = arch::ok(
        &f.running,
        "architecture.artifacts_link",
        json!({
            "from_artifact_id": artifact_id,
            "to_artifact_id": source_id,
            "kind": "derivation",
        }),
        None,
    )
    .await;
    assert_eq!(text(&link, "kind"), "derivation");

    let version = capability["version"].as_i64().unwrap_or(1);
    let (status, approved) = arch::call_as(
        &f.running,
        support::REVIEWER,
        "architecture.artifacts_approve",
        json!({ "id": artifact_id }),
        Some(&format!("\"{version}\"")),
    )
    .await;
    assert_eq!(status, 200, "the distinct approver approves: {approved}");
    assert_eq!(text(&approved, "status"), "approved");
    let reviewer = support::reviewer_id(&f.pg).await;
    assert_eq!(
        text(&approved, "reviewer_id"),
        reviewer.to_string(),
        "the approval names the acting holder: {approved}"
    );
    assert_eq!(
        text(&approved, "author_id"),
        f.seeded.user_id.to_string(),
        "the author is the requesting principal: {approved}"
    );
    assert_ne!(
        text(&approved, "author_id"),
        text(&approved, "reviewer_id"),
        "the approval names a different holder"
    );
}
