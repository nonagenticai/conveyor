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

/// `@verify=B023CMP.5` — the Rust and seeded researcher prompts name `claims` for captured
/// external-source claims, `conveyor_claims` for repository/conveyor design claims, and require
/// every artefact claim to be the exact text of a listed claim; the seeded definition matches
/// the Rust builder.
#[test]
fn researcher_prompts_name_claims_and_conveyor_claims() {
    let system_markers = [
        "Put external captured-source claims in `claims`",
        "put repository/conveyor design claims in `conveyor_claims`",
        "Every claim MUST be listed in exactly one of `claims` or `conveyor_claims`",
        "Every artefact \"claim\" MUST be the exact text of a claim listed in `claims` or `conveyor_claims`",
        "\"conveyor_claims\": [{\"text\": string, \"locator\": string}]",
        "Claims about conveyor implementation or design MUST stay out of the external source's claims",
        "keep each external source claim within the captured published source",
        "Open questions MUST be content questions about the subject",
    ];
    let user_markers = [
        "`claims` (ONLY claims drawn from the captured external published source",
        "`conveyor_claims` (claims about conveyor implementation or design from a repository document",
        "with the claim equal to the EXACT text of a claim listed in `claims` or `conveyor_claims`",
        "keep every external claim within the captured source",
        "Open questions must be content questions only",
    ];
    for marker in system_markers {
        assert!(
            RESEARCHER_SYSTEM.contains(marker),
            "RESEARCHER_SYSTEM misses {marker:?}"
        );
    }
    for marker in user_markers {
        assert!(
            RESEARCHER_USER.contains(marker),
            "RESEARCHER_USER misses {marker:?}"
        );
    }

    let rust = definition();
    let seeded = seeded_definition();
    for (label, definition) in [("builder", &rust), ("seed", &seeded)] {
        let system = prompt(definition, "researcher", 0);
        let user = prompt(definition, "researcher", 1);
        for marker in system_markers {
            assert!(
                system.contains(marker),
                "{label} researcher system prompt misses {marker:?}"
            );
        }
        for marker in user_markers {
            assert!(
                user.contains(marker),
                "{label} researcher user prompt misses {marker:?}"
            );
        }
        assert_eq!(
            system, RESEARCHER_SYSTEM,
            "{label} system matches Rust constant"
        );
        assert_eq!(user, RESEARCHER_USER, "{label} user matches Rust constant");
    }
}

/// `@verify=B023COV.3` — the researcher and outline prompts require every brief artefact to be
/// covered with a claim and matching repo_path artefact (canonical ref without a section suffix,
/// no invented locator) and require requirement-not-built framing for requirement/specification
/// documents; the compose/merge node inputs carry the brief artefacts and the seed mirrors Rust.
#[test]
fn researcher_and_outline_prompts_require_every_brief_artefact_covered() {
    for marker in [
        "Enumerate all brief artefacts and cover every brief artefact",
        "without the section suffix",
        "without any invented section or chapter locator",
        "never omit a brief artefact",
        "requirement-not-built",
    ] {
        assert!(
            RESEARCHER_SYSTEM.contains(marker),
            "RESEARCHER_SYSTEM misses {marker:?}"
        );
    }
    for marker in [
        "Enumerate all candidate artefacts",
        "cover every brief artefact",
        "without the section suffix",
        "requirement-not-built",
    ] {
        assert!(
            RESEARCHER_USER.contains(marker),
            "RESEARCHER_USER misses {marker:?}"
        );
    }
    for marker in [
        "requirement-not-built",
        "cover every brief repo_path artefact and its claim",
    ] {
        assert!(
            OUTLINE_SYSTEM.contains(marker),
            "OUTLINE_SYSTEM misses {marker:?}"
        );
    }

    let rust = definition();
    let seeded = seeded_definition();
    for (label, definition) in [("builder", &rust), ("seed", &seeded)] {
        assert_eq!(
            prompt(definition, "researcher", 0).as_str(),
            RESEARCHER_SYSTEM,
            "{label} researcher system prompt matches Rust"
        );
        assert_eq!(
            prompt(definition, "researcher", 1).as_str(),
            RESEARCHER_USER,
            "{label} researcher user prompt matches Rust"
        );
        assert_eq!(
            prompt(definition, "outline", 0).as_str(),
            OUTLINE_SYSTEM,
            "{label} outline system prompt matches Rust"
        );
        for node in ["research_compose", "merge"] {
            let artefacts = definition
                .node(node)
                .and_then(|node| node.input_template.as_ref())
                .and_then(|template| template.get("artefacts"))
                .and_then(|value| value.as_str());
            assert_eq!(
                artefacts,
                Some("{{run.inputs.artefacts}}"),
                "{label} {node} node carries the brief artefacts"
            );
        }
    }
}
