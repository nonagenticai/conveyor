//! @verify=URLCAP.1 / @verify=URLCAP.2 / @verify=URLCAP.3 — a typed research capture must name
//! a stored capture document: a url-only capture is refused at `blog.dossier_merge`, and a
//! stored document capture survives `capture_summaries` into `blog.publish` validation.

use crate::blog_support;
use crate::support;

use std::collections::BTreeMap;

use base64::Engine as _;
use conveyor_actions::{invoke, invoke_with_build, registry};
use conveyor_blog::model::Dossier;
use serde_json::{Value, json};
use uuid::Uuid;

const CAPTURE_URL: &str = "https://example.test/captured-page";
const CAPTURE_BODY: &str = "# Captured page\n\nA bounded queue sets the pace of the whole line.\nThroughput is set by the slowest station.\nStatic text for the capture index.\n";
const SLUG: &str = "lineage-article";
const PNG_1X1: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";
const ARTICLE_HTML: &str = "<!--build\n\
    published: 2026-12-21\n\
    updated: 2026-12-21\n\
    -->\n\
    <!doctype html><main><section class=\"block\" id=\"evidence\"><p>A \
     bounded queue sets the pace of the whole line.</p></section></main>";

fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

async fn document(
    pg: &support::Pg,
    seeded: &support::Seeded,
    title: &str,
    content_type: &str,
    content_base64: &str,
) -> String {
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "documents.create",
            seeded.user_id,
            json!({
                "title": title,
                "content_type": content_type,
                "content_base64": content_base64,
            }),
        ),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "documents.create refused: {} — {}",
            error.code, error.detail
        )
    });
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    outcome.body["output"]["id"]
        .as_str()
        .expect("document id")
        .to_owned()
}

async fn repository(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let secret = conveyor_store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "github.write",
        b"test-github-write-token",
        "tenant",
    )
    .await
    .expect("the write secret");
    let repo = conveyor_store::repository::create_repository_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::repository::NewRepository {
            provider: "github".to_owned(),
            url: "https://github.com/o/r".to_owned(),
            default_branch: "main".to_owned(),
            installation_ref: None,
            credential_secret_id: Some(secret.id),
        },
    )
    .await
    .expect("the repository row");
    tx.commit().await.expect("commit");
    repo.id
}

async fn seed_capture_document(
    pg: &support::Pg,
    seeded: &support::Seeded,
    url: &str,
    body: &str,
) -> Uuid {
    let id = Uuid::now_v7();
    let hash = conveyor_blog::sha256_hex(body.as_bytes());
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope the capture insert");
    conveyor_store::document::create_document_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::document::NewDocument {
            id,
            project_id: None,
            card_id: None,
            parent_document_id: None,
            kind: "document".to_owned(),
            title: "Captured page".to_owned(),
            status: "active".to_owned(),
            object_key: None,
            content_hash: Some(hash.clone()),
            body: Some(body.to_owned()),
            external_ref: Some(url.to_owned()),
            meta: json!({
                "url": url,
                "fetched_at": "2026-12-17T08:58:40Z",
                "text_sha256": hash,
                "links": []
            }),
            publishable: false,
            category: Some("evidence".to_owned()),
            unit: None,
            created_by: Some(seeded.user_id),
            updated_by: Some(seeded.user_id),
        },
    )
    .await
    .expect("create the capture document");
    tx.commit().await.expect("commit the capture document");
    id
}

async fn dossier_documents(pg: &support::Pg, tenant: Uuid) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM document \
          WHERE tenant_id = $1 AND kind = 'export' AND meta->>'format' = 'blog-dossier'",
    )
    .bind(tenant)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the blog-dossier documents")
}

async fn claim_rows(pg: &support::Pg, tenant: Uuid) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM blog_claim WHERE tenant_id = $1")
        .bind(tenant)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the blog claim rows")
}

