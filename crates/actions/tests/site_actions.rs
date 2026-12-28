//! @verify=SITE-PUBLISH-ONE-PR / @verify=SITE-PUBLISH-ADOPT / @verify=SITE-PUBLISH-INVALID /
//! @verify=SITE-VERIFY-MATCH / @verify=SITE-VERIFY-REJECT — `site.publish` opens exactly one
//! branch, commit and PR from the planned snapshot, adopts that PR on a second publish of the same
//! snapshot, never merges, and `site.verify` fetches the live URL and fails on a missing marker.

use crate::blog_support;
use crate::support;

use std::sync::{Arc, Mutex};

use axum::Router;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};
use conveyor_actions::{invoke, invoke_with_build, registry};
use serde_json::{Value, json};
use uuid::Uuid;

fn snapshot() -> Value {
    json!({
        "site": "care-bus",
        "pages": [
            {
                "path": "/",
                "sections": [
                    {
                        "kind": "hero",
                        "props": {
                            "headline": {"type": "text", "value": "Care, connected."}
                        }
                    },
                    {"kind": "faq", "props": {}}
                ],
                "locales": [
                    {"locale": "en", "title": "Home"},
                    {"locale": "nl", "title": "Start"}
                ]
            },
            {
                "path": "/about",
                "sections": [{"kind": "prose", "props": {}}],
                "locales": [{"locale": "en", "title": "About"}]
            }
        ]
    })
}

fn publish_input(repository_id: Uuid, snapshot: Value) -> Value {
    json!({
        "repository_id": repository_id,
        "base": "main",
        "snapshot": snapshot,
    })
}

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

async fn publish(
    pg: &support::Pg,
    seeded: &support::Seeded,
    github: &blog_support::GitHubStub,
    input: Value,
) -> Result<conveyor_actions::InvokeOutcome, conveyor_actions::ActionError> {
    invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("site.publish", seeded.user_id, input),
        Default::default(),
        github.sources(),
    )
    .await
}

/// A sealed GitHub App credential publishes with a minted installation token, never the JSON.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn publish_with_an_app_credential_mints_an_installation_token() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let credential = blog_support::app_credential_json();
    let repository_id =
        repository_with_credential(&pg, &seeded, credential.as_bytes(), Some("131797507")).await;
    let github = blog_support::GitHubStub::start().await;
    publish(
        &pg,
        &seeded,
        &github,
        publish_input(repository_id, snapshot()),
    )
    .await
    .unwrap_or_else(|error| panic!("site.publish refused: {} — {}", error.code, error.detail));

    let calls = github.calls();
    let mints = calls
        .iter()
        .filter(|call| call.path == "/app/installations/131797507/access_tokens")
        .count();
    assert_eq!(mints, 1, "one installation token mint");
    for call in &calls {
        if call.path.starts_with("/repos/") {
            assert_eq!(
                call.header("authorization"),
                Some("Bearer ghs_installation_token"),
                "{} {}",
                call.method,
                call.path
            );
        }
        assert!(
            call.headers
                .iter()
                .all(|(_, value)| !value.contains("private_key_pem")),
            "{} {} carried the App credential",
            call.method,
            call.path
        );
    }
}

/// @verify=SITE-PUBLISH-ONE-PR — one plan, one branch, one commit, one PR, never a merge.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn one_pr_no_merge() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
    let github = blog_support::GitHubStub::start().await;

    // The plan is the authority for the hash and the target paths.
    let planned = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("site.plan", seeded.user_id, snapshot()),
    )
    .await
    .expect("site.plan");
    assert_eq!(planned.status, 200, "{}", planned.body);
    let plan_sha = planned.body["output"]["plan_sha"]
        .as_str()
        .expect("the plan sha")
        .to_owned();
    let expected_files: Vec<String> = planned.body["output"]["pages"]
        .as_array()
        .expect("pages")
        .iter()
        .flat_map(|page| {
            page["targets"]
                .as_array()
                .expect("targets")
                .iter()
                .map(|target| target["path"].as_str().expect("target path").to_owned())
        })
        .collect();
    assert_eq!(
        expected_files,
        vec!["en/index.html", "nl/index.html", "en/about/index.html"]
    );

    let outcome = invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "site.publish",
            seeded.user_id,
            publish_input(repository_id, snapshot()),
        ),
        Default::default(),
        github.sources(),
    )
    .await
    .unwrap_or_else(|error| panic!("site.publish refused: {} — {}", error.code, error.detail));

    assert_eq!(outcome.status, 201, "{}", outcome.body);
    let output = &outcome.body["output"];
    assert_eq!(output["adopted"], json!(false));
    assert_eq!(output["branch"], json!("site/care-bus"));
    assert_eq!(output["plan_sha"], json!(plan_sha));
    assert_eq!(output["files"], json!(expected_files));
    assert!(output["pr_number"].as_u64().is_some());
    assert!(
        output["pr_url"]
            .as_str()
            .is_some_and(|url| url.contains("/pull/"))
    );

    // The created tree carries every target.
    let tree_paths = github.created_tree_paths();
    for path in &expected_files {
        assert!(tree_paths.contains(path), "{path} in {tree_paths:?}");
    }

    // Each blob carries a rendered page with the plan marker and a section marker.
    {
        let state = github.state.lock().expect("gh");
        let blobs: Vec<String> = state
            .blobs
            .values()
            .map(|bytes| String::from_utf8_lossy(bytes).into_owned())
            .collect();
        assert!(
            blobs
                .iter()
                .any(|body| body.contains(&format!("content=\"{plan_sha}\""))),
            "the rendered page carries the plan marker"
        );
        assert!(
            blobs
                .iter()
                .any(|body| body.contains("<section data-kind=\"hero\"")),
            "the rendered page carries the section marker"
        );
    }

    // Exactly one branch, one commit, one PR; no merge.
    assert_eq!(github.count("POST", "/git/refs"), 1, "one branch");
    assert_eq!(github.count("POST", "/git/commits"), 1, "one commit");
    assert_eq!(github.count("POST", "/pulls"), 1, "one pull request");
    assert!(github.merge_calls().is_empty(), "conveyor never merges");

    // The commit is DCO-signed by the transport identity and names the plan.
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
    assert!(message.contains(&format!("plan: {plan_sha}")), "{message}");
}

