//! @verify=B07.2 / @verify=B07.3 — `blog.publish` opens exactly one branch, commit and PR, never
//! merges, and adopts that PR on a second publish of the same snapshot.
//!
//! The fake GitHub records every call, so "one branch, one commit, one PR, no merge" is asserted
//! from the record; the second run asserts `adopted = true` with the same PR number and branch.

use crate::blog_support;
use crate::support;

use base64::Engine as _;
use conveyor_actions::{invoke, registry};
use serde_json::{Value, json};
use uuid::Uuid;

const PNG_1X1: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";
const SLUG: &str = "lineage-article";
const KNOWLEDGE_TENANT_ID: &str = "22222222-2222-4222-8222-222222222222";

async fn repository(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    repository_with_credential(pg, seeded, b"test-github-write-token", None).await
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
        "github.write",
        credential,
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
            installation_ref: installation_ref.map(str::to_owned),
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
const ARTICLE_BODY: &str = "<!doctype html><main><section class=\"block\" id=\"evidence\"><p>A \
     bounded queue sets the pace of the line.</p></section></main>";
const ARTICLE_HTML: &str = "<!--build\n\
    published: 2026-12-21\n\
    updated: 2026-12-21\n\
    -->\n\
    <!doctype html><main><section class=\"block\" id=\"evidence\"><p>A \
     bounded queue sets the pace of the line.</p></section></main>";

/// Merge the given dossier TOML and certify a pass over its exact bytes, so `blog.publish` has the
/// passing review R09.8 requires. Returns the canonical dossier TOML the plan must carry.
async fn certified_dossier_toml(
    pg: &support::Pg,
    seeded: &support::Seeded,
    source_toml: &str,
) -> String {
    let merged = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "blog.dossier_merge",
            seeded.user_id,
            json!({"documents": [{"toml": source_toml}]}),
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

/// Merge and certify the default dossier fixture.
async fn certified_dossier(pg: &support::Pg, seeded: &support::Seeded) -> String {
    certified_dossier_toml(pg, seeded, DOSSIER_TOML).await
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

/// @verify=GA.8 — a PAT credential keeps the existing `/user` DCO identity and one-PR path.
/// @verify=contentwp2.7 — the blog publish pattern stays unchanged beside the content core.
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
    assert_eq!(
        github.count("POST", "/access_tokens"),
        0,
        "a PAT mints no token"
    );
    assert!(
        !github
            .calls()
            .iter()
            .any(|call| call.method == "GET" && call.path == "/app"),
        "a PAT never calls GET /app"
    );
    assert_eq!(
        github.count("GET", "/user"),
        1,
        "a PAT resolves identity via /user"
    );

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

/// @verify=GA.7 — an App credential secret mints one installation token, signs the commit with
/// the App bot identity and never calls `GET /user`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn app_credential_publish_uses_bot_identity() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let credential = blog_support::app_credential_json();
    let repository_id =
        repository_with_credential(&pg, &seeded, credential.as_bytes(), Some("131797507")).await;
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

    let calls = github.calls();
    assert!(
        !calls
            .iter()
            .any(|call| call.method == "GET" && call.path == "/user"),
        "an App credential must never call GET /user: {:?}",
        calls.iter().map(|call| &call.path).collect::<Vec<_>>()
    );

    let mints: Vec<_> = calls
        .iter()
        .filter(|call| {
            call.method == "POST" && call.path == "/app/installations/131797507/access_tokens"
        })
        .collect();
    assert_eq!(mints.len(), 1, "the installation token is minted once");
    let mint_auth = mints[0]
        .header("authorization")
        .expect("mint carries the App JWT");
    let mint_jwt = mint_auth.trim_start_matches("Bearer ");
    let payload = mint_jwt.split('.').nth(1).expect("JWT payload");
    let claims: Value = serde_json::from_slice(
        &base64::engine::general_purpose::URL_SAFE_NO_PAD
            .decode(payload)
            .expect("payload base64"),
    )
    .expect("payload JSON");
    assert_eq!(claims["iss"], json!("2333879"));

    let commit = calls
        .iter()
        .find(|call| call.method == "POST" && call.path.ends_with("/git/commits"))
        .expect("the commit call");
    let message = commit.body["message"].as_str().expect("the commit message");
    assert!(
        message.contains(
            "Signed-off-by: code-graph-helper-app[bot] <245520411+code-graph-helper-app[bot]@users.noreply.github.com>"
        ),
        "{message}"
    );
    assert_eq!(
        commit.header("authorization"),
        Some("Bearer ghs_installation_token"),
        "Git Data calls use the minted installation token"
    );
    assert_eq!(
        github.count("POST", "/git/refs"),
        1,
        "one branch, one commit, one PR"
    );
    assert_eq!(github.count("POST", "/git/commits"), 1);
    assert_eq!(github.count("POST", "/pulls"), 1);
    assert!(github.merge_calls().is_empty(), "conveyor never merges");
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

/// The reviewed file plan carrying `article_html` as its article document.
async fn plan_with_article(
    pg: &support::Pg,
    seeded: &support::Seeded,
    repository_id: Uuid,
    article_html: &str,
) -> Value {
    let html = document(
        pg,
        seeded,
        "article",
        "text/html",
        &b64(article_html.as_bytes()),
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

const REGISTER_PATH: &str = "docs/blog/research-questions.md";
const REGISTER_BASE: &str = "# Research questions\n\n\
    RQ-1 — Determinism pays\n\n\
    status: open\n\
    articles: —\n\n\
    RQ-2 — The frameworks transfer\n\n\
    status: open\n\
    articles: —\n";
const ARTICLE_WITH_RQS: &str = "<!--build\n\
    published: 2026-12-21\n\
    rqs: RQ-1:supports\n\
    evidence: measured\n\
    -->\n\
    <main><section class=\"block\" id=\"evidence\"><p>A bounded queue sets the pace of the line.</p></section></main>";

const ARTICLE_WITH_HYPOTHESIS_RQ: &str = "<!--build\n\
    published: 2026-12-21\n\
    rqs: RQ-1:supports\n\
    evidence: hypothesis\n\
    -->\n\
    <main><section class=\"block\" id=\"evidence\"><p>A bounded queue sets the pace of the line.</p></section></main>";

fn add_register_entry(plan: &mut Value, rq: &str, article_slug: &str) {
    plan["files"].as_array_mut().expect("files").push(json!({
        "repo_path": REGISTER_PATH,
        "register_edit": {"rq": rq, "article_slug": article_slug},
    }));
}

/// @verify=P4.6 — the register edit travels with the article: a status move without its article
/// is refused, with the edit the plan is accepted, the applied bytes are exact and deterministic,
/// and an unknown RQ / path outside the allow-list are refused.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn register_edit_travels_with_the_article() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
    let github = blog_support::GitHubStub::start().await;
    github.add_base_file(REGISTER_PATH, REGISTER_BASE.as_bytes());

    // The article manifest lists RQ-1:supports (a status move from open to supported). A plan
    // with no register edit is refused with a typed code before any transport call.
    let omitted = plan_with_article(&pg, &seeded, repository_id, ARTICLE_WITH_RQS).await;
    let refused = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.publish", seeded.user_id, omitted),
        Default::default(),
        github.sources(),
    )
    .await
    .expect_err("the missing register edit is refused");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "register_edit_required", "{refused:?}");
    assert!(github.calls().is_empty(), "{:?}", github.calls());

    // An edit for an RQ the article manifest does not declare is refused typed.
    let mut wrong_rq = plan_with_article(&pg, &seeded, repository_id, ARTICLE_WITH_RQS).await;
    add_register_entry(&mut wrong_rq, "RQ-2", SLUG);
    let refused = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.publish", seeded.user_id, wrong_rq),
        Default::default(),
        github.sources(),
    )
    .await
    .expect_err("a register edit for an undeclared RQ is refused");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "register_rq_not_in_manifest", "{refused:?}");
    assert_eq!(github.count("POST", "/git/refs"), 0);
    assert_eq!(github.count("POST", "/git/commits"), 0);
    assert_eq!(github.count("POST", "/pulls"), 0);

    // An unknown RQ is refused because the article manifest does not declare it.
    let mut unknown_rq = plan_with_article(&pg, &seeded, repository_id, ARTICLE_WITH_RQS).await;
    add_register_entry(&mut unknown_rq, "RQ-99", SLUG);
    let refused = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.publish", seeded.user_id, unknown_rq),
        Default::default(),
        github.sources(),
    )
    .await
    .expect_err("an unknown RQ is refused");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "register_rq_not_in_manifest", "{refused:?}");
    assert_eq!(github.count("POST", "/pulls"), 0);

    // A register edit aimed at any other path is outside the allow-list.
    let mut stray = plan_with_article(&pg, &seeded, repository_id, ARTICLE_WITH_RQS).await;
    stray["files"].as_array_mut().expect("files").push(json!({
        "repo_path": "docs/blog/other.md",
        "register_edit": {"rq": "RQ-1", "article_slug": SLUG},
    }));
    let refused = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.publish", seeded.user_id, stray),
        Default::default(),
        github.sources(),
    )
    .await
    .expect_err("a register edit outside its path is refused");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "invalid_path", "{refused:?}");

    // With the edit naming this article, the plan is accepted and the applied bytes are exact.
    let mut accepted = plan_with_article(&pg, &seeded, repository_id, ARTICLE_WITH_RQS).await;
    add_register_entry(&mut accepted, "RQ-1", SLUG);
    let outcome = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.publish", seeded.user_id, accepted),
        Default::default(),
        github.sources(),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "blog.publish with the register edit refused: {} — {} errors={:?}",
            error.code, error.detail, error.errors
        )
    });
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    let expected = REGISTER_BASE
        .replacen("status: open\n", "status: supported\n", 1)
        .replacen(
            "articles: —\n",
            &format!("articles: `{SLUG}` (supports)\n"),
            1,
        );
    let applied = github
        .created_file_bytes(REGISTER_PATH)
        .expect("the register file reaches the created tree");
    assert_eq!(String::from_utf8(applied).expect("utf-8"), expected);

    // The pure edit is deterministic and idempotent on a repeat listing.
    let edit = conveyor_actions::blog::publish::RegisterEditIn {
        rq: Some("RQ-1".to_owned()),
        rqs: Vec::new(),
        article_slug: SLUG.to_owned(),
        stance: None,
    };
    let first = conveyor_actions::blog::publish::apply_register_edit(
        REGISTER_BASE.as_bytes(),
        &edit,
        "supports",
        "measured",
    )
    .expect("the edit applies");
    let second = conveyor_actions::blog::publish::apply_register_edit(
        REGISTER_BASE.as_bytes(),
        &edit,
        "supports",
        "measured",
    )
    .expect("the edit applies identically");
    assert_eq!(first, second, "the applied bytes are deterministic");
    assert_eq!(String::from_utf8(first.clone()).expect("utf-8"), expected);
    let repeat =
        conveyor_actions::blog::publish::apply_register_edit(&first, &edit, "supports", "measured")
            .expect("a repeat listing is a no-op");
    assert_eq!(repeat, first, "the repeat edit is a no-op");
}

