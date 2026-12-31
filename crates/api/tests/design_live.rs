//! #128: the live, unauthenticated design window.
//!
//! `cargo test -p conveyor-api --test design_live`.
//!
//! The pack is served from Postgres for one configured public tenant: the snapshot and the
//! published outputs are live, a private row is a `404 no-store`, the ETag revalidates, HEAD has
//! no body, a malformed id is a live `404`, an unset tenant is a `404`, and a closed pool is a
//! `503`.

use crate::support;

use base64::Engine as _;
use conveyor_domain::TenantId;
use serde_json::json;
use uuid::Uuid;

/// The support config with one extra setting: the tenant whose published rows are public.
fn config_with_public_tenant(pg: &support::Pg, slug: &str) -> conveyor_api::Config {
    let runtime_url = pg.runtime_url.clone();
    let owner_url = pg.owner_url.clone();
    let slug = slug.to_owned();
    conveyor_api::Config::from_lookup(move |key| match key {
        "DATABASE_URL" | "DATABASE_LISTEN_URL" => Some(runtime_url.clone()),
        "DATABASE_MIGRATE_URL" => Some(owner_url.clone()),
        "CONVEYOR_DEV_AUTH" => Some("1".into()),
        "BIND_ADDR" => Some("127.0.0.1:0".into()),
        "APP_KEY" => Some("conveyor".into()),
        "CONVEYOR_PUBLIC_TENANT" => Some(slug.clone()),
        "CONVEYOR_GIT_SHA" => Some("0123456789abcdef".into()),
        _ => None,
    })
    .expect("test config")
}

async fn get(running: &support::Running, path: &str) -> reqwest::Response {
    reqwest::Client::new()
        .get(format!("{}{path}", running.base()))
        .send()
        .await
        .expect("http request")
}

/// P2.1 (#1212): the standards route serves the newest `record_snapshot` row and reports its
/// version and lag as the freshness fact; the age remains the display, and a snapshot behind the
/// state is marked stale.
#[tokio::test(flavor = "multi_thread")]
async fn the_standards_route_serves_the_snapshot_and_its_version_lag() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "public", "alice", "Alice").await;
    let tenant: Uuid = sqlx::query_scalar("SELECT id FROM tenant WHERE slug = 'public'")
        .fetch_one(&pg.super_pool)
        .await
        .expect("the public tenant");
    // The record is at version 3; the served snapshot was written at version 2.
    sqlx::query("INSERT INTO record_state (tenant_id, version) VALUES ($1, 3)")
        .bind(tenant)
        .execute(&pg.super_pool)
        .await
        .expect("record state");
    let body = json!({
        "schema": "design-standards/v1",
        "artefacts": [{"id": "a-1", "status": "evidenced"}],
    });
    sqlx::query(
        "INSERT INTO record_snapshot (tenant_id, version, source_sha, json) \
         VALUES ($1, 2, 'sha-2', $2)",
    )
    .bind(tenant)
    .bind(body.to_string())
    .execute(&pg.super_pool)
    .await
    .expect("record snapshot");

    let running =
        support::Running::start_with_config(config_with_public_tenant(&pg, "public")).await;
    let response = get(&running, "/design/data/standards.json").await;
    assert_eq!(response.status(), 200);
    let header = |name: &str| {
        response
            .headers()
            .get(name)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned)
    };
    assert_eq!(header("x-record-version").as_deref(), Some("2"));
    assert_eq!(header("x-record-lag").as_deref(), Some("1"));
    assert!(
        header("x-record-age-seconds").is_some(),
        "the display age remains alongside the provenance"
    );
    assert_eq!(
        header("warning").as_deref(),
        Some("110 - \"Response is stale\""),
        "a lagging snapshot is marked stale"
    );
    let served = response.text().await.expect("the record body");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&served).expect("the served record is JSON"),
        body
    );

    // The `.js` wrapper carries the same row.
    let js = get(&running, "/design/data/standards.js").await;
    assert_eq!(js.status(), 200);
    let wrapper = js.text().await.expect("the wrapper body");
    assert!(
        wrapper.starts_with("window.CONVEYOR_STANDARDS = "),
        "{wrapper}"
    );
    // #4600: the record has its own cache. Reading it neither builds nor waits for the view.
    assert!(!running.state.design.started());
}

