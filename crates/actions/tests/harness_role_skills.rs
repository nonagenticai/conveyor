//! The harness role skills are documented harness-only, not `job_catalogue` positions (#1610).
//!
//! The Claude Code role playbooks in `CLAUDE.md` serve a session that holds the repository and
//! the estate credentials. They are not conveyor jobs, and the catalogue is not expected to
//! represent them. The page this test reads records that position; the test fails if a role skill
//! loses its `harness-only` row or the page starts claiming a catalogue entry.

use std::fs;
use std::path::Path;

/// Every role skill the harness table names, exactly once.
const ROLE_SKILLS: [&str; 29] = [
    "programme-manager",
    "pmo-lead",
    "programme-architect",
    "solution-architect",
    "strategy-architect",
    "architecture-maturity",
    "architecture-rcda",
    "architecture-board-operation",
    "artifact-taxonomy",
    "principles-author",
    "archimate-modeller",
    "uml-modeller",
    "bpmn-modeller",
    "benefits-manager",
    "business-analyst",
    "project-manager",
    "standards-author",
    "quality-manager",
    "release-manager",
    "operations",
    "kanban-coach",
    "kata",
    "issue-pickup",
    "issue-sweep",
    "issue-create",
    "issue-deliver",
    "bdd-delivery",
    "delivery-unit",
    "programme-sync",
];

// @verify=AGEST.6
#[test]
fn every_role_skill_row_is_harness_only() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/plans/inception/agent-layer/harness-role-skills.md");
    let doc = fs::read_to_string(&path).expect("the harness-only page");
    let flat = doc.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        flat.contains("no `job_catalogue` claim"),
        "the page must state that the skills make no job_catalogue claim"
    );
    for skill in ROLE_SKILLS {
        let needle = format!("`{skill}`");
        let row = doc
            .lines()
            .find(|line| line.contains(&needle))
            .unwrap_or_else(|| panic!("{skill} is not named on the page"));
        assert!(
            row.contains("harness-only"),
            "{skill}'s row is not marked harness-only: {row}"
        );
    }
}
