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
    assert_eq!(
        header("cache-control").as_deref(),
        Some("public, max-age=0, must-revalidate"),
        "no row of the record is withdrawn from the public view"
    );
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
    assert_eq!(response.headers()["cache-control"], "private, no-cache");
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
    // The server already holds a view without it: the first reader waits for an early build.
    let path = format!("/design/docs/output-{png_id}.html");
    assert_eq!(get(&running, &path).await.status(), 503);
    let html = until_shown(&running, &path).await;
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

/// @verify=DVIEW.5 — the page closes and the built files stop naming the document on the next
/// request.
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

    // The rebuilt files are complete, without the document.
    assert_eq!(get(&running, &page).await.status(), 404);
    for file in files {
        let response = get(&running, file).await;
        assert_eq!(response.status(), 200, "{file}");
        assert!(!response.text().await.expect("the file").contains(&id));
    }
}

/// @verify=DFRESH.6 @verify=DVIEW.8 — a fresh view of 2,700 published documents has nothing
/// withdrawn, whatever kind of row it shows, and each way a row stops being public is counted.
#[tokio::test(flavor = "multi_thread")]
async fn the_check_names_every_way_a_shown_row_is_withdrawn() {
    use conveyor_store::public_rows::{PublicRows, withdrawn_tx};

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
    // A board of a project that is not shown, for a card that moves there.
    sqlx::query(
        "WITH elsewhere AS (
             INSERT INTO board (tenant_id, project_id, name) VALUES ($1, $2, 'elsewhere')
             RETURNING id)
         INSERT INTO list (tenant_id, board_id, name, position, kind)
         SELECT $1, id, 'elsewhere', 0, 'active' FROM elsewhere",
    )
    .bind(owner)
    .bind(test_row)
    .execute(&pg.super_pool)
    .await
    .expect("the other board");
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
    let capability = async |status: &str| -> Uuid {
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO capability (tenant_id, code, label, status)
             VALUES ($1, 'made-up-' || $2::text, 'made up', $2::text) RETURNING id",
        )
        .bind(owner)
        .bind(status)
        .fetch_one(&pg.super_pool)
        .await
        .expect("capability");
        id
    };
    let listed = capability("active").await;
    let retired = capability("retired").await;
    let draft = capability("draft").await;

    // The size of a large tenant: every kind of project, and an own publication instant per row.
    for (rows, insert) in [
        (
            2_696,
            "INSERT INTO document (tenant_id, project_id, kind, title, status, body, publishable,
                                   published_at)
             SELECT $1::uuid, ($2::uuid[])[1 + n % 4], 'document', 'd', 'active', 'text', true,
                    now() - n * interval '61.000007 seconds'
               FROM generate_series(1, 2696) AS n",
        ),
        (
            300,
            "INSERT INTO document (tenant_id, project_id, parent_document_id, kind, title, status,
                                   object_key)
             SELECT $1::uuid, project_id, id, 'attachment', 'a', 'active', 'attachments/a'
               FROM document
              WHERE tenant_id = $1 AND project_id = ($2::uuid[])[1]
                AND parent_document_id IS NULL
              ORDER BY published_at LIMIT 300",
        ),
        (
            1_000,
            "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, position)
             SELECT $1::uuid, c.board_id, c.list_id, c.card_type_id, 'c', 1 + n
               FROM card c JOIN board b ON b.id = c.board_id
              CROSS JOIN generate_series(1, 500) AS n
              WHERE c.tenant_id = $1 AND b.project_id = ANY($2::uuid[]) AND c.position = 0",
        ),
    ] {
        let added = sqlx::query(insert)
            .bind(owner)
            .bind(vec![Some(bound), Some(alone), Some(test_row), None])
            .execute(&pg.super_pool)
            .await
            .expect(insert);
        assert_eq!(added.rows_affected(), rows, "{insert}");
    }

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
    let rows: PublicRows = view.shown.clone();
    assert_eq!(rows.documents.len(), 2_700);
    assert_eq!(rows.attachments.len(), 301);
    assert!(rows.attachments.contains(&attachment));
    assert_eq!(rows.projects.len(), 2, "{:?}", rows.projects);
    assert_eq!(rows.programme_projects.len(), 2);
    assert_eq!(rows.cards.len(), 1_004);
    assert!(cards.iter().all(|id| rows.cards.contains(id)));
    assert!(
        [listed, retired]
            .iter()
            .all(|id| rows.capabilities.contains(id))
    );
    assert!(!rows.capabilities.contains(&draft));
    // As the server reads it: the same role, and the time limit of one check.
    let limit = std::time::Duration::from_secs(8);
    let mut tx = conveyor_store::begin_scoped_read_only_for(&pool, tenant, limit)
        .await
        .expect("begin");
    let fresh = withdrawn_tx(&mut tx, tenant, &rows).await;
    assert_eq!(fresh.expect("within the limit"), 0, "a fresh view");
    tx.rollback().await.expect("rollback");

    // Each change runs in a transaction that is rolled back, so every case starts from the view.
    let withdrawn = async |change: &'static str, id: Uuid| -> i64 {
        let mut tx = pg.super_pool.begin().await.expect("begin");
        let changed = sqlx::query(change)
            .bind(id)
            .execute(&mut *tx)
            .await
            .expect(change);
        assert_eq!(changed.rows_affected(), 1, "{change}");
        let withdrawn = withdrawn_tx(&mut tx, tenant, &rows)
            .await
            .expect("the check");
        tx.rollback().await.expect("rollback");
        withdrawn
    };
    for (edit, id) in [
        ("UPDATE document SET title = 'renamed' WHERE id = $1", shown),
        ("UPDATE card SET name = 'renamed' WHERE id = $1", cards[0]),
        (
            "UPDATE capability SET status = 'retired' WHERE id = $1",
            listed,
        ),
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
        (
            "UPDATE card SET (board_id, list_id) =
                    (SELECT board_id, id FROM list WHERE name = 'elsewhere') WHERE id = $1",
            cards[0],
        ),
        (
            "UPDATE capability SET status = 'draft' WHERE id = $1",
            listed,
        ),
    ] {
        assert!(withdrawn(change, id).await > 0, "{change}");
    }

    // A page whose body is withdrawn after the check is no page.
    let page = async || {
        conveyor_pack::live::site_view_page(&pool, &view, shown)
            .await
            .expect("the page read")
    };
    assert!(page().await.is_some());
    sqlx::query("UPDATE document SET published_at = NULL WHERE id = $1")
        .bind(shown)
        .execute(&pg.super_pool)
        .await
        .expect("withdraw");
    assert!(page().await.is_none());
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
    use conveyor_store::public_rows::marker_tx;

    const EVENT: &str = "INSERT INTO event (tenant_id, topic, type, aggregate_type, aggregate_id)
                         VALUES ($1, 'document', 'document.updated', 'document', uuidv7())";
    let pg = support::Pg::fresh().await;
    let tenant = support::seed(&pg, "public", "alice", "Alice").await.tenant;
    let marker = async || {
        let mut conn = pg.super_pool.acquire().await.expect("connection");
        marker_tx(&mut conn, tenant).await.expect("the marker")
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

/// @verify=DVIEW.10 — a built file is not compressed, may be kept by the browser alone, and its ETag
/// revalidates after a proxy weakened it.
#[tokio::test(flavor = "multi_thread")]
async fn the_large_files_revalidate() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "public", "alice", "Alice").await;
    let running =
        support::Running::start_with_config(config_with_public_tenant(&pg, "public")).await;
    let first = get(&running, SNAPSHOT).await;
    assert_eq!(first.status(), 200);
    assert_eq!(first.headers()["cache-control"], "private, no-cache");
    let etag = first.headers()["etag"]
        .to_str()
        .expect("the ETag")
        .to_owned();
    let again = get_known(&running, &format!("W/{etag}")).await;
    assert_eq!(again.status(), 304);
    assert_eq!(again.headers()["etag"], etag.as_str());
}

