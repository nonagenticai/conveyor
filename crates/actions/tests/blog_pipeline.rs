//! S2 (#2574) — beat slices from the merged dossier: one stored slice per beat, returned as the
//! map `blog.framings_plan` requires (`beat_slices`), together with the merged dossier and the
//! approved outline so this action can be the research child's final hand-off node.
//!
//! The scenarios are [`beat_slices_partition_one_slice_per_beat`],
//! [`beat_slices_refuses_a_missing_core_beat`], [`beat_slices_refuses_an_unknown_claim`],
//! [`beat_slices_refuses_a_whole_dossier_slice`], [`beat_slices_refuses_an_unknown_beat`],
//! [`beat_slices_derives_an_empty_optional_beat`],
//! [`beat_slices_accepts_the_agent_json_string`] and [`beat_slices_refuses_an_unreadable_outline`].

use crate::blog_support;
use crate::support;

use crate::blog_claim;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use base64::Engine as _;
use conveyor_actions::process::step::execute_step;
use conveyor_actions::workflow::node::execute_node;
use conveyor_actions::{ActionError, invoke, invoke_with_build, registry};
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

/// Invoke `blog.beat_slices` with the pinned vocabulary supplied to the outline boundary.
async fn beat_slices_with_vocabulary(
    pg: &support::Pg,
    seeded: &support::Seeded,
    dossier: &str,
    outline_result: Value,
    vocabulary: Value,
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
                "vocabulary": vocabulary,
            }),
        ),
    )
    .await?;
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    Ok(outcome.body)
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
        vec![
            "action",
            "claim",
            "classical",
            "evidence",
            "frontier",
            "mechanism",
            "transfer"
        ],
        "the map is in deterministic BTree order and carries all seven DRAFT_BEATS"
    );
    assert_eq!(slices.len(), 7, "one stored slice per DRAFT_BEATS beat");
    let slice_ids: BTreeSet<&str> = slices
        .values()
        .map(|value| value.as_str().expect("a slice id per beat"))
        .collect();
    assert_eq!(
        slice_ids.len(),
        5,
        "each distinct claim selection is one content-addressed slice document"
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

/// `@verify=BLR.3` — the action model-output parsers use the shared strict extractor: fenced
/// `json`/unlabelled outline blocks and prose around an object with an incidental citation parse
/// exactly as the object does; malformed and non-object text still refuses `outline_unreadable`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn model_output_parsers_accept_fenced_and_prose_json() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-beat-model-output", "alice", "Alice").await;
    let merged = merge(&pg, &seeded, DOSSIER).await;
    let beat_claims = partition(&merged.claim_ids);
    let object = beat_slices(
        &pg,
        &seeded,
        &merged.document_id,
        outline_result(&beat_claims),
    )
    .await
    .expect("the object form slices");
    let text = serde_json::to_string(&outline_result(&beat_claims)).expect("outline JSON");

    for wrapped in [
        format!("```json\n{text}\n```"),
        format!("Here is the outline:\n```\n{text}\n```\nDone."),
        format!("As shown in [1], the outline is {text}."),
    ] {
        let parsed = beat_slices(&pg, &seeded, &merged.document_id, json!(wrapped))
            .await
            .unwrap_or_else(|error| panic!("wrapped outline refused: {error:?}"));
        assert_eq!(
            parsed["output"], object["output"],
            "wrapped form produces the same hand-off: {wrapped}"
        );
    }

    for bad in [
        json!("the outline agent returned prose, not JSON"),
        json!("```json\n[\"not\", \"an\", \"object\"]\n```"),
        json!("42"),
    ] {
        let refused = beat_slices(&pg, &seeded, &merged.document_id, bad.clone())
            .await
            .expect_err("invalid or non-object outline text refuses");
        assert_eq!(
            refused.code, "outline_unreadable",
            "bad outline {bad}: {refused:?}"
        );
    }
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
/// `missing_core_beat` and no slice is written when the outline prose is blank (nothing usable
/// to derive from).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn beat_slices_refuses_a_missing_core_beat() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-beat-missing", "alice", "Alice").await;
    let merged = merge(&pg, &seeded, DOSSIER).await;
    let before = dossier_documents(&pg, seeded.tenant_id).await;

    let mut absent = partition(&merged.claim_ids);
    absent.remove("frontier");
    let blank_absent = json!({ "outline": "  ", "beat_claims": absent });
    let refused = beat_slices(&pg, &seeded, &merged.document_id, blank_absent)
        .await
        .expect_err("an absent core beat with a blank outline is refused");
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
    let blank_empty = json!({ "outline": "", "beat_claims": empty });
    let refused = beat_slices(&pg, &seeded, &merged.document_id, blank_empty)
        .await
        .expect_err("an empty core beat with a blank outline is refused");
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

/// `@verify=BRO.1` — a complete model beat map slices unchanged: no core beat is invented or
/// altered when the four core beats already carry claim ids.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn beat_slices_preserves_complete_beat_map() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-bro-complete", "alice", "Alice").await;
    let merged = merge(&pg, &seeded, DOSSIER).await;
    let beat_claims = partition(&merged.claim_ids);

    let outcome = beat_slices(
        &pg,
        &seeded,
        &merged.document_id,
        outline_result(&beat_claims),
    )
    .await
    .expect("a complete beat map slices");
    let carried = outcome["output"]["claim_ids"]
        .as_object()
        .expect("the hand-off carries claim ids");
    let carried: BTreeMap<String, Vec<String>> = carried
        .iter()
        .map(|(beat, ids)| {
            (
                beat.clone(),
                serde_json::from_value(ids.clone()).expect("claim id list"),
            )
        })
        .collect();
    for beat in conveyor_workflow::blog::DRAFT_BEATS {
        assert!(
            carried.contains_key(beat),
            "every DRAFT_BEATS beat has a slice: {beat} missing from {carried:?}"
        );
    }
    for (beat, ids) in &beat_claims {
        assert_eq!(
            carried.get(beat),
            Some(ids),
            "the complete beat map's {beat} entry is preserved with no invented core entries"
        );
    }
    for beat in ["evidence", "action"] {
        assert!(
            carried.get(beat).is_some_and(|ids| !ids.is_empty()),
            "the omitted optional beat {beat} is derived from the dossier: {carried:?}"
        );
    }
}

/// `@verify=BRO.2` — the live failure shape (beat_claims only classical, mechanism and frontier)
/// derives `claim` and `transfer` from unused dossier claim ids and stores every core slice.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn beat_slices_derives_missing_core_beats() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-bro-derive", "alice", "Alice").await;
    let merged = merge(&pg, &seeded, DOSSIER).await;
    let ids = &merged.claim_ids;
    assert_eq!(ids.len(), 5, "the fixture carries five claims");

    let mut beat_claims = BTreeMap::new();
    beat_claims.insert("classical".to_owned(), vec![ids[1].clone()]);
    beat_claims.insert("mechanism".to_owned(), vec![ids[3].clone()]);
    beat_claims.insert("frontier".to_owned(), vec![ids[4].clone()]);
    let outcome = beat_slices(
        &pg,
        &seeded,
        &merged.document_id,
        outline_result(&beat_claims),
    )
    .await
    .expect("a usable outline with missing core beats is repaired");
    let slices = outcome["output"]["beat_slices"]
        .as_object()
        .expect("the output carries beat slices");
    for beat in conveyor_workflow::blog::CORE_BEATS {
        assert!(
            slices.contains_key(beat),
            "the derived core beat {beat} has a stored slice"
        );
    }
    let carried = outcome["output"]["claim_ids"]
        .as_object()
        .expect("the output carries claim ids");
    assert_eq!(
        carried["claim"],
        json!([ids[0].clone()]),
        "claim derives the first unused dossier claim id"
    );
    assert_eq!(
        carried["transfer"],
        json!([ids[2].clone()]),
        "transfer derives the next unused dossier claim id"
    );
    assert_eq!(
        carried["classical"],
        json!([ids[1].clone()]),
        "the model's classical beat is preserved"
    );
    assert_eq!(
        carried["mechanism"],
        json!([ids[3].clone()]),
        "the model's mechanism beat is preserved"
    );
    assert_eq!(
        carried["frontier"],
        json!([ids[4].clone()]),
        "the model's frontier beat is preserved"
    );
}

/// `@verify=BRO.3` — a genuinely unusable outline (blank prose with missing/empty core beats)
/// still refuses `missing_core_beat` and writes no slice document.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn beat_slices_refuses_unusable_outline() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-bro-unusable", "alice", "Alice").await;
    let merged = merge(&pg, &seeded, DOSSIER).await;
    let before = dossier_documents(&pg, seeded.tenant_id).await;

    let first_claim = merged.claim_ids[0].clone();
    for bad in [
        json!({ "outline": "   ", "beat_claims": { "classical": [first_claim.clone()] } }),
        json!({ "outline": "", "beat_claims": {} }),
    ] {
        let refused = beat_slices(&pg, &seeded, &merged.document_id, bad.clone())
            .await
            .expect_err("an unusable outline is refused");
        assert_eq!(
            refused.code, "missing_core_beat",
            "bad outline {bad}: {} — {}",
            refused.code, refused.detail
        );
    }
    assert_eq!(
        dossier_documents(&pg, seeded.tenant_id).await,
        before,
        "a refused unusable outline writes no slice document"
    );
}

/// `@verify=BRO.9` — `blog.beat_slices` normalizes the live model manifest ids against the
/// pinned vocabulary (`visual-management, ai-orchestration, lean-principles` -> allowed topics,
/// invalid evidence -> `hypothesis`, invalid roles dropped/relevances repaired), the compose
/// action renders the exact allowed-id guidance, and `blog.contract_build` accepts the normalized
/// manifest.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn beat_slices_normalizes_model_manifest_to_vocabulary() {
    let _guard = PIPELINE_SERIAL.lock().await;
    let fixture = pipeline_fixture("dev-bro-vocab").await;
    let vocabulary = contract_vocabulary(&fixture).await;
    let merged = merge(&fixture.pg, &fixture.seeded, DOSSIER).await;
    let beat_claims = partition(&merged.claim_ids);
    let mut result = outline_result(&beat_claims);
    result["manifest"] = json!({
        "title": "A bounded queue sets the pace",
        "description": LIVE_NORMALIZED_DESCRIPTION,
        "roles": "invented-role:primary, principal-admin:primary, principal-member:unknown",
        "topics": "visual-management, ai-orchestration, lean-principles",
        "evidence": "strong",
        "share_text": "A bounded queue sets the pace of the whole line and bounds the work in flight. #throughput"
    });
    let outcome = beat_slices_with_vocabulary(
        &fixture.pg,
        &fixture.seeded,
        &merged.document_id,
        result,
        vocabulary.clone(),
    )
    .await
    .expect("the model manifest is normalized against the vocabulary");
    let manifest = outcome["output"]["manifest"].clone();
    assert_eq!(
        manifest["topics"],
        json!("visual-management, ai-inference"),
        "the live invented topics are mapped/filled to allowed ids: {manifest}"
    );
    assert_eq!(
        manifest["evidence"],
        json!("hypothesis"),
        "an unresolvable evidence guess falls back conservatively: {manifest}"
    );
    assert_eq!(
        manifest["roles"],
        json!("principal-admin:primary, principal-member:context"),
        "invalid roles are dropped and an unknown relevance is repaired to context: {manifest}"
    );

    let composed = invoke(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request(
            "blog.research_compose",
            fixture.seeded.user_id,
            json!({"items": [], "vocabulary": vocabulary.clone()}),
        ),
    )
    .await
    .expect("compose renders the outline vocabulary guidance");
    assert_eq!(composed.status, 200, "{}", composed.body);
    let guidance = composed.body["output"]["outline_vocabulary"]
        .as_str()
        .expect("compose returns scalar guidance");
    assert!(
        guidance.contains("Allowed taxonomy topics (choose 2-5 exact ids):")
            && guidance.contains("throughput")
            && guidance.contains("principal-admin")
            && guidance.contains("Allowed audience ids:"),
        "compose renders the exact allowed ids: {guidance}"
    );

    let build_input = json!({
        "vocabulary": vocabulary,
        "manifest": manifest,
        "slug": "bounded-queue",
        "claim": PIPELINE_CLAIM,
        "series": "research",
        "audience": "leader",
        "rqs": ["RQ-1:supports"],
        "sources": ["goldratt-goal"],
        "published": PIPELINE_PUBLISHED,
        "updated": PIPELINE_PUBLISHED,
    });
    let built = invoke(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request("blog.contract_build", fixture.seeded.user_id, build_input),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "the normalized manifest must build a contract: {} — {}",
            error.code, error.detail
        )
    });
    assert_eq!(built.status, 200, "{}", built.body);
    assert_eq!(
        built.body["output"]["topics"],
        json!("visual-management, ai-inference")
    );
    assert_eq!(built.body["output"]["evidence"], json!("hypothesis"));
    assert_eq!(
        built.body["output"]["roles"],
        json!("principal-admin:primary, principal-member:context")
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

/// `@verify=P4.2` — an optional beat present with an empty id list is derived from the
/// dossier, so every DRAFT_BEATS beat gets a stored slice and the optional beat is never empty.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn beat_slices_derives_an_empty_optional_beat() {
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
    .expect("the empty optional beat is derived, not refused");
    let slices = outcome["output"]["beat_slices"]
        .as_object()
        .expect("the output carries a beat→slice map");
    let beats: Vec<&str> = slices.keys().map(String::as_str).collect();
    assert_eq!(
        beats,
        vec![
            "action",
            "claim",
            "classical",
            "evidence",
            "frontier",
            "mechanism",
            "transfer"
        ],
        "every DRAFT_BEATS beat is sliced, including the emptied optional beat"
    );
    assert!(
        slices.contains_key("action"),
        "a slice document is stored for the derived optional beat"
    );
    let carried_claims = outcome["output"]["claim_ids"]
        .as_object()
        .expect("the output carries the beat→claim map");
    assert!(
        carried_claims["action"]
            .as_array()
            .is_some_and(|ids| !ids.is_empty()),
        "the derived optional beat carries claim ids: {outcome}"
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

/// @verify=VCP.8 — the research hand-off exposes the dossier's capture documents with their
/// url, fetched_at, title and text_sha256 so publish carries them in the same PR.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn beat_slices_handoff_exposes_captures() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-beat-captures", "alice", "Alice").await;
    let capture_body = "# Captured page\n\nStatic text.";
    let capture_url = "https://example.test/captured-page";
    let capture_hash = conveyor_blog::sha256_hex(capture_body.as_bytes());
    let capture_id = Uuid::now_v7();
    {
        let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
            .await
            .expect("scope the capture insert");
        conveyor_store::document::create_document_tx(
            &mut tx,
            seeded.tenant,
            &conveyor_store::document::NewDocument {
                id: capture_id,
                project_id: None,
                card_id: None,
                parent_document_id: None,
                kind: "document".to_owned(),
                title: "Captured page".to_owned(),
                status: "active".to_owned(),
                object_key: None,
                content_hash: Some(capture_hash.clone()),
                body: Some(capture_body.to_owned()),
                external_ref: Some(capture_url.to_owned()),
                meta: json!({
                    "url": capture_url,
                    "fetched_at": "2026-12-17T08:58:40Z",
                    "text_sha256": capture_hash,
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
    }
    let dossier = DOSSIER.replace(
        "[[source]]\nid = \"msp-5\"\n",
        &format!(
            "[[source]]\nid = \"msp-5\"\nkind = \"secondary\"\nurl = \"{capture_url}\"\ndocument_id = \"{capture_id}\"\n"
        ),
    );
    assert!(dossier.contains(&capture_id.to_string()), "{dossier}");
    let merged = merge(&pg, &seeded, &dossier).await;
    let beat_claims = partition(&merged.claim_ids);
    let first = beat_slices(
        &pg,
        &seeded,
        &merged.document_id,
        outline_result(&beat_claims),
    )
    .await
    .expect("the partition slices");
    let captures = first["output"]["captures"]
        .as_array()
        .expect("the hand-off carries a captures array");
    assert_eq!(captures.len(), 1, "{captures:?}");
    let capture = &captures[0];
    assert_eq!(capture["document_id"], json!(capture_id.to_string()));
    assert_eq!(capture["url"], json!(capture_url));
    assert_eq!(capture["fetched_at"], json!("2026-12-17T08:58:40Z"));
    assert_eq!(capture["title"], json!("Captured page"));
    assert_eq!(
        capture["text_sha256"],
        json!(conveyor_blog::sha256_hex(capture_body.as_bytes()))
    );
}

// ── Phase 4 (#2574): the article pipeline through the real process/workflow engine ──────────

/// One serial lock for the S3b tests that drive the process/workflow engines: the fake GitHub
/// base and inference URL are process-global environment variables, so these tests must not
/// overwrite each other's stubs.
static PIPELINE_SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const PIPELINE_CLAIM: &str = "The bounded queue sets the pace of the whole line.";
const PIPELINE_SOURCE_REF: &str = "0123456789abcdef0123456789abcdef01234567";
const PIPELINE_PUBLISHED: &str = "2026-12-09";

/// The 169-character description the live B-023 outline planner returned on 2026-12-19.
const LIVE_MODEL_DESCRIPTION: &str = "Conveyor projects live AI run state onto boards with no separate presence table, but no measurement yet proves that visibility shortens feedback loops or reduces rework.";
/// The deterministic 151-character contract value the boundary produces from that description.
const LIVE_NORMALIZED_DESCRIPTION: &str = "Conveyor projects live AI run state onto boards with no separate presence table, but no measurement yet proves that visibility shortens feedback loops.";

const HOMEPAGE_TAXONOMY: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/blog/fixtures/homepage/taxonomy-pinned.json"
));
const HOMEPAGE_ROLE_MAP: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/blog/fixtures/homepage/role-map.md"
));
const HOMEPAGE_RESEARCH_QUESTIONS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/blog/fixtures/homepage/research-questions.md"
));
const HOMEPAGE_SOURCES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/blog/fixtures/homepage/sources.toml"
));
const HOMEPAGE_BUILD_PY: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/blog/fixtures/homepage/build.py"
));

