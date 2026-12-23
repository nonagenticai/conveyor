//! `@verify=BR.1 @verify=BR.2` — `blog.research_compose` maps a research loop item id back to
//! the item's real brief source id, leaves a valid source id unchanged, and refuses an unmappable
//! loop item id with `invalid_research_item`.

use conveyor_workflow::blog_research::{
    ResearchItem, ResearchPlanIn, ResearchPlanResult, compose_research_with_plan,
    normalize_research_entry, research_plan,
};
use serde_json::{Value, json};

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

/// `@verify=B023J.1` — the live B-023 researcher output from failed child
/// `01a29783-e477-7d5a-87d4-2396c02654f6` carries prose before a fenced JSON object whose
/// `source_id` is a comma-joined list of two candidate source ids. The composer maps it through the
/// existing deterministic rule to the item's single brief source id and preserves claims,
/// artefacts and capture.
#[test]
fn compose_maps_live_joined_candidate_source_ids() {
    let live = include_str!("fixtures/b023_research_compose_live_output.txt");
    let plan = vec![ResearchItem {
        id: "research-1".to_owned(),
        question: "RQ-8:supports".to_owned(),
        source_ids: vec![
            "https://www.lean.org/lexicon-terms/visual-management/".to_owned(),
            "imai-gemba-kaizen".to_owned(),
            "nonagenticai/conveyor docs/SPEC_V2.md §4.7 computed queues".to_owned(),
            "nonagenticai/conveyor docs/design/GEMBA-WALK-PRESENCE.md §1 Presence".to_owned(),
            "nonagenticai/conveyor docs/design/GEMBA-WALK-PRESENCE.md §2 The stream".to_owned(),
        ],
        sources: "https://www.lean.org/lexicon-terms/visual-management/, imai-gemba-kaizen, nonagenticai/conveyor docs/SPEC_V2.md §4.7 computed queues, nonagenticai/conveyor docs/design/GEMBA-WALK-PRESENCE.md §1 Presence, nonagenticai/conveyor docs/design/GEMBA-WALK-PRESENCE.md §2 The stream".to_owned(),
        artefact_ids: vec![],
        artefacts: String::new(),
    }];
    let loop_outputs = vec![json!({"output": live})];
    let composed =
        compose_research_with_plan(&loop_outputs, &plan, &["imai-gemba-kaizen".to_owned()])
            .expect("the live joined candidate list maps to the item's brief source id");
    assert_eq!(composed.len(), 1);
    assert_eq!(composed[0]["source_id"], json!("imai-gemba-kaizen"));
    assert_eq!(
        composed[0]["claims"].as_array().map(Vec::len),
        Some(1),
        "only the external captured-source claim stays under source claims"
    );
    assert_eq!(
        composed[0]["conveyor_claims"].as_array().map(Vec::len),
        Some(2),
        "the two repository-path claims are partitioned as conveyor claims"
    );
    assert_eq!(
        composed[0]["artefacts"].as_array().map(Vec::len),
        Some(2),
        "the two artefacts are preserved"
    );
    assert_eq!(
        composed[0]["open_questions"].as_array().map(Vec::len),
        Some(0),
        "the live SPEC_V2.md truncation open question is dropped as a process leak"
    );
    assert_eq!(
        composed[0]["capture"]["document_id"],
        json!("382e24d9-4f7c-56f2-aa68-e06b36ad6248")
    );
    assert_eq!(
        composed[0]["capture"]["url"],
        json!(
            "https://raw.githubusercontent.com/nonagenticai/conveyor/main/docs/design/GEMBA-WALK-PRESENCE.md"
        )
    );
}

