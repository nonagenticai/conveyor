//! Which work packages a pull-request body names (ADR 0043).
//!
//! The first eight characters of a work package's id, which its branch carries, are shared by
//! work packages made within about a minute of each other. Only the full id identifies one, and
//! only where the body states it as its own:
//!
//! - `## Programme`: a `Work package` row that holds only ids, in the table directly under the
//!   heading;
//! - `## Work packages`: the id column of its tables, when the section holds nothing but tables.
//!   Text there, before or after, can say that the packages are not delivered, so it voids the
//!   section.
//!
//! An id in running text, a quote, a code block or a comment is a mention: a dependency, a
//! follow-up, an example. The CI check applies the same rule
//! (`scripts/ci/work_package_lineage.py`, `named_work_packages`), and both are tested on
//! `scripts/ci/tests/fixtures/work_package_identity.json`.

use std::collections::HashSet;

use uuid::Uuid;

const ID_LENGTH: usize = 36;
const ROW_KEYS: [&str; 4] = ["work package", "work packages", "work_package", "wp"];
/// The headings of an id column. The second group counts only when the first is absent, because a
/// `Work package` column beside a `Node` column holds the title.
const ID_COLUMNS: [&[&str]; 2] = [
    &[
        "node",
        "node id",
        "wbs node",
        "wbs node id",
        "work package id",
        "work package node id",
    ],
    &[
        "work package",
        "work packages",
        "work_package",
        "wp",
        "id",
        "uuid",
    ],
];

/// The work packages a pull-request body speaks of as its own.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WorkPackagesOfBody {
    /// Named by the rule above, in the order of the body.
    pub named: Vec<Uuid>,
    /// Listed in such a place without meeting the rule: a voided section, a cell with more text,
    /// two id columns, a longer heading or one of another level. The pull request may well deliver
    /// them, so an open one keeps blocking them.
    pub unclear: Vec<Uuid>,
}

/// The work packages `body` names as its own, in the order it names them.
pub fn named_work_packages(body: &str) -> Vec<Uuid> {
    read_work_packages(body).named
}

/// The work packages `body` names, and those it lists without naming them clearly.
pub fn read_work_packages(body: &str) -> WorkPackagesOfBody {
    let mut named: Vec<Uuid> = Vec::new();
    let mut unclear: Vec<Uuid> = Vec::new();
    let mut listed: Vec<Uuid> = Vec::new();
    let mut section = String::new();
    // The table that counts is over, or the section is void.
    let mut closed = false;
    let mut rows = false;
    let mut fence: Option<&str> = None;
    let mut comment = false;
    // The id columns of the table being read; `None` before its heading row.
    let mut columns: Option<Vec<usize>> = None;
    let mut lines = body.split('\n');
    while let Some(raw) = lines.next() {
        let line = raw.trim();
        let indented = raw.starts_with("    ") || raw.starts_with('\t');
        let mut text = !line.is_empty();
        let mut row: Option<String> = None;
        if comment || (line.starts_with("<!--") && fence.is_none() && !indented) {
            // What follows a comment on its last line is text, never a row.
            comment = true;
            text = false;
            if let Some((_, after)) = line.split_once("-->") {
                let visible;
                (visible, comment) = without_comments(after, &mut lines.clone());
                text = !visible.is_empty();
            }
        } else if let Some(open) = fence {
            if line.starts_with(open) && line.trim_start_matches(&open[..1]).is_empty() {
                fence = None;
            }
        } else if indented {
            // Indented code: text, never a row.
        } else if line.starts_with("~~~")
            || (line.starts_with("```") && !line.trim_start_matches('`').contains('`'))
        {
            let rest = line.trim_start_matches(&line[..1]);
            fence = Some(&line[..line.len() - rest.len()]);
        } else {
            let visible;
            (visible, comment) = without_comments(line, &mut lines.clone());
            text = !visible.is_empty();
            let title = visible.trim_start_matches('#');
            let level = visible.len() - title.len();
            if (1..=6).contains(&level) && title.starts_with(' ') {
                named.append(&mut listed);
                let title = title.trim_matches(['#', ' ']).to_lowercase();
                let name = title.split(" (").next().unwrap_or_default();
                closed = level != 2 || name != title;
                section = name.to_owned();
                rows = false;
                columns = None;
                continue;
            }
            row = visible
                .strip_prefix('|')
                .and_then(|rest| rest.strip_suffix('|'))
                .map(|cells| cells.replace("\\|", " "));
        }
        let cells: Option<Vec<&str>> = row
            .as_deref()
            .map(|row| row.split('|').map(str::trim).collect());
        match (section.as_str(), cells) {
            ("programme", None) => closed = closed || text || rows,
            ("programme", Some(cells)) => {
                rows = true;
                if let [key, value] = cells.as_slice()
                    && ROW_KEYS.contains(&bare(key).to_lowercase().as_str())
                {
                    let (mut found, alone) = leading_ids(value);
                    if alone && !closed {
                        listed.append(&mut found);
                    } else {
                        unclear.append(&mut found);
                    }
                }
            }
            ("work package" | "work packages", None) => {
                columns = None;
                if text {
                    closed = true;
                    unclear.append(&mut listed);
                }
            }
            ("work package" | "work packages", Some(cells)) => match columns.as_deref() {
                None => columns = Some(id_columns(&cells)),
                Some(at) => {
                    let found = at
                        .iter()
                        .filter_map(|index| cells.get(*index))
                        .map(|cell| without_label(bare(cell)))
                        .filter(|id| id.len() == ID_LENGTH)
                        .filter_map(parse_id);
                    if at.len() == 1 && !closed {
                        listed.extend(found);
                    } else {
                        unclear.extend(found);
                    }
                }
            },
            _ => {}
        }
    }
    named.append(&mut listed);
    let mut seen = HashSet::new();
    named.retain(|id| seen.insert(*id));
    unclear.retain(|id| seen.insert(*id));
    WorkPackagesOfBody { named, unclear }
}