/// @verify=URLCAP.1 — a typed research reference whose capture names only a url is refused at
/// `blog.dossier_merge` with the typed invalid-input error naming the required `document_id`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn url_only_capture_refused_at_dossier_merge() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-urlcap-1", "alice", "Alice").await;
    let before_documents = dossier_documents(&pg, seeded.tenant_id).await;
    let before_claims = claim_rows(&pg, seeded.tenant_id).await;

    let refused = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "blog.dossier_merge",
            seeded.user_id,
            json!({
                "research": [{
                    "source_id": "msp-5",
                    "kind": "secondary",
                    "capture": {"url": CAPTURE_URL},
                    "claims": [{
                        "text": "A bounded queue sets the pace of the whole line.",
                        "locator": "ch. 1",
                    }],
                }],
                "meta": {"slug": "url-only", "title": "Url only"},
            }),
        ),
    )
    .await
    .expect_err("a url-only capture is refused at merge");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "action-invalid-input", "{refused:?}");
    let error = refused
        .errors
        .iter()
        .find(|error| error.field.ends_with(".capture"))
        .unwrap_or_else(|| panic!("the refusal names the capture object: {:?}", refused.errors));
    assert!(
        error.detail.contains("document_id"),
        "the refusal names the required document_id: {error:?}"
    );
    assert_eq!(
        dossier_documents(&pg, seeded.tenant_id).await,
        before_documents,
        "a refused merge stores no blog-dossier document"
    );
    assert_eq!(
        claim_rows(&pg, seeded.tenant_id).await,
        before_claims,
        "a refused merge stores no blog_claim evidence row"
    );
}

/// Merge two typed research claims over one stored capture document and run `blog.beat_slices`,
/// returning the merged TOML and the capture summaries it hands to publish.
async fn merged_capture_handoff(
    pg: &support::Pg,
    seeded: &support::Seeded,
) -> (String, Value, Uuid) {
    let capture_id = seed_capture_document(pg, seeded, CAPTURE_URL, CAPTURE_BODY).await;
    let merged = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "blog.dossier_merge",
            seeded.user_id,
            json!({
                "research": [{
                    "source_id": "msp-5",
                    "kind": "secondary",
                    "capture": {
                        "document_id": capture_id.to_string(),
                        "url": CAPTURE_URL,
                    },
                    "claims": [
                        {
                            "text": "A bounded queue sets the pace of the whole line.",
                            "locator": "ch. 1",
                        },
                        {
                            "text": "Throughput is set by the slowest station.",
                            "locator": "ch. 2",
                        },
                    ],
                }],
                "meta": {"slug": SLUG, "title": "Lineage article"},
            }),
        ),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "blog.dossier_merge refused: {} — {}",
            error.code, error.detail
        )
    });
    assert_eq!(merged.status, 201, "{}", merged.body);
    let merged_id = merged.body["output"]["dossier"]["document_id"]
        .as_str()
        .expect("the merged dossier id")
        .to_owned();
    let merged_toml = merged.body["output"]["dossier"]["toml"]
        .as_str()
        .expect("the merged dossier toml")
        .to_owned();
    let dossier = Dossier::parse_toml(&merged_toml).expect("the merged dossier parses");
    let source = dossier.source.first().expect("the merged source");
    assert_eq!(
        source.document_id.as_deref(),
        Some(capture_id.to_string().as_str()),
        "the merged source keeps the stored capture document id"
    );
    assert_eq!(source.url.as_deref(), Some(CAPTURE_URL));

    let claim_ids: Vec<String> = dossier
        .source
        .iter()
        .flat_map(|source| source.claim.iter())
        .filter_map(|claim| claim.stable_id.clone())
        .collect();
    assert_eq!(claim_ids.len(), 2, "{merged_toml}");
    let mut beat_claims = BTreeMap::new();
    for (index, beat) in conveyor_workflow::blog::CORE_BEATS.iter().enumerate() {
        beat_claims.insert(
            (*beat).to_owned(),
            vec![claim_ids[index % claim_ids.len()].clone()],
        );
    }
    let sliced = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "blog.beat_slices",
            seeded.user_id,
            json!({
                "dossier": {"document_id": merged_id},
                "outline_result": {
                    "outline": "Claim, then the transfer boundary.",
                    "beat_claims": beat_claims,
                },
            }),
        ),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "blog.beat_slices refused: {} — {}",
            error.code, error.detail
        )
    });
    assert_eq!(sliced.status, 201, "{}", sliced.body);
    let captures = sliced.body["output"]["captures"].clone();
    (merged_toml, captures, capture_id)
}

