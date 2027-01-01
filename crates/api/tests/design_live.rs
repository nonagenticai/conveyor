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

/// conveyor#4715 follow-up: an output page id that is not a public output answers 404 before the
/// live view is built. With a table the snapshot read needs renamed, the page is still 404 while
/// the snapshot route (which does build the view) is 503.
#[tokio::test(flavor = "multi_thread")]
async fn an_unknown_output_id_is_404_before_the_live_view_is_built() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "public", "alice", "Alice").await;
    let running =
        support::Running::start_with_config(config_with_public_tenant(&pg, "public")).await;

    // Break a table `snapshot_tx` reads: building the live view now fails.
    sqlx::query("ALTER TABLE procedure RENAME TO procedure_hidden")
        .execute(&pg.super_pool)
        .await
        .expect("hide a table the snapshot read needs");

    let miss = get(
        &running,
        "/design/docs/output-00000000-0000-0000-0000-000000000000.html",
    )
    .await;
    assert_eq!(
        miss.status(),
        404,
        "an unknown output id is a 404 before the view is built"
    );
    assert_eq!(
        miss.headers()
            .get("cache-control")
            .and_then(|value| value.to_str().ok()),
        Some("no-store")
    );

    let snapshot = get(&running, "/design/data/snapshot.js").await;
    assert_eq!(
        snapshot.status(),
        503,
        "the snapshot route still builds the view and fails while the table is hidden"
    );
}

/// conveyor#4715 follow-up: a withdrawn output answers 404 no-store on the next page request
/// even while the cached live view still holds the page (warm cache, no rebuild). Withdrawal is
/// `documents.update` with `publishable: false`, which clears `published_at`; the old route would
/// have served the cached page until the 5 s TTL expired.
#[tokio::test(flavor = "multi_thread")]
async fn a_withdrawn_output_is_404_before_any_rebuild() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "public", "alice", "Alice").await;
    let running =
        support::Running::start_with_config(config_with_public_tenant(&pg, "public")).await;

    let id = compose(
        &pg,
        seeded.tenant,
        &running,
        "dev:alice",
        "Withdrawn note",
        "# Withdrawn note\n\nPublished, then withdrawn.",
        true,
    )
    .await;

    // Warm the live view: the page is rendered and the cached view holds it.
    let page = get(&running, &format!("/design/docs/output-{id}.html")).await;
    assert_eq!(page.status(), 200, "a published output has a live page");
    let warm = get(&running, "/design/data/programme.json").await;
    assert_eq!(warm.status(), 200, "the cached live view answers");

    // Withdraw through the admin update path while the 5 s cache is still fresh.
    let (status, withdrawn) = running
        .invoke(
            "documents.update",
            "dev:alice",
            json!({"id": id, "publishable": false}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{withdrawn}");
    assert_eq!(
        withdrawn["output"]["publishable"], false,
        "the withdrawal cleared the publication bit: {withdrawn}"
    );

    // The next page request reads the live row and answers 404 no-store without rebuilding:
    // the warm cached view is still there for the other live paths.
    let miss = get(&running, &format!("/design/docs/output-{id}.html")).await;
    assert_eq!(miss.status(), 404, "a withdrawn output is not public");
    assert_eq!(
        miss.headers()
            .get("cache-control")
            .and_then(|value| value.to_str().ok()),
        Some("no-store")
    );
    let cached = get(&running, "/design/data/programme.json").await;
    assert_eq!(
        cached.status(),
        200,
        "the warm cached view was neither dropped nor rebuilt by the 404"
    );
}

/// @verify=DPATH.2 — one way of reading paths for both routes: a published page answers with the same
/// bytes and ETag, and an unpublished page or attachment is a 404.
#[tokio::test(flavor = "multi_thread")]
async fn the_live_route_reads_a_path_one_way() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "public", "alice", "Alice").await;
    let running =
        support::Running::start_with_config(config_with_public_tenant(&pg, "public")).await;
    let shown = compose(
        &pg,
        seeded.tenant,
        &running,
        "dev:alice",
        "Made up",
        "# Made up",
        true,
    )
    .await;
    let draft = compose(
        &pg,
        seeded.tenant,
        &running,
        "dev:alice",
        "Made up draft",
        "# Made up draft",
        false,
    )
    .await;
    let ways = |name: &str| {
        [
            format!("/design/docs/{name}"),
            format!("//design/docs/{name}"),
            format!("/design//docs/{name}"),
            format!("/design/docs//{name}"),
            format!("/design/docs/{name}/"),
            format!("//design/docs//{name}//"),
        ]
    };
    let mut etags = std::collections::BTreeSet::new();
    for path in ways(&format!("output-{shown}.html")) {
        let page = get(&running, &path).await;
        assert_eq!(page.status(), 200, "{path}");
        etags.insert(
            page.headers()["etag"]
                .to_str()
                .expect("the ETag")
                .to_owned(),
        );
        assert!(page.text().await.expect("the page").contains("Made up"));
    }
    assert_eq!(etags.len(), 1, "one page has one ETag");
    for path in ways("outputs.js") {
        assert_eq!(get(&running, &path).await.status(), 200, "{path}");
    }
    for name in [
        format!("output-{draft}.html"),
        format!("attachment-{draft}"),
    ] {
        for path in ways(&name) {
            for method in [reqwest::Method::GET, reqwest::Method::HEAD] {
                let response = reqwest::Client::new()
                    .request(method.clone(), format!("{}{path}", running.base()))
                    .send()
                    .await
                    .expect("the request");
                assert_eq!(response.status(), 404, "{method} {path}");
                assert_eq!(response.headers()["cache-control"], "no-store", "{path}");
            }
        }
    }
}
