//! Live proof against the real `strata_rag` (S15 step 6–10), `#[ignore]` by default.
//!
//! ```sh
//! CONVEYOR_EXTERNAL_STRATA_RAG_URL=<url> ~/.claude/scripts/cargo-guard.py test \
//!   -p conveyor-actions --test strata_live -- --ignored --nocapture
//! ```
//!
//! The URL is read from `CONVEYOR_EXTERNAL_STRATA_RAG_URL`, defaulting to the compose name
//! (`http://strata-rag:8092`) for a run inside that compose network. The token is the compose
//! profile's local test credential, not an estate secret. No strata instance is deployed on
//! media-1/media-2 as of 2026-11-21 (v1-s15-1), so this test is the proof the deployment unlocks.

use conveyor_actions::integrations::strata::Strata;
use conveyor_domain::TenantId;
use serde_json::json;
use uuid::Uuid;

const URL: &str = "http://strata-rag:8092";
/// `CONVEYOR_STRATA_RAG_TOKEN` overrides the compose profile's local test credential (the
/// deployed instance admits a wildcard service token; never commit a real one).
fn token() -> &'static str {
    static TOKEN: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    TOKEN.get_or_init(|| {
        std::env::var("CONVEYOR_STRATA_RAG_TOKEN")
            .unwrap_or_else(|_| "conveyor-strata-dev".to_owned())
    })
}
const TENANT: Uuid = Uuid::from_u128(0x0197_a0c0_0000_7000_8000_0000_0000_00a1);

/// `CONVEYOR_STRATA_RAG_TENANT` overrides the compose profile's test tenant (a deployed
/// instance's platform-owner token is pinned to its own tenant, and platform packs are only
/// manageable by the platform owner).
fn tenant_uuid() -> Uuid {
    std::env::var("CONVEYOR_STRATA_RAG_TENANT")
        .ok()
        .and_then(|value| Uuid::parse_str(value.trim()).ok())
        .unwrap_or(TENANT)
}

#[tokio::test]
#[ignore = "needs a reachable strata_rag (CONVEYOR_EXTERNAL_STRATA_RAG_URL)"]
async fn a_document_is_ingested_queried_and_pruned_for_one_source() {
    // SAFETY: set before the first `Strata::from_env` call in this binary.
    let url = std::env::var("CONVEYOR_EXTERNAL_STRATA_RAG_URL").unwrap_or_else(|_| URL.to_owned());
    unsafe {
        std::env::set_var("CONVEYOR_EXTERNAL_STRATA_RAG_URL", url);
    }
    let client = Strata::from_env().expect("strata configured");
    let tenant = TenantId::from_uuid(tenant_uuid()).expect("non-nil tenant");

    let name = format!("s15-live-{}", Uuid::now_v7().simple());
    let store = client
        .create_root_store(token(), tenant, &name)
        .await
        .expect("create a store");
    let source = format!("conveyor:work:{}", Uuid::now_v7());
    // Two runs of one source: the consolidation shape. `prune` refuses an empty run
    // (`empty_sync_run`), which is exactly why the job ingests the new digest BEFORE pruning.
    for (run, text) in [
        ("run-1", "the conveyor work package is a card"),
        (
            "run-2",
            "the conveyor work package is a card, and a run is one execution",
        ),
    ] {
        client
            .ingest_document(
                token(),
                tenant,
                store,
                &json!({
                    "text": text,
                    "source": "conveyor",
                    "source_id": source,
                    "source_run": run,
                    "metadata": {"capability": "design"},
                    "provenance": {
                        "source_url": "https://example.invalid/conveyor/s15-live",
                        "license": "CC-BY-4.0",
                        "retrieved_at": "2026-12-10T00:00:00Z",
                    },
                }),
            )
            .await
            .expect("ingest");
    }

    let results = client
        .query(
            token(),
            tenant,
            &json!({
                "query": "what is a work package",
                "top_k": 3,
                "leaf_ids": [store],
                "metadata": {"capability": "design"},
            }),
        )
        .await
        .expect("query");
    let hits = results.as_array().expect("results array");
    assert_eq!(hits.len(), 2, "{results}");

    let pruned = client
        .prune_source(token(), tenant, &source, "run-2")
        .await
        .expect("prune");
    assert_eq!(pruned["deleted"], json!(1), "{pruned}");
    assert_eq!(pruned["kept"], json!(1), "{pruned}");

    let after = client
        .query(
            token(),
            tenant,
            &json!({
                "query": "what is a work package",
                "top_k": 3,
                "leaf_ids": [store],
                "metadata": {"capability": "design"},
            }),
        )
        .await
        .expect("query after prune");
    let hits = after.as_array().expect("results array");
    assert_eq!(hits.len(), 1, "{after}");
    assert_eq!(hits[0]["source_run"], json!("run-2"));
}

