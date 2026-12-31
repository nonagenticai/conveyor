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
    publish_closure_review(&pg, seeded.tenant, &running, &project, "None.").await;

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
         ## Registers\n\nNo risk rows; no issue rows.\n\n\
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
        "closure-review stating only the risk register",
        "# Closure review\n\n## Outcome vs acceptance\n\nMet.\n\n## Evidence\n\nThe fixture.\n\n\
         ## Registers\n\nNo risk rows.\n\n\
         ## Open items\n\nNone.\n\n## Decision\n\nClose.\n",
    )
    .await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_register_unstated", "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(detail.contains("issue"), "the refusal names issue: {body}");

    publish_closure_review(&pg, seeded.tenant, &running, &project, "None.").await;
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