/// Seed the shipped catalogue (capabilities, project types, card types, workflows and the named
/// processes, including `blog_article.article`) into a fresh tenant.
async fn seed_pipeline_catalogue(pg: &support::Pg, seeded: &support::Seeded) {
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the dev catalogue seed");
    conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the catalogue vocabulary");
    // Capabilities and project types the maps validation reads (idempotent after seed_catalogue).
    let export = conveyor_store::seed::capability_export().expect("the capability seed parses");
    for capability in export.capabilities {
        sqlx::query(
            "INSERT INTO capability (tenant_id, code, label, status)
             VALUES ($1, $2, $2, 'active')
             ON CONFLICT (tenant_id, code) DO NOTHING",
        )
        .bind(seeded.tenant_id)
        .bind(&capability.code)
        .execute(&pg.super_pool)
        .await
        .expect("seed a capability");
    }
    let raw = include_str!("../../../seed/catalogue.json");
    let document: Value = serde_json::from_str(raw).expect("seed/catalogue.json parses");
    for entry in document["entries"].as_array().expect("entries") {
        if entry["kind"] != "project_type" {
            continue;
        }
        let Some(code) = entry["code"].as_str() else {
            continue;
        };
        let label = entry["label"].as_str().unwrap_or(code);
        let phases: Vec<String> = entry["meta"]["phases"]
            .as_array()
            .map(|items| {
                items
                    .iter()
                    .filter_map(|phase| phase.as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default();
        if phases.is_empty() {
            continue;
        }
        sqlx::query(
            "INSERT INTO catalogue_entry (tenant_id, kind, code, label, meta, sort)
             VALUES ($1, 'project_type', $2, $3, $4, 0)
             ON CONFLICT (tenant_id, kind, code) DO NOTHING",
        )
        .bind(seeded.tenant_id)
        .bind(code)
        .bind(label)
        .bind(json!({ "phases": phases }))
        .execute(&pg.super_pool)
        .await
        .expect("seed a project type");
    }
    conveyor_store::process_seed::apply_all(&pg.runtime, seeded.tenant)
        .await
        .expect("apply the shipped catalogue");
}

/// Serve the five homepage vocabulary fixture files through the GitHub stub.
fn serve_vocabulary(stub: &blog_claim::BlogStub) {
    stub.set_taxonomy(HOMEPAGE_TAXONOMY);
    stub.set_file("docs/blog/role-map.md", HOMEPAGE_ROLE_MAP);
    stub.set_file(
        "docs/blog/research-questions.md",
        HOMEPAGE_RESEARCH_QUESTIONS,
    );
    stub.set_file("docs/blog/sources.toml", HOMEPAGE_SOURCES);
    stub.set_file("scripts/build.py", HOMEPAGE_BUILD_PY);
}

/// Serve the same five homepage vocabulary fixture files through the GitHub stub the process
/// actions read via `CONVEYOR_GITHUB_API_BASE`.
fn serve_github_vocabulary(github: &blog_support::GitHubStub) {
    github.set_file("docs/blog/taxonomy.json", HOMEPAGE_TAXONOMY);
    github.set_file("docs/blog/role-map.md", HOMEPAGE_ROLE_MAP);
    github.set_file(
        "docs/blog/research-questions.md",
        HOMEPAGE_RESEARCH_QUESTIONS,
    );
    github.set_file("docs/blog/sources.toml", HOMEPAGE_SOURCES);
    github.set_file("scripts/build.py", HOMEPAGE_BUILD_PY);
}

/// A local OpenAI-compatible inference stub returning production-shaped agent JSON for the blog
/// research, authoring and review nodes. Mode 1 makes every fact verifier answer `fail` so the
/// review convergence fails on the exact sentence it is given.
struct FakeInference {
    base: String,
    mode: Arc<AtomicU8>,
}

impl FakeInference {
    async fn start() -> FakeInference {
        let mode = Arc::new(AtomicU8::new(0));
        let state = mode.clone();
        let app = axum::Router::new().route(
            "/api/chat/completions",
            axum::routing::post(move |axum::Json(body): axum::Json<Value>| {
                let state = state.clone();
                async move {
                    let content = fake_inference_answer(&body, state.load(Ordering::SeqCst));
                    axum::Json(json!({
                        "id": "chatcmpl-pipeline",
                        "choices": [{
                            "index": 0,
                            "message": {"role": "assistant", "content": content},
                            "finish_reason": "stop"
                        }],
                        "usage": {"total_tokens": 12}
                    }))
                }
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the inference stub");
        let base = format!("http://{}", listener.local_addr().expect("stub address"));
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        FakeInference { base, mode }
    }

    fn set_converge_fail(&self, fail: bool) {
        self.mode.store(u8::from(fail), Ordering::SeqCst);
    }
}

fn message_text(body: &Value, role: &str) -> String {
    body["messages"]
        .as_array()
        .map(|messages| {
            messages
                .iter()
                .filter(|message| message["role"] == json!(role))
                .filter_map(|message| message["content"].as_str())
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default()
}

fn fake_inference_answer(body: &Value, mode: u8) -> String {
    let system = message_text(body, "system");
    let user = message_text(body, "user");
    if system.contains("You are a blog researcher.") {
        return research_reference(&user);
    }
    if system.contains("You are a blog outline planner.") {
        return outline_with_manifest(&user);
    }
    if system.contains("You are a blog argument writer.") {
        return argument_core(&user);
    }
    if system.contains("You are a fresh argument judge.") {
        return judgement(&user);
    }
    if system.contains("You are a blog synthesiser.") {
        return article_draft();
    }
    if system.contains("You are a fresh fact verifier.") {
        let sentence = user
            .strip_prefix("Unresolved sentence: ")
            .and_then(|rest| rest.split(". Candidate rows:").next())
            .unwrap_or("the sentence")
            .to_owned();
        let verdict = if mode == 1 { "fail" } else { "pass" };
        let reason = if mode == 1 {
            "no dated artefact supports the sentence"
        } else {
            "a dated artefact supports the sentence"
        };
        return serde_json::to_string(&json!({
            "sentence": sentence,
            "verdict": verdict,
            "reason": reason,
            "artefact": null,
        }))
        .expect("verdict json");
    }
    if system.contains("You are a fresh blog editor.") {
        return serde_json::to_string(&json!({
            "row": "transfer",
            "verdict": "pass",
            "quote": "The analogy does not transfer to the constrained resource.",
            "reason": "the transfer boundary is named"
        }))
        .expect("editor json");
    }
    if system.contains("You are a blog fixer.") {
        // P4.4 exercises a convergence failure that persists through all three attempts. Return a
        // distinct replacement each attempt so the run reaches the terminal review refusal instead
        // of tripping the unchanged-fixer no-progress refusal (`review_fix_no_progress`).
        let attempt = user
            .strip_prefix("Attempt ")
            .and_then(|rest| rest.split('/').next())
            .and_then(|round| round.trim().parse::<u32>().ok())
            .unwrap_or(1);
        let replacement = if mode == 1 {
            format!("The analogy does not transfer to the constrained resource (round {attempt}).")
        } else {
            "The analogy does not transfer to the constrained resource.".to_owned()
        };
        return serde_json::to_string(&json!({
            "failing_beat": "transfer",
            "replacement": replacement,
            "slice_claim_ids": []
        }))
        .expect("fixer json");
    }
    "unexpected agent prompt".to_owned()
}

fn research_reference(user: &str) -> String {
    let sources = user
        .split_once("Candidate sources: ")
        .and_then(|(_, rest)| rest.split_once(". Answer this question"))
        .map(|(list, _)| {
            list.split(',')
                .map(str::trim)
                .filter(|id| !id.is_empty())
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let source_id = sources
        .first()
        .cloned()
        .unwrap_or_else(|| "goldratt-goal".to_owned());
    // The locator forms the homepage ledger accepts for a captured secondary: the cited
    // goldratt-goal claim carries chapter + pages (`ch. 4, pp. 1-2`), the cited msp-5 claim a
    // section heading (`§ Local efficiencies`), and the remaining claims use chapter-only
    // (`ch. N`) locators recorded in `sections` — every one a typed secondary with its url.
    let claims: Vec<(&str, &str)> = if source_id.contains("goldratt") {
        vec![
            (PIPELINE_CLAIM, "ch. 4, pp. 1-2"),
            ("A bounded queue bounds the work in flight.", "ch. 5"),
            (
                "Local speed does not raise the throughput of the line.",
                "ch. 6",
            ),
        ]
    } else {
        vec![
            (
                "The doctrine of local efficiencies hides the constraint.",
                "§ Local efficiencies",
            ),
            ("A named boundary keeps the analogy honest.", "ch. 3"),
            ("One observation would falsify the claim.", "ch. 4"),
        ]
    };
    let mut reference = json!({
        "source_id": source_id,
        "kind": "secondary",
        "capture": {
            "document_id": pipeline_capture_id(&source_id).to_string(),
            "url": pipeline_capture_url(&source_id)
        },
        "claims": claims
            .iter()
            .map(|(text, locator)| json!({"text": text, "locator": locator}))
            .collect::<Vec<_>>(),
        "open_questions": [],
    });
    if source_id.contains("goldratt") {
        reference["artefacts"] = json!([{
            "claim": PIPELINE_CLAIM,
            "kind": "repo_path",
            "ref": "crates/blog/src/queue.rs",
            "date": "2026-12-09",
        }]);
    }
    serde_json::to_string(&reference).expect("research reference json")
}

fn outline_with_manifest(user: &str) -> String {
    let toml = user
        .split_once("Merged dossier TOML:\n")
        .and_then(|(_, rest)| rest.split_once("\nWrite the article outline"))
        .map(|(toml, _)| toml)
        .expect("the outline prompt carries the dossier TOML");
    let dossier = Dossier::parse_toml(toml).expect("the merged dossier parses");
    let ids = claim_ids(&dossier);
    assert!(
        ids.len() >= 6,
        "six claims are needed to slice seven beats: {ids:?}"
    );
    let beat_claims = json!({
        "claim": [ids[0]],
        "classical": [ids[1]],
        "transfer": [ids[2]],
        "mechanism": [ids[3]],
        "evidence": [ids[4]],
        "frontier": [ids[5]],
        "action": [ids[0]],
    });
    let manifest = json!({
        "title": "A bounded queue sets the pace",
        "description": "A measured development note on how a bounded queue sets throughput across the whole line and which local efficiencies do not transfer to it.",
        "roles": "principal-admin:primary",
        "topics": "throughput, determinism",
        "evidence": "measured",
        "share_text": "A bounded queue sets the pace of the whole line and bounds the work in flight. #throughput"
    });
    serde_json::to_string(&json!({
        "outline": "A bounded queue sets the pace of the whole line.",
        "beat_claims": beat_claims,
        "manifest": manifest,
    }))
    .expect("outline json")
}

fn argument_core(user: &str) -> String {
    let (slot, framing) = user
        .strip_prefix("Framing ")
        .and_then(|rest| rest.split_once(" ("))
        .and_then(|(slot, rest)| rest.split_once(')').map(|(framing, _)| (slot, framing)))
        .unwrap_or(("A", "constraint-first"));
    let core = json!({
        "slot": slot,
        "framing": framing,
        "sections": [
            {"id": "claim", "text": PIPELINE_CLAIM},
            {"id": "transfer", "text": "The analogy does not transfer past local speed."},
            {"id": "mechanism", "text": "A bounded queue bounds the work in flight."},
            {"id": "frontier", "text": "Observing a shallower queue that still saturates would prove the claim wrong."},
        ],
        "boundary": "local speed",
        "falsifier": "a shallower queue that still saturates",
    });
    serde_json::to_string(&core).expect("core json")
}

fn judgement(user: &str) -> String {
    let mut slots: Vec<String> = Vec::new();
    for line in user.lines() {
        if let Some(rest) = line.strip_prefix("## Core ")
            && let Some(slot) = rest.split_whitespace().next()
            && !slots.iter().any(|existing| existing == slot)
        {
            slots.push(slot.to_owned());
        }
    }
    if slots.is_empty() {
        slots = vec!["A".to_owned(), "B".to_owned(), "C".to_owned()];
    }
    let scores: serde_json::Map<String, Value> = slots
        .iter()
        .map(|slot| {
            (
                slot.clone(),
                json!({
                    "falsifiable_claim": 9,
                    "named_boundary": 8,
                    "evidence_coverage": 7,
                    "audience_fit": 9,
                    "retrieval_headings": 8,
                }),
            )
        })
        .collect();
    let merge_plan: Vec<Value> = [
        "claim",
        "classical",
        "transfer",
        "mechanism",
        "evidence",
        "frontier",
        "action",
    ]
    .iter()
    .enumerate()
    .map(|(index, beat)| {
        json!({
            "beat": beat,
            "source": {"kind": "slot", "slot": &slots[index % slots.len()]},
        })
    })
    .collect();
    serde_json::to_string(&json!({
        "ranking": slots,
        "scores": Value::Object(scores),
        "disqualifications": [],
        "merge_plan": merge_plan,
        "reconciliation_notes": "one bounded core per framing",
    }))
    .expect("judgement json")
}

/// A padded beat that passes the pinned word band: `prefix` plus repetitions of the manifest
/// claim (each sentence carrying the claim resolves in the claim map, so the review plan stays
/// well inside its sentence cap).
fn padded_beat(prefix: &str, repetitions: usize) -> String {
    let mut out = prefix.to_owned();
    for _ in 0..repetitions {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(PIPELINE_CLAIM);
    }
    out
}

fn article_draft() -> String {
    serde_json::to_string(&json!({
        "sections": [
            {"id": "claim", "text": PIPELINE_CLAIM},
            {"id": "classical", "text": padded_beat("The classical account treats throughput as the sum of local speeds. {{cite:goldratt-goal, ch. 4, pp. 1-2}}", 22)},
            {"id": "transfer", "text": padded_beat("The analogy does not transfer past local speed. {{cite:goldratt-goal, ch. 4, pp. 1-2}}", 22)},
            {"id": "mechanism", "text": padded_beat("A bounded queue bounds the work in flight. {{cite:goldratt-goal, ch. 4, pp. 1-2}}", 22)},
            {"id": "evidence", "text": format!("It cites {{{{cite:goldratt-goal, ch. 4, pp. 1-2}}}} and {{{{cite:msp-5, § Local efficiencies}}}}. {}", padded_beat("The measurement holds for the bounded queue. {{cite:goldratt-goal, ch. 4, pp. 1-2}}", 22))},
            {"id": "frontier", "text": padded_beat("A shallower queue that still saturates would prove this wrong. {{cite:goldratt-goal, ch. 4, pp. 1-2}}", 22)},
            {"id": "action", "text": padded_beat("Measure the queue, not the station. {{cite:goldratt-goal, ch. 4, pp. 1-2}}", 22)},
        ],
        "questions": [
            {"question": "Why a queue?", "answer": "It bounds the work in flight."},
            {"question": "What breaks it?", "answer": "An unbounded producer."},
            {"question": "How is it measured?", "answer": "By queue depth and wait time."},
        ],
    }))
    .expect("draft json")
}

struct PipelineFixture {
    pg: support::Pg,
    seeded: support::Seeded,
    stub: blog_claim::BlogStub,
    /// The fake Git Data + Contents transport the process steps reach through the environment.
    github: blog_support::GitHubStub,
    inference: FakeInference,
}

/// The deterministic capture document id the fake researcher names for one source.
fn pipeline_capture_id(source_id: &str) -> Uuid {
    Uuid::new_v5(
        &Uuid::NAMESPACE_URL,
        format!("pipeline-capture:{source_id}").as_bytes(),
    )
}

/// The capture URL the fake researcher reports for one source.
fn pipeline_capture_url(source_id: &str) -> String {
    format!("https://example.test/{source_id}")
}

/// Seed one stored web-capture document per source the pipeline briefs use.
async fn seed_pipeline_captures(fixture: &PipelineFixture) {
    let mut tx = conveyor_store::begin_scoped(&fixture.pg.owner, fixture.seeded.tenant)
        .await
        .expect("scoped capture tx");
    for source_id in ["goldratt-goal", "msp-5"] {
        let body = match source_id {
            "goldratt-goal" => format!(
                "# Capture for {source_id}\n\n{PIPELINE_CLAIM}\nA bounded queue bounds the work in flight.\nLocal speed does not raise the throughput of the line.\nEvidence text for {source_id}.\n"
            ),
            _ => format!(
                "# Capture for {source_id}\n\nThe doctrine of local efficiencies hides the constraint.\nA named boundary keeps the analogy honest.\nOne observation would falsify the claim.\nEvidence text for {source_id}.\n"
            ),
        };
        let hash = conveyor_blog::sha256_hex(body.as_bytes());
        let url = pipeline_capture_url(source_id);
        conveyor_store::document::create_document_tx(
            &mut tx,
            fixture.seeded.tenant,
            &conveyor_store::document::NewDocument {
                id: pipeline_capture_id(source_id),
                project_id: None,
                card_id: None,
                parent_document_id: None,
                kind: "document".to_owned(),
                title: format!("Capture {source_id}"),
                status: "active".to_owned(),
                object_key: None,
                content_hash: Some(hash.clone()),
                body: Some(body),
                external_ref: Some(url.clone()),
                meta: json!({
                    "url": url,
                    "fetched_at": "2026-12-09T00:00:00Z",
                    "text_sha256": hash,
                    "links": []
                }),
                publishable: false,
                category: Some("evidence".to_owned()),
                unit: None,
                created_by: Some(fixture.seeded.user_id),
                updated_by: Some(fixture.seeded.user_id),
            },
        )
        .await
        .expect("create the pipeline capture document");
    }
    tx.commit().await.expect("commit the pipeline captures");
}

async fn pipeline_fixture(tag: &str) -> PipelineFixture {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    seed_pipeline_catalogue(&pg, &seeded).await;
    let stub = blog_claim::BlogStub::start().await;
    serve_vocabulary(&stub);
    let github = blog_support::GitHubStub::start().await;
    github.set_file("docs/blog/taxonomy.json", HOMEPAGE_TAXONOMY);
    github.set_file("docs/blog/role-map.md", HOMEPAGE_ROLE_MAP);
    github.set_file(
        "docs/blog/research-questions.md",
        HOMEPAGE_RESEARCH_QUESTIONS,
    );
    github.set_file("docs/blog/sources.toml", HOMEPAGE_SOURCES);
    github.set_file("scripts/build.py", HOMEPAGE_BUILD_PY);
    let inference = FakeInference::start().await;
    support::set_env("CONVEYOR_GITHUB_API_BASE", &github.base);
    support::set_env("GITHUB_READ_TOKEN", "test-read-token");
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &inference.base, None)
        .await;
    let _ = tag;
    let fixture = PipelineFixture {
        pg,
        seeded,
        stub,
        github,
        inference,
    };
    seed_pipeline_captures(&fixture).await;
    fixture
}

/// Fetch the pinned vocabulary through the fixture stub for a `blog.contract_build` test.
async fn contract_vocabulary(fixture: &PipelineFixture) -> Value {
    invoke_with_build(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request(
            "blog.vocabulary_fetch",
            fixture.seeded.user_id,
            json!({"repo": "nonagenticai/nonagentic_homepage", "reference": PIPELINE_SOURCE_REF}),
        ),
        Default::default(),
        fixture.stub.sources(),
    )
    .await
    .expect("vocabulary fetch")
    .body["output"]
        .clone()
}

/// A valid `blog.contract_build` input with the fixture brief and the given model description.
fn contract_input(vocabulary: Value, description: &str) -> Value {
    json!({
        "vocabulary": vocabulary,
        "manifest": {
            "title": "A bounded queue sets the pace",
            "description": description,
            "roles": "principal-admin:primary",
            "topics": "throughput, determinism",
            "evidence": "measured",
            "share_text": "A bounded queue sets the pace of the whole line and bounds the work in flight. #throughput"
        },
        "slug": "bounded-queue",
        "claim": PIPELINE_CLAIM,
        "series": "research",
        "audience": "leader",
        "rqs": ["RQ-1:supports"],
        "sources": ["goldratt-goal"],
        "published": "2026-12-09",
        "updated": "2026-12-09",
    })
}

fn brief(claim: &str, rqs: &[&str], sources: &[&str], artefacts: &[&str]) -> Value {
    json!({
        "claim": claim,
        "rqs": rqs,
        "sources": sources,
        "artefacts": artefacts,
        "audience": "leader",
        "word_target": 1500,
    })
}

/// Commission one article through the real `blog.start` action and return `(run_id, card_id, slug)`.
async fn commission(fixture: &PipelineFixture, slug: &str, brief: Value) -> (Uuid, Uuid, String) {
    commission_with_publish(fixture, slug, brief, None, None).await
}

async fn commission_with_publish(
    fixture: &PipelineFixture,
    slug: &str,
    brief: Value,
    repository_id: Option<Uuid>,
    base: Option<&str>,
) -> (Uuid, Uuid, String) {
    commission_row_with_publish(fixture, "B-042", slug, brief, repository_id, base).await
}

async fn commission_row_with_publish(
    fixture: &PipelineFixture,
    backlog_row: &str,
    slug: &str,
    brief: Value,
    repository_id: Option<Uuid>,
    base: Option<&str>,
) -> (Uuid, Uuid, String) {
    let row = blog_claim::backlog_row(
        backlog_row,
        slug,
        "research",
        "`goldratt-goal`",
        "RQ-1",
        "open",
    );
    fixture.stub.set_backlog(blog_claim::backlog(&[row]));
    let mut input = json!({
        "backlog_row": backlog_row,
        "slug": slug,
        "series": "research",
        "source_ref": PIPELINE_SOURCE_REF,
        "published": PIPELINE_PUBLISHED,
        "cost_budget_usd": 10.0,
        "brief": brief,
    });
    if let Some(repository_id) = repository_id {
        input["repository_id"] = json!(repository_id);
    }
    if let Some(base) = base {
        input["base"] = json!(base);
    }
    let outcome = invoke_with_build(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request("blog.start", fixture.seeded.user_id, input),
        Default::default(),
        fixture.stub.sources(),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "blog.start refused: {} — {} errors={:?}",
            error.code, error.detail, error.errors
        )
    });
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    let out = &outcome.body["output"];
    let run_id = Uuid::parse_str(out["run_id"].as_str().expect("run id")).expect("run uuid");
    let card_id = Uuid::parse_str(out["card_id"].as_str().expect("card id")).expect("card uuid");
    (run_id, card_id, slug.to_owned())
}

/// The repository row and sealed write credential the publish step targets.
async fn publish_repository(fixture: &PipelineFixture) -> Uuid {
    let mut tx = conveyor_store::begin_scoped(&fixture.pg.owner, fixture.seeded.tenant)
        .await
        .expect("scoped tx");
    let secret = conveyor_store::secret::create_secret_tx(
        &mut tx,
        fixture.seeded.tenant,
        "github.write",
        b"test-publish-write-token",
        "tenant",
    )
    .await
    .expect("the write secret");
    let repo = conveyor_store::repository::create_repository_tx(
        &mut tx,
        fixture.seeded.tenant,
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

async fn execute_process_step(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: Uuid,
    position: i32,
) {
    execute_step(
        &pg.runtime,
        seeded.tenant,
        "conveyor-test",
        run,
        position,
        1,
    )
    .await
    .unwrap_or_else(|failure| panic!("process step {position}: {}", failure.message));
}

async fn step_row(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: Uuid,
    position: i32,
) -> (String, Value, Value, Option<String>) {
    sqlx::query_as(
        "SELECT status, input, output, error FROM run_step
          WHERE tenant_id = $1 AND run_id = $2 AND position = $3 AND attempt = 1",
    )
    .bind(seeded.tenant_id)
    .bind(run)
    .bind(position)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the process run_step row")
}

async fn run_status(pg: &support::Pg, seeded: &support::Seeded, run: Uuid) -> String {
    sqlx::query_scalar("SELECT status FROM run WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(run)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the run status")
}

async fn run_error(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: Uuid,
) -> (Option<String>, Option<String>) {
    sqlx::query_as("SELECT error_class, error_message FROM run WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(run)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the run error")
}

async fn children(
    pg: &support::Pg,
    seeded: &support::Seeded,
    parent: Uuid,
) -> Vec<(Uuid, Option<String>, Value, String)> {
    sqlx::query_as(
        "SELECT r.id, w.key, r.inputs, r.status
           FROM run r LEFT JOIN workflow w ON w.id = r.workflow_id
          WHERE r.tenant_id = $1 AND r.parent_run_id = $2
          ORDER BY r.created_at, r.id",
    )
    .bind(seeded.tenant_id)
    .bind(parent)
    .fetch_all(&pg.super_pool)
    .await
    .expect("the child runs")
}

/// Tick a workflow child, running its real nodes, until its run reaches a terminal status.
async fn settle_workflow(pg: &support::Pg, seeded: &support::Seeded, child: Uuid) -> String {
    for _ in 0..600 {
        let status = run_status(pg, seeded, child).await;
        if matches!(status.as_str(), "succeeded" | "failed" | "cancelled") {
            return status;
        }
        execute_node(&pg.runtime, seeded.tenant, "conveyor-test", child)
            .await
            .unwrap_or_else(|failure| panic!("workflow child {child} tick: {}", failure.message));
    }
    panic!("workflow child {child} did not settle within 600 ticks");
}

async fn last_workflow_output(pg: &support::Pg, seeded: &support::Seeded, child: Uuid) -> Value {
    sqlx::query_scalar(
        "SELECT output FROM run_step
          WHERE tenant_id = $1 AND run_id = $2 AND status = 'succeeded'
          ORDER BY position DESC, attempt DESC LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(child)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the child's last succeeded output")
}

/// Execute one `call` step: start the child, settle it, then poll it into the parent row.
async fn drive_call_step(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: Uuid,
    position: i32,
) -> (String, Option<String>, Option<Uuid>, Option<String>) {
    execute_process_step(pg, seeded, run, position).await;
    let (status, _input, out, error) = step_row(pg, seeded, run, position).await;
    let child_id = out
        .get("child_run_id")
        .and_then(Value::as_str)
        .map(|raw| Uuid::parse_str(raw).expect("child run uuid"));
    let Some(child) = child_id else {
        return (status, error, None, None);
    };
    let child_status = settle_workflow(pg, seeded, child).await;
    execute_process_step(pg, seeded, run, position).await;
    let (status, _input, _out, error) = step_row(pg, seeded, run, position).await;
    (status, error, Some(child), Some(child_status))
}

/// Drive positions `1..=last` of a process run in order: a call step settles its workflow child
/// and polls it into the parent row; a computed step runs once. Stops at the first non-succeeded
/// step and returns `(position, status, error)` for every attempted step.
async fn drive_process_to(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: Uuid,
    last: i32,
) -> Vec<(i32, String, Option<String>)> {
    let mut seen = Vec::new();
    for position in 1..=last {
        execute_process_step(pg, seeded, run, position).await;
        let (mut status, _input, output, mut error) = step_row(pg, seeded, run, position).await;
        if status == "running"
            && let Some(raw) = output.get("child_run_id").and_then(Value::as_str)
        {
            let child = Uuid::parse_str(raw).expect("child run uuid");
            let _child_status = settle_workflow(pg, seeded, child).await;
            execute_process_step(pg, seeded, run, position).await;
            let row = step_row(pg, seeded, run, position).await;
            status = row.0;
            error = row.3;
        }
        let done = status == "succeeded";
        seen.push((position, status, error));
        if !done {
            break;
        }
    }
    seen
}

// ── deliverable 1/2: the vocabulary fetch and contract builder actions ─────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn vocabulary_fetch_loads_the_pinned_files() {
    let _guard = PIPELINE_SERIAL.lock().await;
    let fixture = pipeline_fixture("vocab").await;
    let outcome = invoke_with_build(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request(
            "blog.vocabulary_fetch",
            fixture.seeded.user_id,
            json!({"repo": "nonagenticai/nonagentic_homepage", "reference": PIPELINE_SOURCE_REF}),
        ),
        Default::default(),
        fixture.stub.sources(),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "vocabulary_fetch refused: {} — {}",
            error.code, error.detail
        )
    });
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let vocabulary = &outcome.body["output"];
    assert_eq!(vocabulary["content_ref"], json!(PIPELINE_SOURCE_REF));
    assert!(
        vocabulary["taxonomy"]["series"]["research"].is_array(),
        "the taxonomy series loaded: {vocabulary}"
    );
    assert!(
        vocabulary["roles"]
            .as_array()
            .is_some_and(|roles| roles.contains(&json!("principal-admin"))),
        "the role map loaded: {vocabulary}"
    );
    assert!(
        vocabulary["rqs"].get("RQ-1").is_some(),
        "the RQ register loaded: {vocabulary}"
    );
    assert!(
        vocabulary["sources"]
            .as_array()
            .is_some_and(|sources| sources.contains(&json!("goldratt-goal"))),
        "the sources registry loaded: {vocabulary}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn vocabulary_fetch_refusals_are_typed() {
    let _guard = PIPELINE_SERIAL.lock().await;
    let fixture = pipeline_fixture("vocab-refuse").await;

    // No GitHub credential: a service call with no token and no tenant secret.
    let no_credential = invoke_with_build(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request(
            "blog.vocabulary_fetch",
            fixture.seeded.user_id,
            json!({"repo": "nonagenticai/nonagentic_homepage", "reference": PIPELINE_SOURCE_REF}),
        ),
        Default::default(),
        conveyor_actions::sources::IntegrationSources {
            github_read_token: None,
            github_api_base: fixture.stub.api_base().to_owned(),
            lead_retention_apply: false,
        },
    )
    .await
    .expect_err("no credential refuses");
    assert_eq!(
        no_credential.code, "github_unconfigured",
        "{no_credential:?}"
    );
    assert_eq!(no_credential.status, 503, "{no_credential:?}");

    // One file unreadable at the ref.
    fixture.stub.fail_path("docs/blog/role-map.md");
    let unreadable = invoke_with_build(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request(
            "blog.vocabulary_fetch",
            fixture.seeded.user_id,
            json!({"repo": "nonagenticai/nonagentic_homepage", "reference": PIPELINE_SOURCE_REF}),
        ),
        Default::default(),
        fixture.stub.sources(),
    )
    .await
    .expect_err("an unreadable file refuses");
    assert_eq!(
        unreadable.code, "vocabulary_file_unreadable",
        "{unreadable:?}"
    );
    assert!(
        unreadable.detail.contains("docs/blog/role-map.md"),
        "the refusal names the file: {unreadable:?}"
    );
    fixture.stub.clear_artefacts();
    serve_vocabulary(&fixture.stub);

    // A malformed pinned file surfaces the vocabulary loader's own error.
    fixture.stub.set_taxonomy("{ not json");
    let malformed = invoke_with_build(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request(
            "blog.vocabulary_fetch",
            fixture.seeded.user_id,
            json!({"repo": "nonagenticai/nonagentic_homepage", "reference": PIPELINE_SOURCE_REF}),
        ),
        Default::default(),
        fixture.stub.sources(),
    )
    .await
    .expect_err("a malformed file refuses");
    assert_eq!(malformed.status, 422, "{malformed:?}");
    assert!(
        malformed
            .errors
            .iter()
            .any(|error| error.code == "invalid_vocabulary"),
        "the vocabulary error is surfaced: {malformed:?}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn contract_build_validates_and_emits_the_render_contract() {
    let _guard = PIPELINE_SERIAL.lock().await;
    let fixture = pipeline_fixture("contract").await;
    let vocabulary = invoke_with_build(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request(
            "blog.vocabulary_fetch",
            fixture.seeded.user_id,
            json!({"repo": "nonagenticai/nonagentic_homepage", "reference": PIPELINE_SOURCE_REF}),
        ),
        Default::default(),
        fixture.stub.sources(),
    )
    .await
    .expect("vocabulary fetch")
    .body["output"]
        .clone();
    let manifest = json!({
        "title": "A bounded queue sets the pace",
        "description": "A measured development note on how a bounded queue sets throughput across the whole line and which local efficiencies do not transfer to it.",
        "roles": "principal-admin:primary",
        "topics": "throughput, determinism",
        "evidence": "measured",
        "share_text": "A bounded queue sets the pace of the whole line and bounds the work in flight. #throughput"
    });
    let input = json!({
        "vocabulary": vocabulary,
        "manifest": manifest,
        "slug": "bounded-queue",
        "claim": PIPELINE_CLAIM,
        "series": "research",
        "audience": "leader",
        "rqs": ["RQ-1:supports", "RQ-2:complicates"],
        "sources": ["goldratt-goal", "msp-5"],
        "published": "2026-12-09",
        "updated": "2026-12-09",
    });
    let outcome = invoke(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request("blog.contract_build", fixture.seeded.user_id, input.clone()),
    )
    .await
    .unwrap_or_else(|error| panic!("contract_build refused: {} — {}", error.code, error.detail));
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let contract = &outcome.body["output"];
    assert_eq!(contract["claim"], json!(PIPELINE_CLAIM));
    assert_eq!(contract["series"], json!("research"));
    assert_eq!(contract["audience"], json!("leader"));
    assert_eq!(contract["rqs"], json!("RQ-1:supports, RQ-2:complicates"));
    assert_eq!(contract["sources"], json!("goldratt-goal, msp-5"));
    assert_eq!(contract["og_slug"], json!("blog-bounded-queue"));
    assert_eq!(contract["research"], json!("research/bounded-queue.toml"));
    assert_eq!(contract["published"], json!("2026-12-09"));
    assert_eq!(contract["roles"], json!("principal-admin:primary"));
    assert_eq!(
        contract["robots"],
        json!("<meta name=\"robots\" content=\"index,follow\">")
    );
    assert_eq!(contract["theme"], json!("#1C1E19"));
    assert_eq!(contract["scripts"], json!("blog-filter.js"));
    assert_eq!(contract["mode"], json!("standard"));

    // A role outside the role map is refused, naming the field and the vocabulary rule.
    let mut bad = input;
    bad["manifest"]["roles"] = json!("not-a-role:primary");
    let refused = invoke(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request("blog.contract_build", fixture.seeded.user_id, bad),
    )
    .await
    .expect_err("an unknown role refuses");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert!(
        refused
            .errors
            .iter()
            .any(|error| error.field == "manifest.roles" && error.code == "vocab_unknown_role"),
        "{refused:?}"
    );
}

/// `@verify=BLOGDATE.2` — a stale planned publication date copied from an earlier run advances to
/// the research hand-off's latest evidence date, deterministically, while an explicit later date
/// is preserved and malformed/ordered dates still refuse.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn contract_build_advances_stale_published_date() {
    let _guard = PIPELINE_SERIAL.lock().await;
    let fixture = pipeline_fixture("contract-evidence-date").await;
    let vocabulary = contract_vocabulary(&fixture).await;
    let mut stale = contract_input(vocabulary.clone(), LIVE_NORMALIZED_DESCRIPTION);
    stale["published"] = json!("2026-12-18");
    stale["updated"] = json!("2026-12-18");
    stale["latest_evidence_date"] = json!("2026-12-22");

    let first = invoke(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request("blog.contract_build", fixture.seeded.user_id, stale.clone()),
    )
    .await
    .unwrap_or_else(|error| panic!("contract_build refused: {} — {}", error.code, error.detail));
    assert_eq!(first.status, 200, "{}", first.body);
    assert_eq!(first.body["output"]["published"], json!("2026-12-22"));
    assert_eq!(first.body["output"]["updated"], json!("2026-12-22"));
    let second = invoke(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request("blog.contract_build", fixture.seeded.user_id, stale),
    )
    .await
    .unwrap_or_else(|error| panic!("contract_build refused: {} — {}", error.code, error.detail));
    assert_eq!(
        first.body["output"], second.body["output"],
        "the same explicit inputs produce the same contract bytes"
    );

    // An explicit publication date later than the evidence is preserved.
    let mut later = contract_input(vocabulary.clone(), LIVE_NORMALIZED_DESCRIPTION);
    later["published"] = json!("2026-12-25");
    later["updated"] = json!("2026-12-25");
    later["latest_evidence_date"] = json!("2026-12-22");
    let kept = invoke(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request("blog.contract_build", fixture.seeded.user_id, later),
    )
    .await
    .unwrap_or_else(|error| panic!("contract_build refused: {} — {}", error.code, error.detail));
    assert_eq!(kept.status, 200, "{}", kept.body);
    assert_eq!(kept.body["output"]["published"], json!("2026-12-25"));
    assert_eq!(kept.body["output"]["updated"], json!("2026-12-25"));

    // An unparseable evidence date refuses date_format naming the field.
    let mut bad_evidence = contract_input(vocabulary.clone(), LIVE_NORMALIZED_DESCRIPTION);
    bad_evidence["published"] = json!("2026-12-18");
    bad_evidence["updated"] = json!("2026-12-18");
    bad_evidence["latest_evidence_date"] = json!("2026-12-99");
    let refused = invoke(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request("blog.contract_build", fixture.seeded.user_id, bad_evidence),
    )
    .await
    .expect_err("an invalid latest_evidence_date refuses");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert!(
        refused
            .errors
            .iter()
            .any(|error| error.field == "latest_evidence_date" && error.code == "date_format"),
        "{refused:?}"
    );

    // A caller-supplied updated earlier than published still refuses date_order.
    let mut bad_order = contract_input(vocabulary, LIVE_NORMALIZED_DESCRIPTION);
    bad_order["published"] = json!("2026-12-18");
    bad_order["updated"] = json!("2026-12-17");
    bad_order["latest_evidence_date"] = json!("2026-12-22");
    let refused_order = invoke(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request("blog.contract_build", fixture.seeded.user_id, bad_order),
    )
    .await
    .expect_err("updated earlier than published still refuses");
    assert_eq!(refused_order.status, 422, "{refused_order:?}");
    assert!(
        refused_order
            .errors
            .iter()
            .any(|error| error.field == "updated" && error.code == "date_order"),
        "{refused_order:?}"
    );
}

/// `@verify=BLOGDATE.3` — the seeded process reproduces the live B-023 stale copied input:
/// `published: 2026-12-18` in the run inputs with a capture fetched 2026-12-22 produces a
/// research hand-off and contract dated 2026-12-22.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stale_copied_published_date_advances_to_capture_date() {
    let _guard = PIPELINE_SERIAL.lock().await;
    let fixture = pipeline_fixture("stale-published-date").await;
    let capture_ids: Vec<Uuid> = ["goldratt-goal", "msp-5"]
        .into_iter()
        .map(pipeline_capture_id)
        .collect();
    sqlx::query(
        "UPDATE document
            SET meta = jsonb_set(meta, '{fetched_at}', to_jsonb($3::text))
          WHERE tenant_id = $1 AND id = ANY($2)",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(&capture_ids)
    .bind("2026-12-22T08:00:00Z")
    .execute(&fixture.pg.super_pool)
    .await
    .expect("set the pipeline capture fetch timestamps");

    let slug = "stale-copied-published";
    let (run, _card, _) = commission(
        &fixture,
        slug,
        brief(
            PIPELINE_CLAIM,
            &["RQ-1:supports", "RQ-2:context"],
            &["goldratt-goal", "msp-5"],
            &[],
        ),
    )
    .await;
    sqlx::query(
        "UPDATE run
            SET inputs = jsonb_set(inputs, '{published}', to_jsonb($3::text))
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(run)
    .bind("2026-12-18")
    .execute(&fixture.pg.super_pool)
    .await
    .expect("replace the run's published input with the stale copied date");

    execute_process_step(&fixture.pg, &fixture.seeded, run, 1).await;
    let (status, _input, _vocabulary, error) = step_row(&fixture.pg, &fixture.seeded, run, 1).await;
    assert_eq!(status, "succeeded", "vocabulary fetch: {error:?}");
    let (status, error, Some(research), child_status) =
        drive_call_step(&fixture.pg, &fixture.seeded, run, 2).await
    else {
        panic!("the research call step did not start a child");
    };
    assert_eq!(status, "succeeded", "{error:?}");
    assert_eq!(child_status.as_deref(), Some("succeeded"), "{error:?}");
    let research_output = last_workflow_output(&fixture.pg, &fixture.seeded, research).await;
    assert_eq!(
        research_output["latest_evidence_date"],
        json!("2026-12-22"),
        "the research hand-off reports the 2026-12-22 capture: {research_output}"
    );

    execute_process_step(&fixture.pg, &fixture.seeded, run, 3).await;
    let (status, _input, contract, error) = step_row(&fixture.pg, &fixture.seeded, run, 3).await;
    assert_eq!(status, "succeeded", "contract build: {error:?}");
    assert_eq!(contract["published"], json!("2026-12-22"));
    assert_eq!(contract["updated"], json!("2026-12-22"));
}

/// `@verify=BMD.1` — the live 169-character model description is normalized deterministically at
/// the contract boundary into the 110–160-character range and the contract is emitted.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn contract_build_normalizes_model_manifest_prose() {
    let _guard = PIPELINE_SERIAL.lock().await;
    let fixture = pipeline_fixture("contract-description").await;
    let vocabulary = contract_vocabulary(&fixture).await;
    let outcome = invoke(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request(
            "blog.contract_build",
            fixture.seeded.user_id,
            contract_input(vocabulary, LIVE_MODEL_DESCRIPTION),
        ),
    )
    .await
    .unwrap_or_else(|error| panic!("contract_build refused: {} — {}", error.code, error.detail));
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let description = outcome.body["output"]["description"]
        .as_str()
        .expect("the contract carries a description");
    assert_eq!(
        description, LIVE_NORMALIZED_DESCRIPTION,
        "the over-cap model description is trimmed at a word boundary"
    );
    assert!(
        (110..=160).contains(&description.chars().count()),
        "description is {} chars: {description}",
        description.chars().count()
    );
}

/// `@verify=BMD.2` — 110- and 160-character descriptions pass unchanged, over-cap model title
/// and share text are trimmed within their caps, and too-short/quoted descriptions plus invalid
/// brief fields still refuse with their typed codes.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn contract_build_keeps_bounds_and_refuses_unrepairable_input() {
    let _guard = PIPELINE_SERIAL.lock().await;
    let fixture = pipeline_fixture("contract-bounds").await;
    let vocabulary = contract_vocabulary(&fixture).await;
    for (label, description) in [("110", "a".repeat(110)), ("160", "b".repeat(160))] {
        let outcome = invoke(
            &fixture.pg.runtime,
            registry(),
            fixture.seeded.tenant,
            blog_support::request(
                "blog.contract_build",
                fixture.seeded.user_id,
                contract_input(vocabulary.clone(), &description),
            ),
        )
        .await
        .unwrap_or_else(|error| {
            panic!(
                "{label}-char description refused: {} — {}",
                error.code, error.detail
            )
        });
        assert_eq!(outcome.status, 200, "{}", outcome.body);
        assert_eq!(
            outcome.body["output"]["description"],
            json!(description),
            "{label}-character description stays byte-identical"
        );
    }

    let long_title = format!("{} {}", "T".repeat(55), "u".repeat(9));
    let long_share = format!("#tag {}", "share ".repeat(40).trim());
    let mut over_cap = contract_input(vocabulary.clone(), &"c".repeat(160));
    over_cap["manifest"]["title"] = json!(long_title);
    over_cap["manifest"]["share_text"] = json!(long_share);
    let outcome = invoke(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request("blog.contract_build", fixture.seeded.user_id, over_cap),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "over-cap model prose refused: {} — {}",
            error.code, error.detail
        )
    });
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let title = outcome.body["output"]["title"]
        .as_str()
        .expect("the contract carries a title");
    assert_eq!(
        title,
        "T".repeat(55),
        "over-cap model title trims at a word boundary"
    );
    assert!((10..=60).contains(&title.chars().count()), "{title:?}");
    let share = outcome.body["output"]["share_text"]
        .as_str()
        .expect("the contract carries share text");
    assert!(
        share.chars().count() <= 200 && share.contains("#tag") && !share.ends_with(' '),
        "over-cap model share text trims within 200 chars: {} chars {share:?}",
        share.chars().count()
    );

    for (label, description) in [
        (
            "punctuation tail",
            format!("{} — {}", "a".repeat(108), "b".repeat(100)),
        ),
        (
            "separator at the floor",
            format!("{}, {}", "a".repeat(109), "b".repeat(100)),
        ),
        (
            "dangling word at the floor",
            format!("{}, the {}", "a".repeat(109), "b".repeat(100)),
        ),
        (
            "dangling word",
            format!("{} reliability, the {}", "w".repeat(140), "plus more"),
        ),
    ] {
        let outcome = invoke(
            &fixture.pg.runtime,
            registry(),
            fixture.seeded.tenant,
            blog_support::request(
                "blog.contract_build",
                fixture.seeded.user_id,
                contract_input(vocabulary.clone(), &description),
            ),
        )
        .await
        .unwrap_or_else(|error| {
            panic!(
                "over-cap {label} description refused: {} — {}",
                error.code, error.detail
            )
        });
        assert_eq!(outcome.status, 200, "{}", outcome.body);
        let normalized = outcome.body["output"]["description"]
            .as_str()
            .expect("the contract carries a description");
        assert!(
            (110..=160).contains(&normalized.chars().count()),
            "{label}: description is {} chars after normalization: {normalized:?}",
            normalized.chars().count()
        );
        let chars: Vec<char> = normalized.chars().collect();
        assert!(
            !matches!(chars.last(), Some(',' | ';' | ':' | '-' | '—' | '–' | ' ')),
            "{label}: description ends on whitespace or a separator: {normalized:?}"
        );
        if chars.last() == Some(&'.') && chars.len() >= 2 {
            assert!(
                !matches!(
                    chars[chars.len() - 2],
                    ',' | ';' | ':' | '-' | '—' | '–' | ' '
                ),
                "{label}: dangling separator before the period: {normalized:?}"
            );
        }
    }

    for (description, code) in [
        ("a".repeat(109), "description_out_of_range"),
        (
            format!("{} \"quoted\" {}", "x".repeat(55), "y".repeat(55)),
            "description_invalid",
        ),
    ] {
        expect_refusal(
            &fixture.pg,
            &fixture.seeded,
            "blog.contract_build",
            contract_input(vocabulary.clone(), &description),
            code,
        )
        .await;
    }

    let mut bad_claim = contract_input(vocabulary.clone(), &"c".repeat(120));
    bad_claim["claim"] = json!(format!("{} end.", "word ".repeat(40)));
    expect_refusal(
        &fixture.pg,
        &fixture.seeded,
        "blog.contract_build",
        bad_claim,
        "claim_too_long",
    )
    .await;
    let mut bad_slug = contract_input(vocabulary, &"c".repeat(120));
    bad_slug["slug"] = json!("bounded--queue");
    expect_refusal(
        &fixture.pg,
        &fixture.seeded,
        "blog.contract_build",
        bad_slug,
        "slug_kebab",
    )
    .await;
}

/// `@verify=BMD.3` — `blog.beat_slices` decodes the outline model manifest and returns its
/// description normalized to 110–160 characters.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn beat_slices_normalizes_model_manifest_handoff() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-beat-manifest", "alice", "Alice").await;
    let merged = merge(&pg, &seeded, DOSSIER).await;
    let beat_claims = partition(&merged.claim_ids);
    let mut result = outline_result(&beat_claims);
    result["manifest"] = json!({
        "title": "A bounded queue sets the pace",
        "description": LIVE_MODEL_DESCRIPTION,
        "roles": "principal-admin:primary",
        "topics": "throughput, determinism",
        "evidence": "measured",
        "share_text": "A bounded queue sets the pace of the whole line and bounds the work in flight. #throughput"
    });
    let outcome = beat_slices(&pg, &seeded, &merged.document_id, result)
        .await
        .expect("the model manifest slices");
    let description = outcome["output"]["manifest"]["description"]
        .as_str()
        .expect("the hand-off carries the normalized manifest description");
    assert_eq!(description, LIVE_NORMALIZED_DESCRIPTION);
    assert!(
        (110..=160).contains(&description.chars().count()),
        "description is {} chars: {description}",
        description.chars().count()
    );
}

/// `@verify=BMD.5` — the registered `blog.contract_build` schema documents that model-produced
/// manifest descriptions are normalized to 110–160 characters.
#[test]
fn contract_build_schema_documents_manifest_normalization() {
    fn find_description(value: &Value) -> Option<&str> {
        match value {
            Value::Object(map) => {
                if let Some(text) = map.get("description").and_then(Value::as_str)
                    && text.contains("normalized from model prose to 110–160 characters")
                {
                    return Some(text);
                }
                map.values().find_map(find_description)
            }
            Value::Array(items) => items.iter().find_map(find_description),
            _ => None,
        }
    }
    let spec = registry()
        .get("blog.contract_build")
        .expect("blog.contract_build is registered");
    let schema = spec.input_schema();
    let text = find_description(&schema).unwrap_or_else(|| {
        panic!(
            "the manifest description schema text is missing: {}",
            serde_json::to_string(&schema).unwrap_or_default()
        )
    });
    assert!(
        text.contains("normalized from model prose to 110–160 characters"),
        "{text}"
    );
}

/// `blog.contract_build` refuses each invalid brief/manifest field with its own typed code:
/// claim length/sentences, slug kebab/length (including consecutive hyphens), description
/// quoting and an origins article with no source.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn contract_build_refuses_each_invalid_brief_and_manifest_field() {
    let _guard = PIPELINE_SERIAL.lock().await;
    let fixture = pipeline_fixture("contract-refusals").await;
    let vocabulary = invoke_with_build(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request(
            "blog.vocabulary_fetch",
            fixture.seeded.user_id,
            json!({"repo": "nonagenticai/nonagentic_homepage", "reference": PIPELINE_SOURCE_REF}),
        ),
        Default::default(),
        fixture.stub.sources(),
    )
    .await
    .expect("vocabulary fetch")
    .body["output"]
        .clone();
    let manifest = json!({
        "title": "A bounded queue sets the pace",
        "description": "A measured development note on how a bounded queue sets throughput across the whole line and which local efficiencies do not transfer to it.",
        "roles": "principal-admin:primary",
        "topics": "throughput, determinism",
        "evidence": "measured",
        "share_text": "A bounded queue sets the pace of the whole line and bounds the work in flight. #throughput"
    });
    let input = json!({
        "vocabulary": vocabulary,
        "manifest": manifest,
        "slug": "bounded-queue",
        "claim": PIPELINE_CLAIM,
        "series": "research",
        "audience": "leader",
        "rqs": ["RQ-1:supports"],
        "sources": ["goldratt-goal"],
        "published": "2026-12-09",
        "updated": "2026-12-09",
    });

    let mut claim_too_long = input.clone();
    claim_too_long["claim"] = json!(format!("{} end.", "word ".repeat(40)));
    expect_refusal(
        &fixture.pg,
        &fixture.seeded,
        "blog.contract_build",
        claim_too_long,
        "claim_too_long",
    )
    .await;

    let mut claim_sentences = input.clone();
    claim_sentences["claim"] = json!("The first sentence. The second sentence.");
    expect_refusal(
        &fixture.pg,
        &fixture.seeded,
        "blog.contract_build",
        claim_sentences,
        "claim_sentences",
    )
    .await;

    let mut slug_kebab = input.clone();
    slug_kebab["slug"] = json!("bounded--queue");
    expect_refusal(
        &fixture.pg,
        &fixture.seeded,
        "blog.contract_build",
        slug_kebab,
        "slug_kebab",
    )
    .await;

    let mut slug_words = input.clone();
    slug_words["slug"] = json!("one-two-three-four-five-six-seven");
    expect_refusal(
        &fixture.pg,
        &fixture.seeded,
        "blog.contract_build",
        slug_words,
        "slug_words",
    )
    .await;

    let mut description_invalid = input.clone();
    description_invalid["manifest"]["description"] =
        json!(format!("{} \"quoted\" {}", "x".repeat(55), "y".repeat(55)));
    expect_refusal(
        &fixture.pg,
        &fixture.seeded,
        "blog.contract_build",
        description_invalid,
        "description_invalid",
    )
    .await;

    let mut sources_origins_empty = input.clone();
    sources_origins_empty["series"] = json!("origins");
    sources_origins_empty["sources"] = json!([]);
    expect_refusal(
        &fixture.pg,
        &fixture.seeded,
        "blog.contract_build",
        sources_origins_empty,
        "sources_origins_empty",
    )
    .await;
}

/// Invoke an action that must refuse; return the typed error after asserting its 422 status and
/// that `code` is named (either as the error code or a field error code).
async fn expect_refusal(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
    code: &str,
) -> ActionError {
    let error = match invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(action, seeded.user_id, input),
    )
    .await
    {
        Ok(outcome) => panic!(
            "{action} answered {} instead of refusing {code}: {}",
            outcome.status, outcome.body
        ),
        Err(error) => error,
    };
    assert_eq!(error.status, 422, "{error:?}");
    assert!(
        error.code == code || error.errors.iter().any(|field| field.code == code),
        "{action}: expected refusal code {code}, got {error:?}"
    );
    error
}

/// A valid brief + manifest + vocabulary builds a contract whose rendered article passes the
/// real `blog.check` AND the real `blog.contract_check`; each refusal (bad description, missing
/// research, out-of-range title, unknown topic, unknown role) is caught with its code by
/// contract_build / render / the real checker.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn rendered_contract_passes_the_real_checkers() {
    let _guard = PIPELINE_SERIAL.lock().await;
    let fixture = pipeline_fixture("chain").await;
    let slug = "bounded-queue-pace";
    let vocabulary = invoke_with_build(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request(
            "blog.vocabulary_fetch",
            fixture.seeded.user_id,
            json!({"repo": "nonagenticai/nonagentic_homepage", "reference": PIPELINE_SOURCE_REF}),
        ),
        Default::default(),
        fixture.stub.sources(),
    )
    .await
    .expect("vocabulary fetch")
    .body["output"]
        .clone();

    let description = "A measured note on how a bounded queue sets the pace across the whole line and names the local efficiencies that do not transfer.";
    let manifest = json!({
        "title": "A bounded queue sets the pace",
        "description": description,
        "roles": "principal-admin:primary",
        "topics": "throughput, determinism",
        "evidence": "measured",
        "share_text": "A bounded queue sets the pace of the whole line and bounds the work in flight. #throughput"
    });
    let build_input = json!({
        "vocabulary": vocabulary.clone(),
        "manifest": manifest.clone(),
        "slug": slug,
        "claim": PIPELINE_CLAIM,
        "series": "research",
        "audience": "leader",
        "rqs": ["RQ-1:supports"],
        "sources": ["goldratt-goal"],
        "published": PIPELINE_PUBLISHED,
        "updated": PIPELINE_PUBLISHED,
    });
    let outcome = invoke(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request(
            "blog.contract_build",
            fixture.seeded.user_id,
            build_input.clone(),
        ),
    )
    .await
    .unwrap_or_else(|error| panic!("contract_build refused: {} — {}", error.code, error.detail));
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let contract = outcome.body["output"].clone();
    assert_eq!(contract["research"], json!(format!("research/{slug}.toml")));
    assert_eq!(contract["og_slug"], json!(format!("blog-{slug}")));

    // The fixture draft sits inside the pinned research word band (1000–1800 visible words) and
    // cites the one declared source with the exact span the checker reads.
    let filler = "The queue bounds the work in flight.";
    let padded = |prefix: &str, times: usize| -> String {
        let mut out = prefix.to_string();
        for _ in 0..times {
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(filler);
        }
        out
    };
    let questions = json!([
        {"question": "Why a queue?", "answer": "It bounds the work in flight."},
        {"question": "What breaks it?", "answer": "An unbounded producer."},
        {"question": "How is it measured?", "answer": "By queue depth and wait time."}
    ]);
    let draft = json!({
        "sections": [
            {"id": "claim", "text": padded(PIPELINE_CLAIM, 29)},
            {"id": "classical", "text": padded("", 31)},
            {"id": "transfer", "text": padded("", 31)},
            {"id": "mechanism", "text": padded("", 31)},
            {"id": "evidence", "text": format!("It cites {{{{cite:goldratt-goal, ch. 4, pp. 1-2}}}}. {}", padded("It", 30))},
            {"id": "frontier", "text": padded("", 31)},
            {"id": "action", "text": padded("", 31)},
        ],
        "questions": questions,
    });
    let rendered = invoke(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request(
            "blog.render",
            fixture.seeded.user_id,
            json!({"contract": contract.clone(), "draft": draft.clone()}),
        ),
    )
    .await
    .unwrap_or_else(|error| panic!("blog.render refused: {} — {}", error.code, error.detail));
    assert_eq!(rendered.status, 201, "{}", rendered.body);
    let html = rendered.body["output"]["html"]
        .as_str()
        .expect("the rendered html")
        .to_owned();
    assert!(
        html.contains(&format!("research: research/{slug}.toml")),
        "the rendered manifest names its dossier"
    );
    assert!(
        html.contains(&format!(
            "desc: <meta name=\"description\" content=\"{description}\">"
        )),
        "the rendered manifest carries the full desc meta tag"
    );

    // The rendered manifest names its dossier; merge it so both checkers' row-backed dossier
    // read can serve the canonical bytes that `dossier_present: true` now requires.
    let dossier_src = r#"
[meta]
slug = "bounded-queue-pace"
title = "A bounded queue sets the pace"
rqs = ["RQ-1:supports"]

[[source]]
id = "goldratt-goal"

[[source.claim]]
text = "A bounded queue sets the pace of the whole line."
chapters = "ch. 4"
pages = "pp. 1-2"
"#;
    let merged = invoke(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request(
            "blog.dossier_merge",
            fixture.seeded.user_id,
            json!({ "documents": [{ "toml": dossier_src }] }),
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
    let dossier_toml = merged.body["output"]["dossier"]["toml"]
        .as_str()
        .expect("the canonical merged dossier TOML")
        .to_owned();

    let check_input = |source: &str| {
        json!({
            "vocabulary": vocabulary.clone(),
            "article": {
                "slug": slug,
                "source": source,
                "og_cards": [format!("blog-{slug}")],
                "dossier_present": true,
                "dossier_toml": dossier_toml.clone()
            }
        })
    };
    let report = invoke(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request("blog.check", fixture.seeded.user_id, check_input(&html)),
    )
    .await
    .unwrap_or_else(|error| panic!("blog.check refused: {} — {}", error.code, error.detail))
    .body["output"]
        .clone();
    assert_eq!(
        report["ok"],
        json!(true),
        "the real blog.check passes: {report}"
    );
    assert_eq!(
        report["findings"],
        json!([]),
        "the rendered article carries no finding: {report}"
    );

    // `blog.contract_check` (the richer §11 contract) over the same rendered bytes with the
    // declared 1200×630 OG card: only the PNG signature + IHDR dimensions are probed.
    let mut png = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    png.extend_from_slice(&[0, 0, 0, 13]);
    png.extend_from_slice(b"IHDR");
    png.extend_from_slice(&1200u32.to_be_bytes());
    png.extend_from_slice(&630u32.to_be_bytes());
    let corpus = invoke(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request(
            "blog.contract_check",
            fixture.seeded.user_id,
            json!({
                "vocabulary": vocabulary.clone(),
                "articles": [{
                    "slug": slug,
                    "source": html.clone(),
                    "og_card_png_base64": base64::engine::general_purpose::STANDARD.encode(&png),
                    "dossier_toml": dossier_toml.clone(),
                    "dossier_present": true
                }]
            }),
        ),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "blog.contract_check refused: {} — {}",
            error.code, error.detail
        )
    })
    .body["output"]
        .clone();
    assert_eq!(
        corpus["articles"][0]["findings"],
        json!([]),
        "the rendered article passes the contract check: {corpus}"
    );

    // Warning/error alignment: `require_clean` blocks on errors only. A warning-only article
    // (a short share-text) still passes the gate and returns its warn finding.
    let warning_html = html.replace(
        "share-text: The bounded queue sets the pace of the whole line. #throughput",
        "share-text: Short copy. #throughput",
    );
    assert_ne!(
        warning_html, html,
        "the short share-text tamper changed the html"
    );
    let warned = invoke(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request(
            "blog.contract_check",
            fixture.seeded.user_id,
            json!({
                "vocabulary": vocabulary.clone(),
                "require_clean": true,
                "articles": [{
                    "slug": slug,
                    "source": warning_html,
                    "og_card_png_base64": base64::engine::general_purpose::STANDARD.encode(&png),
                    "dossier_toml": dossier_toml.clone(),
                    "dossier_present": true
                }]
            }),
        ),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "a warning-only article must pass require_clean: {} — {}",
            error.code, error.detail
        )
    });
    assert_eq!(warned.status, 200, "{}", warned.body);
    let findings = warned.body["output"]["articles"][0]["findings"]
        .as_array()
        .expect("findings array");
    assert!(
        findings
            .iter()
            .any(|finding| finding["rule"] == "share.short" && finding["level"] == "warn"),
        "the warn finding is still reported: {}",
        warned.body
    );
    assert!(
        findings.iter().all(|finding| finding["level"] != "error"),
        "warnings do not become errors: {}",
        warned.body
    );

    // -- contract_build refuses the invalid brief/manifest inputs with their own codes ---------
    let mut bad_description = build_input.clone();
    bad_description["manifest"]["description"] = json!("too short");
    expect_refusal(
        &fixture.pg,
        &fixture.seeded,
        "blog.contract_build",
        bad_description,
        "description_out_of_range",
    )
    .await;
    let mut bad_title = build_input.clone();
    bad_title["manifest"]["title"] = json!("Tiny");
    expect_refusal(
        &fixture.pg,
        &fixture.seeded,
        "blog.contract_build",
        bad_title,
        "title_out_of_range",
    )
    .await;
    let mut bad_topic = build_input.clone();
    bad_topic["manifest"]["topics"] = json!("throughput, invented-topic");
    expect_refusal(
        &fixture.pg,
        &fixture.seeded,
        "blog.contract_build",
        bad_topic,
        "vocab_unknown_topic",
    )
    .await;
    let mut bad_role = build_input.clone();
    bad_role["manifest"]["roles"] = json!("invented-role:primary");
    expect_refusal(
        &fixture.pg,
        &fixture.seeded,
        "blog.contract_build",
        bad_role,
        "vocab_unknown_role",
    )
    .await;

    // -- render refuses a contract with missing research ---------------------------------------
    let mut missing_research = contract.clone();
    missing_research["research"] = json!("");
    expect_refusal(
        &fixture.pg,
        &fixture.seeded,
        "blog.render",
        json!({"contract": missing_research, "draft": draft}),
        "research_invalid",
    )
    .await;

    // -- the real checker catches each defect on tampered HTML with its rule id ----------------
    let cases: Vec<(String, &str)> = vec![
        (
            html.replace(
                &format!("desc: <meta name=\"description\" content=\"{description}\">\n"),
                "desc: plain text\n",
            ),
            "desc.tag",
        ),
        (
            html.replace(
                &format!("desc: <meta name=\"description\" content=\"{description}\">\n"),
                "desc: <meta name=\"description\" content=\"too short\">\n",
            ),
            "desc.range",
        ),
        (
            html.replace(&format!("research: research/{slug}.toml\n"), ""),
            "research.required",
        ),
        (
            html.replace("title: A bounded queue sets the pace\n", "title: Tiny\n"),
            "title.range",
        ),
        (
            html.replace(
                "topics: throughput, determinism\n",
                "topics: throughput, invented-topic\n",
            ),
            "vocab.unknown_topic",
        ),
        (
            html.replace(
                "roles: principal-admin:primary\n",
                "roles: invented-role:primary\n",
            ),
            "vocab.unknown_role",
        ),
    ];
    for (tampered, rule) in cases {
        assert_ne!(tampered, html, "the tamper changed the html for {rule}");
        let report = invoke(
            &fixture.pg.runtime,
            registry(),
            fixture.seeded.tenant,
            blog_support::request("blog.check", fixture.seeded.user_id, check_input(&tampered)),
        )
        .await
        .unwrap_or_else(|error| panic!("blog.check refused: {} — {}", error.code, error.detail))
        .body["output"]
            .clone();
        assert_eq!(report["ok"], json!(false), "{rule}: {report}");
        assert!(
            report["findings"]
                .as_array()
                .is_some_and(|findings| findings.iter().any(|finding| finding["rule"] == rule)),
            "the real checker catches {rule}: {report}"
        );
    }
}