/// Read the snapshot as a browser that kept the copy with `etag`.
async fn get_known(running: &support::Running, etag: &str) -> reqwest::Response {
    reqwest::Client::new()
        .get(format!("{}{SNAPSHOT}", running.base()))
        .header("if-none-match", etag)
        .send()
        .await
        .expect("the request")
}

/// @verify=DFRESH.14 — after a withdrawal the ETag of the old view and a HEAD request are refused
/// like any other request. After the rebuild the old ETag gets the new file.
#[tokio::test(flavor = "multi_thread")]
async fn an_old_etag_and_a_head_request_follow_a_withdrawal() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "public", "alice", "Alice").await;
    let running =
        support::Running::start_with_config(config_with_public_tenant(&pg, "public")).await;
    let id = compose(
        &pg,
        seeded.tenant,
        &running,
        "dev:alice",
        "Made up",
        "# Made up",
        true,
    )
    .await;
    let first = get(&running, SNAPSHOT).await;
    assert_eq!(first.status(), 200);
    let etag = first.headers()["etag"]
        .to_str()
        .expect("the ETag")
        .to_owned();
    // The first refused request drops a server's view, so the HEAD request has a server of its own.
    let second =
        support::Running::start_with_config(config_with_public_tenant(&pg, "public")).await;
    assert_eq!(get(&second, SNAPSHOT).await.status(), 200);

    sqlx::query("ALTER TABLE procedure RENAME TO procedure_hidden")
        .execute(&pg.super_pool)
        .await
        .expect("every build fails from here");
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
    assert_eq!(get_known(&running, &etag).await.status(), 503);
    let head = reqwest::Client::new()
        .head(format!("{}{SNAPSHOT}", second.base()))
        .send()
        .await
        .expect("the request");
    assert_eq!(head.status(), 503);
    assert_eq!(head.headers()["cache-control"], "no-store");
    assert!(head.headers().get("etag").is_none());

    sqlx::query("ALTER TABLE procedure_hidden RENAME TO procedure")
        .execute(&pg.super_pool)
        .await
        .expect("builds succeed again");
    for _ in 0..60 {
        let next = get_known(&running, &etag).await;
        if next.status() != 503 {
            assert_eq!(next.status(), 200);
            assert_ne!(next.headers()["etag"], etag.as_str());
            return;
        }
        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    }
    panic!("no view after the rebuild");
}