/// @verify=BLOGRQ.3 — a hypothesis article publishes through `blog.publish` with its register
/// status unchanged: the article is appended with its stance and the RQ status stays open.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn hypothesis_article_publishes_without_moving_rq_status() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
    let github = blog_support::GitHubStub::start().await;
    github.add_base_file(REGISTER_PATH, REGISTER_BASE.as_bytes());

    let mut plan = plan_with_article(&pg, &seeded, repository_id, ARTICLE_WITH_HYPOTHESIS_RQ).await;
    add_register_entry(&mut plan, "RQ-1", SLUG);
    let outcome = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.publish", seeded.user_id, plan),
        Default::default(),
        github.sources(),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "hypothesis publish refused: {} — {} errors={:?}",
            error.code, error.detail, error.errors
        )
    });
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    let expected = REGISTER_BASE.replacen(
        "articles: —\n",
        &format!("articles: `{SLUG}` (supports)\n"),
        1,
    );
    let applied = github
        .created_file_bytes(REGISTER_PATH)
        .expect("the register file reaches the created tree");
    let text = String::from_utf8(applied).expect("utf-8");
    assert_eq!(
        text, expected,
        "status stays open and the article listing is appended"
    );
    assert_eq!(
        text.matches("status: open\n").count(),
        2,
        "both RQ statuses stay open: {text}"
    );
    assert_eq!(
        github.count("POST", "/pulls"),
        1,
        "the publish opened one PR"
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

/// @verify=P4.7 / @verify=VR.4 / @verify=BVT.3 — the verify entry refuses a non-UUID source id or
/// knowledge tenant id before any remote call, reads the publish PR: an open PR with unfinished
/// checks is `pending` (never success) and starts no verify; a PR with no merged SHA is refused;
/// once merged with finished checks it starts `blog.verify_retrieval` pinned to the merge SHA and
/// forwards the knowledge tenant into the resync header.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn verify_requires_a_merge_sha() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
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
    tx.commit().await.expect("commit");

    let github = blog_support::GitHubStub::start().await;
    let site = blog_support::SiteStub::start().await;
    let page_url = format!("https://example.test/blog/{SLUG}");
    let input = |pr_number: u64| -> Value {
        json!({
            "repository_id": repository_id,
            "pr_number": pr_number,
            "slug": SLUG,
            "page_url": page_url,
            "knowledge_source_id": "11111111-1111-4111-8111-111111111111",
            "knowledge_tenant_id": KNOWLEDGE_TENANT_ID,
            "site_base": site.base,
            "bearer_secret": "site.token",
        })
    };
    let invoke_verify = |input: Value| {
        let runtime = pg.runtime.clone();
        let tenant = seeded.tenant;
        let user_id = seeded.user_id;
        let sources = github.sources();
        async move {
            conveyor_actions::invoke_with_build(
                &runtime,
                registry(),
                tenant,
                blog_support::request("blog.verify_start", user_id, input),
                Default::default(),
                sources,
            )
            .await
        }
    };
    let verify_start = |pr_number: u64| invoke_verify(input(pr_number));

    // (a0) A slug-shaped knowledge source id is refused before any GitHub or site call.
    let mut slug_source = input(7);
    slug_source["knowledge_source_id"] = json!("site-blog");
    let refused = invoke_verify(slug_source)
        .await
        .expect_err("a non-UUID source id is refused");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "action-invalid-input", "{refused:?}");
    assert!(
        refused
            .errors
            .iter()
            .any(|error| error.field == "knowledge_source_id" && error.code == "invalid_source_id"),
        "{:?}",
        refused.errors
    );
    assert!(
        github.calls().is_empty(),
        "no GitHub call for a bad source id"
    );
    assert!(site.calls().is_empty(), "no site call for a bad source id");

    // (a0b) A non-UUID, nil or non-bare knowledge tenant id is refused before any remote call.
    for bad in [
        "",
        "site-blog",
        "00000000-0000-0000-0000-000000000000",
        "22222222222242228222222222222222",
    ] {
        let mut bad_tenant = input(7);
        bad_tenant["knowledge_tenant_id"] = json!(bad);
        let refused = invoke_verify(bad_tenant)
            .await
            .expect_err("a bad knowledge tenant is refused");
        assert_eq!(refused.status, 422, "{refused:?}");
        assert_eq!(refused.code, "action-invalid-input", "{refused:?}");
        assert!(
            refused.errors.iter().any(|error| {
                error.field == "knowledge_tenant_id" && error.code == "invalid_tenant_id"
            }),
            "{:?}",
            refused.errors
        );
        assert!(github.calls().is_empty(), "no GitHub call for a bad tenant");
        assert!(site.calls().is_empty(), "no site call for a bad tenant");
    }

    // (a0b2) The conveyor's own tenant is refused as the care-bus knowledge tenant.
    let mut same_tenant = input(7);
    same_tenant["knowledge_tenant_id"] = json!(seeded.tenant_id.to_string());
    let refused = invoke_verify(same_tenant)
        .await
        .expect_err("the conveyor tenant is refused as the knowledge tenant");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "action-invalid-input", "{refused:?}");
    assert!(
        refused.errors.iter().any(|error| {
            error.field == "knowledge_tenant_id"
                && error.code == "invalid_tenant_id"
                && error.detail.contains("distinct")
        }),
        "{:?}",
        refused.errors
    );
    assert!(
        github.calls().is_empty(),
        "no GitHub call when the knowledge tenant equals conveyor's"
    );
    assert!(
        site.calls().is_empty(),
        "no site call when the knowledge tenant equals conveyor's"
    );

    // (a0c) A shared input guard refuses an unlisted secret or endpoint before any GitHub call.
    for (field, bad) in [
        ("bearer_secret", "other.secret"),
        ("site_base", "https://evil.example.com"),
        ("site_base", "http://cust.nonagentic.ai"),
    ] {
        let mut bad_input = input(7);
        bad_input[field] = json!(bad);
        let refused = invoke_verify(bad_input)
            .await
            .expect_err("a refused shared input");
        assert_eq!(refused.status, 422, "{field}={bad}: {refused:?}");
        assert_eq!(refused.code, "action-invalid-input", "{refused:?}");
        assert!(
            refused.errors.iter().any(|error| error.field == field),
            "{field}={bad}: {:?}",
            refused.errors
        );
        assert!(github.calls().is_empty(), "{field}={bad}: no GitHub call");
        assert!(site.calls().is_empty(), "{field}={bad}: no site call");
    }

    // (a) An open publish PR whose checks are unfinished: the verdict is pending, not success,
    // and no verify starts.
    github.add_open_pull(7, "blog/lineage-article", "head-sha-7");
    github.set_check_runs(
        "head-sha-7",
        vec![
            json!({"name": "unit", "status": "completed", "conclusion": "success"}),
            json!({"name": "make verify", "status": "in_progress", "conclusion": null}),
        ],
    );
    let pending = verify_start(7)
        .await
        .expect("a pending PR answers a pending verdict");
    assert_eq!(pending.status, 200, "{}", pending.body);
    let output = &pending.body["output"];
    assert_eq!(output["status"], json!("pending"), "pending, never success");
    assert_eq!(output["pending"], json!(true));
    assert_eq!(output["merged"], json!(false));
    assert_eq!(output["merged_sha"], json!(null));
    assert_eq!(output["verify"], json!(null), "no verify run started");
    assert!(
        site.calls().is_empty(),
        "no resync or chat call before the merge: {:?}",
        site.calls()
    );
    assert!(
        github
            .calls()
            .iter()
            .all(|call| !call.path.contains("/git/")),
        "no merged-tree read without a merge SHA: {:?}",
        github.calls()
    );

    // (b) Checks finished but the PR still has no merged SHA: typed refusal, no verify.
    github.set_check_runs(
        "head-sha-7",
        vec![json!({"name": "make verify", "status": "completed", "conclusion": "success"})],
    );
    let refused = verify_start(7)
        .await
        .expect_err("an unmerged PR has no merge SHA to verify");
    assert_eq!(refused.status, 409, "{refused:?}");
    assert_eq!(refused.code, "pr_not_merged", "{refused:?}");
    assert!(site.calls().is_empty(), "no verify without a merge SHA");
    assert!(
        github
            .calls()
            .iter()
            .all(|call| !call.path.contains("/git/")),
        "no merged-tree read without a merge SHA: {:?}",
        github.calls()
    );

    // (c) A merged PR with finished checks starts `blog.verify_retrieval` pinned to the merge SHA.
    let merge_sha = "merge-sha-M";
    let head_sha = "head-sha-9";
    github.add_merged_pull(9, merge_sha, head_sha, "blog/lineage-article");
    github.set_check_runs(
        head_sha,
        vec![json!({"name": "make verify", "status": "completed", "conclusion": "success"})],
    );
    github.add_commit(merge_sha, "tree-M");
    let article = format!("blog/{SLUG}.html");
    let research = format!("docs/blog/research/{SLUG}.toml");
    let og = format!("assets/og/blog-{SLUG}.png");
    let sitemap = format!("<urlset><url><loc>{page_url}</loc></url></urlset>");
    github.add_tree(
        "tree-M",
        &[
            (article.as_str(), b"<!doctype html><h1>Lineage</h1>"),
            (research.as_str(), b"[[claim]]\nid = \"c1\"\n"),
            (og.as_str(), PNG_1X1.as_bytes()),
            ("dist/sitemap.xml", sitemap.as_bytes()),
        ],
    );
    let merged = verify_start(9)
        .await
        .expect("a merged PR starts the verify");
    assert_eq!(merged.status, 200, "{}", merged.body);
    let output = &merged.body["output"];
    assert_eq!(output["merged"], json!(true));
    assert_eq!(output["merged_sha"], json!(merge_sha));
    assert_eq!(output["pending"], json!(false));
    assert_eq!(output["verify"]["evidence_sha"], json!(merge_sha));
    assert_eq!(output["verify"]["status"], json!("unverified"));
    assert_eq!(output["verify"]["reason"], json!("resync_queued"));
    assert_eq!(
        site.count("POST", "/resync"),
        1,
        "the verify fired its resync"
    );
    let resync_path = "/api/internal/knowledge/sources/11111111-1111-4111-8111-111111111111/resync";
    let resync = site
        .calls()
        .into_iter()
        .find(|call| call.method == "POST" && call.path == resync_path)
        .expect("the started resync call");
    assert_eq!(
        resync.header("authorization"),
        Some("Bearer test-site-bearer")
    );
    assert_eq!(
        resync.header("x-active-tenant-id"),
        Some(KNOWLEDGE_TENANT_ID)
    );
    let conveyor_tenant = seeded.tenant_id.to_string();
    assert_ne!(KNOWLEDGE_TENANT_ID, conveyor_tenant);
    assert!(
        site.calls()
            .iter()
            .all(|call| call.header("x-active-tenant-id") != Some(conveyor_tenant.as_str())),
        "conveyor's tenant is never sent as X-Active-Tenant-Id: {:?}",
        site.calls()
    );
    assert!(
        github
            .calls()
            .iter()
            .any(|call| call.path.ends_with(&format!("/git/commits/{merge_sha}"))),
        "the verify read the merge commit, not the PR head"
    );
}

