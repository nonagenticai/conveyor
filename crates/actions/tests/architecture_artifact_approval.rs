//! WP-A — separation of duties on `architecture.artifacts_approve` (AP-03 dual control).
//!
//! The acting principal may not approve an artefact it authored (`409 requester_is_approver`,
//! mirroring `architecture.contracts_approve`); a legacy row with no recorded author is allowed
//! through. A refusal leaves status, version and reviewer unchanged.
//!
//! `cargo test -p conveyor-actions --test integration architecture_artifact_approval`.

use crate::arch;
use crate::support;

use serde_json::{Value, json};
use uuid::Uuid;

async fn create_typed(f: &arch::Fixture, project: &str) -> (String, Value) {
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
    (arch::id_of(&created), created)
}

async fn row_state(f: &arch::Fixture, id: &str) -> (String, i64, Option<Uuid>) {
    sqlx::query_as(
        "SELECT status, version, reviewer_id FROM architecture_artifact
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(Uuid::parse_str(id).expect("the artefact id"))
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("read the artefact row")
}

#[tokio::test]
async fn the_author_cannot_approve_their_own_artefact() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let project = arch::project(&f.running, "architecture").await;
    let (id, created) = create_typed(&f, &project).await;
    let version = created["version"].as_i64().unwrap_or(1);
    let etag = format!("\"{version}\"");
    let before = row_state(&f, &id).await;
    assert_eq!(before, ("draft".to_owned(), version, None));

    // `arch::call` acts as `dev:alice`, the creator, so the approval is refused.
    let (status, refused) = arch::call(
        &f.running,
        "architecture.artifacts_approve",
        json!({ "id": id }),
        Some(&etag),
    )
    .await;
    assert_eq!(
        status, 409,
        "the author approved their own artefact: {refused}"
    );
    assert_eq!(refused["type"], "requester_is_approver", "{refused}");
    assert_eq!(
        row_state(&f, &id).await,
        before,
        "a refused self-approval wrote to the row"
    );
}

#[tokio::test]
async fn a_distinct_approver_approves_the_artefact() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let project = arch::project(&f.running, "architecture").await;
    let (id, created) = create_typed(&f, &project).await;
    let version = created["version"].as_i64().unwrap_or(1);

    let (status, approved) = arch::call_as(
        &f.running,
        support::REVIEWER,
        "architecture.artifacts_approve",
        json!({ "id": id }),
        Some(&format!("\"{version}\"")),
    )
    .await;
    assert_eq!(status, 200, "the distinct approver approves: {approved}");
    assert_eq!(approved["status"], "approved", "{approved}");
    let reviewer = support::reviewer_id(&f.pg).await;
    assert_eq!(approved["reviewer_id"], reviewer.to_string(), "{approved}");
    assert_eq!(
        approved["author_id"],
        f.seeded.user_id.to_string(),
        "{approved}"
    );
    assert_ne!(approved["author_id"], approved["reviewer_id"], "{approved}");
}

#[tokio::test]
async fn a_legacy_artefact_with_no_author_can_be_approved() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let project = arch::project(&f.running, "architecture").await;
    let (id, created) = create_typed(&f, &project).await;
    // A legacy row predating the recorded author: NULL allows the acting principal through.
    sqlx::query(
        "UPDATE architecture_artifact SET author_id = NULL WHERE tenant_id = $1 AND id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(Uuid::parse_str(&id).expect("the artefact id"))
    .execute(&f.pg.super_pool)
    .await
    .expect("clear the artefact author");
    let version = created["version"].as_i64().unwrap_or(1);

    let (status, approved) = arch::call(
        &f.running,
        "architecture.artifacts_approve",
        json!({ "id": id }),
        Some(&format!("\"{version}\"")),
    )
    .await;
    assert_eq!(
        status, 200,
        "a legacy NULL-author artefact approves: {approved}"
    );
    assert_eq!(approved["status"], "approved", "{approved}");
    assert!(approved["author_id"].is_null(), "{approved}");
}