/// @verify=DFRESH.18 — the database ends a read that takes too long. The read-only transaction is
/// scoped to its tenant, and the pool stays usable.
#[tokio::test(flavor = "multi_thread")]
async fn the_database_ends_a_read_that_hangs() {
    let pg = support::Pg::fresh().await;
    let tenant = support::seed(&pg, "public", "alice", "Alice").await.tenant;
    let limit = std::time::Duration::from_millis(500);
    let mut tx = conveyor_store::begin_scoped_read_only_for(&pg.super_pool, tenant, limit)
        .await
        .expect("begin");
    let (scope, read_only): (String, String) = sqlx::query_as(
        "SELECT current_setting('app.current_tenant'), current_setting('transaction_read_only')",
    )
    .fetch_one(&mut *tx)
    .await
    .expect("the scope");
    assert_eq!((scope, read_only), (tenant.to_string(), "on".to_owned()));
    let asked = std::time::Instant::now();
    sqlx::query("SELECT pg_sleep(30)")
        .execute(&mut *tx)
        .await
        .expect_err("the database ends it");
    assert!(asked.elapsed() < std::time::Duration::from_secs(10));
    drop(tx);
    let one: i32 = sqlx::query_scalar("SELECT 1")
        .fetch_one(&pg.super_pool)
        .await
        .expect("another connection");
    assert_eq!(one, 1);
}

/// @verify=DFRESH.17 — while there is no view, an output page answers with a page that asks again by
/// itself. The page needs no script, and nothing may keep it.
#[tokio::test(flavor = "multi_thread")]
async fn a_page_without_a_view_asks_the_reader_to_wait() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "public", "alice", "Alice").await;
    let running =
        support::Running::start_with_config(config_with_public_tenant(&pg, "public")).await;
    let id = compose(
        &pg,
        seeded.tenant,
        &running,
        "dev:alice",
        "Made up",
        "# Made up",
        true,
    )
    .await;
    let lock = hold_builds(&pg).await;
    let page = format!("/design/docs/output-{id}.html");
    let response = get(&running, &page).await;
    assert_eq!(response.status(), 503);
    assert_eq!(response.headers()["retry-after"], "60");
    assert_eq!(response.headers()["cache-control"], "no-store");
    assert_eq!(
        response.headers()["content-type"],
        "text/html; charset=utf-8"
    );
    assert!(response.headers().get("etag").is_none());
    let text = response.text().await.expect("the page");
    assert!(text.contains("This page is being refreshed, try again in a minute"));
    assert!(text.contains(r#"<meta http-equiv="refresh" content="60">"#));
    assert!(!text.contains("<script"));
    lock.rollback().await.expect("release");
}

/// One read of a built file by a visitor who leaves after `patience`.
async fn visit(
    running: &support::Running,
    path: &str,
    patience: std::time::Duration,
) -> Result<reqwest::Response, reqwest::Error> {
    reqwest::Client::new()
        .get(format!("{}{path}", running.base()))
        .timeout(patience)
        .send()
        .await
}

/// Hold a table every build reads and the publication check does not. A build waits until the
/// returned transaction ends.
async fn hold_builds(pg: &support::Pg) -> sqlx::Transaction<'static, sqlx::Postgres> {
    let mut lock = pg.super_pool.begin().await.expect("begin");
    sqlx::query("LOCK TABLE procedure IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *lock)
        .await
        .expect("the lock");
    lock
}

/// How many builds wait for [`hold_builds`] in this test's own database.
async fn waiting_builds(pg: &support::Pg) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM pg_locks
          WHERE NOT granted AND relation = 'procedure'::regclass
            AND database = (SELECT oid FROM pg_database WHERE datname = current_database())",
    )
    .fetch_one(&pg.super_pool)
    .await
    .expect("the waiting builds")
}

