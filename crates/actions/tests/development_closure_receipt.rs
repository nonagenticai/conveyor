//! #1480 P1 — the closure receipt resolves its CI run and merge ancestry against GitHub.
//!
//! CR.1 `a_fabricated_run_id_is_refused`
//! CR.2 `a_merge_sha_outside_main_is_refused`
//! guard `a_resolved_run_and_merge_close`
//!
//! The GitHub API is a test stub (`support::GitHubStub`): a registered run id answers its
//! conclusion and head, an unregistered one answers 404, and every compare answers one status.
//! The close action reads the token and base from the transport (`config_with_github`), never
//! the process environment.

mod support;

use serde_json::{Value, json};
use uuid::Uuid;

const ALICE: &str = "dev:alice";
const REVIEWER: &str = support::REVIEWER;
const RUN_ID: &str = "run-1480";
const HEAD: &str = "abcdef1";
const MERGE_SHA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

async fn ok(running: &support::Running, token: &str, action: &str, input: Value) -> Value {
    let (status, body) = running.invoke(action, token, input, None, None, None).await;
    assert!(
        (200..300).contains(&status),
        "{action} refused: {status} {body}"
    );
    output(&body).clone()
}

async fn refused(
    running: &support::Running,
    token: &str,
    action: &str,
    input: Value,
) -> (u16, Value) {
    let (status, body) = running.invoke(action, token, input, None, None, None).await;
    assert!(
        (400..500).contains(&status),
        "{action} must be refused: {status} {body}"
    );
    (status, body)
}

async fn record(running: &support::Running, dev: &str, step: &str, evidence: Value) {
    ok(
        running,
        ALICE,
        "development_projects.record_step",
        json!({
            "development_project_id": dev,
            "step": step,
            "evidence": evidence,
        }),
    )
    .await;
}

async fn decide(running: &support::Running, approval_id: &str) {
    ok(
        running,
        REVIEWER,
        "approvals.decide",
        json!({"approval_id": approval_id, "decision": "approve"}),
    )
    .await;
}

struct Prepared {
    pg: support::Pg,
    github: support::GitHubStub,
    running: support::Running,
    seeded: support::Seeded,
    dev: String,
}

/// Drive one development project to the live check. The close is the caller's call, so each
/// scenario chooses whether the run exists and what the compare answers.
async fn prepared(compare: &str) -> Prepared {
    let pg = support::Pg::fresh().await;
    let github = support::GitHubStub::start(compare).await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running =
        support::Running::start_with_config(support::config_with_github(&pg, &github.base)).await;

    let created = ok(
        &running,
        ALICE,
        "development_projects.charter",
        json!({
            "title": format!("Closure receipt {}", Uuid::now_v7().simple()),
            "repo": "nonagenticai/conveyor",
            "lane": format!("issue/1480-{}", Uuid::now_v7().simple()),
            "implementer_id": seeded.user_id,
            "acceptance_command": "true",
        }),
    )
    .await;
    let dev = created["id"]
        .as_str()
        .expect("a development project id")
        .to_owned();

    record(
        &running,
        &dev,
        "branch",
        json!({"name": "issue/1480-closure-receipt-run-resolution", "base": "main"}),
    )
    .await;
    record(
        &running,
        &dev,
        "pull_request",
        json!({
            "number": 1480,
            "url": "https://github.com/nonagenticai/conveyor/pull/1480",
            "head_sha": HEAD,
        }),
    )
    .await;
    record(
        &running,
        &dev,
        "ci",
        json!({"run_id": RUN_ID, "sha": HEAD, "verdict": "green"}),
    )
    .await;

    // The review must be decided by a principal other than the implementer (Alice).
    let review = ok(
        &running,
        ALICE,
        "development_projects.review_gate",
        json!({"development_project_id": dev}),
    )
    .await;
    decide(
        &running,
        review["approval_id"]
            .as_str()
            .expect("a review approval id"),
    )
    .await;
    let merge = ok(
        &running,
        ALICE,
        "development_projects.merge_gate",
        json!({"development_project_id": dev}),
    )
    .await;
    decide(
        &running,
        merge["approval_id"].as_str().expect("a merge approval id"),
    )
    .await;

    record(&running, &dev, "merge", json!({"merge_sha": MERGE_SHA})).await;
    record(
        &running,
        &dev,
        "rollback_plan",
        json!({
            "prior_digest": "sha256:prior",
            "method": "redeploy the prior image digest",
            "tested": true,
            "evidence": ["the prior digest served /health in the rehearsal"],
            "backward_compatible": true,
        }),
    )
    .await;
    let deploy = ok(
        &running,
        ALICE,
        "development_projects.deploy_gate",
        json!({"development_project_id": dev}),
    )
    .await;
    decide(
        &running,
        deploy["approval_id"]
            .as_str()
            .expect("a deploy approval id"),
    )
    .await;
    record(
        &running,
        &dev,
        "deploy",
        json!({"digest": "sha256:serving", "migration_generation": 100}),
    )
    .await;
    record(
        &running,
        &dev,
        "live_verify",
        json!({
            "health_status": 200,
            "serving_digest": "sha256:serving",
            "acceptance_command": "true",
            "acceptance_exit": 0,
        }),
    )
    .await;

    Prepared {
        pg,
        github,
        running,
        seeded,
        dev,
    }
}

