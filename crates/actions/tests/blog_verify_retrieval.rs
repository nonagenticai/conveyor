//! @verify=B07.5 / @verify=B07.6 / @verify=B07.7 — `blog.verify_retrieval` is pinned to the merge
//! SHA, refuses an unmerged PR, treats a queued run as UNVERIFIED, and confirms retrieval end to
//! end after the run is terminal and the site chat cites the page.

mod blog_support;
mod support;

use conveyor_actions::registry;
use serde_json::{Value, json};
use uuid::Uuid;

const SLUG: &str = "lineage-article";
const PAGE_URL: &str = "https://example.test/blog/lineage-article";
const MERGE_SHA: &str = "merge-sha-M";
const HEAD_SHA: &str = "head-sha-7";
const PNG_1X1: &[u8] = &[
    0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
];

struct Fixture {
    repository_id: Uuid,
    github: blog_support::GitHubStub,
    site: blog_support::SiteStub,
}

async fn fixture(pg: &support::Pg, seeded: &support::Seeded) -> Fixture {
    fixture_with_credential(pg, seeded, None).await
}

async fn fixture_with_credential(
    pg: &support::Pg,
    seeded: &support::Seeded,
    repository_credential: Option<&[u8]>,
) -> Fixture {
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    conveyor_store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "site.token",
        b"test-site-bearer",
        "tenant",
    )
    .await
    .expect("the site bearer secret");
    let credential_secret_id = match repository_credential {
        Some(bytes) => Some(
            conveyor_store::secret::create_secret_tx(
                &mut tx,
                seeded.tenant,
                "github.read",
                bytes,
                "tenant",
            )
            .await
            .expect("the repository credential secret")
            .id,
        ),
        None => None,
    };
    let repository = conveyor_store::repository::create_repository_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::repository::NewRepository {
            provider: "github".to_owned(),
            url: "https://github.com/o/r".to_owned(),
            default_branch: "main".to_owned(),
            installation_ref: None,
            credential_secret_id,
        },
    )
    .await
    .expect("the repository row");
    tx.commit().await.expect("commit");

    let github = blog_support::GitHubStub::start().await;
    github.add_merged_pull(7, MERGE_SHA, HEAD_SHA, "blog/lineage-article");
    github.add_commit(MERGE_SHA, "tree-M");
    let article = format!("blog/{SLUG}.html");
    let research = format!("docs/blog/research/{SLUG}.toml");
    let og = format!("assets/og/blog-{SLUG}.png");
    let sitemap = format!("<urlset><url><loc>{PAGE_URL}</loc></url></urlset>");
    github.add_tree(
        "tree-M",
        &[
            (article.as_str(), b"<!doctype html><h1>Lineage</h1>"),
            (research.as_str(), b"[[claim]]\nid = \"c1\"\n"),
            (og.as_str(), PNG_1X1),
            ("dist/sitemap.xml", sitemap.as_bytes()),
        ],
    );
    let site = blog_support::SiteStub::start().await;
    Fixture {
        repository_id: repository.id,
        github,
        site,
    }
}

fn input(fixture: &Fixture, run_id: Option<&str>, chat: Option<Value>) -> Value {
    json!({
        "repository_id": fixture.repository_id,
        "pr_number": 7,
        "slug": SLUG,
        "page_url": PAGE_URL,
        "knowledge_source_id": "site-blog",
        "site_base": fixture.site.base.clone(),
        "bearer_secret": "site.token",
        "resync_run_id": run_id,
        "chat": chat,
    })
}

