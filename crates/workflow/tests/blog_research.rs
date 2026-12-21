//! R07 (#1979) — research fans out per claim.
//!
//! Each test carries exactly one `@verify=R07.N` tag. R07.1 exercises the pure deterministic plan;
//! R07.2 drives the real `blog.research` definition through the engine and asserts each iteration's
//! researcher input carries only its own item. The seeded YAML is the published workflow, and
//! `definition_in_seed_matches_the_rust_builder` keeps it from drifting from the Rust builder.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use conveyor_domain::template::{StepOutcome, TemplateCtx, resolve};
use conveyor_workflow::blog_research::{
    OUTLINE_SYSTEM, OUTLINE_USER, RESEARCH_ITEM_CAP, RESEARCH_TOOLS, RESEARCHER_MAX_TOOL_CALLS,
    RESEARCHER_MAX_TURNS, RESEARCHER_SYSTEM, RESEARCHER_TIMEOUT_MS, RESEARCHER_USER,
    ResearchPlanIn, ResearchPlanResult, WORKFLOW_KEY, compose_research, compose_research_with_plan,
    definition, is_research_item_id, outline_vocabulary_guidance, research_item_id, research_plan,
    research_tool_permitted,
};
use conveyor_workflow::definition::MAX_TIMEOUT_MS;
use conveyor_workflow::scheduler::{HostResult, Plan, Positions};
use conveyor_workflow::{Definition, Engine, RunStatus};
use serde_json::{Value, json};
use uuid::Uuid;

/// The merged dossier TOML the outline planner and the slice step read in these fixtures.
const DOSSIER_TOML: &str = "[meta]\nslug = \"research\"\ntitle = \"Research\"\n";
/// A production-shaped outline agent return: the model's JSON text.
const OUTLINE_JSON: &str = r#"{"outline":"the article outline","beat_claims":{"claim":["c1"],"transfer":["c2"],"mechanism":["c3"],"frontier":["c4"]}}"#;

/// The brief inputs the outline planner's user prompt embeds.
fn brief_inputs(plan_in: &ResearchPlanIn) -> Value {
    json!({
        "slug": "research-pipeline",
        "claim": plan_in.claim,
        "rqs": plan_in.rqs,
        "rqs_text": plan_in.rqs.join(", "),
        "sources": plan_in.sources,
        "artefacts": plan_in.artefacts,
        "series": "origins",
        "audience": "engineering leaders",
        "word_target": 1800,
        "vocabulary": null,
    })
}

/// A brief with `sources` source ids and `artefacts` artefact ids.
fn plan_in(rqs: &[&str], sources: usize, artefacts: usize) -> ResearchPlanIn {
    ResearchPlanIn {
        claim: "The bounded queue sets the pace of the whole line.".to_owned(),
        rqs: rqs.iter().map(|rq| (*rq).to_owned()).collect(),
        sources: (1..=sources).map(|i| format!("src-{i:02}")).collect(),
        artefacts: (1..=artefacts).map(|i| format!("art-{i}")).collect(),
        questions: Vec::new(),
        max_items: None,
    }
}

/// @verify=R07.1
#[test]
fn research_plan_partitions_deterministically() {
    // Eight sources and three artefacts (eleven ids) and three questions.
    let input = plan_in(&["RQ-1:supports", "RQ-2:challenges", "RQ-3:evidence"], 8, 3);
    let first = research_plan(&input);
    let second = research_plan(&input);
    assert_eq!(
        first, second,
        "identical input returns byte-identical items (no clock, no map order)"
    );

    let ResearchPlanResult::Plan { items, count } = first else {
        panic!("a well-formed brief must plan, got {first:?}");
    };
    assert!(
        items.len() <= RESEARCH_ITEM_CAP as usize,
        "at most eight items"
    );
    assert_eq!(count, items.len());

    // Every question names an item, and every pool id is placed in exactly one item, with brief
    // sources and artefacts kept in separate candidate lists.
    let questions: BTreeSet<&str> = items.iter().map(|item| item.question.as_str()).collect();
    assert_eq!(questions.len(), 3, "each question gets its own item");
    let brief_sources: BTreeSet<String> = input.sources.iter().cloned().collect();
    let brief_artefacts: BTreeSet<String> = input.artefacts.iter().cloned().collect();
    let mut placed: BTreeSet<String> = BTreeSet::new();
    for item in &items {
        assert!(!item.question.is_empty(), "an item names its question");
        assert!(
            !item.source_ids.is_empty(),
            "an item carries its own candidate sources"
        );
        for id in &item.source_ids {
            assert!(
                brief_sources.contains(id),
                "source_ids carries only brief sources, never an artefact: {id}"
            );
            assert!(
                placed.insert(id.clone()),
                "source {id} must not appear in two items"
            );
        }
        for id in &item.artefact_ids {
            assert!(
                brief_artefacts.contains(id),
                "artefact_ids carries only brief artefacts, never a source: {id}"
            );
            assert!(
                placed.insert(id.clone()),
                "artefact {id} must not appear in two items"
            );
        }
        assert_eq!(item.sources, item.source_ids.join(", "));
        assert_eq!(item.artefacts, item.artefact_ids.join(", "));
    }
    let mut pool: Vec<String> = input
        .sources
        .iter()
        .chain(input.artefacts.iter())
        .cloned()
        .collect();
    pool.sort();
    let pool: BTreeSet<String> = pool.into_iter().collect();
    assert_eq!(
        placed, pool,
        "every source/artefact id is placed exactly once"
    );

    // Deterministic order: the item ids are sequential.
    for (index, item) in items.iter().enumerate() {
        assert_eq!(item.id, format!("research-{}", index + 1));
    }

    // A brief with no source is a typed refusal, not an empty plan.
    let empty = ResearchPlanIn {
        sources: Vec::new(),
        artefacts: Vec::new(),
        ..input.clone()
    };
    assert!(
        matches!(research_plan(&empty), ResearchPlanResult::Refused { .. }),
        "an empty source list is refused"
    );

    // More questions than the cap is a typed split naming the unplaced ones.
    let nine: Vec<String> = (1..=9).map(|i| format!("RQ-{i}")).collect();
    let too_many = ResearchPlanIn {
        rqs: nine.clone(),
        sources: (1..=9).map(|i| format!("src-{i}")).collect(),
        artefacts: Vec::new(),
        ..input
    };
    match research_plan(&too_many) {
        ResearchPlanResult::NeedsSplit { questions } => {
            assert_eq!(
                questions,
                vec!["RQ-9".to_owned()],
                "the ninth question is unplaced"
            );
        }
        other => panic!("nine questions above a cap of eight must split, got {other:?}"),
    }
}

/// One scheduler tick's template context, with `steps` built from the recorded rows (1-based).
fn ctx(inputs: &Value, rows: &[conveyor_workflow::engine::RecordedStep]) -> TemplateCtx {
    TemplateCtx {
        run: json!({"id": "run-1", "inputs": inputs}),
        steps: rows
            .iter()
            .map(|row| StepOutcome {
                output: row.output.clone(),
            })
            .collect(),
        card: json!({}),
        board: json!({}),
        process: json!({"key": WORKFLOW_KEY, "version": 1}),
        loops: json!({}),
        nodes: json!({}),
        position: rows.len() + 1,
    }
}