async fn closure_count(p: &Prepared) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM development_closure
          WHERE tenant_id = $1 AND development_project_id = $2",
    )
    .bind(p.seeded.tenant_id)
    .bind(Uuid::parse_str(&p.dev).expect("a development project uuid"))
    .fetch_one(&p.pg.owner)
    .await
    .expect("count the closure rows")
}

/// @verify=CR.1 — a fabricated run id is refused, and no closure is written.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_fabricated_run_id_is_refused() {
    let p = prepared("ahead").await;
    // No run is registered: the stub answers 404, as GitHub does for a fabricated id.
    let (status, body) = refused(
        &p.running,
        ALICE,
        "development_projects.close",
        json!({"development_project_id": p.dev}),
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], json!("ci_run_unresolved"), "{body}");
    assert!(
        body["detail"].as_str().unwrap_or_default().contains(RUN_ID),
        "the refusal names the run id: {body}"
    );
    assert_eq!(closure_count(&p).await, 0, "no closure is written");
}

/// @verify=CR.2 — a merge sha outside main is refused, and no closure is written.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_merge_sha_outside_main_is_refused() {
    let p = prepared("diverged").await;
    p.github.add_run(RUN_ID, "success", HEAD);
    let (status, body) = refused(
        &p.running,
        ALICE,
        "development_projects.close",
        json!({"development_project_id": p.dev}),
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], json!("merge_sha_not_in_main"), "{body}");
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains(MERGE_SHA),
        "the refusal names the merge sha: {body}"
    );
    assert_eq!(closure_count(&p).await, 0, "no closure is written");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_resolved_run_and_merge_close() {
    let p = prepared("ahead").await;
    p.github.add_run(RUN_ID, "success", HEAD);
    let closure = ok(
        &p.running,
        ALICE,
        "development_projects.close",
        json!({"development_project_id": p.dev}),
    )
    .await;
    assert_eq!(closure["ci_run_id"], json!(RUN_ID), "{closure}");
    assert_eq!(closure["merge_sha"], json!(MERGE_SHA), "{closure}");

    let resolution: Value = sqlx::query_scalar(
        "SELECT closure->'receipt_resolution' FROM development_closure
          WHERE tenant_id = $1 AND development_project_id = $2",
    )
    .bind(p.seeded.tenant_id)
    .bind(Uuid::parse_str(&p.dev).expect("a development project uuid"))
    .fetch_one(&p.pg.super_pool)
    .await
    .expect("the closure row");
    assert_eq!(resolution["run"]["id"], json!(RUN_ID), "{resolution}");
    assert_eq!(
        resolution["run"]["head_sha"],
        json!(HEAD),
        "the observed run head: {resolution}"
    );
    assert_eq!(
        resolution["ancestry"]["main"],
        json!("ahead"),
        "the observed ancestry: {resolution}"
    );
}
