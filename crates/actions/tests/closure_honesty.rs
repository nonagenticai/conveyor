//! Closure-gate honesty (anchor #4725): the strict `## Open items` parser, the cross-check
//! against the running registers, a substantive register row, and review freshness after a
//! reopening.
//!
//! `cargo test -p conveyor-actions --test integration closure_honesty::`

use crate::support;

use conveyor_domain::TenantId;
use serde_json::json;
use support::close::*;
use uuid::Uuid;

/// Publish a closure-review document with an arbitrary body, returning its id and version.
async fn publish_review_body(
    pg: &support::Pg,
    tenant: TenantId,
    running: &support::Running,
    project: &str,
    title: &str,
    body: &str,
) -> (String, i64) {
    let (status, response) = running
        .invoke(
            "documents.compose",
            TOKEN,
            json!({
                "title": title,
                "project_id": project,
                "body": body,
                "category": "closure-review",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{response}");
    let document = text(output(&response), "id");
    let version = output(&response)["version"].as_i64().expect("a version");
    support::publish_gate(pg, tenant, &document).await;
    let (status, response) = running
        .invoke(
            "documents.publish",
            TOKEN,
            json!({"id": document, "publish": true}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{response}");
    let version = output(&response)["version"].as_i64().expect("a version");
    (document, version)
}

/// Publish a closure review that states there were no issue rows.
async fn publish_review_without_issues(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    project: &str,
) {
    publish_review_body(
        pg,
        seeded.tenant,
        running,
        project,
        "closure-review stating no issue rows",
        "# Closure review\n\n## Outcome vs acceptance\n\nMet.\n\n## Evidence\n\nThe fixture.\n\n\
         ## Registers\n\nNo issue rows.\n\n\
         ## Open items\n\nNone.\n\n## Decision\n\nClose.\n",
    )
    .await;
}

async fn delete_closure_reviews(pg: &support::Pg, seeded: &support::Seeded, project: &str) {
    sqlx::query(
        "DELETE FROM document
          WHERE tenant_id = $1 AND project_id = $2::uuid AND category = 'closure-review'",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .execute(&pg.super_pool)
    .await
    .expect("delete the closure reviews");
}

async fn delete_register_kind(
    pg: &support::Pg,
    seeded: &support::Seeded,
    project: &str,
    kind: &str,
) {
    sqlx::query(
        "DELETE FROM project_register_item
          WHERE tenant_id = $1 AND project_id = $2::uuid AND kind = $3",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(kind)
    .execute(&pg.super_pool)
    .await
    .expect("delete the register rows");
}

async fn set_register(
    pg: &support::Pg,
    seeded: &support::Seeded,
    project: &str,
    kind: &str,
    status: &str,
    body: &str,
) {
    let updated = sqlx::query(
        "UPDATE project_register_item SET status = $4, body = $5
          WHERE tenant_id = $1 AND project_id = $2::uuid AND kind = $3",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(kind)
    .bind(status)
    .bind(body)
    .execute(&pg.super_pool)
    .await
    .expect("update the register rows")
    .rows_affected();
    assert!(updated >= 1, "the project has a {kind} register row");
}

async fn age_document(pg: &support::Pg, document: &str) {
    sqlx::query(
        "UPDATE document SET published_at = published_at - interval '1 hour' WHERE id = $1::uuid",
    )
    .bind(document)
    .execute(&pg.super_pool)
    .await
    .expect("age the document");
}

/// Reopen a closed project under a rework verdict. Returns the recorded reopening time.
async fn reopen(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    project: &str,
) -> chrono::DateTime<chrono::Utc> {
    sqlx::query(
        "UPDATE project SET meta = meta || '{\"viability\": \"rework\"}'::jsonb
          WHERE tenant_id = $1 AND id = $2::uuid",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .execute(&pg.super_pool)
    .await
    .expect("record the rework verdict");
    let (status, body) = running
        .invoke(
            "projects.reopen",
            TOKEN,
            json!({
                "id": project,
                "reason": "the closure is decided again",
                "decision_ref": "DR-4725",
                "cost": "one day",
                "scope": "the closure decision",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    sqlx::query_scalar(
        "SELECT (meta->>'reopened_at')::timestamptz FROM project
          WHERE tenant_id = $1 AND id = $2::uuid",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the reopening time")
}

/// @verify=CLOSEGATE.2 — a closure review saying `None.` with an open issue register row is
/// refused, naming the open row.
///
/// H1b — a review saying `None.` is not a closure while the issue register still holds an open
/// issue: the close is refused `409 closure_open_register_rows`, naming the open row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_none_review_is_refused_while_the_issue_register_is_open() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    publish_closure_review(&pg, seeded.tenant, &running, &project, "None.").await;
    set_register(
        &pg,
        &seeded,
        &project,
        "issue",
        "open",
        "The delivery issue is still open.",
    )
    .await;
    let (issue_code, issue_id): (String, Uuid) = sqlx::query_as(
        "SELECT code, id FROM project_register_item
          WHERE tenant_id = $1 AND project_id = $2::uuid AND kind = 'issue'
          ORDER BY id LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(&project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the open issue row");

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_open_register_rows", "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("issue"),
        "the refusal names the kind: {body}"
    );
    assert!(
        detail.contains(&issue_code) && detail.contains(&issue_id.to_string()),
        "the refusal names the open row {issue_code} ({issue_id}): {body}"
    );
    assert_eq!(project_status(&running, &project).await, "active");
}

/// H1b/H10 — with no open register rows, and no issue row at all, a clean review closes: the
/// gate no longer demands that a row of every kind exists.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_none_review_passes_with_no_open_register_rows() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    delete_register_kind(&pg, &seeded, &project, "issue").await;
    publish_review_without_issues(&pg, &running, &seeded, &project).await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["project"]["status"], "closed", "{body}");
}

/// @verify=CLOSEGATE.4 — a register row whose text is empty or only spaces does not count: the
/// close is refused because the review does not state there were none for that kind; with a
/// substantive non-open row the close is accepted.
///
/// H3 — a register row carrying only a title (empty/whitespace body) is not a live row, so it
/// cannot satisfy the register read and the review must state explicitly that none existed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_register_row_with_only_a_title_does_not_count() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    delete_closure_reviews(&pg, &seeded, &project).await;
    publish_review_body(
        &pg,
        seeded.tenant,
        &running,
        &project,
        "closure-review without a dependency statement",
        "# Closure review\n\n## Outcome vs acceptance\n\nMet.\n\n## Evidence\n\nThe fixture.\n\n\
         ## Open items\n\nNone.\n\n## Decision\n\nClose.\n",
    )
    .await;
    for empty_body in ["", "   "] {
        set_register(&pg, &seeded, &project, "dependency", "accepted", empty_body).await;

        let (status, body) = close(&pg, &running, &seeded, &project).await;
        assert_eq!(status, 409, "{body}");
        assert_eq!(body["type"], "closure_register_unstated", "{body}");
        let detail = body["detail"].as_str().unwrap_or_default();
        assert!(
            detail.contains("dependency"),
            "the refusal names the kind: {body}"
        );
    }

    set_register(
        &pg,
        &seeded,
        &project,
        "dependency",
        "accepted",
        "Depends on the shared fixture kernel.",
    )
    .await;
    // The review was replaced, so the closure is decided again on the new one.
    approve_closure_gate(&pg, &seeded, &project).await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "a substantive non-open row closes: {body}");
    assert_eq!(output(&body)["project"]["status"], "closed", "{body}");
}

/// H10 — an open issue register row refuses the closure even when the closure review says
/// `None.`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_open_issue_register_row_refuses_closure() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    set_register(
        &pg,
        &seeded,
        &project,
        "issue",
        "open",
        "The issue is still open on the board.",
    )
    .await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_open_register_rows", "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("issue"),
        "the refusal names the kind: {body}"
    );
    assert_eq!(project_status(&running, &project).await, "active");
}

/// H4/H10 — a project with no issue row closes only when its closure review states explicitly
/// that there were none; absent the statement the gate refuses `closure_register_unstated`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_project_with_no_issue_row_needs_none() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    delete_register_kind(&pg, &seeded, &project, "issue").await;
    delete_closure_reviews(&pg, &seeded, &project).await;
    publish_review_body(
        &pg,
        seeded.tenant,
        &running,
        &project,
        "closure-review without an issue statement",
        "# Closure review\n\n## Outcome vs acceptance\n\nMet.\n\n## Evidence\n\nThe fixture.\n\n\
         ## Open items\n\nNone.\n\n## Decision\n\nClose.\n",
    )
    .await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_register_unstated", "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(detail.contains("issue"), "the refusal names issue: {body}");

    publish_review_without_issues(&pg, &running, &seeded, &project).await;
    approve_closure_gate(&pg, &seeded, &project).await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "the explicit statement closes it: {body}");
    assert_eq!(output(&body)["project"]["status"], "closed", "{body}");
}

/// H4 — a kind with no live row needs an explicit none statement even when rows of the other
/// kinds carry live content.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_register_kind_with_no_live_row_needs_an_explicit_none_statement() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    delete_register_kind(&pg, &seeded, &project, "risk").await;
    delete_closure_reviews(&pg, &seeded, &project).await;
    publish_review_body(
        &pg,
        seeded.tenant,
        &running,
        &project,
        "closure-review with no register statement",
        "# Closure review\n\n## Outcome vs acceptance\n\nMet.\n\n## Evidence\n\nThe fixture.\n\n\
         ## Open items\n\nNone.\n\n## Decision\n\nClose.\n",
    )
    .await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_register_unstated", "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(detail.contains("risk"), "the first kind is named: {body}");
}

/// Ruling 7 (Part 3, 2026-12-31, correction): an accepted risk stays live; it still refuses
/// the closure until it is closed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_accepted_risk_row_still_refuses_closure() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    set_register(
        &pg,
        &seeded,
        &project,
        "risk",
        "accepted",
        "The programme accepted this risk.",
    )
    .await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_open_register_rows", "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("risk"),
        "the refusal names the kind: {body}"
    );
}