// ---------------------------------------------------------------------------------------------
// The S15 strata properties b (pinned version) and f (dedupe), proved against the real
// `strata_rag`. Both are `#[ignore]`d for the same reason as the target above: they need a
// reachable upstream. The conveyor-side halves run offline (`knowledge_binding`,
// `knowledge_degraded`, `apps/server/tests/memory_consolidate.rs`).
// ---------------------------------------------------------------------------------------------

/// @verify=STRATA.6 — the deployed registry serves `documents.ingest`, the action the live
/// strata path invokes. A manifest that omits it refuses every call that would use it.
#[tokio::test]
#[ignore = "reads the deployed conveyor registry (CONVEYOR_TOKEN)"]
async fn deployed_registry_serves_documents_ingest() {
    let token = std::env::var("CONVEYOR_TOKEN").expect("CONVEYOR_TOKEN");
    let base = std::env::var("CONVEYOR_BASE_URL")
        .unwrap_or_else(|_| "https://conveyor.nonagentic.ai".to_owned());
    let body = reqwest::Client::new()
        .get(format!("{base}/api/actions"))
        .bearer_auth(token)
        .header("accept", "application/json")
        .send()
        .await
        .expect("the deployed actions manifest")
        .text()
        .await
        .expect("manifest body");
    assert!(
        body.contains("\"documents.ingest\""),
        "the deployed registry omits documents.ingest"
    );
}

/// One call to strata as the platform owner (bearer + owner tenant header), the shape its own
/// owner routes require.
async fn owner_call(
    client: &reqwest::Client,
    url: &str,
    method: reqwest::Method,
    path: &str,
    body: Option<serde_json::Value>,
) -> (u16, serde_json::Value) {
    let mut request = client
        .request(method, format!("{url}{path}"))
        .bearer_auth(token())
        .header("x-tenant-id", tenant_uuid().to_string())
        .header("accept", "application/json");
    if let Some(body) = &body {
        request = request.json(body);
    }
    let response = request
        .send()
        .await
        .unwrap_or_else(|error| panic!("strata {path}: {error}"));
    let status = response.status().as_u16();
    let value: serde_json::Value = response.json().await.unwrap_or(serde_json::Value::Null);
    (status, value)
}

/// A published pack version: a root leaf, one document, registration and publication.
async fn publish_pack_version(
    owner: &reqwest::Client,
    url: &str,
    key: &str,
    version: i32,
    text: &str,
) -> Uuid {
    let (status, body) = owner_call(
        owner,
        url,
        reqwest::Method::POST,
        "/api/stores",
        Some(json!({"kind": "leaf", "name": format!("{key}-{version}"), "description": ""})),
    )
    .await;
    assert_eq!(status, 201, "create root v{version}: {body}");
    let root: Uuid = body["id"]
        .as_str()
        .and_then(|id| Uuid::parse_str(id).ok())
        .unwrap_or_else(|| panic!("no store id in {body}"));
    let (status, body) = owner_call(
        owner,
        url,
        reqwest::Method::POST,
        &format!("/api/stores/{root}/documents"),
        Some(json!({
            "text": text,
            "source": "conveyor-s15-pinned",
            "source_id": format!("conveyor:pinned:{root}"),
            "source_run": "run-1",
            "metadata": {"capability": "pinned"},
            "provenance": {
                "source_url": "https://example.invalid/conveyor/s15-pinned",
                "license": "CC-BY-4.0",
                "retrieved_at": "2026-12-10T00:00:00Z",
            },
        })),
    )
    .await;
    assert_eq!(status, 201, "ingest v{version}: {body}");
    let (status, body) = owner_call(
        owner,
        url,
        reqwest::Method::POST,
        "/api/platform/packs",
        Some(json!({"key": key, "version": version, "root_id": root})),
    )
    .await;
    assert_eq!(status, 201, "register pack v{version}: {body}");
    let (status, body) = owner_call(
        owner,
        url,
        reqwest::Method::POST,
        &format!("/api/platform/packs/{key}/{version}/publish"),
        None,
    )
    .await;
    assert_eq!(status, 200, "publish pack v{version}: {body}");
    root
}