#[tokio::test(flavor = "multi_thread")]
async fn published_attachments_are_served_safely_and_leave_with_the_parent() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "public", "alice", "Alice").await;
    let running =
        support::Running::start_with_config(config_with_public_tenant(&pg, "public")).await;

    let parent = compose(
        &pg,
        seeded.tenant,
        &running,
        "dev:alice",
        "Evidence",
        "# Evidence",
        true,
    )
    .await;
    let png_bytes = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    let png = base64::engine::general_purpose::STANDARD.encode(png_bytes);
    let (status, attachment) = running
        .invoke(
            "documents.create",
            "dev:alice",
            json!({
                "title": "evidence.png",
                "content_type": "image/png",
                "content_base64": png,
                "parent_document_id": parent,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{attachment}");
    let attachment = &attachment["output"];
    let id = attachment["id"].as_str().expect("attachment id").to_owned();
    let hash = attachment["content_hash"]
        .as_str()
        .expect("content hash")
        .to_owned();

    let response = get(&running, &format!("/design/docs/attachment-{id}")).await;
    assert_eq!(response.status(), 200);
    assert_eq!(
        response
            .headers()
            .get("content-type")
            .and_then(|value| value.to_str().ok()),
        Some("image/png")
    );
    assert!(
        response
            .headers()
            .get("content-disposition")
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
            .starts_with("inline"),
        "a png is inline"
    );
    assert_eq!(
        response
            .headers()
            .get("x-content-type-options")
            .and_then(|value| value.to_str().ok()),
        Some("nosniff")
    );
    assert!(
        response
            .headers()
            .get("content-security-policy")
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
            .contains("sandbox"),
        "every attachment is sandboxed"
    );
    let etag = format!("\"{hash}\"");
    assert_eq!(
        response
            .headers()
            .get("etag")
            .and_then(|value| value.to_str().ok()),
        Some(etag.as_str())
    );
    assert_eq!(response.bytes().await.expect("bytes").as_ref(), png_bytes);

    // The same ETag revalidates, and HEAD carries no body.
    let revalidated = reqwest::Client::new()
        .get(format!("{}/design/docs/attachment-{id}", running.base()))
        .header("if-none-match", &etag)
        .send()
        .await
        .expect("revalidate");
    assert_eq!(revalidated.status(), 304);
    let head = reqwest::Client::new()
        .head(format!("{}/design/docs/attachment-{id}", running.base()))
        .send()
        .await
        .expect("head");
    assert_eq!(head.status(), 200);
    assert!(head.bytes().await.expect("head bytes").is_empty());

    // #1235: the render is served inline so the public page can display it.
    let svg = b"<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>";
    let (status, svg_attachment) = running
        .invoke(
            "documents.create",
            "dev:alice",
            json!({
                "title": "diagram.svg",
                "content_type": "image/svg+xml",
                "content_base64": base64::engine::general_purpose::STANDARD.encode(svg),
                "parent_document_id": parent,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{svg_attachment}");
    let svg_id = svg_attachment["output"]["id"]
        .as_str()
        .expect("svg id")
        .to_owned();
    let response = get(&running, &format!("/design/docs/attachment-{svg_id}")).await;
    assert_eq!(response.status(), 200);
    assert!(
        response
            .headers()
            .get("content-disposition")
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
            .starts_with("inline"),
        "the render is served inline"
    );

    // The public index carries both attachments under the published output.
    let outputs = get(&running, "/design/docs/outputs.js").await;
    assert_eq!(outputs.status(), 200);
    let index = outputs.text().await.expect("outputs body");
    assert!(index.contains(&id), "{index}");
    assert!(index.contains(&svg_id), "{index}");

    // Unpublishing the parent removes both on the next request.
    let (status, unpublished) = running
        .invoke(
            "documents.publish",
            "dev:alice",
            json!({"id": parent, "publish": false}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{unpublished}");
    let response = get(&running, &format!("/design/docs/attachment-{id}")).await;
    assert_eq!(response.status(), 404);
    assert_eq!(
        response
            .headers()
            .get("cache-control")
            .and_then(|value| value.to_str().ok()),
        Some("no-store")
    );
}

/// #537: a publishable-but-unpublished parent is not public; its attachment must not be served
/// through the unauthenticated window, nor enter the pack index.
#[tokio::test(flavor = "multi_thread")]
async fn a_publishable_but_unpublished_parent_serves_no_attachment() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "public", "alice", "Alice").await;
    let running =
        support::Running::start_with_config(config_with_public_tenant(&pg, "public")).await;

    let parent = compose(
        &pg,
        seeded.tenant,
        &running,
        "dev:alice",
        "Evidence",
        "# Evidence",
        false,
    )
    .await;
    let png = base64::engine::general_purpose::STANDARD
        .encode([0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]);
    let (status, attachment) = running
        .invoke(
            "documents.create",
            "dev:alice",
            json!({
                "title": "evidence.png",
                "content_type": "image/png",
                "content_base64": png,
                "parent_document_id": parent,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{attachment}");
    let attachment_id = attachment["output"]["id"]
        .as_str()
        .expect("attachment id")
        .to_owned();

    // The legacy state: the bit is set, `published_at` was never stamped.
    sqlx::query("UPDATE document SET publishable = true, published_at = NULL WHERE id = $1")
        .bind(Uuid::parse_str(&parent).expect("parent id"))
        .execute(&pg.super_pool)
        .await
        .expect("legacy limbo");

    let response = get(
        &running,
        &format!("/design/docs/attachment-{attachment_id}"),
    )
    .await;
    assert_eq!(response.status(), 404, "the parent is not public");
    assert_eq!(
        response
            .headers()
            .get("cache-control")
            .and_then(|value| value.to_str().ok()),
        Some("no-store")
    );

    let index = get(&running, "/design/docs/outputs.js")
        .await
        .text()
        .await
        .expect("outputs index");
    assert!(!index.contains(&parent), "{index}");
    assert!(!index.contains(&attachment_id), "{index}");

    // Publishing the parent enters both; no category means no template gate to fail.
    // #2083: entering the public window is a decision for exactly this document.
    support::publish_gate(&pg, seeded.tenant, &parent).await;
    let (status, published) = running
        .invoke(
            "documents.publish",
            "dev:alice",
            json!({"id": parent, "publish": true}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{published}");
    let response = get(
        &running,
        &format!("/design/docs/attachment-{attachment_id}"),
    )
    .await;
    assert_eq!(response.status(), 200);
}

async fn compose(
    pg: &support::Pg,
    tenant: TenantId,
    running: &support::Running,
    token: &str,
    title: &str,
    body: &str,
    publish: bool,
) -> String {
    let (status, document) = running
        .invoke(
            "documents.compose",
            token,
            json!({"title": title, "body": body}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{document}");
    let id = document["output"]["id"].as_str().expect("id").to_owned();
    if publish {
        // #2083: the publish transition reads an approved gate for exactly this document.
        support::publish_gate(pg, tenant, &id).await;
        // `publishable` alone is not publication: the public window reads `published_at`.
        let (status, published) = running
            .invoke(
                "documents.publish",
                token,
                json!({"id": id, "publish": true}),
                Some("\"1\""),
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{published}");
    }
    id
}

// @verify=PROV.2
#[tokio::test(flavor = "multi_thread")]
async fn the_live_window_serves_published_rows_and_hides_the_rest() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "public", "alice", "Alice").await;
    let other = support::seed(&pg, "other", "bob", "Bob").await;
    let running =
        support::Running::start_with_config(config_with_public_tenant(&pg, "public")).await;

    let body = "# Programme note\n\nA decision recorded from the console.";
    let published = compose(
        &pg,
        seeded.tenant,
        &running,
        "dev:alice",
        "Design note",
        body,
        true,
    )
    .await;
    let private = compose(
        &pg,
        seeded.tenant,
        &running,
        "dev:alice",
        "Private note",
        body,
        false,
    )
    .await;
    let foreign = compose(
        &pg,
        other.tenant,
        &running,
        "dev:bob",
        "Other tenant",
        body,
        true,
    )
    .await;

    // The snapshot is live and names the configured tenant and the deployed sha.
    let response = get(&running, "/design/data/snapshot.js").await;
    assert_eq!(response.status(), 200);
    let cache = response
        .headers()
        .get("cache-control")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_owned();
    assert_eq!(cache, "private, no-cache");
    let etag = response
        .headers()
        .get("etag")
        .and_then(|value| value.to_str().ok())
        .expect("an ETag")
        .to_owned();
    let snapshot = response.text().await.expect("snapshot");
    assert!(
        snapshot.starts_with("window.CONVEYOR_SNAPSHOT = {"),
        "{snapshot}"
    );
    assert!(snapshot.contains("\"tenant\":\"public\""), "{snapshot}");
    assert!(snapshot.contains("0123456789abcdef"), "{snapshot}");

    // A matching If-None-Match is a 304 with the same ETag and no new body.
    let revalidated = reqwest::Client::new()
        .get(format!("{}/design/data/snapshot.js", running.base()))
        .header("if-none-match", &etag)
        .send()
        .await
        .expect("revalidate");
    assert_eq!(revalidated.status(), 304);
    assert_eq!(
        revalidated
            .headers()
            .get("etag")
            .and_then(|value| value.to_str().ok()),
        Some(etag.as_str())
    );

    // HEAD mirrors GET without a body.
    let head = reqwest::Client::new()
        .head(format!("{}/design/data/snapshot.js", running.base()))
        .send()
        .await
        .expect("head");
    assert_eq!(head.status(), 200);
    assert!(head.headers().get("etag").is_some());
    assert!(head.bytes().await.expect("head body").is_empty());

    // The index lists the published row and not the private or the foreign one.
    let index = get(&running, "/design/docs/outputs.js").await;
    assert_eq!(index.status(), 200);
    let index = index.text().await.expect("outputs");
    assert!(index.starts_with("window.CONVEYOR_OUTPUTS = {"), "{index}");
    assert!(index.contains(&published), "{index}");
    assert!(!index.contains(&private), "{index}");
    assert!(!index.contains(&foreign), "{index}");
    // PROV.2: the live index records the configured image sha as the commit.
    assert!(
        index.contains("\"commit\":\"0123456789abcdef\""),
        "the live outputs index records the configured git_sha: {index}"
    );

    // One rendered page carries the Markdown as HTML.
    let page = get(&running, &format!("/design/docs/output-{published}.html")).await;
    assert_eq!(page.status(), 200);
    let page = page.text().await.expect("page");
    assert!(
        page.contains("data-provenance-commit=\"0123456789abcdef\""),
        "the live page records the configured git_sha: {page}"
    );
    assert!(page.contains("<h1>Programme note</h1>"), "{page}");
    assert!(
        page.contains("A decision recorded from the console."),
        "{page}"
    );

    // A private row, a foreign row and a malformed id are live 404s that are never cached.
    for path in [
        format!("/design/docs/output-{private}.html"),
        format!("/design/docs/output-{foreign}.html"),
        "/design/docs/output-not-a-uuid.html".to_owned(),
    ] {
        let miss = get(&running, &path).await;
        assert_eq!(miss.status(), 404, "{path}");
        assert_eq!(
            miss.headers()
                .get("cache-control")
                .and_then(|value| value.to_str().ok()),
            Some("no-store"),
            "{path}"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn public_bytes_are_redacted_and_inert() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "public", "alice", "Alice").await;
    let running =
        support::Running::start_with_config(config_with_public_tenant(&pg, "public")).await;

    // Built at runtime so the source does not carry a credential-shaped literal.
    let token = format!("ghp_{}", "A".repeat(30));
    let body = format!(
        "# Unsafe\n\n<script>alert(1)</script>\n\n<img src=x onerror=alert(1)>\n\n\
         [click](javascript:alert(1))\n\nalice@example.com\n\n{token}\n"
    );
    let id = compose(
        &pg,
        seeded.tenant,
        &running,
        "dev:alice",
        &format!("note {token}"),
        &body,
        true,
    )
    .await;

    let page = get(&running, &format!("/design/docs/output-{id}.html"))
        .await
        .text()
        .await
        .expect("page");
    assert!(!page.contains("<script"), "{page}");
    assert!(!page.contains("<img"), "{page}");
    assert!(page.contains("&lt;img"), "{page}");
    assert!(!page.to_ascii_lowercase().contains("javascript:"), "{page}");
    assert!(!page.contains("alice@example.com"), "{page}");
    assert!(!page.contains(&token), "{page}");
    assert!(page.contains("[redacted-token]"), "{page}");

    let index = get(&running, "/design/docs/outputs.js")
        .await
        .text()
        .await
        .expect("index");
    assert!(!index.contains(&token), "{index}");
    assert!(index.contains("[redacted-token]"), "{index}");
}

/// #433: the programme is downloadable — the same rows the page renders, as JSON and as CSV.
#[tokio::test(flavor = "multi_thread")]
async fn the_programme_is_downloadable_as_json_and_csv() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "public", "alice", "Alice").await;
    let running =
        support::Running::start_with_config(config_with_public_tenant(&pg, "public")).await;

    let response = get(&running, "/design/data/programme.json").await;
    assert_eq!(response.status(), 200);
    assert_eq!(
        response
            .headers()
            .get("content-type")
            .and_then(|value| value.to_str().ok()),
        Some("application/json; charset=utf-8")
    );
    let body: serde_json::Value = response.json().await.expect("programme json");
    assert_eq!(body["schema"], "design-snapshot/v1", "{body}");
    assert!(body["generated_at"].is_string(), "{body}");
    assert!(body["projects"].is_array(), "{body}");
    assert!(
        body["issue_registry"]["issues"].is_array(),
        "the download carries the issue registry the page joins against: {body}"
    );

    let response = get(&running, "/design/data/programme.csv").await;
    assert_eq!(response.status(), 200);
    assert_eq!(
        response
            .headers()
            .get("content-type")
            .and_then(|value| value.to_str().ok()),
        Some("text/csv; charset=utf-8")
    );
    let text = response.text().await.expect("programme csv");
    let mut lines = text.lines();
    assert_eq!(
        lines.next(),
        Some("key,name,tranche,status,blocked_by,units_open,units_claimed,issues,plan")
    );
    assert_eq!(
        lines.count(),
        0,
        "this tenant has no programme project, so the download is the header alone"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn no_public_tenant_is_a_closed_window() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "public", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    for path in [
        "/design/data/snapshot.js",
        "/design/data/programme.json",
        "/design/data/programme.csv",
        "/design/docs/outputs.js",
        "/design/docs/output-00000000-0000-0000-0000-000000000000.html",
    ] {
        let response = get(&running, path).await;
        assert_eq!(response.status(), 404, "{path}");
        assert_eq!(
            response
                .headers()
                .get("cache-control")
                .and_then(|value| value.to_str().ok()),
            Some("no-store"),
            "{path}"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_closed_pool_is_a_503_not_a_placeholder() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "public", "alice", "Alice").await;
    let running =
        support::Running::start_with_config(config_with_public_tenant(&pg, "public")).await;
    running.state.pool.close().await;

    let response = get(&running, "/design/data/snapshot.js").await;
    assert_eq!(response.status(), 503);
    assert_eq!(
        response
            .headers()
            .get("cache-control")
            .and_then(|value| value.to_str().ok()),
        Some("no-store")
    );
}

/// #1326: a published byte-backed document is a public output. Its render is listed in the pack
/// index, its page carries the render (PNG embedded, SVG a download link), and its bytes are
/// served by the same route that serves a published parent's attachments. Unpublished, it is 404.
#[tokio::test(flavor = "multi_thread")]
async fn a_published_byte_backed_document_is_a_public_output() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "public", "alice", "Alice").await;
    let running =
        support::Running::start_with_config(config_with_public_tenant(&pg, "public")).await;

    let svg_bytes = b"<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>";
    let (status, created) = running
        .invoke(
            "documents.create",
            "dev:alice",
            json!({
                "title": "A rendered diagram",
                "content_type": "image/svg+xml",
                "content_base64": base64::engine::general_purpose::STANDARD.encode(svg_bytes),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let svg_id = created["output"]["id"].as_str().expect("svg id").to_owned();

    // Unpublished: the byte route does not serve it.
    let response = get(&running, &format!("/design/docs/attachment-{svg_id}")).await;
    assert_eq!(
        response.status(),
        404,
        "an unpublished byte row is not public"
    );

    // #2083: the byte-backed row's publish is a decision for exactly this document.
    support::publish_gate(&pg, seeded.tenant, &svg_id).await;
    let (status, published) = running
        .invoke(
            "documents.publish",
            "dev:alice",
            json!({"id": svg_id, "publish": true}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{published}");

    // The bytes are served under the recorded type, inline, under a sandbox CSP.
    let response = get(&running, &format!("/design/docs/attachment-{svg_id}")).await;
    assert_eq!(response.status(), 200);
    assert_eq!(
        response
            .headers()
            .get("content-type")
            .and_then(|value| value.to_str().ok()),
        Some("image/svg+xml")
    );
    assert!(
        response
            .headers()
            .get("content-disposition")
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
            .starts_with("inline"),
        "the render is served inline"
    );
    assert_eq!(
        response
            .headers()
            .get("x-content-type-options")
            .and_then(|value| value.to_str().ok()),
        Some("nosniff")
    );
    assert_eq!(response.bytes().await.expect("bytes").as_ref(), svg_bytes);

    // The pack lists it and its page embeds the render in a figure (#1235).
    let index = get(&running, "/design/docs/outputs.js")
        .await
        .text()
        .await
        .expect("outputs index");
    assert!(index.contains(&svg_id), "{index}");
    let page = get(&running, &format!("/design/docs/output-{svg_id}.html")).await;
    assert_eq!(page.status(), 200);
    let html = page.text().await.expect("output page");
    assert!(
        html.contains(&format!("href=\"attachment-{svg_id}\"")),
        "{html}"
    );
    assert!(
        html.contains(&format!(
            "<figure class=\"render\"><a href=\"attachment-{svg_id}\" rel=\"noopener\"><img src=\"attachment-{svg_id}\""
        )),
        "the render is the page's figure: {html}"
    );

    // A PNG is embedded by the page; it stays inline from the byte route.
    let png_bytes = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    let (status, created) = running
        .invoke(
            "documents.create",
            "dev:alice",
            json!({
                "title": "A rendered diagram (png)",
                "content_type": "image/png",
                "content_base64": base64::engine::general_purpose::STANDARD.encode(png_bytes),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let png_id = created["output"]["id"].as_str().expect("png id").to_owned();
    support::publish_gate(&pg, seeded.tenant, &png_id).await;
    let (status, published) = running
        .invoke(
            "documents.publish",
            "dev:alice",
            json!({"id": png_id, "publish": true}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{published}");
    // A page is read from its own row, so it opens as soon as it is published.
    let page = get(&running, &format!("/design/docs/output-{png_id}.html")).await;
    assert_eq!(page.status(), 200);
    let html = page.text().await.expect("png page");
    assert!(
        html.contains(&format!("<img src=\"attachment-{png_id}\"")),
        "{html}"
    );

    // #1235 P1.2: the route serves images only. A published non-image byte-backed document is
    // refused with 415 before its bytes are read, so the public route is never a file server.
    let (status, created) = running
        .invoke(
            "documents.create",
            "dev:alice",
            json!({
                "title": "a report (pdf)",
                "content_type": "application/pdf",
                "content_base64": base64::engine::general_purpose::STANDARD.encode(b"%PDF-1.4\n"),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let pdf_id = created["output"]["id"].as_str().expect("pdf id").to_owned();
    support::publish_gate(&pg, seeded.tenant, &pdf_id).await;
    let (status, published) = running
        .invoke(
            "documents.publish",
            "dev:alice",
            json!({"id": pdf_id, "publish": true}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{published}");
    let response = get(&running, &format!("/design/docs/attachment-{pdf_id}")).await;
    assert_eq!(response.status(), 415, "a non-image attachment is refused");

    // Unpublishing removes it on the next request. The publish transition does not move the
    // content version, so the ETag is still the create version.
    let (status, unpublished) = running
        .invoke(
            "documents.publish",
            "dev:alice",
            json!({"id": svg_id, "publish": false}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{unpublished}");
    let response = get(&running, &format!("/design/docs/attachment-{svg_id}")).await;
    assert_eq!(response.status(), 404);
}

#[tokio::test(flavor = "multi_thread")]
async fn an_unknown_public_tenant_is_a_closed_window() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "public", "alice", "Alice").await;
    let running =
        support::Running::start_with_config(config_with_public_tenant(&pg, "no-such-tenant")).await;

    let response = get(&running, "/design/data/snapshot.js").await;
    assert_eq!(response.status(), 404);
    assert_eq!(
        response
            .headers()
            .get("cache-control")
            .and_then(|value| value.to_str().ok()),
        Some("no-store")
    );
}

/// @verify=DVIEW.5 — the page goes with the next request; the built files stop naming the
/// document inside the bound the refresh states (30 s).
#[tokio::test(flavor = "multi_thread")]
async fn an_unpublished_document_leaves_every_public_file() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "public", "alice", "Alice").await;
    let running =
        support::Running::start_with_config(config_with_public_tenant(&pg, "public")).await;
    let id = compose(
        &pg,
        seeded.tenant,
        &running,
        "dev:alice",
        "Soon withdrawn",
        "# Soon withdrawn",
        true,
    )
    .await;
    let page = format!("/design/docs/output-{id}.html");
    let files = ["/design/data/snapshot.js", "/design/docs/outputs.js"];
    assert_eq!(get(&running, &page).await.status(), 200);
    for file in files {
        let body = get(&running, file).await.text().await.expect("the file");
        assert!(body.contains(&id), "{file} names the published document");
    }

    let (status, unpublished) = running
        .invoke(
            "documents.publish",
            "dev:alice",
            json!({"id": id, "publish": false}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{unpublished}");
    let withdrawn = std::time::Instant::now();
    assert_eq!(get(&running, &page).await.status(), 404);

    for file in files {
        loop {
            let asked = withdrawn.elapsed();
            let body = get(&running, file).await.text().await.expect("the file");
            if !body.contains(&id) {
                break;
            }
            assert!(
                asked < std::time::Duration::from_secs(30),
                "{file} still names the document {asked:?} after the unpublish"
            );
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        }
    }
    // It stays away, and the rebuilt files are complete.
    for file in files {
        let response = get(&running, file).await;
        assert_eq!(response.status(), 200, "{file}");
        assert!(!response.text().await.expect("the file").contains(&id));
    }
}

/// @verify=DVIEW.8 — a fresh view has nothing withdrawn, whatever kind of row it shows, and
/// each way a row stops being public is counted.
#[tokio::test(flavor = "multi_thread")]
async fn the_check_names_every_way_a_shown_row_is_withdrawn() {
    use conveyor_store::public_rows::{PublicCheck, PublicRows, check_tx};

    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "public", "alice", "Alice").await;
    let tenant = seeded.tenant;
    let owner = tenant.as_uuid();
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name) VALUES ($1, 'checked') RETURNING id",
    )
    .bind(owner)
    .fetch_one(&pg.super_pool)
    .await
    .expect("programme");
    // A programme project, a standalone project in flight, and a test row in the programme: the
    // snapshot shows the first two, the index draws from the first and the third.
    let project = async |key: &str, bound: bool, meta: serde_json::Value| -> Uuid {
        let project: Uuid = sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name, status, programme_id, meta)
             VALUES ($1, $2, $2, 'active', $3, $4) RETURNING id",
        )
        .bind(owner)
        .bind(key)
        .bind(bound.then_some(programme))
        .bind(meta)
        .fetch_one(&pg.super_pool)
        .await
        .expect("project");
        project
    };
    let bound = project("BOUND", true, json!({})).await;
    let alone = project("ALONE", false, json!({})).await;
    let test_row = project("TESTROW", true, json!({"test_row": true})).await;
    let card_type: Uuid = sqlx::query_scalar(
        "INSERT INTO card_type (tenant_id, code, label) VALUES ($1, 'delivery', 'Delivery')
         ON CONFLICT (tenant_id, code) DO UPDATE SET label = excluded.label
         RETURNING id",
    )
    .bind(owner)
    .fetch_one(&pg.super_pool)
    .await
    .expect("card type");
    sqlx::query("INSERT INTO card_type (tenant_id, code, label) VALUES ($1, 'other', 'Other')")
        .bind(owner)
        .execute(&pg.super_pool)
        .await
        .expect("another card type");
    let mut cards = Vec::new();
    for project in [bound, alone] {
        let board: Uuid = sqlx::query_scalar(
            "INSERT INTO board (tenant_id, project_id, name) VALUES ($1, $2, 'b') RETURNING id",
        )
        .bind(owner)
        .bind(project)
        .fetch_one(&pg.super_pool)
        .await
        .expect("board");
        let list: Uuid = sqlx::query_scalar(
            "INSERT INTO list (tenant_id, board_id, name, position, kind)
             VALUES ($1, $2, 'l', 0, 'active') RETURNING id",
        )
        .bind(owner)
        .bind(board)
        .fetch_one(&pg.super_pool)
        .await
        .expect("list");
        for position in 0..2 {
            let card: Uuid = sqlx::query_scalar(
                "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, position)
             VALUES ($1, $2, $3, $4, 'c', $5) RETURNING id",
            )
            .bind(owner)
            .bind(board)
            .bind(list)
            .bind(card_type)
            .bind(position)
            .fetch_one(&pg.super_pool)
            .await
            .expect("card");
            cards.push(card);
        }
    }
    let document = async |project: Option<Uuid>, parent: Option<Uuid>| -> Uuid {
        let id: Uuid = sqlx::query_scalar(if parent.is_none() {
            "INSERT INTO document (tenant_id, project_id, parent_document_id, kind, title, status,
                                   body, publishable, published_at)
             VALUES ($1, $2, $3, 'document', 'd', 'active', 'text', true, now()) RETURNING id"
        } else {
            "INSERT INTO document (tenant_id, project_id, parent_document_id, kind, title, status,
                                   object_key)
             VALUES ($1, $2, $3, 'attachment', 'a', 'active', 'attachments/a') RETURNING id"
        })
        .bind(owner)
        .bind(project)
        .bind(parent)
        .fetch_one(&pg.super_pool)
        .await
        .expect("document");
        id
    };
    let shown = document(Some(bound), None).await;
    let attachment = document(Some(bound), Some(shown)).await;
    document(None, None).await;
    document(Some(alone), None).await;
    document(Some(test_row), None).await;

    let pool = conveyor_store::connect(&pg.runtime_url)
        .await
        .expect("the runtime pool");
    let view = conveyor_pack::live::site_view(
        &pool,
        conveyor_pack::live::SiteArgs {
            tenant,
            tenant_slug: "public",
            issues: json!({"issues": []}),
            rework: None,
            feedback_url: "https://example.test/feedback",
            git_sha: "unknown",
            build_time: "unknown",
        },
    )
    .await
    .expect("the view");
    let rows: PublicRows = view.shown;
    assert_eq!(rows.documents.len(), 4, "{rows:?}");
    assert_eq!(rows.attachments, [attachment]);
    assert_eq!(rows.projects.len(), 2, "{rows:?}");
    assert_eq!(rows.programme_projects.len(), 2, "{rows:?}");
    assert!(
        cards[..2]
            .iter()
            .all(|id| rows.cards.iter().any(|card| card.id == *id)),
        "{rows:?}"
    );

    // Each change runs in a transaction that is rolled back, so every case starts from the view.
    let withdrawn = async |change: &'static str, id: Uuid| -> i64 {
        let mut tx = pg.super_pool.begin().await.expect("begin");
        let changed = sqlx::query(change)
            .bind(id)
            .execute(&mut *tx)
            .await
            .expect(change);
        assert_eq!(changed.rows_affected(), 1, "{change}");
        let PublicCheck { withdrawn, .. } =
            check_tx(&mut tx, tenant, &rows).await.expect("the check");
        tx.rollback().await.expect("rollback");
        withdrawn
    };
    for (edit, id) in [
        ("UPDATE document SET title = 'renamed' WHERE id = $1", shown),
        ("UPDATE card SET name = 'renamed' WHERE id = $1", cards[0]),
    ] {
        assert_eq!(withdrawn(edit, id).await, 0, "{edit}");
    }
    for (change, id) in [
        (
            "UPDATE document SET published_at = NULL WHERE id = $1",
            shown,
        ),
        (
            "UPDATE document SET status = 'deleted' WHERE id = $1",
            shown,
        ),
        // Unpublished and published again: the earlier content is withdrawn.
        (
            "UPDATE document SET published_at = published_at + interval '1 second' WHERE id = $1",
            shown,
        ),
        (
            "UPDATE document SET status = 'deleted' WHERE id = $1",
            attachment,
        ),
        (
            "UPDATE project SET programme_id = NULL WHERE id = $1",
            bound,
        ),
        ("UPDATE project SET status = 'draft' WHERE id = $1", alone),
        (
            "UPDATE project SET meta = '{\"test_row\": true}' WHERE id = $1",
            bound,
        ),
        ("DELETE FROM card WHERE id = $1", cards[0]),
        // The facts the public rule for card text reads (#4599).
        (
            "UPDATE card SET meta = '{\"interrupted_card_id\": \"x\"}' WHERE id = $1",
            cards[0],
        ),
        (
            "UPDATE card SET parent_card_id =
                    (SELECT id FROM card other
                      WHERE other.board_id = card.board_id AND other.id <> card.id)
              WHERE id = $1",
            cards[0],
        ),
        (
            "UPDATE card SET card_type_id =
                    (SELECT id FROM card_type WHERE tenant_id = card.tenant_id AND code = 'other')
              WHERE id = $1",
            cards[0],
        ),
    ] {
        assert!(withdrawn(change, id).await > 0, "{change}");
    }
}

/// @verify=DVIEW.14 — an attachment's bytes follow the page's project boundary, for its own
/// project and for its parent's.
#[tokio::test(flavor = "multi_thread")]
async fn an_attachment_leaves_with_its_project() {
    use conveyor_store::document::get_public_document_bytes_tx;

    let pg = support::Pg::fresh().await;
    let tenant = support::seed(&pg, "public", "alice", "Alice").await.tenant;
    let owner = tenant.as_uuid();
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name) VALUES ($1, 'checked') RETURNING id",
    )
    .bind(owner)
    .fetch_one(&pg.super_pool)
    .await
    .expect("programme");
    let mut projects = Vec::new();
    for key in ["PARENT", "CHILD"] {
        let project: Uuid = sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name, status, programme_id)
             VALUES ($1, $2, $2, 'active', $3) RETURNING id",
        )
        .bind(owner)
        .bind(key)
        .bind(programme)
        .fetch_one(&pg.super_pool)
        .await
        .expect("project");
        projects.push(project);
    }
    let parent: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, project_id, kind, title, status, body, publishable,
                               published_at)
         VALUES ($1, $2, 'document', 'd', 'active', 'text', true, now()) RETURNING id",
    )
    .bind(owner)
    .bind(projects[0])
    .fetch_one(&pg.super_pool)
    .await
    .expect("parent");
    let attachment: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, project_id, parent_document_id, kind, title, status,
                               object_key, content_hash)
         VALUES ($1, $2, $3, 'attachment', 'a', 'active', 'attachments/a', repeat('a', 64))
         RETURNING id",
    )
    .bind(owner)
    .bind(projects[1])
    .bind(parent)
    .fetch_one(&pg.super_pool)
    .await
    .expect("attachment");

    for outside in [None, Some(projects[0]), Some(projects[1])] {
        let mut tx = pg.super_pool.begin().await.expect("begin");
        sqlx::query("UPDATE project SET programme_id = NULL WHERE id = $1")
            .bind(outside)
            .execute(&mut *tx)
            .await
            .expect("the project leaves the programme");
        let public = get_public_document_bytes_tx(&mut tx, tenant, attachment)
            .await
            .expect("the read");
        assert_eq!(public.is_some(), outside.is_none(), "{outside:?} left");
        tx.rollback().await.expect("rollback");
    }
}

/// A programme project and a standalone one, each with a board, a card and a published document
/// that names the card and no project; the programme document has an attachment.
struct Work {
    tenant: Uuid,
    alone: Uuid,
    cards: Vec<Uuid>,
    documents: Vec<Uuid>,
    attachment: Uuid,
}

async fn work(pg: &support::Pg, tenant: TenantId) -> Work {
    let tenant = tenant.as_uuid();
    let insert = async |sql: &'static str, ids: &[Option<Uuid>], text: &str| -> Uuid {
        let mut query = sqlx::query_scalar(sql).bind(tenant).bind(text);
        for id in ids {
            query = query.bind(*id);
        }
        query.fetch_one(&pg.super_pool).await.expect(sql)
    };
    let programme = insert(
        "INSERT INTO programme (tenant_id, name) VALUES ($1, $2) RETURNING id",
        &[],
        "Work",
    )
    .await;
    let mut card_types = Vec::new();
    for code in ["delivery", "crm_lead", "lead"] {
        card_types.push(
            insert(
                "INSERT INTO card_type (tenant_id, code, label) VALUES ($1, $2, $2)
                 ON CONFLICT (tenant_id, code) DO UPDATE SET label = excluded.label RETURNING id",
                &[],
                code,
            )
            .await,
        );
    }
    let (mut projects, mut cards, mut documents) = (Vec::new(), Vec::new(), Vec::new());
    for (name, programme) in [("Bound", Some(programme)), ("Alone", None)] {
        let project = insert(
            "INSERT INTO project (tenant_id, key, name, status, programme_id)
             VALUES ($1, $2, $2, 'active', $3) RETURNING id",
            &[programme],
            name,
        )
        .await;
        let board = insert(
            "INSERT INTO board (tenant_id, name, project_id) VALUES ($1, $2, $3) RETURNING id",
            &[Some(project)],
            name,
        )
        .await;
        let list = insert(
            "INSERT INTO list (tenant_id, name, board_id, position, kind)
             VALUES ($1, $2, $3, 0, 'active') RETURNING id",
            &[Some(board)],
            name,
        )
        .await;
        let card = insert(
            "INSERT INTO card (tenant_id, name, board_id, list_id, card_type_id, position)
             VALUES ($1, $2, $3, $4, $5, 0) RETURNING id",
            &[Some(board), Some(list), Some(card_types[0])],
            name,
        )
        .await;
        documents.push(
            insert(
                "INSERT INTO document (tenant_id, title, body, card_id, kind, status, publishable,
                                       published_at)
                 VALUES ($1, $2, $2, $3, 'document', 'active', true, now()) RETURNING id",
                &[Some(card)],
                &format!("Output of {name}"),
            )
            .await,
        );
        projects.push(project);
        cards.push(card);
    }
    // Not an image, so the route answers 415 before it asks the object store for the bytes.
    let attachment = insert(
        "INSERT INTO document (tenant_id, title, parent_document_id, kind, status, object_key,
                               content_hash, meta)
         VALUES ($1, $2, $3, 'attachment', 'active', 'attachments/a', repeat('a', 64),
                 '{\"content_type\": \"application/pdf\"}') RETURNING id",
        &[Some(documents[0])],
        "a.pdf",
    )
    .await;
    Work {
        tenant,
        alone: projects[1],
        cards,
        documents,
        attachment,
    }
}

const TO_LEAD: &str = "UPDATE card SET card_type_id =
        (SELECT id FROM card_type WHERE tenant_id = card.tenant_id AND code = 'crm_lead')
  WHERE id = $1";

/// @verify=PUBPROJ.10 — an output of a withheld card, its attachment and an output of work on a
/// customer project answer 404 at their own addresses, and the Markdown export leaves them out.
#[tokio::test(flavor = "multi_thread")]
async fn withheld_work_is_not_served_at_its_own_address() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "public", "alice", "Alice").await;
    let work = work(&pg, seeded.tenant).await;
    let running =
        support::Running::start_with_config(config_with_public_tenant(&pg, "public")).await;
    let pool = conveyor_store::connect(&pg.runtime_url)
        .await
        .expect("the runtime pool");
    // A lead-project parent output whose own text names the card that becomes withheld, and an
    // attachment of it whose own text is clean.
    let programme_project: Uuid = sqlx::query_scalar(
        "SELECT b.project_id FROM board b JOIN card c ON c.board_id = b.id WHERE c.id = $1",
    )
    .bind(work.cards[0])
    .fetch_one(&pg.super_pool)
    .await
    .expect("the programme project");
    let leak_parent: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, project_id, title, body, category, kind, status,
                               publishable, published_at)
         VALUES ($1, $2, 'Leak parent', $3, 'project-brief', 'document', 'active', true, now())
         RETURNING id",
    )
    .bind(work.tenant)
    .bind(programme_project)
    .bind(format!("Notes about {}", work.cards[0]))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the lead-project parent output");
    let leak_attachment: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, title, parent_document_id, kind, status, object_key,
                               content_hash, meta)
         VALUES ($1, 'b.pdf', $2, 'attachment', 'active', 'attachments/b', repeat('b', 64),
                 '{\"content_type\": \"application/pdf\"}') RETURNING id",
    )
    .bind(work.tenant)
    .bind(leak_parent)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the attachment of the parent output");
    let change = async |sql: &'static str, id: Uuid| {
        let changed = sqlx::query(sql)
            .bind(id)
            .execute(&pg.super_pool)
            .await
            .expect(sql);
        assert_eq!(changed.rows_affected(), 1, "{sql}");
    };
    // The statuses of the two pages and the attachment, and which outputs the export carries.
    let served = async || {
        let mut statuses = Vec::new();
        for path in [
            format!("/design/docs/output-{}.html", work.documents[0]),
            format!("/design/docs/output-{}.html", work.documents[1]),
            format!("/design/docs/attachment-{}", work.attachment),
        ] {
            let response = get(&running, &path).await;
            statuses.push(response.status().as_u16());
            let body = response.text().await.expect("the body");
            if statuses.last() == Some(&404) {
                assert!(!body.contains("Output of"), "{path}: {body}");
            }
        }
        let export = conveyor_pack::export::build(&pool, seeded.tenant)
            .await
            .expect("the export");
        let text: String = export.map().into_values().collect();
        let exported = ["Output of Bound", "Output of Alone"].map(|title| text.contains(title));
        (statuses, exported)
    };

    let leak = async || {
        let page = get(&running, &format!("/design/docs/output-{leak_parent}.html"))
            .await
            .status()
            .as_u16();
        let attachment = get(
            &running,
            &format!("/design/docs/attachment-{leak_attachment}"),
        )
        .await
        .status()
        .as_u16();
        let export = conveyor_pack::export::build(&pool, seeded.tenant)
            .await
            .expect("the export");
        let text: String = export.map().into_values().collect();
        (page, attachment, text.contains("Leak parent"))
    };

    assert_eq!(served().await, (vec![200, 200, 415], [true, true]));
    assert_eq!(
        leak().await,
        (200, 415, true),
        "the parent output and its attachment start public"
    );
    // A lead on the programme board: its output and the attachment go, the other stays.
    change(TO_LEAD, work.cards[0]).await;
    assert_eq!(served().await, (vec![404, 200, 404], [false, true]));
    assert_eq!(
        leak().await,
        (404, 404, false),
        "the attachment follows the withheld parent document"
    );
    // The standalone project becomes customer work; its card keeps a public type.
    change(
        "INSERT INTO erp_contract (tenant_id, project_id, title)
         SELECT tenant_id, id, 'Contract' FROM project WHERE id = $1",
        work.alone,
    )
    .await;
    assert_eq!(served().await, (vec![404, 404, 404], [false, false]));
}