/// `@verify=B023J.2` — comma-joined normalization is strict: a joined list carrying an invented
/// candidate part refuses, a joined list under a plan item with two brief candidates refuses as
/// ambiguous, a joined list on an item with no brief candidate refuses, and malformed, scalar,
/// non-object array or ambiguous multiple-object model output stays a typed
/// `invalid_research_item` refusal; a single exact candidate still maps.
#[test]
fn compose_refuses_invalid_joined_and_ambiguous_source_ids() {
    let plan = vec![ResearchItem {
        id: "research-1".to_owned(),
        question: "RQ-8:supports".to_owned(),
        source_ids: vec![
            "https://www.lean.org/lexicon-terms/visual-management/".to_owned(),
            "imai-gemba-kaizen".to_owned(),
            "nonagenticai/conveyor docs/design/GEMBA-WALK-PRESENCE.md §1 Presence".to_owned(),
        ],
        sources: "https://www.lean.org/lexicon-terms/visual-management/, imai-gemba-kaizen, nonagenticai/conveyor docs/design/GEMBA-WALK-PRESENCE.md §1 Presence".to_owned(),
        artefact_ids: vec![],
        artefacts: String::new(),
    }];
    let sources = vec!["imai-gemba-kaizen".to_owned()];
    let output = |source_id: &str| {
        vec![json!({"output": json!({
            "source_id": source_id,
            "kind": "secondary",
            "claims": [{"text": "A claim.", "locator": "§ 1"}]
        }).to_string()})]
    };

    // A single exact non-brief candidate still maps to the item's brief source id.
    let single = output("nonagenticai/conveyor docs/design/GEMBA-WALK-PRESENCE.md §1 Presence");
    let composed =
        compose_research_with_plan(&single, &plan, &sources).expect("single candidate maps");
    assert_eq!(composed[0]["source_id"], json!("imai-gemba-kaizen"));

    // A joined list containing an invented part refuses and names the source id.
    let invented = "https://www.lean.org/lexicon-terms/visual-management/, invented-source";
    let refused = compose_research_with_plan(&output(invented), &plan, &sources)
        .expect_err("a joined list with an invented part refuses");
    assert_eq!(refused.code, "invalid_research_item");
    assert_eq!(refused.index, 0, "the refusal names the iteration index");
    assert!(
        refused.detail.contains(invented),
        "the refusal names the offending source id: {}",
        refused.detail
    );

    // A joined list under two brief source candidates is ambiguous and refuses.
    let ambiguous_plan = vec![ResearchItem {
        id: "research-1".to_owned(),
        question: "RQ-8:supports".to_owned(),
        source_ids: vec![
            "imai-gemba-kaizen".to_owned(),
            "goldratt-goal".to_owned(),
            "https://example.test/a".to_owned(),
        ],
        sources: "imai-gemba-kaizen, goldratt-goal, https://example.test/a".to_owned(),
        artefact_ids: vec![],
        artefacts: String::new(),
    }];
    let ambiguous = compose_research_with_plan(
        &output("https://example.test/a, imai-gemba-kaizen"),
        &ambiguous_plan,
        &["imai-gemba-kaizen".to_owned(), "goldratt-goal".to_owned()],
    )
    .expect_err("a joined list with two brief candidates is ambiguous");
    assert_eq!(ambiguous.code, "invalid_research_item");
    assert!(
        ambiguous.detail.contains("deterministically"),
        "the refusal names the ambiguity: {}",
        ambiguous.detail
    );

    // A joined list on an item with no brief candidate refuses.
    let no_brief_plan = vec![ResearchItem {
        id: "research-1".to_owned(),
        question: "RQ-8:supports".to_owned(),
        source_ids: vec![
            "https://example.test/a".to_owned(),
            "https://example.test/b".to_owned(),
        ],
        sources: "https://example.test/a, https://example.test/b".to_owned(),
        artefact_ids: vec![],
        artefacts: String::new(),
    }];
    let no_brief = compose_research_with_plan(
        &output("https://example.test/a, https://example.test/b"),
        &no_brief_plan,
        &sources,
    )
    .expect_err("a joined list with no brief source candidate refuses");
    assert_eq!(no_brief.code, "invalid_research_item");
    assert!(
        no_brief.detail.contains("no brief source id candidate"),
        "the refusal names the missing brief candidate: {}",
        no_brief.detail
    );

    // Malformed, scalar, non-object array and ambiguous multi-object model text stay refused.
    for (label, text, expected_detail) in [
        (
            "prose only",
            "I could not find any usable evidence.",
            "not valid JSON",
        ),
        ("scalar", "42", "not a JSON object or an array of objects"),
        (
            "array of non-objects",
            "[\"just a string\", 42]",
            "not a JSON object or an array of objects",
        ),
        ("two objects", "{\"a\":1} {\"b\":2}", "not valid JSON"),
    ] {
        let bad = vec![json!({"output": text})];
        let refusal = compose_research_with_plan(&bad, &plan, &sources)
            .expect_err("malformed or non-structured output refuses");
        assert_eq!(refusal.code, "invalid_research_item", "{label}");
        assert_eq!(refusal.index, 0, "{label}: iteration index");
        assert!(
            refusal.detail.contains(expected_detail),
            "{label}: detail {:?} should contain {expected_detail:?}",
            refusal.detail
        );
    }
}

