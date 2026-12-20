//! CONTENT WP1 — the channel-neutral content spec (`site.page_spec/2`), legacy `/1` and the
//! content brief (`content.content_brief/1`).
//!
//! `@verify=contentwp1.2` a `/2` content spec stores typed blocks with server-owned tenant and
//! review status, active referenced documents, legacy `/1` stays readable and updatable and
//! malformed specs are refused with typed 422 field errors.
//! `@verify=contentwp1.3` a `content.content_brief/1` document names channel, audience, goals,
//! claims, caveats, i18n policy and target binding, is referenced by the spec and refuses missing
//! required fields with typed validation errors.
//!
//! `cargo test -p conveyor-actions --test content_spec`.

#[path = "support/mod.rs"]
mod support;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

async fn compose_document(
    running: &support::Running,
    token: &str,
    title: &str,
    meta: Option<Value>,
) -> Value {
    let mut input = json!({"title": title, "body": "# Document\n\nFixture document.\n"});
    if let Some(meta) = meta {
        input["meta"] = meta;
    }
    let (status, response) = running
        .invoke("documents.compose", token, input, None, None, None)
        .await;
    assert_eq!(status, 201, "documents.compose {title}: {response}");
    output(&response).clone()
}

fn content_brief_draft() -> Value {
    json!({
        "schema": "content.content_brief/1",
        "channel": "newsletter",
        "audience": "Tenant content owners",
        "goals": ["Announce the channel-neutral content contract"],
        "claims": [
            "One channel-neutral content spec serves every channel",
            {
                "id": "claim-1",
                "text": "Every claim cites pinned evidence",
                "evidence": ["source-1"]
            }
        ],
        "caveats": ["Benchmarks are not official ranks"],
        "i18n": "en_only",
        "target": {
            "repository_id": "11111111-1111-7111-8111-111111111111",
            "adapter": "newsletter_issue",
            "base": "main",
            "issue_id": "2026-12",
            "route": "/newsletter/2026-12",
            "asset_root": "assets/newsletter/"
        }
    })
}

fn legacy_page_spec_draft(brief_id: &str, asset_id: &str) -> Value {
    json!({"page_spec": {
        "domain": "merqi.nl",
        "locale": "en-GB",
        "brief": {"document_id": brief_id, "summary": "Legacy page brief"},
        "sections": [
            {"id": "hero", "heading": "Hero", "copy": "A legacy promise", "assets": ["hero"]}
        ],
        "assets": [
            {"id": "hero", "document_id": asset_id, "media_type": "text/markdown"}
        ]
    }})
}

fn content_spec_draft(
    brief_id: &str,
    evidence_id: &str,
    figure_plan_id: &str,
    asset_id: &str,
) -> Value {
    json!({
        "schema": "site.page_spec/2",
        "domain": "merqi.nl",
        "channel": "website",
        "locale": "en-GB",
        "i18n": "en_only",
        "brief": {
            "document_id": brief_id,
            "summary": "Launch the channel-neutral content contract"
        },
        "evidence": {"ledger_document_id": evidence_id},
        "figure_plan_document_id": figure_plan_id,
        "target": {
            "repository_id": "repo-1",
            "adapter": "homepage_manifest_v1",
            "base": "main",
            "page_path": "content/pages/home.md",
            "route": "/",
            "asset_root": "assets/pages/home/",
            "index_entry": "content/index.json"
        },
        "blocks": [
            {"id": "hero", "kind": "hero", "title": "A clear promise", "body": "Launch with confidence"},
            {"id": "prose", "kind": "prose", "body": "One channel-neutral contract."},
            {"id": "cards", "kind": "cards", "items": [
                {"id": "card-1", "title": "Typed blocks", "body": "Closed kinds only."}
            ]},
            {"id": "table", "kind": "table", "columns": ["Metric", "Value"], "rows": [["Channels", "4"]]},
            {"id": "figure", "kind": "figure", "asset_id": "hero", "alt": "Hero diagram", "caption": "The content core"},
            {"id": "callout", "kind": "callout", "tone": "info", "body": "Evidence precedes assertions."},
            {"id": "faq", "kind": "faq", "items": [
                {"question": "Which channels?", "answer": "Website, newsletter, video and multimedia."}
            ]},
            {"id": "links", "kind": "links", "links": [
                {"kind": "internal", "label": "Home", "href": "/"},
                {"kind": "repo", "label": "Repository", "url": "https://github.com/nonagenticai/conveyor"}
            ]},
            {"id": "chips", "kind": "chips", "chips": ["Evidence", "Review", "Delivery"]}
        ],
        "assets": [
            {"id": "hero", "document_id": asset_id, "media_type": "text/markdown"}
        ],
        "links": [
            {"kind": "internal", "label": "Pricing", "href": "/pricing"},
            {"kind": "repo", "label": "Conveyor", "url": "https://github.com/nonagenticai/conveyor"}
        ]
    })
}