// ── deliverable 5: the P4 scenarios through the process and workflow engines ────────────────

/// `@verify=P4.1` — a commissioned run through the process engine starts one `blog.research`
/// child carrying claim/rqs/sources/artefacts and records its child run id.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn brief_feeds_the_research_child() {
    let _guard = PIPELINE_SERIAL.lock().await;
    let fixture = pipeline_fixture("p41").await;
    let slug = "brief-feeds-research";
    let (run, _card, _) = commission(
        &fixture,
        slug,
        brief(
            PIPELINE_CLAIM,
            &["RQ-1:supports", "RQ-2:complicates"],
            &["goldratt-goal", "msp-5"],
            &["metric:rework_rate"],
        ),
    )
    .await;

    execute_process_step(&fixture.pg, &fixture.seeded, run, 1).await;
    let (status, _input, vocabulary, error) = step_row(&fixture.pg, &fixture.seeded, run, 1).await;
    assert_eq!(status, "succeeded", "vocabulary fetch: {error:?}");
    assert!(
        vocabulary["taxonomy"]["topics"]
            .as_array()
            .is_some_and(|topics| topics.contains(&json!("throughput"))),
        "step 1 fetches the pinned taxonomy before research: {vocabulary}"
    );
    execute_process_step(&fixture.pg, &fixture.seeded, run, 2).await;
    let (status, _input, output, error) = step_row(&fixture.pg, &fixture.seeded, run, 2).await;
    assert_eq!(status, "running", "{error:?}");
    let child_id = output["child_run_id"]
        .as_str()
        .expect("the step records the child run id");
    let child_uuid = Uuid::parse_str(child_id).expect("child uuid");

    let kids = children(&fixture.pg, &fixture.seeded, run).await;
    assert_eq!(kids.len(), 1, "exactly one research child: {kids:?}");
    let (kid, key, inputs, _status) = &kids[0];
    assert_eq!(kid.to_string(), child_id);
    assert_eq!(key.as_deref(), Some("blog.research"));
    assert_eq!(
        inputs["vocabulary"], vocabulary,
        "the research child receives the fetched vocabulary: {inputs}"
    );
    assert_eq!(inputs["claim"], json!(PIPELINE_CLAIM), "{inputs}");
    assert_eq!(
        inputs["rqs"],
        json!(["RQ-1:supports", "RQ-2:complicates"]),
        "{inputs}"
    );
    assert_eq!(
        inputs["sources"],
        json!(["goldratt-goal", "msp-5"]),
        "{inputs}"
    );
    assert_eq!(
        inputs["artefacts"],
        json!(["metric:rework_rate"]),
        "{inputs}"
    );
    assert_eq!(inputs["rqs_text"], json!("RQ-1:supports, RQ-2:complicates"));
    // The child is attached to the parent run tree.
    let parent: Option<Uuid> =
        sqlx::query_scalar("SELECT parent_run_id FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(fixture.seeded.tenant_id)
            .bind(child_uuid)
            .fetch_one(&fixture.pg.super_pool)
            .await
            .expect("child parent");
    assert_eq!(parent, Some(run));
}

