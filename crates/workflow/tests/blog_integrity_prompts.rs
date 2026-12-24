//! B-023 publication-integrity prompt contracts: status/date fidelity, process-leak prohibition,
//! evidence/RQ coherence, the seeded catalogue mirrors, and the editor row/beat mapping.

use std::path::PathBuf;

use conveyor_blog::{ArticleSections, Row, beat_for_text};
use conveyor_workflow::blog::{
    JUDGE_SYSTEM, SYNTHESISER_SYSTEM, WORKFLOW_KEY as AUTHORING_KEY, WRITER_SYSTEM,
    divergent_authoring_definition,
};
use conveyor_workflow::blog_research::{
    OUTLINE_SYSTEM, RESEARCHER_SYSTEM, RESEARCHER_USER, WORKFLOW_KEY as RESEARCH_KEY,
    definition as research_definition,
};
use conveyor_workflow::blog_review::{
    EDITOR_SYSTEM, FIXER_SYSTEM, FIXER_USER, VERIFIER_SYSTEM, VERIFIER_USER,
    WORKFLOW_KEY as REVIEW_KEY, review_definition,
};
use conveyor_workflow::definition::Definition;

fn seeded_definition(key: &str) -> Definition {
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
        .find(|spec| spec.key == key)
        .unwrap_or_else(|| panic!("{key} is seeded"))
        .definition
}

fn assert_seed_matches_rust(key: &str, rust: &Definition) {
    let seeded = seeded_definition(key);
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
    assert_eq!(shape(&seeded), shape(rust), "{key} node drift");
    assert_eq!(seeded.edges, rust.edges, "{key} edges drift");
}

/// `@verify=B023INT.3` — authoring, verifier, editor and fixer prompts require status/date
/// fidelity and the seeded definitions mirror the Rust builders.
#[test]
fn prompts_require_status_date_fidelity_and_seed_matches() {
    for (label, prompt) in [
        ("WRITER_SYSTEM", WRITER_SYSTEM),
        ("SYNTHESISER_SYSTEM", SYNTHESISER_SYSTEM),
        ("EDITOR_SYSTEM", EDITOR_SYSTEM),
        ("VERIFIER_SYSTEM", VERIFIER_SYSTEM),
        ("FIXER_SYSTEM", FIXER_SYSTEM),
        ("VERIFIER_USER", VERIFIER_USER),
    ] {
        assert!(
            prompt.contains("capture_status"),
            "{label} lacks capture_status"
        );
        assert!(
            prompt.contains("capture_date"),
            "{label} lacks capture_date"
        );
        assert!(
            prompt.contains("works as designed") || prompt.contains("built or working"),
            "{label} does not forbid presenting design material as built: {prompt}"
        );
    }
    for (label, prompt) in [
        ("WRITER_SYSTEM", WRITER_SYSTEM),
        ("SYNTHESISER_SYSTEM", SYNTHESISER_SYSTEM),
        ("JUDGE_SYSTEM", JUDGE_SYSTEM),
    ] {
        assert!(
            prompt.contains("design") && prompt.contains("built"),
            "{label} lacks the design/unbuilt rule: {prompt}"
        );
    }
    assert!(JUDGE_SYSTEM.contains("process commentary"));
    assert!(EDITOR_SYSTEM.contains("observation date"));
    assert!(EDITOR_SYSTEM.contains("capture metadata"));
    assert!(VERIFIER_SYSTEM.contains("observation date"));
    assert!(
        VERIFIER_SYSTEM.contains("capture metadata") || VERIFIER_SYSTEM.contains("capture_status")
    );

    assert_seed_matches_rust(AUTHORING_KEY, &divergent_authoring_definition());
    assert_seed_matches_rust(RESEARCH_KEY, &research_definition());
    assert_seed_matches_rust(REVIEW_KEY, &review_definition());

    // The seeds carry the same key sentences as the builders.
    let review_seed = seeded_definition(REVIEW_KEY);
    let editor_node = review_seed.node("editor").expect("seeded editor node");
    let template = editor_node.input_template.as_ref().expect("editor input");
    let system = template["messages"][0]["content"]
        .as_str()
        .expect("editor system");
    let user = template["messages"][1]["content"]
        .as_str()
        .expect("editor user");
    assert!(system.contains("capture_status"));
    assert!(user.contains("status_fidelity") && user.contains("process_leak"));
    assert!(user.contains("{{run.inputs.contract.sources}}"));
}

