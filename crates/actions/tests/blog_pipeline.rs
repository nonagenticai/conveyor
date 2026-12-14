//! S2 (#2574) — beat slices from the merged dossier: one stored slice per beat, returned as the
//! map `blog.framings_plan` requires (`beat_slices`), together with the merged dossier and the
//! approved outline so this action can be the research child's final hand-off node.
//!
//! The scenarios are [`beat_slices_partition_one_slice_per_beat`],
//! [`beat_slices_refuses_a_missing_core_beat`], [`beat_slices_refuses_an_unknown_claim`],
//! [`beat_slices_refuses_a_whole_dossier_slice`], [`beat_slices_refuses_an_unknown_beat`],
//! [`beat_slices_skips_an_empty_optional_beat`],
//! [`beat_slices_accepts_the_agent_json_string`] and [`beat_slices_refuses_an_unreadable_outline`].

mod blog_support;
mod support;

use std::collections::{BTreeMap, BTreeSet};

use conveyor_actions::{ActionError, invoke, registry};
use conveyor_blog::model::Dossier;
use conveyor_blog::slice::claim_ids;
use serde_json::{Value, json};
use uuid::Uuid;

/// A merged dossier: its stored document id, the sha256 of its canonical bytes, and the stable ids
/// its claims carry, in document order.
struct Merged {
    document_id: String,
    sha256: String,
    claim_ids: Vec<String>,
}

/// Merge a dossier fixture and return its identity and stable claim ids.
async fn merge(pg: &support::Pg, seeded: &support::Seeded, toml: &str) -> Merged {
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "blog.dossier_merge",
            seeded.user_id,
            json!({ "documents": [{ "toml": toml }] }),
        ),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "blog.dossier_merge refused: {} — {}",
            error.code, error.detail
        )
    });
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    let document_id = outcome.body["output"]["dossier"]["document_id"]
        .as_str()
        .expect("the merged dossier id")
        .to_owned();
    let sha256 = outcome.body["output"]["dossier"]["sha256"]
        .as_str()
        .expect("the merged dossier sha256")
        .to_owned();
    let merged_toml = outcome.body["output"]["dossier"]["toml"]
        .as_str()
        .expect("the merged dossier toml");
    let dossier = Dossier::parse_toml(merged_toml).expect("the merged dossier parses");
    Merged {
        document_id,
        sha256,
        claim_ids: claim_ids(&dossier),
    }
}

/// Invoke `blog.beat_slices`; a successful write is a `201`.
async fn beat_slices(
    pg: &support::Pg,
    seeded: &support::Seeded,
    dossier: &str,
    outline_result: Value,
) -> Result<Value, ActionError> {
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "blog.beat_slices",
            seeded.user_id,
            json!({
                "dossier": { "document_id": dossier },
                "outline_result": outline_result,
            }),
        ),
    )
    .await?;
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    Ok(outcome.body)
}

/// The object form of the outline agent's return.
fn outline_result(beat_claims: &BTreeMap<String, Vec<String>>) -> Value {
    json!({ "outline": OUTLINE, "beat_claims": beat_claims })
}

/// Read a stored slice document's body and parse it back into a dossier.
async fn stored_slice(pg: &support::Pg, tenant: Uuid, id: &str) -> Dossier {
    let uuid = Uuid::parse_str(id).unwrap_or_else(|error| panic!("stored id {id:?}: {error}"));
    let body: Option<String> =
        sqlx::query_scalar("SELECT body FROM document WHERE tenant_id = $1 AND id = $2")
            .bind(tenant)
            .bind(uuid)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the stored slice document");
    Dossier::parse_toml(&body.expect("the slice document carries a body"))
        .expect("the stored slice parses")
}

/// Count this tenant's stored blog-dossier documents. A refused call must add none.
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

/// Five distinct source claims and one open question, so a beat's slice is always a strict subset.
const DOSSIER: &str = r#"
[meta]
slug = "beat-slices"
title = "Beat slices"

[[source]]
id = "msp-5"

[[source.claim]]
text = "A bounded queue sets the pace of the whole line."
chapters = "ch. 4"

[[source.claim]]
text = "Throughput is set by the slowest station."
chapters = "ch. 5"

[[source.claim]]
text = "A named boundary keeps the analogy honest."
chapters = "ch. 6"

[[source.claim]]
text = "The mechanism is visible in the code path."
chapters = "ch. 7"

[[source.claim]]
text = "One observation would falsify the claim."
chapters = "ch. 8"

[[open_question]]
text = "Does the bounded queue hold under load?"
"#;