/// @verify=SITE-PUBLISH-ADOPT — a retry adopts the open PR; a changed plan on the same site is
/// refused rather than opening a second PR.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn second_publish_adopts_pr() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
    let github = blog_support::GitHubStub::start().await;
    let input = publish_input(repository_id, snapshot());

    let first = publish(&pg, &seeded, &github, input.clone())
        .await
        .expect("the first publish");
    assert_eq!(first.status, 201, "{}", first.body);
    let number = first.body["output"]["pr_number"]
        .as_u64()
        .expect("the PR number");
    let branch = first.body["output"]["branch"].clone();
    let commit = first.body["output"]["commit_sha"].clone();

    let second = publish(&pg, &seeded, &github, input)
        .await
        .expect("the second publish adopts the PR");
    assert_eq!(second.status, 200, "{}", second.body);
    let output = &second.body["output"];
    assert_eq!(output["adopted"], json!(true));
    assert_eq!(output["pr_number"], json!(number));
    assert_eq!(output["branch"], branch);
    assert_eq!(output["commit_sha"], commit);
    assert_eq!(github.open_pull_count(), 1, "still exactly one open PR");
    assert_eq!(github.count("POST", "/git/refs"), 1, "no second branch");
    assert_eq!(github.count("POST", "/git/commits"), 1, "no second commit");
    assert_eq!(github.count("POST", "/pulls"), 1, "no second PR");

    // The same branch with a different snapshot is refused, not reused.
    let mut changed = snapshot();
    changed["pages"][0]["sections"][0]["props"]["headline"]["value"] = json!("Care, reconnected.");
    let refused = publish(&pg, &seeded, &github, publish_input(repository_id, changed))
        .await
        .expect_err("a changed plan on the same branch is refused");
    assert_eq!(refused.status, 409, "{refused:?}");
    assert_eq!(refused.code, "adopted_plan_changed");
    assert_eq!(github.open_pull_count(), 1, "no second PR");
    assert_eq!(github.count("POST", "/pulls"), 1, "no second PR call");
}

/// @verify=SITE-PUBLISH-INVALID — an invalid snapshot is refused before any transport call.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn invalid_snapshot_refused_before_transport() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
    let github = blog_support::GitHubStub::start().await;

    let mut invalid = snapshot();
    invalid["pages"][1]["path"] = json!("/");
    let refused = publish(&pg, &seeded, &github, publish_input(repository_id, invalid))
        .await
        .expect_err("a duplicate route is refused");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "action-invalid-input");
    assert!(
        refused
            .errors
            .iter()
            .any(|error| error.code == "duplicate_path"),
        "{refused:?}"
    );
    assert!(
        github.calls().is_empty(),
        "no transport call precedes the refusal: {:?}",
        github.calls()
    );
}

#[derive(Clone)]
struct PageStub {
    base: String,
    state: Arc<Mutex<PageState>>,
}

struct PageState {
    status: u16,
    body: String,
    requests: Vec<String>,
}

