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

/// The dossier the publish plan carries and the review certifies: one claim and an artefact that
/// resolves to it by text, so the article's `evidence` beat can join to it.
const DOSSIER_TOML: &str = r#"
[meta]
slug = "lineage-article"
title = "Lineage article"

[[source]]
id = "src-1"
kind = "primary"

[[source.claim]]
text = "A bounded queue sets the pace of the line."

[[artefact]]
claim = "A bounded queue sets the pace of the line."
kind = "repo_path"
ref = "crates/queue.rs@abc123"
date = "2026-12-01"
"#;

/// The rendered article whose `evidence` beat states a claim the dossier carries.
const ARTICLE_HTML: &str = "<!doctype html><main><section class=\"block\" id=\"evidence\"><p>A \
     bounded queue sets the pace of the line.</p></section></main>";

/// Merge the plan's dossier and certify a pass over its exact bytes, so `blog.publish` has the
/// passing review R09.8 requires. Returns the canonical dossier TOML the plan must carry.
async fn certified_dossier(pg: &support::Pg, seeded: &support::Seeded) -> String {
    let merged = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "blog.dossier_merge",
            seeded.user_id,
            json!({"documents": [{"toml": DOSSIER_TOML}]}),
        ),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "blog.dossier_merge refused: {} — {}",
            error.code, error.detail
        )
    });
    assert_eq!(merged.status, 201, "{}", merged.body);
    let toml = merged.body["output"]["dossier"]["toml"]
        .as_str()
        .expect("the merged dossier TOML")
        .to_owned();

    let certified = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "blog.review_certify",
            seeded.user_id,
            json!({
                "writer_run": Uuid::now_v7().to_string(),
                "verifier_run": Uuid::now_v7().to_string(),
                "verdict": {
                    "row": "transfer",
                    "verdict": "pass",
                    "quote": "the boundary is named",
                    "reason": "the transfer section states what does not transfer"
                },
                "convergence": {"ok": true, "failing": [], "resolved": 1},
                "dossier_toml": toml,
            }),
        ),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "blog.review_certify refused: {} — {}",
            error.code, error.detail
        )
    });
    assert_eq!(certified.status, 200, "{}", certified.body);
    toml
}

/// The reviewed file plan: the four artefacts the plan always carries.
async fn plan(pg: &support::Pg, seeded: &support::Seeded, repository_id: Uuid) -> Value {
    let html = document(
        pg,
        seeded,
        "article",
        "text/html",
        &b64(ARTICLE_HTML.as_bytes()),
    )
    .await;
    let dossier_toml = certified_dossier(pg, seeded).await;
    let toml = document(
        pg,
        seeded,
        "research",
        "text/plain",
        &b64(dossier_toml.as_bytes()),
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

/// A four-artefact plan plus one path outside the allowed set (R10.2).
async fn plan_with_out_of_set_path(
    pg: &support::Pg,
    seeded: &support::Seeded,
    repository_id: Uuid,
) -> Value {
    let stray = document(pg, seeded, "stray", "text/plain", &b64(b"not an artefact")).await;
    let mut input = plan(pg, seeded, repository_id).await;
    input["files"]
        .as_array_mut()
        .expect("files")
        .push(json!({"repo_path": "secrets/leak.txt", "document_id": stray}));
    input
}

/// @verify=R10.2 — a plan naming a path outside the artefacts plus the figure set is refused.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn plan_outside_artefacts_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
    let github = blog_support::GitHubStub::start().await;

    let refused = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "blog.publish",
            seeded.user_id,
            plan_with_out_of_set_path(&pg, &seeded, repository_id).await,
        ),
        Default::default(),
        github.sources(),
    )
    .await
    .expect_err("a path outside the plan is refused");

    assert_eq!(refused.status, 422, "{refused:?}");
    assert!(
        refused.errors.iter().any(|error| {
            error.field.ends_with(".repo_path")
                && error.code == "invalid_path"
                && error.detail.contains("secrets/leak.txt")
        }),
        "the refusal names the out-of-set path with the existing code: {refused:?}"
    );
    assert!(
        github.calls().is_empty(),
        "the plan is refused before any transport call: {:?}",
        github.calls()
    );
}

/// @verify=R10.3 — a compliant plan of the four artefacts and two figure files is accepted.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn compliant_plan_accepted() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
    let github = blog_support::GitHubStub::start().await;

    // R02's committed source-and-render pair: both are part of the allowed figure set.
    let source = document(
        &pg,
        &seeded,
        "figure source",
        "text/plain",
        &b64(b"graph TD; A-->B;"),
    )
    .await;
    let render = document(
        &pg,
        &seeded,
        "figure render",
        "text/plain",
        &b64(b"<svg></svg>"),
    )
    .await;
    let source_path = format!("docs/blog/figures/{SLUG}/diagram.txt");
    let render_path = format!("assets/blog/figures/{SLUG}/diagram.svg");
    let mut input = plan(&pg, &seeded, repository_id).await;
    {
        let files = input["files"].as_array_mut().expect("files");
        files.push(json!({"repo_path": source_path, "document_id": source}));
        files.push(json!({"repo_path": render_path, "document_id": render}));
    }

    let outcome = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.publish", seeded.user_id, input),
        Default::default(),
        github.sources(),
    )
    .await
    .unwrap_or_else(|error| panic!("blog.publish refused: {} — {}", error.code, error.detail));

    assert_eq!(outcome.status, 201, "{}", outcome.body);
    let tree_paths = github.created_tree_paths();
    for path in [&source_path, &render_path] {
        assert!(
            tree_paths.contains(path),
            "the figure path reaches the tree: {path} in {tree_paths:?}"
        );
    }
    assert_eq!(
        github.count("POST", "/pulls"),
        1,
        "the transport was reached"
    );
}

/// @verify=R10.4 — the refusal precedes the transport: no branch ref, commit or PR exists.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn refusal_precedes_transport() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
    let github = blog_support::GitHubStub::start().await;

    let refused = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "blog.publish",
            seeded.user_id,
            plan_with_out_of_set_path(&pg, &seeded, repository_id).await,
        ),
        Default::default(),
        github.sources(),
    )
    .await
    .expect_err("a path outside the plan is refused");
    assert_eq!(refused.status, 422, "{refused:?}");

    // Refusal is proven by absence: no branch ref, no commit, no pull request, no call at all.
    assert_eq!(github.count("POST", "/git/refs"), 0, "no branch ref");
    assert_eq!(github.count("POST", "/git/commits"), 0, "no commit");
    assert_eq!(github.count("POST", "/pulls"), 0, "no pull request");
    assert!(
        github.calls().is_empty(),
        "no transport call precedes the refusal: {:?}",
        github.calls()
    );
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