async fn built_view(pool: &sqlx::PgPool, tenant: TenantId) -> conveyor_pack::live::SiteView {
    conveyor_pack::live::site_view(
        pool,
        conveyor_pack::live::SiteArgs {
            tenant,
            tenant_slug: "public",
            issues: json!({"issues": []}),
            rework: None,
            feedback_url: "https://example.test/feedback",
            git_sha: "unknown",
            build_time: "unknown",
        },
    )
    .await
    .expect("the view")
}

/// @verify=PUBPROJ.11 — a project that becomes customer work, by each tie the rule follows, is a
/// withdrawal from the view that shows its work; work that was withheld when the view was built
/// is not one.
#[tokio::test(flavor = "multi_thread")]
async fn a_project_that_becomes_customer_work_is_withdrawn() {
    use conveyor_store::public_rows::{PublicRows, check_tx};

    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "public", "alice", "Alice").await;
    let work = work(&pg, seeded.tenant).await;
    // Withheld from the start: a lead's output in the programme, and a customer's own project.
    sqlx::query(TO_LEAD)
        .bind(work.cards[0])
        .execute(&pg.super_pool)
        .await
        .expect("the lead");
    let customer: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, status, project_type_code)
         VALUES ($1, 'CUSTOMER', 'Customer', 'active', 'crm') RETURNING id",
    )
    .bind(work.tenant)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the customer project");
    sqlx::query("INSERT INTO board (tenant_id, name, project_id) VALUES ($1, 'b', $2)")
        .bind(work.tenant)
        .bind(customer)
        .execute(&pg.super_pool)
        .await
        .expect("the customer board");

    let pool = conveyor_store::connect(&pg.runtime_url)
        .await
        .expect("the runtime pool");
    let rows: PublicRows = built_view(&pool, seeded.tenant).await.shown;
    assert!(!rows.projects.contains(&customer), "{rows:?}");
    assert!(!rows.described_projects.contains(&customer), "{rows:?}");
    assert!(rows.described_projects.contains(&work.alone), "{rows:?}");
    let shown: Vec<Uuid> = rows.documents.iter().map(|(id, _)| *id).collect();
    assert_eq!(shown, [work.documents[1]], "{rows:?}");
    assert!(rows.attachments.is_empty(), "{rows:?}");

    let withdrawn = async |change: Option<&'static str>| -> i64 {
        let mut tx = pg.super_pool.begin().await.expect("begin");
        if let Some(sql) = change {
            let changed = sqlx::query(sql)
                .bind(work.alone)
                .execute(&mut *tx)
                .await
                .expect(sql);
            assert_eq!(changed.rows_affected(), 1, "{sql}");
        }
        let check = check_tx(&mut tx, seeded.tenant, &rows)
            .await
            .expect("the check");
        tx.rollback().await.expect("rollback");
        check.withdrawn
    };
    assert_eq!(withdrawn(None).await, 0, "the view is steady");
    for change in [
        "UPDATE project SET project_type_code = 'crm' WHERE id = $1",
        "INSERT INTO sales_pipeline (tenant_id, name, board_id)
         SELECT tenant_id, 'Pipeline', id FROM board WHERE project_id = $1",
        "INSERT INTO sales_pipeline (tenant_id, name, board_id, project_id)
         SELECT tenant_id, 'Pipeline', id, $1::uuid FROM board WHERE name = 'Bound'",
        "INSERT INTO erp_contract (tenant_id, project_id, title)
         SELECT tenant_id, id, 'Contract' FROM project WHERE id = $1",
        "INSERT INTO card (tenant_id, name, board_id, list_id, card_type_id, position)
         SELECT b.tenant_id, 'Lead', b.id, l.id, t.id, 1
           FROM board b
           JOIN list l ON l.board_id = b.id
           JOIN card_type t ON t.tenant_id = b.tenant_id AND t.code = 'crm_lead'
          WHERE b.project_id = $1",
        CAPTURE_LEAD,
        "INSERT INTO erp_delivery (tenant_id, title, project_id)
         SELECT tenant_id, 'Delivery', id FROM project WHERE id = $1",
        "INSERT INTO sales_proposal (tenant_id, title, document_id)
         SELECT d.tenant_id, 'Proposal', d.id
           FROM document d JOIN card c ON c.id = d.card_id JOIN board b ON b.id = c.board_id
          WHERE b.project_id = $1",
        "UPDATE project SET parent_project_id =
                (SELECT id FROM project other
                  WHERE other.tenant_id = project.tenant_id AND other.key = 'CUSTOMER')
          WHERE id = $1",
    ] {
        assert!(withdrawn(Some(change)).await > 0, "{change}");
    }
}

