//! A copilot proposal to end a tranche is judged by the exit gate, as `approvals.request` is
//! (conveyor#4597): what does not pass becomes an answer with the reasons and no proposal, and what
//! passes carries the engine's mark, without which the review accepts no approval.

use crate::copilot;

use conveyor_actions::spine::REVIEW_REQUEST_JUDGED;
use serde_json::{Value, json};
use uuid::Uuid;

const SNAPSHOT_SHA: &str = "0123456789abcdef0123456789abcdef01234567";

async fn insert(pg: &copilot::support::Pg, sql: &'static str, tenant: Uuid, parent: Uuid) -> Uuid {
    sqlx::query_scalar(sql)
        .bind(tenant)
        .bind(parent)
        .fetch_one(&pg.super_pool)
        .await
        .expect("insert the fixture row")
}

/// Record the member as finished at [`SNAPSHOT_SHA`]: closed on a decided gate, and the commit
/// merged into the default branch of its repository.
async fn finish(pg: &copilot::support::Pg, tenant: Uuid, member: Uuid, user: Uuid) {
    let gate = insert(
        pg,
        "INSERT INTO approval (tenant_id, project_id, gate, kind, status)
         VALUES ($1, $2, 'closure', 'gate', 'approved') RETURNING id",
        tenant,
        member,
    )
    .await;
    sqlx::query(
        "INSERT INTO approval_decision
             (tenant_id, approval_id, approver_id, decision, decided_by_kind)
         VALUES ($1, $2, $3, 'approve', 'human')",
    )
    .bind(tenant)
    .bind(gate)
    .bind(user)
    .execute(&pg.super_pool)
    .await
    .expect("decide the closure gate");
    insert(
        pg,
        "UPDATE project SET status = 'closed' WHERE tenant_id = $1 AND id = $2 RETURNING id",
        tenant,
        member,
    )
    .await;
    let repository = insert(
        pg,
        "WITH repo AS (
             INSERT INTO repository (tenant_id, url)
             VALUES ($1, 'https://github.invalid/conveyor/copilot-exit') RETURNING id)
         INSERT INTO project_repository (tenant_id, project_id, repository_id)
         SELECT $1, $2, id FROM repo RETURNING repository_id",
        tenant,
        member,
    )
    .await;
    sqlx::query(
        "INSERT INTO github_merge_fact
             (tenant_id, repository_id, pull_number, merge_sha, head_sha, base_ref, merged_at)
         VALUES ($1, $2, 1, $3, $3, 'main', '2100-01-01T00:00:00Z')",
    )
    .bind(tenant)
    .bind(repository)
    .bind(SNAPSHOT_SHA)
    .execute(&pg.super_pool)
    .await
    .expect("insert the merge fact");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_proposal_to_end_a_tranche_is_judged_by_the_exit_gate() {
    let pg = copilot::support::Pg::fresh().await;
    let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;
    let tenant = seeded.tenant_id;
    // Under the `assist` ceiling a write becomes a proposal; without one the copilot would call the
    // review itself, which an approval guards.
    let subject: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, autonomy_ceiling)
         VALUES ($1, 'SUBJECT', 'Subject', 'assist') RETURNING id",
    )
    .bind(tenant)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the conversation's project");
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            "/api/copilot/conversations",
            Some("dev:alice"),
            &[],
            Some(json!({"title": "End a tranche", "subject_kind": "project",
                        "subject_id": subject})),
        )
        .await;
    assert_eq!(status, 201, "create the conversation: {body}");
    let conversation: Uuid =
        serde_json::from_value(body["id"].clone()).expect("the conversation id");
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name) VALUES ($1, 'Copilot programme') RETURNING id",
    )
    .bind(tenant)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the programme");
    let tranche = insert(
        &pg,
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, state)
         VALUES ($1, $2, 0, 'authorised') RETURNING id",
        tenant,
        programme,
    )
    .await;
    let member = insert(
        &pg,
        "INSERT INTO project (tenant_id, key, name, status, programme_id, tranche_id)
         SELECT $1, 'MEMBER', 'Member', 'active', programme_id, id
           FROM programme_tranche WHERE tenant_id = $1 AND id = $2 RETURNING id",
        tenant,
        tranche,
    )
    .await;
    let review = json!({
        "id": tranche,
        "decision": "close",
        "delegation_ref": Uuid::now_v7(),
        "document_id": Uuid::now_v7(),
        "evidence": {"snapshot_sha": SNAPSHOT_SHA},
    });
    let approvals = async || -> Vec<Value> {
        sqlx::query_scalar("SELECT meta FROM approval WHERE tenant_id = $1 AND gate = $2")
            .bind(tenant)
            .bind("tranches.review")
            .fetch_all(&pg.super_pool)
            .await
            .expect("read the proposals")
    };

    // The member is open: a normal answer with the gate's reasons, and nothing to decide.
    finish(&pg, tenant, member, seeded.user_id).await;
    insert(
        &pg,
        "UPDATE project SET status = 'active' WHERE tenant_id = $1 AND id = $2 RETURNING id",
        tenant,
        member,
    )
    .await;
    model.tool_call("tranches_review", review.clone());
    let (status, body) =
        copilot::turn(&running, "dev:alice", conversation, "close the tranche").await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["turn"]["meta"]["status"], "refused", "{body}");
    let answer = body["turn"]["body"].as_str().expect("the answer");
    assert!(
        answer.contains("MEMBER: the project is active, not closed"),
        "{answer}"
    );
    assert!(body["proposal_id"].is_null(), "{body}");
    assert!(approvals().await.is_empty());

    // Closed again: one proposal, with the engine's mark and the line about the commit.
    insert(
        &pg,
        "UPDATE project SET status = 'closed' WHERE tenant_id = $1 AND id = $2 RETURNING id",
        tenant,
        member,
    )
    .await;
    model.tool_call("tranches_review", review);
    let (status, body) = copilot::turn(&running, "dev:alice", conversation, "try again").await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["turn"]["meta"]["status"], "proposed", "{body}");
    let proposals = approvals().await;
    assert_eq!(proposals.len(), 1, "{proposals:?}");
    assert_eq!(
        proposals[0][REVIEW_REQUEST_JUDGED]["snapshot_sha"], SNAPSHOT_SHA,
        "{proposals:?}"
    );
    let line = proposals[0]["description"].as_str().expect("a description");
    assert!(line.starts_with("Judged at commit 0123456789"), "{line}");
}

