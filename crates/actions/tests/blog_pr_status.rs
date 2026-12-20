//! @verify=B07.4 — `blog.pr_status` reports merge state and each check's conclusion, and an
//! unfinished check is `pending`, never `success`.

#[path = "blog_support.rs"]
mod blog_support;
#[path = "support/mod.rs"]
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

async fn repository_with_credential(
    pg: &support::Pg,
    seeded: &support::Seeded,
    credential: &[u8],
    installation_ref: Option<&str>,
) -> Uuid {
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let secret = conveyor_store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "github.read",
        credential,
        "tenant",
    )
    .await
    .expect("the credential secret");
    let repo = conveyor_store::repository::create_repository_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::repository::NewRepository {
            provider: "github".to_owned(),
            url: "https://github.com/o/r".to_owned(),
            default_branch: "main".to_owned(),
            installation_ref: installation_ref.map(str::to_owned),
            credential_secret_id: Some(secret.id),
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
    // GitHub fills `merge_commit_sha` with a test-merge SHA on an open mergeable PR; that is
    // not a merged SHA and must not be reported as one.
    github.add_open_pull_with_test_merge_sha(
        7,
        "blog/lineage-article",
        "head-sha-7",
        "test-merge-7",
    );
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
        "an open PR's test-merge SHA is never reported as the merged SHA"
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

    // A merged PR *does* report its merge SHA.
    github.add_merged_pull(9, "merge-sha-9", "head-sha-9", "blog/landed");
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

/// @verify=GA.9 — a repository App credential secret is preferred over the deployment read
/// token for `blog.pr_status`; it mints one installation token and never calls `GET /user`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn repository_credential_is_preferred_for_reads() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let credential = blog_support::app_credential_json();
    let repository_id =
        repository_with_credential(&pg, &seeded, credential.as_bytes(), Some("131797507")).await;
    let github = blog_support::GitHubStub::start().await;
    github.add_open_pull_with_test_merge_sha(7, "blog/x", "head-sha-7", "test-merge-7");
    github.set_check_runs(
        "head-sha-7",
        vec![json!({"name": "unit", "status": "completed", "conclusion": "success"})],
    );
    // github.sources() supplies a deployment read token; the repository credential wins.
    assert!(github.sources().github_read_token.is_some());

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

    let calls = github.calls();
    assert!(
        !calls
            .iter()
            .any(|call| call.method == "GET" && call.path == "/user"),
        "an App credential must never call GET /user"
    );
    assert_eq!(
        calls
            .iter()
            .filter(|call| {
                call.method == "POST" && call.path == "/app/installations/131797507/access_tokens"
            })
            .count(),
        1,
        "one installation token mint"
    );
    let pull_call = calls
        .iter()
        .find(|call| call.method == "GET" && call.path.ends_with("/pulls/7"))
        .expect("the PR read");
    assert_eq!(
        pull_call.header("authorization"),
        Some("Bearer ghs_installation_token"),
        "the repository App credential wins over the deployment read token"
    );
}
