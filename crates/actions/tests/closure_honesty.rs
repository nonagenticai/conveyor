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

/// Insert a change register row tied to the project's scope baseline, with the fixed
/// `meta.covers_node_ids` field naming `covers` (Part 3 ruling 2026-12-31).
async fn insert_change_row(
    pg: &support::Pg,
    seeded: &support::Seeded,
    project: &str,
    code: &str,
    status: &str,
    covers: &[Uuid],
) -> Uuid {
    let baseline = scope_baseline_id(pg, seeded, project).await;
    let covers: Vec<String> = covers.iter().map(|id| id.to_string()).collect();
    sqlx::query_scalar(
        "INSERT INTO project_register_item
             (tenant_id, project_id, kind, code, title, body, status, baseline_ref, meta)
         VALUES ($1, $2::uuid, 'change', $3, 'An approved change',
                 'The change covers the named nodes.', $4, $5, $6)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(code)
    .bind(status)
    .bind(baseline)
    .bind(json!({
        "impact": {"scope": "the scope changed"},
        "covers_node_ids": covers,
    }))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the change row")
}

/// A closable project under an already-created standing delegation (the P0 definition project
/// is created once per tenant).
async fn closable_with_delegation(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    delegation: &str,
) -> String {
    let project = programme_project(pg, running, seeded).await;
    charter(running, &project).await;
    baseline(pg, running, seeded, &project).await;
    let contract_id = contract(pg, running, seeded, &project, delegation).await;
    review(running, &project, &contract_id, delegation).await;
    satisfy_mandatory_set(pg, running, seeded, &project, None).await;
    satisfy_closure_completeness(pg, seeded, &project).await;
    let gate = close_request(running, &project, delegation).await;
    approve(running, &gate).await;
    project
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
    insert_change_row(
        &pg,
        &seeded,
        &project,
        "CHG-DEL",
        "approved",
        &[deliverable],
    )
    .await;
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
    insert_change_row(&pg, &seeded, &project, "CHG-WP", "approved", &[wp]).await;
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

/// @verify=CLOSEGATE.6 — an approved change (or a newer approved baseline naming the change)
/// must cover the scope difference; the close lists the ids that are not covered, and a project
/// whose scope equals its approved baseline closes without any change.
///
/// H5 — strict full-node-id cover: approved change `meta.covers_node_ids`, or a newer scope
/// baseline approved by someone other than its requester whose approval request names the
/// change and whose snapshot contains the current scope.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_open_change_does_not_count_as_change_control() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;

    // Scope equal to the approved baseline: closes with no change row.
    let equal = closable_with_delegation(&pg, &running, &seeded, &delegation).await;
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

    // Scope differs and no approved change names the differing node: refused, listing the id.
    let project = closable_with_delegation(&pg, &running, &seeded, &delegation).await;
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
    assert_eq!(project_status(&running, &project).await, "active");

    // An open change naming the id does not count.
    let change = insert_change_row(&pg, &seeded, &project, "CHG-OPEN", "open", &[added]).await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "an open change does not count: {body}");
    assert_eq!(body["type"], "closure_scope_change_uncovered", "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains(&added.to_string()),
        "the refusal still lists the uncovered id: {body}"
    );

    // Approved and naming the id: compliant way (a) closes.
    sqlx::query(
        "UPDATE project_register_item SET status = 'approved' WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(change)
    .execute(&pg.super_pool)
    .await
    .expect("approve the change row");
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(
        status, 200,
        "an approved change naming the id closes: {body}"
    );
    assert_eq!(output(&body)["project"]["status"], "closed", "{body}");

    // Compliant way (b): a newer scope baseline, approved by someone other than its requester,
    // whose snapshot contains the current scope and whose approval request names the change.
    let way_b = closable_with_delegation(&pg, &running, &seeded, &delegation).await;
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

    let rebaseline_change: Uuid = sqlx::query_scalar(
        "INSERT INTO project_register_item
             (tenant_id, project_id, kind, code, title, body, status, baseline_ref, meta)
         SELECT tenant_id, project_id, 'change', 'CHG-BASE', 'Re-baseline after the change',
                'The scope adds a deliverable.', 'approved', id,
                '{\"impact\": {\"scope\": \"a deliverable was added\"}}'::jsonb
           FROM project_baseline
          WHERE tenant_id = $1 AND project_id = $2::uuid AND kind = 'scope'
            AND approved_by IS NOT NULL
          ORDER BY taken_at DESC, id DESC LIMIT 1
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(&way_b)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the re-baseline change");
    sqlx::query(
        "INSERT INTO approval (tenant_id, project_id, gate, kind, status, requested_by, meta)
         VALUES ($1, $2::uuid, 'change', 'pm', 'approved', $3, $4)",
    )
    .bind(seeded.tenant_id)
    .bind(&way_b)
    .bind(seeded.user_id)
    .bind(json!({"change_id": rebaseline_change.to_string()}))
    .execute(&pg.super_pool)
    .await
    .expect("insert the approved change gate");
    let (status, body) = running
        .invoke(
            "projects.baseline",
            TOKEN,
            json!({
                "project_id": way_b,
                "baseline_kind": "scope",
                "wbs": [],
                "change_id": rebaseline_change,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let baseline_gate = text(output(&body), "approval_id");
    approve(&running, &baseline_gate).await;
    // The newer baseline makes the old closure gate stale: re-request and approve a fresh one.
    let fresh = close_request(&running, &way_b, &delegation).await;
    approve(&running, &fresh).await;

    // The approval request must name the change that caused the re-baseline.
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
/// H6 — only an empty review is refused; enforced at the close and at the writer.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_compliance_review_without_findings_refuses_closure() {
    let (pg, running, seeded) = fixture().await;

    // The writer refuses an empty review at record time.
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
                "delegation_ref": delegation.clone(),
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

    let project = closable_with_delegation(&pg, &running, &seeded, &delegation).await;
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
