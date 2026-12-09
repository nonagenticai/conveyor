//! R06 (#1979) — the framings fan out to 1..=5, composed and guarded by id.
//!
//! Each test carries one `@verify=R06.N` tag. The workflow document is the real
//! `blog::divergent_authoring_definition()`; the pure composer and merge guard are exercised
//! directly, and the graph shape is asserted where a scenario is about the chain, not a run.

use std::collections::BTreeSet;

use conveyor_workflow::NodeKindTag;
use conveyor_workflow::blog::{
    ArgumentCore, AxisScores, BeatAssignment, BeatSource, CORE_BEATS, CoreSection, DRAFT_BEATS,
    FRAMING_CAP, FRAMINGS, FramingsPlanIn, FramingsPlanResult, JUDGE_PROMPT_BUDGET, JUDGE_RUBRIC,
    Judgement, MergeVerdict, PROMPT_OVER_BUDGET, check_merge_plan, compose_cores,
    divergent_authoring_definition, framings_plan,
};

/// A commission requesting `framings` framings and a seven-beat slice map.
fn input(framings: u32) -> FramingsPlanIn {
    let mut beat_slices = std::collections::BTreeMap::new();
    for beat in DRAFT_BEATS {
        beat_slices.insert(beat.to_owned(), format!("slice-{beat}"));
    }
    FramingsPlanIn {
        commission: conveyor_workflow::blog::Commission {
            series: "origins".to_owned(),
            audience: "engineering leaders".to_owned(),
            word_target: 1800,
            requested_framings: framings,
        },
        outline:
            "1. Claim\n2. Classical\n3. Transfer\n4. Mechanism\n5. Evidence\n6. Frontier\n7. Action"
                .to_owned(),
        beat_slices,
    }
}

/// One argument core; `boundary`/`falsifier` are named inside their beats.
fn core(slot: &str, boundary: Option<&str>, falsifier: Option<&str>) -> ArgumentCore {
    let transfer = match boundary {
        Some(boundary) => {
            format!("Conveyor keeps the constraint, but {boundary} does not transfer.")
        }
        None => "Conveyor keeps the constraint and the analogy holds.".to_owned(),
    };
    let frontier = match falsifier {
        Some(falsifier) => format!("The claim would be disproved if {falsifier}."),
        None => "No observation is named that could disprove the claim.".to_owned(),
    };
    ArgumentCore {
        slot: slot.to_owned(),
        framing: "constraint-first".to_owned(),
        sections: vec![
            CoreSection {
                id: "claim".to_owned(),
                text: format!("Slot {slot}: throughput governs the system."),
            },
            CoreSection {
                id: "transfer".to_owned(),
                text: transfer,
            },
            CoreSection {
                id: "mechanism".to_owned(),
                text: "A bounded queue sets the pace of the whole system.".to_owned(),
            },
            CoreSection {
                id: "frontier".to_owned(),
                text: frontier,
            },
        ],
        boundary: boundary.map(str::to_owned),
        falsifier: falsifier.map(str::to_owned),
    }
}

/// A judgement assigning every beat; the four core beats come from `selected`.
fn judgement(selected: &str) -> Judgement {
    let scores = AxisScores {
        falsifiable_claim: 8,
        named_boundary: 7,
        evidence_coverage: 6,
        audience_fit: 5,
        retrieval_headings: 4,
    };
    let merge_plan = DRAFT_BEATS
        .iter()
        .map(|beat| BeatAssignment {
            beat: (*beat).to_owned(),
            source: if CORE_BEATS.contains(beat) {
                BeatSource::Slot {
                    slot: selected.to_owned(),
                }
            } else {
                BeatSource::Slice {
                    document_id: format!("slice-{beat}"),
                }
            },
        })
        .collect();
    Judgement {
        ranking: vec![selected.to_owned()],
        scores: [(selected.to_owned(), scores)].into_iter().collect(),
        disqualifications: Vec::new(),
        merge_plan,
        reconciliation_notes: "One core carries the argument.".to_owned(),
    }
}