async fn until_a_build_waits(pg: &support::Pg) {
    for _ in 0..100 {
        if waiting_builds(pg).await > 0 {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    panic!("no build started");
}

const SNAPSHOT: &str = "/design/data/snapshot.js";

/// Long enough for a small test database to build a view, and longer than the 5 s for which a
/// view was held when requests built it.
const A_BUILD: std::time::Duration = std::time::Duration::from_secs(8);

/// Far shorter than any build that waits for [`hold_builds`].
const AT_ONCE: std::time::Duration = std::time::Duration::from_secs(3);

/// Read `path` until the server shows it, for less than the normal pause between two builds.
async fn until_shown(running: &support::Running, path: &str) -> String {
    for _ in 0..160 {
        let response = get(running, path).await;
        if response.status() == 200 {
            return response.text().await.expect("the page");
        }
        assert_eq!(response.status(), 503, "a new page is waited for, {path}");
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    }
    panic!("{path} did not appear");
}

/// @verify=DFRESH.19 — an output is published after the view was built. Its readers get the page
/// that asks them to wait, all of them cost one build, and the page is there when that build ends.
/// Unpublished and published again, it is a new page once more.
#[tokio::test(flavor = "multi_thread")]
async fn a_new_page_appears_with_an_early_build() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "public", "alice", "Alice").await;
    let running =
        support::Running::start_with_config(config_with_public_tenant(&pg, "public")).await;
    assert_eq!(get(&running, SNAPSHOT).await.status(), 200);
    let id = compose(
        &pg,
        seeded.tenant,
        &running,
        "dev:alice",
        "Made up",
        "# Made up",
        true,
    )
    .await;
    let page = format!("/design/docs/output-{id}.html");

    let lock = hold_builds(&pg).await;
    for _ in 0..20 {
        let response = get(&running, &page).await;
        assert_eq!(response.status(), 503);
        assert_eq!(response.headers()["retry-after"], "60");
        assert_eq!(response.headers()["cache-control"], "no-store");
        let text = response.text().await.expect("the page");
        assert!(text.contains("This page is being refreshed"));
    }
    until_a_build_waits(&pg).await;
    assert_eq!(waiting_builds(&pg).await, 1, "one build for all of them");
    lock.rollback().await.expect("release");
    assert!(until_shown(&running, &page).await.contains("Made up"));

    for (change, status) in [
        ("UPDATE document SET published_at = NULL WHERE id = $1", 404),
        (
            "UPDATE document SET published_at = now() WHERE id = $1",
            503,
        ),
    ] {
        sqlx::query(change)
            .bind(id.parse::<Uuid>().expect("the id"))
            .execute(&pg.super_pool)
            .await
            .expect(change);
        assert_eq!(get(&running, &page).await.status(), status, "{change}");
        // The view without the page, before it is published again.
        assert_eq!(get(&running, SNAPSHOT).await.status(), 200);
    }
    until_shown(&running, &page).await;
}