/// @verify=R07.2
#[test]
fn each_item_binds_its_researcher() {
    let definition = definition();
    let mut engine = Engine::new(&definition).expect("the definition starts");

    // Four questions and four sources: a clean four-item plan, one source per item.
    let plan_in = plan_in(
        &[
            "RQ-1:supports",
            "RQ-2:challenges",
            "RQ-3:evidence",
            "RQ-4:open",
        ],
        4,
        0,
    );
    let inputs = brief_inputs(&plan_in);
    let plan_value = serde_json::to_value(research_plan(&plan_in)).expect("the plan serialises");
    let ResearchPlanResult::Plan { items, .. } =
        serde_json::from_value::<ResearchPlanResult>(plan_value.clone()).expect("plan decodes")
    else {
        panic!("the fixture plans");
    };

    let mut rows: Vec<conveyor_workflow::engine::RecordedStep> = Vec::new();
    let mut researcher_inputs: Vec<(u32, Value)> = Vec::new();

    for _ in 0..256 {
        let ctx = ctx(&inputs, &rows);
        let positions = Positions::new(&rows);
        let plan = conveyor_workflow::scheduler::plan(
            &definition,
            &mut engine,
            Uuid::nil(),
            &ctx,
            &positions,
        )
        .expect("plans a step");

        match plan {
            Plan::Execute(request) => {
                let output = match request.node_id.as_str() {
                    "research_plan" => plan_value.clone(),
                    "researcher" => {
                        researcher_inputs.push((
                            request
                                .iteration
                                .expect("a body node carries its iteration"),
                            request.input.clone(),
                        ));
                        json!({"output": {"question": "answered"}})
                    }
                    "research_compose" => {
                        let items = request.input["items"]
                            .as_array()
                            .expect("the loop outputs resolve into items")
                            .clone();
                        let research = compose_research(&items).expect("the outputs compose");
                        json!({
                            "research": research,
                            "outline_vocabulary": conveyor_workflow::blog_research::outline_vocabulary_guidance(None)
                        })
                    }
                    "merge" => json!({
                        "dossier": {
                            "document_id": "d1",
                            "sha256": "sha",
                            "toml": DOSSIER_TOML
                        },
                        "conflicts": [],
                        "stats": {
                            "sources": 1,
                            "claims": 4,
                            "artefacts": 0,
                            "open_questions": 0,
                            "dropped": 0
                        }
                    }),
                    "outline" => json!({"output": OUTLINE_JSON, "turns": 1, "tool_calls": []}),
                    "slices" => json!({
                        "beat_slices": {
                            "claim": "slice-claim",
                            "transfer": "slice-transfer",
                            "mechanism": "slice-mechanism",
                            "frontier": "slice-frontier"
                        },
                        "claim_ids": {
                            "claim": ["c1"],
                            "transfer": ["c2"],
                            "mechanism": ["c3"],
                            "frontier": ["c4"]
                        },
                        "dossier": {
                            "document_id": "d1",
                            "sha256": "sha",
                            "toml": DOSSIER_TOML
                        },
                        "outline": "the article outline"
                    }),
                    other => panic!("unexpected node {other}"),
                };
                let row = conveyor_workflow::scheduler::apply(
                    &definition,
                    &mut engine,
                    &request,
                    HostResult::succeeded(output),
                )
                .expect("applies the outcome");
                rows.push(row);
            }
            Plan::Recorded(row) => {
                if row.node_id == "research.ok" {
                    assert_eq!(row.output, json!(true), "the plan routes into the loop");
                }
                rows.push(row);
            }
            Plan::Finished(status) => {
                assert_eq!(status, RunStatus::Succeeded);
                break;
            }
            other => panic!("unexpected plan {other:?}"),
        }
    }

    assert_eq!(
        researcher_inputs.len(),
        4,
        "four researcher agent rows exist, one per item"
    );

    for (iteration, input) in &researcher_inputs {
        let item = &items[(*iteration as usize) - 1];
        let prompt = input["messages"][1]["content"]
            .as_str()
            .expect("the researcher's user prompt is a string");
        assert!(
            prompt.contains(&item.question),
            "iteration {iteration} carries its own question"
        );
        for id in &item.source_ids {
            assert!(
                prompt.contains(id),
                "iteration {iteration} carries its own source {id}"
            );
        }
        for other in &items {
            if other.id == item.id {
                continue;
            }
            assert!(
                !prompt.contains(&other.question),
                "iteration {iteration} leaks another item's question"
            );
            for id in &other.source_ids {
                assert!(
                    !prompt.contains(id),
                    "iteration {iteration} leaks another item's source {id}"
                );
            }
        }
        // The tool surface is exactly the seven active research actions.
        let tools = input["tools"].as_array().expect("the tools array");
        let names: Vec<&str> = tools
            .iter()
            .filter_map(|tool| tool["function"]["name"].as_str())
            .collect();
        for name in RESEARCH_TOOLS {
            assert!(names.contains(&name), "the researcher sees {name}");
            assert!(research_tool_permitted(name));
        }
    }
}

/// @verify=BLR.6 — the researcher's surface exposes the seven active research tools, never the
/// retired `research.book_query`, and the prompt directs book claims to captured secondary
/// sources through `research.web_capture`.
#[test]
fn researcher_surface_excludes_retired_book_query() {
    assert_eq!(RESEARCH_TOOLS.len(), 7);
    assert!(
        !RESEARCH_TOOLS.contains(&"research.book_query"),
        "the retired book query must not be injected: {RESEARCH_TOOLS:?}"
    );
    assert!(RESEARCH_TOOLS.contains(&"research.web_capture"));
    assert!(!research_tool_permitted("research.book_query"));

    let tools = conveyor_workflow::blog_research::researcher_tools();
    let names: Vec<&str> = tools
        .iter()
        .filter_map(|tool| tool["function"]["name"].as_str())
        .collect();
    assert_eq!(names, RESEARCH_TOOLS.to_vec());
    assert!(
        !names.contains(&"research.book_query"),
        "the serialized tool array excludes the retired tool: {names:?}"
    );

    let definition = definition();
    let researcher = definition.node("researcher").expect("the researcher node");
    let input = researcher
        .input_template
        .as_ref()
        .expect("researcher input");
    let exposed: Vec<&str> = input["tools"]
        .as_array()
        .expect("tools array")
        .iter()
        .filter_map(|tool| tool["function"]["name"].as_str())
        .collect();
    assert_eq!(exposed, RESEARCH_TOOLS.to_vec());
    assert!(!exposed.contains(&"research.book_query"));

    let prompt = input["messages"][0]["content"]
        .as_str()
        .expect("the researcher system prompt");
    assert!(
        prompt.contains("secondary") && prompt.contains("research.web_capture"),
        "the prompt directs book claims to captured secondary sources: {prompt}"
    );
    assert!(
        !prompt.contains("research.book_query"),
        "the prompt must not expose the retired tool: {prompt}"
    );
}

/// @verify=BLR.5 — `compose_research` uses the shared strict extractor: fenced, prose-wrapped and
/// citation-adjacent JSON composes in iteration order, while malformed and non-object items
/// refuse `invalid_research_item` naming the index.
#[test]
fn compose_reuses_the_shared_extractor() {
    let items = vec![
        json!({"output": "```json\n{\"source_id\":\"src-01\",\"kind\":\"secondary\"}\n```"}),
        json!({"output": "As shown in [1], the reference is {\"source_id\":\"src-02\",\"kind\":\"secondary\"}."}),
        json!({"output": "```\n[{\"source_id\":\"src-03\"},{\"source_id\":\"src-04\"}]\n```"}),
    ];
    let research = compose_research(&items).expect("wrapped research composes");
    let ids: Vec<&str> = research
        .iter()
        .filter_map(|entry| entry["source_id"].as_str())
        .collect();
    assert_eq!(ids, ["src-01", "src-02", "src-03", "src-04"]);

    for (label, output) in [
        ("malformed", "```json\n{\"source_id\": }\n```"),
        ("non-object", "```json\n[\"just a string\", 42]\n```"),
        ("scalar", "42"),
        ("prose", "I could not find any usable evidence."),
    ] {
        let items = vec![
            json!({"output": "{\"source_id\":\"ok\"}"}),
            json!({"output": output}),
        ];
        let refusal = compose_research(&items).expect_err("invalid research text must refuse");
        assert_eq!(refusal.code, "invalid_research_item", "{label}");
        assert_eq!(refusal.index, 1, "{label}: {}", refusal.detail);
        if label == "non-object" {
            assert!(
                refusal.detail.contains("not a JSON object"),
                "{label}: {}",
                refusal.detail
            );
        }
    }
}