/// @verify=STRATA.1 — moving a pack version does not change a pinned capability's hits.
///
/// A pack `key@1` with recorded hits is queried; `key@2` is ingested for the same tenant; the
/// pinned `key@1` leaves and their hits are asserted byte-identical, and the target prints the
/// receipt the DoD records.
#[tokio::test]
#[ignore = "needs a reachable strata_rag (CONVEYOR_EXTERNAL_STRATA_RAG_URL)"]
async fn pinned_version_does_not_change_pinned_hits() {
    // SAFETY: set before the first `Strata::from_env` call in this binary.
    let url = std::env::var("CONVEYOR_EXTERNAL_STRATA_RAG_URL").unwrap_or_else(|_| URL.to_owned());
    unsafe {
        std::env::set_var("CONVEYOR_EXTERNAL_STRATA_RAG_URL", &url);
    }
    let client = Strata::from_env().expect("strata configured");
    let tenant = TenantId::from_uuid(tenant_uuid()).expect("non-nil tenant");
    let owner = reqwest::Client::new();
    let key = format!("s15-pinned-{}", Uuid::now_v7().simple());

    publish_pack_version(&owner, &url, &key, 1, "the pinned version one document").await;
    let leaves_v1 = client
        .pack_leaves(token(), tenant, &key, 1)
        .await
        .expect("v1 leaves");
    assert_eq!(leaves_v1.len(), 1, "one leaf for v1");
    let body = json!({
        "query": "pinned version document",
        "top_k": 5,
        "leaf_ids": leaves_v1,
        "metadata": {"capability": "pinned"},
    });
    let hits_v1 = client.query(token(), tenant, &body).await.expect("v1 hits");
    assert!(
        !hits_v1.as_array().map(Vec::is_empty).unwrap_or(true),
        "v1 recorded hits: {hits_v1}"
    );

    // A second version of the same pack, ingested for the same tenant.
    publish_pack_version(&owner, &url, &key, 2, "the pinned version two document").await;

    let leaves_again = client
        .pack_leaves(token(), tenant, &key, 1)
        .await
        .expect("v1 leaves again");
    assert_eq!(leaves_again, leaves_v1, "the pinned leaves did not move");
    let body_again = json!({
        "query": "pinned version document",
        "top_k": 5,
        "leaf_ids": leaves_again,
        "metadata": {"capability": "pinned"},
    });
    let hits_again = client
        .query(token(), tenant, &body_again)
        .await
        .expect("v1 hits again");
    assert_eq!(hits_again, hits_v1, "the pinned hits are byte-identical");

    println!(
        "STRATA.1 receipt {}",
        json!({
            "pack": format!("{key}@1"),
            "leaf_count": leaves_v1.len(),
            "hit_count": hits_v1.as_array().map(Vec::len).unwrap_or(0),
            "pinned_hits_unchanged": true,
        })
    );
}