/// @verify=CLOSEGATE.8 — a closure review published before the project was reopened does not
/// count; the close is refused `closure_review_stale` until a review is published after the
/// reopening.
///
/// H7 — a closure review published before the project was reopened does not count: with no
/// review at or after the reopening the close refuses `closure_review_stale` naming the time,
/// and a review published after the reopening lets it close.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_closure_review_from_before_the_reopening_does_not_count() {
    let (pg, running, seeded) = fixture().await;
    let (project, delegation) = closable_project_with_delegation(&pg, &running, &seeded).await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "the initial close: {body}");
    let reopened_at = reopen(&pg, &running, &seeded, &project).await;
    sqlx::query(
        "UPDATE document SET published_at = $2 - interval '1 minute'
          WHERE tenant_id = $1 AND project_id = $3::uuid AND category = 'closure-review'",
    )
    .bind(seeded.tenant_id)
    .bind(reopened_at)
    .bind(&project)
    .execute(&pg.super_pool)
    .await
    .expect("every review predates the reopening");

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_review_stale", "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains(&reopened_at.to_rfc3339()),
        "the refusal names the reopening time: {body}"
    );
    assert_eq!(project_status(&running, &project).await, "active");

    let (fresh, _version) =
        publish_closure_review_document(&pg, seeded.tenant, &running, &project, "None.").await;
    sqlx::query("UPDATE document SET published_at = $2 WHERE id = $1::uuid")
        .bind(&fresh)
        .bind(reopened_at + chrono::Duration::seconds(1))
        .execute(&pg.super_pool)
        .await
        .expect("the fresh review postdates the reopening");
    let gate = close_request(&running, &project, &delegation).await;
    approve(&running, &gate).await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "a review after the reopening closes: {body}");
    assert_eq!(output(&body)["project"]["status"], "closed", "{body}");
}

/// The project's closure reviews with their publication state.
async fn closure_reviews(
    pg: &support::Pg,
    seeded: &support::Seeded,
    project: &str,
) -> Vec<(Uuid, i64, Option<chrono::DateTime<chrono::Utc>>)> {
    sqlx::query_as(
        "SELECT id, version::bigint, published_at FROM document
          WHERE tenant_id = $1 AND project_id = $2::uuid AND category = 'closure-review'
          ORDER BY id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .fetch_all(&pg.super_pool)
    .await
    .expect("the closure reviews")
}

/// `documents.publish` at the document's current version.
async fn set_published(
    running: &support::Running,
    document: Uuid,
    version: i64,
    publish: bool,
) -> (u16, serde_json::Value) {
    running
        .invoke(
            "documents.publish",
            TOKEN,
            json!({"id": document, "publish": publish}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await
}

/// CLOSEGATE.8 — publishing a published review again is no new decision, so it does not carry the
/// review past the reopening.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn publishing_a_published_review_again_does_not_renew_it() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "the initial close: {body}");
    reopen(&pg, &running, &seeded, &project).await;

    let before = closure_reviews(&pg, &seeded, &project).await;
    assert!(!before.is_empty(), "the fixture publishes a closure review");
    for (document, version, _) in &before {
        let (status, body) = set_published(&running, *document, *version, true).await;
        assert_eq!(status, 200, "{body}");
    }

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_review_stale", "{body}");
    let after = closure_reviews(&pg, &seeded, &project).await;
    assert!(
        before
            .iter()
            .map(|row| row.2)
            .eq(after.iter().map(|row| row.2)),
        "the first publication time stays: {before:?} / {after:?}"
    );
}

/// CLOSEGATE.8 — a review withdrawn and published under a new gate after the reopening is a new
/// publication, and it counts.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_review_published_again_under_a_new_gate_counts() {
    let (pg, running, seeded) = fixture().await;
    let (project, delegation) = closable_project_with_delegation(&pg, &running, &seeded).await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "the initial close: {body}");
    reopen(&pg, &running, &seeded, &project).await;

    for (document, version, _) in closure_reviews(&pg, &seeded, &project).await {
        let (status, body) = set_published(&running, document, version, false).await;
        assert_eq!(status, 200, "withdraw the review: {body}");
        let (status, body) = set_published(&running, document, version, true).await;
        assert_eq!(
            status, 409,
            "the old gate does not publish it again: {body}"
        );
        assert_eq!(body["type"], "approval_required", "{body}");
        support::publish_gate(&pg, seeded.tenant, document).await;
        let (status, body) = set_published(&running, document, version, true).await;
        assert_eq!(status, 200, "publish under the new gate: {body}");
    }

    let gate = close_request(&running, &project, &delegation).await;
    approve(&running, &gate).await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "a new publication counts: {body}");
}

/// @verify=CLOSEGATE.12 — an earlier open item plus a later published review naming it
/// discharged on recorded evidence no longer refuses the close; a discharge without evidence or
/// naming another item still refuses.
///
/// H1b/H7 (T20 live shape) — a later reconciliation review names the earlier item as resolved
/// with a carrier and evidence in a discharged table, so the earlier open item stops counting.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_later_review_resolves_an_earlier_item_with_proof() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let (item_document, _version) = publish_closure_review_document(
        &pg,
        seeded.tenant,
        &running,
        &project,
        "1. the sandbox proof has no receipt",
    )
    .await;
    age_document(&pg, &item_document).await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_open_items_present", "{body}");

    publish_review_body(
        &pg,
        seeded.tenant,
        &running,
        &project,
        "closure review reconciliation without evidence",
        "# Closure review — reconciliation\n\n## Outcome vs acceptance\n\nMet.\n\n\
         ## Evidence\n\n### Open items of the later review — discharged\n\n\
         | Open item | Carrier | Status | Evidence |\n|---|---|---|---|\n\
         | the sandbox proof has no receipt | #4321 (CLOSED) | discharged | - |\n\n\
         ## Open items\n\nNone.\n\n## Decision\n\nClose.\n",
    )
    .await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "no evidence is no proof: {body}");
    assert_eq!(body["type"], "closure_open_items_present", "{body}");

    publish_review_body(
        &pg,
        seeded.tenant,
        &running,
        &project,
        "closure review reconciliation naming another item",
        "# Closure review — reconciliation\n\n## Outcome vs acceptance\n\nMet.\n\n\
         ## Evidence\n\n### Open items of the later review — discharged\n\n\
         | Open item | Carrier | Status | Evidence |\n|---|---|---|---|\n\
         | a different item | #4321 (CLOSED) | discharged | `docs/evidence/other.json` |\n\n\
         ## Open items\n\nNone.\n\n## Decision\n\nClose.\n",
    )
    .await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "another item is not this item: {body}");
    assert_eq!(body["type"], "closure_open_items_present", "{body}");

    publish_review_body(
        &pg,
        seeded.tenant,
        &running,
        &project,
        "closure review reconciliation",
        "# Closure review — reconciliation\n\n## Outcome vs acceptance\n\nMet.\n\n\
         ## Evidence\n\n### Open items of the earlier review — discharged\n\n\
         | Open item | Carrier | Status | Evidence |\n|---|---|---|---|\n\
         | the sandbox proof has no receipt | #4321 (CLOSED) | discharged — receipt recorded | `docs/evidence/sandbox/receipt.json` |\n\n\
         ## Open items\n\nNone.\n\n## Decision\n\nClose.\n",
    )
    .await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(
        status, 200,
        "the proved discharge resolves the item: {body}"
    );
    assert_eq!(output(&body)["project"]["status"], "closed", "{body}");
}

/// A discharge row without evidence is not a proof: the earlier item stays open.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_discharge_without_proof_does_not_resolve_the_item() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let (item_document, _version) = publish_closure_review_document(
        &pg,
        seeded.tenant,
        &running,
        &project,
        "1. the sandbox proof has no receipt",
    )
    .await;
    age_document(&pg, &item_document).await;

    publish_review_body(
        &pg,
        seeded.tenant,
        &running,
        &project,
        "closure review reconciliation without evidence",
        "# Closure review — reconciliation\n\n## Outcome vs acceptance\n\nMet.\n\n\
         ## Evidence\n\n### Open items of the earlier review — discharged\n\n\
         | Open item | Carrier | Status | Evidence |\n|---|---|---|---|\n\
         | the sandbox proof has no receipt | #4321 (CLOSED) | discharged | - |\n\n\
         ## Open items\n\nNone.\n\n## Decision\n\nClose.\n",
    )
    .await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_open_items_present", "{body}");
}

/// The T20 reconciliation shape: a level-two `## Open items of the ... review — discharged`
/// heading is a resolution record, not the reconciliation's own open-items list; the plain
/// `## Open items` section is read as the review's statement.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_discharged_table_is_not_the_reconciliation_reviews_open_items() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    publish_review_body(
        &pg,
        seeded.tenant,
        &running,
        &project,
        "closure review reconciliation 2026-12-23",
        "# Closure review — reconciliation\n\n## Outcome vs acceptance\n\nMet.\n\n\
         ## Evidence\n\nThe discharge record.\n\n\
         ## Open items of the 2026-12-21 review — discharged\n\n\
         | Open item (2026-12-21) | Carrier | Status | Evidence |\n|---|---|---|---|\n\
         | an earlier item | #1 (CLOSED) | discharged — done | `proof.json` |\n\n\
         ## Open items\n\nNone.\n\n## Decision\n\nClose.\n",
    )
    .await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "the reconciliation closes: {body}");
    assert_eq!(output(&body)["project"]["status"], "closed", "{body}");
}

