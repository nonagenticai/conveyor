//! `@verify=BR.7` — the authoring prompts render the per-beat slice evidence and carry the
//! secondary-source citation and `{{claim:<stable-id>}}` marker contracts in both the Rust
//! builder and the seeded catalogue, and the templates resolve to literal markers and slice text.

use std::path::PathBuf;

use conveyor_domain::template::{StepOutcome, TemplateCtx, resolve};
use conveyor_workflow::blog::{
    SYNTHESISER_SYSTEM, WRITER_SYSTEM, WRITER_USER, divergent_authoring_definition,
};
use conveyor_workflow::definition::Definition;
use serde_json::json;

fn assert_contract(text: &str, label: &str) {
    for marker in [
        "{{claim:<stable-id>}}",
        "§ <heading>",
        "<capture URL>",
        "never write ch. N",
        "never cite a source the slice does not claim",
    ] {
        assert!(
            text.contains(marker),
            "{label} is missing {marker:?}: {text}"
        );
    }
}

fn template_ctx() -> TemplateCtx {
    TemplateCtx {
        run: json!({
            "inputs": {
                "commission": {
                    "series": "origins",
                    "audience": "engineering leaders",
                    "word_target": 1800,
                    "requested_framings": 3
                },
                "outline": "An approved outline.",
                "beat_slices": {
                    "claim": "slice-claim",
                    "classical": "slice-classical",
                    "transfer": "slice-transfer",
                    "mechanism": "slice-mechanism",
                    "evidence": "slice-evidence",
                    "frontier": "slice-frontier",
                    "action": "slice-action"
                },
                "claim": "A falsifiable claim.",
                "contract": {}
            }
        }),
        steps: vec![StepOutcome {
            output: json!({
                "kind": "plan",
                "plan": {
                        "seeds": [{
                            "slot": "A",
                            "framing_id": "constraint-first",
                            "argument_from": "Argue from the constraint."
                        }],
                        "divergence_slots": 1,
                        "beat_slices": {
                            "claim": "slice-claim",
                            "classical": "slice-classical",
                            "transfer": "slice-transfer",
                            "mechanism": "slice-mechanism",
                            "evidence": "slice-evidence",
                            "frontier": "slice-frontier",
                            "action": "slice-action"
                        },
                        "slice_texts": {
                            "claim": "CLAIM_SLICE_TEXT",
                            "classical": "CLASSICAL_SLICE_TEXT",
                            "transfer": "TRANSFER_SLICE_TEXT",
                            "mechanism": "MECHANISM_SLICE_TEXT",
                            "evidence": "EVIDENCE_SLICE_TEXT",
                            "frontier": "FRONTIER_SLICE_TEXT",
                            "action": "ACTION_SLICE_TEXT"
                        }
                    }
            }),
        }],
        card: json!({}),
        board: json!({}),
        process: json!({"key": "blog.divergent_authoring", "version": 1}),
        loops: json!({
            "cores": {
                "item": {
                    "slot": "A",
                    "framing_id": "constraint-first",
                    "argument_from": "Argue from the constraint."
                }
            }
        }),
        nodes: json!({
            "judge": {"output": {"output": "JUDGE_JSON"}},
            "cores_compose": {"output": {"prompt": "CORES_PROMPT"}}
        }),
        position: 2,
    }
}

fn resolved_messages(
    definition: &Definition,
    node_id: &str,
    ctx: &TemplateCtx,
) -> (String, String) {
    let node = definition
        .node(node_id)
        .unwrap_or_else(|| panic!("node {node_id}"));
    let template = node.input_template.as_ref().expect("input template");
    let resolved = resolve(template, ctx).expect("the authoring template resolves");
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

fn assert_resolved_contract(definition: &Definition, label: &str) {
    let ctx = template_ctx();
    let (core_system, core_user) = resolved_messages(definition, "core", &ctx);
    assert_contract(&core_system, &format!("{label} resolved core system"));
    assert!(
        !core_system.contains("\\{{claim:"),
        "{label} core system keeps the template escape: {core_system}"
    );
    assert!(
        core_user.contains("CLAIM_SLICE_TEXT") && core_user.contains("FRONTIER_SLICE_TEXT"),
        "{label} core user renders the slice text: {core_user}"
    );
    let (synth_system, synth_user) = resolved_messages(definition, "synthesise", &ctx);
    assert_contract(
        &synth_system,
        &format!("{label} resolved synthesiser system"),
    );
    assert!(
        synth_user.contains("CLASSICAL_SLICE_TEXT")
            && synth_user.contains("EVIDENCE_SLICE_TEXT")
            && synth_user.contains("ACTION_SLICE_TEXT"),
        "{label} synthesiser user renders the slice text: {synth_user}"
    );
}

/// `@verify=BR.7`
#[test]
fn authoring_prompts_carry_slice_text_and_citation_contract() {
    assert_contract(WRITER_SYSTEM, "WRITER_SYSTEM");
    assert_contract(SYNTHESISER_SYSTEM, "SYNTHESISER_SYSTEM");
    assert!(
        WRITER_USER.contains("steps.1.output.plan.slice_texts.claim")
            && WRITER_USER.contains("steps.1.output.plan.slice_texts.frontier"),
        "the writer user prompt renders the core slice texts: {WRITER_USER}"
    );

    let definition = divergent_authoring_definition();
    assert_resolved_contract(&definition, "builder");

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
        .find(|spec| spec.key == "blog.divergent_authoring")
        .expect("blog.divergent_authoring is seeded")
        .definition
        .clone();
    assert_resolved_contract(&seeded, "seed");
}

/// `@verify=B023CIT.3` — the writer and synthesiser prompts require every `[[source]]` id in the
/// slices to be cited as a proper marker, with the live `§2 The stream` locator example, in both
/// the Rust builder and the seeded catalogue after template resolution.
#[test]
fn authoring_prompts_require_every_listed_source_cited() {
    for marker in [
        "Every `[[source]]` id named in the slices MUST appear at least once",
        "a \\{{claim:...}} marker is NOT a citation",
        "write \\{{cite:imai-gemba-kaizen, §2 The stream}}",
        "Copy the locator from the slice without a file path",
    ] {
        assert!(
            WRITER_SYSTEM.contains(marker),
            "WRITER_SYSTEM is missing {marker:?}: {WRITER_SYSTEM}"
        );
        assert!(
            SYNTHESISER_SYSTEM.contains(marker),
            "SYNTHESISER_SYSTEM is missing {marker:?}: {SYNTHESISER_SYSTEM}"
        );
    }

    let definition = divergent_authoring_definition();
    let assert_resolved = |definition: &Definition, label: &str| {
        let ctx = template_ctx();
        for node in ["core", "synthesise"] {
            let (system, _) = resolved_messages(definition, node, &ctx);
            for marker in [
                "Every `[[source]]` id named in the slices MUST appear at least once",
                "a {{claim:...}} marker is NOT a citation",
                "write {{cite:imai-gemba-kaizen, §2 The stream}}",
            ] {
                assert!(
                    system.contains(marker),
                    "{label} {node} resolved system is missing {marker:?}: {system}"
                );
            }
            assert!(
                !system.contains("\\{{claim:"),
                "{label} {node} system keeps the template escape: {system}"
            );
        }
    };
    assert_resolved(&definition, "builder");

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
        .find(|spec| spec.key == "blog.divergent_authoring")
        .expect("blog.divergent_authoring is seeded")
        .definition
        .clone();
    assert_resolved(&seeded, "seed");
}