/// @verify=R07.6 — the collected outputs compose in iteration order, a string-wrapped array is
/// accepted, and a malformed item refuses `invalid_research_item` naming the iteration index.
#[test]
fn compose_flattens_iterations_in_order() {
    let items = vec![
        json!({"output": "{\"source_id\":\"src-01\",\"kind\":\"secondary\"}"}),
        json!({"output": "[{\"source_id\":\"src-02\"},{\"source_id\":\"src-03\"}]"}),
    ];
    let research = compose_research(&items).expect("both iterations compose");
    assert_eq!(research.len(), 3, "the two iterations flatten in order");
    assert_eq!(research[0]["source_id"], "src-01");
    assert_eq!(research[1]["source_id"], "src-02");
    assert_eq!(research[2]["source_id"], "src-03");

    // A bare object (no `output` wrapper) is accepted as-is.
    let bare = vec![json!({"source_id": "src-04"})];
    assert_eq!(
        compose_research(&bare)
            .expect("a bare object is accepted")
            .len(),
        1
    );

    // A malformed second item refuses, and the refusal names its iteration index.
    let malformed = vec![
        json!({"output": "{\"source_id\":\"src-05\"}"}),
        json!({"output": "not json"}),
    ];
    let refusal = compose_research(&malformed).expect_err("a malformed item refuses");
    assert_eq!(refusal.code, "invalid_research_item");
    assert_eq!(refusal.index, 1, "the refusal names the iteration index");
}

