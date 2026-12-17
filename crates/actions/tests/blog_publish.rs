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

/// @verify=GA.8 — a PAT credential keeps the existing `/user` DCO identity and one-PR path.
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
    rqs: RQ-1:supports\n\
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
    let expected = REGISTER_BASE.replacen(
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
    )
    .expect("the edit applies");
    let second = conveyor_actions::blog::publish::apply_register_edit(
        REGISTER_BASE.as_bytes(),
        &edit,
        "supports",
    )
    .expect("the edit applies identically");
    assert_eq!(first, second, "the applied bytes are deterministic");
    assert_eq!(String::from_utf8(first.clone()).expect("utf-8"), expected);
    let repeat = conveyor_actions::blog::publish::apply_register_edit(&first, &edit, "supports")
        .expect("a repeat listing is a no-op");
    assert_eq!(repeat, first, "the repeat edit is a no-op");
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

/// @verify=P4.7 — the verify entry reads the publish PR: an open PR with unfinished checks is
/// `pending` (never success) and starts no verify; a PR with no merged SHA is refused; once
/// merged with finished checks it starts `blog.verify_retrieval` pinned to the merge SHA.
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
            "knowledge_source_id": "site-blog",
            "site_base": site.base,
            "bearer_secret": "site.token",
        })
    };
    let verify_start = |pr_number: u64| {
        let input = input(pr_number);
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
    assert!(
        github
            .calls()
            .iter()
            .any(|call| call.path.ends_with(&format!("/git/commits/{merge_sha}"))),
        "the verify read the merge commit, not the PR head"
    );
}

const ARTICLE_WITH_TWO_RQS: &str = "<!--build\n\
    rqs: RQ-1:supports, RQ-2:context\n\
    -->\n\
    <main><section class=\"block\" id=\"evidence\"><p>A bounded queue sets the pace of the line.</p></section></main>";

const ARTICLE_WITHOUT_RQS: &str = "<!--build\n\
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