/// `@verify=P4.2` — the research child's last output carries beat_slices for the core beats +
/// dossier + outline, and the authoring child receives those slice ids.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn research_produces_one_slice_per_beat() {
    let _guard = PIPELINE_SERIAL.lock().await;
    let fixture = pipeline_fixture("p42").await;
    let slug = "research-produces-slices";
    let (run, _card, _) = commission(
        &fixture,
        slug,
        brief(
            PIPELINE_CLAIM,
            &["RQ-1:supports", "RQ-2:complicates"],
            &["goldratt-goal", "msp-5"],
            &[],
        ),
    )
    .await;

    execute_process_step(&fixture.pg, &fixture.seeded, run, 1).await;
    let (status, _input, _vocabulary, error) = step_row(&fixture.pg, &fixture.seeded, run, 1).await;
    assert_eq!(status, "succeeded", "vocabulary fetch: {error:?}");
    let (status, error, Some(research), child_status) =
        drive_call_step(&fixture.pg, &fixture.seeded, run, 2).await
    else {
        panic!("the research call step did not start a child");
    };
    assert_eq!(child_status.as_deref(), Some("succeeded"), "{error:?}");
    assert_eq!(status, "succeeded", "{error:?}");

    let research_output = last_workflow_output(&fixture.pg, &fixture.seeded, research).await;
    // The outline planner mapped all seven beats (the four core beats plus the three optional
    // beats with ids); every mapped beat has its own stored slice.
    let mapped_beats: BTreeSet<&str> = [
        "claim",
        "classical",
        "transfer",
        "mechanism",
        "evidence",
        "frontier",
        "action",
    ]
    .into_iter()
    .collect();
    let beat_slices = research_output["beat_slices"]
        .as_object()
        .expect("the research hand-off carries beat_slices");
    let sliced_beats: BTreeSet<&str> = beat_slices.keys().map(String::as_str).collect();
    assert_eq!(
        sliced_beats, mapped_beats,
        "one slice per beat the outline maps (core + optional beats with ids): {research_output}"
    );
    let carried_claims = research_output["claim_ids"]
        .as_object()
        .expect("the hand-off carries the beat→claim map");
    let carried_beats: BTreeSet<&str> = carried_claims.keys().map(String::as_str).collect();
    assert_eq!(
        carried_beats, mapped_beats,
        "the beat→claim map names every mapped beat"
    );
    assert!(
        research_output["dossier"]["toml"].is_string(),
        "the hand-off carries the merged dossier: {research_output}"
    );
    assert!(
        research_output["outline"].is_string(),
        "the hand-off carries the outline: {research_output}"
    );
    let mut slice_ids: Vec<Uuid> = Vec::new();
    for (beat, id) in beat_slices {
        let uuid = Uuid::parse_str(id.as_str().expect("a slice document id")).expect("slice uuid");
        let exists: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM document WHERE tenant_id = $1 AND id = $2)",
        )
        .bind(fixture.seeded.tenant_id)
        .bind(uuid)
        .fetch_one(&fixture.pg.super_pool)
        .await
        .expect("slice document lookup");
        assert!(exists, "the {beat} slice document {uuid} exists");
        slice_ids.push(uuid);
    }
    assert_eq!(
        slice_ids.len(),
        mapped_beats.len(),
        "one stored slice per mapped beat: {slice_ids:?}"
    );
    // Step 1 fetched the vocabulary, step 3 builds the validated contract, step 4 starts the
    // authoring child with the research slices.
    execute_process_step(&fixture.pg, &fixture.seeded, run, 3).await;
    let (status, _input, contract, error) = step_row(&fixture.pg, &fixture.seeded, run, 3).await;
    assert_eq!(status, "succeeded", "contract build: {error:?}");
    assert_eq!(contract["og_slug"], json!(format!("blog-{slug}")));

    execute_process_step(&fixture.pg, &fixture.seeded, run, 4).await;
    let (_status, _input, out, error) = step_row(&fixture.pg, &fixture.seeded, run, 4).await;
    assert!(error.is_none(), "{error:?}");
    let authoring_id = out["child_run_id"]
        .as_str()
        .expect("the authoring call records its child id");
    let authoring = children(&fixture.pg, &fixture.seeded, run)
        .await
        .into_iter()
        .find(|(id, _, _, _)| id.to_string() == authoring_id)
        .expect("the authoring child");
    assert_eq!(authoring.1.as_deref(), Some("blog.divergent_authoring"));
    let authoring_inputs = &authoring.2;
    assert_eq!(
        authoring_inputs["beat_slices"], research_output["beat_slices"],
        "the authoring child receives the research slice ids: {authoring_inputs}"
    );
    assert_eq!(
        authoring_inputs["outline"], research_output["outline"],
        "the authoring child receives the outline"
    );
    assert_eq!(authoring_inputs["claim"], json!(PIPELINE_CLAIM));
    assert_eq!(authoring_inputs["contract"], contract);
    assert_eq!(
        authoring_inputs["commission"]["requested_framings"],
        json!(3),
        "requested_framings defaults to 3"
    );
}

