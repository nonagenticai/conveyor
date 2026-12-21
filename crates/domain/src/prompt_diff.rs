//! Pure structural diff between two prompt recipe versions.
//!
//! `prompt_recipes.diff` is a read: it compares two `PromptDefinition`s without touching the
//! store. Sections are matched by `position`; every field that can change is named in the
//! section's `changes` list (`source_kind`, `required`, `selector`, `budget_chars`, `template`,
//! in that order), and a changed template carries a small LCS line diff. Recipe-level `title` and
//! `budget_chars` changes are named in the top-level `changes` list.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::prompt::{PromptDefinition, PromptSection};

/// One field-level line change in a section template.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct LineDiff {
    /// `unchanged | removed | added`.
    pub op: String,
    /// The line's text (no trailing newline).
    pub text: String,
}

/// One section's full state in a recipe version.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SectionSnapshot {
    /// 1-based position within the recipe.
    pub position: i32,
    /// The source kind, as stored.
    pub source_kind: String,
    /// Whether a compile with no source refuses by name.
    pub required: bool,
    /// The literal text, for a system section.
    pub template: String,
    /// The selection config.
    pub selector: Value,
    /// The section's own character ceiling.
    pub budget_chars: Option<u32>,
}

/// One section position's comparison between two versions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SectionDiff {
    /// The matched position.
    pub position: i32,
    /// `added | removed | changed | unchanged`.
    pub status: String,
    /// Which fields differ, in the fixed order `source_kind, required, selector, budget_chars,
    /// template`. Empty for `unchanged`.
    pub changes: Vec<String>,
    /// The section in the left-hand (from) version, when present.
    pub before: Option<SectionSnapshot>,
    /// The section in the right-hand (to) version, when present.
    pub after: Option<SectionSnapshot>,
    /// The LCS line diff of the two templates; empty when their lines are equal (a single
    /// trailing newline is not a line change).
    pub template_diff: Vec<LineDiff>,
}

/// The comparison of two recipe versions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PromptDiff {
    /// The recipe key (the same on both sides).
    pub key: String,
    /// The left-hand version.
    pub from_version: i32,
    /// The right-hand version.
    pub to_version: i32,
    /// The left-hand title.
    pub title_before: String,
    /// The right-hand title.
    pub title_after: String,
    /// The left-hand character ceiling.
    pub budget_chars_before: Option<u32>,
    /// The right-hand character ceiling.
    pub budget_chars_after: Option<u32>,
    /// Recipe-level fields that changed: `title`, `budget_chars`.
    pub changes: Vec<String>,
    /// One entry per position present in either version, ordered by position.
    pub sections: Vec<SectionDiff>,
}

/// Compare two recipe definitions.
pub fn diff_definitions(before: &PromptDefinition, after: &PromptDefinition) -> PromptDiff {
    let mut changes = Vec::new();
    if before.title != after.title {
        changes.push("title".to_owned());
    }
    if before.budget_chars != after.budget_chars {
        changes.push("budget_chars".to_owned());
    }

    let mut positions: Vec<i32> = before
        .sections
        .iter()
        .chain(after.sections.iter())
        .map(|section| section.position)
        .collect();
    positions.sort_unstable();
    positions.dedup();

    let sections = positions
        .into_iter()
        .map(|position| {
            let left = before
                .sections
                .iter()
                .find(|section| section.position == position);
            let right = after
                .sections
                .iter()
                .find(|section| section.position == position);
            diff_section(position, left, right)
        })
        .collect();

    PromptDiff {
        key: before.key.clone(),
        from_version: before.version,
        to_version: after.version,
        title_before: before.title.clone(),
        title_after: after.title.clone(),
        budget_chars_before: before.budget_chars,
        budget_chars_after: after.budget_chars,
        changes,
        sections,
    }
}

fn snapshot(section: &PromptSection) -> SectionSnapshot {
    SectionSnapshot {
        position: section.position,
        source_kind: section.source.as_str().to_owned(),
        required: section.required,
        template: section.template.clone(),
        selector: section.selector.clone(),
        budget_chars: section.budget_chars,
    }
}

