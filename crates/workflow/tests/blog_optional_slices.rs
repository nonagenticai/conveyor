//! `@verify=BOS.1`..`BOS.3` — the divergent authoring synthesiser prompt resolves when research
//! omits optional `classical`/`evidence`/`action` beat slices (the live B-023 failure of
//! 2026-12-20: `synthesise` planning failed with `$/messages/1/content: the path does not exist`
//! because the template addressed `steps.1.output.plan.beat_slices.evidence`/`.action`), while
//! the seven-section article shape contract still holds.

use std::collections::BTreeMap;
use std::path::PathBuf;

use conveyor_domain::template::{StepOutcome, TemplateCtx, resolve};
use conveyor_workflow::blog::{
    ArticleDraft, Commission, DRAFT_BEATS, DraftSection, FramingsPlan, FramingsPlanIn,
    FramingsPlanResult, QaPair, WORKFLOW_KEY, check_shape, divergent_authoring_definition,
    framings_plan,
};
use conveyor_workflow::definition::Definition;
use serde_json::{Value, json};

const CLAIM: &str = "The goal is throughput, not local efficiency.";

fn plan_for(beats: &[&str]) -> FramingsPlan {
    let mut beat_slices = BTreeMap::new();
    for beat in beats {
        beat_slices.insert((*beat).to_owned(), format!("slice-{beat}"));
    }
    let input = FramingsPlanIn {
        commission: Commission {
            series: "origins".to_owned(),
            audience: "engineering leaders".to_owned(),
            word_target: 1800,
            requested_framings: 3,
        },
        outline: "An approved outline.".to_owned(),
        beat_slices,
    };
    match framings_plan(&input) {
        FramingsPlanResult::Plan { plan } => plan,
        other => panic!("a valid beat map must produce a plan: {other:?}"),
    }
}

/// The plan as `blog.framings_plan` returns it: all `DRAFT_BEATS` keys in `slice_texts`, with the
/// stored slice TOML populated only for beats whose slice documents exist.
fn plan_output(plan: FramingsPlan, texts: &BTreeMap<String, String>) -> Value {
    let mut value =
        serde_json::to_value(FramingsPlanResult::Plan { plan }).expect("plan serialises");
    let slice_texts = value["plan"]["slice_texts"]
        .as_object_mut()
        .expect("the plan carries slice_texts");
    for (beat, text) in texts {
        slice_texts.insert(beat.clone(), json!(text));
    }
    value
}

fn synthesiser_ctx(plan_output: Value) -> TemplateCtx {
    TemplateCtx {
        run: json!({"id": "run-1", "inputs": {"claim": CLAIM, "contract": {"sources": "msp-5"}, "commission": {"series": "origins", "audience": "engineering leaders", "word_target": 1800, "requested_framings": 3}}}),
        steps: vec![StepOutcome {
            output: plan_output,
        }],
        card: json!({}),
        board: json!({}),
        process: json!({"key": WORKFLOW_KEY, "version": 1}),
        loops: json!({}),
        nodes: json!({
            "judge": {"output": {"output": "JUDGE_JSON"}},
            "cores_compose": {"output": {"prompt": "CORES_PROMPT"}}
        }),
        position: 2,
    }
}

fn raw_synthesiser_template(definition: &Definition) -> &str {
    definition
        .node("synthesise")
        .expect("synthesise node")
        .input_template
        .as_ref()
        .expect("synthesise input template")["messages"][1]["content"]
        .as_str()
        .expect("synthesiser user content")
}

fn synthesise_messages(definition: &Definition, ctx: &TemplateCtx) -> (String, String) {
    let template = definition
        .node("synthesise")
        .expect("synthesise node")
        .input_template
        .as_ref()
        .expect("synthesise input template");
    let resolved = resolve(template, ctx).expect("the synthesiser template resolves");
    (
        resolved["messages"][0]["content"]
            .as_str()
            .expect("system content")
            .to_owned(),
        resolved["messages"][1]["content"]
            .as_str()
            .expect("user content")
            .to_owned(),
    )
}

fn sparse_plan_and_ctx() -> (FramingsPlan, TemplateCtx) {
    let plan = plan_for(&["claim", "classical", "transfer", "mechanism", "frontier"]);
    let mut texts = BTreeMap::new();
    for beat in ["claim", "classical", "transfer", "mechanism", "frontier"] {
        texts.insert(
            beat.to_owned(),
            format!("{}_SLICE_TOML", beat.to_uppercase()),
        );
    }
    let ctx = synthesiser_ctx(plan_output(plan.clone(), &texts));
    (plan, ctx)
}

fn seeded_divergent() -> Definition {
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
    envelope
        .workflows
        .into_iter()
        .find(|spec| spec.key == WORKFLOW_KEY)
        .expect("blog.divergent_authoring is seeded")
        .definition
}

fn complete_draft() -> ArticleDraft {
    ArticleDraft {
        sections: DRAFT_BEATS
            .iter()
            .map(|beat| DraftSection {
                id: (*beat).to_owned(),
                text: if *beat == "claim" {
                    CLAIM.to_owned()
                } else if *beat == "evidence" || *beat == "action" {
                    format!(
                        "No dossier slice was supplied for the optional {beat} beat; derive it \
                         from the merge plan and winning core."
                    )
                } else {
                    format!("The {beat} beat.")
                },
            })
            .collect(),
        questions: (1..=3)
            .map(|index| QaPair {
                question: format!("Question {index}?"),
                answer: "short answer".to_owned(),
            })
            .collect(),
    }
}