/// @verify=URLCAP.2 — a stored document capture is exposed by `capture_summaries` with the
/// url, fetched_at, title and text_sha256 fields publish needs.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn document_capture_handed_off_by_capture_summaries() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-urlcap-2", "alice", "Alice").await;
    let (_toml, captures, capture_id) = merged_capture_handoff(&pg, &seeded).await;

    let captures = captures
        .as_array()
        .unwrap_or_else(|| panic!("captures is an array: {captures}"));
    assert_eq!(captures.len(), 1, "{captures:?}");
    let capture = &captures[0];
    assert_eq!(capture["document_id"], json!(capture_id.to_string()));
    assert_eq!(capture["url"], json!(CAPTURE_URL));
    assert_eq!(capture["fetched_at"], json!("2026-12-17T08:58:40Z"));
    assert_eq!(capture["title"], json!("Captured page"));
    assert_eq!(
        capture["text_sha256"],
        json!(conveyor_blog::sha256_hex(CAPTURE_BODY.as_bytes()))
    );
}

async fn certified(pg: &support::Pg, seeded: &support::Seeded, dossier_toml: &str) -> String {
    let certified = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "blog.review_certify",
            seeded.user_id,
            json!({
                "writer_run": Uuid::now_v7().to_string(),
                "verifier_run": Uuid::now_v7().to_string(),
                "verdict": {
                    "row": "transfer",
                    "verdict": "pass",
                    "quote": "the boundary is named",
                    "reason": "the transfer section states what does not transfer",
                },
                "convergence": {"ok": true, "failing": [], "resolved": 1},
                "dossier_toml": dossier_toml,
            }),
        ),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "blog.review_certify refused: {} — {}",
            error.code, error.detail
        )
    });
    assert_eq!(certified.status, 200, "{}", certified.body);
    dossier_toml.to_owned()
}

