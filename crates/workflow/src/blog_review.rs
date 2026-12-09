//! B06 (#1718) — the review stage: the three L2 agents and the workflow that hosts them.
//!
//! This is the **workflow half** of B06. The deterministic actions (`blog.check`,
//! `blog.claim_map`, `blog.index_check`, and the review-gate actions `blog.review_certify`,
//! `blog.review_fix`, `blog.review_recheck`) and the L2 decision contract live in `conveyor-blog`;
//! this module declares the three agent nodes the plan names and the one workflow that runs the
//! review rung after B05's drafting stage:
//!
//! * `blog-editor` — L2 rows 3, 6 and 12, in a **fresh** run; a verdict with no quotation is
//!   refused by `blog.review_certify`.
//! * `blog-fact-verifier` — the row-5 unresolved sentences, each with its exact span and candidate
//!   dossier rows.
//! * `blog-fixer` — the failing beat only, from `blog.dossier_slice`; `blog.review_fix` returns the
//!   changed beats so the scope is enforced, not merely described.
//!
//! The review is wired as an **explicit bounded chain**, not an unbounded loop:
//!
//! ```text
//! check → claim_map → editor → certify → fix.1 → recheck.1 → fix.2 → recheck.2 → fix.3 → recheck.3
//! ```
//!
//! * `certify` (`blog.review_certify`) refuses the authoring run certifying its own draft
//!   (`request_verdict` → `SameRun`) and refuses a verdict without a quote (`validate_verdict`).
//! * exactly three `fix`/`recheck` pairs exist; there is no fourth attempt node, and
//!   `blog.review_recheck` (`RecheckLoop`) returns `Terminal` after the third failing attempt.
//!
//! The engine, not the editor, transitions the run. B01 publishes this document; it is disjoint
//! from B05's `crate::blog` and the seeded catalogue.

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

/// The `blog.review` workflow: an explicit bounded chain (no unbounded loop).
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
    let fixer_node = |id: &str, attempt: usize, verdict: &str| {
        agent_node(
            id,
            agent_input(
                NARROW,
                FIXER_SYSTEM,
                &format!(
                    "Attempt {attempt}/3. Failing beat: {{{{run.inputs.failing_beat}}}}. Verdict: {verdict}. Dossier slice: {{{{run.inputs.dossier_slice}}}}. Change only the failing beat."
                ),
            ),
            NARROW,
        )
    };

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
        // Row 5's escalation: a fresh verifier decides each unresolved conveyor sentence from the
        // claim map, with its exact span and the candidate dossier rows, before the editor judges.
        agent_node(
            "verifier",
            agent_input(
                WIDE,
                VERIFIER_SYSTEM,
                "Unresolved sentences and candidate rows: {{steps.2.output.sentences}}. Decide each and quote the sentence and the artefact you relied on.",
            ),
            WIDE,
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
        // B06.8: the authoring run cannot certify its own draft; a verdict needs its quote.
        action_node(
            "certify",
            "blog.review_certify",
            json!({
                "writer_run": "{{run.inputs.writer_run}}",
                "verifier_run": "{{run.id}}",
                "verdict": "{{steps.4.output.output}}"
            }),
        ),
        // B06.4: exactly three bounded fix → apply → recheck triples — no loop, no fourth attempt.
        fixer_node("fix.1", 1, "{{steps.4.output.output}}"),
        apply_node("apply.1", "{{steps.6.output.output}}"),
        action_node(
            "recheck.1",
            "blog.review_recheck",
            json!({"state": {}, "attempt": "{{steps.6.output.output}}"}),
        ),
        fixer_node("fix.2", 2, "{{steps.4.output.output}}"),
        apply_node("apply.2", "{{steps.9.output.output}}"),
        action_node(
            "recheck.2",
            "blog.review_recheck",
            json!({"state": "{{steps.8.output.state}}", "attempt": "{{steps.9.output.output}}"}),
        ),
        fixer_node("fix.3", 3, "{{steps.4.output.output}}"),
        apply_node("apply.3", "{{steps.12.output.output}}"),
        action_node(
            "recheck.3",
            "blog.review_recheck",
            json!({"state": "{{steps.11.output.state}}", "attempt": "{{steps.12.output.output}}"}),
        ),
    ];

    let edges = vec![
        edge("check", "claim_map"),
        edge("claim_map", "verifier"),
        edge("verifier", "editor"),
        edge("editor", "certify"),
        edge("certify", "fix.1"),
        edge("fix.1", "apply.1"),
        edge("apply.1", "recheck.1"),
        edge("recheck.1", "fix.2"),
        edge("fix.2", "apply.2"),
        edge("apply.2", "recheck.2"),
        edge("recheck.2", "fix.3"),
        edge("fix.3", "apply.3"),
        edge("apply.3", "recheck.3"),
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

/// The `blog.review_fix` node: apply the fixer's patch with its scope enforced.
fn apply_node(id: &str, request: &str) -> Node {
    action_node(
        id,
        "blog.review_fix",
        json!({"sections": "{{run.inputs.sections}}", "request": request}),
    )
}

fn edge(from: &str, to: &str) -> Edge {
    Edge {
        from: from.to_owned(),
        to: to.to_owned(),
        when: None,
    }
}