/// Collect every node id a `{{nodes.<id>...}}` template names in `value`.
fn collect_node_refs(value: &serde_json::Value, out: &mut Vec<String>) {
    match value {
        serde_json::Value::String(text) => {
            let mut rest = text.as_str();
            while let Some(index) = rest.find("{{nodes.") {
                let after = &rest[index + "{{nodes.".len()..];
                match after.find(|c: char| !(c.is_alphanumeric() || c == '_')) {
                    Some(end) => {
                        out.push(after[..end].to_owned());
                        rest = &after[end..];
                    }
                    None => {
                        out.push(after.to_owned());
                        break;
                    }
                }
            }
        }
        serde_json::Value::Array(items) => {
            for item in items {
                collect_node_refs(item, out);
            }
        }
        serde_json::Value::Object(map) => {
            for item in map.values() {
                collect_node_refs(item, out);
            }
        }
        _ => {}
    }
}

/// @verify=R06.1
#[test]
fn five_framings_fan_out_and_collect() {
    let plan = match framings_plan(&input(5)) {
        FramingsPlanResult::Plan { plan } => plan,
        other => panic!("a five-framing commission must plan: {other:?}"),
    };
    assert_eq!(plan.seeds.len(), 5, "five seeds");
    assert_eq!(plan.divergence_slots, 5, "five divergence slots");
    let slots: Vec<&str> = plan.seeds.iter().map(|seed| seed.slot.as_str()).collect();
    assert_eq!(slots, ["A", "B", "C", "D", "E"]);

    // The loop binds the seeds and its body is one writer run, entered `each`, left `done`.
    let definition = divergent_authoring_definition();
    let loop_node = definition.node("cores").expect("the cores loop");
    assert_eq!(loop_node.kind, NodeKindTag::Loop);
    assert_eq!(
        loop_node.items,
        Some(serde_json::json!("{{steps.1.output.plan.seeds}}"))
    );
    assert_eq!(loop_node.max_iterations, Some(FRAMING_CAP));
    assert_eq!(
        definition.node("core").map(|node| node.kind),
        Some(NodeKindTag::Action)
    );
    assert!(definition.edges.iter().any(|edge| edge.from == "cores"
        && edge.to == "core"
        && edge.when.map(|when| when.as_str()) == Some("each")));
    assert!(definition.edges.iter().any(|edge| edge.from == "cores"
        && edge.to == "cores_compose"
        && edge.when.map(|when| when.as_str()) == Some("done")));

    // The composer carries all five collected cores into one judge prompt, in order.
    let cores: Vec<ArgumentCore> = FRAMINGS
        .iter()
        .map(|(slot, _, _)| core(slot, Some("write-once storage"), Some("a shallower queue")))
        .collect();
    let prompt = compose_cores(&cores, JUDGE_RUBRIC, JUDGE_PROMPT_BUDGET).expect("within budget");
    for slot in ["A", "B", "C", "D", "E"] {
        assert!(
            prompt.contains(&format!("## Core {slot}")),
            "core {slot} is in the prompt"
        );
    }
}

/// @verify=R06.2
#[test]
fn above_cap_is_a_typed_split() {
    let result = framings_plan(&input(6));
    assert!(result.is_needs_split(), "six framings is a split");
    assert!(!result.is_plan(), "no plan, so no writer starts");
    match &result {
        FramingsPlanResult::NeedsSplit { requested, cap } => {
            assert_eq!(*requested, 6);
            assert_eq!(*cap, FRAMING_CAP);
            assert_eq!(*cap, 5);
        }
        other => panic!("above the cap returns NEEDS-SPLIT: {other:?}"),
    }
    // The loop still caps at five; no partial batch runs.
    let definition = divergent_authoring_definition();
    assert_eq!(
        definition
            .node("cores")
            .and_then(|node| node.max_iterations),
        Some(5)
    );
}