/// `@verify=P4.3` — a NEEDS-SPLIT from research fails the run with the typed code and no later
/// child starts.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn refused_stage_stops_the_chain() {
    let _guard = PIPELINE_SERIAL.lock().await;
    let fixture = pipeline_fixture("p43").await;
    // Two questions against one source: `blog.research_plan` returns NEEDS-SPLIT.
    let (run, _card, _) = commission(
        &fixture,
        "refused-stage-stops-chain",
        brief(
            PIPELINE_CLAIM,
            &["RQ-1:supports", "RQ-2:complicates"],
            &["goldratt-goal"],
            &[],
        ),
    )
    .await;

    execute_process_step(&fixture.pg, &fixture.seeded, run, 1).await;
    let (status, _input, _vocabulary, error) = step_row(&fixture.pg, &fixture.seeded, run, 1).await;
    assert_eq!(status, "succeeded", "vocabulary fetch: {error:?}");
    let (status, error, Some(research), child_status) =
        drive_call_step(&fixture.pg, &fixture.seeded, run, 2).await
    else {
        panic!("the research call step did not start a child");
    };
    assert_eq!(child_status.as_deref(), Some("failed"), "{error:?}");
    assert_eq!(status, "failed", "the parent step fails: {error:?}");
    assert_eq!(
        run_status(&fixture.pg, &fixture.seeded, run).await,
        "failed"
    );
    let (class, message) = run_error(&fixture.pg, &fixture.seeded, run).await;
    assert_eq!(class.as_deref(), Some("process_step_failed"), "{message:?}");
    let message = message.unwrap_or_default();
    assert!(
        message.contains("needs_split"),
        "the run fails with the child's typed code: {message}"
    );
    // The research child's failed step carries the typed refusal.
    let child_error: Option<String> = sqlx::query_scalar(
        "SELECT error FROM run_step WHERE tenant_id = $1 AND run_id = $2 AND status = 'failed'
          ORDER BY position DESC, attempt DESC LIMIT 1",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(research)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("the child's failed step error");
    assert_eq!(child_error.as_deref(), Some("needs_split"));

    // No later child (authoring or review) exists.
    let kids = children(&fixture.pg, &fixture.seeded, run).await;
    assert_eq!(kids.len(), 1, "only the research child started: {kids:?}");
    assert_eq!(kids[0].1.as_deref(), Some("blog.research"));
    // No later process step executed (step 1 was the vocabulary fetch; research is step 2).
    let later: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM run_step WHERE tenant_id = $1 AND run_id = $2 AND position > 2
          AND status = 'succeeded'",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(run)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("later steps");
    assert_eq!(later, 0, "no later step succeeded");
}

