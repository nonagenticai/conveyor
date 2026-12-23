//! CONTENT WP4 (conveyor#2944) — the versioned repo-native website adapter
//! (`homepage_manifest_v1`), its pinned renderer contract fixture and the unchanged W1 seam.
//!
//! `@verify=contentwp4.1` `manifest_body_assets_handoff`: a `site.page_spec/2` on channel
//! `website` renders through `content.page_render` to manifest front-matter, a closed-block
//! `<main>` body with escaped copy and no unsafe constructs, an asset file plan with
//! `repo_path`/`sha256`/`bytes`, a bounded index-entry patch and a deterministic
//! `page_plan_sha`; no build script, hosting or cluster configuration is edited and no build
//! output is synthesised.
//! `@verify=contentwp4.2`: W1's `site.publish_page` approval gate, harness bundle shape and tests
//! stay unchanged beside the adapter.
//! `@verify=contentwp4.3` `contract_fixture_pinned_commit`: the adapter contract is pinned to the
//! renderer fixture commit; a matching contract passes and a changed contract is a harness request.
//!
//! Run with `conveyor-actions --test content_website_adapter`.

use crate::support;

use std::path::Path;

use conveyor_actions::content::website_adapter::{
    ADAPTER_NAME, RENDERER_BUILD_SCRIPT, RENDERER_FIXTURE_COMMIT, RENDERER_FIXTURE_REPOSITORY,
    RendererContract, default_renderer_contract,
};
use conveyor_actions::registry::registry;
use serde_json::{Value, json};

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

async fn compose(running: &support::Running, title: &str, body: &str, meta: Value) -> String {
    let (status, response) = running
        .invoke(
            "documents.compose",
            TOKEN,
            json!({"title": title, "body": body, "meta": meta}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "documents.compose {title}: {response}");
    output(&response)["id"]
        .as_str()
        .expect("the composed document id")
        .to_owned()
}

async fn website_fixture(running: &support::Running) -> String {
    let asset_id = compose(
        running,
        "Hero asset",
        "# Hero asset\n\nA supplied hero image description.\n",
        json!({}),
    )
    .await;
    let evidence_id = compose(
        running,
        "Evidence ledger",
        "# Evidence ledger\n\nPinned claim.\n",
        json!({"evidence_ledger": {"schema": "content.evidence_ledger/1", "sources": [], "claims": []}}),
    )
    .await;
    let figure_plan_id = compose(
        running,
        "Figure plan",
        "# Figure plan\n",
        json!({"figure_plan": {"schema": "content.figure_plan/1", "figures": []}}),
    )
    .await;
    let brief_id = compose(
        running,
        "Website brief",
        "# Website brief\n",
        json!({"content_brief": {
            "schema": "content.content_brief/1",
            "channel": "website",
            "audience": "Tenant content owners",
            "goals": ["Launch the channel-neutral content contract"],
            "claims": ["One channel-neutral content spec serves every channel"],
            "caveats": ["Benchmarks are not official ranks"],
            "i18n": "en_only",
            "target": {
                "repository_id": "repo-1",
                "adapter": "homepage_manifest_v1",
                "base": "main",
                "page_path": "content/pages/home.md",
                "route": "/",
                "asset_root": "assets/pages/home/",
                "index_entry": "content/index.json"
            }
        }}),
    )
    .await;
    let spec = json!({
        "schema": "site.page_spec/2",
        "domain": "merqi.nl",
        "channel": "website",
        "locale": "en-GB",
        "i18n": "en_only",
        "brief": {"document_id": brief_id, "summary": "Launch the channel-neutral content contract"},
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
            {"id": "hero", "kind": "hero", "title": "A clear promise", "subtitle": "Launch with confidence", "body": "Safe 2 < 3 & \"quoted\" copy"},
            {"id": "prose", "kind": "prose", "heading": "Prose", "body": "One channel-neutral contract."},
            {"id": "cards", "kind": "cards", "items": [{"id": "card-1", "title": "Typed blocks", "body": "Closed kinds only."}]},
            {"id": "table", "kind": "table", "columns": ["Metric", "Value"], "rows": [["Channels", "4"]]},
            {"id": "figure", "kind": "figure", "asset_id": "hero", "alt": "Hero diagram", "caption": "The content core"},
            {"id": "callout", "kind": "callout", "tone": "info", "body": "Evidence precedes assertions."},
            {"id": "faq", "kind": "faq", "items": [{"question": "Which channels?", "answer": "Website, newsletter, video and multimedia."}]},
            {"id": "links", "kind": "links", "links": [{"kind": "internal", "label": "Home", "href": "/"}, {"kind": "repo", "label": "Repository", "url": "https://github.com/nonagenticai/conveyor"}]},
            {"id": "chips", "kind": "chips", "chips": ["Evidence", "Review", "Delivery"]}
        ],
        "assets": [{"id": "hero", "document_id": asset_id, "media_type": "image/svg+xml"}],
        "links": [
            {"kind": "internal", "label": "Pricing", "href": "/pricing"},
            {"kind": "repo", "label": "Conveyor", "url": "https://github.com/nonagenticai/conveyor"}
        ]
    });
    compose(
        running,
        "Home page spec",
        "# Home page spec\n",
        json!({"page_spec": spec}),
    )
    .await
}

