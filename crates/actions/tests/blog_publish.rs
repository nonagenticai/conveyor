//! @verify=B07.2 / @verify=B07.3 — `blog.publish` opens exactly one branch, commit and PR, never
//! merges, and adopts that PR on a second publish of the same snapshot.
//!
//! The fake GitHub records every call, so "one branch, one commit, one PR, no merge" is asserted
//! from the record; the second run asserts `adopted = true` with the same PR number and branch.

mod blog_support;
mod support;

use base64::Engine as _;
use conveyor_actions::{invoke, registry};
use serde_json::{Value, json};
use uuid::Uuid;

const PNG_1X1: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";
const SLUG: &str = "lineage-article";

async fn repository(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let secret = conveyor_store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "github.write",
        b"test-github-write-token",
        "tenant",
    )
    .await
    .expect("the write secret");
    let repo = conveyor_store::repository::create_repository_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::repository::NewRepository {
            provider: "github".to_owned(),
            url: "https://github.com/o/r".to_owned(),
            default_branch: "main".to_owned(),
            installation_ref: None,
            credential_secret_id: Some(secret.id),
        },
    )
    .await
    .expect("the repository row");
    tx.commit().await.expect("commit");
    repo.id
}

async fn document(
    pg: &support::Pg,
    seeded: &support::Seeded,
    title: &str,
    content_type: &str,
    content_base64: &str,
) -> String {
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "documents.create",
            seeded.user_id,
            json!({
                "title": title,
                "content_type": content_type,
                "content_base64": content_base64,
            }),
        ),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "documents.create refused: {} — {}",
            error.code, error.detail
        )
    });
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    outcome.body["output"]["id"]
        .as_str()
        .expect("document id")
        .to_owned()
}

fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// The reviewed file plan: the four artefacts the plan always carries.
async fn plan(pg: &support::Pg, seeded: &support::Seeded, repository_id: Uuid) -> Value {
    let html = document(
        pg,
        seeded,
        "article",
        "text/html",
        &b64(b"<!doctype html><h1>Lineage</h1>"),
    )
    .await;
    let toml = document(
        pg,
        seeded,
        "research",
        "text/plain",
        &b64(b"[[claim]]\nid = \"c1\"\n"),
    )
    .await;
    let png = document(pg, seeded, "og", "image/png", PNG_1X1).await;
    json!({
        "repository_id": repository_id,
        "base": "main",
        "slug": SLUG,
        "files": [
            {"repo_path": format!("blog/{SLUG}.html"), "document_id": html},
            {"repo_path": format!("docs/blog/research/{SLUG}.toml"), "document_id": toml},
            {"repo_path": format!("assets/og/blog-{SLUG}.png"), "document_id": png},
            {"repo_path": "docs/blog/BACKLOG.md", "backlog_edit": {
                "anchor": "## Published",
                "row": format!("| {SLUG} |"),
            }},
        ],
    })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn one_pr_no_merge() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
    let github = blog_support::GitHubStub::start().await;

    let outcome = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "blog.publish",
            seeded.user_id,
            plan(&pg, &seeded, repository_id).await,
        ),
        Default::default(),
        github.sources(),
    )
    .await
    .unwrap_or_else(|error| panic!("blog.publish refused: {} — {}", error.code, error.detail));

    assert_eq!(outcome.status, 201, "{}", outcome.body);
    let output = &outcome.body["output"];
    assert_eq!(output["adopted"], json!(false));
    assert_eq!(output["branch"], json!(format!("blog/{SLUG}")));
    assert!(output["pr_number"].as_u64().is_some());
    assert!(
        output["pr_url"]
            .as_str()
            .is_some_and(|url| url.contains("/pull/"))
    );
    let files = output["files"].as_array().expect("files");
    assert_eq!(files.len(), 4, "all four paths: {files:?}");

    // The created tree carries all four paths.
    let tree_paths = github.created_tree_paths();
    for path in [
        format!("blog/{SLUG}.html"),
        format!("docs/blog/research/{SLUG}.toml"),
        format!("assets/og/blog-{SLUG}.png"),
        "docs/blog/BACKLOG.md".to_owned(),
    ] {
        assert!(tree_paths.contains(&path), "{path} in {tree_paths:?}");
    }

    // Exactly one branch, one commit, one PR; no merge.
    assert_eq!(github.count("POST", "/git/refs"), 1, "one branch");
    assert_eq!(github.count("POST", "/git/commits"), 1, "one commit");
    assert_eq!(github.count("POST", "/pulls"), 1, "one pull request");
    assert!(github.merge_calls().is_empty(), "conveyor never merges");

    // The commit is DCO-signed by the transport identity.
    let commit = github
        .calls()
        .into_iter()
        .find(|call| call.method == "POST" && call.path.ends_with("/git/commits"))
        .expect("the commit call");
    let message = commit.body["message"].as_str().expect("the commit message");
    assert!(
        message.contains(
            "Signed-off-by: conveyor-publisher <42+conveyor-publisher@users.noreply.github.com>"
        ),
        "{message}"
    );
    assert!(message.contains(&format!(
        "snapshot: {}",
        output["snapshot_sha"].as_str().expect("snapshot")
    )));

    // The Verify line's `state=open, merged=false`: ask the real status action about the PR.
    let number = output["pr_number"].as_u64().expect("the PR number");
    let status = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "blog.pr_status",
            seeded.user_id,
            json!({"repository_id": repository_id, "pr_number": number}),
        ),
        Default::default(),
        github.sources(),
    )
    .await
    .expect("the PR status");
    assert_eq!(status.status, 200, "{}", status.body);
    assert_eq!(status.body["output"]["state"], json!("open"));
    assert_eq!(status.body["output"]["merged"], json!(false));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn second_publish_adopts_pr() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
    let github = blog_support::GitHubStub::start().await;
    let input = plan(&pg, &seeded, repository_id).await;

    let first = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.publish", seeded.user_id, input.clone()),
        Default::default(),
        github.sources(),
    )
    .await
    .expect("the first publish");
    assert_eq!(first.status, 201, "{}", first.body);
    let number = first.body["output"]["pr_number"]
        .as_u64()
        .expect("the PR number");
    let branch = first.body["output"]["branch"].clone();

    let second = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.publish", seeded.user_id, input),
        Default::default(),
        github.sources(),
    )
    .await
    .expect("the second publish adopts the PR");

    assert_eq!(second.status, 200, "{}", second.body);
    let output = &second.body["output"];
    assert_eq!(output["adopted"], json!(true));
    assert_eq!(output["pr_number"], json!(number));
    assert_eq!(output["branch"], branch);
    assert_eq!(github.open_pull_count(), 1, "still exactly one open PR");
    assert_eq!(github.count("POST", "/git/refs"), 1, "no second branch");
    assert_eq!(github.count("POST", "/git/commits"), 1, "no second commit");
    assert_eq!(github.count("POST", "/pulls"), 1, "no second PR");
}