const ARTICLE_WITH_TWO_RQS: &str = "<!--build\n\
    published: 2026-12-21\n\
    rqs: RQ-1:supports, RQ-2:context\n\
    evidence: measured\n\
    -->\n\
    <main><section class=\"block\" id=\"evidence\"><p>A bounded queue sets the pace of the line.</p></section></main>";

const ARTICLE_WITHOUT_RQS: &str = "<!--build\n\
    published: 2026-12-21\n\
    rqs: \n\
    -->\n\
    <main><section class=\"block\" id=\"evidence\"><p>A bounded queue sets the pace of the line.</p></section></main>";

/// @verify=P4.6 — a multi-RQ article publishes one register edit per manifest RQ (each with its
/// own stance); a conflicting stance and a malformed register list are refused before transport.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn multi_rq_register_edit_and_its_refusals() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
    let github = blog_support::GitHubStub::start().await;
    github.add_base_file(REGISTER_PATH, REGISTER_BASE.as_bytes());

    // One edit per manifest RQ: both RQ-1 (supports) and RQ-2 (context) list the article.
    let mut accepted = plan_with_article(&pg, &seeded, repository_id, ARTICLE_WITH_TWO_RQS).await;
    accepted["files"]
        .as_array_mut()
        .expect("files")
        .push(json!({
            "repo_path": REGISTER_PATH,
            "register_edit": {
                "rqs": ["RQ-1:supports", "RQ-2:context"],
                "article_slug": SLUG,
            },
        }));
    let outcome = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.publish", seeded.user_id, accepted),
        Default::default(),
        github.sources(),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "multi-RQ publish refused: {} — {} errors={:?}",
            error.code, error.detail, error.errors
        )
    });
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    let expected = REGISTER_BASE
        .replacen("status: open\n", "status: supported\n", 1)
        .replacen(
            "articles: —\n",
            &format!("articles: `{SLUG}` (supports)\n"),
            1,
        )
        .replacen(
            "articles: —\n",
            &format!("articles: `{SLUG}` (context)\n"),
            1,
        );
    let applied = github
        .created_file_bytes(REGISTER_PATH)
        .expect("the register file reaches the created tree");
    assert_eq!(String::from_utf8(applied).expect("utf-8"), expected);

    // A caller-supplied stance that contradicts the manifest is refused typed before transport.
    let mut conflict = plan_with_article(&pg, &seeded, repository_id, ARTICLE_WITH_RQS).await;
    conflict["files"]
        .as_array_mut()
        .expect("files")
        .push(json!({
            "repo_path": REGISTER_PATH,
            "register_edit": {
                "rq": "RQ-1",
                "article_slug": SLUG,
                "stance": "refutes",
            },
        }));
    let posts = github
        .calls()
        .iter()
        .filter(|call| call.method != "GET")
        .count();
    let refused = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.publish", seeded.user_id, conflict),
        Default::default(),
        github.sources(),
    )
    .await
    .expect_err("a contradictory stance is refused");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "register_stance_conflict", "{refused:?}");
    assert_eq!(
        github
            .calls()
            .iter()
            .filter(|call| call.method != "GET")
            .count(),
        posts,
        "no write transport call precedes the refusal"
    );

    // A register list that is malformed on the base branch is refused typed.
    let malformed = REGISTER_BASE.replace(
        "RQ-1 — Determinism pays\n\nstatus: open\narticles: —",
        "RQ-1 — Determinism pays\n\nstatus: open\narticles: not-a-list",
    );
    github.add_base_file(REGISTER_PATH, malformed.as_bytes());
    let mut bad_list = plan_with_article(&pg, &seeded, repository_id, ARTICLE_WITH_RQS).await;
    add_register_entry(&mut bad_list, "RQ-1", SLUG);
    let refused = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.publish", seeded.user_id, bad_list),
        Default::default(),
        github.sources(),
    )
    .await
    .expect_err("a malformed register list is refused");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "register_list_malformed", "{refused:?}");
}

/// @verify=P4.6 — a register edit naming another article is refused typed before transport.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn register_edit_refuses_article_slug_mismatch() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
    let github = blog_support::GitHubStub::start().await;

    let mut mismatch = plan_with_article(&pg, &seeded, repository_id, ARTICLE_WITH_RQS).await;
    add_register_entry(&mut mismatch, "RQ-1", "another-article");
    let refused = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.publish", seeded.user_id, mismatch),
        Default::default(),
        github.sources(),
    )
    .await
    .expect_err("a register edit for another article is refused");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "register_article_mismatch", "{refused:?}");
    assert!(
        github.calls().is_empty(),
        "the mismatch is refused before any transport call: {:?}",
        github.calls()
    );
}

/// @verify=P4.6 — a register edit that names only some of the article's manifest RQs is refused
/// typed before transport.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn register_edit_refuses_incomplete_rq_coverage() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
    let github = blog_support::GitHubStub::start().await;

    let mut incomplete = plan_with_article(&pg, &seeded, repository_id, ARTICLE_WITH_TWO_RQS).await;
    incomplete["files"]
        .as_array_mut()
        .expect("files")
        .push(json!({
            "repo_path": REGISTER_PATH,
            "register_edit": {"rqs": ["RQ-1:supports"], "article_slug": SLUG},
        }));
    let refused = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.publish", seeded.user_id, incomplete),
        Default::default(),
        github.sources(),
    )
    .await
    .expect_err("a register edit missing a manifest RQ is refused");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "register_edit_incomplete", "{refused:?}");
    assert!(
        refused.detail.contains("RQ-2"),
        "the refusal names the missing RQ: {refused:?}"
    );
    assert!(
        github.calls().is_empty(),
        "the incomplete edit is refused before any transport call: {:?}",
        github.calls()
    );
}

