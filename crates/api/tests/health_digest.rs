//! #2310 Design A — the public `/health` route reports the deployment-injected serving digest.
//!
//! @verify=PDR.1 `health_reports_the_deployment_digest` and
//! `health_omits_the_digest_when_unstamped`: a process stamped with `CONVEYOR_DEPLOYED_DIGEST`
//! answers unauthenticated `200` with `{"status":"ok","digest":"…"}`; an unstamped process
//! answers `200` with `{"status":"ok"}` and no digest (never a guessed value).

#[path = "../../actions/tests/support/mod.rs"]
mod support;

use serde_json::{Value, json};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn health_reports_the_deployment_digest() {
    let pg = support::Pg::fresh().await;
    let running = support::Running::start_with_config(support::config_with_deployed_digest(
        &pg,
        "sha256:serving",
    ))
    .await;
    let response = reqwest::get(format!("{}/health", running.base()))
        .await
        .expect("the public health route");
    assert_eq!(response.status(), 200);
    let body: Value = response.json().await.expect("a JSON health document");
    assert_eq!(
        body,
        json!({"status": "ok", "digest": "sha256:serving"}),
        "the public route reports the serving digest"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn health_omits_the_digest_when_unstamped() {
    let pg = support::Pg::fresh().await;
    let running = support::Running::start(&pg).await;
    let response = reqwest::get(format!("{}/health", running.base()))
        .await
        .expect("the public health route");
    assert_eq!(response.status(), 200);
    let body: Value = response.json().await.expect("a JSON health document");
    assert_eq!(body, json!({"status": "ok"}));
    assert!(
        body.get("digest").is_none(),
        "an unstamped process omits digest, never a guess: {body}"
    );
}
