//! conveyor#3162 (C-U7) — every strategy-architect viewpoint diagram key resolves to profile kinds.
//!
//! The `archimate-modeller` skill's `### Viewpoints` tables are the authored viewpoint pack
//! (C-U7 `arch-skill-3`). Each of the five strategy-architect keys must carry a viewpoint and an
//! edge set, and every edge kind it names must be one of the profile's 11 relationship kinds in
//! `crates/domain/src/profile/archimate.rs`. The test reads the skill at test time so a drifted
//! table fails here instead of in a session that follows it.

use std::fs;
use std::path::{Path, PathBuf};

use conveyor_domain::profile::archimate::RELATIONSHIP_KINDS;

const VIEWPOINT_KEYS: [&str; 5] = [
    "stakeholder_map",
    "driver_goal_objective",
    "business_capability_map",
    "value_stream_map",
    "benefits_diagram",
];

fn skill_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.claude/skills/archimate-modeller/SKILL.md")
}

/// The first pipe-delimited cell of a Markdown table row.
fn first_cell(line: &str) -> Option<&str> {
    let line = line.trim();
    let rest = line.strip_prefix('|')?;
    let end = rest.find('|')?;
    Some(rest[..end].trim())
}

/// The second pipe-delimited cell of a Markdown table row.
fn second_cell(line: &str) -> Option<&str> {
    let line = line.trim();
    let rest = line.strip_prefix('|')?;
    let end = rest.find('|')?;
    let after = &rest[end + 1..];
    let end2 = after.find('|')?;
    Some(after[..end2].trim())
}

/// Every `-[kind]->` kind named in an edges cell.
fn edge_kinds(cell: &str) -> Vec<String> {
    let mut kinds = Vec::new();
    let mut rest = cell;
    while let Some(start) = rest.find("-[") {
        let after = &rest[start + 2..];
        match after.find("]->") {
            Some(end) => {
                kinds.push(after[..end].trim().to_owned());
                rest = &after[end + 3..];
            }
            None => break,
        }
    }
    kinds
}

fn viewpoint_cell<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("`{key}`");
    let mut in_section = false;
    for line in text.lines() {
        if line.starts_with("### ") {
            in_section = line.trim_start().starts_with("### Viewpoints");
            continue;
        }
        if !in_section {
            continue;
        }
        if line.starts_with("## ") {
            break;
        }
        if first_cell(line).is_some_and(|cell| cell.contains(&needle)) {
            return second_cell(line);
        }
    }
    None
}

fn edge_cell<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("`{key}`");
    let mut in_edge_table = false;
    for line in text.lines() {
        if line.trim_start().starts_with("| Diagram key | Edges") {
            in_edge_table = true;
            continue;
        }
        if in_edge_table {
            if !line.trim_start().starts_with('|') {
                break;
            }
            if first_cell(line).is_some_and(|cell| cell.contains(&needle)) {
                // The rest of the row after the first cell holds the edge set (escaped pipes
                // inside the cell are part of it; we only scan for `-[kind]->`).
                let rest = line.trim().strip_prefix('|')?;
                let after = &rest[rest.find('|')? + 1..];
                return Some(after);
            }
        }
    }
    None
}

/// `@verify=CU7.3`
#[test]
fn cu6_viewpoint_kinds() {
    let text = fs::read_to_string(skill_path()).expect("the archimate-modeller skill is readable");
    let profile_kinds: Vec<&str> = RELATIONSHIP_KINDS.iter().map(|r| r.kind).collect();
    assert_eq!(
        profile_kinds.len(),
        11,
        "the profile must keep its 11 relationship kinds: {profile_kinds:?}"
    );

    let mut problems = Vec::new();
    for key in VIEWPOINT_KEYS {
        match viewpoint_cell(&text, key) {
            Some(viewpoint) if !viewpoint.is_empty() && viewpoint != "---" => {}
            _ => problems.push(format!("{key}: no viewpoint row in ### Viewpoints")),
        }
        match edge_cell(&text, key) {
            None => problems.push(format!(
                "{key}: no edge set row in the viewpoints edge table"
            )),
            Some(cell) => {
                let kinds = edge_kinds(cell);
                if kinds.is_empty() {
                    problems.push(format!("{key}: edge set names no relationship kind"));
                }
                for kind in kinds {
                    if !profile_kinds.contains(&kind.as_str()) {
                        problems.push(format!(
                            "{key}: edge kind `{kind}` is not one of the 11 profile kinds"
                        ));
                    }
                }
            }
        }
    }
    // The capability-map realization edge has a pinned direction (`03 §3.1`): capability is the
    // realizer. A reversed edge is profile-legal by kind, so assert the direction explicitly.
    let capability_edges = edge_cell(&text, "business_capability_map").unwrap_or("");
    assert!(
        capability_edges.contains("capability -[realization]-> course_of_action"),
        "business_capability_map must carry the pinned capability -[realization]-> course_of_action"
    );
    assert!(
        !capability_edges.contains("course_of_action -[realization]-> capability"),
        "business_capability_map must not reverse the pinned realization direction"
    );
    assert!(
        problems.is_empty(),
        "the strategy-architect viewpoint pack must resolve to profile kinds:\n{}",
        problems.join("\n")
    );
}

/// Negative control: the parser refuses a kind that is not in the profile, so the check above is
/// known to be able to fail on a drifted viewpoint table.
#[test]
fn an_unknown_edge_kind_is_caught() {
    let cell = "`driver -[influence]-> goal`; `goal -[depends_on]-> goal`";
    let kinds = edge_kinds(cell);
    assert_eq!(kinds, vec!["influence", "depends_on"]);
    let profile_kinds: Vec<&str> = RELATIONSHIP_KINDS.iter().map(|r| r.kind).collect();
    assert!(!profile_kinds.contains(&"depends_on"));
    assert!(profile_kinds.contains(&"influence"));
}