/// @verify=P4.6 — a register edit whose base branch resolves to an empty commit SHA is refused
/// `rq_register_ref_missing`: the register read is never unpinned.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn register_edit_without_a_pinned_ref_is_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
    let github = blog_support::GitHubStub::start().await;
    github.add_base_file(REGISTER_PATH, REGISTER_BASE.as_bytes());
    github.state.lock().expect("gh").base_commit = String::new();

    let mut unpinned = plan_with_article(&pg, &seeded, repository_id, ARTICLE_WITH_RQS).await;
    add_register_entry(&mut unpinned, "RQ-1", SLUG);
    let refused = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.publish", seeded.user_id, unpinned),
        Default::default(),
        github.sources(),
    )
    .await
    .expect_err("an unpinned register ref is refused");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "rq_register_ref_missing", "{refused:?}");
    assert_eq!(github.count("POST", "/git/refs"), 0, "no branch ref");
    assert_eq!(github.count("POST", "/git/commits"), 0, "no commit");
    assert_eq!(github.count("POST", "/pulls"), 0, "no pull request");
}

/// @verify=P4.6 — a zero-RQ article publishes with no register edit at all, and an empty register
/// edit is optional and omitted from the tree rather than failing deserialisation.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn zero_rq_article_publishes_without_a_register_entry() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
    let github = blog_support::GitHubStub::start().await;

    // No register entry in the plan.
    let plan = plan_with_article(&pg, &seeded, repository_id, ARTICLE_WITHOUT_RQS).await;
    let outcome = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.publish", seeded.user_id, plan),
        Default::default(),
        github.sources(),
    )
    .await
    .unwrap_or_else(|error| panic!("zero-RQ publish refused: {} — {}", error.code, error.detail));
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    assert!(
        github.created_file_bytes(REGISTER_PATH).is_none(),
        "no register file is created for a zero-RQ article"
    );

    // An empty rqs register edit (the template's shape when run.inputs.rqs is []) is optional.
    let github = blog_support::GitHubStub::start().await;
    let mut with_empty_edit =
        plan_with_article(&pg, &seeded, repository_id, ARTICLE_WITHOUT_RQS).await;
    with_empty_edit["files"]
        .as_array_mut()
        .expect("files")
        .push(json!({
            "repo_path": REGISTER_PATH,
            "register_edit": {"rq": null, "rqs": [], "article_slug": SLUG},
        }));
    let outcome = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.publish", seeded.user_id, with_empty_edit),
        Default::default(),
        github.sources(),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "zero-RQ empty register edit refused: {} — {}",
            error.code, error.detail
        )
    });
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    assert!(
        !github
            .created_tree_paths()
            .contains(&REGISTER_PATH.to_owned()),
        "the empty register entry is omitted from the tree: {:?}",
        github.created_tree_paths()
    );
}

/// `blog.publish` with no configured repository refuses `publish_not_configured`
/// before any transport call.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn publish_refuses_without_repository_id() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
    let github = blog_support::GitHubStub::start().await;
    let mut input = plan(&pg, &seeded, repository_id).await;
    input
        .as_object_mut()
        .expect("object")
        .remove("repository_id");
    let refused = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.publish", seeded.user_id, input),
        Default::default(),
        github.sources(),
    )
    .await
    .expect_err("no configured repository is refused");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "publish_not_configured", "{refused:?}");
    assert!(
        github.calls().is_empty(),
        "no transport call before the configuration refusal: {:?}",
        github.calls()
    );
}

/// @verify=P4.6 — `blog.contract_check` refuses a missing OG-card document and two card sources.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn contract_check_refuses_missing_or_conflicting_og_card_document() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let vocabulary = json!({
        "content_ref": "test-pin",
        "digests": {},
        "taxonomy": {
            "beats": [],
            "beat_labels": {},
            "series": {},
            "audience": [],
            "evidence": [],
            "stance": [],
            "relevance": [],
            "topics": [],
        },
        "roles": [],
        "rqs": {},
        "sources": [],
        "i18n_basenames": [],
    });

    let missing = conveyor_actions::invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "blog.contract_check",
            seeded.user_id,
            json!({
                "vocabulary": vocabulary,
                "articles": [{
                    "slug": SLUG,
                    "source": "<html></html>",
                    "og_card_document_id": Uuid::now_v7(),
                }],
            }),
        ),
    )
    .await
    .expect_err("a missing OG card document is refused");
    assert_eq!(missing.status, 422, "{missing:?}");
    assert_eq!(missing.code, "og_card_document_missing", "{missing:?}");

    let conflict = conveyor_actions::invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "blog.contract_check",
            seeded.user_id,
            json!({
                "vocabulary": vocabulary,
                "articles": [{
                    "slug": SLUG,
                    "source": "<html></html>",
                    "og_card_png_base64": PNG_1X1,
                    "og_card_document_id": Uuid::now_v7(),
                }],
            }),
        ),
    )
    .await
    .expect_err("two OG card sources are refused");
    assert_eq!(conflict.status, 422, "{conflict:?}");
    assert_eq!(conflict.code, "og_card_source_conflict", "{conflict:?}");
}

/// The PR body the last `POST /pulls` call sent to the GitHub fake.
fn opened_pr_body(github: &blog_support::GitHubStub) -> String {
    github
        .calls()
        .into_iter()
        .find(|call| call.method == "POST" && call.path.ends_with("/pulls"))
        .expect("the pull request call")
        .body["body"]
        .as_str()
        .expect("the PR body")
        .to_owned()
}

/// `@verify=PUBLISHMETA.1` — the publish PR body carries the verbatim claim, RQ/evidence stance,
/// sources/captures summary, snapshot, authored paths and the validation that ran.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn publish_pr_body_summarises_claim_sources_and_validation() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
    let github = blog_support::GitHubStub::start().await;

    let article_html = "<!--build\n\
        title: The conveyor projects work status\n\
        desc: <meta name=\"description\" content=\"A reviewed article on projecting work status from live run and lease state.\">\n\
        claim: The conveyor projects work status from live run and lease state.\n\
        evidence: hypothesis\n\
        rqs: RQ-1:context\n\
        sources: src-1\n\
        research: research/lineage-article.toml\n\
        published: 2026-12-21\n\
        updated: 2026-12-21\n\
        -->\n\
        <main><section class=\"block\" id=\"evidence\"><p>A bounded queue sets the pace of the line.</p></section></main>";
    let url = "https://www.lean.org/lexicon-terms/visual-management/";
    let dossier = DOSSIER_TOML.replace(
        "kind = \"primary\"",
        format!("kind = \"primary\"\nurl = \"{url}\"").as_str(),
    );
    let capture_doc = capture_document(
        &pg,
        &seeded,
        "Visual Management - Lean Enterprise Institute",
        url,
        "2026-12-17T08:58:40Z",
        "# Visual Management\n\nThe status is visible at a glance. A bounded queue sets the pace of the line.\n",
    )
    .await;
    let captures = json!([{
        "document_id": capture_doc,
        "url": url,
        "fetched_at": "2026-12-17T08:58:40Z",
        "title": "Visual Management - Lean Enterprise Institute",
    }]);
    let (mut input, _) = plan_with(
        &pg,
        &seeded,
        repository_id,
        article_html,
        &dossier,
        captures,
    )
    .await;
    input["files"].as_array_mut().expect("files").push(json!({
        "repo_path": "docs/blog/research-questions.md",
        "register_edit": {"rqs": ["RQ-1:context"], "article_slug": SLUG},
    }));
    github.add_base_file(
        "docs/blog/research-questions.md",
        b"# Research questions\n\nRQ-1 \xe2\x80\x94 Determinism pays\n\nstatus: open\narticles: \xe2\x80\x94\n",
    );

    let outcome = publish_with(&pg, &seeded, &github, input)
        .await
        .unwrap_or_else(|error| panic!("blog.publish refused: {} — {}", error.code, error.detail));
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    let snapshot = outcome.body["output"]["snapshot_sha"]
        .as_str()
        .expect("snapshot sha");
    let body = opened_pr_body(&github);

    assert!(
        body.contains(&format!("- snapshot: `{snapshot}`")),
        "{body}"
    );
    assert!(
        body.contains("> The conveyor projects work status from live run and lease state."),
        "{body}"
    );
    assert!(body.contains("- evidence: hypothesis"), "{body}");
    assert!(body.contains("- rqs: RQ-1:context"), "{body}");
    assert!(
        body.contains("- RQ register listing only (status unchanged): RQ-1 (context)"),
        "{body}"
    );
    assert!(
        body.contains(&format!(
            "- source `src-1` — {url} — \"Visual Management - Lean Enterprise Institute\" (fetched 2026-12-17T08:58:40Z)"
        )),
        "{body}"
    );
    for path in [
        format!("blog/{SLUG}.html"),
        format!("docs/blog/research/{SLUG}.toml"),
        format!("assets/og/blog-{SLUG}.png"),
        "docs/blog/BACKLOG.md".to_owned(),
        "docs/blog/research-questions.md".to_owned(),
    ] {
        assert!(
            body.contains(&format!("- `{path}`")),
            "{path} missing: {body}"
        );
    }
    assert!(body.contains("`blog.publish` validated the plan"), "{body}");
    assert!(
        body.contains("`blog.review` holds a passing certification for this dossier"),
        "{body}"
    );
    assert!(
        body.contains("Article-to-claim evidence ledger updated ("),
        "{body}"
    );
    assert!(body.contains("homepage unit tests"), "{body}");
    assert!(body.contains("scripts/blog_check.py --check"), "{body}");
    assert!(
        body.contains("This PR is the human gate. Conveyor never merges it"),
        "{body}"
    );
}