async fn verify(
    pg: &support::Pg,
    seeded: &support::Seeded,
    fixture: &Fixture,
    input: Value,
) -> Result<conveyor_actions::InvokeOutcome, conveyor_actions::ActionError> {
    conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.verify_retrieval", seeded.user_id, input),
        Default::default(),
        fixture.github.sources(),
    )
    .await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn reads_merge_sha() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let fixture = fixture(&pg, &seeded).await;

    let outcome = verify(&pg, &seeded, &fixture, input(&fixture, None, None))
        .await
        .expect("verify reads the merged tree");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    assert_eq!(output["merged"], json!(true));
    assert_eq!(
        output["evidence_sha"],
        json!(MERGE_SHA),
        "pinned to the merge SHA"
    );

    // It read the merge commit, not the branch head or the PR head.
    let merge_commit_path = format!("/git/commits/{MERGE_SHA}");
    let head_commit_path = format!("/git/commits/{HEAD_SHA}");
    let paths: Vec<String> = fixture
        .github
        .calls()
        .into_iter()
        .map(|call| call.path)
        .collect();
    assert!(
        paths
            .iter()
            .any(|path| path.ends_with(merge_commit_path.as_str())),
        "read the merge commit: {paths:?}"
    );
    assert!(
        !paths
            .iter()
            .any(|path| path.ends_with(head_commit_path.as_str())),
        "never read the PR head: {paths:?}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unmerged_refused_queued_unverified() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let fixture = fixture(&pg, &seeded).await;
    // A second PR that is still open with no merge SHA.
    fixture.github.add_open_pull(8, "blog/other", "head-sha-8");

    // (a) An unmerged PR is refused: merged=false and no evidence SHA.
    let mut unmerged = input(&fixture, None, None);
    unmerged["pr_number"] = json!(8);
    let error = verify(&pg, &seeded, &fixture, unmerged)
        .await
        .expect_err("an unmerged PR cannot verify");
    assert_eq!(error.status, 409);
    assert_eq!(error.code, "pr_not_merged");
    assert!(error.detail.contains("merged=false"), "{}", error.detail);

    // (b) A queued resync run is UNVERIFIED, never a pass.
    fixture.site.set_run_status("queued");
    let outcome = verify(
        &pg,
        &seeded,
        &fixture,
        input(&fixture, Some("run-queued"), None),
    )
    .await
    .expect("a queued run answers");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    assert_eq!(output["status"], json!("unverified"));
    assert_eq!(output["reason"], json!("run_pending"));
    assert_eq!(output["run"]["terminal"], json!(false));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn retrieval_confirmed_after_merge() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let fixture = fixture(&pg, &seeded).await;
    fixture.site.set_answer(json!({
        "answer": "Lineage proves one branch and one pull request.",
        "sources": [{"url": PAGE_URL}],
    }));

    // Fire step: the resync is posted and the run is recorded; the action does not poll.
    let fired = verify(&pg, &seeded, &fixture, input(&fixture, None, None))
        .await
        .expect("the fire step");
    assert_eq!(fired.status, 200, "{}", fired.body);
    let fired = &fired.body["output"];
    assert_eq!(fired["status"], json!("unverified"));
    assert_eq!(fired["reason"], json!("resync_queued"));
    assert_eq!(fired["resync"]["accepted"], json!(true));
    assert_eq!(fired["resync"]["status"], json!(202));
    assert_eq!(fired["resync"]["run_id"], json!("run-1"));
    assert_eq!(fixture.site.count("POST", "/resync"), 1, "one resync fired");
    assert_eq!(
        fixture.site.count("GET", "/resync/runs/run-1"),
        0,
        "the fire step never polls the run"
    );
    // The resync carried the service bearer and the active-tenant header.
    let resync = fixture
        .site
        .calls()
        .into_iter()
        .find(|call| call.method == "POST" && call.path.ends_with("/resync"))
        .expect("the resync call");
    assert_eq!(
        resync.header("authorization"),
        Some("Bearer test-site-bearer")
    );
    let tenant = seeded.tenant_id.to_string();
    assert_eq!(resync.header("x-active-tenant-id"), Some(tenant.as_str()));

    // Re-query: the run is terminal, the answer cites this page and states the argument.
    let chat = json!({
        "url": format!("{}/chat", fixture.site.base),
        "question": "How many pull requests does one lineage article need?",
        "argument": "one branch and one pull request",
    });
    let outcome = verify(
        &pg,
        &seeded,
        &fixture,
        input(&fixture, Some("run-1"), Some(chat)),
    )
    .await
    .expect("the re-query");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    assert_eq!(output["status"], json!("verified"), "{}", output);
    assert_eq!(output["sitemap"], json!(true));
    assert_eq!(output["run"]["terminal"], json!(true));
    assert_eq!(output["run"]["status"], json!("succeeded"));
    assert_eq!(output["citation"]["cited_this_page"], json!(true));
    assert_eq!(output["citation"]["states_argument"], json!(true));
    assert!(output["missing"].as_array().expect("missing").is_empty());
}

/// @verify=B07.6 — a verify pinned to a merge SHA GitHub no longer reports refuses
/// `merge_sha_moved` before reading the merged tree.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pinned_merge_sha_moved_is_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let fixture = fixture(&pg, &seeded).await;

    let mut moved = input(&fixture, None, None);
    moved["merge_sha"] = json!("stale-merge-sha");
    let error = verify(&pg, &seeded, &fixture, moved)
        .await
        .expect_err("a merge SHA that moved is refused");
    assert_eq!(error.status, 409, "{error:?}");
    assert_eq!(error.code, "merge_sha_moved", "{error:?}");
    assert_eq!(
        error.detail,
        format!(
            "PR #7 now reports merge SHA {MERGE_SHA}, not the pinned stale-merge-sha; \
             re-read `blog.pr_status` before verifying"
        ),
        "the refusal names both SHAs with no stray whitespace"
    );
    assert!(
        fixture
            .github
            .calls()
            .iter()
            .all(|call| !call.path.contains("/git/")),
        "no merged-tree read after the pinned SHA moved: {:?}",
        fixture.github.calls()
    );
}

/// @verify=GA.10 — `blog.verify_retrieval` prefers the repository credential over the
/// deployment read token when one is configured.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn repository_credential_is_preferred_for_reads() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let fixture = fixture_with_credential(&pg, &seeded, Some(b"repo-credential-token")).await;
    // github.sources() supplies a deployment read token; the repository credential wins.
    assert!(fixture.github.sources().github_read_token.is_some());

    let outcome = verify(&pg, &seeded, &fixture, input(&fixture, None, None))
        .await
        .expect("verify reads the merged tree with the repository credential");
    assert_eq!(outcome.status, 200, "{}", outcome.body);

    let calls = fixture.github.calls();
    let pull_call = calls
        .iter()
        .find(|call| call.method == "GET" && call.path.ends_with("/pulls/7"))
        .expect("the PR read");
    assert_eq!(
        pull_call.header("authorization"),
        Some("Bearer repo-credential-token"),
        "the repository credential wins over the deployment read token"
    );
    assert!(
        calls
            .iter()
            .all(|call| call.header("authorization") != Some("Bearer test-github-token")),
        "the deployment read token is never sent when a repository credential is configured"
    );
}
