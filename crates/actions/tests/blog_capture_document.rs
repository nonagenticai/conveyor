//! `@verify=B023C.2 @verify=B023C.3` — the B-023 research capture document id contract.
//!
//! The live child `01a29548-56ba-7bf6-903a-909d5f5b06c3` failed at `blog.dossier_merge` with
//! `action-invalid-input` because the researcher returned the 40-hex git blob SHA-1
//! `010ccb78c68d7771e58b39fca3440d2903da9d2e` of `docs/design/GEMBA-WALK-PRESENCE.md` as the
//! capture document id. The compose and merge seams must refuse that typed (422), map a hash or
//! repository path only when exactly one stored capture document matches, and accept the stored
//! capture UUID path.

use crate::blog_support;
use crate::support;

use conveyor_actions::{ActionError, invoke, registry};
use serde_json::{Value, json};
use uuid::Uuid;

/// The live 40-hex value: `git hash-object docs/design/GEMBA-WALK-PRESENCE.md`.
const LIVE_BLOB_SHA: &str = "010ccb78c68d7771e58b39fca3440d2903da9d2e";
/// `printf 'hello\n' | git hash-object --stdin`.
const HELLO_BLOB_SHA: &str = "ce013625030ba8dba906f756967f9e9ca394464a";
const LIVE_REPO_PATH: &str = "docs/design/GEMBA-WALK-PRESENCE.md";

/// Store a capture-shaped evidence document (the shape `research.web_capture` writes).
async fn store_capture(pg: &support::Pg, seeded: &support::Seeded, body: &str, url: &str) -> Uuid {
    let id = Uuid::now_v7();
    let mut meta = json!({"url": url, "fetched_at": "2026-12-20T21:00:00Z"});
    if body == "# Hello\n\nworld" || body.starts_with("# Captured") {
        meta["text_sha256"] = json!(conveyor_blog::sha256_hex(body.as_bytes()));
    }
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("begin a tenant-scoped write");
    conveyor_store::document::create_document_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::document::NewDocument {
            id,
            project_id: None,
            card_id: None,
            parent_document_id: None,
            kind: "document".to_owned(),
            title: "captured source".to_owned(),
            status: "active".to_owned(),
            object_key: None,
            content_hash: Some(conveyor_blog::sha256_hex(body.as_bytes())),
            body: Some(body.to_owned()),
            external_ref: Some(url.to_owned()),
            meta,
            publishable: false,
            category: Some("evidence".to_owned()),
            unit: None,
            created_by: Some(seeded.user_id),
            updated_by: Some(seeded.user_id),
        },
    )
    .await
    .expect("store the capture document");
    tx.commit().await.expect("commit the capture document");
    id
}

async fn call(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
) -> Result<conveyor_actions::InvokeOutcome, ActionError> {
    invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(action, seeded.user_id, input),
    )
    .await
}

fn merge_input(source_id: &str, capture: Value, claims: Vec<Value>) -> Value {
    json!({
        "documents": [],
        "research": [{
            "source_id": source_id,
            "kind": "secondary",
            "capture": capture,
            "claims": claims,
        }]
    })
}

fn model_item(source_id: &str, capture: Value) -> Value {
    json!({
        "output": serde_json::to_string(&json!({
            "source_id": source_id,
            "kind": "secondary",
            "capture": capture,
            "claims": [{
                "text": "A captured source defines visual management.",
                "locator": "§ Visual management"
            }]
        }))
        .expect("model item json")
    })
}

async fn dossier_count(pg: &support::Pg, tenant: Uuid) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM document \
          WHERE tenant_id = $1 AND kind = 'export' AND meta->>'format' = 'blog-dossier'",
    )
    .bind(tenant)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count dossier documents")
}

fn merged_source_document_id(body: &Value) -> String {
    let toml = body["output"]["dossier"]["toml"]
        .as_str()
        .expect("merged dossier toml");
    let dossier = conveyor_blog::model::Dossier::parse_toml(toml).expect("merged dossier parses");
    let source = dossier.source.first().expect("merged source");
    assert_eq!(source.kind.as_deref(), Some("secondary"));
    source
        .document_id
        .clone()
        .expect("merged source carries the resolved capture document id")
}