fn diff_section(
    position: i32,
    left: Option<&PromptSection>,
    right: Option<&PromptSection>,
) -> SectionDiff {
    let before = left.map(snapshot);
    let after = right.map(snapshot);
    let mut changes = Vec::new();
    match (&before, &after) {
        (None, None) => {}
        (Some(before), Some(after)) => {
            if before.source_kind != after.source_kind {
                changes.push("source_kind".to_owned());
            }
            if before.required != after.required {
                changes.push("required".to_owned());
            }
            if before.selector != after.selector {
                changes.push("selector".to_owned());
            }
            if before.budget_chars != after.budget_chars {
                changes.push("budget_chars".to_owned());
            }
            if lines_of(&before.template) != lines_of(&after.template) {
                changes.push("template".to_owned());
            }
        }
        (Some(_), None) | (None, Some(_)) => {
            for field in [
                "source_kind",
                "required",
                "selector",
                "budget_chars",
                "template",
            ] {
                changes.push(field.to_owned());
            }
        }
    }
    let status = match (&before, &after) {
        (None, Some(_)) => "added",
        (Some(_), None) => "removed",
        (Some(_), Some(_)) if changes.is_empty() => "unchanged",
        (Some(_), Some(_)) => "changed",
        (None, None) => "unchanged",
    };
    let template_diff = match (&before, &after) {
        (Some(before), Some(after)) if lines_of(&before.template) == lines_of(&after.template) => {
            Vec::new()
        }
        (Some(before), Some(after)) => diff_lines(&before.template, &after.template),
        (Some(before), None) => diff_lines(&before.template, ""),
        (None, Some(after)) => diff_lines("", &after.template),
        (None, None) => Vec::new(),
    };
    SectionDiff {
        position,
        status: status.to_owned(),
        changes,
        before,
        after,
        template_diff,
    }
}

/// A small longest-common-subsequence line diff.
pub fn diff_lines(before: &str, after: &str) -> Vec<LineDiff> {
    let left = lines_of(before);
    let right = lines_of(after);
    let (n, m) = (left.len(), right.len());
    let mut lcs = vec![vec![0u32; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            lcs[i][j] = if left[i] == right[j] {
                lcs[i + 1][j + 1] + 1
            } else {
                lcs[i + 1][j].max(lcs[i][j + 1])
            };
        }
    }
    let mut out = Vec::new();
    let (mut i, mut j) = (0usize, 0usize);
    while i < n && j < m {
        if left[i] == right[j] {
            out.push(LineDiff {
                op: "unchanged".to_owned(),
                text: left[i].to_owned(),
            });
            i += 1;
            j += 1;
        } else if lcs[i + 1][j] >= lcs[i][j + 1] {
            out.push(LineDiff {
                op: "removed".to_owned(),
                text: left[i].to_owned(),
            });
            i += 1;
        } else {
            out.push(LineDiff {
                op: "added".to_owned(),
                text: right[j].to_owned(),
            });
            j += 1;
        }
    }
    while i < n {
        out.push(LineDiff {
            op: "removed".to_owned(),
            text: left[i].to_owned(),
        });
        i += 1;
    }
    while j < m {
        out.push(LineDiff {
            op: "added".to_owned(),
            text: right[j].to_owned(),
        });
        j += 1;
    }
    out
}