// @verify=contentwp4.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn manifest_body_assets_handoff() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let document_id = website_fixture(&running).await;

    let (status, body) = running
        .invoke(
            "content.page_render",
            TOKEN,
            json!({"document_id": document_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.page_render: {body}");
    let out = output(&body);
    assert_eq!(out["schema"], json!("content.page_plan/1"));
    assert_eq!(out["adapter"], json!(ADAPTER_NAME));
    assert_eq!(out["created"], json!(true));
    let plan_sha = out["page_plan_sha"].as_str().expect("page_plan_sha");
    assert_eq!(plan_sha.len(), 64);
    assert!(
        plan_sha
            .chars()
            .all(|ch| ch.is_ascii_hexdigit() && !ch.is_ascii_uppercase())
    );

    // Manifest front-matter carries the renderer contract markers.
    let front = out["manifest_front_matter"].as_str().expect("front matter");
    assert!(front.starts_with("<!--build"), "{front}");
    assert!(front.ends_with("-->"), "{front}");
    assert!(front.contains(plan_sha), "{front}");
    assert!(front.contains("\"route\":\"/\""), "{front}");
    assert!(
        front.contains("\"adapter\":\"homepage_manifest_v1\""),
        "{front}"
    );

    // Closed-block main body, escaped copy, no raw HTML/scripts/Mermaid/external assets/handlers.
    let main = out["main_body"].as_str().expect("main body");
    assert!(main.starts_with("<main "), "{main}");
    assert!(
        main.contains(&format!("data-page-plan-sha=\"{plan_sha}\"")),
        "{main}"
    );
    assert!(main.contains("data-block-id=\"hero\""), "{main}");
    assert!(main.contains("data-kind=\"table\""), "{main}");
    assert!(main.contains("data-kind=\"figure\""), "{main}");
    assert!(main.contains("data-kind=\"faq\""), "{main}");
    assert!(
        main.contains("Safe 2 &lt; 3 &amp; &quot;quoted&quot; copy"),
        "{main}"
    );
    assert!(!main.contains("Safe 2 < 3"), "{main}");
    for forbidden in [
        "<script",
        "<iframe",
        "<object",
        "<embed",
        "javascript:",
        "class=\"mermaid\"",
        "onerror=",
        "onload=",
        "onclick=",
        "src=\"http",
    ] {
        assert!(
            !main.to_ascii_lowercase().contains(forbidden),
            "forbidden construct {forbidden:?} in {main}"
        );
    }
    let asset_entry = out["files"]
        .as_array()
        .expect("files")
        .iter()
        .find(|file| file["repo_path"] == json!("assets/pages/home/hero.svg"))
        .expect("asset file plan entry");
    assert_eq!(
        asset_entry["bytes"],
        json!("# Hero asset\n\nA supplied hero image description.\n".len() as i64)
    );
    assert_eq!(asset_entry["sha256"].as_str().map(str::len), Some(64));
    assert!(main.contains("/assets/pages/home/hero.svg"), "{main}");

    // File plan entries carry repo_path, sha256 and bytes; no build/hosting/cluster path or
    // synthesised build output is present.
    let files = out["files"].as_array().expect("files");
    let paths: Vec<&str> = files
        .iter()
        .map(|file| file["repo_path"].as_str().expect("repo_path"))
        .collect();
    assert!(paths.contains(&"content/pages/home.md"), "{paths:?}");
    assert!(paths.contains(&"assets/pages/home/hero.svg"), "{paths:?}");
    assert!(paths.contains(&"content/index.json"), "{paths:?}");
    for file in files {
        assert_eq!(file["sha256"].as_str().map(str::len), Some(64), "{file}");
        assert!(
            file["bytes"].as_u64().is_some_and(|bytes| bytes > 0),
            "{file}"
        );
        let path = file["repo_path"].as_str().expect("repo_path");
        for forbidden in [
            "scripts/",
            ".github/",
            "hosting/",
            "cluster/",
            "k8s/",
            "dist/",
            "Dockerfile",
            "Makefile",
        ] {
            assert!(!path.contains(forbidden), "protected path {path:?}");
        }
    }
    assert_eq!(out["index_entry_patch"]["bounded"], json!(true));
    assert_eq!(out["index_entry_patch"]["max_entries"], json!(64));
    assert_eq!(out["index_entry_patch"]["entry"]["route"], json!("/"));
    assert_eq!(
        out["renderer_contract_commit"],
        json!(RENDERER_FIXTURE_COMMIT)
    );

    // Deterministic repeat returns the same plan sha and the same stored document.
    let (status, again) = running
        .invoke(
            "content.page_render",
            TOKEN,
            json!({"document_id": document_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "repeat content.page_render: {again}");
    assert_eq!(output(&again)["page_plan_sha"], json!(plan_sha));
    assert_eq!(output(&again)["document_id"], out["document_id"]);
    assert_eq!(output(&again)["created"], json!(false));

    let plan_id = out["document_id"].as_str().expect("plan doc id");
    let (status, stored) = running
        .invoke(
            "documents.get",
            TOKEN,
            json!({"id": plan_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "documents.get: {stored}");
    assert_eq!(
        output(&stored)["meta"]["page_plan"]["schema"],
        json!("content.page_plan/1")
    );
    assert_eq!(
        output(&stored)["meta"]["page_plan"]["page_plan_sha"],
        json!(plan_sha)
    );

    // An external asset is refused: the adapter emits supplied asset documents only.
    let brief_id = compose(
        &running,
        "External brief",
        "# Brief\n",
        json!({"content_brief": {
            "schema": "content.content_brief/1",
            "channel": "website",
            "audience": "Tenant content owners",
            "goals": ["Refuse external assets"],
            "claims": ["Assets are supplied documents"],
            "caveats": ["No external asset URLs"],
            "i18n": "en_only",
            "target": {"repository_id": "repo-1", "adapter": "homepage_manifest_v1", "base": "main", "page_path": "content/pages/ext.md", "route": "/ext"}
        }}),
    )
    .await;
    let external_spec = compose(
        &running,
        "External page spec",
        "# External spec\n",
        json!({"page_spec": {
            "schema": "site.page_spec/2",
            "domain": "merqi.nl",
            "channel": "website",
            "locale": "en-GB",
            "i18n": "en_only",
            "brief": {"document_id": brief_id, "summary": "External asset refusal"},
            "target": {"repository_id": "repo-1", "adapter": "homepage_manifest_v1", "base": "main", "page_path": "content/pages/ext.md", "route": "/ext"},
            "blocks": [{"id": "hero", "kind": "hero", "title": "External"}],
            "assets": [{"id": "ext", "url": "https://cdn.example.com/hero.png", "media_type": "image/png"}]
        }}),
    )
    .await;
    let (status, refused) = running
        .invoke(
            "content.page_render",
            TOKEN,
            json!({"document_id": external_spec}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "external asset must be refused: {refused}");
    assert_eq!(refused["errors"][0]["code"], json!("external_asset"));
    running.shutdown().await;
}

// @verify=contentwp4.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn w1_publish_seam_stays_unchanged() {
    use conveyor_actions::site::page_spec::{
        BUNDLE_SCHEMA, PAGE_SPEC_SCHEMA, PAGE_SPEC_SCHEMA_V2, PUBLISH_GATE,
    };
    assert_eq!(PUBLISH_GATE, "site.publish_page");
    assert_eq!(BUNDLE_SCHEMA, "site.page_bundle/1");
    assert_eq!(PAGE_SPEC_SCHEMA, "site.page_spec/1");
    assert_eq!(PAGE_SPEC_SCHEMA_V2, "site.page_spec/2");
    let registry = registry();
    for name in [
        "site.plan",
        "site.publish",
        "site.verify",
        "site.inventory_list",
        "site.publish_page",
    ] {
        assert!(registry.get(name).is_some(), "{name} must stay registered");
    }
    let publish_page = registry
        .get("site.publish_page")
        .expect("site.publish_page");
    assert_eq!(publish_page.effect.as_str(), "write");
    assert_eq!(publish_page.scope_names(), vec!["documents:write"]);

    // W1's page-spec and publish tests stay unmodified and green in their own target.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let w1 = std::fs::read_to_string(root.join("tests/w1.rs")).expect("w1.rs");
    assert!(
        w1.contains("fn w1_publish_is_gated_and_versioned()"),
        "W1 publish test present"
    );
    assert!(
        w1.contains("site.page_bundle/1"),
        "W1 bundle shape asserted"
    );
    assert!(
        w1.contains("page_spec_self_approved"),
        "W1 distinct-review gate asserted"
    );
    let page_spec =
        std::fs::read_to_string(root.join("src/site/page_spec.rs")).expect("page_spec.rs");
    assert!(
        page_spec.contains("approved_target_state_tx"),
        "W1 approval gate read"
    );
    assert!(
        page_spec.contains("PUBLISH_GATE"),
        "W1 publish gate constant"
    );
}

// @verify=contentwp4.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn contract_fixture_pinned_commit() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let fixture_path = root.join("tests/fixtures/content/renderer_contract.json");
    let raw = std::fs::read_to_string(&fixture_path).expect("read renderer contract fixture");
    let fixture: RendererContract =
        serde_json::from_str(&raw).expect("renderer contract fixture parses");
    assert_eq!(fixture.schema, "content.renderer_contract/1");
    assert_eq!(fixture.adapter, ADAPTER_NAME);
    assert_eq!(fixture.repository, RENDERER_FIXTURE_REPOSITORY);
    assert_eq!(fixture.commit, RENDERER_FIXTURE_COMMIT);
    assert_eq!(fixture.commit.len(), 40);
    assert!(fixture.commit.chars().all(|ch| ch.is_ascii_hexdigit()));
    assert_eq!(fixture.build_script, RENDERER_BUILD_SCRIPT);
    assert_eq!(fixture.source_file, "scripts/assemble.py");
    assert_eq!(fixture, default_renderer_contract());

    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let document_id = website_fixture(&running).await;

    // The matching pinned contract passes the adapter contract check.
    let (status, body) = running
        .invoke(
            "content.page_render",
            TOKEN,
            json!({"document_id": document_id, "renderer_contract": fixture}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "matching contract: {body}");
    assert_eq!(
        output(&body)["renderer_contract_commit"],
        json!(RENDERER_FIXTURE_COMMIT)
    );

    // A changed renderer contract is reported as a harness request, never a renderer edit.
    let mut changed = fixture.clone();
    changed.max_index_entries = 128;
    changed.allowed_block_kinds.push("raw_html".to_owned());
    let (status, refused) = running
        .invoke(
            "content.page_render",
            TOKEN,
            json!({"document_id": document_id, "renderer_contract": changed}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "changed contract must be refused: {refused}");
    assert_eq!(refused["type"], json!("harness_request"));
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("harness request")
    );
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains(RENDERER_FIXTURE_COMMIT)
    );
    running.shutdown().await;
}

async fn render_with_target(
    running: &support::Running,
    page_path: &str,
    asset_root: Option<&str>,
    index_entry: Option<&str>,
) -> (u16, Value) {
    let brief_id = compose(
        running,
        "Path brief",
        "# Path brief\n",
        json!({"content_brief": {
            "schema": "content.content_brief/1",
            "channel": "website",
            "audience": "Tenant content owners",
            "goals": ["Refuse repository path escapes"],
            "claims": ["The adapter owns only content/ and assets/"],
            "caveats": ["Repository paths outside the content roots are refused"],
            "i18n": "en_only",
            "target": {"repository_id": "repo-1", "adapter": "homepage_manifest_v1", "base": "main", "page_path": "content/pages/path.md", "route": "/path"}
        }}),
    )
    .await;
    let mut target = json!({
        "repository_id": "repo-1",
        "adapter": "homepage_manifest_v1",
        "base": "main",
        "page_path": page_path,
        "route": "/path"
    });
    if let Some(asset_root) = asset_root {
        target["asset_root"] = json!(asset_root);
    }
    if let Some(index_entry) = index_entry {
        target["index_entry"] = json!(index_entry);
    }
    let spec_id = compose(
        running,
        "Path page spec",
        "# Path page spec\n",
        json!({"page_spec": {
            "schema": "site.page_spec/2",
            "domain": "merqi.nl",
            "channel": "website",
            "locale": "en-GB",
            "i18n": "en_only",
            "brief": {"document_id": brief_id, "summary": "Refuse path escapes"},
            "target": target,
            "blocks": [{"id": "hero", "kind": "hero", "title": "Path guard"}]
        }}),
    )
    .await;
    running
        .invoke(
            "content.page_render",
            TOKEN,
            json!({"document_id": spec_id}),
            None,
            None,
            None,
        )
        .await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn repository_paths_outside_content_and_assets_are_refused() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let cases: [(&str, Option<&str>, Option<&str>, &str); 10] = [
        ("src/main.rs", None, None, "path_not_allowed"),
        ("package.json", None, None, "protected_path"),
        (".env", None, None, "invalid_path"),
        ("../content/pages/home.md", None, None, "invalid_path"),
        ("assets/pages/home.md", None, None, "path_not_allowed"),
        (
            "content/pages/path.md",
            Some("src/"),
            None,
            "path_not_allowed",
        ),
        (
            "content/pages/path.md",
            Some("content/"),
            None,
            "path_not_allowed",
        ),
        (
            "content/pages/path.md",
            None,
            Some("Cargo.toml"),
            "protected_path",
        ),
        ("content/pages/path.md", None, Some(".env"), "invalid_path"),
        (
            "content/pages/path.md",
            None,
            Some("assets/index.json"),
            "path_not_allowed",
        ),
    ];
    for (page_path, asset_root, index_entry, expected_code) in cases {
        let (status, refused) =
            render_with_target(&running, page_path, asset_root, index_entry).await;
        assert_eq!(
            status, 422,
            "path case {page_path:?}/{asset_root:?}/{index_entry:?} must be refused: {refused}"
        );
        assert_eq!(
            refused["errors"][0]["code"],
            json!(expected_code),
            "path case {page_path:?}/{asset_root:?}/{index_entry:?}: {refused}"
        );
    }

    // The same spec under the adapter-owned roots still renders.
    let (status, rendered) = render_with_target(
        &running,
        "content/pages/path.md",
        Some("assets/pages/path/"),
        Some("content/index.json"),
    )
    .await;
    assert_eq!(status, 200, "contained paths render: {rendered}");
    running.shutdown().await;
}