/// A lead card as `lead.capture` writes it, on the board of project `$1`.
const CAPTURE_LEAD: &str = "INSERT INTO card (tenant_id, name, board_id, list_id, card_type_id,
                                              position)
     SELECT b.tenant_id, 'Quillon Vastergard', b.id, l.id, t.id, 1
       FROM board b
       JOIN list l ON l.board_id = b.id
       JOIN card_type t ON t.tenant_id = b.tenant_id AND t.code = 'lead'
      WHERE b.project_id = $1";

/// PUBPROJ.11 for a captured lead: the standalone project LEADS is shown with an ordinary card, an
/// output, a register item and an approval. The first lead on its board withdraws that view, and
/// the next one carries none of it and is steady. A lead on a programme project does the same. Names are invented.
#[tokio::test(flavor = "multi_thread")]
async fn a_captured_lead_withdraws_the_view_of_its_project() {
    use conveyor_store::public_rows::{PublicRows, check_tx};

    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "public", "alice", "Alice").await;
    let work = work(&pg, seeded.tenant).await;
    let leads: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, status)
         VALUES ($1, 'LEADS', 'Leads', 'active') RETURNING id",
    )
    .bind(work.tenant)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the leads project");
    let change = async |sql: &'static str| {
        let changed = sqlx::query(sql)
            .bind(leads)
            .execute(&pg.super_pool)
            .await
            .expect(sql);
        assert_eq!(changed.rows_affected(), 1, "{sql}");
    };
    for sql in [
        "INSERT INTO board (tenant_id, name, project_id)
         SELECT tenant_id, 'Leads', id FROM project WHERE id = $1",
        "INSERT INTO list (tenant_id, name, board_id, position, kind)
         SELECT tenant_id, 'New', id, 0, 'active' FROM board WHERE project_id = $1",
        "INSERT INTO card (tenant_id, name, board_id, list_id, card_type_id, position)
         SELECT b.tenant_id, 'Call Quillon Vastergard', b.id, l.id, t.id, 0
           FROM board b
           JOIN list l ON l.board_id = b.id
           JOIN card_type t ON t.tenant_id = b.tenant_id AND t.code = 'delivery'
          WHERE b.project_id = $1",
        "INSERT INTO document (tenant_id, title, body, card_id, kind, status, publishable,
                               published_at)
         SELECT c.tenant_id, 'Notes on Quillon Vastergard', 'Notes', c.id, 'document', 'active',
                true, now()
           FROM card c JOIN board b ON b.id = c.board_id
          WHERE b.project_id = $1",
        "INSERT INTO project_register_item (tenant_id, project_id, kind, title)
         SELECT tenant_id, id, 'risk', 'Risk for Quillon Vastergard' FROM project WHERE id = $1",
        "INSERT INTO approval (tenant_id, project_id, gate, kind, meta)
         SELECT tenant_id, id, 'human_approval', 'gate',
                jsonb_build_object('reason', 'for Quillon Vastergard')
           FROM project WHERE id = $1",
    ] {
        change(sql).await;
    }
    let pool = conveyor_store::connect(&pg.runtime_url)
        .await
        .expect("the runtime pool");
    let withdrawn = async |rows: &PublicRows| -> i64 {
        let mut tx = pg.super_pool.begin().await.expect("begin");
        check_tx(&mut tx, seeded.tenant, rows)
            .await
            .expect("the check")
            .withdrawn
    };

    let before = built_view(&pool, seeded.tenant).await;
    assert!(before.shown.described_projects.contains(&leads));
    for text in ["Call Quillon", "Notes on Quillon", "for Quillon"] {
        assert!(before.snapshot_js.contains(text), "{text}");
    }
    assert!(before.outputs_js.contains("Notes on Quillon"));
    assert_eq!(withdrawn(&before.shown).await, 0, "the view is steady");

    change(CAPTURE_LEAD).await;
    // The project, its ordinary card and that card's output. The new view has none of them.
    assert_eq!(withdrawn(&before.shown).await, 3);
    let after = built_view(&pool, seeded.tenant).await;
    assert!(!after.shown.projects.contains(&leads));
    assert!(!after.shown.described_projects.contains(&leads));
    assert!(after.shown.described_projects.contains(&work.alone));
    for file in [&after.snapshot_js, &after.outputs_js] {
        assert!(!file.contains("Vastergard"), "the withheld text is served");
    }
    assert_eq!(withdrawn(&after.shown).await, 0, "the new view is steady");

    // The first lead of a programme project withdraws the view too, although its row stays.
    let bound: Uuid = sqlx::query_scalar(
        "SELECT b.project_id FROM board b JOIN card c ON c.board_id = b.id WHERE c.id = $1",
    )
    .bind(work.cards[0])
    .fetch_one(&pg.super_pool)
    .await
    .expect("the programme project");
    sqlx::query(CAPTURE_LEAD)
        .bind(bound)
        .execute(&pg.super_pool)
        .await
        .expect("the lead");
    assert!(withdrawn(&after.shown).await > 0);
    let beside = built_view(&pool, seeded.tenant).await;
    assert!(beside.shown.projects.contains(&bound));
    assert!(!beside.shown.described_projects.contains(&bound));
    assert_eq!(
        withdrawn(&beside.shown).await,
        0,
        "the view beside leads is steady"
    );
}