fn lines_of(text: &str) -> Vec<&str> {
    if text.is_empty() {
        Vec::new()
    } else {
        // Split on '\n' only: `.lines()` would also strip a '\r' before '\n', making a
        // CRLF-vs-LF template change diff empty. A single trailing '\n' terminates the last line
        // rather than starting an empty one, so "a\n" and "a" are the same single line.
        text.strip_suffix('\n')
            .unwrap_or(text)
            .split('\n')
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prompt::PromptSource;
    use serde_json::json;

    fn section(
        position: i32,
        source: PromptSource,
        required: bool,
        template: &str,
        selector: Value,
        budget_chars: Option<u32>,
    ) -> PromptSection {
        PromptSection {
            position,
            source,
            required,
            template: template.to_owned(),
            selector,
            budget_chars,
        }
    }

    fn definition(
        version: i32,
        title: &str,
        budget_chars: Option<u32>,
        sections: Vec<PromptSection>,
    ) -> PromptDefinition {
        PromptDefinition {
            key: "agent".to_owned(),
            version,
            title: title.to_owned(),
            sections,
            budget_chars,
        }
    }

    #[test]
    fn sections_are_matched_by_position_and_every_field_is_named() {
        let before = definition(
            1,
            "Agent",
            None,
            vec![
                section(
                    1,
                    PromptSource::System,
                    true,
                    "line one\nline two",
                    json!({}),
                    None,
                ),
                section(
                    2,
                    PromptSource::Memory,
                    false,
                    "",
                    json!({"limit": 4}),
                    None,
                ),
                section(3, PromptSource::Role, false, "", json!({}), None),
                section(4, PromptSource::System, true, "removed", json!({}), None),
            ],
        );
        let after = definition(
            2,
            "Agent v2",
            Some(4096),
            vec![
                section(
                    1,
                    PromptSource::System,
                    false,
                    "line one\nline three",
                    json!({}),
                    Some(100),
                ),
                section(
                    2,
                    PromptSource::Memory,
                    false,
                    "",
                    json!({"limit": 4}),
                    None,
                ),
                section(
                    3,
                    PromptSource::Knowledge,
                    false,
                    "",
                    json!({"query": "x"}),
                    None,
                ),
                section(5, PromptSource::System, true, "added", json!({}), None),
            ],
        );

        let diff = diff_definitions(&before, &after);
        assert_eq!(diff.from_version, 1);
        assert_eq!(diff.to_version, 2);
        assert_eq!(diff.changes, vec!["title", "budget_chars"]);
        assert_eq!(diff.title_before, "Agent");
        assert_eq!(diff.title_after, "Agent v2");
        assert_eq!(diff.budget_chars_before, None);
        assert_eq!(diff.budget_chars_after, Some(4096));

        let by_position = |position: i32| {
            diff.sections
                .iter()
                .find(|section| section.position == position)
                .unwrap_or_else(|| panic!("position {position} in {:?}", diff.sections))
        };
        assert_eq!(by_position(1).status, "changed");
        assert_eq!(
            by_position(1).changes,
            vec!["required", "budget_chars", "template"]
        );
        assert_eq!(by_position(2).status, "unchanged");
        assert!(by_position(2).changes.is_empty());
        assert!(by_position(2).template_diff.is_empty());
        assert_eq!(by_position(3).status, "changed");
        assert_eq!(by_position(3).changes, vec!["source_kind", "selector"]);
        assert_eq!(by_position(4).status, "removed");
        assert!(by_position(4).after.is_none());
        assert_eq!(by_position(5).status, "added");
        assert!(by_position(5).before.is_none());
    }

    #[test]
    fn a_changed_template_carries_a_line_diff_and_the_same_selector_is_unchanged() {
        let before = definition(
            1,
            "Agent",
            None,
            vec![section(
                1,
                PromptSource::Knowledge,
                false,
                "",
                json!({"query": "a", "top_k": 4}),
                None,
            )],
        );
        let after = definition(
            2,
            "Agent",
            None,
            vec![section(
                1,
                PromptSource::Knowledge,
                false,
                "",
                json!({"query": "a", "top_k": 4}),
                None,
            )],
        );
        let diff = diff_definitions(&before, &after);
        assert!(diff.changes.is_empty());
        assert_eq!(diff.sections[0].status, "unchanged");
        assert!(diff.sections[0].changes.is_empty());

        let lines = diff_lines("a\nb\nc", "a\nx\nc");
        assert_eq!(
            lines
                .iter()
                .map(|line| (line.op.as_str(), line.text.as_str()))
                .collect::<Vec<_>>(),
            vec![
                ("unchanged", "a"),
                ("removed", "b"),
                ("added", "x"),
                ("unchanged", "c"),
            ]
        );
    }

    #[test]
    fn a_trailing_newline_does_not_emit_a_phantom_empty_line() {
        // The line list drops the terminating newline, so a trailing newline adds no empty
        // line; the unchanged lines remain in the LCS diff.
        for (left, right, expected) in [
            ("a\n", "a", vec!["a"]),
            ("a", "a\n", vec!["a"]),
            ("a\nb\n", "a\nb", vec!["a", "b"]),
        ] {
            let lines = diff_lines(left, right);
            assert!(
                lines.iter().all(|line| line.op == "unchanged"),
                "{left:?} vs {right:?}: {lines:?}"
            );
            assert_eq!(
                lines
                    .iter()
                    .map(|line| line.text.as_str())
                    .collect::<Vec<_>>(),
                expected,
                "{left:?} vs {right:?}"
            );
        }
        assert!(diff_lines("", "").is_empty());
        assert_eq!(
            diff_lines("a\nb\n", "a\nc\n")
                .iter()
                .map(|line| (line.op.as_str(), line.text.as_str()))
                .collect::<Vec<_>>(),
            vec![("unchanged", "a"), ("removed", "b"), ("added", "c"),]
        );
    }

    #[test]
    fn a_trailing_newline_only_template_change_is_unchanged() {
        let before = definition(
            1,
            "Agent",
            None,
            vec![section(
                1,
                PromptSource::System,
                true,
                "line one\n",
                json!({}),
                None,
            )],
        );
        let after = definition(
            2,
            "Agent",
            None,
            vec![section(
                1,
                PromptSource::System,
                true,
                "line one",
                json!({}),
                None,
            )],
        );
        let diff = diff_definitions(&before, &after);
        assert_eq!(diff.sections[0].status, "unchanged");
        assert!(diff.sections[0].changes.is_empty());
        assert!(diff.sections[0].template_diff.is_empty());
    }

    #[test]
    fn crlf_and_lf_line_endings_are_a_real_diff() {
        let lines = diff_lines("a\r\nb", "a\nb");
        assert_eq!(
            lines
                .iter()
                .map(|line| (line.op.as_str(), line.text.as_str()))
                .collect::<Vec<_>>(),
            vec![("removed", "a\r"), ("added", "a"), ("unchanged", "b")],
            "the carriage return is preserved, so CRLF vs LF is a changed line"
        );
        assert!(!diff_lines("a\r\nb\r\n", "a\nb\n").is_empty());
        assert!(
            diff_lines("a\n", "a")
                .iter()
                .all(|line| line.op == "unchanged")
        );
        assert!(lines_of("").is_empty());
    }
}