/// @verify=DFRESH.26 — a page that leaves the published view and returns with the same
/// publication time asks for an early build again and is shown, not answered 404 until the next
/// normal build.
#[tokio::test(flavor = "multi_thread")]
async fn a_page_that_leaves_and_returns_appears_with_an_early_build() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "public", "alice", "Alice").await;
    let owner = seeded.tenant.as_uuid();
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name) VALUES ($1, 'made up') RETURNING id",
    )
    .bind(owner)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the programme");
    sqlx::query(
        "INSERT INTO project (tenant_id, key, name, status, programme_id)
         VALUES ($1, 'P', 'made up', 'active', $2)",
    )
    .bind(owner)
    .bind(programme)
    .execute(&pg.super_pool)
    .await
    .expect("the project");
    let running =
        support::Running::start_with_config(config_with_public_tenant(&pg, "public")).await;
    assert_eq!(get(&running, SNAPSHOT).await.status(), 200);
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, project_id, kind, title, status, body, publishable,
                               published_at)
         SELECT $1, id, 'document', 'Made up', 'active', 'Made up', true, now()
           FROM project WHERE tenant_id = $1 AND key = 'P' RETURNING id",
    )
    .bind(owner)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the document");
    let page = format!("/design/docs/output-{id}.html");
    assert!(until_shown(&running, &page).await.contains("Made up"));

    // The page leaves the published view: its project leaves the programme while the document's
    // own publication time stays. The view is rebuilt without the page.
    sqlx::query("UPDATE project SET programme_id = NULL WHERE tenant_id = $1 AND key = 'P'")
        .bind(owner)
        .execute(&pg.super_pool)
        .await
        .expect("leave the programme");
    assert_eq!(get(&running, &page).await.status(), 404);
    assert_eq!(get(&running, SNAPSHOT).await.status(), 200);

    // Back in the programme, with the same publication time: the reader gets the waiting page and
    // the early build shows the page.
    sqlx::query("UPDATE project SET programme_id = $2 WHERE tenant_id = $1 AND key = 'P'")
        .bind(owner)
        .bind(programme)
        .execute(&pg.super_pool)
        .await
        .expect("return to the programme");
    let response = get(&running, &page).await;
    assert_eq!(response.status(), 503, "a returning page asks for a build");
    assert_eq!(response.headers()["retry-after"], "60");
    assert_eq!(response.headers()["cache-control"], "no-store");
    assert!(until_shown(&running, &page).await.contains("Made up"));
}

/// @verify=DFRESH.20 — the index reads the first 1,000 projects, so an output of the last of 1,001
/// is public and in no view. Its reader waits for one build; after that the page is a 404 and asks
/// for no other.
#[tokio::test(flavor = "multi_thread")]
async fn a_public_row_that_no_build_contains_ends_as_not_found() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "public", "alice", "Alice").await;
    let owner = seeded.tenant.as_uuid();
    sqlx::query(
        "WITH bound AS (
             INSERT INTO programme (tenant_id, name) VALUES ($1, 'made up') RETURNING id)
         INSERT INTO project (tenant_id, key, name, status, programme_id)
         SELECT $1, CASE n WHEN 1001 THEN 'ZLAST' ELSE 'P' || n END, 'made up', 'active', bound.id
           FROM bound CROSS JOIN generate_series(1, 1001) AS n",
    )
    .bind(owner)
    .execute(&pg.super_pool)
    .await
    .expect("the projects");
    let running =
        support::Running::start_with_config(config_with_public_tenant(&pg, "public")).await;
    assert_eq!(get(&running, SNAPSHOT).await.status(), 200);
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, project_id, kind, title, status, body, publishable,
                               published_at)
         SELECT $1, id, 'document', 'd', 'active', 'text', true, now()
           FROM project WHERE tenant_id = $1 AND key = 'ZLAST' RETURNING id",
    )
    .bind(owner)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the document");
    let page = format!("/design/docs/output-{id}.html");
    let mut answers = Vec::new();
    for _ in 0..120 {
        let status = get(&running, &page).await.status().as_u16();
        answers.push(status);
        if status != 503 {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    }
    assert!(answers.len() > 1, "the first reader is asked to wait");
    assert_eq!(answers.last(), Some(&404), "{answers:?}");

    // A build that starts from here would wait and be seen.
    let lock = hold_builds(&pg).await;
    for _ in 0..5 {
        let response = get(&running, &page).await;
        assert_eq!(response.status(), 404);
        assert_eq!(response.headers()["cache-control"], "no-store");
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    }
    assert_eq!(waiting_builds(&pg).await, 0, "no build for it any more");
    lock.rollback().await.expect("release");
}

