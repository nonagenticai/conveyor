//! B06 (#1718) — the review stage: the three L2 agents and the workflow that hosts them.
//!
//! This is the **workflow half** of B06. The deterministic actions (`blog.check`,
//! `blog.claim_map`, `blog.index_check`) and the L2 decision contract live in `conveyor-blog`;
//! this module declares the three agent nodes the plan names and the one workflow that runs the
//! review rung after B05's drafting stage:
//!
//! * `blog-editor` — L2 rows 3, 6 and 12, in a **fresh** run; a verdict with no quotation is
//!   refused by the action contract (`conveyor-blog::review`).
//! * `blog-fact-verifier` — the row-5 unresolved sentences, each with its exact span and its
//!   candidate dossier rows.
//! * `blog-fixer` — the failing beat only, from `blog.dossier_slice`; every other beat stays
//!   byte-identical.
//!
//! The writer cannot certify its own draft: the editor and verifier are separate `agent.run`
//! nodes, and the workflow never routes the authoring run's identity into them. The re-check is
//! bounded at [`MAX_ATTEMPTS`] attempts (the fixer node also carries `max_attempts = 3`); the
//! engine, not the editor, transitions the run.
//!
//! B05 owns `crate::blog` (the divergent-authoring stage); this module is disjoint from it and the
//! seeded catalogue. B01 publishes the workflow; the definition here is the document it seeds.

use serde_json::json;

use crate::blog::{AgentDefinition, AgentProfile, NARROW, WIDE};
use crate::definition::{AGENT_ACTION, Definition, Edge, Node, NodeKindTag, SCHEMA_VERSION};

/// The review workflow key.
pub const WORKFLOW_KEY: &str = "blog.review";
/// The re-check bound: `blog.check` + the editor run at most this many times for one article.
pub const MAX_ATTEMPTS: i32 = 3;

/// The editor's system instruction (a fresh run; it sees only the article and the row rubric).
pub const EDITOR_SYSTEM: &str = "You are a fresh blog editor. Judge only rows 3 (the transfer section names what does not transfer), 6 (the evidence level matches what the piece shows) and 12 (the first 40 words answer the title). Return PASS, FAIL or UNVERIFIABLE, and quote the exact sentence you judged. A verdict without a quotation is refused. Never edit the article and never move run state.";
/// The fact-verifier's system instruction.
pub const VERIFIER_SYSTEM: &str = "You are a fresh fact verifier. For each unresolved sentence you are given, with its exact text and its candidate dossier rows, decide whether a dated artefact supports it. A sentence whose only candidate is an open question is a failed assertion, not a pass. Quote the sentence and the artefact you relied on. Never edit the article.";
/// The fixer's system instruction.
pub const FIXER_SYSTEM: &str = "You are a blog fixer. You receive one failing beat, the editor's quoted verdict and the minimal dossier slice for the claims that beat depends on. Change only that beat. Do not touch any other beat, and do not clear the verdict yourself.";

/// The three agents B06 owns.
pub fn agents() -> [AgentDefinition; 3] {
    [
        AgentDefinition {
            name: "blog-editor",
            profile: WIDE,
            system: EDITOR_SYSTEM,
        },
        AgentDefinition {
            name: "blog-fact-verifier",
            profile: WIDE,
            system: VERIFIER_SYSTEM,
        },
        AgentDefinition {
            name: "blog-fixer",
            profile: NARROW,
            system: FIXER_SYSTEM,
        },
    ]
}

/// The `blog.review` workflow: check → claim_map → editor → verifier → fixer → recheck.
pub fn review_definition() -> Definition {
    let agent_input = |profile: AgentProfile, system: &str, user: &str| {
        json!({
            "model": "local-llm",
            "max_turns": profile.max_turns,
            "max_tool_calls": profile.max_tool_calls,
            "timeout_ms": profile.timeout_ms,
            "messages": [
                {"role": "system", "content": system},
                {"role": "user", "content": user}
            ]
        })
    };

    let mut fixer = agent_node(
        "fixer",
        agent_input(
            NARROW,
            FIXER_SYSTEM,
            "Failing beat: {{run.inputs.failing_beat}}. Verdict: {{steps.3.output.output}}. Dossier slice: {{run.inputs.dossier_slice}}. Change only the failing beat.",
        ),
        NARROW,
    );
    // The correction loop is bounded at three attempts (the engine retries the fixer, not the run).
    fixer.max_attempts = Some(MAX_ATTEMPTS);

    let nodes = vec![
        action_node(
            "check",
            "blog.check",
            json!({
                "vocabulary": "{{run.inputs.vocabulary}}",
                "article": "{{run.inputs.article}}"
            }),
        ),
        action_node(
            "claim_map",
            "blog.claim_map",
            json!({
                "slug": "{{run.inputs.slug}}",
                "body": "{{run.inputs.body}}",
                "dossier_toml": "{{run.inputs.dossier_toml}}"
            }),
        ),
        agent_node(
            "editor",
            agent_input(
                WIDE,
                EDITOR_SYSTEM,
                "Article: {{run.inputs.body}}. First 40 words: {{steps.1.output.evidence.first_40_words}}. Apply rows 3, 6 and 12; quote the sentence you judged.",
            ),
            WIDE,
        ),
        agent_node(
            "verifier",
            agent_input(
                WIDE,
                VERIFIER_SYSTEM,
                "Unresolved sentences and candidates: {{steps.2.output.sentences}}. Decide each and quote it.",
            ),
            WIDE,
        ),
        fixer,
        action_node(
            "recheck",
            "blog.check",
            json!({
                "vocabulary": "{{run.inputs.vocabulary}}",
                "article": "{{run.inputs.recheck_article}}"
            }),
        ),
    ];

    let edges = vec![
        edge("check", "claim_map"),
        edge("claim_map", "editor"),
        edge("editor", "verifier"),
        edge("verifier", "fixer"),
        edge("fixer", "recheck"),
    ];

    Definition {
        schema: SCHEMA_VERSION,
        nodes,
        edges,
    }
}

/// The three agent node ids the workflow declares, in order.
pub fn agent_node_ids(definition: &Definition) -> Vec<String> {
    definition
        .nodes
        .iter()
        .filter(|node| node.action.as_deref() == Some(AGENT_ACTION))
        .map(|node| node.id.clone())
        .collect()
}

fn action_node(id: &str, action: &str, input: serde_json::Value) -> Node {
    Node {
        id: id.to_owned(),
        kind: NodeKindTag::Action,
        action: Some(action.to_owned()),
        input_template: Some(input),
        on_error: None,
        max_attempts: None,
        timeout_ms: None,
        procedure_key: None,
        inputs: None,
        predicate: None,
        items: None,
        max_iterations: None,
        gate_kind: None,
        scenario_keys: Vec::new(),
    }
}

fn agent_node(id: &str, input: serde_json::Value, profile: AgentProfile) -> Node {
    let mut node = action_node(id, AGENT_ACTION, input);
    node.timeout_ms = Some(profile.timeout_ms.min(crate::definition::MAX_TIMEOUT_MS));
    node
}

fn edge(from: &str, to: &str) -> Edge {
    Edge {
        from: from.to_owned(),
        to: to.to_owned(),
        when: None,
    }
}
