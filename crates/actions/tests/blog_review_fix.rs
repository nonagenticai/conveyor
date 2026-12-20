//! `@verify=BR.6` — `blog.framings_plan` returns the stored slice text per beat, and the
//! `blog.research_compose` action maps a loop item id back to the item's real brief source id so
//! `blog.dossier_merge` stores that source id (supporting evidence for BR.1).

#[path = "blog_support.rs"]
mod blog_support;
#[path = "support/mod.rs"]
mod support;

use conveyor_actions::{invoke, registry};
use conveyor_workflow::blog::DRAFT_BEATS;
use serde_json::{Value, json};
use uuid::Uuid;

async fn store_document(
    pg: &support::Pg,
    seeded: &support::Seeded,
    text: &str,
    title: &str,
) -> Uuid {
    let id = Uuid::now_v7();
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope the document insert");
    conveyor_store::document::create_document_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::document::NewDocument {
            id,
            project_id: None,
            card_id: None,
            parent_document_id: None,
            kind: "export".to_owned(),
            title: title.to_owned(),
            status: "active".to_owned(),
            object_key: None,
            content_hash: Some(conveyor_blog::sha256_hex(text.as_bytes())),
            body: Some(text.to_owned()),
            external_ref: None,
            meta: json!({"content_type": "text/plain", "format": "blog-dossier-slice"}),
            publishable: false,
            category: None,
            unit: None,
            created_by: Some(seeded.user_id),
            updated_by: Some(seeded.user_id),
        },
    )
    .await
    .expect("create the document");
    tx.commit().await.expect("commit the document");
    id
}

async fn invoke_ok(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
) -> conveyor_actions::InvokeOutcome {
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(action, seeded.user_id, input),
    )
    .await
    .unwrap_or_else(|error| panic!("{action} refused: {} — {}", error.code, error.detail));
    assert!(
        (200..300).contains(&outcome.status),
        "{action} status {}: {}",
        outcome.status,
        outcome.body
    );
    outcome
}

/// `@verify=BR.6`
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn framings_plan_returns_stored_slice_text() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let mut beat_slices = serde_json::Map::new();
    let mut expected = Vec::new();
    for beat in DRAFT_BEATS {
        let text = format!("{beat} slice claim text");
        let id = store_document(&pg, &seeded, &text, &format!("{beat} slice")).await;
        beat_slices.insert(beat.to_owned(), json!(id.to_string()));
        expected.push((beat.to_owned(), text));
    }

    let outcome = invoke_ok(
        &pg,
        &seeded,
        "blog.framings_plan",
        json!({
            "commission": {
                "series": "origins",
                "audience": "engineers",
                "word_target": 1800,
            },
            "outline": "The approved outline.",
            "beat_slices": Value::Object(beat_slices),
        }),
    )
    .await;
    let slice_texts = outcome.body["output"]["plan"]["slice_texts"]
        .as_object()
        .expect("the plan carries the stored slice text map");
    for (beat, text) in expected {
        assert_eq!(
            slice_texts.get(&beat),
            Some(&json!(text)),
            "beat {beat} carries its stored slice text"
        );
    }
}

/// Supporting evidence for BR.1 (the BR.1 binding is the workflow mapping test).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn research_compose_maps_loop_item_to_source() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let capture = store_document(
        &pg,
        &seeded,
        "Visual management makes work visible at a glance.",
        "captured source",
    )
    .await;

    let researcher = format!(
        "Now I have enough information.\n\n```json\n{}\n```",
        json!({
            "source_id": "research-1",
            "kind": "secondary",
            "capture": {
                "document_id": capture.to_string(),
                "url": "https://www.lean.org/lexicon-terms/visual-management/"
            },
            "claims": [{
                "text": "Visual management makes work visible at a glance.",
                "locator": "§ Visual management"
            }],
            "open_questions": ["transcript unavailable"]
        })
    );
    let composed = invoke_ok(
        &pg,
        &seeded,
        "blog.research_compose",
        json!({
            "items": [{"output": researcher}],
            "plan": [{
                "id": "research-1",
                "question": "RQ-8:supports",
                "source_ids": [
                    "https://www.lean.org/lexicon-terms/visual-management/",
                    "imai-gemba-kaizen",
                    "nonagenticai/conveyor docs/design/GEMBA-WALK-PRESENCE.md §1 Presence"
                ],
                "sources": "https://www.lean.org/lexicon-terms/visual-management/, imai-gemba-kaizen, nonagenticai/conveyor docs/design/GEMBA-WALK-PRESENCE.md §1 Presence"
            }],
            "sources": ["imai-gemba-kaizen"]
        }),
    )
    .await;
    let research = composed.body["output"]["research"].clone();
    assert_eq!(
        research[0]["source_id"],
        json!("imai-gemba-kaizen"),
        "the loop item id maps to the item's brief source id"
    );

    let merged = invoke_ok(
        &pg,
        &seeded,
        "blog.dossier_merge",
        json!({
            "documents": [],
            "research": research,
            "meta": {
                "slug": "visual-management-visible-without-asking",
                "title": "Conveyor makes the state of AI work visible",
                "series": "origins",
                "rqs": ["RQ-8:supports"]
            },
            "title": "merged dossier"
        }),
    )
    .await;
    let toml = merged.body["output"]["dossier"]["toml"]
        .as_str()
        .expect("the merged dossier TOML");
    assert!(
        toml.contains("id = \"imai-gemba-kaizen\""),
        "the dossier stores the real source id: {toml}"
    );
    assert!(
        !toml.contains("id = \"research-1\""),
        "the loop item id never reaches the dossier: {toml}"
    );
}