/// The columns whose heading says that they hold ids. Only a single one is clear.
fn id_columns(cells: &[&str]) -> Vec<usize> {
    let names: Vec<String> = cells.iter().map(|cell| bare(cell).to_lowercase()).collect();
    ID_COLUMNS
        .iter()
        .map(|headings| {
            names
                .iter()
                .enumerate()
                .filter(|(_, name)| headings.contains(&name.as_str()))
                .map(|(index, _)| index)
                .collect::<Vec<usize>>()
        })
        .find(|found| !found.is_empty())
        .unwrap_or_default()
}

/// The line without its comments, and whether the last one continues on the next line. `<!--`
/// inside a code span, or never closed, is text.
fn without_comments<'a>(line: &str, later: &mut impl Iterator<Item = &'a str>) -> (String, bool) {
    let mut line = line.to_owned();
    let mut from = 0;
    while let Some(start) = line[from..].find("<!--").map(|at| from + at) {
        if line[..start].matches('`').count() % 2 == 1 {
            from = start + 4;
            continue;
        }
        let Some(end) = line[start + 4..].find("-->").map(|at| start + 4 + at) else {
            if later.any(|row| row.contains("-->")) {
                return (line[..start].trim().to_owned(), true);
            }
            break;
        };
        line.replace_range(start..end + 3, "");
        from = start;
    }
    (line.trim().to_owned(), false)
}

/// The full ids a cell starts with, and whether it holds nothing else.
fn leading_ids(cell: &str) -> (Vec<Uuid>, bool) {
    let mut ids = Vec::new();
    let mut rest = cell;
    loop {
        let parsed = without_label(without_separators(rest))
            .split_at_checked(ID_LENGTH)
            .and_then(|(id, after)| parse_id(id).map(|id| (id, after)))
            .filter(|(_, after)| {
                !after
                    .chars()
                    .next()
                    .is_some_and(|ch| ch.is_alphanumeric() || matches!(ch, '_' | '-'))
            });
        let Some((id, after)) = parsed else {
            break;
        };
        ids.push(id);
        rest = after;
    }
    let alone = rest.trim_matches(['`', '*', ',', ';', '.', ' ']).is_empty();
    (ids, alone)
}

/// The text after what may stand before an id or between two: marks, `<br>` and `and`.
fn without_separators(text: &str) -> &str {
    let mut rest = text;
    loop {
        let next = rest.trim_start_matches(|ch: char| ch.is_whitespace() || "`*,;+&".contains(ch));
        let word = ["<br>", "<br/>", "<br />", "and"].iter().find(|word| {
            next.get(..word.len())
                .is_some_and(|start| start.eq_ignore_ascii_case(word))
        });
        let after = word.map_or(next, |word| &next[word.len()..]);
        let attached = word == Some(&"and")
            && after
                .chars()
                .next()
                .is_some_and(|ch| ch.is_alphanumeric() || ch == '_');
        if word.is_none() || attached {
            return next;
        }
        rest = after;
    }
}

/// A hyphenated id; `Uuid` alone also reads other spellings of the same length.
fn parse_id(text: &str) -> Option<Uuid> {
    let hyphenated = [8, 13, 18, 23]
        .iter()
        .all(|index| text.as_bytes().get(*index) == Some(&b'-'));
    hyphenated.then(|| Uuid::parse_str(text).ok()).flatten()
}

fn bare(cell: &str) -> &str {
    cell.trim_matches(['*', '`', ' '])
}

fn without_label(text: &str) -> &str {
    match text.split_at_checked(3) {
        Some((label, id)) if label.eq_ignore_ascii_case("wp:") => id,
        _ => text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(serde::Deserialize)]
    struct Case {
        case: String,
        body: String,
        names: Vec<Uuid>,
        #[serde(default)]
        unclear: Vec<Uuid>,
    }

    /// The CI check answers the same cases in `scripts/ci/tests/work_package_lineage.sh`.
    #[test]
    fn a_body_names_only_the_work_packages_it_states_as_its_own() {
        let cases: Vec<Case> = serde_json::from_str(include_str!(
            "../../../scripts/ci/tests/fixtures/work_package_identity.json"
        ))
        .expect("the shared cases");
        assert!(cases.len() > 10);
        for Case {
            case,
            body,
            names: named,
            unclear,
        } in cases
        {
            let expected = WorkPackagesOfBody { named, unclear };
            assert_eq!(read_work_packages(&body), expected, "{case}");
        }
    }
}