/// `@verify=P4.4` — the review child's inputs carry article, body, dossier_toml, vocabulary and
/// slug; a convergence failure fails the run naming the sentence.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_sees_the_authored_draft() {
    let _guard = PIPELINE_SERIAL.lock().await;
    let fixture = pipeline_fixture("p44").await;
    let slug = "review-sees-authored-draft";
    let (run, _card, _) = commission(
        &fixture,
        slug,
        brief(
            PIPELINE_CLAIM,
            &["RQ-1:supports", "RQ-2:complicates"],
            &["goldratt-goal", "msp-5"],
            &[],
        ),
    )
    .await;

    execute_process_step(&fixture.pg, &fixture.seeded, run, 1).await;
    let (status, _input, vocabulary, error) = step_row(&fixture.pg, &fixture.seeded, run, 1).await;
    assert_eq!(status, "succeeded", "vocabulary fetch: {error:?}");
    let (status, error, Some(research), child_status) =
        drive_call_step(&fixture.pg, &fixture.seeded, run, 2).await
    else {
        panic!("research child did not start");
    };
    assert_eq!(child_status.as_deref(), Some("succeeded"), "{error:?}");
    assert_eq!(status, "succeeded", "{error:?}");
    let research_output = last_workflow_output(&fixture.pg, &fixture.seeded, research).await;
    let dossier_toml = research_output["dossier"]["toml"]
        .as_str()
        .expect("the research hand-off dossier TOML")
        .to_owned();

    execute_process_step(&fixture.pg, &fixture.seeded, run, 3).await;
    let (status, _input, contract, error) = step_row(&fixture.pg, &fixture.seeded, run, 3).await;
    assert_eq!(status, "succeeded", "contract build: {error:?}");

    let (status, error, Some(authoring), child_status) =
        drive_call_step(&fixture.pg, &fixture.seeded, run, 4).await
    else {
        panic!("authoring child did not start");
    };
    assert_eq!(child_status.as_deref(), Some("succeeded"), "{error:?}");
    assert_eq!(status, "succeeded", "{error:?}");
    let authoring_output = last_workflow_output(&fixture.pg, &fixture.seeded, authoring).await;
    let rendered_html = authoring_output["html"]
        .as_str()
        .expect("the authoring hand-off HTML");
    let rendered_body = authoring_output["body"]
        .as_str()
        .expect("the authoring hand-off body");

    // Start the review child (step 5) and inspect the inputs it was started with.
    execute_process_step(&fixture.pg, &fixture.seeded, run, 5).await;
    let (_status, _input, out, error) = step_row(&fixture.pg, &fixture.seeded, run, 5).await;
    assert!(error.is_none(), "{error:?}");
    let review_id = out["child_run_id"]
        .as_str()
        .expect("the review call records its child id");
    let review = children(&fixture.pg, &fixture.seeded, run)
        .await
        .into_iter()
        .find(|(id, _, _, _)| id.to_string() == review_id)
        .expect("the review child");
    assert_eq!(review.1.as_deref(), Some("blog.review"));
    let inputs = &review.2;
    assert_eq!(
        inputs["article"]["source"],
        json!(rendered_html),
        "article is the authored HTML: {inputs}"
    );
    assert_eq!(inputs["article"]["slug"], json!(slug));
    assert_eq!(
        inputs["article"]["og_cards"],
        json!([format!("blog-{slug}")]),
        "the review check input names the OG card the article declares: {inputs}"
    );
    assert_eq!(
        inputs["article"]["dossier_present"],
        json!(true),
        "the review check input says the named dossier exists: {inputs}"
    );
    assert_eq!(
        inputs["article"]["dossier_toml"],
        json!(dossier_toml),
        "the review check input carries the dossier bytes the ledger checks: {inputs}"
    );
    assert_eq!(inputs["body"], json!(rendered_body));
    assert_eq!(inputs["dossier_toml"], json!(dossier_toml));
    assert_eq!(
        inputs["beat_slices"], research_output["beat_slices"],
        "the review child receives the research child's per-beat slice ids: {inputs}"
    );
    assert!(
        inputs.get("failing_beat").is_none() && inputs.get("dossier_slice").is_none(),
        "the review child carries no constant failing beat and no whole-dossier slice: {inputs}"
    );
    assert_eq!(inputs["vocabulary"], vocabulary);
    assert_eq!(inputs["slug"], json!(slug));
    assert_eq!(inputs["writer_run"], json!(authoring.to_string()));
    assert_eq!(inputs["contract"], contract);
    assert!(
        inputs["questions"].as_array().is_some_and(|q| q.len() == 3),
        "the authored questions travel into review: {inputs}"
    );

    // A failed convergence fails the review child and the parent run naming the sentence.
    fixture.inference.set_converge_fail(true);
    let review_uuid = review.0;
    let review_status = settle_workflow(&fixture.pg, &fixture.seeded, review_uuid).await;
    assert_eq!(
        review_status, "failed",
        "the convergence failure fails the review child"
    );
    execute_process_step(&fixture.pg, &fixture.seeded, run, 5).await;
    let (status, _input, _out, error) = step_row(&fixture.pg, &fixture.seeded, run, 5).await;
    assert_eq!(status, "failed", "{error:?}");
    assert_eq!(
        run_status(&fixture.pg, &fixture.seeded, run).await,
        "failed"
    );
    let (_class, message) = run_error(&fixture.pg, &fixture.seeded, run).await;
    let message = message.unwrap_or_default();
    assert!(
        message.contains("review_terminal_fail"),
        "the parent run carries the child's terminal review refusal: {message}"
    );
    assert!(
        message.contains("The classical account treats throughput as the sum of local speeds."),
        "the failure names the failed sentence: {message}"
    );
    // The final cards.move never ran: the card stays in the active lane.
    let later: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM run_step WHERE tenant_id = $1 AND run_id = $2 AND position = 6
          AND status = 'succeeded'",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(run)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("step 6 rows");
    assert_eq!(later, 0, "no later stage ran after the review failure");
}