/// `@verify=B023INT.5` — every authoring/review prompt forbids process commentary, the editor has
/// explicit status and process-leak rows, and a quoted leak locates its own beat.
#[test]
fn prompts_forbid_process_leaks_and_review_rows_map_to_beats() {
    for (label, prompt) in [
        ("WRITER_SYSTEM", WRITER_SYSTEM),
        ("SYNTHESISER_SYSTEM", SYNTHESISER_SYSTEM),
        ("OUTLINE_SYSTEM", OUTLINE_SYSTEM),
        ("EDITOR_SYSTEM", EDITOR_SYSTEM),
        ("VERIFIER_SYSTEM", VERIFIER_SYSTEM),
        ("FIXER_SYSTEM", FIXER_SYSTEM),
    ] {
        assert!(
            prompt.contains("process commentary") || prompt.contains("process_leak"),
            "{label} lacks the process-leak prohibition: {prompt}"
        );
        assert!(
            prompt.contains("truncation"),
            "{label} does not name truncation as a process leak"
        );
    }
    assert!(VERIFIER_USER.contains("process_leak"));
    assert!(
        EDITOR_SYSTEM.contains(
            "one of transfer, evidence, first_forty_words, status_fidelity, process_leak"
        )
    );

    assert_eq!(Row::StatusFidelity.checklist_row(), "C5");
    assert_eq!(Row::ProcessLeak.checklist_row(), "C32");
    assert_eq!(Row::StatusFidelity.structural_beat(), "evidence");
    assert_eq!(Row::ProcessLeak.structural_beat(), "evidence");

    // An editor quote without the internal claim marker still locates the mechanism beat.
    let sections = ArticleSections {
        order: vec![
            "claim".to_owned(),
            "mechanism".to_owned(),
            "evidence".to_owned(),
        ],
        beats: std::collections::BTreeMap::from([
            (
                "claim".to_owned(),
                "Conveyor makes work visible.".to_owned(),
            ),
            (
                "mechanism".to_owned(),
                "The mechanism works as designed {{claim:c111111111111}}.".to_owned(),
            ),
            (
                "evidence".to_owned(),
                "The evidence is architectural.".to_owned(),
            ),
        ]),
    };
    assert_eq!(
        beat_for_text(&sections, "The mechanism works as designed."),
        Some("mechanism".to_owned())
    );

    let review_seed = seeded_definition(REVIEW_KEY);
    for id in ["editor", "editor1", "editor2", "editor3"] {
        let user = review_seed
            .node(id)
            .and_then(|node| node.input_template.as_ref())
            .and_then(|template| template["messages"][1]["content"].as_str())
            .unwrap_or_else(|| panic!("seeded {id} user prompt"));
        assert!(
            user.contains("status_fidelity") && user.contains("process_leak"),
            "{id} carries the new rows: {user}"
        );
    }
}

