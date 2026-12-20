//! W1 — Web presence: the page spec, the site inventory and the governed publish seam.
//!
//! `@verify=W1-INVENTORY` every product site is inventoried with its domain, owner, content source
//! and an unmapped application reported
//! `@verify=W1-SPEC` a brief and supplied assets draft a versioned page spec with ordered
//! sections, assets, locale and draft review status
//! `@verify=W1-PUBLISH` a publish is gated by a distinct reviewer, versioned and recorded; an
//! unreviewed, self-approved or unmapped spec is refused with its typed code
//! `@verify=W1-NOHARNESS` a harness failure is refused `harness_unavailable`, recorded, and the
//! conveyor serves no site itself
//!
//! `cargo test -p conveyor-actions --test w1`.

#[path = "support/mod.rs"]
mod support;

use std::sync::{Arc, Mutex};

use axum::Router;
use axum::extract::State;
use axum::routing::post;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

/// A local stand-in for the shared website harness: records every received content bundle and
/// answers one fixed HTTP status.
struct Harness {
    url: String,
    calls: Arc<Mutex<Vec<Value>>>,
    task: tokio::task::JoinHandle<()>,
}

impl Drop for Harness {
    fn drop(&mut self) {
        self.task.abort();
    }
}

#[derive(Clone)]
struct HarnessState {
    calls: Arc<Mutex<Vec<Value>>>,
    status: u16,
}

async fn harness_publish(
    State(state): State<HarnessState>,
    axum::Json(bundle): axum::Json<Value>,
) -> (axum::http::StatusCode, axum::Json<Value>) {
    state.calls.lock().expect("harness calls").push(bundle);
    let status = axum::http::StatusCode::from_u16(state.status)
        .unwrap_or(axum::http::StatusCode::INTERNAL_SERVER_ERROR);
    (
        status,
        axum::Json(json!({
            "accepted": state.status < 400,
            "revision": "harness-rev-1",
            "status": state.status,
        })),
    )
}

