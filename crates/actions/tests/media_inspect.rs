// @verify=INSP.1 — inspect_app enqueues a browser job carrying the URL and page budget, and
// declares the screenshot archive the crawler writes.
// @verify=INSP.2 — a closed schema refuses an unknown member, and a non-http URL is a typed
// refusal; neither enqueues a job.
//! The `media.inspect_app` action (#2409): one browser-crawl job per call.
//!
//! The action validates its input (absolute http/https URL, closed schema) and enqueues exactly
//! one job of the browser executor kind. These tests assert on the row the dispatcher will read,
//! so the crawl's URL, page budget and declared archive are the contract.

#[path = "support/mod.rs"]
mod support;

use conveyor_store::begin_scoped;
use serde_json::{Value, json};

const INSPECT_APP: &str = "media.inspect_app";

/// The `job` row the dispatcher claims, newest first for that kind.
async fn latest_payload(pg: &support::Pg, tenant: conveyor_domain::TenantId, kind: &str) -> Value {
    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
    let (payload,): (Value,) =
        sqlx::query_as("SELECT payload FROM job WHERE kind = $1 ORDER BY created_at DESC LIMIT 1")
            .bind(kind)
            .fetch_one(&mut *tx)
            .await
            .expect("the action enqueued a job");
    tx.commit().await.expect("commit");
    payload
}

async fn job_count(pg: &support::Pg, tenant: conveyor_domain::TenantId) -> i64 {
    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
    let count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM job WHERE kind = 'media.inspect_app'")
            .fetch_one(&mut *tx)
            .await
            .expect("count the jobs");
    tx.commit().await.expect("commit");
    count
}

/// @verify=INSP.1 — the call enqueues one `media.inspect_app` job carrying the URL and the page
/// budget, and declares the screenshot archive the crawler always writes.
#[tokio::test]
async fn inspect_app_enqueues_a_browser_job() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            INSPECT_APP,
            "dev:alice",
            json!({"url": "https://example.test/app", "max_pages": 3}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert!(
        body["output"]["job_id"].is_string(),
        "the result names the enqueued job: {body}"
    );

    let payload = latest_payload(&pg, seeded.tenant, INSPECT_APP).await;
    let params = &payload["params"];
    assert_eq!(
        params["url"],
        json!("https://example.test/app"),
        "{payload}"
    );
    assert_eq!(params["max_pages"], json!(3), "{payload}");
    let outputs = payload["outputs"]
        .as_array()
        .expect("the job declares its outputs");
    assert!(
        outputs
            .iter()
            .any(|output| output["name"] == json!("screenshots.zip")),
        "the crawl declares its screenshot archive: {payload}"
    );
}

/// @verify=INSP.2 — the closed schema refuses an unknown member and the action refuses a
/// non-http URL; neither refusal may enqueue a job.
#[tokio::test]
async fn inspect_app_refuses_bad_input() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    assert_eq!(job_count(&pg, seeded.tenant).await, 0, "no job yet");

    let (status, body) = running
        .invoke(
            INSPECT_APP,
            "dev:alice",
            json!({"url": "https://example.test/", "nope": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(
        body.to_string().contains("nope"),
        "the refusal names the unknown member: {body}"
    );

    let (status, body) = running
        .invoke(
            INSPECT_APP,
            "dev:alice",
            json!({"url": "file:///etc/passwd"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(
        body.to_string().contains("url"),
        "the refusal names the URL: {body}"
    );

    assert_eq!(
        job_count(&pg, seeded.tenant).await,
        0,
        "a refused call enqueues nothing"
    );
}