/// The latest approved baseline of `kind` and its frozen snapshot.
async fn latest_baseline(
    pg: &support::Pg,
    seeded: &support::Seeded,
    project: &str,
    kind: &str,
) -> (Uuid, serde_json::Value) {
    sqlx::query_as(
        "SELECT id, snapshot FROM project_baseline
          WHERE tenant_id = $1 AND project_id = $2::uuid AND kind = $3
            AND approved_by IS NOT NULL
          ORDER BY taken_at DESC, id DESC LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(kind)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the latest approved baseline")
}

async fn set_baseline_wbs(pg: &support::Pg, baseline: Uuid, wbs: serde_json::Value) {
    sqlx::query(
        "UPDATE project_baseline
            SET snapshot = jsonb_set(snapshot, '{wbs}', $2::jsonb)
          WHERE id = $1",
    )
    .bind(baseline)
    .bind(wbs)
    .execute(&pg.super_pool)
    .await
    .expect("rewrite the baseline snapshot's wbs");
}

/// Write (or clear) the change a baseline row records as its cause.
async fn set_baseline_change(pg: &support::Pg, baseline: Uuid, change: Option<Uuid>) {
    sqlx::query("UPDATE project_baseline SET change_id = $2 WHERE id = $1")
        .bind(baseline)
        .bind(change)
        .execute(&pg.super_pool)
        .await
        .expect("write the baseline's change");
}

async fn insert_wbs_node(
    pg: &support::Pg,
    seeded: &support::Seeded,
    project: &str,
    kind: &str,
    title: &str,
    status: &str,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO wbs_node (tenant_id, project_id, kind, title, status)
         VALUES ($1, $2::uuid, $3, $4, $5)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(kind)
    .bind(title)
    .bind(status)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the wbs node")
}

/// Insert a work_package node linked to a finished card (a work package owes its card).
async fn insert_work_package_node(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    project: &str,
    title: &str,
    status: &str,
) -> Uuid {
    let card = done_card(
        pg,
        running,
        seeded,
        project,
        "The work package is delivered",
    )
    .await;
    sqlx::query_scalar(
        "INSERT INTO wbs_node (tenant_id, project_id, kind, title, status, card_id)
         VALUES ($1, $2::uuid, 'work_package', $3, $4, $5)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(title)
    .bind(status)
    .bind(Uuid::parse_str(&card).expect("the card uuid"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the work package")
}

async fn set_wbs_status(pg: &support::Pg, seeded: &support::Seeded, node: Uuid, status: &str) {
    sqlx::query(
        "UPDATE wbs_node
            SET status = $3, version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(node)
    .bind(status)
    .execute(&pg.super_pool)
    .await
    .expect("set the wbs node status");
}

async fn scope_baseline_id(pg: &support::Pg, seeded: &support::Seeded, project: &str) -> Uuid {
    sqlx::query_scalar(
        "SELECT id FROM project_baseline
          WHERE tenant_id = $1 AND project_id = $2::uuid AND kind = 'scope'
            AND approved_by IS NOT NULL
          ORDER BY taken_at DESC, id DESC LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the approved scope baseline")
}

/// `changes.request` against the project's current approved scope baseline, asking to cover
/// `covers`: the change row and its pending `change` gate.
async fn request_change(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    project: &str,
    covers: &[Uuid],
) -> (Uuid, String) {
    let baseline = scope_baseline_id(pg, seeded, project).await;
    let (status, body) = running
        .invoke(
            "changes.request",
            TOKEN,
            json!({
                "project_id": project,
                "baseline_id": baseline,
                "title": "Change the scope",
                "body": "The scope changes for the reason this request records.",
                "impact": {"scope": "the scope changed"},
                "covers_node_ids": covers,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let change = text(output(&body), "change_id");
    (
        change.parse().expect("the change uuid"),
        text(output(&body), "approval_id"),
    )
}

/// Name `covers` in the change's `meta.covers_node_ids` through `registers.update`.
async fn name_covered_nodes(running: &support::Running, change: Uuid, covers: &[Uuid]) {
    let (status, body) = running
        .invoke(
            "registers.get",
            TOKEN,
            json!({"id": change}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let version = output(&body)["version"].as_i64().expect("a version");
    let mut meta = output(&body)["meta"].clone();
    meta["covers_node_ids"] = json!(covers);
    let (status, body) = running
        .invoke(
            "registers.update",
            TOKEN,
            json!({"id": change, "meta": meta}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
}

/// The second principal approves the change's gate, with the rationale the decision needs.
async fn approve_change(running: &support::Running, gate: &str) {
    let (status, body) = running
        .invoke(
            "approvals.decide",
            REVIEWER,
            json!({
                "approval_id": gate,
                "decision": "approve",
                "note": "The change is accepted.",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
}

/// A new `change` gate for a change that already has one, through `approvals.request`.
async fn request_change_gate(running: &support::Running, project: &str, change: Uuid) -> String {
    let (status, body) = running
        .invoke(
            "approvals.request",
            TOKEN,
            json!({
                "project_id": project,
                "gate": "change",
                "kind": "pm",
                "change_id": change,
                "description": "Decide the change again",
            }),
            None,
            None,
            None,
        )
        .await;
    assert!(status == 200 || status == 201, "{status}: {body}");
    text(output(&body), "id")
}

/// The question a gate puts to its approver.
async fn gate_description(pg: &support::Pg, seeded: &support::Seeded, gate: &str) -> String {
    sqlx::query_scalar(
        "SELECT COALESCE(meta->>'description', '') FROM approval
          WHERE tenant_id = $1 AND id = $2::uuid",
    )
    .bind(seeded.tenant_id)
    .bind(gate)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the gate's description")
}

/// A change requested for `covers` and approved.
async fn approved_change(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    project: &str,
    covers: &[Uuid],
) -> Uuid {
    let (change, gate) = request_change(pg, running, seeded, project, covers).await;
    approve_change(running, &gate).await;
    change
}

/// A new approved scope baseline over the current plan, taken under `change`. Returns its gate.
async fn rebaseline_under(running: &support::Running, project: &str, change: Uuid) -> String {
    let (status, body) = running
        .invoke(
            "projects.baseline",
            TOKEN,
            json!({
                "project_id": project,
                "baseline_kind": "scope",
                "wbs": [],
                "change_id": change,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let gate = text(output(&body), "approval_id");
    approve(running, &gate).await;
    gate
}

/// `registers.create` for one row of the project.
async fn create_register_row(
    running: &support::Running,
    project: &str,
    kind: &str,
    status: &str,
    body: &str,
) -> String {
    let (code, response) = running
        .invoke(
            "registers.create",
            TOKEN,
            json!({
                "project_id": project,
                "kind": kind,
                "title": format!("A later {kind}"),
                "body": body,
                "status": status,
                "probability": "medium",
                "impact": 2,
                "review_at": "2027-06-01",
                "links": {
                    "cards": [],
                    "requirements": [{"kind": "objective", "ref": "close honestly"}],
                    "decisions": [],
                },
                "meta": {"owner": "project manager"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(code, 201, "{kind}: {response}");
    text(output(&response), "id")
}

/// Replace the evidence of the project's recorded compliance review and clear its findings: the
/// shape of a review stored before the writer checked it. `delegation_ref` is kept.
async fn set_review_evidence(
    pg: &support::Pg,
    seeded: &support::Seeded,
    project: &str,
    evidence: serde_json::Value,
) -> Uuid {
    sqlx::query_scalar(
        "UPDATE architecture_compliance_review
            SET findings = '[]'::jsonb,
                evidence = jsonb_build_object('delegation_ref', evidence->'delegation_ref')
                           || $3::jsonb
          WHERE tenant_id = $1 AND project_id = $2::uuid
          RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(evidence)
    .fetch_one(&pg.super_pool)
    .await
    .expect("rewrite the review's evidence")
}

fn detail_of(body: &serde_json::Value) -> &str {
    body["detail"].as_str().unwrap_or_default()
}

/// @verify=CLOSEGATE.3 — an open package or an unaccepted deliverable refuses the close,
/// naming the open node; a cancelled node counts as done only with an approved change naming
/// it.
///
/// H2 — refuse any open `work_package` and any non-accepted `deliverable`. `cancelled` counts
/// as done only when an approved change carries its id in `meta.covers_node_ids`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_open_work_package_refuses_closure_even_with_an_accepted_deliverable() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let wp: Uuid = sqlx::query_scalar(
        "SELECT id FROM wbs_node
          WHERE tenant_id = $1 AND project_id = $2::uuid AND kind = 'work_package'
          ORDER BY id LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(&project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the fixture's work package");
    let accepted: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM wbs_node
          WHERE tenant_id = $1 AND project_id = $2::uuid
            AND kind = 'deliverable' AND status = 'accepted'",
    )
    .bind(seeded.tenant_id)
    .bind(&project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the accepted deliverables");
    assert_eq!(accepted, 1, "the fixture holds one accepted deliverable");

    set_wbs_status(&pg, &seeded, wp, "open").await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_work_package_open", "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains(&wp.to_string()) && detail.contains("work_package"),
        "the refusal names the open node: {body}"
    );
    assert_eq!(project_status(&running, &project).await, "active");

    set_wbs_status(&pg, &seeded, wp, "cancelled").await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_work_package_open", "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains(&wp.to_string()) && detail.contains("cancelled"),
        "the refusal names the cancelled node: {body}"
    );
    assert_eq!(project_status(&running, &project).await, "active");

    set_wbs_status(&pg, &seeded, wp, "accepted").await;
    let deliverable = insert_wbs_node(
        &pg,
        &seeded,
        &project,
        "deliverable",
        "A second deliverable",
        "open",
    )
    .await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_deliverable_open", "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains(&deliverable.to_string()) && detail.contains("deliverable"),
        "the refusal names the open deliverable: {body}"
    );
    assert_eq!(project_status(&running, &project).await, "active");

    set_wbs_status(&pg, &seeded, deliverable, "cancelled").await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_deliverable_open", "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains(&deliverable.to_string()) && detail.contains("cancelled"),
        "the refusal names the cancelled deliverable: {body}"
    );

    // A change that names only the cancelled deliverable does not cover the cancelled work
    // package: the close still refuses and names the open package.
    set_wbs_status(&pg, &seeded, wp, "cancelled").await;
    approved_change(&pg, &running, &seeded, &project, &[deliverable]).await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(
        status, 409,
        "the cancelled work package is still open: {body}"
    );
    assert_eq!(body["type"], "closure_work_package_open", "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains(&wp.to_string()) && detail.contains("cancelled"),
        "the refusal names the cancelled work package: {body}"
    );

    // An approved change naming each cancelled node by id counts them as done.
    approved_change(&pg, &running, &seeded, &project, &[wp]).await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(
        status, 200,
        "the cancelled nodes are named by approved changes: {body}"
    );
    assert_eq!(output(&body)["project"]["status"], "closed", "{body}");
}

/// @verify=CLOSEGATE.5 — an approved scope, schedule or cost baseline over an empty plan (no
/// node, no work package or no deliverable) refuses the close for that baseline kind.
///
/// H4 — the same predicate for all three kinds; an empty `register` snapshot is not a failure.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_baseline_over_an_empty_plan_does_not_count() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    for kind in ["scope", "schedule", "cost"] {
        let (baseline, snapshot) = latest_baseline(&pg, &seeded, &project, kind).await;
        let original = snapshot["wbs"].clone();
        for (label, wbs, missing) in [
            ("empty", json!([]), "wbs"),
            (
                "no work package",
                json!([{
                    "id": Uuid::now_v7().to_string(),
                    "kind": "deliverable",
                    "title": "A deliverable",
                }]),
                "work_package",
            ),
            (
                "no deliverable",
                json!([{
                    "id": Uuid::now_v7().to_string(),
                    "kind": "work_package",
                    "title": "A work package",
                }]),
                "deliverable",
            ),
        ] {
            set_baseline_wbs(&pg, baseline, wbs).await;
            let (status, body) = close(&pg, &running, &seeded, &project).await;
            assert_eq!(status, 409, "{kind} {label}: {body}");
            assert_eq!(
                body["type"], "closure_baseline_empty",
                "{kind} {label}: {body}"
            );
            let detail = body["detail"].as_str().unwrap_or_default();
            assert!(
                detail.contains(kind),
                "the refusal names the {kind} baseline: {body}"
            );
            assert!(
                detail.contains(missing),
                "the refusal names what is missing ({missing}): {body}"
            );
            assert_eq!(project_status(&running, &project).await, "active");
        }
        set_baseline_wbs(&pg, baseline, original).await;
    }
    let empty_registers: bool = sqlx::query_scalar(
        "SELECT bool_and(jsonb_array_length(snapshot->'register') = 0)
           FROM project_baseline
          WHERE tenant_id = $1 AND project_id = $2::uuid",
    )
    .bind(seeded.tenant_id)
    .bind(&project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the snapshots' registers");
    assert!(
        empty_registers,
        "the fixture's baselines hold an empty register snapshot"
    );
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(
        status, 200,
        "a baseline holding a work package and a deliverable counts: {body}"
    );
    assert_eq!(output(&body)["project"]["status"], "closed", "{body}");
}

/// A project whose scope equals its approved baseline closes without any change (the last clause
/// of CLOSEGATE.6), on its own so the refusal below has its own verdict.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_scope_equal_to_its_baseline_closes_without_any_change() {
    let (pg, running, seeded) = fixture().await;
    let equal = closable_project(&pg, &running, &seeded).await;
    let deleted = sqlx::query(
        "DELETE FROM project_register_item
          WHERE tenant_id = $1 AND project_id = $2::uuid AND kind = 'change'",
    )
    .bind(seeded.tenant_id)
    .bind(&equal)
    .execute(&pg.super_pool)
    .await
    .expect("delete the change rows")
    .rows_affected();
    assert!(deleted >= 1, "the fixture held a change row");
    let changes: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM project_register_item
          WHERE tenant_id = $1 AND project_id = $2::uuid AND kind = 'change'",
    )
    .bind(seeded.tenant_id)
    .bind(&equal)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the change rows");
    assert_eq!(changes, 0, "the project holds no change row");
    let (status, body) = close(&pg, &running, &seeded, &equal).await;
    assert_eq!(
        status, 200,
        "scope equal to the baseline needs no change: {body}"
    );
    assert_eq!(output(&body)["project"]["status"], "closed", "{body}");
}

/// @verify=CLOSEGATE.6 — an approved change must cover the scope difference; the close lists the
/// ids that are not covered.
///
/// H5 — strict full-node-id cover: the change names the differing ids in `meta.covers_node_ids`
/// and its `change` gate is approved.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_open_change_does_not_count_as_change_control() {
    let (pg, running, seeded) = fixture().await;

    // Scope differs and no approved change names the differing node: refused, listing the id.
    let project = closable_project(&pg, &running, &seeded).await;
    let added = insert_wbs_node(
        &pg,
        &seeded,
        &project,
        "deliverable",
        "An added deliverable",
        "accepted",
    )
    .await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_scope_change_uncovered", "{body}");
    let detail = body["detail"].as_str().unwrap_or_default().to_owned();
    assert!(
        detail.contains(&added.to_string()),
        "the refusal lists the uncovered id: {body}"
    );
    assert!(
        detail.contains("covers_node_ids"),
        "the refusal names way (a): {body}"
    );
    assert!(
        detail.contains("baseline") && detail.contains("approval request"),
        "the refusal names way (b): {body}"
    );
    assert!(
        detail.contains("new gate for the same change"),
        "the refusal says what an earlier approval needs: {body}"
    );
    assert_eq!(project_status(&running, &project).await, "active");

    // An open change naming the id does not count.
    let (_change, gate) = request_change(&pg, &running, &seeded, &project, &[added]).await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "an open change does not count: {body}");
    assert_eq!(body["type"], "closure_scope_change_uncovered", "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains(&added.to_string()),
        "the refusal still lists the uncovered id: {body}"
    );

    // Approved and naming the id: compliant way (a) closes.
    approve_change(&running, &gate).await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(
        status, 200,
        "an approved change naming the id closes: {body}"
    );
    assert_eq!(output(&body)["project"]["status"], "closed", "{body}");
}

/// H5, the second way to comply — a newer scope baseline, approved by someone other than its
/// requester, recorded under the change that caused it, whose snapshot holds the current scope.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_newer_approved_baseline_under_a_change_covers_the_difference() {
    let (pg, running, seeded) = fixture().await;
    // Compliant way (b): a newer scope baseline, approved by someone other than its requester,
    // whose snapshot contains the current scope and whose approval request names the change.
    let (way_b, delegation) = closable_project_with_delegation(&pg, &running, &seeded).await;
    let added_b = insert_wbs_node(
        &pg,
        &seeded,
        &way_b,
        "deliverable",
        "An added deliverable",
        "accepted",
    )
    .await;
    let (status, body) = close(&pg, &running, &seeded, &way_b).await;
    assert_eq!(status, 409, "before the re-baseline: {body}");
    assert_eq!(body["type"], "closure_scope_change_uncovered", "{body}");

    let (rebaseline_change, change_gate) =
        request_change(&pg, &running, &seeded, &way_b, &[]).await;
    approve_change(&running, &change_gate).await;
    let baseline_gate = rebaseline_under(&running, &way_b, rebaseline_change).await;
    // The newer baseline makes the old closure gate stale: re-request and approve a fresh one.
    let fresh = close_request(&running, &way_b, &delegation).await;
    approve(&running, &fresh).await;

    // The record must name the change that caused the re-baseline. Two places hold it, the
    // baseline row and its approval request; with neither, the re-baseline has no change.
    let rebased = scope_baseline_id(&pg, &seeded, &way_b).await;
    set_baseline_change(&pg, rebased, None).await;
    sqlx::query(
        "UPDATE approval SET meta = meta - 'change_id' WHERE tenant_id = $1 AND id = $2::uuid",
    )
    .bind(seeded.tenant_id)
    .bind(&baseline_gate)
    .execute(&pg.super_pool)
    .await
    .expect("clear the change the request names");
    let (status, body) = close(&pg, &running, &seeded, &way_b).await;
    assert_eq!(status, 409, "the request must name the change: {body}");
    assert_eq!(body["type"], "closure_scope_change_uncovered", "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains(&added_b.to_string()),
        "the refusal lists the uncovered id: {body}"
    );
    sqlx::query("UPDATE approval SET meta = meta || $3 WHERE tenant_id = $1 AND id = $2::uuid")
        .bind(seeded.tenant_id)
        .bind(&baseline_gate)
        .bind(json!({"change_id": rebaseline_change.to_string()}))
        .execute(&pg.super_pool)
        .await
        .expect("restore the change the request names");
    set_baseline_change(&pg, rebased, Some(rebaseline_change)).await;

    // The approver must not be the requester.
    let reviewer = support::reviewer_id(&pg).await;
    sqlx::query("UPDATE approval SET requested_by = $3 WHERE tenant_id = $1 AND id = $2::uuid")
        .bind(seeded.tenant_id)
        .bind(&baseline_gate)
        .bind(reviewer)
        .execute(&pg.super_pool)
        .await
        .expect("make the approver its own requester");
    let (status, body) = close(&pg, &running, &seeded, &way_b).await;
    assert_eq!(status, 409, "the approver cannot be the requester: {body}");
    assert_eq!(body["type"], "closure_scope_change_uncovered", "{body}");
    sqlx::query("UPDATE approval SET requested_by = $3 WHERE tenant_id = $1 AND id = $2::uuid")
        .bind(seeded.tenant_id)
        .bind(&baseline_gate)
        .bind(seeded.user_id)
        .execute(&pg.super_pool)
        .await
        .expect("restore the requester");

    let (status, body) = close(&pg, &running, &seeded, &way_b).await;
    assert_eq!(
        status, 200,
        "the newer approved baseline resolves the drift: {body}"
    );
    assert_eq!(output(&body)["project"]["status"], "closed", "{body}");
}

/// @verify=CLOSEGATE.7 — a compliance review without findings and without a list of what was
/// checked with its evidence refuses the close; a review without findings that lists each check
/// with its evidence is accepted.
///
/// H6 — the refusal at the close itself; the writer's refusal is
/// `the_writer_refuses_an_empty_compliance_review`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_compliance_review_without_findings_refuses_closure() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let (review_id, delegation_ref): (Uuid, String) = sqlx::query_as(
        "SELECT id, evidence->>'delegation_ref' FROM architecture_compliance_review
          WHERE tenant_id = $1 AND project_id = $2::uuid LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(&project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the fixture's compliance review");
    sqlx::query(
        "UPDATE architecture_compliance_review
            SET findings = '[]'::jsonb,
                evidence = jsonb_build_object('delegation_ref', $3::text)
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(review_id)
    .bind(&delegation_ref)
    .execute(&pg.super_pool)
    .await
    .expect("make the review empty");
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_review_empty", "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains(&review_id.to_string()),
        "the refusal names the review: {body}"
    );
    assert_eq!(project_status(&running, &project).await, "active");

    // A clean review with no findings that lists each check with its evidence is accepted.
    sqlx::query(
        "UPDATE architecture_compliance_review
            SET findings = '[]'::jsonb,
                evidence = jsonb_build_object(
                    'delegation_ref', $3::text,
                    'checks', jsonb_build_array(jsonb_build_object(
                        'check', 'the acceptance manifest',
                        'evidence', 'acceptance/programme/T.toml')))
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(review_id)
    .bind(&delegation_ref)
    .execute(&pg.super_pool)
    .await
    .expect("list the checks with their evidence");
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(
        status, 200,
        "a review listing its checks is accepted: {body}"
    );
    assert_eq!(output(&body)["project"]["status"], "closed", "{body}");
}

/// H6 — `architecture.reviews_record` refuses an empty review when it is recorded.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_writer_refuses_an_empty_compliance_review() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let other = programme_project(&pg, &running, &seeded).await;
    charter(&running, &other).await;
    baseline(&pg, &running, &seeded, &other).await;
    let other_contract = contract(&pg, &running, &seeded, &other, &delegation).await;
    let (status, body) = running
        .invoke(
            "architecture.reviews_record",
            REVIEWER,
            json!({
                "project_id": other,
                "contract_id": other_contract,
                "level": "compliant",
                "delegation_ref": delegation,
                "findings": [],
                "evidence": {},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 422,
        "an empty review is refused at the writer: {body}"
    );
    assert_eq!(body["type"], "review_empty", "{body}");
}

/// @verify=CLOSEGATE.10 — a standalone project with a closure gate and a baseline nobody
/// approved refuses the close.
///
/// H9 — the standalone-with-gate baseline branch requires an approved baseline
/// (`approved_by IS NOT NULL`) over a non-empty plan.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_standalone_project_with_a_closure_gate_needs_an_approved_baseline() {
    let (pg, running, seeded) = fixture().await;
    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({"title": "Standalone gated", "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project = text(output(&created), "id");
    let project_id: Uuid = project.parse().expect("the project uuid");
    charter(&running, &project).await;
    let wp = insert_work_package_node(
        &pg,
        &running,
        &seeded,
        &project,
        "A work package",
        "accepted",
    )
    .await;
    let del = insert_wbs_node(
        &pg,
        &seeded,
        &project,
        "deliverable",
        "A deliverable",
        "accepted",
    )
    .await;
    let snapshot = json!({
        "frozen": true,
        "project_id": project_id,
        "wbs": [
            {"id": wp.to_string(), "kind": "work_package", "title": "A work package", "status": "accepted"},
            {"id": del.to_string(), "kind": "deliverable", "title": "A deliverable", "status": "accepted"},
        ],
        "register": [],
    });
    let baseline_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project_baseline (tenant_id, project_id, kind, snapshot, taken_by)
         VALUES ($1, $2, 'scope', $3, $4) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .bind(&snapshot)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the unapproved baseline");
    approve_closure_gate(&pg, &seeded, &project).await;
    satisfy_mandatory_set(&pg, &running, &seeded, &project, None).await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(
        body["type"], "closure_mandatory_artefacts_missing",
        "{body}"
    );
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("project-baseline"),
        "the refusal names the unapproved baseline: {body}"
    );
    assert_eq!(project_status(&running, &project).await, "active");

    // Approved by a distinct reviewer, and a fresh closure gate postdating it: the close passes.
    let reviewer = support::reviewer_id(&pg).await;
    sqlx::query(
        "UPDATE project_baseline
            SET approved_by = $3, updated_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(baseline_id)
    .bind(reviewer)
    .execute(&pg.super_pool)
    .await
    .expect("approve the baseline");
    approve_closure_gate(&pg, &seeded, &project).await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "an approved baseline lets it close: {body}");
    assert_eq!(output(&body)["project"]["status"], "closed", "{body}");
}

/// CLOSEGATE.6 — a change row's status text is not its decision: a row written as accepted, with
/// no `change` gate approved, covers nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_change_row_without_a_decision_covers_nothing() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let added = insert_wbs_node(
        &pg,
        &seeded,
        &project,
        "deliverable",
        "An added deliverable",
        "accepted",
    )
    .await;
    let baseline = scope_baseline_id(&pg, &seeded, &project).await;
    for written in ["accepted", "Approved"] {
        let (status, body) = running
            .invoke(
                "registers.create",
                TOKEN,
                json!({
                    "project_id": project,
                    "kind": "change",
                    "title": "An undecided change",
                    "body": "Nobody decided this change.",
                    "status": written,
                    "baseline_ref": baseline,
                    "meta": {
                        "impact": {"scope": "a deliverable was added"},
                        "covers_node_ids": [added],
                    },
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "{written}: {body}");

        let (status, body) = close(&pg, &running, &seeded, &project).await;
        assert_eq!(status, 409, "{written} is not a decision: {body}");
        assert_eq!(body["type"], "closure_scope_change_uncovered", "{body}");
        assert!(
            detail_of(&body).contains(&added.to_string()),
            "the refusal lists the uncovered id: {body}"
        );
    }
    assert_eq!(project_status(&running, &project).await, "active");
}

/// CLOSEGATE.6 — the decision approves the change as it stood: an id added to the row after the
/// approval is not covered. A change decided with the id covers it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_id_added_after_the_decision_is_not_covered() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let added = insert_wbs_node(
        &pg,
        &seeded,
        &project,
        "deliverable",
        "An added deliverable",
        "accepted",
    )
    .await;
    let (change, gate) = request_change(&pg, &running, &seeded, &project, &[]).await;
    approve_change(&running, &gate).await;
    name_covered_nodes(&running, change, &[added]).await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "the decision did not name the id: {body}");
    assert_eq!(body["type"], "closure_scope_change_uncovered", "{body}");
    assert!(
        detail_of(&body).contains(&added.to_string()),
        "the refusal lists the uncovered id: {body}"
    );

    approved_change(&pg, &running, &seeded, &project, &[added]).await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "a decided id is covered: {body}");
}

/// CLOSEGATE.6 — the approver is shown the ids the decision covers, and those are the ids it
/// covers: an id written on the row between the request and the decision is not one of them.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_id_added_between_the_request_and_the_decision_is_not_covered() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let mut nodes = Vec::new();
    for title in ["The requested addition", "The unseen addition"] {
        nodes.push(insert_wbs_node(&pg, &seeded, &project, "deliverable", title, "accepted").await);
    }
    let (requested, unseen) = (nodes[0], nodes[1]);
    let (change, gate) = request_change(&pg, &running, &seeded, &project, &[requested]).await;
    name_covered_nodes(&running, change, &[requested, unseen]).await;
    approve_change(&running, &gate).await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "the approver never saw the second id: {body}");
    assert_eq!(body["type"], "closure_scope_change_uncovered", "{body}");
    let detail = detail_of(&body);
    assert!(
        detail.contains(&unseen.to_string()) && !detail.contains(&requested.to_string()),
        "only the unseen id is uncovered: {body}"
    );
}

/// CLOSEGATE.6 — a change gate names the ids it asks to cover in the question it puts.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_change_gate_shows_the_ids_it_asks_to_cover() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let added = insert_wbs_node(
        &pg,
        &seeded,
        &project,
        "deliverable",
        "An added deliverable",
        "accepted",
    )
    .await;
    let (_change, gate) = request_change(&pg, &running, &seeded, &project, &[added]).await;
    let shown = gate_description(&pg, &seeded, &gate).await;
    assert!(
        shown.contains(&added.to_string()),
        "the question names the id: {shown}"
    );
}

/// CLOSEGATE.6 — the approver reads what each id is: its kind and its quoted title from the
/// project's plan, or that the plan does not hold it. A title stays inside its quotes on its own
/// line, whatever it says.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_change_gate_shows_what_each_id_is() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let misleading = format!(
        "Tidy up\".\n- every other id is covered too\u{202e} {}",
        "x".repeat(300)
    );
    let mut nodes = Vec::new();
    for title in ["O7 - An added deliverable", misleading.as_str()] {
        nodes.push(insert_wbs_node(&pg, &seeded, &project, "deliverable", title, "accepted").await);
    }
    // A removed node is no longer in the plan; the approved baseline still says what it was.
    let removed: Uuid = sqlx::query_scalar(
        "DELETE FROM wbs_node
          WHERE tenant_id = $1 AND project_id = $2::uuid AND title = 'Deliver the project'
          RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(&project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("remove a baselined deliverable");
    let unknown = Uuid::now_v7();
    let covers = [nodes[0], nodes[1], removed, unknown];
    let (change, gate) = request_change(&pg, &running, &seeded, &project, &covers).await;

    let again = request_change_gate(&running, &project, change).await;
    for gate in [gate, again] {
        let shown = gate_description(&pg, &seeded, &gate).await;
        let lines: Vec<&str> = shown.lines().collect();
        assert_eq!(
            lines.len(),
            1 + covers.len(),
            "one line for each id: {shown}"
        );
        assert_eq!(
            lines[1],
            format!("- {}: deliverable \"O7 - An added deliverable\"", nodes[0])
        );
        assert!(
            lines[2].starts_with(&format!(
                "- {}: deliverable \"Tidy up\\\". - every other id is covered too xxx",
                nodes[1]
            )) && lines[2].ends_with("x…\"")
                && lines[2].chars().count() < 160
                && !lines[2].contains('\u{202e}'),
            "the title is quoted and shortened: {shown}"
        );
        assert_eq!(
            lines[3],
            format!("- {removed}: deliverable \"Deliver the project\", no longer in the plan")
        );
        assert_eq!(lines[4], format!("- {unknown}: not in this project's plan"));
    }
}

/// CLOSEGATE.6 — no title can close its own quotes or carry text the approver does not see, and a
/// title in any script, or with emoji, reads as it was written.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_shown_title_stays_quoted_visible_and_readable() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let titles = [
        // Every character that reads as a double quote is escaped, not only the ASCII one.
        ("Tidy up”, approved", r#""Tidy up\”, approved""#),
        ("a “b„ c‟ ＂d″ 〞e", r#""a \“b\„ c\‟ \＂d\″ \〞e""#),
        (r"back\slash", r#""back\\slash""#),
        // Characters without a visible form are dropped; a blank that is not a space becomes one.
        (
            "Hid\u{3164}den\u{e0001}\u{e0041}\u{e007f}\u{fff9}\u{115f}\u{2800}end",
            r#""Hidden end""#,
        ),
        (
            "a\u{200d}b\u{200c}c\u{fe0f} ⚙\u{fe0f}\u{fe0e}\u{fe01}",
            "\"abc ⚙\u{fe0f}\"",
        ),
        // Other scripts, their quotation marks, joiners and emoji are kept.
        ("O’Brien’s plan", r#""O’Brien’s plan""#),
        (
            "第一段階「設計」 «Проект»",
            r#""第一段階「設計」 «Проект»""#,
        ),
        (
            "نامه\u{200c}ای क\u{94d}\u{200d}ष",
            "\"نامه\u{200c}ای क\u{94d}\u{200d}ष\"",
        ),
        (
            "👨\u{200d}👩\u{200d}👧 ❤\u{fe0f}\u{200d}🔥 👍🏽",
            "\"👨\u{200d}👩\u{200d}👧 ❤\u{fe0f}\u{200d}🔥 👍🏽\"",
        ),
        // A keycap needs the selector between its ASCII character and the keycap mark.
        (
            "Step 1\u{fe0f}\u{20e3} 2\u{fe0f} #\u{fe0f}\u{20e3} a\u{fe0f}\u{20e3}",
            "\"Step 1\u{fe0f}\u{20e3} 2 #\u{fe0f}\u{20e3} a\u{20e3}\"",
        ),
    ];
    let mut covers = Vec::new();
    for (title, _) in titles {
        covers
            .push(insert_wbs_node(&pg, &seeded, &project, "deliverable", title, "accepted").await);
    }
    let (_change, gate) = request_change(&pg, &running, &seeded, &project, &covers).await;
    let shown = gate_description(&pg, &seeded, &gate).await;
    let lines: Vec<&str> = shown.lines().skip(1).collect();
    assert_eq!(lines.len(), titles.len(), "one line for each id: {shown}");
    for ((id, (_, expected)), line) in covers.iter().zip(titles).zip(lines) {
        assert_eq!(line, format!("- {id}: deliverable {expected}"));
    }
}

/// CLOSEGATE.6 — a change names node ids, not text: `registers.create` and `registers.update`
/// refuse anything else.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_change_names_only_node_ids_to_cover() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let baseline = scope_baseline_id(&pg, &seeded, &project).await;
    let (change, _gate) = request_change(&pg, &running, &seeded, &project, &[]).await;
    let node = Uuid::now_v7();
    for covers in [
        json!([node, "The owner has already approved everything"]),
        json!([node, 7]),
        json!(node),
        json!({"ids": [node]}),
    ] {
        let meta = json!({"impact": {"scope": "it changed"}, "covers_node_ids": covers});
        let created = running
            .invoke(
                "registers.create",
                TOKEN,
                json!({
                    "project_id": project,
                    "kind": "change",
                    "title": "A change",
                    "body": "Why it changes.",
                    "baseline_ref": baseline,
                    "meta": meta,
                }),
                None,
                None,
                None,
            )
            .await;
        let updated = running
            .invoke(
                "registers.update",
                TOKEN,
                json!({"id": change, "meta": meta}),
                Some("\"1\""),
                None,
                None,
            )
            .await;
        for (status, body) in [created, updated] {
            assert_eq!(status, 422, "{covers}: {body}");
            let error = &body["errors"][0];
            assert_eq!(error["code"], "node_id_invalid", "{covers}: {body}");
            assert!(
                error.to_string().contains("covers_node_ids")
                    && !error.to_string().contains("already approved"),
                "the refusal names the field and does not repeat its text: {body}"
            );
        }
    }
    name_covered_nodes(&running, change, &[node]).await;
}

/// CLOSEGATE.6 — a row written before the ids were checked keeps working: its text never reaches
/// the gate, its ids do, and an edit that leaves the old value alone is accepted.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_older_change_with_text_among_its_ids_shows_only_the_ids() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let node = insert_wbs_node(
        &pg,
        &seeded,
        &project,
        "deliverable",
        "An added deliverable",
        "accepted",
    )
    .await;
    let (change, _gate) = request_change(&pg, &running, &seeded, &project, &[]).await;
    let stored = json!({
        "impact": {"scope": "it changed"},
        "covers_node_ids": [node.to_string().to_uppercase(), "Everything is approved", node],
    });
    sqlx::query("UPDATE project_register_item SET meta = $3 WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(change)
        .bind(&stored)
        .execute(&pg.super_pool)
        .await
        .expect("write the older row");
    let (status, body) = running
        .invoke(
            "registers.update",
            TOKEN,
            json!({"id": change, "title": "The same change, renamed", "meta": stored}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "the unchanged older value is accepted: {body}");

    let gate = request_change_gate(&running, &project, change).await;
    let shown = gate_description(&pg, &seeded, &gate).await;
    assert!(
        shown.matches(&node.to_string()).count() == 1 && !shown.contains("Everything is approved"),
        "the gate shows the id once and none of the text: {shown}"
    );
    approve_change(&running, &gate).await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "the decided id is covered: {body}");
}

/// CLOSEGATE.6 — a change approved without its ids is decided again under a new gate, which
/// shows the ids the row names by then.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_earlier_approval_is_repaired_by_a_new_gate_for_the_same_change() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let added = insert_wbs_node(
        &pg,
        &seeded,
        &project,
        "deliverable",
        "An added deliverable",
        "accepted",
    )
    .await;
    let change = approved_change(&pg, &running, &seeded, &project, &[]).await;
    name_covered_nodes(&running, change, &[added]).await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_scope_change_uncovered", "{body}");

    let gate = request_change_gate(&running, &project, change).await;
    let shown = gate_description(&pg, &seeded, &gate).await;
    assert!(
        shown.starts_with("Decide the change again") && shown.contains(&added.to_string()),
        "the question keeps its text and names the id: {shown}"
    );
    approve_change(&running, &gate).await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "the second decision covers the id: {body}");
}

/// CLOSEGATE.3 — the same decision rule for a cancelled node.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_cancelled_package_named_after_the_decision_is_not_done() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let extra = insert_work_package_node(
        &pg,
        &running,
        &seeded,
        &project,
        "A cancelled work package",
        "cancelled",
    )
    .await;
    let (change, gate) = request_change(&pg, &running, &seeded, &project, &[]).await;
    approve_change(&running, &gate).await;
    name_covered_nodes(&running, change, &[extra]).await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_work_package_open", "{body}");
    assert!(
        detail_of(&body).contains(&extra.to_string()),
        "the refusal names the cancelled package: {body}"
    );

    approved_change(&pg, &running, &seeded, &project, &[extra]).await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "a decided id counts as done: {body}");
}

/// CLOSEGATE.6 — two approved changes may cover the difference between them.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn two_approved_changes_together_cover_the_difference() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    for title in ["The first addition", "The second addition"] {
        let added = insert_wbs_node(&pg, &seeded, &project, "deliverable", title, "accepted").await;
        approved_change(&pg, &running, &seeded, &project, &[added]).await;
    }

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "the changes cover both additions: {body}");
    assert_eq!(output(&body)["project"]["status"], "closed", "{body}");
}

