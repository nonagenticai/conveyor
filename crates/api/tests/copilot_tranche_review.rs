//! The copilot ends no tranche and proposes no end of one: a tranche review is the decision of a
//! person (conveyor#4629), also when the tranche passes the exit gate (conveyor#4597).

use crate::copilot;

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
async fn the_copilot_proposes_no_end_of_a_tranche() {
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

    // The tranche passes the exit gate at the commit, so only the rule about who decides refuses.
    finish(&pg, tenant, member, seeded.user_id).await;
    let mut without_a_commit = review.clone();
    without_a_commit["evidence"] = json!({});
    for input in [review, without_a_commit] {
        model.tool_call("tranches_review", input);
        let (status, body) =
            copilot::turn(&running, "dev:alice", conversation, "close the tranche").await;
        assert_eq!(status, 201, "{body}");
        let calls = body["turn"]["meta"]["tool_calls"]
            .as_array()
            .expect("the calls of the turn");
        assert_eq!(calls.len(), 1, "{body}");
        assert_eq!(calls[0]["action"], "tranches.review", "{body}");
        let outcome = calls[0]["outcome"].as_str().expect("an outcome");
        assert!(outcome.starts_with("error:"), "{body}");
        assert!(body["proposal_id"].is_null(), "{body}");
        assert!(approvals().await.is_empty(), "nothing waits for a decision");
    }
    let state: String = sqlx::query_scalar("SELECT state FROM programme_tranche WHERE id = $1")
        .bind(tranche)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the tranche");
    assert_eq!(state, "authorised");
}
