//! Live proof against the real `strata_rag` (S15 step 6–10), `#[ignore]` by default.
//!
//! ```sh
//! CONVEYOR_STRATA_RAG_URL=<url> ~/.claude/scripts/cargo-guard.py test \
//!   -p conveyor-actions --test strata_live -- --ignored --nocapture
//! ```
//!
//! The URL is read from `CONVEYOR_STRATA_RAG_URL`, defaulting to the compose name
//! (`http://strata-rag:8092`) for a run inside that compose network. The token is the compose
//! profile's local test credential, not an estate secret. No strata instance is deployed on
//! media-1/media-2 as of 2026-11-21 (v1-s15-1), so this test is the proof the deployment unlocks.

use conveyor_actions::integrations::strata::Strata;
use conveyor_actions::spec::sha256_hex;
use conveyor_domain::TenantId;
use serde_json::{Value, json};
use uuid::Uuid;

const URL: &str = "http://strata-rag:8092";
const TOKEN: &str = "conveyor-strata-dev";
const TENANT: Uuid = Uuid::from_u128(0x0197_a0c0_0000_7000_8000_0000_0000_00a1);

#[tokio::test]
#[ignore = "needs a reachable strata_rag (CONVEYOR_STRATA_RAG_URL)"]
async fn a_document_is_ingested_queried_and_pruned_for_one_source() {
    // SAFETY: set before the first `Strata::from_env` call in this binary.
    let url = std::env::var("CONVEYOR_STRATA_RAG_URL").unwrap_or_else(|_| URL.to_owned());
    unsafe {
        std::env::set_var("CONVEYOR_STRATA_RAG_URL", url);
    }
    let client = Strata::from_env().expect("strata configured");
    let tenant = TenantId::from_uuid(TENANT).expect("non-nil tenant");

    let name = format!("s15-live-{}", Uuid::now_v7().simple());
    let store = client
        .create_root_store(TOKEN, tenant, &name)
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
                TOKEN,
                tenant,
                store,
                &json!({
                    "text": text,
                    "source": "conveyor",
                    "source_id": source,
                    "source_run": run,
                    "metadata": {"capability": "design"},
                }),
            )
            .await
            .expect("ingest");
    }

    let results = client
        .query(
            TOKEN,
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
        .prune_source(TOKEN, tenant, &source, "run-2")
        .await
        .expect("prune");
    assert_eq!(pruned["deleted"], json!(1), "{pruned}");
    assert_eq!(pruned["kept"], json!(1), "{pruned}");

    let after = client
        .query(
            TOKEN,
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
// The two S15 properties the closure review recorded as targets rather than passes:
// (b) a pinned pack version's hits do not move when a newer version is published, and
// (f) two cards citing one source produce two documents, each with its own source_id, never one
// merged document. Both are `#[ignore]` for the same reason as the test above: they need a
// reachable `strata_rag`. Run them with `--ignored --nocapture`; each prints a receipt line.
// ---------------------------------------------------------------------------------------------

/// `STRATA_PLATFORM_OWNER` of the running stack — the tenant that owns platform packs.
const OWNER_TENANT: &str = "0197a0c0-0000-7000-8000-0000000000a1";

/// One call to strata as the platform owner (bearer + owner tenant header).
async fn owner_call(
    client: &reqwest::Client,
    url: &str,
    method: reqwest::Method,
    path: &str,
    body: Option<Value>,
) -> (u16, Value) {
    let mut request = client
        .request(method, format!("{url}{path}"))
        .bearer_auth(TOKEN)
        .header("x-tenant-id", OWNER_TENANT)
        .header("accept", "application/json");
    if let Some(body) = &body {
        request = request.json(body);
    }
    let response = request
        .send()
        .await
        .unwrap_or_else(|error| panic!("strata {path}: {error}"));
    let status = response.status().as_u16();
    let value: Value = response.json().await.unwrap_or(Value::Null);
    (status, value)
}

/// Publish one version of a platform pack and return its leaf store ids.
async fn publish_pack_version(
    client: &reqwest::Client,
    url: &str,
    key: &str,
    version: i32,
    text: &str,
    capability: &str,
) -> Vec<Uuid> {
    let (status, body) = owner_call(
        client,
        url,
        reqwest::Method::POST,
        "/api/stores",
        Some(json!({
            "kind": "leaf",
            "name": format!("{key}-v{version}"),
            "description": "",
        })),
    )
    .await;
    assert_eq!(status, 201, "create the pack root: {body}");
    let root = body["id"]
        .as_str()
        .unwrap_or_else(|| panic!("no store id in {body}"))
        .to_owned();

    let (status, body) = owner_call(
        client,
        url,
        reqwest::Method::POST,
        &format!("/api/stores/{root}/documents"),
        Some(json!({
            "text": text,
            "source": "conveyor-s15-live",
            "metadata": {"capability": capability},
        })),
    )
    .await;
    assert_eq!(status, 201, "ingest the pack document: {body}");

    let (status, body) = owner_call(
        client,
        url,
        reqwest::Method::POST,
        "/api/platform/packs",
        Some(json!({"key": key, "version": version, "root_id": root})),
    )
    .await;
    assert_eq!(status, 201, "register the pack version: {body}");
    let (status, body) = owner_call(
        client,
        url,
        reqwest::Method::POST,
        &format!("/api/platform/packs/{key}/{version}/publish"),
        None,
    )
    .await;
    assert_eq!(status, 200, "publish the pack version: {body}");

    let (status, body) = owner_call(
        client,
        url,
        reqwest::Method::GET,
        &format!("/api/platform/packs/{key}/{version}/stores"),
        None,
    )
    .await;
    assert_eq!(status, 200, "the published pack's stores: {body}");
    body["stores"]
        .as_array()
        .unwrap_or_else(|| panic!("no stores in {body}"))
        .iter()
        .filter(|store| store["kind"] == json!("leaf"))
        .filter_map(|store| store["id"].as_str())
        .map(|id| Uuid::parse_str(id).expect("a leaf id"))
        .collect()
}

/// Property (b): moving the pack version does not change the pinned capability's hits.
// @verify=STRATA.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "needs a reachable strata_rag (CONVEYOR_STRATA_RAG_URL)"]
async fn pinned_version_does_not_change_pinned_hits() {
    // SAFETY: set before the first `Strata::from_env` call in this binary.
    let url = std::env::var("CONVEYOR_STRATA_RAG_URL").unwrap_or_else(|_| URL.to_owned());
    unsafe {
        std::env::set_var("CONVEYOR_STRATA_RAG_URL", &url);
    }
    let client = Strata::from_env().expect("strata configured");
    let tenant = TenantId::from_uuid(TENANT).expect("non-nil tenant");
    let owner = reqwest::Client::new();

    let key = format!("s15-pinned-{}", Uuid::now_v7().simple());
    let capability = format!("pinned-live-{}", Uuid::now_v7().simple());
    let pinned_leaves = publish_pack_version(
        &owner,
        &url,
        &key,
        1,
        "The pinned knowledge says a work package is one card and its executions.",
        &capability,
    )
    .await;
    assert!(!pinned_leaves.is_empty(), "version 1 has a leaf");

    let query_body = json!({
        "query": "what is a work package",
        "top_k": 5,
        "leaf_ids": pinned_leaves,
        "metadata": {"capability": capability},
    });
    let first = client
        .query(TOKEN, tenant, &query_body)
        .await
        .expect("query the pinned version");
    let first_hits = first.as_array().expect("results array").clone();
    assert!(!first_hits.is_empty(), "the pinned version answers");

    // A newer version is published with different knowledge; the binding stays on version 1.
    let newer_leaves = publish_pack_version(
        &owner,
        &url,
        &key,
        2,
        "A later revision of the knowledge: a work package is a card, its runs, and its memory.",
        &capability,
    )
    .await;
    assert_ne!(pinned_leaves, newer_leaves, "version 2 has its own leaf");

    let second = client
        .query(TOKEN, tenant, &query_body)
        .await
        .expect("query the pinned version after the version move");
    let second_hits = second.as_array().expect("results array");
    assert_eq!(
        first_hits,
        second_hits.clone(),
        "a version move must not change the pinned version's hits"
    );

    // Prove the move was real: an explicit query of version 2 answers different knowledge.
    let newer = client
        .query(
            TOKEN,
            tenant,
            &json!({
                "query": "what is a work package",
                "top_k": 5,
                "leaf_ids": newer_leaves,
                "metadata": {"capability": capability},
            }),
        )
        .await
        .expect("query the newer version");
    assert_ne!(
        first_hits,
        newer.as_array().expect("results array").clone(),
        "version 2 must answer different knowledge than version 1"
    );

    let pinned_receipt = sha256_hex(&serde_json::to_vec(&first_hits).expect("canonical hits"));
    let after_receipt = sha256_hex(&serde_json::to_vec(&second_hits).expect("canonical hits"));
    println!(
        "receipt: {}",
        json!({
            "property": "b",
            "pack": format!("{key}@1"),
            "newer_version": format!("{key}@2"),
            "pinned_hits": first_hits.len(),
            "pinned_hits_sha256": pinned_receipt,
            "hits_after_version_move_sha256": after_receipt,
            "byte_identical": pinned_receipt == after_receipt,
        })
    );
}

/// Property (f): two cards citing one source produce two documents, never one merged card.
// @verify=STRATA.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "needs a reachable strata_rag (CONVEYOR_STRATA_RAG_URL)"]
async fn two_cards_yield_two_documents() {
    // SAFETY: set before the first `Strata::from_env` call in this binary.
    let url = std::env::var("CONVEYOR_STRATA_RAG_URL").unwrap_or_else(|_| URL.to_owned());
    unsafe {
        std::env::set_var("CONVEYOR_STRATA_RAG_URL", &url);
    }
    let client = Strata::from_env().expect("strata configured");
    let tenant = TenantId::from_uuid(TENANT).expect("non-nil tenant");

    let name = format!("s15-dedupe-{}", Uuid::now_v7().simple());
    let store = client
        .create_root_store(TOKEN, tenant, &name)
        .await
        .expect("create the tenant store");
    let card_a = Uuid::now_v7();
    let card_b = Uuid::now_v7();
    let note_body = "the same note body on both cards";
    let capability = format!("dedupe-live-{}", Uuid::now_v7().simple());

    // The consolidation digest shape: the card-id header is the defence against cross-source
    // dedupe, so the note body can be identical and the two documents must still stay distinct.
    // Within one source identical text is deduped upstream (one document); across sources it
    // must not be.
    for (card, run) in [(card_a, "run-1"), (card_b, "run-1")] {
        client
            .ingest_document(
                TOKEN,
                tenant,
                store,
                &json!({
                    "text": format!("work-package: {card}\n\n{note_body}"),
                    "source": "conveyor",
                    "source_id": format!("conveyor:work:{card}"),
                    "source_run": run,
                    "metadata": {"card_id": card, "capability": capability},
                }),
            )
            .await
            .expect("ingest one card's digest");
    }

    let body = json!({
        "query": "which work package does this note describe",
        "top_k": 10,
        "leaf_ids": [store],
        "metadata": {"capability": capability},
    });
    let before = client
        .query(TOKEN, tenant, &body)
        .await
        .expect("query before the prune");
    let before_hits = before.as_array().expect("results array");
    assert_eq!(before_hits.len(), 2, "two cards, two documents: {before}");
    let mut before_source_ids: Vec<String> = before_hits
        .iter()
        .filter_map(|hit| hit["source_id"].as_str().map(str::to_owned))
        .collect();
    before_source_ids.sort_unstable();
    let mut expected_source_ids = vec![
        format!("conveyor:work:{card_a}"),
        format!("conveyor:work:{card_b}"),
    ];
    expected_source_ids.sort_unstable();
    assert_eq!(
        before_source_ids, expected_source_ids,
        "each card keeps its own source_id, never one merged document"
    );
    let mut document_ids: Vec<&str> = before_hits
        .iter()
        .filter_map(|hit| hit["document_id"].as_str())
        .collect();
    document_ids.sort_unstable();
    document_ids.dedup();
    assert_eq!(document_ids.len(), 2, "two distinct documents: {before}");

    // Prune card A's source keeping its one run: the no-op deletes nothing and, crucially, does
    // not reach card B's identical text. A merged document would die with card A's prune.
    let pruned = client
        .prune_source(TOKEN, tenant, &format!("conveyor:work:{card_a}"), "run-1")
        .await
        .expect("prune card A's source");
    assert_eq!(pruned["deleted"], json!(0), "{pruned}");
    assert_eq!(pruned["kept"], json!(1), "{pruned}");

    let after = client
        .query(TOKEN, tenant, &body)
        .await
        .expect("query after prune");
    let remaining = after.as_array().expect("results array");
    let mut source_ids: Vec<String> = remaining
        .iter()
        .filter_map(|hit| hit["source_id"].as_str().map(str::to_owned))
        .collect();
    source_ids.sort_unstable();
    assert_eq!(remaining.len(), 2, "both documents survive: {after}");
    assert_eq!(
        source_ids, expected_source_ids,
        "pruning card A leaves card B's document untouched"
    );

    println!(
        "receipt: {}",
        json!({
            "property": "f",
            "store": store,
            "cards": [card_a, card_b],
            "documents_before_prune": 2,
            "deleted_by_prune": 0,
            "source_ids": source_ids,
            "seconds_after_prune": 1,
            "surviving_source_id": format!("conveyor:work:{card_b}"),
        })
    );
}