/// @verify=BOS.1
#[test]
fn missing_optional_slices_resolve_synthesiser_template() {
    let (plan, ctx) = sparse_plan_and_ctx();
    let beats: Vec<&str> = plan.beat_slices.keys().map(String::as_str).collect();
    assert_eq!(
        beats,
        vec!["claim", "classical", "frontier", "mechanism", "transfer"],
        "the live outline shape: core beats plus classical, omitting evidence and action"
    );
    assert!(!plan.beat_slices.contains_key("evidence"));
    assert!(!plan.beat_slices.contains_key("action"));
    for beat in DRAFT_BEATS {
        assert!(
            plan.slice_texts.contains_key(beat),
            "slice_texts carries the {beat} key even when the optional slice is absent"
        );
    }
    assert_eq!(
        plan.slice_texts.get("evidence").map(String::as_str),
        Some("")
    );
    assert_eq!(plan.slice_texts.get("action").map(String::as_str), Some(""));

    let definition = divergent_authoring_definition();
    let raw = raw_synthesiser_template(&definition);
    for forbidden in [
        "beat_slices.classical",
        "beat_slices.evidence",
        "beat_slices.action",
    ] {
        assert!(
            !raw.contains(forbidden),
            "the synthesise prompt must not address optional {forbidden}: {raw}"
        );
    }

    let (system, user) = synthesise_messages(&definition, &ctx);
    assert!(
        user.contains("CLASSICAL_SLICE_TOML"),
        "the present optional classical slice renders: {user}"
    );
    assert!(
        !user.contains("EVIDENCE_SLICE_TOML") && !user.contains("ACTION_SLICE_TOML"),
        "absent optional slices carry no invented text: {user}"
    );
    assert!(
        user.contains(
            "If an optional slice (classical, evidence or action) is empty, still write that \
             beat in the fixed seven-beat order from the merge plan and the winning core, and \
             do not invent a claim marker or citation for it."
        ),
        "the user prompt requires the absent optional beat without invented evidence: {user}"
    );
    assert!(
        user.contains("all seven beats in order"),
        "the user prompt still requires all seven sections: {user}"
    );
    for unresolved in ["{{run.", "{{steps.", "{{nodes.", "{{loops.", "{{judge."] {
        assert!(
            !user.contains(unresolved),
            "every template reference resolved (found {unresolved}): {user}"
        );
    }
    assert!(
        system.contains(
            "If an optional beat slice (classical, evidence or action) is empty, still write \
             that section from the merge plan and the winning core; never invent a claim \
             marker or citation for it."
        ),
        "the system prompt states the empty-slice fallback: {system}"
    );

    let (seeded_system, seeded_user) = synthesise_messages(&seeded_divergent(), &ctx);
    assert_eq!(seeded_user, user, "the seeded user prompt matches Rust");
    assert_eq!(
        seeded_system, system,
        "the seeded system prompt matches Rust"
    );
}

/// @verify=BOS.2
#[test]
fn present_optional_slices_render_in_synthesiser_template() {
    let plan = plan_for(&DRAFT_BEATS);
    for beat in DRAFT_BEATS {
        assert!(
            plan.beat_slices.contains_key(beat),
            "all seven beats have slice ids"
        );
    }
    let mut texts = BTreeMap::new();
    for beat in DRAFT_BEATS {
        texts.insert(
            beat.to_owned(),
            format!("{}_SLICE_TOML", beat.to_uppercase()),
        );
    }
    let ctx = synthesiser_ctx(plan_output(plan, &texts));
    let definition = divergent_authoring_definition();
    let (system, user) = synthesise_messages(&definition, &ctx);
    for beat in ["classical", "evidence", "action"] {
        assert!(
            user.contains(&format!("{}_SLICE_TOML", beat.to_uppercase())),
            "the present optional {beat} slice TOML renders: {user}"
        );
    }

    let seeded = seeded_divergent();
    assert_eq!(
        seeded
            .node("synthesise")
            .expect("seeded synthesise node")
            .input_template,
        definition
            .node("synthesise")
            .expect("Rust synthesise node")
            .input_template,
        "the seeded synthesise template equals the Rust builder"
    );
    let (seeded_system, seeded_user) = synthesise_messages(&seeded, &ctx);
    assert_eq!(
        seeded_user, user,
        "the seeded user prompt renders the slices"
    );
    assert_eq!(
        seeded_system, system,
        "the seeded system prompt matches Rust"
    );
}

/// @verify=BOS.3
#[test]
fn missing_optional_slices_keep_seven_section_shape() {
    let (_plan, ctx) = sparse_plan_and_ctx();
    let definition = divergent_authoring_definition();
    let (system, user) = synthesise_messages(&definition, &ctx);
    for beat in DRAFT_BEATS {
        assert!(
            system.contains(beat),
            "the synthesiser system prompt still names the {beat} section: {system}"
        );
    }
    assert!(
        system.contains("in that order"),
        "the synthesiser system prompt fixes the section order: {system}"
    );
    assert!(
        user.contains("all seven beats in order"),
        "the sparse-plan user prompt requires all seven beats: {user}"
    );
    assert!(
        user.contains("still write that beat in the fixed seven-beat order"),
        "an empty optional slice still requires its beat: {user}"
    );

    let complete = complete_draft();
    let report = check_shape(&complete, CLAIM);
    assert!(
        report.ok,
        "a draft deriving the absent evidence and action beats in order passes: {report:?}"
    );
    assert_eq!(report.section_ids, DRAFT_BEATS);

    for absent in ["evidence", "action"] {
        let mut incomplete = complete.clone();
        incomplete.sections.retain(|section| section.id != absent);
        let refused = check_shape(&incomplete, CLAIM);
        assert!(
            !refused.ok && !refused.sections_ok,
            "a draft omitting the absent optional {absent} beat is refused: {refused:?}"
        );
    }
}