/// `@verify=B023INT.8` — the outline and editor prompts set the manifest evidence level
/// coherently with the brief RQ stance and the evidence shown.
#[test]
fn outline_prompt_requires_evidence_rq_coherence() {
    for marker in [
        "coherent with the brief rqs stances",
        "hypothesis",
        "demonstrated",
        "measured",
        "supports or refutes",
        "do not set hypothesis",
    ] {
        assert!(
            OUTLINE_SYSTEM.contains(marker),
            "OUTLINE_SYSTEM lacks {marker:?}: {OUTLINE_SYSTEM}"
        );
    }
    assert!(
        EDITOR_SYSTEM
            .contains("evidence: hypothesis coexists with an RQ stance supports or refutes"),
        "EDITOR_SYSTEM lacks the evidence/RQ coherence rule: {EDITOR_SYSTEM}"
    );
    let research_seed = seeded_definition(RESEARCH_KEY);
    let system = research_seed
        .node("outline")
        .and_then(|node| node.input_template.as_ref())
        .and_then(|template| template["messages"][0]["content"].as_str())
        .expect("seeded outline system prompt");
    assert!(system.contains("coherent with the brief rqs stances"));
    assert!(system.contains("do not set hypothesis"));
}

/// `@verify=B023RUN2.7` — the divergent writer and synthesiser prompts forbid capture-status and
/// capture-metadata vocabulary in prose while requiring natural design attribution, and the seeded
/// `blog.divergent_authoring` definition mirrors both prompts.
#[test]
fn writer_and_synthesizer_ban_capture_status_vocabulary() {
    let markers = [
        "capture status",
        "captured as of",
        "capture_status",
        "capture_date",
        "capture metadata",
        "a design document dated 2026-12-02 proposes",
        "the presence system is designed as",
        "never write capture-status or capture-metadata vocabulary",
    ];
    for (label, prompt) in [
        ("WRITER_SYSTEM", WRITER_SYSTEM),
        ("SYNTHESISER_SYSTEM", SYNTHESISER_SYSTEM),
    ] {
        for marker in markers {
            assert!(
                prompt.contains(marker),
                "{label} misses {marker:?}: {prompt}"
            );
        }
    }

    let seeded = seeded_definition(AUTHORING_KEY);
    for (node, label) in [("core", "writer"), ("synthesise", "synthesizer")] {
        let system = seeded
            .node(node)
            .and_then(|node| node.input_template.as_ref())
            .and_then(|template| template["messages"][0]["content"].as_str())
            .unwrap_or_else(|| panic!("seeded {node} system prompt"));
        for marker in markers {
            assert!(
                system.contains(marker),
                "seeded {label} system prompt misses {marker:?}"
            );
        }
    }
    assert_seed_matches_rust(AUTHORING_KEY, &divergent_authoring_definition());
    assert_seed_matches_rust(REVIEW_KEY, &review_definition());
}

/// `@verify=B023RUN2.8` — the verifier, editor and fixer prompts state concretely that honest
/// design attribution passes and present-tense unhedged claims fail `unbuilt_as_built`, and forbid
/// capture-status vocabulary in prose.
#[test]
fn review_prompts_carry_design_attribution_guidance() {
    let markers = [
        "is designed as",
        "designed as",
        "a design document dated 2026-12-02 proposes",
        "present-tense unhedged implementation claim",
        "unbuilt_as_built",
        "'capture status'",
        "'captured as of'",
    ];
    for (label, prompt) in [
        ("VERIFIER_SYSTEM", VERIFIER_SYSTEM),
        ("VERIFIER_USER", VERIFIER_USER),
        ("EDITOR_SYSTEM", EDITOR_SYSTEM),
        ("FIXER_SYSTEM", FIXER_SYSTEM),
    ] {
        for marker in markers {
            assert!(
                prompt.contains(marker),
                "{label} misses {marker:?}: {prompt}"
            );
        }
    }

    let seeded = seeded_definition(REVIEW_KEY);
    for (node, message) in [
        ("verify", 0),
        ("editor", 0),
        ("editor1", 0),
        ("fix1", 0),
        ("fix2", 0),
        ("fix3", 0),
    ] {
        let content = seeded
            .node(node)
            .and_then(|node| node.input_template.as_ref())
            .and_then(|template| template["messages"][message]["content"].as_str())
            .unwrap_or_else(|| panic!("seeded {node} message {message}"));
        assert!(
            content.contains("is designed as")
                && content.contains("a design document dated 2026-12-02 proposes"),
            "seeded {node} system prompt misses design-attribution guidance"
        );
    }
}

