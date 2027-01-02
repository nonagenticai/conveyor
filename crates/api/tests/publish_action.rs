//! #70 P5 and AS-40: a design-pack publish target without a sealed credential is refused
//! before any job exists, and the page-spec publication seam reports a harness failure without
//! serving a partial revision.
//!
//! `cargo test -p conveyor-api --test integration publish_action`.

use crate::support;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_target_without_a_token_is_not_publishable() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, repo) = running
        .invoke(
            "repositories.create",
            "dev:alice",
            json!({"url": "https://github.com/nonagenticai/conveyor"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{repo}");
    let id = output(&repo)["id"]
        .as_str()
        .expect("repository id")
        .to_owned();

    let (status, refused) = running
        .invoke(
            "publish.start",
            "dev:alice",
            json!({"repository_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["type"], "publish_not_configured",
        "the refusal names the missing configuration: {refused}"
    );

    let (status, latest) = running
        .invoke(
            "publish.status",
            "dev:alice",
            json!({"repository_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{latest}");
    assert_eq!(output(&latest)["state"], "none");
    assert!(output(&latest)["job_id"].is_null());
}

/// `@verify=PACKGUARD.19`: a configured target is refused too, because the job has no check of the
/// new pack. The answer says what happened, why, and who can make the pack in which way.
#[tokio::test(flavor = "multi_thread")]
async fn a_publication_is_refused_with_the_way_forward() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, secret) = running
        .invoke(
            "secrets.create",
            TOKEN,
            json!({"name": "publish-example", "value": "not-a-real-credential"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{secret}");
    let (status, repo) = running
        .invoke(
            "repositories.create",
            TOKEN,
            json!({
                "url": "https://github.com/nonagenticai/conveyor",
                "credential_secret_id": output(&secret)["id"],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{repo}");
    let id = &output(&repo)["id"];

    let (status, refused) = running
        .invoke(
            "publish.start",
            TOKEN,
            json!({"repository_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "publication_check_required", "{refused}");
    let detail = refused["detail"].as_str().unwrap_or_default();
    for part in [
        "Nothing was published.",
        "checked for private data",
        "Ask a maintainer of the repository",
        "docs/design/scripts/push-pack-data.sh",
    ] {
        assert!(
            detail.contains(part),
            "the answer lacks {part:?}: {refused}"
        );
    }

    let jobs: i64 = sqlx::query_scalar("SELECT count(*) FROM job WHERE kind = 'publish.design'")
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the publish jobs");
    assert_eq!(jobs, 0, "a refused publication enqueues no job");
}

async fn harness_ok(
    axum::Json(_bundle): axum::Json<Value>,
) -> (axum::http::StatusCode, axum::Json<Value>) {
    (
        axum::http::StatusCode::OK,
        axum::Json(json!({"accepted": true, "revision": "harness-rev-1"})),
    )
}

/// A local stand-in for the shared website harness that accepts one bundle.
async fn harness_stub() -> (String, tokio::task::JoinHandle<()>) {
    let app = axum::Router::new().route("/api/site/publish", axum::routing::post(harness_ok));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the harness stub");
    let addr = listener.local_addr().expect("harness stub addr");
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (format!("http://{addr}/api/site/publish"), task)
}

/// A loopback address with nothing listening on it: the shared harness is unreachable.
async fn unreachable_harness_url() -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("reserve a loopback port");
    let addr = listener.local_addr().expect("reserved addr");
    drop(listener);
    format!("http://{addr}/api/site/publish")
}

/// Replace the tenant's `site_inventory` settings document through `tenants.update_settings`.
async fn set_site_settings(running: &support::Running, settings: Value) {
    let (status, tenant) = running
        .invoke("tenants.get", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "tenants.get: {tenant}");
    let version = output(&tenant)["version"]
        .as_i64()
        .expect("the tenant's version");
    let mut current = output(&tenant)["settings"].clone();
    if !current.is_object() {
        current = json!({});
    }
    current["site_inventory"] = settings;
    let if_match = format!("\"{version}\"");
    let (status, updated) = running
        .invoke(
            "tenants.update_settings",
            TOKEN,
            json!({"settings": current}),
            Some(&if_match),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "tenants.update_settings: {updated}");
}

async fn compose_document(
    running: &support::Running,
    title: &str,
    body: &str,
    meta: Option<Value>,
) -> Value {
    let mut input = json!({"title": title, "body": body});
    if let Some(meta) = meta {
        input["meta"] = meta;
    }
    let (status, response) = running
        .invoke("documents.compose", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 201, "documents.compose {title}: {response}");
    output(&response).clone()
}

fn page_spec_draft(domain: &str, brief_id: &str, asset_id: &str) -> Value {
    json!({"page_spec": {
        "domain": domain,
        "locale": "en-GB",
        "brief": {"document_id": brief_id, "summary": "Launch the spring campaign"},
        "sections": [
            {"id": "hero", "heading": "Hero", "copy": "A clear promise", "assets": ["hero"]},
            {"id": "details", "heading": "Details", "copy": "What is included", "assets": ["hero"]}
        ],
        "assets": [
            {"id": "hero", "document_id": asset_id, "media_type": "text/markdown"}
        ]
    }})
}

/// Draft a brief, a supplied asset document and the page spec that cites both.
async fn draft_page_spec(running: &support::Running, domain: &str) -> (String, i64, Value) {
    let brief = compose_document(
        running,
        "Publish brief",
        "# Brief\n\nLaunch a page for the spring campaign.\n",
        None,
    )
    .await;
    let brief_id = brief["id"]
        .as_str()
        .expect("the brief document id")
        .to_owned();
    let asset = compose_document(
        running,
        "Publish supplied asset",
        "# Hero asset\n\nA supplied asset.\n",
        None,
    )
    .await;
    let asset_id = asset["id"]
        .as_str()
        .expect("the asset document id")
        .to_owned();
    let spec = compose_document(
        running,
        "Publish page spec",
        "# Page\n\nDraft page.\n",
        Some(page_spec_draft(domain, &brief_id, &asset_id)),
    )
    .await;
    let id = spec["id"].as_str().expect("the page spec id").to_owned();
    let version = spec["version"].as_i64().expect("the page spec version");
    let page_spec = spec["meta"]["page_spec"].clone();
    (id, version, page_spec)
}

/// Request the `site.publish_page` review as `dev:alice` and decide it as the distinct
/// `dev:reviewer`, returning the approval id.
async fn request_and_approve(running: &support::Running, spec_id: &str) -> String {
    let (status, gate) = running
        .invoke(
            "approvals.request",
            TOKEN,
            json!({
                "gate": "site.publish_page",
                "kind": "gate",
                "description": "Review the page spec before publication",
                "target": format!("page_spec/{spec_id}"),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "approvals.request: {gate}");
    let approval_id = output(&gate)["id"]
        .as_str()
        .expect("the review gate id")
        .to_owned();
    let (status, decided) = running
        .invoke(
            "approvals.decide",
            support::REVIEWER,
            json!({"approval_id": approval_id, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "approvals.decide: {decided}");
    approval_id
}

/// @verify=svc-40.3 — a harness failure is reported, not half-published: the failure is
/// recorded, no partial revision is served, and the prior served version stays intact.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_harness_failure_is_reported_not_half_published() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let (stub_url, stub_task) = harness_stub().await;
    let sites = json!([{
        "application": "merqi",
        "domain": "merqi.nl",
        "owner": "marketing",
        "content_source": "conveyor documents"
    }]);
    set_site_settings(&running, json!({"sites": sites, "harness_url": stub_url})).await;

    // A first, served version: one published event records the pack the harness accepted.
    let (spec_id, version, page_spec) = draft_page_spec(&running, "merqi.nl").await;
    let first_approval = request_and_approve(&running, &spec_id).await;
    let (status, published) = running
        .invoke(
            "site.publish_page",
            TOKEN,
            json!({"document_id": spec_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "site.publish_page v1: {published}");
    let out = output(&published);
    assert_eq!(out["document_version"], json!(version), "{published}");
    assert_eq!(out["approval_id"], json!(first_approval), "{published}");
    let prior_sha = out["bundle_sha256"]
        .as_str()
        .expect("the v1 bundle digest")
        .to_owned();
    assert_eq!(prior_sha.len(), 64, "{published}");

    // The shared harness becomes unreachable, and the content changes to a new version.
    let unreachable = unreachable_harness_url().await;
    set_site_settings(
        &running,
        json!({"sites": sites, "harness_url": unreachable}),
    )
    .await;
    let changed = json!({"page_spec": {
        "domain": "merqi.nl",
        "locale": "en-GB",
        "brief": {
            "document_id": page_spec["brief"]["document_id"],
            "summary": "Launch the spring campaign, revised"
        },
        "sections": [
            {"id": "hero", "heading": "Hero", "copy": "A revised promise", "assets": ["hero"]}
        ],
        "assets": [
            {"id": "hero", "document_id": page_spec["assets"][0]["document_id"], "media_type": "text/markdown"}
        ]
    }});
    let (status, updated) = running
        .invoke(
            "documents.update",
            TOKEN,
            json!({"id": spec_id, "meta": changed}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "documents.update: {updated}");
    let next_version = output(&updated)["version"]
        .as_i64()
        .expect("the changed version");
    assert_eq!(next_version, version + 1);
    let second_approval = request_and_approve(&running, &spec_id).await;
    assert_ne!(second_approval, first_approval);

    // The publish of the revised version fails at the unreachable harness.
    let (status, refused) = running
        .invoke(
            "site.publish_page",
            TOKEN,
            json!({"document_id": spec_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], json!("harness_unavailable"), "{refused}");
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("shared harness"),
        "the failure names the harness: {refused}"
    );

    // The failure is recorded against the new version and its bundle digest; no published
    // event is written for it.
    let events: Vec<(String, Value)> = sqlx::query_as(
        "SELECT type, payload FROM event
          WHERE tenant_id = $1 AND aggregate_id = $2
          ORDER BY seq",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&spec_id).expect("spec uuid"))
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the page spec events");
    let failures: Vec<&(String, Value)> = events
        .iter()
        .filter(|(kind, _)| kind == "web_page_spec.publish_failed")
        .collect();
    assert_eq!(
        failures.len(),
        1,
        "the harness failure is recorded: {events:?}"
    );
    assert_eq!(failures[0].1["document_version"], json!(next_version));
    assert_eq!(
        failures[0].1["bundle_sha256"].as_str().map(str::len),
        Some(64),
        "the failure record names the new bundle digest: {:?}",
        failures[0].1
    );
    assert!(
        failures[0].1["reason"]
            .as_str()
            .unwrap_or_default()
            .contains("shared harness"),
        "the failure record names the harness: {:?}",
        failures[0].1
    );

    // No partial revision is reported as served: the only published event is the intact v1.
    let published_events: Vec<&(String, Value)> = events
        .iter()
        .filter(|(kind, _)| kind == "web_page_spec.published")
        .collect();
    assert_eq!(
        published_events.len(),
        1,
        "a failed publish records no new published event: {events:?}"
    );
    assert_eq!(
        published_events[0].1["document_version"],
        json!(version),
        "the prior version remains recorded: {:?}",
        published_events[0].1
    );
    assert_eq!(published_events[0].1["bundle_sha256"], json!(prior_sha));
    assert_eq!(published_events[0].1["approval_id"], json!(first_approval));

    // The document never enters the public window on the failed publish.
    let (published_at, publishable): (Option<chrono::DateTime<chrono::Utc>>, bool) =
        sqlx::query_as(
            "SELECT published_at, publishable FROM document WHERE tenant_id = $1 AND id = $2",
        )
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(&spec_id).expect("spec uuid"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the page spec document");
    assert!(
        published_at.is_none(),
        "the failed publish never marks the document published"
    );
    assert!(
        !publishable,
        "the failed publish never makes the document publishable"
    );
    stub_task.abort();
    running.shutdown().await;
}