/// `@verify=PUBLISHMETA.2` — the PR body lists authored paths without a static changed-file
/// count and names the CI `dist/` rebuild that makes such a count stale.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn publish_pr_body_lists_authored_paths_without_static_count() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
    let github = blog_support::GitHubStub::start().await;
    let input = plan(&pg, &seeded, repository_id).await;

    let outcome = publish_with(&pg, &seeded, &github, input)
        .await
        .unwrap_or_else(|error| panic!("blog.publish refused: {} — {}", error.code, error.detail));
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    let output = &outcome.body["output"];
    let snapshot = output["snapshot_sha"].as_str().expect("snapshot sha");
    let files: Vec<&str> = output["files"]
        .as_array()
        .expect("files")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let body = opened_pr_body(&github);

    assert!(
        body.contains(&format!("- snapshot: `{snapshot}`")),
        "{body}"
    );
    assert!(!body.contains("files changed:"), "{body}");
    for path in &files {
        assert!(
            body.contains(&format!("- `{path}`")),
            "{path} missing: {body}"
        );
    }
    assert!(
        body.contains(
            "Homepage CI rebuilds and commits generated `dist/` files on article PRs (`blog-dist`)"
        ),
        "{body}"
    );
    assert!(
        body.contains("the `blog-dist` job rebuilds and commits `dist/`"),
        "{body}"
    );
}

async fn publish_with(
    pg: &support::Pg,
    seeded: &support::Seeded,
    github: &blog_support::GitHubStub,
    input: Value,
) -> Result<conveyor_actions::InvokeOutcome, conveyor_actions::ActionError> {
    conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.publish", seeded.user_id, input),
        Default::default(),
        github.sources(),
    )
    .await
}

/// The reviewed plan carrying a custom dossier TOML (certified over its exact bytes).
async fn plan_with_dossier(
    pg: &support::Pg,
    seeded: &support::Seeded,
    repository_id: Uuid,
    dossier_source: &str,
) -> Value {
    let html = document(
        pg,
        seeded,
        "article",
        "text/html",
        &b64(ARTICLE_HTML.as_bytes()),
    )
    .await;
    let dossier_toml = certified_dossier_toml(pg, seeded, dossier_source).await;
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

/// @verify=VCP.9 — typed captures publish `<stem>.md` (document bytes), `<stem>.json` and
/// `web/index.json` in the snapshot and tree; each index row's hash and text_path match.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn capture_files_published_with_matching_hashes() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
    let github = blog_support::GitHubStub::start().await;
    let url = "https://www.lean.org/lexicon-terms/visual-management/";
    let markdown = "# Visual Management\n\nThe status is visible at a glance.\n";
    let capture_doc = document(
        &pg,
        &seeded,
        "Visual Management - Lean Enterprise Institute",
        "text/markdown",
        &b64(markdown.as_bytes()),
    )
    .await;
    let mut input = plan(&pg, &seeded, repository_id).await;
    input["captures"] = json!([{
        "document_id": capture_doc,
        "url": url,
        "fetched_at": "2026-12-17T08:58:40Z",
        "title": "Visual Management - Lean Enterprise Institute",
    }]);

    let outcome = publish_with(&pg, &seeded, &github, input)
        .await
        .unwrap_or_else(|error| panic!("blog.publish refused: {} — {}", error.code, error.detail));
    assert_eq!(outcome.status, 201, "{}", outcome.body);

    let stem = "tps-www-lean-org-lexicon-terms-visual-management-3f94779e";
    let md_path = format!("docs/blog/research/{SLUG}/web/{stem}.md");
    let json_path = format!("docs/blog/research/{SLUG}/web/{stem}.json");
    let index_path = format!("docs/blog/research/{SLUG}/web/index.json");
    let tree_paths = github.created_tree_paths();
    for path in [&md_path, &json_path, &index_path] {
        assert!(tree_paths.contains(path), "{path} in {tree_paths:?}");
    }
    let published_md = github
        .created_file_bytes(&md_path)
        .expect("the capture markdown reaches the tree");
    assert_eq!(
        published_md,
        markdown.as_bytes(),
        "the document bytes are the .md bytes"
    );
    let index_bytes = github
        .created_file_bytes(&index_path)
        .expect("web/index.json reaches the tree");
    let index: Value = serde_json::from_slice(&index_bytes).expect("index.json parses");
    let rows = index.as_array().expect("index is a JSON array");
    assert_eq!(rows.len(), 1, "{index}");
    let row = &rows[0];
    assert_eq!(row["url"], json!(url));
    assert_eq!(row["fetched_at"], json!("2026-12-17T08:58:40Z"));
    assert_eq!(row["text_path"], json!(md_path));
    assert_eq!(
        row["title"],
        json!("Visual Management - Lean Enterprise Institute")
    );
    let want_hash = conveyor_blog::sha256_hex(&published_md);
    assert_eq!(row["text_sha256"], json!(want_hash));

    let sidecar: Value = serde_json::from_slice(
        &github
            .created_file_bytes(&json_path)
            .expect("the capture sidecar reaches the tree"),
    )
    .expect("sidecar parses");
    assert_eq!(sidecar["url"], json!(url));
    assert_eq!(sidecar["fetched_at"], json!("2026-12-17T08:58:40Z"));
    assert_eq!(
        sidecar["title"],
        json!("Visual Management - Lean Enterprise Institute")
    );
    assert_eq!(sidecar["text_path"], json!(md_path));
    assert_eq!(sidecar["text_sha256"], json!(want_hash));
    assert_eq!(sidecar["links"], json!([]));
    assert_eq!(
        github.count("POST", "/pulls"),
        1,
        "one PR carries the captures"
    );
}

/// @verify=VCP.10 — a direct capture path under another slug's web directory is refused
/// `invalid_path` before any transport call.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn capture_path_wrong_slug_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
    let github = blog_support::GitHubStub::start().await;
    let capture = document(&pg, &seeded, "capture", "text/markdown", &b64(b"# page")).await;
    let mut input = plan(&pg, &seeded, repository_id).await;
    input["files"].as_array_mut().expect("files").push(json!({
        "repo_path": "docs/blog/research/other-slug/web/page-12345678.md",
        "document_id": capture,
    }));

    let refused = publish_with(&pg, &seeded, &github, input)
        .await
        .expect_err("a capture path for another slug is refused");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "invalid_path", "{refused:?}");
    assert!(
        refused
            .errors
            .iter()
            .any(|error| error.detail.contains("other-slug")),
        "{refused:?}"
    );
    assert!(github.calls().is_empty(), "{:?}", github.calls());
}

/// @verify=VCP.11 — a direct `web/index.json` row without `text_path` is refused
/// `capture_index_invalid` before any transport call.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn capture_index_missing_text_path_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
    let github = blog_support::GitHubStub::start().await;
    let index = json!([{
        "url": "https://example.test/page",
        "fetched_at": "2026-12-17T08:58:40Z",
        "title": "Page",
        "text_sha256": "a".repeat(64),
    }]);
    let index_doc = document(
        &pg,
        &seeded,
        "index",
        "application/json",
        &b64(index.to_string().as_bytes()),
    )
    .await;
    let mut input = plan(&pg, &seeded, repository_id).await;
    input["files"].as_array_mut().expect("files").push(json!({
        "repo_path": format!("docs/blog/research/{SLUG}/web/index.json"),
        "document_id": index_doc,
    }));

    let refused = publish_with(&pg, &seeded, &github, input)
        .await
        .expect_err("an index row without text_path is refused");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "capture_index_invalid", "{refused:?}");
    assert!(
        refused
            .errors
            .iter()
            .any(|error| error.detail.contains("text_path")),
        "{refused:?}"
    );
    assert!(github.calls().is_empty(), "{:?}", github.calls());
}

/// @verify=VCP.12 — a dossier citing a source URL with no capture index row is refused
/// `capture_missing` before any transport call.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dossier_cited_url_missing_capture_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
    let github = blog_support::GitHubStub::start().await;
    let dossier = DOSSIER_TOML.replace(
        "kind = \"primary\"",
        "kind = \"primary\"\nurl = \"https://missing.example/page\"",
    );
    let input = plan_with_dossier(&pg, &seeded, repository_id, &dossier).await;

    let refused = publish_with(&pg, &seeded, &github, input)
        .await
        .expect_err("a cited url without a capture index row is refused");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "capture_missing", "{refused:?}");
    assert!(
        refused
            .errors
            .iter()
            .any(|error| error.detail.contains("https://missing.example/page")),
        "{refused:?}"
    );
    assert!(github.calls().is_empty(), "{:?}", github.calls());
}