/// `@verify=B023COV.3` — research, outline, authoring and review prompts require faithful
/// paraphrase against the capture and sentence-level citation coverage; the seeded catalogue
/// mirrors the Rust prompt builders.
#[test]
fn prompts_and_seed_require_fidelity_and_citation_coverage() {
    for marker in [
        "Source-claim fidelity",
        "distinctive content words appear in the captured source text",
        "technique",
        "problems",
        "workplace",
        "makes information visible",
        "at least one claim with a locator",
    ] {
        assert!(
            RESEARCHER_SYSTEM.contains(marker),
            "RESEARCHER_SYSTEM misses {marker:?}"
        );
    }
    for marker in ["faithful paraphrase", "workplace", "capture URL locator"] {
        assert!(
            RESEARCHER_USER.contains(marker),
            "RESEARCHER_USER misses {marker:?}"
        );
    }
    assert!(OUTLINE_SYSTEM.contains("captured external source claims"));
    for marker in ["CITATION COVERAGE RULE", "FAITHFUL PARAPHRASE RULE"] {
        assert!(
            WRITER_SYSTEM.contains(marker),
            "WRITER_SYSTEM misses {marker:?}"
        );
        assert!(
            SYNTHESISER_SYSTEM.contains(marker),
            "SYNTHESISER_SYSTEM misses {marker:?}"
        );
    }
    for marker in [
        "standardized work, kaizen cycles, gemba walks",
        "one citation at the start of a paragraph does not cover later uncited sentences",
        "technique, problems, workplace or makes information visible",
    ] {
        assert!(
            SYNTHESISER_SYSTEM.contains(marker),
            "SYNTHESISER_SYSTEM misses {marker:?}"
        );
    }
    assert!(JUDGE_SYSTEM.contains("uncited external assertion"));
    for marker in [
        "Citation coverage rule: every sentence in the classical beat",
        "one citation at the start of a paragraph does not cover later uncited sentences",
        "Source-fidelity rule",
        "technique, problems, workplace or makes information visible",
    ] {
        assert!(
            EDITOR_SYSTEM.contains(marker),
            "EDITOR_SYSTEM misses {marker:?}"
        );
    }
    for marker in [
        "Citation coverage override",
        "uncited_external",
        "claim_not_grounded",
    ] {
        assert!(
            VERIFIER_SYSTEM.contains(marker),
            "VERIFIER_SYSTEM misses {marker:?}"
        );
        assert!(
            VERIFIER_USER.contains(marker),
            "VERIFIER_USER misses {marker:?}"
        );
    }
    for marker in [
        "CITATION COVERAGE FIX RULE",
        "uncited_external",
        "sources.external_uncited",
        "not one per paragraph",
    ] {
        assert!(
            FIXER_SYSTEM.contains(marker),
            "FIXER_SYSTEM misses {marker:?}"
        );
        assert!(FIXER_USER.contains(marker), "FIXER_USER misses {marker:?}");
    }
    assert!(
        FIXER_SYSTEM.contains(r"\{{cite:<source-id>, § <heading>}}"),
        "FIXER_SYSTEM keeps the escaped citation marker"
    );

    assert_seed_matches_rust(AUTHORING_KEY, &divergent_authoring_definition());
    assert_seed_matches_rust(RESEARCH_KEY, &research_definition());
    assert_seed_matches_rust(REVIEW_KEY, &review_definition());

    let research_seed = seeded_definition(RESEARCH_KEY);
    let researcher_system = research_seed
        .node("researcher")
        .and_then(|node| node.input_template.as_ref())
        .and_then(|template| template["messages"][0]["content"].as_str())
        .expect("seeded researcher system");
    assert!(researcher_system.contains("Source-claim fidelity"));
    let authoring_seed = seeded_definition(AUTHORING_KEY);
    for node in ["core", "synthesise"] {
        let system = authoring_seed
            .node(node)
            .and_then(|node| node.input_template.as_ref())
            .and_then(|template| template["messages"][0]["content"].as_str())
            .unwrap_or_else(|| panic!("seeded {node} system"));
        assert!(
            system.contains("CITATION COVERAGE RULE"),
            "{node}: {system}"
        );
        assert!(
            system.contains("FAITHFUL PARAPHRASE RULE"),
            "{node}: {system}"
        );
    }
    let review_seed = seeded_definition(REVIEW_KEY);
    for (node, marker) in [
        ("editor", "Citation coverage rule"),
        ("verify", "Citation coverage override"),
        ("fix1", "CITATION COVERAGE FIX RULE"),
    ] {
        let system = review_seed
            .node(node)
            .and_then(|node| node.input_template.as_ref())
            .and_then(|template| template["messages"][0]["content"].as_str())
            .unwrap_or_else(|| panic!("seeded {node} system"));
        assert!(system.contains(marker), "seeded {node} misses {marker:?}");
    }
}