/// @verify=URLCAP.3 — the hand-off captures from a stored document capture validate the publish
/// plan (no `capture_missing`) and publish the markdown, sidecar and capture index with matching
/// `text_sha256`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn document_capture_publishes_with_capture_index() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-urlcap-3", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
    let github = blog_support::GitHubStub::start().await;
    let (dossier_toml, captures, _capture_id) = merged_capture_handoff(&pg, &seeded).await;
    let dossier_toml = certified(&pg, &seeded, &dossier_toml).await;

    let html = document(
        &pg,
        &seeded,
        "article",
        "text/html",
        &b64(ARTICLE_HTML.as_bytes()),
    )
    .await;
    let toml = document(
        &pg,
        &seeded,
        "research",
        "text/plain",
        &b64(dossier_toml.as_bytes()),
    )
    .await;
    let png = document(&pg, &seeded, "og", "image/png", PNG_1X1).await;
    let input = json!({
        "repository_id": repository_id,
        "base": "main",
        "slug": SLUG,
        "files": [
            {"repo_path": format!("blog/{SLUG}.html"), "document_id": html},
            {"repo_path": format!("docs/blog/research/{SLUG}.toml"), "document_id": toml},
            {"repo_path": format!("assets/og/blog-{SLUG}.png"), "document_id": png},
            {"repo_path": "docs/blog/BACKLOG.md", "backlog_edit": {
                "anchor": "## Published",
                "row": format!("| {SLUG} |"),
            }},
        ],
        "captures": captures,
    });

    let outcome = invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.publish", seeded.user_id, input),
        Default::default(),
        github.sources(),
    )
    .await
    .unwrap_or_else(|error| panic!("blog.publish refused: {} — {}", error.code, error.detail));
    assert_eq!(outcome.status, 201, "{}", outcome.body);

    let stem = conveyor_actions::blog::publish::capture_stem(CAPTURE_URL);
    let md_path = format!("docs/blog/research/{SLUG}/web/{stem}.md");
    let json_path = format!("docs/blog/research/{SLUG}/web/{stem}.json");
    let index_path = format!("docs/blog/research/{SLUG}/web/index.json");
    let tree_paths = github.created_tree_paths();
    for path in [&md_path, &json_path, &index_path] {
        assert!(tree_paths.contains(path), "{path} in {tree_paths:?}");
    }
    let markdown = github
        .created_file_bytes(&md_path)
        .expect("the capture markdown reaches the tree");
    assert_eq!(markdown, CAPTURE_BODY.as_bytes());
    let want_hash = conveyor_blog::sha256_hex(&markdown);
    let index: Value = serde_json::from_slice(
        &github
            .created_file_bytes(&index_path)
            .expect("the capture index reaches the tree"),
    )
    .expect("index.json parses");
    let row = &index.as_array().expect("index is an array")[0];
    assert_eq!(row["url"], json!(CAPTURE_URL));
    assert_eq!(row["fetched_at"], json!("2026-12-17T08:58:40Z"));
    assert_eq!(row["text_path"], json!(md_path));
    assert_eq!(row["title"], json!("Captured page"));
    assert_eq!(row["text_sha256"], json!(want_hash));
    let sidecar: Value = serde_json::from_slice(
        &github
            .created_file_bytes(&json_path)
            .expect("the capture sidecar reaches the tree"),
    )
    .expect("sidecar parses");
    assert_eq!(sidecar["text_sha256"], json!(want_hash));
    assert_eq!(sidecar["text_path"], json!(md_path));
}