async fn capture_document(
    pg: &support::Pg,
    seeded: &support::Seeded,
    title: &str,
    url: &str,
    fetched_at: &str,
    body: &str,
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
                "content_type": "text/plain",
                "content_base64": b64(body.as_bytes()),
                "meta": {"url": url, "fetched_at": fetched_at},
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

async fn plan_with(
    pg: &support::Pg,
    seeded: &support::Seeded,
    repository_id: Uuid,
    article_html: &str,
    dossier_source_toml: &str,
    captures: Value,
) -> (Value, String) {
    let html = document(
        pg,
        seeded,
        "article",
        "text/html",
        &b64(article_html.as_bytes()),
    )
    .await;
    let dossier_toml = certified_dossier_toml(pg, seeded, dossier_source_toml).await;
    let toml = document(
        pg,
        seeded,
        "research",
        "text/plain",
        &b64(dossier_toml.as_bytes()),
    )
    .await;
    let png = document(pg, seeded, "og", "image/png", PNG_1X1).await;
    let mut input = json!({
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
    });
    if !captures.is_null() {
        input["captures"] = captures;
    }
    (input, dossier_toml)
}

/// `@verify=B023SRC.8` — publishing preserves existing base `web/index.json` rows and capture
/// files while appending the new capture, and refuses a base row whose file is missing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn publish_preserves_existing_base_capture_index() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
    let github = blog_support::GitHubStub::start().await;

    let web_dir = format!("docs/blog/research/{SLUG}/web/");
    let old_url = "https://www.lean.org/lexicon-terms/visual-management/";
    let old_md_path = format!("{web_dir}old-lean-capture.md");
    let old_body = b"The Lean Enterprise Institute lexicon defines visual management.\n";
    let old_sha = conveyor_blog::sha256_hex(old_body);
    let base_index = json!([{
        "url": old_url,
        "fetched_at": "2026-12-17T08:58:40Z",
        "text_path": old_md_path,
        "title": "Visual Management - Lean Enterprise Institute",
        "text_sha256": old_sha,
    }]);
    github.add_base_file(
        &format!("{web_dir}index.json"),
        format!("{}\n", serde_json::to_string_pretty(&base_index).unwrap()).as_bytes(),
    );
    github.add_base_file(&old_md_path, old_body);

    let new_url = "https://example.org/new-capture";
    let new_doc = capture_document(
        &pg,
        &seeded,
        "New capture",
        new_url,
        "2026-12-20T00:00:00Z",
        "A new captured secondary source for the article.\n",
    )
    .await;
    let (publish_input, dossier_toml) = plan_with(
        &pg,
        &seeded,
        repository_id,
        ARTICLE_HTML,
        DOSSIER_TOML,
        json!([{
            "document_id": new_doc,
            "url": new_url,
            "fetched_at": "2026-12-20T00:00:00Z",
            "title": "New capture",
        }]),
    )
    .await;
    assert!(
        dossier_toml.contains("stable_id = \"c"),
        "merged dossier artefact names a stable claim id: {dossier_toml}"
    );

    let outcome = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.publish", seeded.user_id, publish_input),
        Default::default(),
        github.sources(),
    )
    .await
    .unwrap_or_else(|error| panic!("blog.publish refused: {} — {}", error.code, error.detail));
    assert_eq!(outcome.status, 201, "{}", outcome.body);

    let index_bytes = github
        .created_file_bytes(&format!("{web_dir}index.json"))
        .expect("the created index.json");
    let rows: Value = serde_json::from_slice(&index_bytes).expect("valid index JSON");
    let rows = rows.as_array().expect("index array");
    assert_eq!(rows.len(), 2, "both base and new rows: {rows:?}");
    assert!(
        rows.iter()
            .any(|row| row["url"] == old_url && row["text_path"] == old_md_path),
        "the reviewed base capture row is preserved: {rows:?}"
    );
    assert!(
        rows.iter().any(|row| row["url"] == new_url),
        "the new capture row is present: {rows:?}"
    );
    assert!(
        github.created_tree_paths().contains(&old_md_path),
        "the base capture file stays in the created tree"
    );

    // A base row whose referenced capture file is missing refuses typed before any write.
    let github_missing = blog_support::GitHubStub::start().await;
    let missing_index = json!([{
        "url": old_url,
        "fetched_at": "2026-12-17T08:58:40Z",
        "text_path": old_md_path,
        "title": "Visual Management - Lean Enterprise Institute",
        "text_sha256": old_sha,
    }]);
    github_missing.add_base_file(
        &format!("{web_dir}index.json"),
        format!(
            "{}\n",
            serde_json::to_string_pretty(&missing_index).unwrap()
        )
        .as_bytes(),
    );
    let (missing_input, _) = plan_with(
        &pg,
        &seeded,
        repository_id,
        ARTICLE_HTML,
        DOSSIER_TOML,
        json!([{
            "document_id": new_doc,
            "url": new_url,
            "fetched_at": "2026-12-20T00:00:00Z",
            "title": "New capture",
        }]),
    )
    .await;
    let refused = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.publish", seeded.user_id, missing_input),
        Default::default(),
        github_missing.sources(),
    )
    .await
    .expect_err("a base row with a missing file refuses");
    assert_eq!(refused.code, "capture_index_invalid", "{refused:?}");
    assert!(
        github_missing
            .calls()
            .iter()
            .all(|call| call.method == "GET"),
        "no branch, commit or PR is created after the refusal: {:?}",
        github_missing.calls()
    );

    // A base row whose text_sha256 disagrees with the base file refuses typed too.
    let github_mismatch = blog_support::GitHubStub::start().await;
    let mut mismatch_index = missing_index.clone();
    mismatch_index[0]["text_sha256"] = json!("b".repeat(64));
    github_mismatch.add_base_file(
        &format!("{web_dir}index.json"),
        format!(
            "{}\n",
            serde_json::to_string_pretty(&mismatch_index).unwrap()
        )
        .as_bytes(),
    );
    github_mismatch.add_base_file(&old_md_path, old_body);
    let (mismatch_input, _) = plan_with(
        &pg,
        &seeded,
        repository_id,
        ARTICLE_HTML,
        DOSSIER_TOML,
        json!([{
            "document_id": new_doc,
            "url": new_url,
            "fetched_at": "2026-12-20T00:00:00Z",
            "title": "New capture",
        }]),
    )
    .await;
    let refused_mismatch = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.publish", seeded.user_id, mismatch_input),
        Default::default(),
        github_mismatch.sources(),
    )
    .await
    .expect_err("a base row with a disagreeing text_sha256 refuses");
    assert_eq!(
        refused_mismatch.code, "capture_index_invalid",
        "{refused_mismatch:?}"
    );

    // A base capture fetched after the article published date refuses before any write.
    let github_future = blog_support::GitHubStub::start().await;
    let mut future_index = base_index.clone();
    future_index[0]["fetched_at"] = json!("2026-12-22T00:00:00Z");
    github_future.add_base_file(
        &format!("{web_dir}index.json"),
        format!("{}\n", serde_json::to_string_pretty(&future_index).unwrap()).as_bytes(),
    );
    github_future.add_base_file(&old_md_path, old_body);
    let (future_input, _) = plan_with(
        &pg,
        &seeded,
        repository_id,
        ARTICLE_HTML,
        DOSSIER_TOML,
        json!([{
            "document_id": new_doc,
            "url": new_url,
            "fetched_at": "2026-12-20T00:00:00Z",
            "title": "New capture",
        }]),
    )
    .await;
    let refused_future = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.publish", seeded.user_id, future_input),
        Default::default(),
        github_future.sources(),
    )
    .await
    .expect_err("a base capture fetched after published refuses");
    assert_eq!(
        refused_future.code, "date_after_published",
        "{refused_future:?}"
    );
    assert!(
        github_future
            .calls()
            .iter()
            .all(|call| call.method == "GET"),
        "no branch, commit or PR is created after the refusal: {:?}",
        github_future.calls()
    );
}

