//! #2377 U3 — `site.publish` opens one PR, adopts it on a repeat of the same plan, refuses a
//! changed plan, never merges, and `site.verify` fails on a missing marker.
//!
//! @verify=U3-SITE-PUBLISH.1 publishing twice on one snapshot/plan adopts the same PR.
//! @verify=U3-SITE-PUBLISH.2 a changed plan refuses (`409 site_plan_changed`).
//! @verify=U3-SITE-PUBLISH.3 the merge stays human: the transport records zero merge calls.
//! @verify=U3-SITE-VERIFY.1 `site.verify` reads the published branch and proves the plan marker.
//! @verify=U3-SITE-VERIFY.2 `site.verify` fails `422 site_marker_missing` when a marker is gone.

mod blog_support;
mod support;

use conveyor_actions::{ActionError, InvokeOutcome, invoke_with_build, registry};
use serde_json::{Value, json};
use uuid::Uuid;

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

fn snapshot() -> Value {
    json!({
        "site": "acme",
        "pages": [
            {
                "path": "/",
                "sections": [
                    {
                        "kind": "hero",
                        "props": {"headline": {"type": "text", "value": "Acme home"}}
                    },
                    {"kind": "faq"}
                ],
                "locales": [
                    {"locale": "en", "title": "Home"},
                    {"locale": "nl", "title": "Start"}
                ]
            },
            {
                "path": "/about",
                "sections": [{"kind": "prose"}],
                "locales": [{"locale": "en", "title": "About"}]
            }
        ]
    })
}

async fn call(
    pg: &support::Pg,
    seeded: &support::Seeded,
    github: &blog_support::GitHubStub,
    action: &str,
    input: Value,
) -> Result<InvokeOutcome, ActionError> {
    invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(action, seeded.user_id, input),
        Default::default(),
        github.sources(),
    )
    .await
}

fn publish_input(repository_id: Uuid, snapshot: &Value) -> Value {
    json!({
        "repository_id": repository_id,
        "base": "main",
        "site": snapshot["site"],
        "pages": snapshot["pages"],
    })
}

/// @verify=U3-SITE-PUBLISH.1
/// @verify=U3-SITE-PUBLISH.2
/// @verify=U3-SITE-PUBLISH.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn publish_adopts_the_same_plan_refuses_a_changed_one_and_never_merges() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
    let github = blog_support::GitHubStub::start().await;
    let input = publish_input(repository_id, &snapshot());

    let first = call(&pg, &seeded, &github, "site.publish", input.clone())
        .await
        .unwrap_or_else(|error| panic!("site.publish refused: {} — {}", error.code, error.detail));
    assert_eq!(first.status, 201, "{}", first.body);
    let output = &first.body["output"];
    assert_eq!(output["adopted"], json!(false));
    assert_eq!(output["site"], json!("acme"));
    assert_eq!(output["branch"], json!("site/acme"));
    let plan_sha = output["plan_sha"].as_str().expect("plan_sha").to_owned();
    let pr_number = output["pr_number"].clone();
    let pr_url = output["pr_url"].clone();
    let files: Vec<&str> = output["files"]
        .as_array()
        .expect("files")
        .iter()
        .map(|value| value.as_str().expect("file path"))
        .collect();
    assert_eq!(
        files,
        vec!["en/about/index.html", "en/index.html", "nl/index.html"]
    );

    // Every rendered page carries the plan marker.
    let marker = format!("<meta name=\"conveyor-site-plan\" content=\"{plan_sha}\">");
    let marked = {
        let state = github.state.lock().expect("gh");
        state
            .blobs
            .values()
            .filter(|bytes| {
                std::str::from_utf8(bytes.as_slice())
                    .map(|text| text.contains(&marker))
                    .unwrap_or(false)
            })
            .count()
    };
    assert_eq!(marked, 3, "one marker on each rendered page");

    // One branch, one commit, one PR — and no merge call.
    assert_eq!(github.count("POST", "/git/refs"), 1, "one branch");
    assert_eq!(github.count("POST", "/git/commits"), 1, "one commit");
    assert_eq!(github.count("POST", "/pulls"), 1, "one pull request");
    assert!(github.merge_calls().is_empty(), "conveyor never merges");

    // Publishing the same snapshot again adopts the existing PR.
    let second = call(&pg, &seeded, &github, "site.publish", input)
        .await
        .expect("site.publish adopt");
    assert_eq!(second.status, 200, "{}", second.body);
    assert_eq!(second.body["output"]["adopted"], json!(true));
    assert_eq!(second.body["output"]["pr_number"], pr_number);
    assert_eq!(second.body["output"]["pr_url"], pr_url);
    assert_eq!(second.body["output"]["plan_sha"], json!(plan_sha));
    assert_eq!(github.count("POST", "/pulls"), 1, "still one PR");
    assert_eq!(github.count("POST", "/git/commits"), 1, "still one commit");

    // A changed plan on the same site is refused rather than rewriting or opening a second PR.
    let mut changed = snapshot();
    changed["pages"][0]["sections"][0]["props"]["headline"]["value"] = json!("Acme, changed");
    let error = call(
        &pg,
        &seeded,
        &github,
        "site.publish",
        publish_input(repository_id, &changed),
    )
    .await
    .expect_err("a changed plan refuses");
    assert_eq!(error.status, 409);
    assert_eq!(error.code, "site_plan_changed");
    assert_eq!(github.count("POST", "/pulls"), 1, "no second PR");
    assert!(github.merge_calls().is_empty(), "still never merges");
}