/// @verify=DVIEW.15 — publishing a published row keeps its instant, so it is no withdrawal; a
/// publish after an unpublish has a new one.
#[tokio::test(flavor = "multi_thread")]
async fn publishing_a_published_row_keeps_its_instant() {
    use conveyor_store::document::set_publishable_tx;

    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "public", "alice", "Alice").await;
    let (id, first): (Uuid, chrono::DateTime<chrono::Utc>) = sqlx::query_as(
        "INSERT INTO document (tenant_id, kind, title, status, body, publishable, published_at)
         VALUES ($1, 'document', 'd', 'active', 'text', true, now() - interval '1 day')
         RETURNING id, published_at",
    )
    .bind(seeded.tenant.as_uuid())
    .fetch_one(&pg.super_pool)
    .await
    .expect("document");
    let set = async |publish: bool| {
        let mut tx = pg.super_pool.begin().await.expect("begin");
        let row = set_publishable_tx(
            &mut tx,
            seeded.tenant,
            id,
            conveyor_domain::Version::INITIAL,
            publish,
            seeded.user_id,
            None,
        )
        .await
        .expect("the change");
        tx.commit().await.expect("commit");
        row.published_at
    };
    assert_eq!(set(true).await, Some(first), "still the first publication");
    assert_eq!(set(false).await, None);
    assert!(set(true).await > Some(first), "a new publication");
}