/// `@verify=BLOGDATE.1` — the research hand-off reports the latest evidence observation date as
/// the max of the merged dossier's artefact dates and the captures' `fetched_at` date prefixes,
/// and null when the dossier records neither.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn beat_slices_reports_latest_evidence_date() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-latest-evidence", "alice", "Alice").await;
    let capture_id = seed_capture_document(&pg, &seeded, CAPTURE_URL, CAPTURE_BODY).await;
    sqlx::query(
        "UPDATE document
            SET meta = jsonb_set(meta, '{fetched_at}', to_jsonb($3::text))
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(capture_id)
    .bind("2026-12-22T08:00:00Z")
    .execute(&pg.super_pool)
    .await
    .expect("set the capture fetch timestamp");

    let merged = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "blog.dossier_merge",
            seeded.user_id,
            json!({
                "research": [{
                    "source_id": "msp-5",
                    "kind": "secondary",
                    "capture": {
                        "document_id": capture_id.to_string(),
                        "url": CAPTURE_URL,
                    },
                    "claims": [
                        {
                            "text": "A bounded queue sets the pace of the whole line.",
                            "locator": "ch. 1",
                        },
                        {
                            "text": "Throughput is set by the slowest station.",
                            "locator": "ch. 2",
                        },
                    ],
                    "artefacts": [{
                        "claim": "A bounded queue sets the pace of the whole line.",
                        "kind": "repo_path",
                        "ref": "crates/blog/src/queue.rs",
                        "date": "2026-12-19",
                    }],
                }],
                "meta": {"slug": "latest-evidence", "title": "Latest evidence"},
            }),
        ),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "blog.dossier_merge refused: {} — {}",
            error.code, error.detail
        )
    });
    assert_eq!(merged.status, 201, "{}", merged.body);
    let merged_id = merged.body["output"]["dossier"]["document_id"]
        .as_str()
        .expect("the merged dossier id")
        .to_owned();
    let merged_toml = merged.body["output"]["dossier"]["toml"]
        .as_str()
        .expect("the merged dossier toml");
    let dossier = Dossier::parse_toml(merged_toml).expect("the merged dossier parses");
    let claim_ids: Vec<String> = dossier
        .source
        .iter()
        .flat_map(|source| source.claim.iter())
        .filter_map(|claim| claim.stable_id.clone())
        .collect();
    assert_eq!(claim_ids.len(), 2, "{merged_toml}");
    let mut beat_claims = BTreeMap::new();
    for (index, beat) in conveyor_workflow::blog::CORE_BEATS.iter().enumerate() {
        beat_claims.insert(
            (*beat).to_owned(),
            vec![claim_ids[index % claim_ids.len()].clone()],
        );
    }
    let sliced = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "blog.beat_slices",
            seeded.user_id,
            json!({
                "dossier": {"document_id": merged_id},
                "outline_result": {
                    "outline": "Claim, then the transfer boundary.",
                    "beat_claims": beat_claims,
                },
            }),
        ),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "blog.beat_slices refused: {} — {}",
            error.code, error.detail
        )
    });
    assert_eq!(sliced.status, 201, "{}", sliced.body);
    assert_eq!(
        sliced.body["output"]["latest_evidence_date"],
        json!("2026-12-22"),
        "the capture fetched 2026-12-22 is later than the 2026-12-19 artefact: {}",
        sliced.body
    );

    // A dossier with no artefact and no captured document reports null.
    let bare = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "blog.dossier_merge",
            seeded.user_id,
            json!({
                "documents": [{"toml": r#"
[meta]
slug = "no-evidence"
title = "No evidence"

[[source]]
id = "msp-5"

[[source.claim]]
text = "A bounded queue sets the pace of the whole line."
chapters = "ch. 4"

[[source.claim]]
text = "Throughput is set by the slowest station."
chapters = "ch. 5"
"#}],
            }),
        ),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "blog.dossier_merge refused: {} — {}",
            error.code, error.detail
        )
    });
    assert_eq!(bare.status, 201, "{}", bare.body);
    let bare_id = bare.body["output"]["dossier"]["document_id"]
        .as_str()
        .expect("the bare dossier id")
        .to_owned();
    let bare_toml = bare.body["output"]["dossier"]["toml"]
        .as_str()
        .expect("the bare dossier toml");
    let bare_dossier = Dossier::parse_toml(bare_toml).expect("the bare dossier parses");
    let bare_claims: Vec<String> = bare_dossier
        .source
        .iter()
        .flat_map(|source| source.claim.iter())
        .filter_map(|claim| claim.stable_id.clone())
        .collect();
    assert_eq!(bare_claims.len(), 2, "{bare_toml}");
    let mut bare_beats = BTreeMap::new();
    for (index, beat) in conveyor_workflow::blog::CORE_BEATS.iter().enumerate() {
        bare_beats.insert(
            (*beat).to_owned(),
            vec![bare_claims[index % bare_claims.len()].clone()],
        );
    }
    let bare_sliced = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "blog.beat_slices",
            seeded.user_id,
            json!({
                "dossier": {"document_id": bare_id},
                "outline_result": {
                    "outline": "Claim, then the transfer boundary.",
                    "beat_claims": bare_beats,
                },
            }),
        ),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "blog.beat_slices refused: {} — {}",
            error.code, error.detail
        )
    });
    assert_eq!(bare_sliced.status, 201, "{}", bare_sliced.body);
    assert_eq!(
        bare_sliced.body["output"]["latest_evidence_date"],
        Value::Null,
        "no artefact and no capture yields null: {}",
        bare_sliced.body
    );
}