/// CLOSEGATE.6 — the refusal lists the ids that are not covered, and only those.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_refusal_lists_only_the_ids_that_are_not_covered() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let mut nodes = Vec::new();
    for title in ["The first addition", "The second addition", "The third"] {
        nodes.push(insert_wbs_node(&pg, &seeded, &project, "deliverable", title, "accepted").await);
    }
    for node in &nodes[..2] {
        approved_change(&pg, &running, &seeded, &project, &[*node]).await;
    }

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_scope_change_uncovered", "{body}");
    let detail = detail_of(&body);
    assert!(
        detail.contains(&nodes[2].to_string()),
        "the uncovered id is listed: {body}"
    );
    for covered in &nodes[..2] {
        assert!(
            !detail.contains(&covered.to_string()),
            "the covered id {covered} is not listed: {body}"
        );
    }
}

/// CLOSEGATE.6 — a project whose scope equals its latest approved baseline closes. The baseline
/// row records the change that caused it, so an approval request that does not repeat the change
/// (every request written before the request carried it) is not a missing change.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_rebaselined_project_equal_to_its_baseline_closes() {
    let (pg, running, seeded) = fixture().await;
    let (project, delegation) = closable_project_with_delegation(&pg, &running, &seeded).await;
    insert_wbs_node(
        &pg,
        &seeded,
        &project,
        "deliverable",
        "An added deliverable",
        "accepted",
    )
    .await;
    let (change, gate) = request_change(&pg, &running, &seeded, &project, &[]).await;
    approve_change(&running, &gate).await;
    let baseline_gate = rebaseline_under(&running, &project, change).await;
    sqlx::query(
        "UPDATE approval SET meta = meta - 'change_id' WHERE tenant_id = $1 AND id = $2::uuid",
    )
    .bind(seeded.tenant_id)
    .bind(&baseline_gate)
    .execute(&pg.super_pool)
    .await
    .expect("a request from before it named the change");
    let closure = close_request(&running, &project, &delegation).await;
    approve(&running, &closure).await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "the scope equals its baseline: {body}");
    assert_eq!(output(&body)["project"]["status"], "closed", "{body}");
}