async fn compose_page_spec_refused(
    running: &support::Running,
    title: &str,
    page_spec: Value,
) -> Value {
    let (status, response) = running
        .invoke(
            "documents.compose",
            TOKEN,
            json!({
                "title": title,
                "body": "# Refused\n",
                "meta": {"page_spec": page_spec},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{title}: {response}");
    output(&response).clone()
}

async fn compose_brief_refused(
    running: &support::Running,
    title: &str,
    content_brief: Value,
) -> Value {
    let (status, response) = running
        .invoke(
            "documents.compose",
            TOKEN,
            json!({
                "title": title,
                "body": "# Refused brief\n",
                "meta": {"content_brief": content_brief},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{title}: {response}");
    output(&response).clone()
}

fn assert_field_error(error: &Value, field: &str, code: &str) {
    let errors = error["errors"]
        .as_array()
        .unwrap_or_else(|| panic!("no errors[] in the refusal: {error}"));
    assert!(
        errors
            .iter()
            .any(|entry| entry["field"] == json!(field) && entry["code"] == json!(code)),
        "expected field error {field}/{code}, got {error}"
    );
}

async fn create_active_document(running: &support::Running, title: &str) -> String {
    let document = compose_document(running, TOKEN, title, None).await;
    document["id"]
        .as_str()
        .expect("the composed document id")
        .to_owned()
}

// @verify=contentwp1.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn spec_v2_and_legacy_v1() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let brief = compose_document(
        &running,
        TOKEN,
        "Content brief",
        Some(json!({"content_brief": content_brief_draft()})),
    )
    .await;
    let brief_id = brief["id"].as_str().expect("brief id").to_owned();
    let evidence_id = create_active_document(&running, "Evidence ledger").await;
    let figure_plan_id = create_active_document(&running, "Figure plan").await;
    let asset_id = create_active_document(&running, "Hero asset").await;

    // A /2 content spec draft stores typed blocks, its channel/target and server-owned fields.
    let draft = content_spec_draft(&brief_id, &evidence_id, &figure_plan_id, &asset_id);
    let spec = compose_document(
        &running,
        TOKEN,
        "Content spec v2",
        Some(json!({"page_spec": draft})),
    )
    .await;
    let spec_id = spec["id"].as_str().expect("spec id").to_owned();
    let version = spec["version"].as_i64().expect("spec version");
    let stored = &spec["meta"]["page_spec"];
    assert_eq!(stored["schema"], json!("site.page_spec/2"), "{spec}");
    assert_eq!(stored["tenant"], json!("dev-a"), "{spec}");
    assert_eq!(stored["review_status"], json!("draft"), "{spec}");
    assert_eq!(stored["channel"], json!("website"), "{spec}");
    assert_eq!(stored["domain"], json!("merqi.nl"), "{spec}");
    assert_eq!(stored["locale"], json!("en-GB"), "{spec}");
    assert_eq!(stored["i18n"], json!("en_only"), "{spec}");
    assert_eq!(stored["brief"]["document_id"], json!(brief_id), "{spec}");
    assert_eq!(
        stored["evidence"]["ledger_document_id"],
        json!(evidence_id),
        "{spec}"
    );
    assert_eq!(
        stored["figure_plan_document_id"],
        json!(figure_plan_id),
        "{spec}"
    );
    assert_eq!(
        stored["target"]["adapter"],
        json!("homepage_manifest_v1"),
        "{spec}"
    );
    assert_eq!(
        stored["target"]["page_path"],
        json!("content/pages/home.md"),
        "{spec}"
    );
    assert_eq!(
        stored["target"]["index_entry"],
        json!("content/index.json"),
        "{spec}"
    );
    let blocks = stored["blocks"].as_array().expect("the typed blocks");
    assert_eq!(blocks.len(), 9, "{spec}");
    let kinds: Vec<&str> = blocks
        .iter()
        .map(|block| block["kind"].as_str().expect("a block kind"))
        .collect();
    assert_eq!(
        kinds,
        vec![
            "hero", "prose", "cards", "table", "figure", "callout", "faq", "links", "chips"
        ],
        "{spec}"
    );
    assert_eq!(
        stored["assets"][0]["document_id"],
        json!(asset_id),
        "{spec}"
    );
    assert_eq!(stored["links"][0]["href"], json!("/pricing"), "{spec}");

    // A draft with channel/blocks and no schema marker also writes /2.
    let mut unmarked = content_spec_draft(&brief_id, &evidence_id, &figure_plan_id, &asset_id);
    if let Some(object) = unmarked.as_object_mut() {
        object.remove("schema");
    }
    let unmarked_spec = compose_document(
        &running,
        TOKEN,
        "Content spec unmarked",
        Some(json!({"page_spec": unmarked})),
    )
    .await;
    assert_eq!(
        unmarked_spec["meta"]["page_spec"]["schema"],
        json!("site.page_spec/2"),
        "{unmarked_spec}"
    );

    // A stored/echoed /2 spec is accepted on update; server-owned fields are re-derived.
    let mut echoed = stored.clone();
    echoed["tenant"] = json!("other-tenant");
    echoed["review_status"] = json!("reviewed");
    echoed["blocks"][1]["body"] = json!("Updated channel-neutral copy.");
    let (status, updated) = running
        .invoke(
            "documents.update",
            TOKEN,
            json!({"id": spec_id, "meta": {"page_spec": echoed}}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "echoed /2 documents.update: {updated}");
    let out = output(&updated);
    assert_eq!(out["version"], json!(version + 1), "{updated}");
    assert_eq!(
        out["meta"]["page_spec"]["schema"],
        json!("site.page_spec/2"),
        "{updated}"
    );
    assert_eq!(
        out["meta"]["page_spec"]["tenant"],
        json!("dev-a"),
        "{updated}"
    );
    assert_eq!(
        out["meta"]["page_spec"]["review_status"],
        json!("draft"),
        "{updated}"
    );
    assert_eq!(
        out["meta"]["page_spec"]["blocks"][1]["body"],
        json!("Updated channel-neutral copy."),
        "{updated}"
    );

    // A body-only update keeps the stored /2 spec without refusing it.
    let next = version + 1;
    let (status, updated) = running
        .invoke(
            "documents.update",
            TOKEN,
            json!({"id": spec_id, "body": "# Updated body\n"}),
            Some(&format!("\"{next}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "body-only /2 documents.update: {updated}");
    assert_eq!(
        output(&updated)["meta"]["page_spec"]["schema"],
        json!("site.page_spec/2"),
        "{updated}"
    );

    // Legacy /1 documents remain readable and updatable through prepare_page_spec_tx.
    let legacy_brief_id = create_active_document(&running, "Legacy brief").await;
    let legacy_asset_id = create_active_document(&running, "Legacy asset").await;
    let legacy = compose_document(
        &running,
        TOKEN,
        "Legacy page spec",
        Some(legacy_page_spec_draft(&legacy_brief_id, &legacy_asset_id)),
    )
    .await;
    assert_eq!(
        legacy["meta"]["page_spec"]["schema"],
        json!("site.page_spec/1"),
        "{legacy}"
    );
    let legacy_id = legacy["id"].as_str().expect("legacy id").to_owned();
    let legacy_version = legacy["version"].as_i64().expect("legacy version");
    let legacy_changed = json!({"page_spec": {
        "domain": "merqi.nl",
        "locale": "en-GB",
        "brief": {"document_id": legacy_brief_id, "summary": "Updated legacy brief"},
        "sections": [
            {"id": "hero", "heading": "Hero", "copy": "An updated legacy promise", "assets": ["hero"]}
        ],
        "assets": [
            {"id": "hero", "document_id": legacy_asset_id, "media_type": "text/markdown"}
        ]
    }});
    let (status, updated) = running
        .invoke(
            "documents.update",
            TOKEN,
            json!({"id": legacy_id, "meta": legacy_changed}),
            Some(&format!("\"{legacy_version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "legacy /1 documents.update: {updated}");
    assert_eq!(
        output(&updated)["version"],
        json!(legacy_version + 1),
        "{updated}"
    );
    assert_eq!(
        output(&updated)["meta"]["page_spec"]["schema"],
        json!("site.page_spec/1"),
        "{updated}"
    );
    assert_eq!(
        output(&updated)["meta"]["page_spec"]["sections"][0]["copy"],
        json!("An updated legacy promise"),
        "{updated}"
    );

    // Typed 422 refusals.
    let mut bad_kind = content_spec_draft(&brief_id, &evidence_id, &figure_plan_id, &asset_id);
    bad_kind["blocks"] = json!([{"id": "bad", "kind": "embed", "url": "https://example.com"}]);
    let error = compose_page_spec_refused(&running, "Unknown block kind", bad_kind).await;
    assert_field_error(&error, "meta.page_spec.blocks[0].kind", "invalid_value");

    let mut raw_html = content_spec_draft(&brief_id, &evidence_id, &figure_plan_id, &asset_id);
    raw_html["blocks"] = json!([{"id": "bad", "kind": "prose", "html": "<p>raw</p>"}]);
    let error = compose_page_spec_refused(&running, "Raw HTML field", raw_html).await;
    assert_field_error(&error, "meta.page_spec.blocks[0].html", "raw_html");

    let mut script_text = content_spec_draft(&brief_id, &evidence_id, &figure_plan_id, &asset_id);
    script_text["blocks"] = json!([
        {"id": "bad", "kind": "prose", "body": "<script>alert(1)</script>"}
    ]);
    let error = compose_page_spec_refused(&running, "Script text", script_text).await;
    assert_field_error(&error, "meta.page_spec.blocks[0].body", "raw_html");

    let mut duplicate = content_spec_draft(&brief_id, &evidence_id, &figure_plan_id, &asset_id);
    duplicate["blocks"] = json!([
        {"id": "same", "kind": "prose", "body": "One"},
        {"id": "same", "kind": "hero", "title": "Two"}
    ]);
    let error = compose_page_spec_refused(&running, "Duplicate block id", duplicate).await;
    assert_field_error(&error, "meta.page_spec.blocks[1].id", "duplicate");

    let mut unsafe_link = content_spec_draft(&brief_id, &evidence_id, &figure_plan_id, &asset_id);
    unsafe_link["links"] = json!([
        {"kind": "internal", "label": "Bad", "url": "javascript:alert(1)"}
    ]);
    let error = compose_page_spec_refused(&running, "Unsafe link URL", unsafe_link).await;
    assert_field_error(&error, "meta.page_spec.links[0].url", "invalid_value");

    let mut unsafe_asset = content_spec_draft(&brief_id, &evidence_id, &figure_plan_id, &asset_id);
    unsafe_asset["assets"] = json!([
        {"id": "hero", "url": "data:text/plain;base64,SGVsbG8="}
    ]);
    let error = compose_page_spec_refused(&running, "Unsafe asset URL", unsafe_asset).await;
    assert_field_error(&error, "meta.page_spec.assets[0].url", "invalid_value");

    let mut missing_ref = content_spec_draft(&brief_id, &evidence_id, &figure_plan_id, &asset_id);
    missing_ref["blocks"] = json!([
        {"id": "figure", "kind": "figure", "asset_id": "missing", "alt": "Missing"}
    ]);
    let error = compose_page_spec_refused(&running, "Missing asset ref", missing_ref).await;
    assert_field_error(&error, "meta.page_spec.blocks[0].asset_id", "unknown_asset");

    // A cited document that is not active in the tenant is refused typed.
    let inactive_id = create_active_document(&running, "Inactive asset").await;
    sqlx::query("UPDATE document SET status = 'deleted' WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(&inactive_id).expect("inactive asset uuid"))
        .execute(&pg.super_pool)
        .await
        .expect("mark the cited document inactive");
    let inactive = content_spec_draft(&brief_id, &evidence_id, &figure_plan_id, &inactive_id);
    let error = compose_page_spec_refused(&running, "Inactive asset document", inactive).await;
    assert_field_error(&error, "meta.page_spec.assets[0].document_id", "not_found");

    let inactive_evidence_id = create_active_document(&running, "Inactive evidence").await;
    sqlx::query("UPDATE document SET status = 'deleted' WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(&inactive_evidence_id).expect("inactive evidence uuid"))
        .execute(&pg.super_pool)
        .await
        .expect("mark the evidence document inactive");
    let inactive_evidence =
        content_spec_draft(&brief_id, &inactive_evidence_id, &figure_plan_id, &asset_id);
    let error =
        compose_page_spec_refused(&running, "Inactive evidence document", inactive_evidence).await;
    assert_field_error(
        &error,
        "meta.page_spec.evidence.ledger_document_id",
        "not_found",
    );

    running.shutdown().await;
}

// @verify=contentwp1.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn content_brief_document() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let brief = compose_document(
        &running,
        TOKEN,
        "Content brief",
        Some(json!({"content_brief": content_brief_draft()})),
    )
    .await;
    let brief_id = brief["id"].as_str().expect("brief id").to_owned();
    let version = brief["version"].as_i64().expect("brief version");
    assert_eq!(brief["status"], json!("active"), "{brief}");
    let stored = &brief["meta"]["content_brief"];
    assert_eq!(
        stored["schema"],
        json!("content.content_brief/1"),
        "{brief}"
    );
    assert_eq!(stored["tenant"], json!("dev-a"), "{brief}");
    assert_eq!(stored["review_status"], json!("draft"), "{brief}");
    assert_eq!(stored["channel"], json!("newsletter"), "{brief}");
    assert_eq!(
        stored["audience"],
        json!("Tenant content owners"),
        "{brief}"
    );
    assert_eq!(
        stored["goals"].as_array().expect("goals").len(),
        1,
        "{brief}"
    );
    assert_eq!(
        stored["claims"].as_array().expect("claims").len(),
        2,
        "{brief}"
    );
    assert_eq!(
        stored["claims"][1]["text"],
        json!("Every claim cites pinned evidence"),
        "{brief}"
    );
    assert_eq!(
        stored["caveats"][0],
        json!("Benchmarks are not official ranks")
    );
    assert_eq!(stored["i18n"], json!("en_only"), "{brief}");
    assert_eq!(
        stored["target"]["adapter"],
        json!("newsletter_issue"),
        "{brief}"
    );
    assert_eq!(stored["target"]["issue_id"], json!("2026-12"), "{brief}");
    assert_eq!(
        stored["target"]["route"],
        json!("/newsletter/2026-12"),
        "{brief}"
    );

    // The brief is referenced from a /2 spec by brief.document_id (summary optional).
    let spec = compose_document(
        &running,
        TOKEN,
        "Spec citing the brief",
        Some(json!({"page_spec": {
            "domain": "merqi.nl",
            "channel": "newsletter",
            "locale": "en-GB",
            "i18n": "en_only",
            "brief": {"document_id": brief_id},
            "target": {
                "repository_id": "11111111-1111-7111-8111-111111111111",
                "adapter": "newsletter_issue",
                "base": "main",
                "issue_id": "2026-12",
                "route": "/newsletter/2026-12",
                "asset_root": "assets/newsletter/"
            },
            "blocks": [
                {"id": "intro", "kind": "prose", "body": "The first issue."}
            ]
        }})),
    )
    .await;
    assert_eq!(
        spec["meta"]["page_spec"]["brief"]["document_id"],
        json!(brief_id),
        "{spec}"
    );
    assert_eq!(
        spec["meta"]["page_spec"]["schema"],
        json!("site.page_spec/2"),
        "{spec}"
    );

    // A stored/echoed brief is accepted on update; tenant and review_status are re-derived.
    let mut echoed = stored.clone();
    echoed["tenant"] = json!("other-tenant");
    echoed["review_status"] = json!("reviewed");
    echoed["audience"] = json!("Updated audience");
    let (status, updated) = running
        .invoke(
            "documents.update",
            TOKEN,
            json!({"id": brief_id, "meta": {"content_brief": echoed}}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "echoed brief documents.update: {updated}");
    let out = output(&updated);
    assert_eq!(out["version"], json!(version + 1), "{updated}");
    assert_eq!(
        out["meta"]["content_brief"]["schema"],
        json!("content.content_brief/1"),
        "{updated}"
    );
    assert_eq!(
        out["meta"]["content_brief"]["tenant"],
        json!("dev-a"),
        "{updated}"
    );
    assert_eq!(
        out["meta"]["content_brief"]["review_status"],
        json!("draft"),
        "{updated}"
    );
    assert_eq!(
        out["meta"]["content_brief"]["audience"],
        json!("Updated audience"),
        "{updated}"
    );

    // `messages` is accepted in place of `claims`.
    let mut messages_draft = content_brief_draft();
    if let Some(object) = messages_draft.as_object_mut() {
        object.remove("claims");
        object.insert(
            "messages".to_owned(),
            json!(["One message for the audience"]),
        );
    }
    let messages_brief = compose_document(
        &running,
        TOKEN,
        "Messages brief",
        Some(json!({"content_brief": messages_draft})),
    )
    .await;
    assert_eq!(
        messages_brief["meta"]["content_brief"]["messages"][0],
        json!("One message for the audience"),
        "{messages_brief}"
    );

    // Missing channel, audience, claims and i18n are refused with typed field errors.
    let mut missing_channel = content_brief_draft();
    if let Some(object) = missing_channel.as_object_mut() {
        object.remove("channel");
    }
    let error = compose_brief_refused(&running, "Missing channel", missing_channel).await;
    assert_field_error(&error, "meta.content_brief.channel", "required");

    let mut missing_audience = content_brief_draft();
    if let Some(object) = missing_audience.as_object_mut() {
        object.remove("audience");
    }
    let error = compose_brief_refused(&running, "Missing audience", missing_audience).await;
    assert_field_error(&error, "meta.content_brief.audience", "required");

    let mut missing_claims = content_brief_draft();
    if let Some(object) = missing_claims.as_object_mut() {
        object.remove("claims");
    }
    let error = compose_brief_refused(&running, "Missing claims", missing_claims).await;
    assert_field_error(&error, "meta.content_brief.claims", "required");

    let mut missing_i18n = content_brief_draft();
    if let Some(object) = missing_i18n.as_object_mut() {
        object.remove("i18n");
    }
    let error = compose_brief_refused(&running, "Missing i18n", missing_i18n).await;
    assert_field_error(&error, "meta.content_brief.i18n", "required");

    for (key, field) in [
        ("goals", "meta.content_brief.goals"),
        ("caveats", "meta.content_brief.caveats"),
        ("target", "meta.content_brief.target"),
    ] {
        let mut missing = content_brief_draft();
        if let Some(object) = missing.as_object_mut() {
            object.remove(key);
        }
        let error = compose_brief_refused(&running, &format!("Missing {key}"), missing).await;
        assert_field_error(&error, field, "required");
    }

    let mut bad_channel = content_brief_draft();
    bad_channel["channel"] = json!("podcast");
    let error = compose_brief_refused(&running, "Unknown channel", bad_channel).await;
    assert_field_error(&error, "meta.content_brief.channel", "invalid_value");

    running.shutdown().await;
}