/// @verify=R06.3
#[test]
fn judge_prompt_budget_refused() {
    let filler = "evidence ".repeat(40);
    let cores: Vec<ArgumentCore> = FRAMINGS
        .iter()
        .map(|(slot, _, _)| core(slot, Some(filler.as_str()), Some(filler.as_str())))
        .collect();
    let refusal = compose_cores(&cores, JUDGE_RUBRIC, 100).expect_err("over budget");
    assert_eq!(refusal.code, PROMPT_OVER_BUDGET);
    assert!(refusal.measured > refusal.limit, "refused, not truncated");
    // The same cores fit the real budget: the refusal is about size, not the cores.
    assert!(compose_cores(&cores, JUDGE_RUBRIC, JUDGE_PROMPT_BUDGET).is_ok());
}

/// @verify=R06.4
#[test]
fn merge_guard_sees_n_cores() {
    // Slot B has no boundary: it is disqualified, the slot named, and no core qualifies.
    let cores = [
        core(
            "A",
            Some("write-once storage"),
            Some("a faster non-bottleneck"),
        ),
        core("B", None, Some("a cheaper licence")),
    ];
    let result = check_merge_plan(&judgement("B"), &cores);
    assert!(!result.ok);
    assert_eq!(result.verdict, MergeVerdict::NoQualifyingCore);
    assert_eq!(result.reasons, vec!["boundary_missing".to_owned()]);
    assert!(
        result
            .disqualifications
            .iter()
            .any(|entry| entry.slot == "B" && entry.reason == "boundary_missing")
    );

    // The vocabulary comes from the collected cores: a plan naming slot E it never received is
    // `slot_unknown`, so an A/B/C-only guard could not pass an unranked slot.
    let unknown = check_merge_plan(&judgement("E"), &cores);
    assert!(!unknown.ok);
    assert!(unknown.reasons.contains(&"slot_unknown".to_owned()));
    assert!(
        unknown
            .disqualifications
            .iter()
            .any(|entry| entry.slot == "E" && entry.reason == "slot_unknown")
    );
}

/// @verify=R06.5
#[test]
fn one_framing_is_explicit() {
    let plan = match framings_plan(&input(1)) {
        FramingsPlanResult::Plan { plan } => plan,
        other => panic!("a one-framing commission must plan: {other:?}"),
    };
    assert_eq!(plan.seeds.len(), 1, "one seed");
    assert_eq!(
        plan.divergence_slots, 1,
        "the plan records one divergence slot"
    );
    assert_eq!(plan.seeds[0].slot, "A");

    // The same loop and guards run: a one-item loop takes Done after one iteration, and a single
    // bounded core composes and qualifies.
    let definition = divergent_authoring_definition();
    assert_eq!(
        definition
            .node("cores")
            .and_then(|node| node.max_iterations),
        Some(5)
    );
    let cores = [core(
        "A",
        Some("write-once storage"),
        Some("a shallower queue"),
    )];
    assert!(compose_cores(&cores, JUDGE_RUBRIC, JUDGE_PROMPT_BUDGET).is_ok());
    assert!(check_merge_plan(&judgement("A"), &cores).ok);
}