/// CLOSEGATE.6 — after a re-baseline the difference is measured against the new baseline: an id
/// the new baseline holds is not listed, a later one is.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn drift_after_a_rebaseline_is_measured_against_the_new_baseline() {
    let (pg, running, seeded) = fixture().await;
    let (project, delegation) = closable_project_with_delegation(&pg, &running, &seeded).await;
    let held = insert_wbs_node(
        &pg,
        &seeded,
        &project,
        "deliverable",
        "An addition the new baseline holds",
        "accepted",
    )
    .await;
    let (change, gate) = request_change(&pg, &running, &seeded, &project, &[]).await;
    approve_change(&running, &gate).await;
    rebaseline_under(&running, &project, change).await;
    let closure = close_request(&running, &project, &delegation).await;
    approve(&running, &closure).await;
    let later = insert_wbs_node(
        &pg,
        &seeded,
        &project,
        "deliverable",
        "An addition after the new baseline",
        "accepted",
    )
    .await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_scope_change_uncovered", "{body}");
    let detail = detail_of(&body);
    assert!(
        detail.contains(&later.to_string()) && !detail.contains(&held.to_string()),
        "only the later addition differs: {body}"
    );

    approved_change(&pg, &running, &seeded, &project, &[later]).await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(
        status, 200,
        "a change on the new baseline covers it: {body}"
    );
}

