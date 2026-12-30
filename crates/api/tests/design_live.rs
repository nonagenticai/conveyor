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
    assert!(cache.contains("must-revalidate"), "{cache}");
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
    // The live view is held for 5 s in-process; a page published after the previous build is
    // served only once that view expires.
    tokio::time::sleep(std::time::Duration::from_secs(6)).await;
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
    let pool = conveyor_store::connect(&pg.runtime_url)
        .await
        .expect("the runtime pool");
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
        // The view is rebuilt after 5 seconds; a new process has none yet.
        let running =
            support::Running::start_with_config(config_with_public_tenant(&pg, "public")).await;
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

    assert_eq!(served().await, (vec![200, 200, 415], [true, true]));
    // A lead on the programme board: its output and the attachment go, the other stays.
    change(TO_LEAD, work.cards[0]).await;
    assert_eq!(served().await, (vec![404, 200, 404], [false, true]));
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

/// @verify=PUBPROJ.11 — a project that becomes customer work, by each tie the rule follows, is
/// customer work for the next view that is built.
#[tokio::test(flavor = "multi_thread")]
async fn a_project_that_becomes_customer_work_is_withdrawn() {
    use conveyor_store::public_rows::scope_tx;

    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "public", "alice", "Alice").await;
    let work = work(&pg, seeded.tenant).await;
    sqlx::query(
        "INSERT INTO project (tenant_id, key, name, status, project_type_code)
         VALUES ($1, 'CUSTOMER', 'Customer', 'active', 'crm')",
    )
    .bind(work.tenant)
    .execute(&pg.super_pool)
    .await
    .expect("the customer project");
    let withheld = async |change: Option<&'static str>| -> bool {
        let mut tx = pg.super_pool.begin().await.expect("begin");
        if let Some(sql) = change {
            let changed = sqlx::query(sql)
                .bind(work.alone)
                .execute(&mut *tx)
                .await
                .expect(sql);
            assert_eq!(changed.rows_affected(), 1, "{sql}");
        }
        let scope = scope_tx(&mut tx, seeded.tenant).await.expect("the scope");
        tx.rollback().await.expect("rollback");
        assert_eq!(
            scope.is_customer_project(work.alone),
            !scope.describes_card(work.cards[1]),
            "the card follows its project"
        );
        scope.is_customer_project(work.alone)
    };
    assert!(!withheld(None).await, "no tie");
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
        "UPDATE project SET parent_project_id =
                (SELECT id FROM project other
                  WHERE other.tenant_id = project.tenant_id AND other.key = 'CUSTOMER')
          WHERE id = $1",
    ] {
        assert!(withheld(Some(change)).await, "{change}");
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
/// output, a register item and an approval. The first lead on its board takes
/// all of it out of the next view. Names are invented.
#[tokio::test(flavor = "multi_thread")]
async fn a_captured_lead_withdraws_the_view_of_its_project() {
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
    let before = built_view(&pool, seeded.tenant).await;
    for text in ["Call Quillon", "Notes on Quillon", "for Quillon"] {
        assert!(before.snapshot_js.contains(text), "{text}");
    }
    assert!(before.outputs_js.contains("Notes on Quillon"));

    change(CAPTURE_LEAD).await;
    let after = built_view(&pool, seeded.tenant).await;
    assert!(
        after.snapshot_js.contains("Output of Alone"),
        "other work stays"
    );
    for file in [&after.snapshot_js, &after.outputs_js] {
        assert!(!file.contains("Vastergard"), "the withheld text is served");
    }
}