/// @verify=DVIEW.16 — a slow transaction commits an event whose number is below the newest one.
/// The marker moves, so the change does not wait for the view's age.
#[tokio::test(flavor = "multi_thread")]
async fn an_event_that_commits_late_moves_the_marker() {
    use conveyor_store::public_rows::{PublicRows, check_tx};

    const EVENT: &str = "INSERT INTO event (tenant_id, topic, type, aggregate_type, aggregate_id)
                         VALUES ($1, 'document', 'document.updated', 'document', uuidv7())";
    let pg = support::Pg::fresh().await;
    let tenant = support::seed(&pg, "public", "alice", "Alice").await.tenant;
    let marker = async || {
        let mut conn = pg.super_pool.acquire().await.expect("connection");
        check_tx(&mut conn, tenant, &PublicRows::default())
            .await
            .expect("the check")
            .marker()
    };
    let mut slow = pg.super_pool.begin().await.expect("begin");
    sqlx::query(EVENT)
        .bind(tenant.as_uuid())
        .execute(&mut *slow)
        .await
        .expect("the slow event");
    sqlx::query(EVENT)
        .bind(tenant.as_uuid())
        .execute(&pg.super_pool)
        .await
        .expect("the later event");
    let before = marker().await;
    assert_eq!(marker().await, before, "nothing changed");
    slow.commit().await.expect("commit");
    let after = marker().await;
    assert_eq!(after.0, before.0, "the newest number is the same");
    assert_ne!(after, before, "and the marker still moved");
}