/// `@verify=B023SRC.9` — publish refuses a repository-document capture URL and capture/artefact
/// dates after the article manifest published date, before any write transport call.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn publish_refuses_repo_document_capture_and_post_published_dates() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;

    // 1. Repository-document capture URLs: blob, raw, and a bare repository path.
    for repo_url in [
        "https://github.com/nonagenticai/conveyor/blob/main/docs/design/GEMBA-WALK-PRESENCE.md",
        "https://github.com/nonagenticai/conveyor/raw/main/docs/design/GEMBA-WALK-PRESENCE.md",
        "docs/design/GEMBA-WALK-PRESENCE.md",
    ] {
        let github = blog_support::GitHubStub::start().await;
        let repo_doc = capture_document(
            &pg,
            &seeded,
            "design doc",
            repo_url,
            "2026-12-21T07:15:56Z",
            "Presence is a computed read.\n",
        )
        .await;
        let (repo_input, _) = plan_with(
            &pg,
            &seeded,
            repository_id,
            ARTICLE_HTML,
            DOSSIER_TOML,
            json!([{"document_id": repo_doc, "url": repo_url}]),
        )
        .await;
        let repo_refused = conveyor_actions::invoke_with_build(
            &pg.runtime,
            registry(),
            seeded.tenant,
            blog_support::request("blog.publish", seeded.user_id, repo_input),
            Default::default(),
            github.sources(),
        )
        .await
        .expect_err("a repository-document capture refuses");
        assert_eq!(
            repo_refused.code, "source_capture_invalid",
            "repository reference {repo_url:?}: {repo_refused:?}"
        );
        assert!(
            github.calls().is_empty(),
            "repository-document capture refuses before any transport call: {:?}",
            github.calls()
        );
    }

    // 2. Dossier artefact dated after the article manifest published date.
    let dated_article =
        format!("<!--build\npublished: 2026-12-18\nupdated: 2026-12-18\n-->\n{ARTICLE_BODY}");
    let late_dossier = DOSSIER_TOML.replace("2026-12-01", "2026-12-19");
    let github_late = blog_support::GitHubStub::start().await;
    let (late_input, late_dossier_toml) = plan_with(
        &pg,
        &seeded,
        repository_id,
        &dated_article,
        &late_dossier,
        Value::Null,
    )
    .await;
    // The merged artefact row carries a stable claim id, typed kind, non-empty ref and valid date.
    let parsed = conveyor_blog::model::Dossier::parse_toml(&late_dossier_toml)
        .expect("merged dossier parses");
    let artefact = parsed.artefact.first().expect("one artefact row");
    assert!(
        artefact.claim.starts_with('c')
            && artefact.claim.len() == 13
            && artefact.claim[1..].bytes().all(|b| b.is_ascii_hexdigit()),
        "artefact claim is a stable id: {}",
        artefact.claim
    );
    assert_eq!(artefact.kind.as_deref(), Some("repo_path"));
    assert!(!artefact.reference.trim().is_empty());
    assert!(
        chrono::NaiveDate::parse_from_str(&artefact.date, "%Y-%m-%d").is_ok(),
        "artefact date is a valid ISO date: {}",
        artefact.date
    );
    let late_refused = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.publish", seeded.user_id, late_input),
        Default::default(),
        github_late.sources(),
    )
    .await
    .expect_err("a dossier artefact after published refuses");
    assert_eq!(
        late_refused.code, "date_after_published",
        "{late_refused:?}"
    );
    assert!(
        github_late.calls().is_empty(),
        "artifact date refusal happens before any transport call: {:?}",
        github_late.calls()
    );

    // 3. Capture fetched after the article manifest published date.
    let github_capture = blog_support::GitHubStub::start().await;
    let late_url = "https://example.org/late-capture";
    let late_capture = capture_document(
        &pg,
        &seeded,
        "late capture",
        late_url,
        "2026-12-21T07:15:56Z",
        "Captured after publication date.\n",
    )
    .await;
    let (capture_input, _) = plan_with(
        &pg,
        &seeded,
        repository_id,
        &dated_article,
        DOSSIER_TOML,
        json!([{
            "document_id": late_capture,
            "url": late_url,
            "fetched_at": "2026-12-21T07:15:56Z",
        }]),
    )
    .await;
    let capture_refused = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.publish", seeded.user_id, capture_input),
        Default::default(),
        github_capture.sources(),
    )
    .await
    .expect_err("a capture fetched after published refuses");
    assert_eq!(
        capture_refused.code, "date_after_published",
        "{capture_refused:?}"
    );
    assert!(
        github_capture.calls().is_empty(),
        "capture date refusal happens before any transport call: {:?}",
        github_capture.calls()
    );

    // 4. Missing manifest, unparseable published date and unparseable fetched_at refuse before
    // any transport call, so the date ordering cannot be skipped.
    for (label, html) in [
        ("no manifest", ARTICLE_BODY),
        (
            "unparseable published",
            "<!--build\npublished: 2026-12-99\nupdated: 2026-12-18\n-->\n<!doctype html><main></main>",
        ),
    ] {
        let github_bad = blog_support::GitHubStub::start().await;
        let (bad_input, _) =
            plan_with(&pg, &seeded, repository_id, html, DOSSIER_TOML, Value::Null).await;
        let bad_refused = conveyor_actions::invoke_with_build(
            &pg.runtime,
            registry(),
            seeded.tenant,
            blog_support::request("blog.publish", seeded.user_id, bad_input),
            Default::default(),
            github_bad.sources(),
        )
        .await
        .expect_err("an article without a valid published date refuses");
        assert_eq!(
            bad_refused.code, "manifest_published_invalid",
            "{label}: {bad_refused:?}"
        );
        assert!(
            github_bad.calls().is_empty(),
            "{label} refuses before any transport call: {:?}",
            github_bad.calls()
        );
    }

    let github_bad_fetch = blog_support::GitHubStub::start().await;
    let bad_fetch_url = "https://example.org/bad-date-capture";
    let bad_fetch_capture = capture_document(
        &pg,
        &seeded,
        "bad date capture",
        bad_fetch_url,
        "not-a-date",
        "Captured with an unparseable date.\n",
    )
    .await;
    let (bad_fetch_input, _) = plan_with(
        &pg,
        &seeded,
        repository_id,
        ARTICLE_HTML,
        DOSSIER_TOML,
        json!([{
            "document_id": bad_fetch_capture,
            "url": bad_fetch_url,
            "fetched_at": "not-a-date",
        }]),
    )
    .await;
    let bad_fetch_refused = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.publish", seeded.user_id, bad_fetch_input),
        Default::default(),
        github_bad_fetch.sources(),
    )
    .await
    .expect_err("an unparseable capture fetched_at refuses");
    assert_eq!(
        bad_fetch_refused.code, "capture_date_invalid",
        "{bad_fetch_refused:?}"
    );
    assert!(
        github_bad_fetch.calls().is_empty(),
        "unparseable capture date refuses before any transport call: {:?}",
        github_bad_fetch.calls()
    );
}

/// `@verify=BLOGDATE.5` — a manifest whose publication date is the latest evidence date
/// (2026-12-22) publishes with a capture fetched 2026-12-22 and a dossier artefact dated
/// 2026-12-19; this is the manifest `blog.contract_build` produces for the live B-023 rerun.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn publish_accepts_manifest_date_matching_latest_evidence() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
    let github = blog_support::GitHubStub::start().await;

    let article =
        format!("<!--build\npublished: 2026-12-22\nupdated: 2026-12-22\n-->\n{ARTICLE_BODY}");
    let dossier = DOSSIER_TOML.replace("2026-12-01", "2026-12-19");
    let url = "https://example.org/live-capture";
    let capture = capture_document(
        &pg,
        &seeded,
        "Live capture",
        url,
        "2026-12-22T08:00:00Z",
        "Captured on the run day for the article.\n",
    )
    .await;
    let (input, _) = plan_with(
        &pg,
        &seeded,
        repository_id,
        &article,
        &dossier,
        json!([{
            "document_id": capture,
            "url": url,
            "fetched_at": "2026-12-22T08:00:00Z",
            "title": "Live capture",
        }]),
    )
    .await;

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
    assert_eq!(outcome.body["output"]["adopted"], json!(false));
    let tree_paths = github.created_tree_paths();
    assert!(
        tree_paths.contains(&"docs/blog/research/lineage-article/web/index.json".to_owned()),
        "the capture index reaches the created tree: {tree_paths:?}"
    );
    let published = github
        .created_file_bytes("blog/lineage-article.html")
        .expect("the article reaches the created tree");
    let published = String::from_utf8(published).expect("the published article is UTF-8");
    assert!(
        published.contains("published: 2026-12-22"),
        "the manifest carries the run-day publication date: {published}"
    );
}

/// `@verify=BLOGDATE.6` — a stale manifest dated 2026-12-18 still refuses a capture fetched
/// 2026-12-22 with `date_after_published` before any write transport call; the #3287 ordering
/// intent survives the stale-date fix.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn publish_refuses_capture_after_stale_manifest_date() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
    let github = blog_support::GitHubStub::start().await;

    let article =
        format!("<!--build\npublished: 2026-12-18\nupdated: 2026-12-18\n-->\n{ARTICLE_BODY}");
    let url = "https://example.org/late-live-capture";
    let capture = capture_document(
        &pg,
        &seeded,
        "Late live capture",
        url,
        "2026-12-22T08:00:00Z",
        "Captured after the stale manifest date.\n",
    )
    .await;
    let (input, _) = plan_with(
        &pg,
        &seeded,
        repository_id,
        &article,
        DOSSIER_TOML,
        json!([{
            "document_id": capture,
            "url": url,
            "fetched_at": "2026-12-22T08:00:00Z",
            "title": "Late live capture",
        }]),
    )
    .await;

    let refused = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.publish", seeded.user_id, input),
        Default::default(),
        github.sources(),
    )
    .await
    .expect_err("a capture fetched after the stale manifest date refuses");
    assert_eq!(refused.code, "date_after_published", "{refused:?}");
    assert!(
        github.calls().is_empty(),
        "the date refusal happens before any transport call: {:?}",
        github.calls()
    );
}