const OPEN_QUESTION: &str = "Does the bounded queue hold under load?";
const OUTLINE: &str = "Claim, then the classical account, the transfer boundary.";

/// Four core beats plus one optional beat, each carrying exactly one distinct claim.
fn partition(ids: &[String]) -> BTreeMap<String, Vec<String>> {
    let mut map = BTreeMap::new();
    map.insert("claim".to_owned(), vec![ids[0].clone()]);
    map.insert("classical".to_owned(), vec![ids[1].clone()]);
    map.insert("transfer".to_owned(), vec![ids[2].clone()]);
    map.insert("mechanism".to_owned(), vec![ids[3].clone()]);
    map.insert("frontier".to_owned(), vec![ids[4].clone()]);
    map
}

/// `@verify=P4.2` — one stored slice per beat, each carrying only its beat's claim ids, with the
/// frontier slice carrying the dossier's open question. The output carries the merged dossier and
/// the outline for the parent's last-step hand-off; a second call returns the same slice ids and
/// the same dossier document id.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn beat_slices_partition_one_slice_per_beat() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-beat-slices", "alice", "Alice").await;
    let merged = merge(&pg, &seeded, DOSSIER).await;
    assert_eq!(
        merged.claim_ids.len(),
        5,
        "the fixture carries five distinct claims"
    );

    let beat_claims = partition(&merged.claim_ids);
    let first = beat_slices(
        &pg,
        &seeded,
        &merged.document_id,
        outline_result(&beat_claims),
    )
    .await
    .expect("the partition slices");
    let slices = first["output"]["beat_slices"]
        .as_object()
        .expect("the output carries a beat→slice map");
    let beats: Vec<&str> = slices.keys().map(String::as_str).collect();
    assert_eq!(
        beats,
        vec!["claim", "classical", "frontier", "mechanism", "transfer"],
        "the map is in deterministic BTree order"
    );
    assert_eq!(slices.len(), 5, "one stored slice per beat");
    let slice_ids: BTreeSet<&str> = slices
        .values()
        .map(|value| value.as_str().expect("a slice id per beat"))
        .collect();
    assert_eq!(
        slice_ids.len(),
        slices.len(),
        "each beat's slice is its own document, so the slice ids are distinct"
    );

    // The hand-off payload: the same merged dossier the slice was drawn from, and the outline.
    assert_eq!(
        first["output"]["dossier"]["document_id"],
        json!(merged.document_id),
        "the output carries the merged dossier id"
    );
    assert_eq!(
        first["output"]["dossier"]["sha256"],
        json!(merged.sha256),
        "the output carries the merged dossier's canonical sha256"
    );
    assert_eq!(
        first["output"]["outline"],
        json!(OUTLINE),
        "the approved outline is echoed"
    );
    let carried_claims = first["output"]["claim_ids"]
        .as_object()
        .expect("the output carries the beat→claim map");
    for (beat, ids) in &beat_claims {
        assert_eq!(
            carried_claims[beat.as_str()],
            json!(ids),
            "the output carries {beat}'s claim ids"
        );
    }

    for (beat, ids) in &beat_claims {
        let slice_id = slices[beat.as_str()].as_str().expect("a slice id per beat");
        let slice = stored_slice(&pg, seeded.tenant_id, slice_id).await;
        assert_eq!(
            claim_ids(&slice),
            *ids,
            "{beat} slice carries only its beat's claim ids"
        );
        if beat == "frontier" {
            let questions = &slice.open_question;
            assert_eq!(
                questions.len(),
                1,
                "the frontier slice carries the dossier's open question"
            );
            assert_eq!(questions[0].text, OPEN_QUESTION);
        } else {
            assert!(
                slice.open_question.is_empty(),
                "{beat} slice carries no open questions"
            );
        }
    }

    let second = beat_slices(
        &pg,
        &seeded,
        &merged.document_id,
        outline_result(&beat_claims),
    )
    .await
    .expect("a second call is idempotent");
    assert_eq!(
        second["output"]["beat_slices"], first["output"]["beat_slices"],
        "a second call returns the same slice ids"
    );
    assert_eq!(
        second["output"]["dossier"]["document_id"], first["output"]["dossier"]["document_id"],
        "a second call returns the same dossier document id"
    );
}