/// @verify=DVIEW.10 — a client that accepts gzip gets the same bytes compressed, and the ETag
/// revalidates after a proxy weakened it.
#[tokio::test(flavor = "multi_thread")]
async fn the_large_files_are_compressed_and_revalidate() {
    use std::io::Read as _;

    let pg = support::Pg::fresh().await;
    support::seed(&pg, "public", "alice", "Alice").await;
    let running =
        support::Running::start_with_config(config_with_public_tenant(&pg, "public")).await;
    let url = format!("{}/design/data/snapshot.js", running.base());
    let read = |name: &'static str, value: String| {
        reqwest::Client::new()
            .get(&url)
            .header("accept-encoding", "br, gzip")
            .header(name, value)
            .send()
    };

    let compressed = read("accept", "*/*".to_owned()).await.expect("the file");
    assert_eq!(compressed.status(), 200);
    assert_eq!(compressed.headers()["content-encoding"], "gzip");
    assert_eq!(compressed.headers()["vary"], "accept-encoding");
    // A proxy that adds a `max-age` to a script does not undo `no-cache`.
    assert_eq!(compressed.headers()["cache-control"], "private, no-cache");
    let etag = compressed.headers()["etag"]
        .to_str()
        .expect("the ETag")
        .to_owned();
    let bytes = compressed.bytes().await.expect("the bytes");
    let mut text = String::new();
    flate2::read::GzDecoder::new(bytes.as_ref())
        .read_to_string(&mut text)
        .expect("gzip");
    let plain = get(&running, "/design/data/snapshot.js").await;
    assert!(plain.headers().get("content-encoding").is_none());
    assert_ne!(plain.headers()["etag"], etag.as_str(), "one ETag each");
    assert_eq!(plain.text().await.expect("the plain file"), text);

    let again = read("if-none-match", format!("W/{etag}"))
        .await
        .expect("revalidate");
    assert_eq!(again.status(), 304);
    assert_eq!(again.headers()["etag"], etag.as_str());
}