/// `@verify=P4.5` `@verify=VCP.13` — the full process reaches the validated publish plan and
/// stops at publish (transport faked, no outward PR, no merge), carrying the research captures.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn full_run_reaches_the_validated_publish_plan() {
    let _guard = PIPELINE_SERIAL.lock().await;
    let fixture = pipeline_fixture("full-run").await;
    let repository_id = publish_repository(&fixture).await;
    let register_base = "# Research questions\n\n\
        RQ-1 — Determinism pays\n\n\
        status: open\n\
        articles: —\n\n\
        RQ-2 — The frameworks transfer\n\n\
        status: open\n\
        articles: —\n";
    fixture
        .github
        .add_base_file("docs/blog/research-questions.md", register_base.as_bytes());
    let slug = "full-run-publishes";
    let (run, _card, _) = commission_with_publish(
        &fixture,
        slug,
        brief(
            PIPELINE_CLAIM,
            &["RQ-1:supports", "RQ-2:context"],
            &["goldratt-goal", "msp-5"],
            &[],
        ),
        Some(repository_id),
        Some("main"),
    )
    .await;

    let steps = drive_process_to(&fixture.pg, &fixture.seeded, run, 9).await;
    let failed: Vec<_> = steps
        .iter()
        .filter(|(_, status, _)| status != "succeeded")
        .collect();
    assert!(
        failed.is_empty(),
        "every process step succeeds: {steps:?}; run error {:?}",
        run_error(&fixture.pg, &fixture.seeded, run).await
    );
    assert_eq!(
        run_status(&fixture.pg, &fixture.seeded, run).await,
        "succeeded"
    );

    // The publish step's resolved input is the validated five-file plan (four artefacts + the
    // register edit).
    let (status, input, output, error) = step_row(&fixture.pg, &fixture.seeded, run, 9).await;
    assert_eq!(status, "succeeded", "{error:?}");
    let files = input["files"]
        .as_array()
        .expect("the resolved publish plan");
    assert_eq!(files.len(), 5, "{input}");
    let paths: BTreeSet<&str> = files
        .iter()
        .filter_map(|file| file["repo_path"].as_str())
        .collect();
    for path in [
        format!("blog/{slug}.html"),
        format!("docs/blog/research/{slug}.toml"),
        format!("assets/og/blog-{slug}.png"),
        "docs/blog/BACKLOG.md".to_owned(),
        "docs/blog/research-questions.md".to_owned(),
    ] {
        assert!(
            paths.contains(path.as_str()),
            "the plan carries {path}: {paths:?}"
        );
    }
    let register = files
        .iter()
        .find(|file| file["repo_path"] == json!("docs/blog/research-questions.md"))
        .expect("the register entry");
    assert_eq!(
        register["register_edit"]["rqs"],
        json!(["RQ-1:context, RQ-2:context"]),
        "the plan carries the effective contract RQs; RegisterEditIn splits the contract's comma-separated string inside its array schema"
    );
    assert_eq!(register["register_edit"]["article_slug"], json!(slug));

    // The publish ran against the fake transport: one PR exists only in the stub, never merged.
    assert_eq!(output["branch"], json!(format!("blog/{slug}")));
    assert_eq!(
        fixture.github.open_pull_count(),
        1,
        "the fake transport holds the one PR"
    );
    assert_eq!(fixture.github.count("POST", "/pulls"), 1, "one press");
    assert_eq!(
        fixture.github.count("POST", "/git/commits"),
        1,
        "one commit"
    );
    assert_eq!(fixture.github.count("POST", "/git/refs"), 1, "one branch");
    assert!(
        fixture.github.merge_calls().is_empty(),
        "conveyor never merges: {:?}",
        fixture.github.merge_calls()
    );

    // The register edit was applied deterministically to the base bytes: one entry per effective
    // manifest RQ with that RQ's own stance. The fake dossier carries only a repo_path artefact,
    // so the contract caps evidence to hypothesis and downgrades RQ-1 supports to context; the
    // register status therefore stays open (#3275 moves status only on demonstrated/measured).
    let expected_register = register_base
        .replacen(
            "articles: —\n",
            &format!("articles: `{slug}` (context)\n"),
            1,
        )
        .replacen(
            "articles: —\n",
            &format!("articles: `{slug}` (context)\n"),
            1,
        );
    let applied = fixture
        .github
        .created_file_bytes("docs/blog/research-questions.md")
        .expect("the register file in the created tree");
    assert_eq!(
        String::from_utf8(applied).expect("utf-8"),
        expected_register
    );
    let dossier = fixture
        .github
        .created_file_bytes(&format!("docs/blog/research/{slug}.toml"))
        .expect("the research dossier in the created tree");
    let dossier = String::from_utf8(dossier).expect("utf-8");
    assert!(
        dossier.contains(&format!("slug = \"{slug}\"")),
        "the site dossier carries its meta slug: {dossier}"
    );

    // The research child's captures travelled in the same publish PR: each .md holds the
    // capture document bytes, its sidecar and web/index.json hash to the published bytes.
    let web_dir = format!("docs/blog/research/{slug}/web/");
    let index_bytes = fixture
        .github
        .created_file_bytes(&format!("{web_dir}index.json"))
        .expect("web/index.json reaches the created tree");
    let index: Value = serde_json::from_slice(&index_bytes).expect("index.json parses");
    let index_rows = index.as_array().expect("index is an array");
    assert_eq!(index_rows.len(), 2, "{index}");
    for source_id in ["goldratt-goal", "msp-5"] {
        let url = pipeline_capture_url(source_id);
        let stem = conveyor_actions::blog::publish::capture_stem(&url);
        let md_path = format!("{web_dir}{stem}.md");
        let sidecar_path = format!("{web_dir}{stem}.json");
        let md = fixture
            .github
            .created_file_bytes(&md_path)
            .unwrap_or_else(|| panic!("capture markdown reaches the tree: {md_path}"));
        assert!(
            String::from_utf8(md.clone())
                .expect("capture markdown is UTF-8")
                .contains(source_id),
            "the .md holds the source capture bytes"
        );
        assert!(
            fixture.github.created_file_bytes(&sidecar_path).is_some(),
            "the capture sidecar reaches the tree: {sidecar_path}"
        );
        let row = index_rows
            .iter()
            .find(|row| row["url"] == json!(url))
            .unwrap_or_else(|| panic!("index row for {url}: {index}"));
        assert_eq!(row["text_path"], json!(md_path));
        assert_eq!(
            row["text_sha256"],
            json!(conveyor_blog::sha256_hex(&md)),
            "index hash matches the published markdown"
        );
    }
    assert!(
        !input["captures"].is_null()
            && input["captures"]
                .as_array()
                .is_some_and(|rows| rows.len() == 2),
        "step 9 resolved the research child's captures: {input}"
    );

    // The process stops at publish: no later step ran.
    let later: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM run_step WHERE tenant_id = $1 AND run_id = $2 AND position > 9",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(run)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("later steps");
    assert_eq!(later, 0, "publish is the final step");
}

/// `@verify=P4.5` — a plan missing one of the four artefacts, and a contract-check failure, are
/// refused with their typed codes and zero branch/commit/PR transport calls.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn publish_refuses_before_transport() {
    let _guard = PIPELINE_SERIAL.lock().await;
    let fixture = pipeline_fixture("p45").await;

    // A plan missing three of the four artefacts is refused before any transport call.
    let refused = invoke_with_build(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request(
            "blog.publish",
            fixture.seeded.user_id,
            json!({
                "repository_id": Uuid::now_v7(),
                "base": "main",
                "slug": "missing-artefacts",
                "files": [
                    {"repo_path": "blog/missing-artefacts.html", "document_id": Uuid::now_v7()}
                ],
            }),
        ),
        Default::default(),
        fixture.github.sources(),
    )
    .await
    .expect_err("an incomplete plan is refused");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "plan_incomplete", "{refused:?}");
    assert!(
        fixture.github.calls().is_empty(),
        "no transport call precedes the plan refusal: {:?}",
        fixture.github.calls()
    );

    // A contract-check failure refuses with its typed code.
    let vocabulary = invoke_with_build(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request(
            "blog.vocabulary_fetch",
            fixture.seeded.user_id,
            json!({"repo": "nonagenticai/nonagentic_homepage", "reference": PIPELINE_SOURCE_REF}),
        ),
        Default::default(),
        fixture.github.sources(),
    )
    .await
    .expect("vocabulary")
    .body["output"]
        .clone();
    let og = invoke(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request(
            "blog.og_render",
            fixture.seeded.user_id,
            json!({
                "title": "A bounded queue sets the pace",
                "claim": PIPELINE_CLAIM,
                "series": "research",
                "audience": "leader",
                "og_slug": "blog-contract-check-failure",
            }),
        ),
    )
    .await
    .expect("the OG card renders");
    let og_document_id = og.body["output"]["document_id"]
        .as_str()
        .expect("the OG document id");
    let posts_before = fixture
        .github
        .calls()
        .iter()
        .filter(|call| call.method != "GET")
        .count();
    let failed = invoke(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request(
            "blog.contract_check",
            fixture.seeded.user_id,
            json!({
                "vocabulary": vocabulary,
                "require_clean": true,
                "articles": [{
                    "slug": "contract-check-failure",
                    "source": "<html>no manifest block</html>",
                    "og_card_document_id": og_document_id,
                }],
            }),
        ),
    )
    .await
    .expect_err("a contract-check finding refuses the gate");
    assert_eq!(failed.status, 422, "{failed:?}");
    assert_eq!(failed.code, "contract_failed", "{failed:?}");
    assert_eq!(
        fixture
            .github
            .calls()
            .iter()
            .filter(|call| call.method != "GET")
            .count(),
        posts_before,
        "no branch/commit/PR transport call on a contract-check failure"
    );
    assert_eq!(fixture.github.count("POST", "/git/refs"), 0);
    assert_eq!(fixture.github.count("POST", "/git/commits"), 0);
    assert_eq!(fixture.github.count("POST", "/pulls"), 0);
    assert!(fixture.github.merge_calls().is_empty());
}

/// `blog.review_recheck` refusal branches and the legacy `attempt`-only path.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_recheck_refusals_and_legacy_attempt_path() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-recheck", "alice", "Alice").await;
    let failed_check = json!({
        "slug": "recheck",
        "ok": false,
        "findings": [{
            "rule": "transfer.boundary",
            "level": "error",
            "slug": "recheck",
            "message": "the transfer beat still fails"
        }],
        "evidence": {
            "words": 10,
            "sections": [],
            "first_40_words": "the first words",
            "beats_present": [],
            "claim": "a claim",
            "generated": false
        }
    });
    let call = |input: Value| {
        let pg = &pg;
        let seeded = &seeded;
        let input = input.clone();
        async move {
            invoke(
                &pg.runtime,
                registry(),
                seeded.tenant,
                blog_support::request("blog.review_recheck", seeded.user_id, input),
            )
            .await
        }
    };

    // Neither an attempt nor a check source.
    let required = call(json!({"state": {}}))
        .await
        .expect_err("no attempt source refuses");
    assert_eq!(required.code, "attempt_required", "{required:?}");

    // Both sources supplied.
    let conflict = call(json!({
        "state": {},
        "attempt": {"StillFailing": {"verdict": "fail", "finding": "x"}},
        "check": failed_check
    }))
    .await
    .expect_err("both attempt and check refuses");
    assert_eq!(conflict.code, "attempt_conflict", "{conflict:?}");

    // A failed check without the editor's verdict.
    let missing_verdict = call(json!({"state": {}, "check": failed_check}))
        .await
        .expect_err("a failed check needs a verdict");
    assert_eq!(
        missing_verdict.code, "verdict_required",
        "{missing_verdict:?}"
    );

    // A failed check whose editor verdict is not an EditorVerdict.
    let unreadable = call(json!({
        "state": {},
        "check": failed_check,
        "verdict": "not an editor verdict"
    }))
    .await
    .expect_err("an unreadable verdict refuses");
    assert_eq!(unreadable.code, "verdict_unreadable", "{unreadable:?}");

    // The legacy `attempt`-only path still records an Attempt and derives the decision.
    let legacy = call(json!({"state": {}, "attempt": "\"Passed\""}))
        .await
        .expect("the legacy attempt path accepts a JSON-text Attempt");
    assert_eq!(legacy.status, 200, "{}", legacy.body);
    assert_eq!(legacy.body["output"]["decision"], json!("Passed"));
    assert_eq!(legacy.body["output"]["state"]["attempts"], json!(1));

    // A fourth attempt is refused `recheck_exhausted`.
    let exhausted = call(json!({
        "state": {"attempts": 3, "last": "fail", "passed": false},
        "attempt": {"StillFailing": {"verdict": "fail", "finding": "x"}}
    }))
    .await
    .expect_err("a fourth attempt is refused");
    assert_eq!(exhausted.status, 422, "{exhausted:?}");
    assert!(
        exhausted
            .errors
            .iter()
            .any(|error| error.code == "recheck_exhausted"),
        "{exhausted:?}"
    );

    // A clean mechanical check with a failing editor verdict is NOT Passed: B06 re-runs the L2
    // editor on the fixed article, so the fresh verdict blocks the pass.
    let clean_check = json!({
        "slug": "recheck",
        "ok": true,
        "findings": [],
        "evidence": {
            "words": 10,
            "sections": [],
            "first_40_words": "the first words",
            "beats_present": [],
            "claim": "a claim",
            "generated": false
        }
    });
    let l2_fail = call(json!({
        "state": {},
        "check": clean_check,
        "verdict": "{\"row\":\"evidence\",\"verdict\":\"fail\",\"quote\":\"a quoted sentence\",\"reason\":\"row 6 is unmet\"}",
        "convergence": {"ok": true, "failing": [], "resolved": 1}
    }))
    .await
    .expect("the check reports StillFailing");
    assert_eq!(l2_fail.status, 200, "{}", l2_fail.body);
    assert_eq!(
        l2_fail.body["output"]["decision"],
        json!("Recheck"),
        "a clean check with a failing editor verdict needs another attempt: {}",
        l2_fail.body
    );
    assert_eq!(l2_fail.body["output"]["state"]["last"], json!("fail"));

    // A check+verdict without the re-run convergence is refused: the fact gate cannot be
    // bypassed on the check path.
    let missing_convergence = call(json!({
        "state": {},
        "check": clean_check,
        "verdict": "{\"row\":\"evidence\",\"verdict\":\"pass\",\"quote\":\"a quoted sentence\",\"reason\":\"row 6 is met\"}"
    }))
    .await
    .expect_err("a check result without convergence is refused");
    assert_eq!(
        missing_convergence.code, "convergence_required",
        "{missing_convergence:?}"
    );

    // A clean check, a clearing editor verdict and an ok convergence are Passed.
    let both_pass = call(json!({
        "state": {},
        "check": clean_check,
        "verdict": "{\"row\":\"evidence\",\"verdict\":\"pass\",\"quote\":\"a quoted sentence\",\"reason\":\"row 6 is met\"}",
        "convergence": {"ok": true, "failing": [], "resolved": 1}
    }))
    .await
    .expect("the check reports Passed");
    assert_eq!(both_pass.status, 200, "{}", both_pass.body);
    assert_eq!(both_pass.body["output"]["decision"], json!("Passed"));
}

// ── Phase 4 P4.8: the whole chain replays identically ──────────────────────────────────────────

/// One workflow's trace rows: the trace identity and its `(position, kind, record)` rows, named
/// so `WholeChainRun` stays one alias (`clippy::type_complexity` is denied by `-D warnings`).
type WorkflowTraceRows = Vec<(String, Vec<(i32, String, Value)>)>;

/// One completed offline article run: the recorded process trace, every child workflow trace,
/// the published article bytes and the publish snapshot identity.
struct WholeChainRun {
    process_trace: String,
    workflow_traces: Vec<(String, String)>,
    workflow_rows: WorkflowTraceRows,
    article_html: String,
    snapshot_sha: String,
}

/// Drive the whole `blog_article.article` chain to publish against the fake inference and fake
/// Git transport, then record its traces and the published article bytes.
async fn run_whole_chain(
    fixture: &PipelineFixture,
    github: &blog_support::GitHubStub,
    repository_id: Uuid,
    backlog_row: &str,
    slug: &str,
) -> WholeChainRun {
    let (run, _card, _) = commission_row_with_publish(
        fixture,
        backlog_row,
        slug,
        brief(
            PIPELINE_CLAIM,
            &["RQ-1:supports", "RQ-2:context"],
            &["goldratt-goal", "msp-5"],
            &[],
        ),
        Some(repository_id),
        Some("main"),
    )
    .await;

    let steps = drive_process_to(&fixture.pg, &fixture.seeded, run, 9).await;
    let failed: Vec<_> = steps
        .iter()
        .filter(|(_, status, _)| status != "succeeded")
        .collect();
    assert!(
        failed.is_empty(),
        "every process step succeeds: {steps:?}; run error {:?}",
        run_error(&fixture.pg, &fixture.seeded, run).await
    );
    assert_eq!(
        run_status(&fixture.pg, &fixture.seeded, run).await,
        "succeeded"
    );

    // The process trace is the recorded run's steps (masked inputs and outputs, keyed by
    // position/attempt), exported from the stored rows.
    let mut tx = conveyor_store::begin_scoped(&fixture.pg.runtime, fixture.seeded.tenant)
        .await
        .expect("scoped trace read");
    let records = conveyor_actions::process::trace::export_tx(&mut tx, fixture.seeded.tenant, run)
        .await
        .expect("export the process trace");
    tx.commit().await.expect("commit the trace read");
    let process_trace =
        conveyor_actions::process::trace::to_jsonl(&records).expect("serialise the process trace");

    // Every child workflow's trace, keyed by workflow key.
    let mut workflow_traces = Vec::new();
    let mut workflow_rows = Vec::new();
    for (child, key, _inputs, status) in children(&fixture.pg, &fixture.seeded, run).await {
        let Some(key) = key else {
            continue;
        };
        assert_eq!(status, "succeeded", "child {key} succeeded");
        let rows: Vec<(i32, String, Value)> = sqlx::query_as(
            "SELECT position, node_id, input FROM run_step
              WHERE tenant_id = $1 AND run_id = $2 AND node_id IS NOT NULL
              ORDER BY position, attempt",
        )
        .bind(fixture.seeded.tenant_id)
        .bind(child)
        .fetch_all(&fixture.pg.super_pool)
        .await
        .expect("the child workflow rows");
        workflow_rows.push((key.clone(), rows));
        let outcome = invoke(
            &fixture.pg.runtime,
            registry(),
            fixture.seeded.tenant,
            blog_support::request(
                "workflow_traces.export",
                fixture.seeded.user_id,
                json!({"run_id": child.to_string()}),
            ),
        )
        .await
        .unwrap_or_else(|error| {
            panic!(
                "workflow_traces.export refused for {key}: {} — {}",
                error.code, error.detail
            )
        });
        assert_eq!(outcome.status, 200, "{}", outcome.body);
        let jsonl = outcome.body["output"]["jsonl"]
            .as_str()
            .expect("the workflow trace jsonl")
            .to_owned();
        workflow_traces.push((key, jsonl));
    }
    workflow_traces.sort_by(|a, b| a.0.cmp(&b.0));
    workflow_rows.sort_by(|a, b| a.0.cmp(&b.0));

    let (_, _, publish_output, _) = step_row(&fixture.pg, &fixture.seeded, run, 9).await;
    let snapshot_sha = publish_output["snapshot_sha"]
        .as_str()
        .expect("the publish snapshot sha")
        .to_owned();
    let article = github
        .created_file_bytes(&format!("blog/{slug}.html"))
        .expect("the published article bytes");
    WholeChainRun {
        process_trace,
        workflow_traces,
        workflow_rows,
        article_html: String::from_utf8(article).expect("the article is UTF-8"),
        snapshot_sha,
    }
}