/// `@verify=B023CMP.1` — the run-01a2a119 shape where claims holds only the captured lean.org
/// definition and the repository-path design claims appear only in `artefacts[].claim` is
/// promoted deterministically into source-less `conveyor_claims` with the repo_path ref as
/// locator; the claims-list, conveyor_claims-list, artefact-only and claim_id-alias shapes all
/// produce the same canonical research reference.
#[test]
fn compose_promotes_artefact_only_repo_path_claims() {
    let external = "Visual management is the placement in plain view of tools, parts, production activities and indicators of production performance so that work status is understood at a glance by everyone in the workplace.";
    let presence = "Presence is a computed read projected from live run and lease state, never a stored heartbeat.";
    let stream = "Presence is published on a tenant-wide SSE topic on every run transition, making work flow visible in real time.";
    let repo_path = "docs/design/GEMBA-WALK-PRESENCE.md";
    let capture = json!({
        "document_id": "382e24d9-4f7c-56f2-aa68-e06b36ad6248",
        "url": "https://www.lean.org/lexicon-terms/visual-management/"
    });
    let artefact = |claim: &str| {
        json!({
            "claim": claim,
            "kind": "repo_path",
            "ref": repo_path,
            "date": "2026-12-19"
        })
    };
    let entry = |claims: Value, conveyor_claims: Value, artefacts: Value| {
        let mut object = json!({
            "source_id": "imai-gemba-kaizen",
            "kind": "secondary",
            "capture": capture.clone(),
            "claims": claims,
            "artefacts": artefacts,
            "open_questions": []
        });
        if !conveyor_claims.is_null() {
            object["conveyor_claims"] = conveyor_claims;
        }
        object
    };
    let external_claim = json!({"text": external, "locator": "Visual Management definition"});
    let presence_locator = format!("{repo_path} §1 Presence");
    let stream_locator = format!("{repo_path} §2 The stream");
    let artefacts = json!([artefact(presence), artefact(stream)]);

    let claims_list = entry(
        json!([
            external_claim.clone(),
            {"text": presence, "locator": presence_locator.clone()},
            {"text": stream, "locator": stream_locator.clone()}
        ]),
        Value::Null,
        artefacts.clone(),
    );
    let conveyor_list = entry(
        json!([external_claim.clone()]),
        json!([
            {"text": presence, "locator": presence_locator.clone()},
            {"text": stream, "locator": stream_locator.clone()}
        ]),
        artefacts.clone(),
    );
    let artefact_only = entry(
        json!([external_claim.clone()]),
        Value::Null,
        artefacts.clone(),
    );
    let claim_id_alias = entry(
        json!([
            {"id": "claim-1", "text": presence, "locator": presence_locator.clone()},
            external_claim.clone()
        ]),
        Value::Null,
        json!([
            {
                "claim_id": "claim-1",
                "kind": "repo_path",
                "ref": repo_path,
                "date": "2026-12-19"
            },
            artefact(stream)
        ]),
    );

    let plan = vec![ResearchItem {
        id: "research-1".to_owned(),
        question: "RQ-8:supports".to_owned(),
        source_ids: vec!["imai-gemba-kaizen".to_owned()],
        artefact_ids: vec![
            format!("nonagenticai/conveyor {repo_path} §1 Presence"),
            format!("nonagenticai/conveyor {repo_path} §2 The stream"),
        ],
        sources: "imai-gemba-kaizen".to_owned(),
        artefacts: format!(
            "nonagenticai/conveyor {repo_path} §1 Presence, nonagenticai/conveyor {repo_path} §2 The stream"
        ),
    }];
    let sources = vec!["imai-gemba-kaizen".to_owned()];

    let mut canonical: Option<Value> = None;
    for (label, input) in [
        ("claims-list", &claims_list),
        ("conveyor_claims-list", &conveyor_list),
        ("artefact-only", &artefact_only),
        ("claim_id-alias", &claim_id_alias),
    ] {
        let items = vec![json!({"output": input.to_string()})];
        let composed = compose_research_with_plan(&items, &plan, &sources)
            .unwrap_or_else(|error| panic!("{label} composes: {} — {}", error.code, error.detail));
        assert_eq!(composed.len(), 1, "{label}");
        assert_eq!(
            composed[0]["claims"].as_array().map(Vec::len),
            Some(1),
            "{label}: only the external captured-source claim stays in claims: {}",
            composed[0]
        );
        assert_eq!(composed[0]["claims"][0]["text"], json!(external), "{label}");
        let conveyor = composed[0]["conveyor_claims"]
            .as_array()
            .unwrap_or_else(|| panic!("{label}: conveyor_claims present"));
        assert_eq!(
            conveyor.len(),
            2,
            "{label}: two conveyor claims: {conveyor:?}"
        );
        assert_eq!(conveyor[0]["text"], json!(presence), "{label}");
        assert_eq!(conveyor[1]["text"], json!(stream), "{label}");
        for claim in conveyor {
            assert_eq!(
                claim["locator"],
                json!(repo_path),
                "{label}: locator is the repository path without the section suffix"
            );
        }
        match &canonical {
            Some(expected) => assert_eq!(&composed[0], expected, "{label} canonical form"),
            None => canonical = Some(composed[0].clone()),
        }
    }

    let normalized = normalize_research_entry(artefact_only.clone());
    assert_eq!(
        normalize_research_entry(normalized.clone()),
        normalized,
        "normalize_research_entry is idempotent"
    );
    assert_eq!(
        canonical.unwrap(),
        normalized,
        "direct normalize_research_entry matches the compose canonical output"
    );
}