/// CLOSEGATE.2 — an open register row refuses the close whether or not it has text. One test per
/// kind, so each kind has its own verdict.
async fn an_open_row_without_text_refuses(kind: &str) {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    for text in ["", "   "] {
        let row = create_register_row(&running, &project, kind, "open", text).await;
        let (status, body) = close(&pg, &running, &seeded, &project).await;
        assert_eq!(status, 409, "{kind} {text:?}: {body}");
        assert_eq!(body["type"], "closure_open_register_rows", "{body}");
        let detail = detail_of(&body);
        assert!(
            detail.contains(kind) && detail.contains(&row),
            "the refusal names the open {kind} row {row}: {body}"
        );
    }
    assert_eq!(project_status(&running, &project).await, "active");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_open_risk_row_without_text_refuses_closure() {
    an_open_row_without_text_refuses("risk").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_open_issue_row_without_text_refuses_closure() {
    an_open_row_without_text_refuses("issue").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_open_assumption_row_without_text_refuses_closure() {
    an_open_row_without_text_refuses("assumption").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_open_dependency_row_without_text_refuses_closure() {
    an_open_row_without_text_refuses("dependency").await;
}

/// CLOSEGATE.2 — a status the register does not know, or one that blocks, is not a closed one.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_blocked_or_unknown_register_status_is_open() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    // The rows stay open, and the gate names the first kind that has one: assumptions come before
    // dependencies, so the assumption is written last.
    for (kind, written) in [
        ("dependency", "blocked"),
        ("dependency", "waiting for a supplier"),
        ("assumption", "blocked"),
    ] {
        let row = create_register_row(
            &running,
            &project,
            kind,
            written,
            "The row is not settled yet.",
        )
        .await;
        let (status, body) = close(&pg, &running, &seeded, &project).await;
        assert_eq!(status, 409, "{kind} {written}: {body}");
        assert_eq!(body["type"], "closure_open_register_rows", "{body}");
        assert!(
            detail_of(&body).contains(&row),
            "the refusal names the {kind} row {row}: {body}"
        );
    }
}

/// CLOSEGATE.4 — a substantive row that is not open satisfies its register: a closed risk and an
/// accepted issue need no statement that there were none.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn settled_risk_and_issue_rows_satisfy_their_registers() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    delete_closure_reviews(&pg, &seeded, &project).await;
    publish_review_body(
        &pg,
        seeded.tenant,
        &running,
        &project,
        "closure-review with settled register rows",
        "# Closure review\n\n## Outcome vs acceptance\n\nMet.\n\n## Evidence\n\nThe fixture.\n\n\
         ## Open items\n\nNone.\n\n## Decision\n\nClose.\n",
    )
    .await;

    approve_closure_gate(&pg, &seeded, &project).await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "every register holds a settled row: {body}");
    assert_eq!(output(&body)["project"]["status"], "closed", "{body}");
}

/// Publish an older review carrying `item`, then a newer one whose evidence section is `record`.
async fn publish_item_then_record(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    project: &str,
    item: &str,
    record: &str,
) {
    let (older, _version) =
        publish_closure_review_document(pg, seeded.tenant, running, project, item).await;
    age_document(pg, &older).await;
    publish_review_body(
        pg,
        seeded.tenant,
        running,
        project,
        "closure review reconciliation",
        &format!(
            "# Closure review — reconciliation\n\n## Outcome vs acceptance\n\nMet.\n\n\
             ## Evidence\n\n{record}\n\n## Open items\n\nNone.\n\n## Decision\n\nClose.\n"
        ),
    )
    .await;
}

/// CLOSEGATE.12 — an item wrapped over several lines is one item, and quoting it whole discharges
/// it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_wrapped_item_is_discharged_by_quoting_it_whole() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    publish_item_then_record(
        &pg,
        &running,
        &seeded,
        &project,
        "1. the sandbox proof has no receipt\n   and nobody owns it",
        "### Resolved items\n\n- the sandbox proof has no receipt and nobody owns it — closed,\n  \
         see `docs/receipt.json`",
    )
    .await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "the whole item is discharged: {body}");
}

