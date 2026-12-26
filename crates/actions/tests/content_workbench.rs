//! CONTENT WP5 (conveyor#2945) — the content workbench read actions.
//!
//! `@verify=contentwp5.4` `page_list_and_get_actions`: `content.page_list` returns the tenant's
//! content page summaries and `content.page_get` returns spec status, check findings, QA
//! artifact references and delivery state or PR link; the reads return tenant-scoped data only
//! and refuse a page from another tenant.
//!
//! Run with `conveyor-actions --test content_workbench`.

use crate::support;

use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const BOB: &str = "dev:bob";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

async fn compose(
    running: &support::Running,
    token: &str,
    title: &str,
    body: &str,
    meta: Value,
) -> String {
    let (status, response) = running
        .invoke(
            "documents.compose",
            token,
            json!({"title": title, "body": body, "meta": meta}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "documents.compose {title}: {response}");
    output(&response)["id"]
        .as_str()
        .expect("composed id")
        .to_owned()
}

async fn render_page(
    running: &support::Running,
    token: &str,
    prefix: &str,
) -> (String, String, String) {
    let brief = compose(
        running,
        token,
        &format!("{prefix} brief"),
        "# Brief\n",
        json!({"content_brief": {
            "schema": "content.content_brief/1",
            "channel": "website",
            "audience": "Tenant content owners",
            "goals": ["Deliver checked content through the workbench"],
            "claims": ["One governed lane delivers checked content"],
            "caveats": ["Benchmarks are not official ranks"],
            "i18n": "en_only",
            "target": {
                "repository_id": "repo-1",
                "adapter": "homepage_manifest_v1",
                "base": "main",
                "page_path": "content/pages/home.md",
                "route": "/"
            }
        }}),
    )
    .await;
    let spec_id = compose(
        running,
        token,
        &format!("{prefix} page spec"),
        "# Page spec\n",
        json!({"page_spec": {
            "schema": "site.page_spec/2",
            "domain": "merqi.nl",
            "channel": "website",
            "locale": "en-GB",
            "i18n": "en_only",
            "brief": {"document_id": brief, "summary": "Deliver checked content"},
            "target": {
                "repository_id": "repo-1",
                "adapter": "homepage_manifest_v1",
                "base": "main",
                "page_path": "content/pages/home.md",
                "route": "/",
                "asset_root": "assets/pages/",
                "index_entry": "content/index.json"
            },
            "blocks": [{"id": "hero", "kind": "hero", "title": "A clear promise", "body": "Checked copy."}],
            "links": [{"kind": "internal", "label": "Home", "href": "/"}]
        }}),
    )
    .await;
    let (status, rendered) = running
        .invoke(
            "content.page_render",
            token,
            json!({"document_id": spec_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.page_render: {rendered}");
    let out = output(&rendered);
    (
        spec_id,
        out["document_id"].as_str().expect("plan id").to_owned(),
        out["page_plan_sha"].as_str().expect("plan sha").to_owned(),
    )
}

/// Insert a trusted QA report document directly (the QA report is server-owned; `documents.compose`
/// refuses `meta.qa_report`).
async fn insert_qa_document(pg: &support::Pg, seeded: &support::Seeded, plan_sha: &str) -> String {
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let id = Uuid::now_v7();
    let body = "# QA report\n".to_owned();
    let qa = json!({
        "schema": "content.qa_report/1",
        "page_plan_sha": plan_sha,
        "status": "pass",
        "source_commit": "0123456789abcdef0123456789abcdef01234567",
        "profile": {"name": "content.qa", "runner": "content.qa_record", "render_path": "content.qa_record"},
        "viewports": ["desktop"],
        "checks": [
            {"name": "copy", "ok": true},
            {"name": "evidence", "ok": true},
            {"name": "figure", "ok": true},
            {"name": "seo", "ok": true},
            {"name": "caveats", "ok": true}
        ],
        "checklist_version": "content.checklist/1",
        "artifacts": [{"kind": "screenshots", "document_id": "qa-artifact-1"}],
        "caveats": ["Benchmarks are not official ranks"]
    });
    let mut meta = serde_json::Map::new();
    meta.insert("content_type".to_owned(), json!("text/markdown"));
    meta.insert("size_bytes".to_owned(), json!(body.len() as i64));
    meta.insert("schema".to_owned(), json!("content.qa_report/1"));
    meta.insert("page_plan_sha".to_owned(), json!(plan_sha));
    meta.insert("qa_report".to_owned(), qa);
    let document = store::document::NewDocument {
        id,
        project_id: None,
        card_id: None,
        parent_document_id: None,
        kind: "document".to_owned(),
        title: "QA report".to_owned(),
        status: "active".to_owned(),
        object_key: None,
        content_hash: None,
        body: Some(body),
        external_ref: None,
        meta: Value::Object(meta),
        publishable: false,
        category: Some("content_qa_report".to_owned()),
        unit: None,
        created_by: Some(seeded.user_id),
        updated_by: Some(seeded.user_id),
    };
    store::document::create_document_tx(&mut tx, seeded.tenant, &document)
        .await
        .expect("create the QA report document");
    tx.commit().await.expect("commit QA report");
    id.to_string()
}

/// Insert the delivery record document directly so the read action has a delivery state and PR link
/// to project without a transport round trip.
async fn insert_delivery_document(
    pg: &support::Pg,
    seeded: &support::Seeded,
    plan_id: &str,
    plan_sha: &str,
) -> String {
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let id = Uuid::now_v7();
    let branch = "content/pages-home";
    let pr_url = "https://github.com/acme/site/pull/42";
    let body = "# Content delivery\n".to_owned();
    let record = json!({
        "schema": "content.delivery/1",
        "tenant": "dev-a",
        "repository_id": Uuid::now_v7().to_string(),
        "base": "main",
        "branch": branch,
        "plan_sha": plan_sha,
        "plan_document_id": plan_id,
        "commit_sha": "commit-sha-1",
        "pr_number": 42,
        "pr_url": pr_url,
        "files": ["content/pages/home.md"],
        "status": "pr_open",
        "requires_approval": false,
        "created_at": "2026-12-25T00:00:00Z"
    });
    let mut meta = serde_json::Map::new();
    meta.insert("content_type".to_owned(), json!("text/markdown"));
    meta.insert("size_bytes".to_owned(), json!(body.len() as i64));
    meta.insert("schema".to_owned(), json!("content.delivery/1"));
    meta.insert("plan_sha".to_owned(), json!(plan_sha));
    meta.insert("content_delivery".to_owned(), record);
    let document = store::document::NewDocument {
        id,
        project_id: None,
        card_id: None,
        parent_document_id: None,
        kind: "document".to_owned(),
        title: format!("Content delivery {branch}"),
        status: "active".to_owned(),
        object_key: None,
        content_hash: None,
        body: Some(body),
        external_ref: None,
        meta: Value::Object(meta),
        publishable: false,
        category: Some("content_delivery".to_owned()),
        unit: None,
        created_by: Some(seeded.user_id),
        updated_by: Some(seeded.user_id),
    };
    store::document::create_document_tx(&mut tx, seeded.tenant, &document)
        .await
        .expect("create the delivery document");
    tx.commit().await.expect("commit delivery");
    id.to_string()
}

// @verify=contentwp5.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn page_list_and_get_actions() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let _other = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let running = support::Running::start(&pg).await;

    let (spec_id, plan_id, plan_sha) = render_page(&running, TOKEN, "Alice").await;
    let qa_id = insert_qa_document(&pg, &seeded, &plan_sha).await;
    let delivery_id = insert_delivery_document(&pg, &seeded, &plan_id, &plan_sha).await;
    assert!(!delivery_id.is_empty());

    // The list returns the tenant's page summary with spec, check, QA and delivery state.
    let (status, listed) = running
        .invoke("content.page_list", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "content.page_list: {listed}");
    let out = output(&listed);
    assert_eq!(out["total"], json!(1), "{out}");
    let items = out["items"].as_array().expect("items");
    assert_eq!(items.len(), 1);
    let summary = &items[0];
    assert_eq!(summary["document_id"], json!(spec_id));
    assert_eq!(summary["channel"], json!("website"));
    assert_eq!(summary["locale"], json!("en-GB"));
    assert_eq!(summary["route"], json!("/"));
    assert_eq!(summary["review_status"], json!("draft"));
    assert_eq!(summary["page_plan_sha"], json!(plan_sha));
    assert_eq!(summary["plan_document_id"], json!(plan_id));
    assert_eq!(summary["checks_ok"], json!(true));
    assert_eq!(summary["qa_status"], json!("pass"));
    assert_eq!(summary["qa_report_document_id"], json!(qa_id));
    assert_eq!(summary["delivery_status"], json!("pr_open"));
    assert_eq!(summary["pr_number"], json!(42));
    assert_eq!(
        summary["pr_url"],
        json!("https://github.com/acme/site/pull/42")
    );

    // Channel filters narrow the tenant's own pages.
    let (status, newsletter) = running
        .invoke(
            "content.page_list",
            TOKEN,
            json!({"channel": "newsletter"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 200,
        "content.page_list channel filter: {newsletter}"
    );
    assert_eq!(output(&newsletter)["items"], json!([]));
    let (status, website) = running
        .invoke(
            "content.page_list",
            TOKEN,
            json!({"channel": "website", "limit": 10}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.page_list website: {website}");
    assert_eq!(output(&website)["items"].as_array().map(Vec::len), Some(1));

    // The detail returns spec status, check findings, QA artifact references and the delivery PR.
    let (status, got) = running
        .invoke(
            "content.page_get",
            TOKEN,
            json!({"document_id": spec_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.page_get: {got}");
    let detail = output(&got);
    let spec = &detail["spec_status"];
    assert_eq!(spec["document_id"], json!(spec_id));
    assert_eq!(spec["document_status"], json!("active"));
    assert_eq!(spec["schema"], json!("site.page_spec/2"));
    assert_eq!(spec["channel"], json!("website"));
    assert_eq!(spec["locale"], json!("en-GB"));
    assert_eq!(spec["route"], json!("/"));
    assert_eq!(spec["review_status"], json!("draft"));
    assert_eq!(spec["block_count"], json!(1));
    assert_eq!(spec["target"]["adapter"], json!("homepage_manifest_v1"));
    assert_eq!(detail["plan"]["document_id"], json!(plan_id));
    assert_eq!(detail["plan"]["page_plan_sha"], json!(plan_sha));

    let findings = detail["check_findings"].as_array().expect("check findings");
    assert_eq!(findings.len(), 5, "{detail}");
    for finding in findings {
        assert_eq!(finding["ok"], json!(true), "{finding}");
        assert_eq!(
            finding["checklist_version"],
            json!("content.checklist/1"),
            "{finding}"
        );
    }
    assert!(
        findings
            .iter()
            .any(|finding| finding["check"] == json!("caveats")),
        "{findings:?}"
    );

    let qa_refs = detail["qa_artifacts"].as_array().expect("qa artifacts");
    assert_eq!(qa_refs.len(), 1, "{detail}");
    assert_eq!(qa_refs[0]["document_id"], json!(qa_id));
    assert_eq!(qa_refs[0]["schema"], json!("content.qa_report/1"));
    assert_eq!(qa_refs[0]["status"], json!("pass"));
    assert_eq!(
        qa_refs[0]["page_plan_sha"],
        json!(plan_sha),
        "the QA artifact reference binds the plan sha"
    );
    assert_eq!(qa_refs[0]["artifacts"][0]["kind"], json!("screenshots"));

    assert_eq!(detail["delivery"]["status"], json!("pr_open"));
    assert_eq!(
        detail["delivery"]["pr_url"],
        json!("https://github.com/acme/site/pull/42")
    );
    assert_eq!(
        detail["pr_link"],
        json!("https://github.com/acme/site/pull/42")
    );

    // A page from another tenant is refused, and the other tenant never sees this page.
    let (bob_spec, _bob_plan, _bob_sha) = render_page(&running, BOB, "Bob").await;
    let (status, bob_list) = running
        .invoke("content.page_list", BOB, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "bob page_list: {bob_list}");
    let bob_items = output(&bob_list)["items"].as_array().expect("bob items");
    assert!(
        bob_items
            .iter()
            .all(|item| item["document_id"] != json!(spec_id)),
        "tenant A's page must not appear in tenant B's list: {bob_items:?}"
    );
    assert!(
        bob_items
            .iter()
            .any(|item| item["document_id"] == json!(bob_spec)),
        "tenant B sees its own page: {bob_items:?}"
    );

    let (status, refused) = running
        .invoke(
            "content.page_get",
            BOB,
            json!({"document_id": spec_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 404,
        "another tenant's page is refused, not returned: {refused}"
    );
    let (status, refused) = running
        .invoke(
            "content.page_get",
            TOKEN,
            json!({"document_id": bob_spec}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 404,
        "tenant A cannot read tenant B's page: {refused}"
    );

    // An unknown page id is a 404 too.
    let (status, refused) = running
        .invoke(
            "content.page_get",
            TOKEN,
            json!({"document_id": Uuid::now_v7()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "unknown page is refused: {refused}");

    // The action registry exposes both reads as tenant-scoped reads.
    let registry = conveyor_actions::registry::registry();
    for action in ["content.page_list", "content.page_get"] {
        let spec = registry
            .get(action)
            .unwrap_or_else(|| panic!("{action} is registered"));
        assert_eq!(spec.effect.as_str(), "read", "{action}");
        assert_eq!(spec.scope_names(), vec!["documents:read"], "{action}");
    }

    running.shutdown().await;
}