/// `@verify=P4.2` — the model's JSON text for the outline result is accepted exactly as the
/// object form is: the real caller passes `{{nodes.outline.output.output}}`, a string.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn beat_slices_accepts_the_agent_json_string() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-beat-text", "alice", "Alice").await;
    let merged = merge(&pg, &seeded, DOSSIER).await;
    let beat_claims = partition(&merged.claim_ids);

    let from_object = beat_slices(
        &pg,
        &seeded,
        &merged.document_id,
        outline_result(&beat_claims),
    )
    .await
    .expect("the object form slices");
    let text = serde_json::to_string(&outline_result(&beat_claims)).expect("the JSON text");
    let from_text = beat_slices(&pg, &seeded, &merged.document_id, json!(text))
        .await
        .expect("the JSON-string form slices");
    assert_eq!(
        from_text["output"], from_object["output"],
        "the string and object forms produce the same hand-off"
    );
}

/// `@verify=P4.2` — a value that is neither the outline object nor JSON text for it is refused
/// `outline_unreadable` with the parse error in the detail.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn beat_slices_refuses_an_unreadable_outline() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-beat-unreadable", "alice", "Alice").await;
    let merged = merge(&pg, &seeded, DOSSIER).await;
    let before = dossier_documents(&pg, seeded.tenant_id).await;

    let refused = beat_slices(
        &pg,
        &seeded,
        &merged.document_id,
        json!("the outline agent returned prose, not JSON"),
    )
    .await
    .expect_err("unreadable outline text is refused");
    assert_eq!(
        refused.code, "outline_unreadable",
        "the refusal is typed: {} — {}",
        refused.code, refused.detail
    );
    assert_eq!(
        dossier_documents(&pg, seeded.tenant_id).await,
        before,
        "a refused call writes no slice document"
    );
}

/// `@verify=P4.2` — a core beat that is absent, or present with no claim ids, is refused
/// `missing_core_beat` and no slice is written.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn beat_slices_refuses_a_missing_core_beat() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-beat-missing", "alice", "Alice").await;
    let merged = merge(&pg, &seeded, DOSSIER).await;
    let before = dossier_documents(&pg, seeded.tenant_id).await;

    let mut absent = partition(&merged.claim_ids);
    absent.remove("frontier");
    let refused = beat_slices(&pg, &seeded, &merged.document_id, outline_result(&absent))
        .await
        .expect_err("an absent core beat is refused");
    assert_eq!(
        refused.code, "missing_core_beat",
        "the refusal is typed: {} — {}",
        refused.code, refused.detail
    );
    assert_eq!(
        dossier_documents(&pg, seeded.tenant_id).await,
        before,
        "an absent core beat writes no slice document"
    );

    let mut empty = partition(&merged.claim_ids);
    empty.insert("mechanism".to_owned(), Vec::new());
    let refused = beat_slices(&pg, &seeded, &merged.document_id, outline_result(&empty))
        .await
        .expect_err("an empty core beat is refused");
    assert_eq!(
        refused.code, "missing_core_beat",
        "the refusal is typed: {} — {}",
        refused.code, refused.detail
    );
    assert_eq!(
        dossier_documents(&pg, seeded.tenant_id).await,
        before,
        "an empty core beat writes no slice document"
    );
}

/// `@verify=P4.2` — a beat outside `DRAFT_BEATS` is refused `unknown_beat` and writes no slice.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn beat_slices_refuses_an_unknown_beat() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-beat-unknown-beat", "alice", "Alice").await;
    let merged = merge(&pg, &seeded, DOSSIER).await;
    let before = dossier_documents(&pg, seeded.tenant_id).await;

    let mut beat_claims = partition(&merged.claim_ids);
    beat_claims.insert("prologue".to_owned(), vec![merged.claim_ids[0].clone()]);
    let refused = beat_slices(
        &pg,
        &seeded,
        &merged.document_id,
        outline_result(&beat_claims),
    )
    .await
    .expect_err("an unknown beat is refused");
    assert_eq!(
        refused.code, "unknown_beat",
        "the refusal is typed: {} — {}",
        refused.code, refused.detail
    );
    assert_eq!(
        dossier_documents(&pg, seeded.tenant_id).await,
        before,
        "an unknown beat writes no slice document"
    );
}