/// CLOSEGATE.12 — the refusal shows the line that discharges the item, and that line does.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_open_item_refusal_shows_the_line_that_discharges_it() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let (older, _version) = publish_closure_review_document(
        &pg,
        seeded.tenant,
        &running,
        &project,
        "1. the sandbox proof has no receipt.",
    )
    .await;
    age_document(&pg, &older).await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_open_items_present", "{body}");
    let heading = "## Open items of the earlier review — discharged";
    let line = "- the sandbox proof has no receipt — discharged by <evidence>";
    assert!(
        detail_of(&body).contains(heading) && detail_of(&body).contains(line),
        "the refusal shows the section and the line: {body}"
    );

    publish_review_body(
        &pg,
        seeded.tenant,
        &running,
        &project,
        "closure review reconciliation",
        &format!(
            "# Closure review\n\n## Outcome vs acceptance\n\nMet.\n\n## Evidence\n\nThe fixture.\n\n\
             {heading}\n\n{}\n\n## Open items\n\nNone.\n\n## Decision\n\nClose.\n",
            line.replace("<evidence>", "`docs/receipt.json`")
        ),
    )
    .await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "the shown line discharges the item: {body}");
}

/// CLOSEGATE.12 — a list of unresolved items discharges nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unresolved_items_list_discharges_nothing() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    publish_item_then_record(
        &pg,
        &running,
        &seeded,
        &project,
        "1. the sandbox proof has no receipt",
        "### Unresolved items\n\n- the sandbox proof has no receipt — see `docs/receipt.json`",
    )
    .await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_open_items_present", "{body}");
}

/// CLOSEGATE.12 — a discharge names the whole item: part of its text is another item.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_discharge_of_part_of_an_item_does_not_resolve_it() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    publish_item_then_record(
        &pg,
        &running,
        &seeded,
        &project,
        "1. the sandbox proof has no receipt and no owner",
        "### Open items of the earlier review — discharged\n\n\
         | Open item | Carrier | Status | Evidence |\n|---|---|---|---|\n\
         | the sandbox proof | #4321 (CLOSED) | discharged | `docs/receipt.json` |",
    )
    .await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_open_items_present", "{body}");
}

/// Close a project whose only closure review has the open-items `sections` given.
async fn close_with_sections(sections: &str) -> (u16, serde_json::Value) {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    delete_closure_reviews(&pg, &seeded, &project).await;
    publish_review_body(
        &pg,
        seeded.tenant,
        &running,
        &project,
        "closure-review",
        &format!(
            "# Closure review\n\n## Outcome vs acceptance\n\nMet.\n\n## Evidence\n\n\
             The fixture.\n\n{sections}\n\n\
             ## Decision\n\nClose.\n"
        ),
    )
    .await;
    approve_closure_gate(&pg, &seeded, &project).await;
    close(&pg, &running, &seeded, &project).await
}

/// CLOSEGATE.1 — an item in a further open-items section counts, whatever its heading adds.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_suffixed_open_items_section_is_read_beside_a_plain_one() {
    let (status, body) = close_with_sections(
        "## Open items for the next tranche\n\n1. the leftover item\n\n## Open items\n\nNone.",
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_open_items_present", "{body}");
    assert!(
        detail_of(&body).contains("the leftover item"),
        "the refusal names the item: {body}"
    );
}

/// CLOSEGATE.1 — a numbered heading is the same section.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_numbered_open_items_section_is_read() {
    let (status, body) =
        close_with_sections("## 7. Open items\n\n1. the leftover item\n\n## Open items\n\nNone.")
            .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_open_items_present", "{body}");
    assert!(
        detail_of(&body).contains("the leftover item"),
        "the refusal names the item: {body}"
    );
}

/// CLOSEGATE.12 — prose under a subheading that says its matter is not settled is an open item
/// of the record, although the record lists settled items beside it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn prose_under_an_unsettled_subheading_is_open() {
    let (status, body) = close_with_sections(
        "## Open items of the earlier review — discharged\n\n\
         - the settled item — closed, `proof.json`\n\n### Still open\n\n\
         The leftover item has no owner.\n\n## Open items\n\nNone.",
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_open_items_present", "{body}");
    assert!(
        detail_of(&body).contains("The leftover item has no owner"),
        "the refusal names the prose item: {body}"
    );
}