/// A proposal to end a tranche that names no commit is answered as a normal refusal, not as an
/// internal error (rule 9: the person sees the reason as a normal answer).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_proposal_to_end_a_tranche_without_a_commit_is_refused_not_internal() {
    let pg = copilot::support::Pg::fresh().await;
    let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;
    let tenant = seeded.tenant_id;
    let subject: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, autonomy_ceiling)
         VALUES ($1, 'SUBJECT', 'Subject', 'assist') RETURNING id",
    )
    .bind(tenant)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the conversation's project");
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            "/api/copilot/conversations",
            Some("dev:alice"),
            &[],
            Some(
                json!({"title": "End a tranche without a commit", "subject_kind": "project",
                        "subject_id": subject}),
            ),
        )
        .await;
    assert_eq!(status, 201, "create the conversation: {body}");
    let conversation: Uuid =
        serde_json::from_value(body["id"].clone()).expect("the conversation id");
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name) VALUES ($1, 'Copilot programme') RETURNING id",
    )
    .bind(tenant)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the programme");
    let tranche = insert(
        &pg,
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, state)
         VALUES ($1, $2, 0, 'authorised') RETURNING id",
        tenant,
        programme,
    )
    .await;
    let review = json!({
        "id": tranche,
        "decision": "close",
        "delegation_ref": Uuid::now_v7(),
        "document_id": Uuid::now_v7(),
        "evidence": {},
    });
    model.tool_call("tranches_review", review);
    let (status, body) =
        copilot::turn(&running, "dev:alice", conversation, "close the tranche").await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["turn"]["meta"]["status"], "refused", "{body}");
    let answer = body["turn"]["body"].as_str().expect("the answer");
    assert!(answer.contains("must name the revision"), "{answer}");
    assert!(answer.contains("snapshot_sha"), "{answer}");
    assert!(body["proposal_id"].is_null(), "{body}");
    let proposals: Vec<Value> =
        sqlx::query_scalar("SELECT meta FROM approval WHERE tenant_id = $1 AND gate = $2")
            .bind(tenant)
            .bind("tranches.review")
            .fetch_all(&pg.super_pool)
            .await
            .expect("read the proposals");
    assert!(proposals.is_empty());
}