/// `@verify=P4.2` — an optional beat present with an empty id list is skipped while the four core
/// beats are sliced, so no slice document exists for the empty beat.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn beat_slices_skips_an_empty_optional_beat() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-beat-empty-optional", "alice", "Alice").await;
    let merged = merge(&pg, &seeded, DOSSIER).await;

    let mut beat_claims = partition(&merged.claim_ids);
    beat_claims.insert("action".to_owned(), Vec::new());
    let outcome = beat_slices(
        &pg,
        &seeded,
        &merged.document_id,
        outline_result(&beat_claims),
    )
    .await
    .expect("the empty optional beat is skipped, not refused");
    let slices = outcome["output"]["beat_slices"]
        .as_object()
        .expect("the output carries a beat→slice map");
    let beats: Vec<&str> = slices.keys().map(String::as_str).collect();
    assert_eq!(
        beats,
        vec!["claim", "classical", "frontier", "mechanism", "transfer"],
        "the empty optional beat is skipped while the core beats are sliced"
    );
    assert!(
        !slices.contains_key("action"),
        "no slice document is stored for the empty optional beat"
    );
    let carried_claims = outcome["output"]["claim_ids"]
        .as_object()
        .expect("the output carries the beat→claim map");
    assert!(
        !carried_claims.contains_key("action"),
        "the skipped beat carries no claim ids"
    );
    for beat in conveyor_workflow::blog::CORE_BEATS {
        assert!(
            slices.contains_key(beat),
            "the core beat {beat} is still sliced"
        );
    }
}

/// `@verify=B05.4` — a malformed draft is refused by `blog.check_shape` with status 422 and the
/// stable code `shape_invalid` (a draft that parses but breaks the seven-section shape rules).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn check_shape_refuses_a_malformed_draft_with_422_shape_invalid() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-check-shape", "alice", "Alice").await;

    // A draft that parses as ArticleDraft but puts the claim beat last and omits the classical
    // beat: the shape guard reports `ok: false` and the action refuses `shape_invalid`.
    let malformed = json!({
        "sections": [
            {"id": "transfer", "text": "The boundary is named."},
            {"id": "claim", "text": "The goal is throughput, not local efficiency."},
            {"id": "mechanism", "text": "A bounded queue sets the pace."},
            {"id": "evidence", "text": "Evidence."},
            {"id": "frontier", "text": "A falsifier."},
            {"id": "action", "text": "Measure the queue."}
        ],
        "questions": [
            {"question": "Q1?", "answer": "A1."},
            {"question": "Q2?", "answer": "A2."},
            {"question": "Q3?", "answer": "A3."}
        ]
    });
    let refused = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "blog.check_shape",
            seeded.user_id,
            json!({
                "draft": malformed,
                "manifest_claim": "The goal is throughput, not local efficiency."
            }),
        ),
    )
    .await
    .expect_err("a malformed draft is refused by blog.check_shape");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(
        refused.code, "shape_invalid",
        "the refusal is typed: {} — {}",
        refused.code, refused.detail
    );
    assert!(
        refused.detail.contains("\"ok\":false"),
        "the detail carries the serialized shape report: {}",
        refused.detail
    );
}

/// `@verify=P4.2` — a claim id the dossier does not carry is refused `slice_unknown_claim`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn beat_slices_refuses_an_unknown_claim() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-beat-unknown", "alice", "Alice").await;
    let merged = merge(&pg, &seeded, DOSSIER).await;
    let before = dossier_documents(&pg, seeded.tenant_id).await;

    let mut beat_claims = partition(&merged.claim_ids);
    beat_claims.insert("classical".to_owned(), vec!["c-does-not-exist".to_owned()]);
    let refused = beat_slices(
        &pg,
        &seeded,
        &merged.document_id,
        outline_result(&beat_claims),
    )
    .await
    .expect_err("an unknown claim id is refused");
    assert_eq!(
        refused.code, "slice_unknown_claim",
        "the refusal is typed: {} — {}",
        refused.code, refused.detail
    );
    assert_eq!(
        dossier_documents(&pg, seeded.tenant_id).await,
        before,
        "an unknown claim id writes no slice document"
    );
}

/// `@verify=P4.2` — a beat whose ids cover every claim in the dossier is refused
/// `slice_covers_whole_dossier`: a beat slice is a strict subset, never the whole dossier.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn beat_slices_refuses_a_whole_dossier_slice() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-beat-whole", "alice", "Alice").await;
    let merged = merge(&pg, &seeded, DOSSIER).await;
    let before = dossier_documents(&pg, seeded.tenant_id).await;

    let mut beat_claims = partition(&merged.claim_ids);
    // The claim beat lists every claim the dossier carries.
    beat_claims.insert("claim".to_owned(), merged.claim_ids.clone());
    let refused = beat_slices(
        &pg,
        &seeded,
        &merged.document_id,
        outline_result(&beat_claims),
    )
    .await
    .expect_err("a beat covering every claim is refused");
    assert_eq!(
        refused.code, "slice_covers_whole_dossier",
        "the refusal is typed: {} — {}",
        refused.code, refused.detail
    );
    assert_eq!(
        dossier_documents(&pg, seeded.tenant_id).await,
        before,
        "a whole-dossier selection writes no slice document"
    );
}