/// @verify=R06.6
#[test]
fn completed_node_is_addressable_by_id() {
    let definition = divergent_authoring_definition();
    let declared: BTreeSet<&str> = definition
        .nodes
        .iter()
        .map(|node| node.id.as_str())
        .collect();

    // Every `nodes.<id>` reference names a declared, dot-free node id (a dotted id would break the
    // path parser).
    let mut referenced: Vec<String> = Vec::new();
    for node in &definition.nodes {
        if let Some(template) = &node.input_template {
            collect_node_refs(template, &mut referenced);
        }
        if let Some(predicate) = &node.predicate {
            let value = serde_json::to_value(predicate).expect("a predicate serialises");
            collect_node_refs(&value, &mut referenced);
        }
    }
    assert!(
        !referenced.is_empty(),
        "the post-loop chain names nodes by id"
    );
    for id in &referenced {
        assert!(
            !id.contains('.'),
            "nodes.<id> reference {id:?} must be dot-free"
        );
        assert!(
            declared.contains(id.as_str()),
            "nodes.<id> reference {id:?} names a declared node"
        );
    }

    // The chain after the loop names the composer, the judge, the merge guard and the synthesiser.
    let judge = definition.node("judge").expect("the judge node");
    assert_eq!(
        judge.input_template.as_ref().expect("judge input")["messages"][1]["content"],
        serde_json::json!("{{nodes.cores_compose.output.prompt}}")
    );
    let merge_guard = definition.node("merge_guard").expect("the merge guard");
    assert!(
        merge_guard
            .input_template
            .as_ref()
            .expect("merge guard input")
            .to_string()
            .contains("{{nodes.judge.output.output}}")
    );
    assert!(referenced.contains(&"synthesise".to_owned()));
}

/// R06.6 — the whole post-loop chain resolves through the builtin resolver.
///
/// The graph-shape tests above prove the references exist; this one hands the real templates a
/// context with the collected cores and the completed nodes, so a reference that cannot resolve
/// (an array embedded in text, a dotted id, a forward node) fails here rather than in a live run.
#[test]
fn post_loop_templates_resolve_with_the_builtin_resolver() {
    use conveyor_domain::template::{StepOutcome, TemplateCtx, resolve};
    use serde_json::json;

    let definition = divergent_authoring_definition();
    let slices = json!({
        "claim": "s1", "transfer": "s2", "mechanism": "s3", "frontier": "s4",
        "classical": "s5", "evidence": "s6", "action": "s7"
    });
    let ctx = TemplateCtx {
        run: json!({
            "id": "run-1",
            "inputs": {"claim": "the claim", "commission": {}, "contract": {}, "outline": {}}
        }),
        steps: vec![StepOutcome {
            output: json!({"kind": "plan", "plan": {"beat_slices": slices, "seeds": []}}),
        }],
        card: json!({}),
        board: json!({}),
        process: json!({}),
        loops: json!({"cores": {"item": {}, "outputs": [{"output": "core text"}]}}),
        nodes: json!({
            "cores_compose": {"output": {"prompt": "## Core A\ncore text"}},
            "judge": {"output": {"output": "J"}},
            "merge_guard": {"output": {"ok": true}},
            "synthesise": {"output": {"output": "draft"}}
        }),
        position: 2,
    };

    for id in [
        "cores_compose",
        "judge",
        "merge_guard",
        "synthesise",
        "shape_guard",
        "render",
    ] {
        let node = definition.node(id).expect(id);
        let Some(template) = &node.input_template else {
            continue;
        };
        let out = resolve(template, &ctx).unwrap_or_else(|error| panic!("{id}: {error:?}"));
        if id == "judge" {
            assert_eq!(
                out["messages"][1]["content"],
                json!("## Core A\ncore text"),
                "the judge sees the composed prompt"
            );
        }
        if id == "synthesise" {
            let content = out["messages"][1]["content"]
                .as_str()
                .expect("a string prompt");
            assert!(
                content.contains("## Core A"),
                "the synthesiser sees the composed cores: {content}"
            );
        }
    }

    let merge_ok = definition.node("merge.ok").expect("merge.ok");
    let predicate = serde_json::to_value(merge_ok.predicate.as_ref().expect("predicate"))
        .expect("a predicate serialises");
    let left = predicate
        .get("left")
        .and_then(|value| value.as_str())
        .expect("the predicate's left template");
    assert_eq!(
        resolve(&json!(left), &ctx).expect("the guard reads the merge guard by id"),
        json!(true)
    );
}