/// `@verify=B023FID.3` — publish refuses a dossier claim that adds content absent from the
/// shipped capture bytes, naming the unsupported terms, before any transport write.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn publish_refuses_dossier_claim_unsupported_by_capture() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-b023-pub-fidelity", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
    let github = blog_support::GitHubStub::start().await;
    let url = "https://www.lean.org/lexicon-terms/visual-management/";
    let capture_body = "Visual Management - Lean Enterprise Institute\nVisual Management\nThe placement in plain view of all tools, parts, production activities, and indicators of production system performance, so the status of the system can be understood at a glance by everyone involved.\nSee:\nAndon\n;\nJidoka";
    let bad_claim = "Visual management is defined by the Lean Enterprise Institute as a technique that makes information visible so that problems and status can be understood at a glance by anyone in the workplace.";
    let dossier = format!(
        r#"
[meta]
slug = "{SLUG}"
title = "Lineage article"

[[source]]
id = "imai-gemba-kaizen"
kind = "secondary"
url = "{url}"

[[source.claim]]
text = "{bad_claim}"
kind = "secondary"
sections = "Visual Management definition"
url = "{url}"
"#
    );
    let capture = capture_document(
        &pg,
        &seeded,
        "Visual Management - Lean Enterprise Institute",
        url,
        "2026-12-20T00:00:00Z",
        capture_body,
    )
    .await;
    let (input, _) = plan_with(
        &pg,
        &seeded,
        repository_id,
        ARTICLE_HTML,
        &dossier,
        json!([{
            "document_id": capture,
            "url": url,
            "fetched_at": "2026-12-20T00:00:00Z",
            "title": "Visual Management - Lean Enterprise Institute",
        }]),
    )
    .await;
    let refused = publish_with(&pg, &seeded, &github, input)
        .await
        .expect_err("an ungrounded dossier claim refuses publish");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "claim_not_grounded_in_capture", "{refused:?}");
    for term in [
        "technique",
        "problems",
        "workplace",
        "information",
        "visible",
    ] {
        assert!(
            refused.detail.contains(term),
            "the refusal names unsupported term {term:?}: {}",
            refused.detail
        );
    }
    assert!(
        github.calls().is_empty(),
        "no branch, commit or PR is created after the refusal: {:?}",
        github.calls()
    );
}

/// `@verify=B023CAP.1` — a recapture of the same URL with changed bytes preserves the prior base
/// index row and capture file and adds the new capture under a distinct deterministic path; an
/// identical-byte recapture keeps the base row only.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn publish_recapture_preserves_prior_capture_and_adds_distinct_file() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-b023-recapture", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
    let github = blog_support::GitHubStub::start().await;
    let web_dir = format!("docs/blog/research/{SLUG}/web/");
    let url = "https://www.lean.org/lexicon-terms/visual-management/";
    let old_md_path = format!(
        "{web_dir}{}.md",
        conveyor_actions::blog::publish::capture_stem(url)
    );
    let old_body =
        "Visual Management - Lean Enterprise Institute\n\nThe old reviewed capture text.\n";
    let old_sha = conveyor_blog::sha256_hex(old_body.as_bytes());
    let base_index = json!([{
        "url": url,
        "fetched_at": "2026-12-17T08:58:40Z",
        "text_path": old_md_path,
        "title": "Visual Management - Lean Enterprise Institute",
        "text_sha256": old_sha,
    }]);
    github.add_base_file(
        &format!("{web_dir}index.json"),
        format!("{}\n", serde_json::to_string_pretty(&base_index).unwrap()).as_bytes(),
    );
    github.add_base_file(&old_md_path, old_body.as_bytes());

    let new_body = "Visual Management - Lean Enterprise Institute\nVisual Management\nThe placement in plain view of all tools, parts, production activities, and indicators of production system performance, so the status of the system can be understood at a glance by everyone involved.\n";
    let new_sha = conveyor_blog::sha256_hex(new_body.as_bytes());
    let new_doc = capture_document(
        &pg,
        &seeded,
        "Visual Management - Lean Enterprise Institute",
        url,
        "2026-12-20T00:00:00Z",
        new_body,
    )
    .await;
    let captures = json!([{
        "document_id": new_doc,
        "url": url,
        "fetched_at": "2026-12-20T00:00:00Z",
        "title": "Visual Management - Lean Enterprise Institute",
    }]);
    let (input, _) = plan_with(
        &pg,
        &seeded,
        repository_id,
        ARTICLE_HTML,
        DOSSIER_TOML,
        captures.clone(),
    )
    .await;
    let outcome = publish_with(&pg, &seeded, &github, input)
        .await
        .unwrap_or_else(|error| {
            panic!(
                "recapture publish refused: {} — {}",
                error.code, error.detail
            )
        });
    assert_eq!(outcome.status, 201, "{}", outcome.body);

    let index_bytes = github
        .created_file_bytes(&format!("{web_dir}index.json"))
        .expect("the created index.json");
    let rows: Value = serde_json::from_slice(&index_bytes).expect("valid index JSON");
    let rows = rows.as_array().expect("index array");
    assert_eq!(
        rows.len(),
        2,
        "the prior and new rows both remain: {rows:?}"
    );
    let old_row = rows
        .iter()
        .find(|row| row["url"] == url && row["text_sha256"] == old_sha)
        .unwrap_or_else(|| panic!("the reviewed base capture row is preserved: {rows:?}"));
    assert_eq!(old_row["text_path"], json!(old_md_path));
    assert_eq!(
        github.created_file_bytes(&old_md_path).as_deref(),
        Some(old_body.as_bytes()),
        "the reviewed base capture file stays byte-identical in the created tree"
    );
    let new_row = rows
        .iter()
        .find(|row| row["url"] == url && row["text_sha256"] == new_sha)
        .unwrap_or_else(|| panic!("the new capture row is present: {rows:?}"));
    let new_md_path = new_row["text_path"].as_str().expect("new text_path");
    assert_ne!(
        new_md_path, old_md_path,
        "the recapture does not overwrite the reviewed base file path"
    );
    assert!(new_md_path.ends_with(".md") && new_md_path.starts_with(&web_dir));
    assert_eq!(
        github.created_file_bytes(new_md_path).as_deref(),
        Some(new_body.as_bytes()),
        "the new capture file carries the new bytes"
    );
    let sidecar: Value = serde_json::from_slice(
        &github
            .created_file_bytes(&new_md_path.replace(".md", ".json"))
            .expect("new capture sidecar"),
    )
    .expect("sidecar parses");
    assert_eq!(sidecar["text_path"], json!(new_md_path));
    assert_eq!(sidecar["text_sha256"], json!(new_sha));

    // Identical-byte recapture: the base row/file stays and no duplicate row is added.
    let pg2 = support::Pg::fresh().await;
    let seeded2 = support::seed(&pg2, "dev-b023-recapture-same", "alice", "Alice").await;
    let repository_id2 = repository(&pg2, &seeded2).await;
    let github2 = blog_support::GitHubStub::start().await;
    let same_body = "Visual Management - Lean Enterprise Institute\n\nSame capture text.\n";
    let same_sha = conveyor_blog::sha256_hex(same_body.as_bytes());
    let base_path = format!(
        "{web_dir}{}.md",
        conveyor_actions::blog::publish::capture_stem(url)
    );
    let base_same = json!([{
        "url": url,
        "fetched_at": "2026-12-17T08:58:40Z",
        "text_path": base_path,
        "title": "Visual Management - Lean Enterprise Institute",
        "text_sha256": same_sha,
    }]);
    github2.add_base_file(
        &format!("{web_dir}index.json"),
        format!("{}\n", serde_json::to_string_pretty(&base_same).unwrap()).as_bytes(),
    );
    github2.add_base_file(&base_path, same_body.as_bytes());
    let same_doc = capture_document(
        &pg2,
        &seeded2,
        "Visual Management - Lean Enterprise Institute",
        url,
        "2026-12-20T00:00:00Z",
        same_body,
    )
    .await;
    let (input2, _) = plan_with(
        &pg2,
        &seeded2,
        repository_id2,
        ARTICLE_HTML,
        DOSSIER_TOML,
        json!([{
            "document_id": same_doc,
            "url": url,
            "fetched_at": "2026-12-20T00:00:00Z",
            "title": "Visual Management - Lean Enterprise Institute",
        }]),
    )
    .await;
    let outcome2 = publish_with(&pg2, &seeded2, &github2, input2)
        .await
        .unwrap_or_else(|error| {
            panic!(
                "same capture publish refused: {} — {}",
                error.code, error.detail
            )
        });
    assert_eq!(outcome2.status, 201, "{}", outcome2.body);
    let rows2: Value = serde_json::from_slice(
        &github2
            .created_file_bytes(&format!("{web_dir}index.json"))
            .expect("index"),
    )
    .expect("index parses");
    let rows2 = rows2.as_array().expect("array");
    assert_eq!(
        rows2.len(),
        1,
        "an identical recapture adds no duplicate row: {rows2:?}"
    );
    assert_eq!(rows2[0]["text_path"], json!(base_path));
    assert_eq!(rows2[0]["text_sha256"], json!(same_sha));
}
