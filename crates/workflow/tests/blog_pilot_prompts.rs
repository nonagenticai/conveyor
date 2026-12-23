//! B-023 pilot prompt contracts: content-only open questions, capture-bounded source claims and
//! evidence/RQ rules in the Rust builders and the seeded catalogue.

use std::path::PathBuf;

use conveyor_workflow::blog_research::{
    OUTLINE_SYSTEM, RESEARCHER_SYSTEM, RESEARCHER_USER, WORKFLOW_KEY, definition,
};
use conveyor_workflow::definition::Definition;

fn seeded_definition() -> Definition {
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
        .expect("blog.research is seeded")
        .definition
}

fn prompt(definition: &Definition, node: &str, message: usize) -> String {
    definition
        .node(node)
        .and_then(|node| node.input_template.as_ref())
        .and_then(|template| template["messages"][message]["content"].as_str())
        .unwrap_or_else(|| panic!("{node} message {message}"))
        .to_owned()
}

/// `@verify=B023PILOT.8` — the Rust and seeded blog.research prompts forbid process-leak open
/// questions, bind external claims to the captured source and require design-only evidence to be
/// hypothesis/context.
#[test]
fn researcher_and_outline_prompts_carry_pilot_grounding_rules() {
    let researcher_markers = [
        "Open questions MUST be content questions about the subject",
        "never record process commentary",
        "no truncation, document-read notes, word counts, file paths or internal spec identifiers such as SPEC_V2.md",
        "Claims about conveyor implementation or design MUST stay out of the external source's claims",
        "keep each external source claim within the captured published source",
        "A short external definition capture supports only the definition",
        "Design-only or short-definition evidence is hypothesis with RQ context",
    ];
    for marker in researcher_markers {
        assert!(
            RESEARCHER_SYSTEM.contains(marker),
            "RESEARCHER_SYSTEM misses {marker:?}"
        );
    }
    for marker in [
        "Open questions must be content questions only",
        "SPEC_V2.md",
        "keep every external claim within the captured source",
    ] {
        assert!(
            RESEARCHER_USER.contains(marker),
            "RESEARCHER_USER misses {marker:?}"
        );
    }
    let outline_markers = [
        "design-status repo_path artefacts",
        "short external definition capture",
        "you MUST set manifest evidence to hypothesis",
        "never choose demonstrated or measured",
        "design-only evidence must not support or refute an RQ",
    ];
    for marker in outline_markers {
        assert!(
            OUTLINE_SYSTEM.contains(marker),
            "OUTLINE_SYSTEM misses {marker:?}"
        );
    }

    let rust = definition();
    let seeded = seeded_definition();
    for (label, definition) in [("builder", &rust), ("seed", &seeded)] {
        let system = prompt(definition, "researcher", 0);
        for marker in researcher_markers {
            assert!(
                system.contains(marker),
                "{label} researcher system prompt misses {marker:?}"
            );
        }
        let user = prompt(definition, "researcher", 1);
        for marker in [
            "Open questions must be content questions only",
            "keep every external claim within the captured source",
        ] {
            assert!(
                user.contains(marker),
                "{label} researcher user prompt misses {marker:?}"
            );
        }
        let outline = prompt(definition, "outline", 0);
        for marker in outline_markers {
            assert!(
                outline.contains(marker),
                "{label} outline system prompt misses {marker:?}"
            );
        }
    }
}