/// @verify=DFRESH.23 — one view is read under the limit it is meant to have, set in the database.
#[tokio::test(flavor = "multi_thread")]
async fn a_view_is_read_under_its_limit() {
    let pg = support::Pg::fresh().await;
    let tenant = support::seed(&pg, "public", "alice", "Alice").await.tenant;
    // A table every build reads answers with the limit of the transaction that reads it.
    sqlx::raw_sql(
        "ALTER TABLE procedure RENAME TO procedure_hidden;
         CREATE FUNCTION report_limit() RETURNS SETOF procedure_hidden LANGUAGE plpgsql AS $$
         BEGIN
             RAISE EXCEPTION 'limit in seconds: %;',
                 extract(epoch FROM current_setting('transaction_timeout')::interval)::int;
         END $$;
         CREATE VIEW procedure AS SELECT * FROM report_limit();
         GRANT SELECT ON procedure TO conveyor_runtime;",
    )
    .execute(&pg.super_pool)
    .await
    .expect("the reporting table");
    let pool = conveyor_store::connect(&pg.runtime_url)
        .await
        .expect("the runtime pool");
    let refused = conveyor_pack::live::site_view(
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
    .expect_err("the report")
    .to_string();
    let limit = conveyor_pack::live::READ_LIMIT.as_secs();
    assert!(
        refused.contains(&format!("limit in seconds: {limit};")),
        "{refused}"
    );
}

/// @verify=DFRESH.1 — the next build runs and waits for locked data; a visitor still gets the last
/// view.
#[tokio::test(flavor = "multi_thread")]
async fn a_visitor_gets_the_last_view_while_a_build_hangs() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "public", "alice", "Alice").await;
    let running =
        support::Running::start_with_config(config_with_public_tenant(&pg, "public")).await;
    let first = get(&running, SNAPSHOT).await;
    assert_eq!(first.status(), 200);
    let first = first.text().await.expect("the first view");
    let id = compose(
        &pg,
        seeded.tenant,
        &running,
        "dev:alice",
        "Made up",
        "# Made up",
        true,
    )
    .await;

    // The reader of a new page makes the next build start without its pause.
    let lock = hold_builds(&pg).await;
    let new_page = get(&running, &format!("/design/docs/output-{id}.html")).await;
    assert_eq!(new_page.status(), 503);
    until_a_build_waits(&pg).await;
    let again = visit(&running, SNAPSHOT, AT_ONCE)
        .await
        .expect("an answer that does not wait for the build");
    assert_eq!(again.status(), 200);
    assert_eq!(again.text().await.expect("the last view"), first);
    assert_eq!(waiting_builds(&pg).await, 1, "the build still waits");
    lock.rollback().await.expect("release");
}

/// @verify=DFRESH.2 — the only visitor leaves while the build waits. The build ends without
/// another request, and the next visitor gets its view.
#[tokio::test(flavor = "multi_thread")]
async fn a_visitor_who_leaves_does_not_stop_the_build() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "public", "alice", "Alice").await;
    let running =
        support::Running::start_with_config(config_with_public_tenant(&pg, "public")).await;

    let lock = hold_builds(&pg).await;
    let left = visit(&running, SNAPSHOT, AT_ONCE).await;
    assert!(left.expect_err("no view yet").is_timeout());
    assert_eq!(waiting_builds(&pg).await, 1, "the build is under way");
    lock.rollback().await.expect("release");
    tokio::time::sleep(A_BUILD).await;

    // A build that starts now would hang, so an answer can only be the abandoned one.
    let lock = hold_builds(&pg).await;
    let next = visit(&running, SNAPSHOT, AT_ONCE)
        .await
        .expect("the view of the build the visitor left");
    assert_eq!(next.status(), 200);
    lock.rollback().await.expect("release");
}