/// @verify=STRATA.2 — two cards citing the same source stay two documents.
/// @verify=STRATA.5 — the live path ingests both cards and returns two documents, not one.
///
/// Two card digests carry the same note body and differ only in the `work-package: <card>`
/// header, so the upstream holds two documents with two `source_id`s and no merged document;
/// pruning one card's source leaves the other's shared body intact (S15 Trap 1). The DB half —
/// two `work_package_memory` card rows — is `apps/server/tests/memory_consolidate.rs`.
#[tokio::test]
#[ignore = "needs a reachable strata_rag (CONVEYOR_EXTERNAL_STRATA_RAG_URL)"]
async fn two_cards_yield_two_documents() {
    // SAFETY: set before the first `Strata::from_env` call in this binary.
    let url = std::env::var("CONVEYOR_EXTERNAL_STRATA_RAG_URL").unwrap_or_else(|_| URL.to_owned());
    unsafe {
        std::env::set_var("CONVEYOR_EXTERNAL_STRATA_RAG_URL", &url);
    }
    let client = Strata::from_env().expect("strata configured");
    let tenant = TenantId::from_uuid(tenant_uuid()).expect("non-nil tenant");
    let store = client
        .create_root_store(
            token(),
            tenant,
            &format!("s15-dedupe-{}", Uuid::now_v7().simple()),
        )
        .await
        .expect("create a store");

    let card_a = Uuid::now_v7();
    let card_b = Uuid::now_v7();
    let body = "the shared note body: the same fix applies to both cards";
    for card in [card_a, card_b] {
        client
            .ingest_document(
                token(),
                tenant,
                store,
                &json!({
                    "text": format!("work-package: {card}\n{body}"),
                    "source": "conveyor",
                    "source_id": format!("conveyor:work:{card}"),
                    "source_run": "run-1",
                    "metadata": {"capability": "dedupe"},
                    "provenance": {
                        "source_url": "https://example.invalid/conveyor/s15-dedupe",
                        "license": "CC-BY-4.0",
                        "retrieved_at": "2026-12-10T00:00:00Z",
                    },
                }),
            )
            .await
            .expect("ingest one card");
    }

    let query = json!({
        "query": "the shared fix applies to both cards",
        "top_k": 10,
        "leaf_ids": [store],
        "metadata": {"capability": "dedupe"},
    });
    let results = client.query(token(), tenant, &query).await.expect("query");
    let hits = results.as_array().expect("results array");
    assert_eq!(
        hits.len(),
        2,
        "two documents, no merged document: {results}"
    );
    let source_ids: std::collections::BTreeSet<&str> = hits
        .iter()
        .filter_map(|hit| hit["source_id"].as_str())
        .collect();
    assert_eq!(
        source_ids.len(),
        2,
        "each card its own source_id: {results}"
    );

    // Pruning one card's source must not delete the other card's shared body. The prune
    // contract keeps `except_run`; `strata-rag` refuses an empty sync run (`empty_sync_run`),
    // so card A's run-2 digest is ingested before pruning its older run-1 document. Card B is
    // a distinct source and must be untouched by card A's prune.
    client
        .ingest_document(
            token(),
            tenant,
            store,
            &json!({
                "text": format!("work-package: {card_a}\n{body} (run 2)"),
                "source": "conveyor",
                "source_id": format!("conveyor:work:{card_a}"),
                "source_run": "run-2",
                "metadata": {"capability": "dedupe"},
                "provenance": {
                    "source_url": "https://example.invalid/conveyor/s15-dedupe",
                    "license": "CC-BY-4.0",
                    "retrieved_at": "2026-12-10T00:00:00Z",
                },
            }),
        )
        .await
        .expect("ingest card A run 2");
    let pruned = client
        .prune_source(token(), tenant, &format!("conveyor:work:{card_a}"), "run-2")
        .await
        .expect("prune card A");
    assert_eq!(pruned["deleted"], json!(1), "{pruned}");
    assert_eq!(pruned["kept"], json!(1), "{pruned}");
    let after = client
        .query(token(), tenant, &query)
        .await
        .expect("query after prune");
    let remaining = after.as_array().expect("results array");
    assert_eq!(
        remaining.len(),
        2,
        "one document per card survives: {after}"
    );
    let survivors: std::collections::BTreeSet<&str> = remaining
        .iter()
        .filter_map(|hit| hit["source_id"].as_str())
        .collect();
    assert_eq!(survivors.len(), 2, "each card keeps its source_id: {after}");
    assert!(survivors.contains(format!("conveyor:work:{card_a}").as_str()));
    assert!(survivors.contains(format!("conveyor:work:{card_b}").as_str()));

    println!(
        "STRATA.2 receipt {}",
        json!({
            "documents": 2,
            "source_ids": 2,
            "merged": false,
            "after_prune": 2,
            "card_a_survived": true,
            "card_b_survived": true
        })
    );
}