/// `@verify=B023.3` — JSON inside a fenced code block tagged `json` or with no language composes.
#[test]
fn compose_accepts_fenced_json() {
    let items = vec![
        json!({
            "output": r#"```json
{"source_id":"src-01","kind":"secondary"}
```"#
        }),
        json!({
            "output": r#"```
[{"source_id":"src-02"},{"source_id":"src-03"}]
```"#
        }),
    ];
    let research = compose_research(&items).expect("fenced JSON composes");
    assert_eq!(research.len(), 3, "the array flattens in order");
    assert_eq!(research[0]["source_id"], "src-01");
    assert_eq!(research[1]["source_id"], "src-02");
    assert_eq!(research[2]["source_id"], "src-03");
}

/// `@verify=B023.4` — prose around a fenced block or around one JSON object composes.
#[test]
fn compose_accepts_prose_wrapped_json() {
    let prose_fenced = vec![json!({
        "output": r#"Here is the research reference:
```json
{"source_id":"src-01","kind":"secondary"}
```
Let me know if you need anything else."#
    })];
    let research = compose_research(&prose_fenced).expect("prose + fenced JSON composes");
    assert_eq!(research.len(), 1);
    assert_eq!(research[0]["source_id"], "src-01");

    let prose_object = vec![json!({
        "output": "After reading the candidate source, the reference is {\"source_id\":\"src-02\",\"kind\":\"secondary\",\"claims\":[{\"text\":\"a claim\",\"locator\":\"ch. 1\"}]} and that is final."
    })];
    let research = compose_research(&prose_object).expect("prose around JSON composes");
    assert_eq!(research.len(), 1);
    assert_eq!(research[0]["source_id"], "src-02");

    let citation = vec![json!({
        "output": "As shown in [1], the reference is {\"source_id\":\"src-03\",\"kind\":\"secondary\"}."
    })];
    let research =
        compose_research(&citation).expect("an incidental [1] citation does not mask the object");
    assert_eq!(research.len(), 1);
    assert_eq!(research[0]["source_id"], "src-03");
}

/// `@verify=B023.5` — unparseable prose, arrays of non-objects and scalars refuse
/// `invalid_research_item` naming the iteration index.
#[test]
fn compose_refuses_unparseable_and_non_object() {
    let unparseable = vec![
        json!({"output": "{\"source_id\":\"src-01\"}"}),
        json!({"output": "I could not find any usable evidence."}),
    ];
    let refusal = compose_research(&unparseable).expect_err("prose with no JSON refuses");
    assert_eq!(refusal.code, "invalid_research_item");
    assert_eq!(refusal.index, 1);

    let non_object = vec![json!({
        "output": r#"```json
["just a string", 42]
```"#
    })];
    let refusal = compose_research(&non_object).expect_err("an array of non-objects refuses");
    assert_eq!(refusal.code, "invalid_research_item");
    assert_eq!(refusal.index, 0);
    assert!(
        refusal.detail.contains("not a JSON object"),
        "{}",
        refusal.detail
    );

    let scalar = vec![json!({"output": "42"})];
    let refusal = compose_research(&scalar).expect_err("a scalar refuses");
    assert_eq!(refusal.code, "invalid_research_item");
    assert_eq!(refusal.index, 0);

    // Malformed outer JSON must not be recovered as a nested valid fragment.
    let malformed_outer = vec![json!({
        "output": "{\"broken\": {\"source_id\":\"src-09\"}"
    })];
    let refusal = compose_research(&malformed_outer).expect_err("malformed outer JSON refuses");
    assert_eq!(refusal.code, "invalid_research_item");
    assert_eq!(refusal.index, 0);
}

/// @verify=R07.7 — the engine resolves `merge`'s `research` from `research_compose`, so the
/// merge input is a real `[ResearchRef]` of the expected length, not the raw loop outputs.
#[test]
fn merge_receives_composed_research() {
    let definition = definition();
    let mut engine = Engine::new(&definition).expect("the definition starts");

    let plan_in = plan_in(&["RQ-1:supports", "RQ-2:challenges"], 2, 0);
    let inputs = brief_inputs(&plan_in);
    let plan_value = serde_json::to_value(research_plan(&plan_in)).expect("the plan serialises");

    let mut rows: Vec<conveyor_workflow::engine::RecordedStep> = Vec::new();
    let mut merge_input: Option<Value> = None;

    for _ in 0..256 {
        let ctx = ctx(&inputs, &rows);
        let positions = Positions::new(&rows);
        let plan = conveyor_workflow::scheduler::plan(
            &definition,
            &mut engine,
            Uuid::nil(),
            &ctx,
            &positions,
        )
        .expect("plans a step");

        match plan {
            Plan::Execute(request) => {
                let output = match request.node_id.as_str() {
                    "research_plan" => plan_value.clone(),
                    "researcher" => {
                        // A real researcher output is `{"output": "<model JSON text>"}`.
                        let iteration = request
                            .iteration
                            .expect("a body node carries its iteration");
                        json!({
                            "output": format!(
                                "{{\"source_id\":\"src-0{iteration}\",\"kind\":\"secondary\"}}"
                            )
                        })
                    }
                    "research_compose" => {
                        let items = request.input["items"]
                            .as_array()
                            .expect("the loop outputs resolve into items")
                            .clone();
                        let research = compose_research(&items).expect("the outputs compose");
                        json!({
                            "research": research,
                            "outline_vocabulary": conveyor_workflow::blog_research::outline_vocabulary_guidance(None)
                        })
                    }
                    "merge" => {
                        merge_input = Some(request.input.clone());
                        json!({
                            "dossier": {
                                "document_id": "d1",
                                "sha256": "sha",
                                "toml": DOSSIER_TOML
                            },
                            "conflicts": [],
                            "stats": {
                                "sources": 1,
                                "claims": 4,
                                "artefacts": 0,
                                "open_questions": 0,
                                "dropped": 0
                            }
                        })
                    }
                    "outline" => json!({"output": OUTLINE_JSON, "turns": 1, "tool_calls": []}),
                    "slices" => json!({
                        "beat_slices": {
                            "claim": "slice-claim",
                            "transfer": "slice-transfer",
                            "mechanism": "slice-mechanism",
                            "frontier": "slice-frontier"
                        },
                        "claim_ids": {
                            "claim": ["c1"],
                            "transfer": ["c2"],
                            "mechanism": ["c3"],
                            "frontier": ["c4"]
                        },
                        "dossier": {
                            "document_id": "d1",
                            "sha256": "sha",
                            "toml": DOSSIER_TOML
                        },
                        "outline": "the article outline"
                    }),
                    other => panic!("unexpected node {other}"),
                };
                let row = conveyor_workflow::scheduler::apply(
                    &definition,
                    &mut engine,
                    &request,
                    HostResult::succeeded(output),
                )
                .expect("applies the outcome");
                rows.push(row);
            }
            Plan::Recorded(row) => {
                rows.push(row);
            }
            Plan::Finished(status) => {
                assert_eq!(status, RunStatus::Succeeded);
                break;
            }
            other => panic!("unexpected plan {other:?}"),
        }
    }

    let merge_input = merge_input.expect("the merge node executed");
    let research = merge_input["research"]
        .as_array()
        .expect("the merge input's research is a resolved array");
    assert_eq!(
        research.len(),
        2,
        "two researcher outputs compose into two research references"
    );
    assert_eq!(research[0]["source_id"], "src-01");
    assert_eq!(research[1]["source_id"], "src-02");
}

/// @verify=VCP.7 — the researcher prompt requests a `capture: {document_id, url}` reference and
/// the composed research output carries that capture through to the merge input unchanged.
#[test]
fn researcher_prompt_emits_capture() {
    let definition = definition();
    let researcher = definition.node("researcher").expect("the researcher node");
    let input = researcher
        .input_template
        .as_ref()
        .expect("researcher input");
    let messages = input["messages"].as_array().expect("messages");
    let system = messages
        .iter()
        .find(|message| message["role"] == json!("system"))
        .and_then(|message| message["content"].as_str())
        .expect("system prompt");
    assert!(system.contains("research.web_capture"), "{system}");
    assert!(system.contains("\"capture\""), "{system}");
    assert!(system.contains("\"document_id\""), "{system}");
    assert!(system.contains("\"url\""), "{system}");
    let user = messages
        .iter()
        .find(|message| message["role"] == json!("user"))
        .and_then(|message| message["content"].as_str())
        .expect("user prompt");
    assert!(user.contains("capture"), "{user}");
    assert!(
        user.contains("document_id") && user.contains("url"),
        "{user}"
    );

    let output = json!({
        "source_id": "src-01",
        "kind": "secondary",
        "capture": {"document_id": "d1", "url": "https://example.test/a"},
        "claims": [{"text": "A bounded queue sets the pace.", "locator": "ch. 4"}]
    });
    let items = vec![json!({"output": output.to_string()})];
    let research = compose_research(&items).expect("the research output composes");
    assert_eq!(research[0]["capture"]["document_id"], "d1");
    assert_eq!(research[0]["capture"]["url"], "https://example.test/a");
}

/// `@verify=BMD.4` — the outline planner prompt states the counted manifest character budgets in
/// both the Rust builder and its seeded workflow copy.
#[test]
fn outline_prompt_states_manifest_character_budgets() {
    #[derive(serde::Deserialize)]
    struct Envelope {
        workflows: Vec<Spec>,
    }
    #[derive(serde::Deserialize)]
    struct Spec {
        key: String,
        definition: Definition,
    }

    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../seed/processes/workflows/catalogue.yaml");
    let raw = std::fs::read_to_string(&path).expect("read the workflow seed");
    let envelope: Envelope = serde_saphyr::from_str(&raw).expect("the workflow seed parses");
    let seeded = envelope
        .workflows
        .iter()
        .find(|spec| spec.key == WORKFLOW_KEY)
        .expect("blog.research is seeded")
        .definition
        .clone();
    let rust = definition();

    assert!(
        OUTLINE_SYSTEM.contains("110-160 chars")
            && OUTLINE_SYSTEM.contains("count characters")
            && OUTLINE_SYSTEM.contains("aim for 130-150"),
        "the Rust outline prompt states the counted manifest budgets: {OUTLINE_SYSTEM}"
    );
    for (label, workflow) in [("seed", &seeded), ("builder", &rust)] {
        let input = workflow
            .node("outline")
            .unwrap_or_else(|| panic!("{label} declares the outline node"))
            .input_template
            .as_ref()
            .unwrap_or_else(|| panic!("{label} outline input template"));
        let system = input["messages"][0]["content"]
            .as_str()
            .expect("outline system prompt");
        let user = input["messages"][1]["content"]
            .as_str()
            .expect("outline user prompt");
        assert!(
            system.contains("110-160 chars") && system.contains("count characters"),
            "{label} outline system prompt states counted description budget: {system}"
        );
        assert!(
            system.contains("aim for 130-150"),
            "{label} outline system prompt states the description aim: {system}"
        );
        assert!(
            user.contains("count characters"),
            "{label} outline user prompt repeats the character-count instruction: {user}"
        );
    }
}

/// The seeded YAML is the real published workflow; this keeps it in step with the Rust builder.
#[test]
fn definition_in_seed_matches_the_rust_builder() {
    #[derive(serde::Deserialize)]
    struct Envelope {
        workflows: Vec<Spec>,
    }
    #[derive(serde::Deserialize)]
    struct Spec {
        key: String,
        definition: Definition,
    }

    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../seed/processes/workflows/catalogue.yaml");
    let raw = std::fs::read_to_string(&path).expect("read the workflow seed");
    let envelope: Envelope = serde_saphyr::from_str(&raw).expect("the workflow seed parses");
    let seeded = envelope
        .workflows
        .iter()
        .find(|spec| spec.key == WORKFLOW_KEY)
        .expect("blog.research is seeded")
        .definition
        .clone();
    let rust = definition();

    assert_eq!(seeded.schema, rust.schema);
    let shape = |definition: &Definition| {
        definition
            .nodes
            .iter()
            .map(|node| {
                (
                    node.id.clone(),
                    node.kind,
                    node.action.clone(),
                    node.timeout_ms,
                    node.input_template.clone(),
                    node.predicate.clone(),
                    node.items.clone(),
                    node.max_iterations,
                )
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        shape(&seeded),
        shape(&rust),
        "node ids/kinds/actions/timeouts/input_templates/predicates/items drift"
    );
    assert_eq!(seeded.edges, rust.edges, "edges drift");
}

fn collect_seed_yaml(dir: &Path, files: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("read seed/processes") {
        let path = entry.expect("seed dir entry").path();
        if path.is_dir() {
            collect_seed_yaml(&path, files);
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("yaml") {
            files.push(path);
        }
    }
}

/// `@verify=B023.6` — every `timeout_ms` under `seed/processes/**` fits the scheduler's 600000 ms
/// node cap.
#[test]
fn seeded_workflow_timeouts_stay_within_the_cap() {
    let seed_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../seed/processes");
    let mut files = Vec::new();
    collect_seed_yaml(&seed_root, &mut files);
    assert!(!files.is_empty(), "the seed tree carries YAML files");

    let mut checked = 0usize;
    for file in files {
        let raw = std::fs::read_to_string(&file).expect("read a seed YAML file");
        for (line_index, line) in raw.lines().enumerate() {
            let Some((before, value)) = line.split_once("timeout_ms:") else {
                continue;
            };
            // Match the key itself, not a suffix such as `other_timeout_ms:`, and accept both
            // block style and flow-style (`{timeout_ms: 600000}`) values.
            if !(before.is_empty()
                || before
                    .chars()
                    .last()
                    .is_some_and(|c| c.is_whitespace() || c == '{' || c == ','))
            {
                continue;
            }
            let digits: String = value
                .trim_start()
                .trim_start_matches('"')
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .collect();
            let ms: i64 = digits.parse().unwrap_or_else(|_| {
                panic!(
                    "{}:{}: timeout_ms is not an integer: {}",
                    file.display(),
                    line_index + 1,
                    line.trim()
                )
            });
            assert!(
                (1..=MAX_TIMEOUT_MS).contains(&ms),
                "{}:{}: timeout_ms {ms} exceeds the {MAX_TIMEOUT_MS} ms cap",
                file.display(),
                line_index + 1
            );
            checked += 1;
        }
    }
    assert!(checked >= 1, "the seed tree carries timeout_ms values");
}

/// `@verify=B023.7` — the seeded `blog.research` researcher and the Rust builder use the live
/// working profile: 24 turns, 50 tool calls and 600000 ms.
#[test]
fn researcher_seed_and_builder_use_the_live_working_profile() {
    #[derive(serde::Deserialize)]
    struct Envelope {
        workflows: Vec<Spec>,
    }
    #[derive(serde::Deserialize)]
    struct Spec {
        key: String,
        definition: Definition,
    }

    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../seed/processes/workflows/catalogue.yaml");
    let raw = std::fs::read_to_string(&path).expect("read the workflow seed");
    let envelope: Envelope = serde_saphyr::from_str(&raw).expect("the workflow seed parses");
    let seeded = envelope
        .workflows
        .iter()
        .find(|spec| spec.key == WORKFLOW_KEY)
        .expect("blog.research is seeded")
        .definition
        .clone();
    let rust = definition();

    for (label, workflow) in [("seed", &seeded), ("builder", &rust)] {
        let node = workflow
            .node("researcher")
            .unwrap_or_else(|| panic!("{label} declares the researcher node"));
        assert_eq!(
            node.timeout_ms,
            Some(600_000),
            "{label} researcher node timeout"
        );
        let input = node
            .input_template
            .as_ref()
            .unwrap_or_else(|| panic!("{label} researcher input template"));
        assert_eq!(input["max_turns"], json!(24), "{label} max_turns");
        assert_eq!(input["max_tool_calls"], json!(50), "{label} max_tool_calls");
        assert_eq!(input["timeout_ms"], json!(600_000), "{label} timeout_ms");
    }
    assert_eq!(RESEARCHER_MAX_TURNS, 24);
    assert_eq!(RESEARCHER_MAX_TOOL_CALLS, 50);
    assert_eq!(RESEARCHER_TIMEOUT_MS, 600_000);
}

/// `@verify=BRO.4` — the outline prompt in the Rust builder and the seeded workflow states the
/// allowed beat keys, requires the four core keys as non-empty arrays, includes the complete JSON
/// example and keeps the counted manifest budgets.
#[test]
fn outline_prompt_requires_core_beats_with_example() {
    #[derive(serde::Deserialize)]
    struct Envelope {
        workflows: Vec<Spec>,
    }
    #[derive(serde::Deserialize)]
    struct Spec {
        key: String,
        definition: Definition,
    }

    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../seed/processes/workflows/catalogue.yaml");
    let raw = std::fs::read_to_string(&path).expect("read the workflow seed");
    let envelope: Envelope = serde_saphyr::from_str(&raw).expect("the workflow seed parses");
    let seeded = envelope
        .workflows
        .iter()
        .find(|spec| spec.key == WORKFLOW_KEY)
        .expect("blog.research is seeded")
        .definition
        .clone();
    let rust = definition();

    for marker in [
        "allowed keys are ONLY \"claim\", \"classical\", \"transfer\", \"mechanism\", \"evidence\", \"frontier\" and \"action\"",
        "four core beat keys \"claim\", \"transfer\", \"mechanism\" and \"frontier\" are MANDATORY",
        "Example JSON",
        "\"beat_claims\": {\"claim\": [\"c0123456789ab\"]",
        "110-160 chars",
        "aim for 130-150",
        "count characters",
    ] {
        assert!(
            OUTLINE_SYSTEM.contains(marker),
            "the Rust outline prompt is missing {marker:?}: {OUTLINE_SYSTEM}"
        );
    }
    for (label, workflow) in [("seed", &seeded), ("builder", &rust)] {
        let input = workflow
            .node("outline")
            .unwrap_or_else(|| panic!("{label} declares the outline node"))
            .input_template
            .as_ref()
            .unwrap_or_else(|| panic!("{label} outline input template"));
        let system = input["messages"][0]["content"]
            .as_str()
            .expect("outline system prompt");
        let user = input["messages"][1]["content"]
            .as_str()
            .expect("outline user prompt");
        for marker in [
            "four core beat keys \"claim\", \"transfer\", \"mechanism\" and \"frontier\" are MANDATORY",
            "Example JSON",
            "\"claim\": [\"c0123456789ab\"]",
            "count characters",
        ] {
            assert!(
                system.contains(marker),
                "{label} outline system prompt is missing {marker:?}: {system}"
            );
        }
        assert!(
            user.contains(
                "beat_claims object MUST include the four core keys claim, transfer, mechanism and frontier"
            ) && user.contains("the only allowed optional keys are classical, evidence and action"),
            "{label} outline user prompt states the core-key requirement: {user}"
        );
    }
}

/// `@verify=BRO.5` — the researcher system/user prompts and live profile in the Rust builder and
/// the seeded workflow carry the v6 constraints and `max_turns` 24.
#[test]
fn researcher_prompt_carries_v6_constraints_and_profile() {
    #[derive(serde::Deserialize)]
    struct Envelope {
        workflows: Vec<Spec>,
    }
    #[derive(serde::Deserialize)]
    struct Spec {
        key: String,
        definition: Definition,
    }

    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../seed/processes/workflows/catalogue.yaml");
    let raw = std::fs::read_to_string(&path).expect("read the workflow seed");
    let envelope: Envelope = serde_saphyr::from_str(&raw).expect("the workflow seed parses");
    let seeded = envelope
        .workflows
        .iter()
        .find(|spec| spec.key == WORKFLOW_KEY)
        .expect("blog.research is seeded")
        .definition
        .clone();
    let rust = definition();

    for (label, workflow) in [("seed", &seeded), ("builder", &rust)] {
        let node = workflow
            .node("researcher")
            .unwrap_or_else(|| panic!("{label} declares the researcher node"));
        assert_eq!(
            node.timeout_ms,
            Some(600_000),
            "{label} researcher node timeout"
        );
        let input = node
            .input_template
            .as_ref()
            .unwrap_or_else(|| panic!("{label} researcher input template"));
        assert_eq!(input["max_turns"], json!(24), "{label} max_turns");
        assert_eq!(input["max_tool_calls"], json!(50), "{label} max_tool_calls");
        assert_eq!(input["timeout_ms"], json!(600_000), "{label} timeout_ms");
        let system = input["messages"][0]["content"]
            .as_str()
            .expect("researcher system prompt");
        let user = input["messages"][1]["content"]
            .as_str()
            .expect("researcher user prompt");
        for marker in [
            "Use at most 10 tool calls",
            "never repeat an identical tool call",
            "never re-capture a URL",
            "typed unavailable, stop retrying it",
            "return the JSON research reference immediately",
            "open_questions",
            "never the research item id",
            "candidate source ids",
        ] {
            assert!(
                system.contains(marker),
                "{label} researcher system prompt is missing {marker:?}: {system}"
            );
        }
        for marker in [
            "at most 10 tool calls",
            "never repeat an identical call",
            "re-capture a URL",
            "stop retrying a typed unavailable",
            "immediately",
            "candidate source ids",
            "never the item id",
        ] {
            assert!(
                user.contains(marker),
                "{label} researcher user prompt is missing {marker:?}: {user}"
            );
        }
    }
    assert_eq!(RESEARCHER_MAX_TURNS, 24);
    assert_eq!(RESEARCHER_MAX_TOOL_CALLS, 50);
    assert_eq!(RESEARCHER_TIMEOUT_MS, 600_000);
}

/// `@verify=B023R.4` — every repository-backed conveyor claim carries a matching dated
/// `repo_path` artefact in the researcher prompt, in both the Rust builder and the seeded
/// workflow, while an external-source claim needs no conveyor artefact.
#[test]
fn researcher_prompt_requires_repo_path_artefact() {
    let system_markers = [
        "For EVERY claim whose locator names a conveyor repository path",
        "kind \"repo_path\"",
        "ref set to that repository path without the section suffix",
        "date the observation date YYYY-MM-DD",
        "claim equal to the claim's exact text",
        "never omit the artefact for a claim taken from a repository file",
        "external source (a chapter/page locator or a captured URL) is a secondary citation and needs no conveyor artefact",
    ];
    let user_markers = [
        "for EVERY claim whose locator names a conveyor repository path",
        "kind \"repo_path\" artefact",
        "ref = that path without the section suffix",
        "date YYYY-MM-DD",
        "claim = the claim's exact text",
    ];
    for marker in system_markers {
        assert!(
            RESEARCHER_SYSTEM.contains(marker),
            "the Rust researcher system prompt is missing {marker:?}: {RESEARCHER_SYSTEM}"
        );
    }
    for marker in user_markers {
        assert!(
            RESEARCHER_USER.contains(marker),
            "the Rust researcher user prompt is missing {marker:?}: {RESEARCHER_USER}"
        );
    }

    #[derive(serde::Deserialize)]
    struct Envelope {
        workflows: Vec<Spec>,
    }
    #[derive(serde::Deserialize)]
    struct Spec {
        key: String,
        definition: Definition,
    }
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../seed/processes/workflows/catalogue.yaml");
    let raw = std::fs::read_to_string(&path).expect("read the workflow seed");
    let envelope: Envelope = serde_saphyr::from_str(&raw).expect("the workflow seed parses");
    let seeded = envelope
        .workflows
        .iter()
        .find(|spec| spec.key == WORKFLOW_KEY)
        .expect("blog.research is seeded")
        .definition
        .clone();
    let rust = definition();
    for (label, workflow) in [("seed", &seeded), ("builder", &rust)] {
        let node = workflow
            .node("researcher")
            .unwrap_or_else(|| panic!("{label} declares the researcher node"));
        let input = node
            .input_template
            .as_ref()
            .unwrap_or_else(|| panic!("{label} researcher input template"));
        let system = input["messages"][0]["content"]
            .as_str()
            .expect("researcher system prompt");
        let user = input["messages"][1]["content"]
            .as_str()
            .expect("researcher user prompt");
        for marker in system_markers {
            assert!(
                system.contains(marker),
                "{label} researcher system prompt is missing {marker:?}: {system}"
            );
        }
        for marker in user_markers {
            assert!(
                user.contains(marker),
                "{label} researcher user prompt is missing {marker:?}: {user}"
            );
        }
    }
}

/// `@verify=BRO.8` — the outline prompt receives the exact allowed taxonomy, evidence, role,
/// relevance and audience ids from the pinned vocabulary (never invented ids such as
/// `ai-orchestration`), in the Rust prompt and the rendered user message.
#[test]
fn outline_prompt_carries_exact_vocabulary() {
    let vocabulary = conveyor_blog::load_vocabulary(&conveyor_blog::VocabularyInput {
        content_ref: "fixture".to_owned(),
        taxonomy_json: include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/blog/fixtures/homepage/taxonomy-pinned.json"
        ))
        .to_owned(),
        role_map_md: include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/blog/fixtures/homepage/role-map.md"
        ))
        .to_owned(),
        research_questions_md: include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/blog/fixtures/homepage/research-questions.md"
        ))
        .to_owned(),
        sources_toml: include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/blog/fixtures/homepage/sources.toml"
        ))
        .to_owned(),
        build_py: include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/blog/fixtures/homepage/build.py"
        ))
        .to_owned(),
    })
    .expect("the pinned vocabulary loads");
    let guidance = outline_vocabulary_guidance(Some(&vocabulary));
    for expected in [
        "Allowed taxonomy topics (choose 2-5 exact ids):",
        "throughput",
        "visual-management",
        "ai-inference",
        "platform",
        "Allowed evidence ids (choose exactly one):",
        "hypothesis",
        "measured",
        "Allowed role ids from role-map.md:",
        "principal-admin",
        "job-product-owner",
        "Allowed role relevance ids:",
        "primary",
        "Allowed audience ids:",
        "leader",
    ] {
        assert!(
            guidance.contains(expected),
            "guidance misses {expected:?}: {guidance}"
        );
    }
    assert!(
        !guidance.contains("ai-orchestration"),
        "an invented live topic is not an allowed id: {guidance}"
    );
    assert!(
        outline_vocabulary_guidance(None).contains("never invent a taxonomy id"),
        "the no-vocabulary fallback forbids invention"
    );
    for marker in [
        "exact allowed vocabulary ids",
        "allowed topic ids in the user message",
        "Never invent, translate or paraphrase",
    ] {
        assert!(
            OUTLINE_SYSTEM.contains(marker),
            "OUTLINE_SYSTEM misses {marker:?}: {OUTLINE_SYSTEM}"
        );
    }
    assert!(
        OUTLINE_USER.contains("{{nodes.research_compose.output.outline_vocabulary}}"),
        "OUTLINE_USER embeds the composed vocabulary guidance: {OUTLINE_USER}"
    );

    let plan_in = plan_in(&["RQ-1:supports"], 1, 0);
    let ctx = TemplateCtx {
        run: json!({"id": "run-1", "inputs": brief_inputs(&plan_in)}),
        steps: Vec::new(),
        card: json!({}),
        board: json!({}),
        process: json!({"key": WORKFLOW_KEY, "version": 1}),
        loops: json!({}),
        nodes: json!({
            "merge": {"output": {"dossier": {"toml": DOSSIER_TOML}}},
            "research_compose": {"output": {"outline_vocabulary": guidance}}
        }),
        position: 1,
    };
    let rendered = resolve(&json!(OUTLINE_USER), &ctx)
        .expect("the outline user prompt renders with the composed vocabulary")
        .as_str()
        .expect("the outline user prompt is a string")
        .to_owned();
    assert!(
        rendered.contains("Allowed taxonomy topics (choose 2-5 exact ids):")
            && rendered.contains("visual-management")
            && rendered.contains("job-product-owner")
            && rendered.contains("Allowed audience ids:"),
        "the rendered outline prompt carries the exact allowed ids: {rendered}"
    );
    assert!(
        rendered.contains("never invent an id"),
        "the rendered outline prompt forbids invented ids: {rendered}"
    );
}

/// `@verify=BRO.6` — `compose_research` refuses a research loop item id (`research-N`) as a
/// `source_id` in an object or array reference, while a real candidate source id composes.
#[test]
fn research_item_id_is_not_a_source_id() {
    assert_eq!(research_item_id(0), "research-1");
    assert_eq!(research_item_id(7), "research-8");
    assert!(is_research_item_id("research-1"));
    assert!(is_research_item_id("research-8"));
    assert!(!is_research_item_id("src-01"));
    assert!(!is_research_item_id("research-"));
    assert!(!is_research_item_id("research-x"));

    let valid = vec![json!({
        "output": "{\"source_id\":\"src-01\",\"kind\":\"secondary\"}"
    })];
    let research = compose_research(&valid).expect("a candidate source id composes");
    assert_eq!(research[0]["source_id"], "src-01");

    for bad in [
        vec![json!({
            "output": "{\"source_id\":\"research-1\",\"kind\":\"secondary\"}"
        })],
        vec![json!({
            "output": "[{\"source_id\":\"research-2\"}]"
        })],
    ] {
        let refusal = compose_research(&bad).expect_err("a loop item id as source_id refuses");
        assert_eq!(refusal.code, "invalid_research_item");
        assert_eq!(refusal.index, 0, "the refusal names the iteration index");
        assert!(
            refusal.detail.contains("loop item id") && refusal.detail.contains("candidate source"),
            "the refusal names the rule: {}",
            refusal.detail
        );
    }
}

/// `@verify=B023C.1` — the live B-023 researcher returned a 40-hex git blob SHA
/// (`010ccb78…`, `docs/design/GEMBA-WALK-PRESENCE.md` `blob_sha`) as `capture.document_id`
/// instead of a capture UUID. Both the Rust builder and the seeded workflow must require the exact
/// 36-character UUID returned by `research.web_capture`, forbid blob/content/commit hashes and
/// repository paths, and require capturing a repository document when no stored capture exists.
#[test]
fn researcher_prompt_requires_capture_uuid() {
    let system_markers = [
        "The capture.document_id MUST be the exact 36-character UUID string returned by research.web_capture",
        "NEVER put a git blob SHA",
        "content_sha256 or text_sha256 hash",
        "commit SHA or a repository path",
        "NEVER capture a conveyor repository document as the source capture",
        "Never fabricate a document_id",
    ];
    let user_markers = [
        "the exact 36-character UUID returned by research.web_capture",
        "Never put a git blob SHA, content hash, commit SHA or repository path in capture.document_id",
        "The capture MUST be a published secondary source captured for that source_id with research.web_capture, never a conveyor repository document",
    ];
    for marker in system_markers {
        assert!(
            RESEARCHER_SYSTEM.contains(marker),
            "the Rust researcher system prompt is missing {marker:?}: {RESEARCHER_SYSTEM}"
        );
    }
    for marker in user_markers {
        assert!(
            RESEARCHER_USER.contains(marker),
            "the Rust researcher user prompt is missing {marker:?}: {RESEARCHER_USER}"
        );
    }

    #[derive(serde::Deserialize)]
    struct Envelope {
        workflows: Vec<Spec>,
    }
    #[derive(serde::Deserialize)]
    struct Spec {
        key: String,
        definition: Definition,
    }
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../seed/processes/workflows/catalogue.yaml");
    let raw = std::fs::read_to_string(&path).expect("read the workflow seed");
    let envelope: Envelope = serde_saphyr::from_str(&raw).expect("the workflow seed parses");
    let seeded = envelope
        .workflows
        .iter()
        .find(|spec| spec.key == WORKFLOW_KEY)
        .expect("blog.research is seeded")
        .definition
        .clone();
    let rust = definition();
    for (label, workflow) in [("seed", &seeded), ("builder", &rust)] {
        let input = workflow
            .node("researcher")
            .unwrap_or_else(|| panic!("{label} declares the researcher node"))
            .input_template
            .as_ref()
            .unwrap_or_else(|| panic!("{label} researcher input template"));
        let system = input["messages"][0]["content"]
            .as_str()
            .expect("researcher system prompt");
        let user = input["messages"][1]["content"]
            .as_str()
            .expect("researcher user prompt");
        for marker in system_markers {
            assert!(
                system.contains(marker),
                "{label} researcher system prompt is missing {marker:?}: {system}"
            );
        }
        for marker in user_markers {
            assert!(
                user.contains(marker),
                "{label} researcher user prompt is missing {marker:?}: {user}"
            );
        }
    }
}

/// Supporting evidence for B023C.2 — `compose_research` refuses a malformed capture shape
/// (non-object, missing/blank document_id, unknown field) at the compose boundary, naming the
/// iteration, while a capture carrying a UUID string composes unchanged.
#[test]
fn compose_research_validates_capture_shape() {
    let valid = json!({
        "output": serde_json::to_string(&json!({
            "source_id": "src-01",
            "kind": "secondary",
            "capture": {
                "document_id": "393493aa-0172-50ec-915b-77ebe9bb40f6",
                "url": "https://www.lean.org/lexicon-terms/visual-management/"
            }
        }))
        .expect("json")
    });
    let research = compose_research(&[valid]).expect("a UUID capture composes");
    assert_eq!(
        research[0]["capture"]["document_id"],
        "393493aa-0172-50ec-915b-77ebe9bb40f6"
    );

    for (label, capture) in [
        (
            "non-object",
            json!("010ccb78c68d7771e58b39fca3440d2903da9d2e"),
        ),
        (
            "missing document_id",
            json!({"url": "https://example.test/page"}),
        ),
        ("blank document_id", json!({"document_id": "   "})),
        ("non-string document_id", json!({"document_id": 42})),
        (
            "unknown capture field",
            json!({"document_id": "393493aa-0172-50ec-915b-77ebe9bb40f6", "blob_sha": "x"}),
        ),
    ] {
        let bad = vec![json!({
            "output": serde_json::to_string(&json!({
                "source_id": "src-01",
                "kind": "secondary",
                "capture": capture
            }))
            .expect("json")
        })];
        let refusal = compose_research(&bad).expect_err(label);
        assert_eq!(refusal.code, "invalid_research_item", "{label}");
        assert_eq!(
            refusal.index, 0,
            "{label}: the refusal names the iteration index"
        );
        assert!(
            refusal.detail.contains("capture"),
            "{label}: the refusal names the capture field: {}",
            refusal.detail
        );
    }
}

/// `@verify=B023SRC.1` — the B-023 brief plans candidate source ids separately from the brief's
/// artefact references, deterministically and with every brief id placed once.
#[test]
fn research_plan_separates_candidate_sources_from_artefacts() {
    let brief = ResearchPlanIn {
        claim: "Conveyor makes the state of AI work visible on its boards without asking anyone, but no measurement yet shows that visibility shortens feedback or reduces rework.".to_owned(),
        rqs: vec!["RQ-8:supports".to_owned()],
        sources: vec!["imai-gemba-kaizen".to_owned()],
        artefacts: vec![
            "nonagenticai/conveyor docs/design/GEMBA-WALK-PRESENCE.md §1 Presence".to_owned(),
            "nonagenticai/conveyor docs/design/GEMBA-WALK-PRESENCE.md §2 The stream".to_owned(),
            "nonagenticai/conveyor docs/SPEC_V2.md §4.7 computed queues".to_owned(),
            "https://www.lean.org/lexicon-terms/visual-management/".to_owned(),
        ],
        questions: Vec::new(),
        max_items: None,
    };
    let first = research_plan(&brief);
    let second = research_plan(&brief);
    assert_eq!(first, second, "the plan is deterministic");
    let ResearchPlanResult::Plan { items, count } = first else {
        panic!("the B-023 brief plans: {first:?}");
    };
    assert_eq!(count, 1);
    assert_eq!(items[0].id, "research-1");
    assert_eq!(
        items[0].source_ids,
        vec!["imai-gemba-kaizen".to_owned()],
        "only the brief source id is a candidate source id"
    );
    assert_eq!(items[0].sources, "imai-gemba-kaizen");
    assert_eq!(
        items[0].artefact_ids.len(),
        4,
        "{:?}",
        items[0].artefact_ids
    );
    assert!(
        items[0]
            .artefact_ids
            .contains(&"https://www.lean.org/lexicon-terms/visual-management/".to_owned())
    );
    assert!(
        !items[0]
            .source_ids
            .iter()
            .any(|id| id.contains("GEMBA-WALK-PRESENCE.md"))
    );
    let rendered = resolve(
        &json!("Question: {{loops.research.item.question}}. Candidate source ids: {{loops.research.item.sources}}. Candidate artefacts: {{loops.research.item.artefacts}}."),
        &TemplateCtx {
            run: json!({"id": "run-1", "inputs": brief_inputs(&brief)}),
            steps: Vec::new(),
            card: json!({}),
            board: json!({}),
            process: json!({"key": WORKFLOW_KEY, "version": 1}),
            loops: json!({"research": {"item": serde_json::to_value(&items[0]).expect("item")}}),
            nodes: json!({}),
            position: 1,
        },
    )
    .expect("the item prompt template resolves")
    .as_str()
    .expect("rendered prompt")
    .to_owned();
    assert!(
        rendered.contains("Candidate source ids: imai-gemba-kaizen")
            && rendered.contains("Candidate artefacts:")
            && rendered.contains("GEMBA-WALK-PRESENCE.md")
            && rendered.contains("lean.org/lexicon-terms/visual-management/"),
        "the item names source and artefact candidates separately: {rendered}"
    );
}

/// `@verify=B023SRC.2` — compose refuses a repository-path or comma-joined repository-path
/// source_id as an artefact, never mapping it to the book source id, while the exact candidate
/// source id and the loop item id still map.
#[test]
fn compose_refuses_artefact_source_id() {
    let plan_in = ResearchPlanIn {
        claim: "Conveyor makes the state of AI work visible on its boards.".to_owned(),
        rqs: vec!["RQ-8:supports".to_owned()],
        sources: vec!["imai-gemba-kaizen".to_owned()],
        artefacts: vec![
            "nonagenticai/conveyor docs/design/GEMBA-WALK-PRESENCE.md §1 Presence".to_owned(),
            "nonagenticai/conveyor docs/design/GEMBA-WALK-PRESENCE.md §2 The stream".to_owned(),
        ],
        questions: Vec::new(),
        max_items: None,
    };
    let ResearchPlanResult::Plan { items, .. } = research_plan(&plan_in) else {
        panic!("the B-023 brief plans");
    };
    let live_source_id = "nonagenticai/conveyor docs/design/GEMBA-WALK-PRESENCE.md §1 Presence";
    let joined = "nonagenticai/conveyor docs/design/GEMBA-WALK-PRESENCE.md §1 Presence, nonagenticai/conveyor docs/design/GEMBA-WALK-PRESENCE.md §2 The stream";
    for offending in [live_source_id, joined] {
        let loop_outputs = vec![json!({"output": json!({
            "source_id": offending,
            "kind": "secondary",
            "capture": {"document_id": "393493aa-0172-50ec-915b-77ebe9bb40f6", "url": "https://www.lean.org/lexicon-terms/visual-management/"},
            "claims": [{"text": "Presence is computed.", "locator": "docs/design/GEMBA-WALK-PRESENCE.md §1 Presence"}]
        }).to_string()})];
        let refusal = compose_research_with_plan(&loop_outputs, &items, &plan_in.sources)
            .expect_err("an artefact source_id refuses");
        assert_eq!(refusal.code, "invalid_research_item");
        assert_eq!(refusal.index, 0);
        assert!(
            refusal.detail.contains("artefact") || refusal.detail.contains("artifact"),
            "the refusal names the artefact rule: {}",
            refusal.detail
        );
        assert!(
            refusal.detail.contains("candidate source"),
            "the refusal names the candidate source rule: {}",
            refusal.detail
        );
    }

    for source_id in ["imai-gemba-kaizen", "research-1"] {
        let loop_outputs = vec![json!({"output": json!({
            "source_id": source_id,
            "kind": "secondary",
            "capture": {"document_id": "393493aa-0172-50ec-915b-77ebe9bb40f6", "url": "https://www.lean.org/lexicon-terms/visual-management/"},
            "claims": [{"text": "Visual management makes work visible.", "locator": "Visual Management definition"}]
        }).to_string()})];
        let composed = compose_research_with_plan(&loop_outputs, &items, &plan_in.sources)
            .expect("the candidate source id and loop item id map");
        assert_eq!(composed[0]["source_id"], json!("imai-gemba-kaizen"));
    }
}

/// `@verify=B023SRC.3` — the researcher prompt in Rust and the seed requires one candidate
/// source id, a captured published secondary source (never a conveyor repository document) and
/// artefact recording for repository paths.
#[test]
fn researcher_prompt_source_identity_rules() {
    let system_markers = [
        "source_id\" MUST be exactly one candidate source id",
        "never the research item id (such as \"research-1\")",
        "never an artefact, repository path or URL",
        "The capture MUST be the captured published secondary source for that source_id",
        "NEVER capture a conveyor repository document as the source capture",
        "never use a GitHub blob or raw file URL as a capture",
        "a conveyor repository path is an artefact, recorded in artefacts with kind \"repo_path\"",
        "Cite the captured secondary source by its own section heading or capture URL, never by a conveyor repository path",
    ];
    let user_markers = [
        "Candidate source ids: {{loops.research.item.sources}}",
        "Candidate artefacts: {{loops.research.item.artefacts}}",
        "never an artefact, repository path or URL",
        "The capture MUST be a published secondary source captured for that source_id with research.web_capture, never a conveyor repository document",
        "repository paths belong in `artefacts` with kind \"repo_path\"",
    ];
    for marker in system_markers {
        assert!(
            RESEARCHER_SYSTEM.contains(marker),
            "RESEARCHER_SYSTEM misses {marker:?}: {RESEARCHER_SYSTEM}"
        );
    }
    for marker in user_markers {
        assert!(
            RESEARCHER_USER.contains(marker),
            "RESEARCHER_USER misses {marker:?}: {RESEARCHER_USER}"
        );
    }
    #[derive(serde::Deserialize)]
    struct Envelope {
        workflows: Vec<Spec>,
    }
    #[derive(serde::Deserialize)]
    struct Spec {
        key: String,
        definition: Definition,
    }
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../seed/processes/workflows/catalogue.yaml");
    let raw = std::fs::read_to_string(&path).expect("read the workflow seed");
    let envelope: Envelope = serde_saphyr::from_str(&raw).expect("the workflow seed parses");
    let seeded = envelope
        .workflows
        .iter()
        .find(|spec| spec.key == WORKFLOW_KEY)
        .expect("blog.research is seeded")
        .definition
        .clone();
    let rust = definition();
    for (label, workflow) in [("seed", &seeded), ("builder", &rust)] {
        let input = workflow
            .node("researcher")
            .unwrap_or_else(|| panic!("{label} declares the researcher node"))
            .input_template
            .as_ref()
            .unwrap_or_else(|| panic!("{label} researcher input template"));
        let system = input["messages"][0]["content"]
            .as_str()
            .expect("researcher system prompt");
        let user = input["messages"][1]["content"]
            .as_str()
            .expect("researcher user prompt");
        for marker in system_markers {
            assert!(
                system.contains(marker),
                "{label} researcher system prompt misses {marker:?}: {system}"
            );
        }
        for marker in user_markers {
            assert!(
                user.contains(marker),
                "{label} researcher user prompt misses {marker:?}: {user}"
            );
        }
    }
}

/// `@verify=B023J.3` — the Rust researcher system/user prompts and the seeded `blog.research`
/// researcher messages require returning only one JSON object with no prose before or after and
/// no markdown code fence, and require `source_id` to be exactly one candidate source id, never a
/// comma-separated list of two or more candidate ids.
#[test]
fn researcher_prompt_requires_json_only_and_single_source_id() {
    let system_markers = [
        "Choose exactly ONE candidate source id",
        "never a comma-separated list of two or more candidate ids",
        "Return ONLY the JSON object with no prose before or after it and no markdown code fence",
    ];
    let user_markers = [
        "Set `source_id` to exactly ONE candidate source id",
        "never a comma-separated list of two or more candidate ids",
        "Return ONLY the JSON object with no prose before or after and no markdown code fence",
    ];
    for marker in system_markers {
        assert!(
            RESEARCHER_SYSTEM.contains(marker),
            "the Rust researcher system prompt is missing {marker:?}: {RESEARCHER_SYSTEM}"
        );
    }
    for marker in user_markers {
        assert!(
            RESEARCHER_USER.contains(marker),
            "the Rust researcher user prompt is missing {marker:?}: {RESEARCHER_USER}"
        );
    }

    #[derive(serde::Deserialize)]
    struct Envelope {
        workflows: Vec<Spec>,
    }
    #[derive(serde::Deserialize)]
    struct Spec {
        key: String,
        definition: Definition,
    }
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../seed/processes/workflows/catalogue.yaml");
    let raw = std::fs::read_to_string(&path).expect("read the workflow seed");
    let envelope: Envelope = serde_saphyr::from_str(&raw).expect("the workflow seed parses");
    let seeded = envelope
        .workflows
        .iter()
        .find(|spec| spec.key == WORKFLOW_KEY)
        .expect("blog.research is seeded")
        .definition
        .clone();
    let rust = definition();
    for (label, workflow) in [("seed", &seeded), ("builder", &rust)] {
        let input = workflow
            .node("researcher")
            .unwrap_or_else(|| panic!("{label} declares the researcher node"))
            .input_template
            .as_ref()
            .unwrap_or_else(|| panic!("{label} researcher input template"));
        let system = input["messages"][0]["content"]
            .as_str()
            .expect("researcher system prompt");
        let user = input["messages"][1]["content"]
            .as_str()
            .expect("researcher user prompt");
        for marker in system_markers {
            assert!(
                system.contains(marker),
                "{label} researcher system prompt is missing {marker:?}: {system}"
            );
        }
        for marker in user_markers {
            assert!(
                user.contains(marker),
                "{label} researcher user prompt is missing {marker:?}: {user}"
            );
        }
    }
}
