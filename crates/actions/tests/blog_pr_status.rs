//! @verify=B07.4 — `blog.pr_status` reports merge state and each check's conclusion, and an
//! unfinished check is `pending`, never `success`.

mod blog_support;
mod support;

use conveyor_actions::registry;
use serde_json::json;
use uuid::Uuid;

async fn repository(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let repo = conveyor_store::repository::create_repository_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::repository::NewRepository {
            provider: "github".to_owned(),
            url: "https://github.com/o/r".to_owned(),
            default_branch: "main".to_owned(),
            installation_ref: None,
            credential_secret_id: None,
        },
    )
    .await
    .expect("the repository row");
    tx.commit().await.expect("commit");
    repo.id
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pending_check_not_success() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
    let github = blog_support::GitHubStub::start().await;
    github.add_open_pull(7, "blog/lineage-article", "head-sha-7");
    github.set_check_runs(
        "head-sha-7",
        vec![
            json!({"name": "unit", "status": "completed", "conclusion": "success"}),
            json!({"name": "make verify", "status": "in_progress", "conclusion": null}),
        ],
    );

    let outcome = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "blog.pr_status",
            seeded.user_id,
            json!({"repository_id": repository_id, "pr_number": 7}),
        ),
        Default::default(),
        github.sources(),
    )
    .await
    .unwrap_or_else(|error| panic!("blog.pr_status refused: {} — {}", error.code, error.detail));

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    assert_eq!(output["state"], json!("open"));
    assert_eq!(output["merged"], json!(false));
    assert_eq!(
        output["merged_sha"],
        json!(null),
        "an open PR has no merge SHA"
    );
    assert_eq!(output["head_sha"], json!("head-sha-7"));
    let checks = output["checks"].as_array().expect("checks");
    assert_eq!(checks.len(), 2);
    let pending = checks
        .iter()
        .find(|check| check["name"] == "make verify")
        .expect("the build check");
    assert_eq!(
        pending["conclusion"],
        json!("pending"),
        "an unfinished check is pending, never success"
    );
    assert_eq!(output["pending"], json!(true));
    // The check read was made against the head SHA, not the PR number.
    assert_eq!(github.count("GET", "/commits/head-sha-7/check-runs"), 1);
}

/// A companion to B07.4 (untagged): GitHub fills `merge_commit_sha` with a test-merge SHA on an
/// open mergeable PR. That value is not a merged SHA and must only appear when `merged=true`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn open_pr_test_merge_sha_is_not_a_merged_sha() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
    let github = blog_support::GitHubStub::start().await;
    github.add_open_pull_with_test_merge_sha(
        7,
        "blog/lineage-article",
        "head-sha-7",
        "test-merge-7",
    );
    github.add_merged_pull(9, "merge-sha-9", "head-sha-9", "blog/landed");

    let open = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "blog.pr_status",
            seeded.user_id,
            json!({"repository_id": repository_id, "pr_number": 7}),
        ),
        Default::default(),
        github.sources(),
    )
    .await
    .expect("the open PR status");
    let open = &open.body["output"];
    assert_eq!(open["merged"], json!(false));
    assert_eq!(
        open["merged_sha"],
        json!(null),
        "an open PR's test-merge SHA is never reported as the merged SHA"
    );

    let merged = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "blog.pr_status",
            seeded.user_id,
            json!({"repository_id": repository_id, "pr_number": 9}),
        ),
        Default::default(),
        github.sources(),
    )
    .await
    .expect("the merged PR status");
    let merged = &merged.body["output"];
    assert_eq!(merged["merged"], json!(true));
    assert_eq!(merged["merged_sha"], json!("merge-sha-9"));
}