/// @verify=DFRESH.3 — visitors come and go while one build takes longer than the 5 s for which a
/// view was held; the database sees one build.
#[tokio::test(flavor = "multi_thread")]
async fn many_visitors_cause_one_build_at_a_time() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "public", "alice", "Alice").await;
    let running =
        support::Running::start_with_config(config_with_public_tenant(&pg, "public")).await;

    let lock = hold_builds(&pg).await;
    for round in 0..4 {
        let mut visitors = tokio::task::JoinSet::new();
        for _ in 0..10 {
            let request = reqwest::Client::new()
                .get(format!("{}{SNAPSHOT}", running.base()))
                .timeout(AT_ONCE);
            visitors.spawn(request.send());
        }
        while let Some(left) = visitors.join_next().await {
            let left = left.expect("the visitor");
            assert!(left.expect_err("no view yet").is_timeout());
        }
        assert_eq!(waiting_builds(&pg).await, 1, "round {round}");
    }
    lock.rollback().await.expect("release");
    assert_eq!(get(&running, SNAPSHOT).await.status(), 200);
}

/// @verify=DFRESH.4 — a document is unpublished and no build succeeds any more. From the next
/// request its page and every built file refuse, on two servers that each hold their own view.
#[tokio::test(flavor = "multi_thread")]
async fn an_unpublished_document_leaves_while_every_build_fails() {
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
    let second =
        support::Running::start_with_config(config_with_public_tenant(&pg, "public")).await;
    let page = format!("/design/docs/output-{id}.html");
    for server in [&running, &second] {
        for file in [page.as_str(), SNAPSHOT, "/design/docs/outputs.js"] {
            let body = get(server, file).await.text().await.expect("the file");
            assert!(body.contains("Soon withdrawn"), "{file} shows the document");
        }
    }

    sqlx::query("ALTER TABLE procedure RENAME TO procedure_hidden")
        .execute(&pg.super_pool)
        .await
        .expect("every build fails from here");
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

    for server in [&second, &running] {
        for file in [
            SNAPSHOT,
            "/design/docs/outputs.js",
            "/design/data/programme.json",
            "/design/data/programme.csv",
        ] {
            let response = get(server, file).await;
            assert_eq!(response.status(), 503, "{file}");
            assert_eq!(response.headers()["cache-control"], "no-store");
            assert!(response.headers().get("retry-after").is_some());
            let text = response.text().await.expect("the refusal");
            assert!(!text.contains(&id) && !text.contains("Soon withdrawn"));
        }
        let closed = get(server, &page).await;
        assert!([404, 503].contains(&closed.status().as_u16()), "{closed:?}");
        let text = closed.text().await.expect("the refusal");
        assert!(!text.contains("Soon withdrawn"));
    }
}

/// @verify=DFRESH.8 — the server starts the refresh before it listens. Without any visitor the
/// first build ends, and the first visitor gets its view.
#[tokio::test(flavor = "multi_thread")]
async fn the_view_is_built_without_a_visitor() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "public", "alice", "Alice").await;
    let running =
        support::Running::start_with_config(config_with_public_tenant(&pg, "public")).await;
    let lock = hold_builds(&pg).await;
    running.state.design.start(&running.state);
    until_a_build_waits(&pg).await;
    lock.rollback().await.expect("release");
    tokio::time::sleep(A_BUILD).await;

    let lock = hold_builds(&pg).await;
    let first = visit(&running, SNAPSHOT, AT_ONCE)
        .await
        .expect("the first visitor does not wait");
    assert_eq!(first.status(), 200);
    lock.rollback().await.expect("release");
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
/// even while the held view still lists the page and no rebuild can end. Withdrawal is
/// `documents.update` with `publishable: false`, which clears `published_at`.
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

    // Warm the live view: the page is rendered and the held view lists it.
    let page = get(&running, &format!("/design/docs/output-{id}.html")).await;
    assert_eq!(page.status(), 200, "a published output has a live page");
    let warm = get(&running, "/design/data/programme.json").await;
    assert_eq!(warm.status(), 200, "the held live view answers");

    // Withdraw through the admin update path while the view is still held.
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

    // The next page request reads the live row and answers 404 no-store without a rebuild: none
    // can end while the lock is held.
    let lock = hold_builds(&pg).await;
    let miss = get(&running, &format!("/design/docs/output-{id}.html")).await;
    assert_eq!(miss.status(), 404, "a withdrawn output is not public");
    assert_eq!(
        miss.headers()
            .get("cache-control")
            .and_then(|value| value.to_str().ok()),
        Some("no-store")
    );
    lock.rollback().await.expect("release");
    let rebuilt = get(&running, "/design/data/programme.json").await;
    assert_eq!(
        rebuilt.status(),
        200,
        "the other live paths answer with a view built after the withdrawal"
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