/// `@verify=B023DSGN.5` — the divergent writer/judge/synthesiser and the verifier/editor/fixer
/// prompts require adopted/requirement/spec framing (rejecting absolutist guarantees, prevents
/// drift, is sound, real claims and present-tense mechanism projection unless attributed or backed
/// by implementation evidence), and the seeded catalogue mirrors the Rust builders.
#[test]
fn design_and_requirement_framing_is_required_in_prompts() {
    let markers = [
        "adopted",
        "requirement",
        "prevents drift",
        "is sound",
        "real and valuable",
        "crates/",
        "built implementation evidence",
        "present-tense",
    ];
    for (label, prompt) in [
        ("WRITER_SYSTEM", WRITER_SYSTEM),
        ("JUDGE_SYSTEM", JUDGE_SYSTEM),
        ("SYNTHESISER_SYSTEM", SYNTHESISER_SYSTEM),
        ("VERIFIER_SYSTEM", VERIFIER_SYSTEM),
        ("VERIFIER_USER", VERIFIER_USER),
        ("EDITOR_SYSTEM", EDITOR_SYSTEM),
        ("FIXER_SYSTEM", FIXER_SYSTEM),
    ] {
        let lower = prompt.to_ascii_lowercase();
        for marker in markers {
            assert!(
                lower.contains(marker),
                "{label} misses {marker:?}: {prompt}"
            );
        }
    }

    assert_seed_matches_rust(AUTHORING_KEY, &divergent_authoring_definition());
    assert_seed_matches_rust(REVIEW_KEY, &review_definition());

    let authoring = seeded_definition(AUTHORING_KEY);
    for node in ["core", "judge", "synthesise"] {
        let content = authoring
            .node(node)
            .and_then(|node| node.input_template.as_ref())
            .and_then(|template| template["messages"][0]["content"].as_str())
            .unwrap_or_else(|| panic!("seeded authoring node {node} system prompt"));
        let lower = content.to_ascii_lowercase();
        for marker in markers {
            assert!(
                lower.contains(marker),
                "seeded authoring {node} misses {marker:?}"
            );
        }
    }

    let review = seeded_definition(REVIEW_KEY);
    for (node, message) in [
        ("verify", 0),
        ("verify", 1),
        ("editor", 0),
        ("editor1", 0),
        ("editor2", 0),
        ("editor3", 0),
        ("fix1", 0),
        ("fix1", 1),
        ("fix2", 0),
        ("fix3", 0),
    ] {
        let content = review
            .node(node)
            .and_then(|node| node.input_template.as_ref())
            .and_then(|template| template["messages"][message]["content"].as_str())
            .unwrap_or_else(|| panic!("seeded review node {node} message {message}"));
        let lower = content.to_ascii_lowercase();
        for marker in markers {
            assert!(
                lower.contains(marker),
                "seeded review {node} message {message} misses {marker:?}"
            );
        }
    }
}
