//! #2083 P1 — a published output names the approval that decided it.
//!
//! `documents.publish` is a decision, not a click: the document may enter the public window only
//! on an approval opened for exactly this document (`document/<id>`) that resolved approved with
//! an approving decision. The approval's id is merged into `meta.gate` in the same UPDATE that
//! sets the public bit — the field `pack::outputs::Provenance` renders as the page's Gate — and
//! an unapproved publish is refused before any row changes.

mod support;

use conveyor_domain::TenantId;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

/// The action's result, wrapped or not (`HandlerOutput::created` wraps in `output`).
fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn etag(value: &Value) -> String {
    format!(
        "\"{}\"",
        value["version"].as_i64().expect("a document version")
    )
}

/// One content-complete draft (no category, so the authoring templates require nothing).
async fn draft(running: &support::Running, title: &str) -> (String, String) {
    let (status, body) = running
        .invoke(
            "documents.compose",
            TOKEN,
            json!({"title": title, "body": "# Note\n\nA governed note.\n"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let document = output(&body);
    (
        document["id"].as_str().expect("the draft id").to_owned(),
        etag(document),
    )
}

/// Insert a `documents.publish` gate for `target` in `status`.
async fn publish_gate(pg: &support::Pg, tenant: TenantId, target: &str, status: &str) -> Uuid {
    let mut tx = conveyor_store::scope::begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the approval insert");
    let new = conveyor_store::approval::NewApproval {
        run_id: None,
        card_id: None,
        project_id: None,
        eval_id: None,
        gate: "documents.publish".to_owned(),
        kind: "gate".to_owned(),
        required_decisions: 1,
        requested_by: None,
        expires_at: None,
        callback_url: None,
        correlation_id: None,
        meta: json!({"target": target}),
    };
    let approval = conveyor_store::approval::insert_approval_tx(&mut tx, tenant, &new)
        .await
        .expect("insert the publish gate");
    sqlx::query("UPDATE approval SET status = $2 WHERE id = $1")
        .bind(approval.id)
        .bind(status)
        .execute(&mut *tx)
        .await
        .expect("set the gate's status");
    tx.commit().await.expect("commit the gate");
    approval.id
}

/// A completed approving decision on `approval`: one human approve row.
async fn approve(pg: &support::Pg, tenant: TenantId, approval: Uuid) {
    let mut tx = conveyor_store::scope::begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the decision insert");
    sqlx::query(
        "INSERT INTO approval_decision (approval_id, approver_id, decision, decided_by_kind)
         VALUES ($1, $2, 'approve', 'human')",
    )
    .bind(approval)
    .bind(support::reviewer_id(pg).await)
    .execute(&mut *tx)
    .await
    .expect("insert the approving decision");
    tx.commit().await.expect("commit the decision");
}

/// @verify=GATE.1 — a publish records the approval that decided it.
#[tokio::test(flavor = "multi_thread")]
async fn publish_records_the_approval_that_decided_it() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let (id, version) = draft(&running, "A note with a decision").await;
    let target = format!("document/{id}");
    let gate = publish_gate(&pg, seeded.tenant, &target, "approved").await;
    approve(&pg, seeded.tenant, gate).await;

    let (status, published) = running
        .invoke(
            "documents.publish",
            TOKEN,
            json!({"id": id, "publish": true}),
            Some(&version),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{published}");
    let published = output(&published);
    let expected = gate.to_string();
    assert_eq!(
        published["meta"]["gate"].as_str(),
        Some(expected.as_str()),
        "the publish response carries the deciding approval's id as meta.gate: {published}"
    );
    assert!(
        published["published_at"].is_string(),
        "the row entered the public window: {published}"
    );

    // The row itself carries the gate, which is the field `pack::outputs::Provenance` renders as
    // the output page's Gate — the page's value is the row's, never the response's.
    let recorded: Option<String> =
        sqlx::query_scalar("SELECT meta->>'gate' FROM document WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(Uuid::parse_str(&id).expect("the document id"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the recorded gate");
    assert_eq!(recorded.as_deref(), Some(expected.as_str()));
}

/// @verify=GATE.2 — an unapproved publish is refused, and no document row changes.
#[tokio::test(flavor = "multi_thread")]
async fn an_unapproved_publish_is_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let (id, version) = draft(&running, "A note with no decision").await;
    let target = format!("document/{id}");
    // A request is not a decision: the gate is open (pending), so the publish needs a completed
    // approving decision and has none.
    let pending = publish_gate(&pg, seeded.tenant, &target, "pending").await;

    let (status, refused) = running
        .invoke(
            "documents.publish",
            TOKEN,
            json!({"id": id, "publish": true}),
            Some(&version),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "approval_required", "{refused}");
    let detail = refused["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains(&id) && detail.contains(&target),
        "the refusal names the document and the missing approval: {refused}"
    );

    // No document row changes: still a draft, still unpublished, at the same version, and no
    // gate was invented. The pending approval is untouched too.
    let (published_at, publishable, version_after, gate): (
        Option<chrono::DateTime<chrono::Utc>>,
        bool,
        i64,
        Option<String>,
    ) = sqlx::query_as(
        "SELECT published_at, publishable, version, meta->>'gate'
           FROM document WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&id).expect("the document id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the unchanged row");
    assert!(
        published_at.is_none(),
        "a refused publish never makes the row public"
    );
    assert!(
        !publishable,
        "a refused publish leaves the public bit clear"
    );
    assert_eq!(
        format!("\"{version_after}\""),
        version,
        "a refused publish does not move the row's version"
    );
    assert_eq!(gate, None, "a refused publish invents no gate");
    let still_pending: String =
        sqlx::query_scalar("SELECT status FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(pending)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the pending gate");
    assert_eq!(still_pending, "pending");
}