impl PageStub {
    async fn start(body: &str) -> PageStub {
        // The stub binds loopback; the deployed address policy refuses it. The link-local
        // metadata address stays refused even here (asserted by the caller).
        support::set_env("CONVEYOR_PROBE_ALLOW_LOOPBACK", "1");
        let stub = PageStub {
            base: String::new(),
            state: Arc::new(Mutex::new(PageState {
                status: 200,
                body: body.to_owned(),
                requests: Vec::new(),
            })),
        };
        let app = Router::new()
            .fallback(page_handler)
            .with_state(stub.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind page stub");
        let addr = listener.local_addr().expect("page stub addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        PageStub {
            base: format!("http://{addr}"),
            ..stub
        }
    }

    fn set(&self, status: u16, body: &str) {
        let mut state = self.state.lock().expect("page stub");
        state.status = status;
        state.body = body.to_owned();
    }

    fn requests(&self) -> Vec<String> {
        self.state.lock().expect("page stub").requests.clone()
    }
}

async fn page_handler(State(stub): State<PageStub>, request: Request) -> Response {
    let path = request.uri().path().to_owned();
    let (status, body) = {
        let mut state = stub.state.lock().expect("page stub");
        state.requests.push(path);
        (state.status, state.body.clone())
    };
    let status = StatusCode::from_u16(status).expect("status");
    (status, Html(body)).into_response()
}

async fn verify(
    pg: &support::Pg,
    seeded: &support::Seeded,
    input: Value,
) -> Result<conveyor_actions::InvokeOutcome, conveyor_actions::ActionError> {
    invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("site.verify", seeded.user_id, input),
        Default::default(),
        Default::default(),
    )
    .await
}

/// @verify=SITE-VERIFY-MATCH — the live fetch passes when every marker is served.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn verify_passes_when_markers_present() {
    let _serial = support::PROBE_ENV.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = PageStub::start(
        "<!doctype html><meta name=\"conveyor-plan-sha\" content=\"abc123\">\
         <section data-kind=\"hero\">",
    )
    .await;
    let input = json!({
        "url": format!("{}/en/index.html", stub.base),
        "markers": [
            "conveyor-plan-sha",
            "content=\"abc123\"",
            "data-kind=\"hero\"",
        ],
    });

    let outcome = invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("site.verify", seeded.user_id, input),
        Default::default(),
        Default::default(),
    )
    .await
    .expect("the live page verifies");

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    assert_eq!(output["verified"], json!(true));
    assert_eq!(output["status"], json!(200));
    assert_eq!(output["markers"].as_array().expect("markers").len(), 3);
    assert!(
        output["markers"]
            .as_array()
            .expect("markers")
            .iter()
            .all(|row| row["present"] == json!(true))
    );
    assert_eq!(
        stub.requests(),
        vec!["/en/index.html"],
        "exactly one fetch of the live URL"
    );
}

/// @verify=SITE-VERIFY-REJECT — a missing marker fails the verification, and bad input or a
/// non-2xx page refuses.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn verify_fails_on_a_missing_marker() {
    let _serial = support::PROBE_ENV.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub =
        PageStub::start("<!doctype html><meta name=\"conveyor-plan-sha\" content=\"abc123\">")
            .await;
    let url = format!("{}/en/index.html", stub.base);

    // One marker present, one absent: the verification fails and names the absent marker.
    let refused = verify(
        &pg,
        &seeded,
        json!({
            "url": url.clone(),
            "markers": ["conveyor-plan-sha", "data-kind=\"hero\""],
        }),
    )
    .await
    .expect_err("a missing marker fails");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "markers_missing");
    assert!(
        refused.detail.contains("data-kind=\"hero\""),
        "{}",
        refused.detail
    );
    assert!(
        !refused.detail.contains("conveyor-plan-sha"),
        "only the absent marker is named: {}",
        refused.detail
    );

    // A non-2xx answer is a refused verification, never a pass.
    stub.set(404, "missing");
    let unavailable = verify(
        &pg,
        &seeded,
        json!({"url": url.clone(), "markers": ["conveyor-plan-sha"]}),
    )
    .await
    .expect_err("a 404 is refused");
    assert_eq!(unavailable.status, 502, "{unavailable:?}");
    assert_eq!(unavailable.code, "site_unavailable");
    assert!(unavailable.detail.contains("404"), "{}", unavailable.detail);

    // Empty markers and non-http URLs are invalid input and make no fetch.
    let before = stub.requests().len();
    let empty = verify(&pg, &seeded, json!({"url": url.clone(), "markers": []}))
        .await
        .expect_err("no markers is refused");
    assert_eq!(empty.status, 422, "{empty:?}");
    assert_eq!(empty.code, "action-invalid-input");
    let bad_url = verify(
        &pg,
        &seeded,
        json!({"url": "ftp://example.test/", "markers": ["ok"]}),
    )
    .await
    .expect_err("a non-http url is refused");
    assert_eq!(bad_url.status, 422, "{bad_url:?}");
    assert_eq!(bad_url.errors[0].code, "invalid_url");
    // A link-local metadata target is refused by the destination policy even in the test process.
    let metadata = verify(
        &pg,
        &seeded,
        json!({"url": "http://169.254.169.254/latest/meta-data/", "markers": ["ok"]}),
    )
    .await
    .expect_err("the metadata address is refused");
    assert_eq!(metadata.status, 422, "{metadata:?}");
    assert_eq!(metadata.errors[0].code, "url_not_allowed");
    assert_eq!(
        stub.requests().len(),
        before,
        "invalid input makes no fetch"
    );
}