/// `@verify=B023C.2` — the live 40-hex blob SHA is refused typed (422
/// `capture_document_id_invalid`, not `action-invalid-input`) by both compose and merge with no
/// dossier stored, while a stored capture UUID merges and keeps that UUID.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn capture_document_id_40hex_refused_and_uuid_accepted() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-b023c2", "alice", "Alice").await;
    let capture_id = store_capture(
        &pg,
        &seeded,
        "# Hello\n\nworld",
        "https://www.lean.org/lexicon-terms/visual-management/",
    )
    .await;
    let before = dossier_count(&pg, seeded.tenant_id).await;

    // The live failure shape: repo_read/repo_snapshot blob_sha returned as capture.document_id.
    let refused = call(
        &pg,
        &seeded,
        "blog.dossier_merge",
        merge_input(
            "msp-5",
            json!({"document_id": LIVE_BLOB_SHA, "url": LIVE_REPO_PATH}),
            vec![json!({
                "text": "A captured source defines visual management.",
                "locator": "§ Visual management"
            })],
        ),
    )
    .await
    .expect_err("a 40-hex blob SHA as document_id must refuse");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(
        refused.code, "capture_document_id_invalid",
        "{}",
        refused.detail
    );
    assert!(
        refused.detail.contains("UUID") && refused.detail.contains("blob SHA"),
        "the typed refusal names the UUID rule and the blob SHA: {}",
        refused.detail
    );
    assert_eq!(
        dossier_count(&pg, seeded.tenant_id).await,
        before,
        "a refused merge stores no dossier"
    );

    // The compose boundary refuses the same value before the merge node can start.
    let compose_refused = call(
        &pg,
        &seeded,
        "blog.research_compose",
        json!({
            "items": [model_item(
                "msp-5",
                json!({"document_id": LIVE_BLOB_SHA, "url": LIVE_REPO_PATH})
            )]
        }),
    )
    .await
    .expect_err("compose refuses an unresolved 40-hex document_id");
    assert_eq!(compose_refused.status, 422);
    assert_eq!(compose_refused.code, "capture_document_id_invalid");
    assert!(
        compose_refused.detail.contains("research.web_capture")
            && compose_refused.detail.contains("UUID"),
        "{}",
        compose_refused.detail
    );

    // The valid UUID path composes and merges, keeping the stored capture document id.
    let composed = call(
        &pg,
        &seeded,
        "blog.research_compose",
        json!({
            "items": [model_item(
                "msp-5",
                json!({"document_id": capture_id.to_string(), "url": "https://www.lean.org/lexicon-terms/visual-management/"})
            )]
        }),
    )
    .await
    .expect("a stored capture UUID composes");
    assert_eq!(composed.status, 200, "{}", composed.body);
    assert_eq!(
        composed.body["output"]["research"][0]["capture"]["document_id"],
        json!(capture_id.to_string())
    );

    let merged = call(
        &pg,
        &seeded,
        "blog.dossier_merge",
        merge_input(
            "msp-5",
            json!({
                "document_id": capture_id.to_string(),
                "url": "https://www.lean.org/lexicon-terms/visual-management/"
            }),
            vec![json!({
                "text": "Hello.",
                "locator": "§ Captured"
            })],
        ),
    )
    .await
    .expect("a stored capture UUID merges");
    assert_eq!(merged.status, 201, "{}", merged.body);
    assert_eq!(
        merged_source_document_id(&merged.body),
        capture_id.to_string()
    );
}

