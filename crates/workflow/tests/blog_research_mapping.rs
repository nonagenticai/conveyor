//! `@verify=BR.1 @verify=BR.2` — `blog.research_compose` maps a research loop item id back to
//! the item's real brief source id, leaves a valid source id unchanged, and refuses an unmappable
//! loop item id with `invalid_research_item`.

use conveyor_workflow::blog_research::{
    ResearchItem, ResearchPlanIn, ResearchPlanResult, compose_research_with_plan, research_plan,
};
use serde_json::json;

/// `@verify=BR.1`
#[test]
fn compose_maps_loop_item_id_to_source_id() {
    let plan_in = ResearchPlanIn {
        claim: "Conveyor makes work visible.".to_owned(),
        rqs: vec!["RQ-8:supports".to_owned()],
        sources: vec!["imai-gemba-kaizen".to_owned()],
        artefacts: vec![
            "https://www.lean.org/lexicon-terms/visual-management/".to_owned(),
            "nonagenticai/conveyor docs/design/GEMBA-WALK-PRESENCE.md §1 Presence".to_owned(),
        ],
        questions: Vec::new(),
        max_items: None,
    };
    let items = match research_plan(&plan_in) {
        ResearchPlanResult::Plan { items, .. } => items,
        other => panic!("the brief plans: {other:?}"),
    };
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].id, "research-1");
    assert!(
        items[0]
            .source_ids
            .iter()
            .any(|id| id == "imai-gemba-kaizen"),
        "the item candidates carry the brief source: {:?}",
        items[0].source_ids
    );

    // The live shape: prose plus a fenced JSON object naming the loop item id as source_id.
    let researcher = "Now I have enough information.\n\n```json\n{\"source_id\": \"research-1\", \"kind\": \"secondary\", \"claims\": [{\"text\": \"Visual management makes work visible.\", \"locator\": \"§ Visual management\"}], \"open_questions\": [\"transcript unavailable\"]}\n```";
    let loop_outputs = vec![json!({"output": researcher})];
    let composed = compose_research_with_plan(&loop_outputs, &items, &plan_in.sources)
        .expect("mapping succeeds");
    assert_eq!(composed.len(), 1);
    assert_eq!(composed[0]["source_id"], json!("imai-gemba-kaizen"));
    assert_eq!(
        composed[0]["claims"][0]["text"],
        json!("Visual management makes work visible."),
        "the claims are carried unchanged"
    );
    assert_eq!(
        composed[0]["open_questions"][0],
        json!("transcript unavailable")
    );
}

/// `@verify=BR.2`
#[test]
fn compose_keeps_real_source_id_and_refuses_unmappable() {
    let plan = vec![ResearchItem {
        id: "research-1".to_owned(),
        question: "RQ-8:supports".to_owned(),
        source_ids: vec!["imai-gemba-kaizen".to_owned()],
        artefact_ids: vec!["https://www.lean.org/lexicon-terms/visual-management/".to_owned()],
        sources: "imai-gemba-kaizen".to_owned(),
        artefacts: "https://www.lean.org/lexicon-terms/visual-management/".to_owned(),
    }];
    let sources = vec!["imai-gemba-kaizen".to_owned()];

    // A real brief source id passes unchanged.
    let real = vec![json!({"output": json!({
        "source_id": "imai-gemba-kaizen",
        "kind": "secondary",
        "claims": [{"text": "A claim.", "locator": "§ 1"}]
    }).to_string()})];
    let composed = compose_research_with_plan(&real, &plan, &sources).expect("real id passes");
    assert_eq!(composed[0]["source_id"], json!("imai-gemba-kaizen"));

    // A URL/artefact candidate is never mapped to the brief source id: it refuses as an artefact.
    let url = vec![json!({"output": json!({
        "source_id": "https://www.lean.org/lexicon-terms/visual-management/",
        "kind": "secondary",
        "claims": [{"text": "A claim.", "locator": "§ 1"}]
    }).to_string()})];
    let refused_url = compose_research_with_plan(&url, &plan, &sources)
        .expect_err("an artefact URL candidate refuses instead of mapping");
    assert_eq!(refused_url.code, "invalid_research_item");
    assert!(
        refused_url.detail.contains("artifact") || refused_url.detail.contains("artefact"),
        "{}",
        refused_url.detail
    );

    // An item with no brief source id candidate cannot be mapped and refuses, never guesses.
    let artefact_only_plan = vec![ResearchItem {
        id: "research-1".to_owned(),
        question: "RQ-8:supports".to_owned(),
        source_ids: vec![],
        artefact_ids: vec![
            "https://www.lean.org/lexicon-terms/visual-management/".to_owned(),
            "nonagenticai/conveyor docs/design/GEMBA-WALK-PRESENCE.md §1 Presence".to_owned(),
        ],
        sources: String::new(),
        artefacts: "https://www.lean.org/lexicon-terms/visual-management/, nonagenticai/conveyor docs/design/GEMBA-WALK-PRESENCE.md §1 Presence".to_owned(),
    }];
    let loop_item = vec![json!({"output": json!({
        "source_id": "research-1",
        "kind": "secondary",
        "claims": [{"text": "A claim.", "locator": "§ 1"}]
    }).to_string()})];
    let refused = compose_research_with_plan(&loop_item, &artefact_only_plan, &sources)
        .expect_err("an unmappable source id refuses");
    assert_eq!(refused.code, "invalid_research_item");
    assert_eq!(refused.index, 0, "the refusal names the iteration");
    assert!(
        refused.detail.contains("research-1"),
        "the refusal names the offending source id: {}",
        refused.detail
    );

    // Two brief source candidates cannot be mapped deterministically.
    let ambiguous_plan = vec![ResearchItem {
        id: "research-1".to_owned(),
        question: "RQ-8:supports".to_owned(),
        source_ids: vec!["imai-gemba-kaizen".to_owned(), "goldratt-goal".to_owned()],
        artefact_ids: vec![],
        sources: "imai-gemba-kaizen, goldratt-goal".to_owned(),
        artefacts: String::new(),
    }];
    let ambiguous = compose_research_with_plan(
        &loop_item,
        &ambiguous_plan,
        &["imai-gemba-kaizen".to_owned(), "goldratt-goal".to_owned()],
    )
    .expect_err("an ambiguous item refuses");
    assert_eq!(ambiguous.code, "invalid_research_item");
    assert!(
        ambiguous.detail.contains("deterministically"),
        "{}",
        ambiguous.detail
    );

    // An invented non-candidate source id refuses too.
    let invented = vec![json!({"output": json!({
        "source_id": "not-a-candidate",
        "kind": "secondary",
        "claims": [{"text": "A claim.", "locator": "§ 1"}]
    }).to_string()})];
    let refused_invented = compose_research_with_plan(&invented, &plan, &sources)
        .expect_err("an invented source id refuses");
    assert_eq!(refused_invented.code, "invalid_research_item");
    assert!(
        refused_invented.detail.contains("not-a-candidate"),
        "{}",
        refused_invented.detail
    );
}
