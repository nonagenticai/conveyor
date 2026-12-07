//! @verify=B08.6 — the GitHub transport reads a PR and its check runs.
//!
//! Then: `get_pull` returns the PR state and head SHA, and `check_runs(sha)` returns each check's
//! name, status and conclusion. A local stub records the paths; no network leaves the box.

use axum::Router;
use axum::extract::State;
use axum::response::{IntoResponse, Response};
use conveyor_actions::integrations::github::{GitHub, RepoRef};
use serde_json::json;

#[derive(Clone, Default)]
struct Stub;

async fn handler(State(_): State<Stub>, request: axum::extract::Request) -> Response {
    let path = request.uri().path().to_owned();
    let value = match path.as_str() {
        // B08.6: one PR, whatever its state.
        "/repos/o/r/pulls/7" => json!({
            "number": 7,
            "state": "closed",
            "merged": true,
            "mergeable": false,
            "html_url": "https://github.example/o/r/pull/7",
            "head": {"sha": "head-sha-7", "ref": "publish/blog"}
        }),
        // B08.6: the check runs of that head.
        "/repos/o/r/commits/head-sha-7/check-runs" => json!({
            "total_count": 2,
            "check_runs": [
                {"name": "unit", "status": "completed", "conclusion": "success"},
                {"name": "e2e", "status": "in_progress", "conclusion": null}
            ]
        }),
        _ => {
            return (
                axum::http::StatusCode::NOT_FOUND,
                axum::Json(json!({"message": "no stub"})),
            )
                .into_response();
        }
    };
    (axum::http::StatusCode::OK, axum::Json(value)).into_response()
}

#[tokio::test]
async fn get_pull_and_check_runs_read_the_named_pr_and_commit() {
    let app = Router::new().fallback(handler).with_state(Stub);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let addr = listener.local_addr().expect("addr");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    let github = GitHub::with_api("test-token", &format!("http://{addr}")).expect("client");
    let repo = RepoRef {
        owner: "o".to_owned(),
        name: "r".to_owned(),
    };

    let pull = github.get_pull(&repo, 7).await.expect("get pull");
    assert_eq!(pull.number, 7);
    assert_eq!(pull.state, "closed");
    assert_eq!(pull.head.sha.as_str(), "head-sha-7");
    assert!(pull.merged, "the merge flag is read");
    assert_eq!(pull.mergeable, Some(false));

    let checks = github
        .check_runs(&repo, "head-sha-7")
        .await
        .expect("check runs");
    assert_eq!(checks.len(), 2);
    assert_eq!(checks[0].name, "unit");
    assert_eq!(checks[0].status, "completed");
    assert_eq!(checks[0].conclusion.as_deref(), Some("success"));
    assert_eq!(checks[1].name, "e2e");
    assert_eq!(checks[1].status, "in_progress");
    assert_eq!(checks[1].conclusion, None);
}
