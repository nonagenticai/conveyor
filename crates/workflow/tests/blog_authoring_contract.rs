//! `@verify=BR.7` — the authoring prompts render the per-beat slice evidence and carry the
//! secondary-source citation and `{{claim:<stable-id>}}` marker contracts in both the Rust
//! builder and the seeded catalogue.

use std::path::PathBuf;

use conveyor_workflow::blog::{
    SYNTHESISER_SYSTEM, WRITER_SYSTEM, WRITER_USER, divergent_authoring_definition,
};
use conveyor_workflow::definition::Definition;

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
    let core = definition
        .node("core")
        .and_then(|node| node.input_template.as_ref())
        .expect("core input template");
    let core_user = core["messages"][1]["content"]
        .as_str()
        .expect("core user prompt");
    assert!(
        core_user.contains("{{steps.1.output.plan.slice_texts.claim}}"),
        "the builder writer renders the claim slice: {core_user}"
    );
    let synthesise = definition
        .node("synthesise")
        .and_then(|node| node.input_template.as_ref())
        .expect("synthesise input template");
    let synth_user = synthesise["messages"][1]["content"]
        .as_str()
        .expect("synthesise user prompt");
    assert!(
        synth_user.contains("{{steps.1.output.plan.slice_texts.classical}}"),
        "the builder synthesiser renders the classical slice: {synth_user}"
    );
    assert_contract(
        synthesise["messages"][0]["content"]
            .as_str()
            .expect("synthesise system"),
        "builder synthesiser system",
    );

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
    for (id, marker) in [
        ("core", "{{steps.1.output.plan.slice_texts.claim}}"),
        (
            "synthesise",
            "{{steps.1.output.plan.slice_texts.classical}}",
        ),
    ] {
        let node = seeded
            .node(id)
            .unwrap_or_else(|| panic!("seeded node {id}"));
        let template = node.input_template.as_ref().expect("input template");
        let system = template["messages"][0]["content"]
            .as_str()
            .expect("system content");
        let user = template["messages"][1]["content"]
            .as_str()
            .expect("user content");
        assert_contract(system, &format!("seeded {id} system"));
        assert!(
            user.contains(marker),
            "seeded {id} user prompt renders the slice text: {user}"
        );
    }
}