async fn harness_stub(status: u16) -> Harness {
    let calls = Arc::new(Mutex::new(Vec::new()));
    let state = HarnessState {
        calls: calls.clone(),
        status,
    };
    let app = Router::new()
        .route("/api/site/publish", post(harness_publish))
        .with_state(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the harness stub");
    let addr = listener.local_addr().expect("harness stub addr");
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    Harness {
        url: format!("http://{addr}/api/site/publish"),
        calls,
        task,
    }
}

/// Replace the tenant's `site_inventory` settings document through `tenants.update_settings`.
async fn set_site_settings(running: &support::Running, token: &str, settings: Value) {
    let (status, tenant) = running
        .invoke("tenants.get", token, json!({}), None, None, None)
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
            token,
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
    token: &str,
    title: &str,
    body: &str,
    meta: Option<Value>,
) -> Value {
    let mut input = json!({"title": title, "body": body});
    if let Some(meta) = meta {
        input["meta"] = meta;
    }
    let (status, response) = running
        .invoke("documents.compose", token, input, None, None, None)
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
async fn draft_page_spec(
    running: &support::Running,
    token: &str,
    domain: &str,
) -> (String, i64, Value) {
    let brief = compose_document(
        running,
        token,
        "W1 brief",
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
        token,
        "W1 supplied asset",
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
        token,
        "W1 page spec",
        "# Page\n\nDraft page.\n",
        Some(page_spec_draft(domain, &brief_id, &asset_id)),
    )
    .await;
    let id = spec["id"].as_str().expect("the page spec id").to_owned();
    let version = spec["version"].as_i64().expect("the page spec version");
    let page_spec = spec["meta"]["page_spec"].clone();
    (id, version, page_spec)
}

/// Request the `site.publish_page` review as `requester_token` and decide it as the distinct
/// `dev:reviewer`, returning the approval id.
async fn request_and_approve(
    running: &support::Running,
    requester_token: &str,
    spec_id: &str,
) -> String {
    let (status, gate) = running
        .invoke(
            "approvals.request",
            requester_token,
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

async fn events_for(pg: &support::Pg, tenant_id: Uuid, document_id: &str) -> Vec<(String, Value)> {
    sqlx::query_as(
        "SELECT type, payload FROM event
          WHERE tenant_id = $1 AND aggregate_id = $2
          ORDER BY seq",
    )
    .bind(tenant_id)
    .bind(Uuid::parse_str(document_id).expect("the document uuid"))
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the document's events")
}

// @verify=W1-INVENTORY
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn w1_inventory_names_every_product_site() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // With no configuration every built-in product application is still named, and unmapped.
    let (status, before) = running
        .invoke("site.inventory_list", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "site.inventory_list: {before}");
    let before_sites = output(&before)["sites"]
        .as_array()
        .expect("the inventory sites");
    assert_eq!(before_sites.len(), 4, "every product application: {before}");
    assert!(
        before_sites
            .iter()
            .all(|site| site["mapped"] == json!(false) && site["status"] == json!("unmapped")),
        "an unconfigured application is reported unmapped: {before}"
    );

    set_site_settings(
        &running,
        TOKEN,
        json!({"sites": [
            {"application": "conveyor", "domain": "conveyor.nonagentic.ai", "owner": "platform", "content_source": "conveyor documents"},
            {"application": "merqi", "domain": "merqi.nl", "owner": "marketing", "content_source": "conveyor documents"},
            {"application": "raisemytickets", "domain": "raisemytickets.com", "owner": "sales", "content_source": "conveyor documents"},
            {"application": "w2v", "owner": "media", "content_source": "legacy static"}
        ]}),
    )
    .await;

    let (status, body) = running
        .invoke("site.inventory_list", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "site.inventory_list: {body}");
    let sites = output(&body)["sites"].as_array().expect("the sites");
    assert_eq!(sites.len(), 4, "{body}");
    let site = |application: &str| {
        sites
            .iter()
            .find(|site| site["application"] == json!(application))
            .unwrap_or_else(|| panic!("no {application} in {body}"))
    };
    assert_eq!(site("conveyor")["domain"], json!("conveyor.nonagentic.ai"));
    assert_eq!(site("conveyor")["owner"], json!("platform"));
    assert_eq!(
        site("conveyor")["content_source"],
        json!("conveyor documents")
    );
    assert_eq!(site("conveyor")["mapped"], json!(true));
    assert_eq!(site("conveyor")["status"], json!("mapped"));
    assert_eq!(site("merqi")["domain"], json!("merqi.nl"));
    assert_eq!(site("merqi")["owner"], json!("marketing"));
    assert_eq!(site("merqi")["mapped"], json!(true));
    assert_eq!(
        site("raisemytickets")["domain"],
        json!("raisemytickets.com")
    );
    assert_eq!(site("raisemytickets")["owner"], json!("sales"));
    assert_eq!(site("raisemytickets")["mapped"], json!(true));
    // The application with no domain is reported as unmapped, with its owner and content source.
    assert_eq!(site("w2v")["mapped"], json!(false), "{body}");
    assert_eq!(site("w2v")["status"], json!("unmapped"));
    assert!(site("w2v")["domain"].is_null(), "{}", site("w2v"));
    assert_eq!(site("w2v")["owner"], json!("media"));
    assert_eq!(site("w2v")["content_source"], json!("legacy static"));
    running.shutdown().await;
}

// @verify=W1-SPEC
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn w1_brief_drafts_versioned_page_spec() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let brief = compose_document(
        &running,
        TOKEN,
        "W1 brief",
        "# Brief\n\nLaunch a page.\n",
        None,
    )
    .await;
    let brief_id = brief["id"].as_str().expect("brief id").to_owned();
    let asset = compose_document(
        &running,
        TOKEN,
        "W1 asset",
        "# Hero asset\n\nA supplied image brief.\n",
        None,
    )
    .await;
    let asset_id = asset["id"].as_str().expect("asset id").to_owned();
    let spec = compose_document(
        &running,
        TOKEN,
        "W1 page spec",
        "# Page\n\nDraft page.\n",
        Some(page_spec_draft("merqi.nl", &brief_id, &asset_id)),
    )
    .await;
    let id = spec["id"].as_str().expect("page spec id").to_owned();
    let version = spec["version"].as_i64().expect("page spec version");
    let page_spec = &spec["meta"]["page_spec"];
    assert_eq!(page_spec["schema"], json!("site.page_spec/1"), "{spec}");
    assert_eq!(page_spec["tenant"], json!("dev-a"), "{spec}");
    assert_eq!(page_spec["domain"], json!("merqi.nl"), "{spec}");
    assert_eq!(page_spec["locale"], json!("en-GB"), "{spec}");
    assert_eq!(page_spec["review_status"], json!("draft"), "{spec}");
    assert_eq!(page_spec["sections"][0]["id"], json!("hero"), "{spec}");
    assert_eq!(page_spec["sections"][1]["id"], json!("details"), "{spec}");
    assert_eq!(page_spec["brief"]["document_id"], json!(brief_id), "{spec}");
    assert_eq!(
        page_spec["assets"][0]["document_id"],
        json!(asset_id),
        "{spec}"
    );

    // Stored and versioned as a conveyor document: one created revision, then a new version.
    let (status, revisions) = running
        .invoke(
            "documents.revision_list",
            TOKEN,
            json!({"id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "documents.revision_list: {revisions}");
    let list = output(&revisions).as_array().expect("the revision list");
    assert_eq!(list.len(), 1, "{revisions}");
    assert_eq!(list[0]["seq"], json!(1));

    let changed = json!({"page_spec": {
        "domain": "merqi.nl",
        "locale": "en-GB",
        "brief": {"document_id": brief_id, "summary": "Updated brief"},
        "sections": [
            {"id": "hero", "heading": "Hero", "copy": "An updated promise", "assets": ["hero"]}
        ],
        "assets": [
            {"id": "hero", "document_id": asset_id, "media_type": "text/markdown"}
        ]
    }});
    let (status, updated) = running
        .invoke(
            "documents.update",
            TOKEN,
            json!({"id": id, "meta": changed}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "documents.update: {updated}");
    assert_eq!(output(&updated)["version"], json!(version + 1));
    assert_eq!(
        output(&updated)["meta"]["page_spec"]["review_status"],
        json!("draft")
    );
    assert_eq!(
        output(&updated)["meta"]["page_spec"]["sections"][0]["copy"],
        json!("An updated promise")
    );
    let (status, revisions) = running
        .invoke(
            "documents.revision_list",
            TOKEN,
            json!({"id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "documents.revision_list: {revisions}");
    assert_eq!(
        output(&revisions).as_array().expect("revisions").len(),
        2,
        "{revisions}"
    );

    // A page spec missing its sections is refused at compose time with a typed field error.
    let malformed = json!({"page_spec": {
        "domain": "merqi.nl",
        "locale": "en-GB",
        "brief": {"document_id": brief_id, "summary": "Malformed"},
        "sections": [],
        "assets": []
    }});
    let (status, refused) = running
        .invoke(
            "documents.compose",
            TOKEN,
            json!({"title": "Malformed spec", "body": "# Malformed", "meta": malformed}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        output(&refused)["errors"][0]["field"],
        json!("meta.page_spec.sections")
    );
    assert_eq!(output(&refused)["errors"][0]["code"], json!("required"));
    running.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn w1_page_spec_survives_unrelated_update() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let (id, version, page_spec) = draft_page_spec(&running, TOKEN, "merqi.nl").await;

    // A body-only update keeps the stored server-shaped page spec and does not refuse it.
    let (status, updated) = running
        .invoke(
            "documents.update",
            TOKEN,
            json!({"id": id, "body": "# Page\n\nUpdated copy.\n"}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "body-only documents.update: {updated}");
    let out = output(&updated);
    assert_eq!(out["version"], json!(version + 1));
    assert_eq!(out["meta"]["page_spec"], page_spec, "{updated}");

    // An unrelated meta key merges without re-sending the page spec.
    let next = version + 1;
    let (status, updated) = running
        .invoke(
            "documents.update",
            TOKEN,
            json!({"id": id, "meta": {"note": "kept"}}),
            Some(&format!("\"{next}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "meta-only documents.update: {updated}");
    let out = output(&updated);
    assert_eq!(out["version"], json!(next + 1));
    assert_eq!(out["meta"]["note"], json!("kept"), "{updated}");
    assert_eq!(out["meta"]["page_spec"], page_spec, "{updated}");

    // A get-modify-write that echoes the stored spec back is accepted, with the server-owned
    // tenant and review status re-derived rather than trusted from the caller.
    let next = next + 1;
    let mut echoed = page_spec.clone();
    echoed["tenant"] = json!("other-tenant");
    echoed["review_status"] = json!("reviewed");
    let (status, updated) = running
        .invoke(
            "documents.update",
            TOKEN,
            json!({"id": id, "meta": {"page_spec": echoed}}),
            Some(&format!("\"{next}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "echoed-spec documents.update: {updated}");
    let out = output(&updated);
    assert_eq!(out["version"], json!(next + 1));
    assert_eq!(out["meta"]["page_spec"], page_spec, "{updated}");

    running.shutdown().await;
}

// @verify=W1-PUBLISH
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn w1_publish_is_gated_and_versioned() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let harness = harness_stub(200).await;
    set_site_settings(
        &running,
        TOKEN,
        json!({
            "sites": [{
                "application": "merqi",
                "domain": "merqi.nl",
                "owner": "marketing",
                "content_source": "conveyor documents"
            }],
            "harness_url": harness.url
        }),
    )
    .await;

    // Self-approval: the requester cannot decide its own gate through the approval primitive,
    // and a forged decision by the author is refused with the page-spec typed code.
    let (self_id, _, _) = draft_page_spec(&running, TOKEN, "merqi.nl").await;
    let (status, gate) = running
        .invoke(
            "approvals.request",
            TOKEN,
            json!({
                "gate": "site.publish_page",
                "kind": "gate",
                "description": "Review the page spec",
                "target": format!("page_spec/{self_id}"),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "approvals.request: {gate}");
    let self_approval = Uuid::parse_str(
        output(&gate)["id"]
            .as_str()
            .expect("the self-review gate id"),
    )
    .expect("approval uuid");
    let (status, refused) = running
        .invoke(
            "approvals.decide",
            TOKEN,
            json!({"approval_id": self_approval, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 409,
        "the requester cannot decide its own gate: {refused}"
    );
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the self-approval fixture");
    sqlx::query("UPDATE approval SET status = 'approved' WHERE id = $1")
        .bind(self_approval)
        .execute(&mut *tx)
        .await
        .expect("mark the gate approved");
    sqlx::query(
        "INSERT INTO approval_decision (tenant_id, approval_id, approver_id, decision, decided_by_kind)
         VALUES ($1, $2, $3, 'approve', 'human')",
    )
    .bind(seeded.tenant_id)
    .bind(self_approval)
    .bind(seeded.user_id)
    .execute(&mut *tx)
    .await
    .expect("insert the author's decision");
    tx.commit().await.expect("commit the self-approval fixture");
    let (status, refused) = running
        .invoke(
            "site.publish_page",
            TOKEN,
            json!({"document_id": self_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], json!("page_spec_self_approved"));
    assert!(
        harness.calls.lock().expect("harness calls").is_empty(),
        "a self-approved spec never reaches the harness"
    );

    // An unmapped domain is refused with its typed code even when a distinct reviewer approves.
    let (unmapped_id, _, _) = draft_page_spec(&running, TOKEN, "unmapped.example").await;
    let _ = request_and_approve(&running, TOKEN, &unmapped_id).await;
    let (status, refused) = running
        .invoke(
            "site.publish_page",
            TOKEN,
            json!({"document_id": unmapped_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], json!("domain_not_mapped"));

    // An unreviewed page spec is refused; then a distinct reviewer approves it.
    let (spec_id, version, page_spec) = draft_page_spec(&running, TOKEN, "merqi.nl").await;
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
    assert_eq!(refused["type"], json!("page_spec_not_reviewed"));
    assert!(harness.calls.lock().expect("harness calls").is_empty());

    let approval_id = request_and_approve(&running, TOKEN, &spec_id).await;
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
    assert_eq!(status, 200, "site.publish_page: {published}");
    let out = output(&published);
    assert_eq!(out["document_version"], json!(version), "{published}");
    assert_eq!(out["domain"], json!("merqi.nl"), "{published}");
    assert_eq!(out["application"], json!("merqi"), "{published}");
    assert_eq!(out["approval_id"], json!(approval_id), "{published}");
    assert_eq!(out["harness_status"], json!(200), "{published}");
    let first_sha = out["bundle_sha256"]
        .as_str()
        .expect("the bundle digest")
        .to_owned();
    assert_eq!(first_sha.len(), 64, "{published}");

    let calls = harness.calls.lock().expect("harness calls").clone();
    assert_eq!(calls.len(), 1, "the harness received one bundle");
    let bundle = &calls[0];
    assert_eq!(bundle["schema"], json!("site.page_bundle/1"));
    assert_eq!(bundle["document_id"], json!(spec_id));
    assert_eq!(bundle["document_version"], json!(version));
    assert_eq!(bundle["domain"], json!("merqi.nl"));
    assert_eq!(bundle["application"], json!("merqi"));
    assert_eq!(bundle["locale"], json!("en-GB"));
    assert_eq!(bundle["sections"][0]["id"], json!("hero"));
    assert_eq!(bundle["sections"][1]["id"], json!("details"));

    let events = events_for(&pg, seeded.tenant_id, &spec_id).await;
    let published_events: Vec<&(String, Value)> = events
        .iter()
        .filter(|(event_type, _)| event_type == "web_page_spec.published")
        .collect();
    assert_eq!(published_events.len(), 1, "{events:?}");
    assert_eq!(published_events[0].1["document_version"], json!(version));
    assert_eq!(published_events[0].1["bundle_sha256"], json!(first_sha));
    assert_eq!(published_events[0].1["approval_id"], json!(approval_id));

    // A content change is a new document version; the earlier approval is stale and cannot
    // authorise publication of the changed content.
    let changed = json!({"page_spec": {
        "domain": "merqi.nl",
        "locale": "en-GB",
        "brief": {
            "document_id": page_spec["brief"]["document_id"],
            "summary": "Launch v2"
        },
        "sections": [
            {"id": "hero", "heading": "Hero", "copy": "Version two promise", "assets": ["hero"]}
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
    assert_eq!(refused["type"], json!("page_spec_not_reviewed"));

    let second_approval = request_and_approve(&running, TOKEN, &spec_id).await;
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
    assert_eq!(status, 200, "site.publish_page v2: {published}");
    let out = output(&published);
    assert_eq!(out["document_version"], json!(next_version), "{published}");
    assert_ne!(out["bundle_sha256"], json!(first_sha), "{published}");
    assert_eq!(out["approval_id"], json!(second_approval), "{published}");
    assert_eq!(harness.calls.lock().expect("harness calls").len(), 2);

    // The publish history is retained: both versions have their recorded publish event.
    let events = events_for(&pg, seeded.tenant_id, &spec_id).await;
    let versions: Vec<i64> = events
        .iter()
        .filter(|(event_type, _)| event_type == "web_page_spec.published")
        .map(|(_, payload)| payload["document_version"].as_i64().expect("version"))
        .collect();
    assert_eq!(versions, vec![version, next_version], "{events:?}");
    running.shutdown().await;
}

// @verify=W1-NOHARNESS
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn w1_harness_failure_is_recorded_and_not_served() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let failing = harness_stub(503).await;
    set_site_settings(
        &running,
        TOKEN,
        json!({
            "sites": [{
                "application": "merqi",
                "domain": "merqi.nl",
                "owner": "marketing",
                "content_source": "conveyor documents"
            }],
            "harness_url": failing.url
        }),
    )
    .await;
    let (spec_id, version, _) = draft_page_spec(&running, TOKEN, "merqi.nl").await;
    let approval_id = request_and_approve(&running, TOKEN, &spec_id).await;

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
    assert_eq!(refused["type"], json!("harness_unavailable"));
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("503"),
        "the refusal names the harness failure: {refused}"
    );
    assert_eq!(
        failing.calls.lock().expect("harness calls").len(),
        1,
        "the publish path reached the harness"
    );

    // The failure is recorded durably against the page spec and its bundle digest.
    let events = events_for(&pg, seeded.tenant_id, &spec_id).await;
    let failures: Vec<&(String, Value)> = events
        .iter()
        .filter(|(event_type, _)| event_type == "web_page_spec.publish_failed")
        .collect();
    assert_eq!(failures.len(), 1, "{events:?}");
    assert_eq!(failures[0].1["document_id"], json!(spec_id));
    assert_eq!(failures[0].1["document_version"], json!(version));
    assert!(
        failures[0].1["bundle_sha256"]
            .as_str()
            .is_some_and(|sha| sha.len() == 64),
        "the failure record names the bundle digest: {:?}",
        failures[0].1
    );
    assert!(
        failures[0].1["reason"]
            .as_str()
            .unwrap_or_default()
            .contains("503"),
        "the failure record names why: {:?}",
        failures[0].1
    );
    let published: Vec<&(String, Value)> = events
        .iter()
        .filter(|(event_type, _)| event_type == "web_page_spec.published")
        .collect();
    assert!(
        published.is_empty(),
        "a failed publish records no published event: {events:?}"
    );

    // The conveyor does not serve the site itself: the page spec document stays unpublished,
    // and the action surface exposes no site-serving action.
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
        "the document never enters the public window"
    );
    assert!(!publishable, "the document is never made publishable");
    let site_actions: Vec<&str> = conveyor_actions::registry()
        .names()
        .into_iter()
        .filter(|name| name.starts_with("site."))
        .collect();
    assert_eq!(
        site_actions,
        vec![
            "site.inventory_list",
            "site.plan",
            "site.publish",
            "site.publish_page",
            "site.verify",
        ],
        "the conveyor exposes authoring, inventory, publish seams and verify only; no action serves the site"
    );
    let approval_status: String =
        sqlx::query_scalar("SELECT status FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(Uuid::parse_str(&approval_id).expect("approval uuid"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the review gate");
    assert_eq!(approval_status, "approved");
    running.shutdown().await;
}