/// `@verify=P4.8` — the recorded inputs of a completed offline article run replay identically:
/// the process trace, every child workflow trace and the published article bytes are equal.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_whole_chain_replays_identically() {
    let _guard = PIPELINE_SERIAL.lock().await;
    // One fixture (one tenant) holds the run and its replay: the dossier slice ids are derived
    // from the tenant and content, so a same-tenant replay reproduces the slice ids a replay on
    // the saved inputs reproduces. A fresh fake Git transport keeps the second publish clean.
    let fixture = pipeline_fixture("replay").await;
    let repository_id = publish_repository(&fixture).await;
    let slug = "whole-chain-replay";
    let register_base = "# Research questions\n\n\
        RQ-1 — Determinism pays\n\n\
        status: open\n\
        articles: —\n\n\
        RQ-2 — The frameworks transfer\n\n\
        status: open\n\
        articles: —\n";
    fixture
        .github
        .add_base_file("docs/blog/research-questions.md", register_base.as_bytes());
    let first = run_whole_chain(&fixture, &fixture.github, repository_id, "B-042", slug).await;

    // Free the commissioning key so the replay starts a second project/card/run for the same
    // article row and slug in the same tenant (the old project stays as history).
    sqlx::query(
        "UPDATE project SET key = $3, updated_at = now() WHERE tenant_id = $1 AND key = $2",
    )
    .bind(fixture.seeded.tenant_id)
    .bind("BLOG-B-042-WHOLE-CHAIN-REPLAY")
    .bind("BLOG-B-042-WHOLE-CHAIN-REPLAY-REPLAY")
    .execute(&fixture.pg.super_pool)
    .await
    .expect("release the replay commissioning key");

    let second_github = blog_support::GitHubStub::start().await;
    serve_github_vocabulary(&second_github);
    second_github.add_base_file("docs/blog/research-questions.md", register_base.as_bytes());
    support::set_env("CONVEYOR_GITHUB_API_BASE", &second_github.base);
    let second = run_whole_chain(&fixture, &second_github, repository_id, "B-042", slug).await;

    // The article bytes and publish snapshot are byte-identical across the replay.
    assert_eq!(
        first.article_html, second.article_html,
        "the published article bytes are identical across replays"
    );
    assert_eq!(
        conveyor_blog::sha256_hex(first.article_html.as_bytes()),
        conveyor_blog::sha256_hex(second.article_html.as_bytes()),
        "the article sha256 is identical across replays"
    );
    assert_eq!(
        first.snapshot_sha, second.snapshot_sha,
        "the publish snapshot is identical across replays"
    );

    // The process trace replays identically (masked input/output hashes and effects).
    let process_diff =
        conveyor_actions::process::trace::diff_text(&first.process_trace, &second.process_trace)
            .expect("compare the process traces");
    assert!(
        process_diff.identical(),
        "the process trace differs: {:?}",
        process_diff.deltas
    );

    // Every recorded workflow input replays identically after masking volatile ids.
    assert_eq!(first.workflow_rows.len(), second.workflow_rows.len());
    for ((first_key, first_rows), (second_key, second_rows)) in
        first.workflow_rows.iter().zip(second.workflow_rows.iter())
    {
        assert_eq!(first_key, second_key);
        assert_eq!(first_rows.len(), second_rows.len());
        for (left, right) in first_rows.iter().zip(second_rows.iter()) {
            assert_eq!(left.0, right.0);
            assert_eq!(left.1, right.1);
            let masked_left = conveyor_workflow::trace::mask_value(&left.2);
            let masked_right = conveyor_workflow::trace::mask_value(&right.2);
            assert_eq!(
                masked_left, masked_right,
                "workflow {first_key} row {} ({}) input differs after masking:\nfirst={} second={}",
                left.0, left.1, masked_left, masked_right
            );
        }
    }

    // Every child workflow trace replays identically under the same-system effect diff.
    assert!(
        !first.workflow_traces.is_empty(),
        "the run recorded at least one child workflow trace"
    );
    assert_eq!(
        first.workflow_traces.len(),
        second.workflow_traces.len(),
        "the same child workflows ran"
    );
    for ((first_key, first_jsonl), (second_key, second_jsonl)) in first
        .workflow_traces
        .iter()
        .zip(second.workflow_traces.iter())
    {
        assert_eq!(first_key, second_key);
        let first_records =
            conveyor_actions::workflow::trace::parse_jsonl(first_jsonl).expect("parse first trace");
        let second_records = conveyor_actions::workflow::trace::parse_jsonl(second_jsonl)
            .expect("parse second trace");
        assert!(
            !first_records.is_empty() && !second_records.is_empty(),
            "workflow {first_key} recorded a non-empty child trace"
        );
        let report =
            conveyor_actions::workflow::trace::diff_records(&first_records, &second_records)
                .expect("compare workflow traces");
        assert!(
            report.identical(),
            "workflow {first_key} differs: {:?}",
            report.deltas
        );
    }
}

/// `blog.contract_check` carries the dossier through the same ledger as `blog.check`: an
/// unrecorded PR reference and a disagreeing rq stance surface under the shared rule ids, a
/// manifest without `research:` is `research.required` even when bytes were supplied, and
/// `require_clean` refuses a dirty dossier article with `contract_failed`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn contract_check_enforces_the_dossier_and_require_clean_refuses() {
    let _guard = PIPELINE_SERIAL.lock().await;
    let fixture = pipeline_fixture("contract-dossier").await;
    let vocabulary = invoke_with_build(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request(
            "blog.vocabulary_fetch",
            fixture.seeded.user_id,
            json!({
                "repo": "nonagenticai/nonagentic_homepage",
                "reference": PIPELINE_SOURCE_REF,
            }),
        ),
        Default::default(),
        fixture.stub.sources(),
    )
    .await
    .expect("vocabulary fetch")
    .body["output"]
        .clone();

    let dossier_src = r#"
[meta]
slug = "fields-clean"
title = "Fields clean"
rqs = ["RQ-1:supports"]

[[source]]
id = "msp-5"

[[source.claim]]
text = "A claim about the throughput result."
chapters = "ch. 4"
pages = "pp. 61–74"

[[artefact]]
claim = "A claim about the throughput result."
kind = "pull_request"
ref = "nonagenticai/other#999"
date = "2026-12-01"
"#;
    let merged = invoke(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request(
            "blog.dossier_merge",
            fixture.seeded.user_id,
            json!({ "documents": [{ "toml": dossier_src }] }),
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
    let dossier_toml = merged.body["output"]["dossier"]["toml"]
        .as_str()
        .expect("the canonical merged dossier TOML")
        .to_owned();

    let clean = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/blog/fixtures/contract/fields-clean.html"
    ));
    let og_card = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/blog/fixtures/contract/og-1200x630.png"
    ));
    let og_card = base64::engine::general_purpose::STANDARD.encode(og_card);
    let with_research = clean.replacen(
        "sources: msp-5\n",
        "sources: msp-5\nresearch: research/fields-clean.toml\n",
        1,
    );
    let cited = with_research.replace("</main>", "<!-- PR #123 -->\n</main>");

    let outcome = invoke(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request(
            "blog.contract_check",
            fixture.seeded.user_id,
            json!({
                "vocabulary": vocabulary.clone(),
                "articles": [
                    {
                        "slug": "fields-clean",
                        "source": cited.clone(),
                        "og_card_png_base64": og_card.clone(),
                        "dossier_toml": dossier_toml.clone(),
                        "dossier_present": true,
                    },
                    {
                        "slug": "fields-clean",
                        "source": clean,
                        "og_card_png_base64": og_card.clone(),
                        "dossier_toml": dossier_toml.clone(),
                        "dossier_present": true,
                    },
                ],
            }),
        ),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "blog.contract_check refused: {} — {}",
            error.code, error.detail
        )
    });
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let findings = outcome.body["output"]["articles"][0]["findings"]
        .as_array()
        .expect("the first article's findings");
    let artefacts = findings
        .iter()
        .find(|finding| finding["rule"] == "research.artefacts")
        .unwrap_or_else(|| panic!("research.artefacts expected: {findings:?}"));
    assert_eq!(
        artefacts["message"],
        json!("cites PR #123 but no dossier artefact names it (§13 row 5)")
    );
    let stance = findings
        .iter()
        .find(|finding| finding["rule"] == "research.rq_stance")
        .unwrap_or_else(|| panic!("research.rq_stance expected: {findings:?}"));
    assert_eq!(
        stance["message"],
        json!("rqs: ['RQ-2'] but the dossier records ['RQ-1']")
    );

    let missing_research = outcome.body["output"]["articles"][1]["findings"]
        .as_array()
        .expect("the second article's findings");
    assert!(
        missing_research
            .iter()
            .any(|finding| finding["rule"] == "research.required"),
        "a manifest with no research: dossier is research.required: {missing_research:?}"
    );
    assert!(
        missing_research
            .iter()
            .all(|finding| finding["rule"] != "research.rq_stance"
                && finding["rule"] != "research.artefacts"),
        "supplied dossier bytes do not run the ledger without a valid research: path: {missing_research:?}"
    );

    // The raw (unmerged) bytes have no evidence rows; the action refuses before checking, the
    // same canonicalisation gate `blog.check` applies.
    let unmerged = invoke(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request(
            "blog.contract_check",
            fixture.seeded.user_id,
            json!({
                "vocabulary": vocabulary.clone(),
                "articles": [{
                    "slug": "fields-clean",
                    "source": cited.clone(),
                    "og_card_png_base64": og_card.clone(),
                    "dossier_toml": dossier_src,
                    "dossier_present": true,
                }],
            }),
        ),
    )
    .await
    .expect_err("an unmerged dossier is refused");
    assert_eq!(unmerged.status, 422, "{unmerged:?}");
    assert_eq!(unmerged.code, "dossier_not_merged", "{unmerged:?}");

    let refused = invoke(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        blog_support::request(
            "blog.contract_check",
            fixture.seeded.user_id,
            json!({
                "vocabulary": vocabulary,
                "require_clean": true,
                "articles": [{
                    "slug": "fields-clean",
                    "source": cited,
                    "og_card_png_base64": og_card,
                    "dossier_toml": dossier_toml,
                    "dossier_present": true,
                }],
            }),
        ),
    )
    .await
    .expect_err("a dirty dossier article refuses require_clean");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "contract_failed", "{refused:?}");
}

/// The B-023 run-01a2bb1b dossier shape: two external source claims and two conveyor artefact
/// claims, so an outline that omits `evidence` and `action` must derive both slices.
const OPTIONAL_BEAT_DOSSIER: &str = r#"
[meta]
slug = "visual-management-visible-without-asking"
title = "Visual management visible without asking"

[[source]]
id = "imai-gemba-kaizen"
kind = "secondary"
url = "https://www.lean.org/lexicon-terms/visual-management/"

[[source.claim]]
text = "Visual management is a Lean Enterprise Institute lexicon term."
kind = "secondary"
sections = "https://web.archive.org/web/20261124070813/https://www.lean.org/lexicon-terms/visual-management/"
url = "https://web.archive.org/web/20261124070813/https://www.lean.org/lexicon-terms/visual-management/"
stable_id = "ca99e61315442"

[[source.claim]]
text = "The placement in plain view of all tools, parts, production activities, and indicators of production system performance, so the status of the system can be understood at a glance by everyone involved."
kind = "secondary"
sections = "https://web.archive.org/web/20261124070813/https://www.lean.org/lexicon-terms/visual-management/"
url = "https://web.archive.org/web/20261124070813/https://www.lean.org/lexicon-terms/visual-management/"
stable_id = "c280435d2d990"

[[conveyor_claim]]
text = "Presence is a computed read projected from live run and lease state, never a stored heartbeat; there is no presence table and no heartbeat of its own."
stable_id = "cf9cf4efe8a9c"

[[conveyor_claim]]
text = "The stream adds one tenant-wide topic presence:<tenant> published on every run transition in the same transaction that appends the run's own event, replacing the walk's explicit presence gate."
stable_id = "caa78f39a3308"

[[artefact]]
claim = "Presence is a computed read projected from live run and lease state, never a stored heartbeat; there is no presence table and no heartbeat of its own."
kind = "repo_path"
ref = "docs/design/GEMBA-WALK-PRESENCE.md"
date = "2026-12-24"
note = "capture_status=design; capture_date=2026-12-02"

[[artefact]]
claim = "The stream adds one tenant-wide topic presence:<tenant> published on every run transition in the same transaction that appends the run's own event, replacing the walk's explicit presence gate."
kind = "repo_path"
ref = "docs/design/GEMBA-WALK-PRESENCE.md"
date = "2026-12-24"
note = "capture_status=design; capture_date=2026-12-02"
"#;

/// `@verify=B023RL.1` — an outline omitting the optional `evidence` and `action` beats still gets
/// a non-empty minimal slice for every DRAFT_BEATS beat: action carries the external source claims
/// it cites, evidence carries the conveyor artefact claims, and every slice is a strict subset.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn beat_slices_derives_optional_evidence_and_action_slices() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-b023rl-optional-slices", "alice", "Alice").await;
    let merged = merge(&pg, &seeded, OPTIONAL_BEAT_DOSSIER).await;
    assert_eq!(
        merged.claim_ids.len(),
        4,
        "the fixture carries two external source claims and two conveyor artefact claims"
    );

    // Merge recomputes content ids; document order is the two source claims (external) then the
    // two conveyor claims (artefact).
    let external_lexicon = merged.claim_ids[0].clone();
    let external_placement = merged.claim_ids[1].clone();
    let conveyor_presence = merged.claim_ids[2].clone();
    let conveyor_stream = merged.claim_ids[3].clone();
    let mut beat_claims = BTreeMap::new();
    beat_claims.insert("claim".to_owned(), vec![conveyor_presence.clone()]);
    beat_claims.insert("classical".to_owned(), vec![external_lexicon.clone()]);
    beat_claims.insert("transfer".to_owned(), vec![conveyor_stream.clone()]);
    beat_claims.insert("mechanism".to_owned(), vec![conveyor_presence.clone()]);
    beat_claims.insert("frontier".to_owned(), vec![external_placement.clone()]);
    let outcome = beat_slices(
        &pg,
        &seeded,
        &merged.document_id,
        outline_result(&beat_claims),
    )
    .await
    .expect("the omitted optional beats are derived, not left without slices");

    let slices = outcome["output"]["beat_slices"]
        .as_object()
        .expect("the output carries beat slices");
    for beat in conveyor_workflow::blog::DRAFT_BEATS {
        assert!(
            slices.contains_key(beat),
            "every DRAFT_BEATS beat has a stored slice, missing {beat}: {outcome}"
        );
    }
    let carried: BTreeMap<String, Vec<String>> = outcome["output"]["claim_ids"]
        .as_object()
        .expect("the output carries claim ids")
        .iter()
        .map(|(beat, ids)| {
            (
                beat.clone(),
                serde_json::from_value(ids.clone()).expect("claim id list"),
            )
        })
        .collect();
    assert_eq!(
        carried["action"],
        vec![external_lexicon, external_placement],
        "the action slice carries the external source claims the beat cites: {outcome}"
    );
    assert_eq!(
        carried["evidence"],
        vec![conveyor_presence, conveyor_stream],
        "the evidence slice carries the conveyor artefact claims: {outcome}"
    );
    for beat in ["action", "evidence"] {
        let slice_id = slices.get(beat).and_then(Value::as_str).expect("slice id");
        let slice = stored_slice(&pg, seeded.tenant_id, slice_id).await;
        assert_eq!(
            claim_ids(&slice),
            carried[beat],
            "the stored {beat} slice carries its derived claims"
        );
        assert!(
            claim_ids(&slice).len() < merged.claim_ids.len(),
            "the {beat} slice is a strict subset of the dossier"
        );
    }
}