/// `@verify=B023CMP.2` — an artefact whose claim matches neither claims nor conveyor_claims is
/// refused by compose with `artefact_claim_unresolved` naming the source, artefact
/// index/kind/ref/date and missing claim text/id; a repo_path artefact with an empty claim or a
/// stable-id-looking missing claim is refused with the same detailed error (never promoted).
#[test]
fn compose_refuses_unresolved_artefact_with_detail() {
    let external = "Visual management is the placement in plain view of tools, parts, production activities and indicators of production performance so that work status is understood at a glance by everyone in the workplace.";
    let capture = json!({
        "document_id": "382e24d9-4f7c-56f2-aa68-e06b36ad6248",
        "url": "https://www.lean.org/lexicon-terms/visual-management/"
    });
    let plan = vec![ResearchItem {
        id: "research-1".to_owned(),
        question: "RQ-8:supports".to_owned(),
        source_ids: vec!["imai-gemba-kaizen".to_owned()],
        artefact_ids: vec!["metric:rework-rate".to_owned()],
        sources: "imai-gemba-kaizen".to_owned(),
        artefacts: "metric:rework-rate".to_owned(),
    }];
    let sources = vec!["imai-gemba-kaizen".to_owned()];

    let missing_metric = json!({
        "source_id": "imai-gemba-kaizen",
        "kind": "secondary",
        "capture": capture.clone(),
        "claims": [{"text": external, "locator": "Visual Management definition"}],
        "artefacts": [{
            "claim": "A measured result.",
            "kind": "metric",
            "ref": "metric:rework-rate",
            "date": "2026-12-19"
        }]
    });
    let items = vec![json!({"output": missing_metric.to_string()})];
    let refusal = compose_research_with_plan(&items, &plan, &sources)
        .expect_err("a missing non-repo artefact claim refuses");
    assert_eq!(refusal.code, "artefact_claim_unresolved");
    assert_eq!(refusal.index, 0);
    for marker in [
        "imai-gemba-kaizen",
        "artefact[0]",
        "metric",
        "metric:rework-rate",
        "2026-12-19",
        "A measured result.",
        "claims",
        "conveyor_claims",
    ] {
        assert!(
            refusal.detail.contains(marker),
            "detail {:?} names {marker:?}",
            refusal.detail
        );
    }

    let empty_claim = json!({
        "source_id": "imai-gemba-kaizen",
        "kind": "secondary",
        "capture": capture.clone(),
        "claims": [{"text": external, "locator": "Visual Management definition"}],
        "artefacts": [{
            "kind": "repo_path",
            "ref": "docs/design/GEMBA-WALK-PRESENCE.md",
            "date": "2026-12-19"
        }]
    });
    let empty_items = vec![json!({"output": empty_claim.to_string()})];
    let empty_refusal = compose_research_with_plan(&empty_items, &plan, &sources)
        .expect_err("an artefact with no claim refuses");
    assert_eq!(empty_refusal.code, "artefact_claim_unresolved");
    assert!(
        empty_refusal.detail.contains("artefact[0]")
            && empty_refusal.detail.contains("no claim text or claim_id"),
        "{}",
        empty_refusal.detail
    );

    let missing_stable_id = json!({
        "source_id": "imai-gemba-kaizen",
        "kind": "secondary",
        "capture": capture.clone(),
        "claims": [{"text": external, "locator": "Visual Management definition"}],
        "artefacts": [{
            "claim": "c0123456789ab",
            "kind": "repo_path",
            "ref": "docs/design/GEMBA-WALK-PRESENCE.md",
            "date": "2026-12-19"
        }]
    });
    let id_items = vec![json!({"output": missing_stable_id.to_string()})];
    let id_refusal = compose_research_with_plan(&id_items, &plan, &sources)
        .expect_err("a missing stable-id claim refuses instead of being promoted");
    assert_eq!(id_refusal.code, "artefact_claim_unresolved");
    assert!(
        id_refusal.detail.contains("c0123456789ab") && id_refusal.detail.contains("artefact[0]"),
        "{}",
        id_refusal.detail
    );
}