/// @verify=U3-SITE-VERIFY.1
/// @verify=U3-SITE-VERIFY.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn verify_proves_the_marker_and_fails_when_it_is_missing() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
    let github = blog_support::GitHubStub::start().await;

    let published = call(
        &pg,
        &seeded,
        &github,
        "site.publish",
        publish_input(repository_id, &snapshot()),
    )
    .await
    .unwrap_or_else(|error| panic!("site.publish refused: {} — {}", error.code, error.detail));
    let plan_sha = published.body["output"]["plan_sha"]
        .as_str()
        .expect("plan_sha")
        .to_owned();

    let verified = call(
        &pg,
        &seeded,
        &github,
        "site.verify",
        json!({"site": "acme", "plan_sha": plan_sha}),
    )
    .await
    .unwrap_or_else(|error| panic!("site.verify refused: {} — {}", error.code, error.detail));
    assert_eq!(verified.status, 200, "{}", verified.body);
    let output = &verified.body["output"];
    assert_eq!(output["verified"], json!(true));
    assert_eq!(output["branch"], json!("site/acme"));
    assert_eq!(output["plan_sha"], json!(plan_sha));
    let files = output["files"].as_array().expect("files");
    assert_eq!(files.len(), 3);
    assert!(
        files
            .iter()
            .all(|file| file["marker_present"] == json!(true))
    );

    // Remove the marker from every published blob: verification must fail on the missing marker.
    let marker = format!("<meta name=\"conveyor-site-plan\" content=\"{plan_sha}\">");
    {
        let mut state = github.state.lock().expect("gh");
        for bytes in state.blobs.values_mut() {
            let stripped = std::str::from_utf8(bytes)
                .ok()
                .filter(|text| text.contains(&marker))
                .map(|text| text.replace(&marker, "").into_bytes());
            if let Some(stripped) = stripped {
                *bytes = stripped;
            }
        }
    }
    let error = call(
        &pg,
        &seeded,
        &github,
        "site.verify",
        json!({"site": "acme", "plan_sha": plan_sha}),
    )
    .await
    .expect_err("a missing marker fails");
    assert_eq!(error.status, 422);
    assert_eq!(error.code, "site_marker_missing");
}