/// `@verify=B023C.3` — a stored capture document's 40-hex git blob SHA, sha256 or repository path
/// alias maps deterministically to that document's UUID in compose/merge for a captured published
/// source URL; a repository-document capture URL or path refuses `source_capture_invalid`;
/// ambiguity and unmatched values refuse typed with no dossier stored; and `artefact_missing`
/// from #3201 still holds.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn capture_document_id_resolves_stored_hash_and_repo_path() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-b023c3", "alice", "Alice").await;

    let hello_id = store_capture(&pg, &seeded, "hello\n", "https://example.test/hello").await;
    let captured_body = "# Captured\n\nStatic text.";
    let captured_id =
        store_capture(&pg, &seeded, captured_body, "https://example.test/captured").await;
    let captured_sha256 = conveyor_blog::sha256_hex(captured_body.as_bytes());
    // A captured published source URL ending in the repository-path-shaped alias still
    // resolves from that alias; the stored source itself is not a repository document.
    let repo_url = "https://example.test/docs/design/GEMBA-WALK-PRESENCE.md";
    let repo_id = store_capture(&pg, &seeded, "# Presence\n\nLive run state.", repo_url).await;

    let simple_claim = || {
        vec![json!({
            "text": "A captured source defines visual management.",
            "locator": "§ Visual management"
        })]
    };

    // 40-hex git blob SHA of the stored document body resolves to that stored document.
    let by_blob = call(
        &pg,
        &seeded,
        "blog.dossier_merge",
        merge_input(
            "msp-5",
            json!({"document_id": HELLO_BLOB_SHA}),
            vec![json!({"text": "Hello.", "locator": "§ Captured"})],
        ),
    )
    .await
    .expect("the stored document's git blob SHA resolves");
    assert_eq!(by_blob.status, 201, "{}", by_blob.body);
    assert_eq!(
        merged_source_document_id(&by_blob.body),
        hello_id.to_string()
    );

    // 64-hex sha256 recorded on the stored capture resolves to that stored document.
    let by_sha = call(
        &pg,
        &seeded,
        "blog.dossier_merge",
        merge_input(
            "msp-5",
            json!({"document_id": captured_sha256}),
            vec![json!({"text": "Captured static text.", "locator": "§ Captured"})],
        ),
    )
    .await
    .expect("the stored capture sha256 resolves");
    assert_eq!(by_sha.status, 201, "{}", by_sha.body);
    assert_eq!(
        merged_source_document_id(&by_sha.body),
        captured_id.to_string()
    );

    // A repository path resolves to the stored capture whose recorded URL ends with that path,
    // including when the model supplies the same path as capture.url.
    let by_path = call(
        &pg,
        &seeded,
        "blog.dossier_merge",
        merge_input(
            "msp-5",
            json!({"document_id": LIVE_REPO_PATH, "url": LIVE_REPO_PATH}),
            vec![json!({"text": "Presence live run state.", "locator": "§ Presence"})],
        ),
    )
    .await
    .expect("the stored capture's repository URL resolves from its path");
    assert_eq!(by_path.status, 201, "{}", by_path.body);
    assert_eq!(
        merged_source_document_id(&by_path.body),
        repo_id.to_string()
    );
    let by_path_dossier = conveyor_blog::model::Dossier::parse_toml(
        by_path.body["output"]["dossier"]["toml"]
            .as_str()
            .expect("toml"),
    )
    .expect("merged dossier parses");
    let by_path_source = by_path_dossier.source.first().expect("merged source");
    assert_eq!(
        by_path_source.url.as_deref(),
        Some(repo_url),
        "the resolved capture canonicalizes the supplied repository path to the stored URL"
    );
    assert!(
        by_path.body["output"]["dossier"]["toml"]
            .as_str()
            .expect("toml")
            .contains(repo_url),
        "the resolved capture derives the stored URL"
    );

    // Compose normalizes the same deterministic aliases to the canonical UUID and URL.
    let composed = call(
        &pg,
        &seeded,
        "blog.research_compose",
        json!({
            "items": [model_item(
                "msp-5",
                json!({"document_id": LIVE_REPO_PATH, "url": LIVE_REPO_PATH})
            )]
        }),
    )
    .await
    .expect("compose resolves the repository path to the stored capture");
    assert_eq!(composed.status, 200, "{}", composed.body);
    assert_eq!(
        composed.body["output"]["research"][0]["capture"]["document_id"],
        json!(repo_id.to_string())
    );
    assert_eq!(
        composed.body["output"]["research"][0]["capture"]["url"],
        json!(repo_url)
    );

    // A mismatched explicit capture URL refuses typed at both compose and merge.
    let wrong_url = "https://wrong.example/page";
    let compose_mismatch = call(
        &pg,
        &seeded,
        "blog.research_compose",
        json!({
            "items": [model_item(
                "msp-5",
                json!({"document_id": repo_id.to_string(), "url": wrong_url})
            )]
        }),
    )
    .await
    .expect_err("compose refuses a mismatched capture url");
    assert_eq!(compose_mismatch.status, 422);
    assert_eq!(
        compose_mismatch.code, "capture_url_mismatch",
        "{}",
        compose_mismatch.detail
    );
    let merge_mismatch = call(
        &pg,
        &seeded,
        "blog.dossier_merge",
        merge_input(
            "msp-5",
            json!({"document_id": repo_id.to_string(), "url": wrong_url}),
            simple_claim(),
        ),
    )
    .await
    .expect_err("merge refuses a mismatched capture url");
    assert_eq!(merge_mismatch.status, 422);
    assert_eq!(
        merge_mismatch.code, "capture_url_mismatch",
        "{}",
        merge_mismatch.detail
    );

    // Two stored documents with the same recorded URL make the alias ambiguous: refuse typed.
    let ambig_url = "https://example.test/ambiguous";
    let _first = store_capture(&pg, &seeded, "first body", ambig_url).await;
    let _second = store_capture(&pg, &seeded, "second body", ambig_url).await;
    let before_refusal = dossier_count(&pg, seeded.tenant_id).await;
    let ambiguous = call(
        &pg,
        &seeded,
        "blog.dossier_merge",
        merge_input("msp-5", json!({"document_id": ambig_url}), simple_claim()),
    )
    .await
    .expect_err("an ambiguous stored URL refuses");
    assert_eq!(ambiguous.status, 422);
    assert_eq!(
        ambiguous.code, "capture_document_ambiguous",
        "{}",
        ambiguous.detail
    );
    assert_eq!(
        dossier_count(&pg, seeded.tenant_id).await,
        before_refusal,
        "an ambiguous refusal stores no dossier"
    );

    // An unmatched repository path refuses typed and stores nothing.
    let before_missing = dossier_count(&pg, seeded.tenant_id).await;
    let missing = call(
        &pg,
        &seeded,
        "blog.dossier_merge",
        merge_input(
            "msp-5",
            json!({"document_id": "docs/design/NOT-CAPTURED.md"}),
            simple_claim(),
        ),
    )
    .await
    .expect_err("an unmatched repository path refuses");
    assert_eq!(missing.status, 422);
    assert_eq!(
        missing.code, "capture_document_id_invalid",
        "{}",
        missing.detail
    );
    assert_eq!(
        dossier_count(&pg, seeded.tenant_id).await,
        before_missing,
        "an unmatched refusal stores no dossier"
    );

    // #3201's artefact rule still applies when the capture resolves.
    let repo_claim_text =
        "Presence reports working:true only for a running run with an unexpired lease.";
    let artefact_missing = call(
        &pg,
        &seeded,
        "blog.dossier_merge",
        merge_input(
            "msp-5",
            json!({"document_id": LIVE_REPO_PATH}),
            vec![json!({
                "text": repo_claim_text,
                "locator": "docs/design/GEMBA-WALK-PRESENCE.md §1 Presence"
            })],
        ),
    )
    .await
    .expect_err("a repo-path claim without a repo_path artefact still refuses");
    assert_eq!(artefact_missing.status, 422);
    assert_eq!(
        artefact_missing.code, "artefact_missing",
        "{}",
        artefact_missing.detail
    );

    // A stored capture whose URL is a repository document refuses at both compose and merge.
    let repo_doc_url =
        "https://github.com/nonagenticai/conveyor/blob/main/docs/design/GEMBA-WALK-PRESENCE.md";
    let repo_doc_id =
        store_capture(&pg, &seeded, "# Presence\n\nLive run state.", repo_doc_url).await;
    let before_repo = dossier_count(&pg, seeded.tenant_id).await;
    let repo_doc_merge = call(
        &pg,
        &seeded,
        "blog.dossier_merge",
        merge_input(
            "msp-5",
            json!({"document_id": repo_doc_id.to_string(), "url": repo_doc_url}),
            simple_claim(),
        ),
    )
    .await
    .expect_err("merge refuses a repository-document capture url");
    assert_eq!(repo_doc_merge.status, 422);
    assert_eq!(
        repo_doc_merge.code, "source_capture_invalid",
        "{}",
        repo_doc_merge.detail
    );
    let repo_doc_compose = call(
        &pg,
        &seeded,
        "blog.research_compose",
        json!({
            "items": [model_item(
                "msp-5",
                json!({"document_id": repo_doc_id.to_string(), "url": repo_doc_url})
            )]
        }),
    )
    .await
    .expect_err("compose refuses a repository-document capture url");
    assert_eq!(repo_doc_compose.status, 422);
    assert_eq!(
        repo_doc_compose.code, "source_capture_invalid",
        "{}",
        repo_doc_compose.detail
    );
    assert_eq!(
        dossier_count(&pg, seeded.tenant_id).await,
        before_repo,
        "a repository-document refusal stores no dossier"
    );

    // A stored capture whose URL is a bare repository path refuses as a source capture too.
    let repo_path_url = "docs/design/REPO-ONLY.md";
    let repo_path_id = store_capture(&pg, &seeded, "# Repo only\n", repo_path_url).await;
    let repo_path_merge = call(
        &pg,
        &seeded,
        "blog.dossier_merge",
        merge_input(
            "msp-5",
            json!({"document_id": repo_path_id.to_string(), "url": repo_path_url}),
            simple_claim(),
        ),
    )
    .await
    .expect_err("merge refuses a repository-path capture url");
    assert_eq!(repo_path_merge.status, 422);
    assert_eq!(
        repo_path_merge.code, "source_capture_invalid",
        "{}",
        repo_path_merge.detail
    );
}