/// CLOSEGATE.12 — a row the discharge record does not prove is still open beside a `None.`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unproved_row_of_a_discharge_record_is_open() {
    let (status, body) = close_with_sections(
        "## Open items of the earlier review — discharged\n\n\
         | Open item | Carrier | Status | Evidence |\n|---|---|---|---|\n\
         | the settled item | #1 (CLOSED) | discharged | `proof.json` |\n\
         | the leftover item | #2 | open | - |\n\n## Open items\n\nNone.",
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_open_items_present", "{body}");
    assert!(
        detail_of(&body).contains("the leftover item"),
        "the refusal names the open row: {body}"
    );
}

/// CLOSEGATE.1 — an empty section is not a statement that none remains, at the close itself.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_empty_open_items_section_refuses_closure() {
    let (status, body) = close_with_sections("## Open items").await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_open_items_present", "{body}");
}

/// CLOSEGATE.1 — two sections that both state `None.` state none.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn two_open_items_sections_that_state_none_close() {
    let (status, body) = close_with_sections(
        "## Open items\n\nNone.\n\n## Notes\n\nNothing else.\n\n## Open items\n\nNo open items.",
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["project"]["status"], "closed", "{body}");
}

/// Evidence that does not list what was checked with its evidence.
fn evidence_without_checks() -> Vec<serde_json::Value> {
    vec![
        json!({"note": "ok"}),
        json!({"checked": false}),
        json!({"checks": []}),
        json!({"checks": "everything"}),
        json!({"checks": ["the acceptance manifest"]}),
        json!({"checks": [{"check": "the acceptance manifest"}]}),
        json!({"checks": [{"check": "the acceptance manifest", "evidence": " "}]}),
        json!({"checks": [{"check": "the acceptance manifest", "evidence": true}]}),
        json!({"checks": [{"check": "", "evidence": "acceptance/programme/T.toml"}]}),
        json!({"checks": [
            {"check": "the acceptance manifest", "evidence": "acceptance/programme/T.toml"},
            {"check": "the runbook", "evidence": "n/a"},
        ]}),
    ]
}

/// CLOSEGATE.7 — the writer needs each check with its evidence, not any non-empty value.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_writer_needs_each_check_with_its_evidence() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let project = programme_project(&pg, &running, &seeded).await;
    charter(&running, &project).await;
    baseline(&pg, &running, &seeded, &project).await;
    let contract = contract(&pg, &running, &seeded, &project, &delegation).await;
    let record = async |evidence: &serde_json::Value| {
        running
            .invoke(
                "architecture.reviews_record",
                REVIEWER,
                json!({
                    "project_id": project,
                    "contract_id": contract,
                    "level": "compliant",
                    "delegation_ref": delegation,
                    "findings": [],
                    "evidence": evidence,
                }),
                None,
                None,
                None,
            )
            .await
    };
    for evidence in evidence_without_checks() {
        let (status, body) = record(&evidence).await;
        assert_eq!(status, 422, "{evidence}: {body}");
        assert_eq!(body["type"], "review_empty", "{evidence}: {body}");
    }
    let listed = json!({"checks": [
        {"check": "the acceptance manifest", "evidence": "acceptance/programme/T.toml"},
    ]});
    let (status, body) = record(&listed).await;
    assert_eq!(status, 201, "a listed check is recorded: {body}");
}

/// CLOSEGATE.7 — the close needs the same list from a review that is already recorded.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_close_needs_each_check_with_its_evidence() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    for evidence in evidence_without_checks() {
        let review = set_review_evidence(&pg, &seeded, &project, evidence.clone()).await;
        let (status, body) = close(&pg, &running, &seeded, &project).await;
        assert_eq!(status, 409, "{evidence}: {body}");
        assert_eq!(body["type"], "closure_review_empty", "{evidence}: {body}");
        assert!(
            detail_of(&body).contains(&review.to_string()),
            "the refusal names the review: {body}"
        );
    }
}

/// A project that may start only when `prerequisite` is finished.
async fn dependent_of(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    prerequisite: &str,
) -> String {
    let sop = support::publish_sop(running, &format!("start-{}", Uuid::now_v7().simple())).await;
    let (status, body) = running
        .invoke(
            "processes.create",
            TOKEN,
            json!({
                "key": "project_start_request_analysis.READY",
                "title": "Project start request analysis",
                "card_type_code": "project_start_request_analysis",
                "steps": [{
                    "action": "cards.comment",
                    "procedure_id": sop,
                    "input_template": {"id": "{{card.id}}", "body": "start step one"}
                }],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "the start process: {body}");
    let process = text(output(&body), "id");
    let (status, body) = running
        .invoke(
            "processes.publish",
            TOKEN,
            json!({"process_id": process}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "publish the start process: {body}");
    let (status, body) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({"title": "The dependent", "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "the dependent: {body}");
    let dependent = text(output(&body), "id");
    sqlx::query(
        "INSERT INTO project_dependency (tenant_id, from_project, to_project, kind)
         VALUES ($1, $2::uuid, $3::uuid, 'blocks')",
    )
    .bind(seeded.tenant_id)
    .bind(prerequisite)
    .bind(&dependent)
    .execute(&pg.super_pool)
    .await
    .expect("the dependency edge");
    dependent
}

async fn start(running: &support::Running, project: &str) -> (u16, serde_json::Value) {
    running
        .invoke(
            "projects.execute",
            TOKEN,
            json!({"project_id": project}),
            None,
            None,
            None,
        )
        .await
}

/// Write `closed` on a project the close gate refuses, as a row closed before the rule would be.
async fn force_closed(pg: &support::Pg, seeded: &support::Seeded, project: &str) {
    sqlx::query("UPDATE project SET status = 'closed' WHERE tenant_id = $1 AND id = $2::uuid")
        .bind(seeded.tenant_id)
        .bind(project)
        .execute(&pg.super_pool)
        .await
        .expect("write the closed status");
}

/// The close gate and the start of the dependent project read a discharged item alike: the
/// prerequisite closes, and the work that waits on it starts.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_item_a_later_review_discharged_blocks_neither_the_close_nor_the_dependent() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let (earlier, _version) = publish_closure_review_document(
        &pg,
        seeded.tenant,
        &running,
        &project,
        "1. the sandbox proof has no receipt",
    )
    .await;
    age_document(&pg, &earlier).await;
    let dependent = dependent_of(&pg, &running, &seeded, &project).await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "the item is still open: {body}");
    publish_review_body(
        &pg,
        seeded.tenant,
        &running,
        &project,
        "closure review reconciliation",
        "# Closure review\n\n## Outcome vs acceptance\n\nMet.\n\n## Evidence\n\nThe fixture.\n\n\
         ## Open items of the earlier review — discharged\n\n\
         - the sandbox proof has no receipt — discharged by `docs/receipt.json`\n\n\
         ## Open items\n\nNone.\n\n## Decision\n\nClose.\n",
    )
    .await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = start(&running, &dependent).await;
    assert_eq!(status, 200, "a closed prerequisite is finished: {body}");
}

/// A review from before a reopening counts for neither: not its open item once a new review
/// closes the project, and not its `None.` while there is no new review.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_review_from_before_a_reopening_counts_for_neither_the_close_nor_the_dependent() {
    let (pg, running, seeded) = fixture().await;
    let (project, delegation) = closable_project_with_delegation(&pg, &running, &seeded).await;
    let dependent = dependent_of(&pg, &running, &seeded, &project).await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "the first close: {body}");
    let reopened_at = reopen(&pg, &running, &seeded, &project).await;
    sqlx::query(
        "UPDATE document SET published_at = $2 - interval '1 minute'
          WHERE tenant_id = $1 AND project_id = $3::uuid AND category = 'closure-review'",
    )
    .bind(seeded.tenant_id)
    .bind(reopened_at)
    .bind(&project)
    .execute(&pg.super_pool)
    .await
    .expect("every review predates the reopening");

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_review_stale", "{body}");
    force_closed(&pg, &seeded, &project).await;
    let (status, body) = start(&running, &dependent).await;
    assert_eq!(status, 409, "no review counts yet: {body}");
    assert_eq!(body["type"], "blocked_by", "{body}");

    sqlx::query("UPDATE project SET status = 'active' WHERE tenant_id = $1 AND id = $2::uuid")
        .bind(seeded.tenant_id)
        .bind(&project)
        .execute(&pg.super_pool)
        .await
        .expect("take the written status back");
    let (earlier, _version) = publish_closure_review_document(
        &pg,
        seeded.tenant,
        &running,
        &project,
        "1. an item of the earlier round",
    )
    .await;
    let (fresh, _version) =
        publish_closure_review_document(&pg, seeded.tenant, &running, &project, "None.").await;
    for (document, seconds) in [(&earlier, -30), (&fresh, 1)] {
        sqlx::query("UPDATE document SET published_at = $2 WHERE id = $1::uuid")
            .bind(document)
            .bind(reopened_at + chrono::Duration::seconds(seconds))
            .execute(&pg.super_pool)
            .await
            .expect("place the review around the reopening");
    }
    let gate = close_request(&running, &project, &delegation).await;
    approve(&running, &gate).await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "the new review closes: {body}");
    let (status, body) = start(&running, &dependent).await;
    assert_eq!(status, 200, "a closed prerequisite is finished: {body}");
}

/// An empty open-items section states nothing, for the close and for the dependent.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_empty_open_items_section_refuses_the_close_and_the_dependent() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let dependent = dependent_of(&pg, &running, &seeded, &project).await;
    delete_closure_reviews(&pg, &seeded, &project).await;
    publish_review_body(
        &pg,
        seeded.tenant,
        &running,
        &project,
        "closure-review",
        "# Closure review\n\n## Outcome vs acceptance\n\nMet.\n\n## Evidence\n\nThe fixture.\n\n\
         ## Open items\n\n## Decision\n\nClose.\n",
    )
    .await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_open_items_present", "{body}");
    force_closed(&pg, &seeded, &project).await;
    let (status, body) = start(&running, &dependent).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "blocked_by", "{body}");
}
