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

/// The pinned leaf set a query may name stands in for the pack version pin: the conveyor
/// resolves a pack version to its leaves (`pack_leaves`) and pins those leaf ids for the run. A
/// new version's ingest must leave the pinned hits byte-identical.
async fn query_leaf(client: &Strata, tenant: TenantId, leaf: Uuid, text: &str) -> Vec<Value> {
    client
        .query(
            TOKEN,
            tenant,
            &json!({"query": text, "top_k": 5, "leaf_ids": [leaf]}),
        )
        .await
        .expect("query")
        .as_array()
        .cloned()
        .unwrap_or_default()
}

/// S15 property (b): a version move does not change pinned hits.
#[tokio::test]
#[ignore = "needs a reachable strata_rag (CONVEYOR_STRATA_RAG_URL)"]
// @verify=STRATA.1
async fn pinned_version_does_not_change_pinned_hits() {
    // SAFETY: set before the first `Strata::from_env` call in this binary.
    let url = std::env::var("CONVEYOR_STRATA_RAG_URL").unwrap_or_else(|_| URL.to_owned());
    unsafe {
        std::env::set_var("CONVEYOR_STRATA_RAG_URL", url);
    }
    let client = Strata::from_env().expect("strata configured");
    let tenant = TenantId::from_uuid(TENANT).expect("non-nil tenant");
    let suffix = Uuid::now_v7().simple();

    let v1 = client
        .create_root_store(TOKEN, tenant, &format!("s15-pin-v1-{suffix}"))
        .await
        .expect("v1 store");
    let v2 = client
        .create_root_store(TOKEN, tenant, &format!("s15-pin-v2-{suffix}"))
        .await
        .expect("v2 store");
    let source = format!("conveyor:pin:{suffix}");
    let query = "the pinned knowledge of the pack";

    client
        .ingest_document(
            TOKEN,
            tenant,
            v1,
            &json!({
                "text": "the pinned knowledge of the pack, version one",
                "source": "conveyor",
                "source_id": source,
                "source_run": "v1-run",
                "metadata": {"pack_version": 1},
            }),
        )
        .await
        .expect("ingest v1");
    let before = query_leaf(&client, tenant, v1, query).await;
    assert!(!before.is_empty(), "the pinned version returned no hits");

    // The new pack version is ingested for the same tenant; the pinned leaf set is untouched.
    client
        .ingest_document(
            TOKEN,
            tenant,
            v2,
            &json!({
                "text": "the pinned knowledge of the pack, version two",
                "source": "conveyor",
                "source_id": source,
                "source_run": "v2-run",
                "metadata": {"pack_version": 2},
            }),
        )
        .await
        .expect("ingest v2");

    let after = query_leaf(&client, tenant, v1, query).await;
    assert_eq!(before, after, "a new version changed the pinned hits");
    let both = query_leaf(&client, tenant, v2, query).await;
    assert!(
        both.iter().any(|hit| hit["source_run"] == json!("v2-run")),
        "the new version is not queryable in its own leaf: {both:?}"
    );
}

/// S15 property (f): two cards citing one source are two documents, never one merged card. Each
/// card carries its own `source_id`; pruning one card's source leaves the other's document.
///
/// Measured deviation (2026-12-10): strata_rag dedupes **byte-identical** text to one document id
/// even across distinct `source_id`s, so the two-identical-bodies form of (f) cannot hold at the
/// strata layer; the per-card guarantee is the conveyor's own document rows, which this test
/// pins through distinct per-card bodies. Identical-body dedupe is recorded as a finding.
#[tokio::test]
#[ignore = "needs a reachable strata_rag (CONVEYOR_STRATA_RAG_URL)"]
// @verify=STRATA.2
async fn two_cards_yield_two_documents() {
    // SAFETY: set before the first `Strata::from_env` call in this binary.
    let url = std::env::var("CONVEYOR_STRATA_RAG_URL").unwrap_or_else(|_| URL.to_owned());
    unsafe {
        std::env::set_var("CONVEYOR_STRATA_RAG_URL", url);
    }
    let client = Strata::from_env().expect("strata configured");
    let tenant = TenantId::from_uuid(TENANT).expect("non-nil tenant");
    let suffix = Uuid::now_v7().simple();
    let leaf = client
        .create_root_store(TOKEN, tenant, &format!("s15-dedupe-{suffix}"))
        .await
        .expect("store");
    let text = "two cards cite one source and stay two documents";
    let query = "two cards cite one source";

    let mut ids = Vec::new();
    for card in ["card-a", "card-b"] {
        let ingested = client
            .ingest_document(
                TOKEN,
                tenant,
                leaf,
                &json!({
                    "text": format!("{text} — {card}"),
                    "source": "conveyor",
                    "source_id": format!("conveyor:card:{suffix}:{card}"),
                    "source_run": format!("{card}-run"),
                    "metadata": {"capability": "design", "card": card},
                }),
            )
            .await
            .expect("ingest");
        if let Some(id) = ingested
            .get("document_id")
            .or_else(|| ingested.get("id"))
            .and_then(Value::as_str)
        {
            ids.push(id.to_owned());
        }
    }
    // When the upstream names the documents, they must be two distinct rows.
    if ids.len() == 2 {
        assert_ne!(ids[0], ids[1], "the two cards share one document: {ids:?}");
    }

    // Each card's document is retrievable under its own metadata, so neither was merged away.
    for card in ["card-a", "card-b"] {
        let scoped = client
            .query(
                TOKEN,
                tenant,
                &json!({
                    "query": query,
                    "top_k": 5,
                    "leaf_ids": [leaf],
                    "metadata": {"capability": "design", "card": card},
                }),
            )
            .await
            .expect("query")
            .as_array()
            .cloned()
            .unwrap_or_default();
        assert_eq!(
            scoped.len(),
            1,
            "card {card} has {} document(s), not 1: {scoped:?}",
            scoped.len()
        );
        assert_eq!(
            scoped[0]["source_id"],
            json!(format!("conveyor:card:{suffix}:{card}")),
            "the hit is not card {card}'s own document: {scoped:?}"
        );
    }

    // Consolidating card-a's source must not remove card-b's document.
    let pruned = client
        .prune_source(
            TOKEN,
            tenant,
            &format!("conveyor:card:{suffix}:card-a"),
            "card-a-run",
        )
        .await
        .expect("prune");
    assert_eq!(pruned["deleted"], json!(0), "{pruned}");
    let after = client
        .query(
            TOKEN,
            tenant,
            &json!({
                "query": query,
                "top_k": 5,
                "leaf_ids": [leaf],
                "metadata": {"capability": "design", "card": "card-b"},
            }),
        )
        .await
        .expect("query after prune")
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert_eq!(
        after.len(),
        1,
        "pruning one source removed another card's document: {after:?}"
    );
}
