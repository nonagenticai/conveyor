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

/// The work packages `body` names as its own, in the order it names them.
pub fn named_work_packages(body: &str) -> Vec<Uuid> {
    let mut ids: Vec<Uuid> = Vec::new();
    let mut listed: Vec<Uuid> = Vec::new();
    let mut section = String::new();
    // The table that counts is over, or the section is void.
    let mut closed = false;
    let mut rows = false;
    let mut fence: Option<&str> = None;
    let mut comment = false;
    let mut column = Column::Unread;
    let mut lines = body.split('\n');
    while let Some(raw) = lines.next() {
        let line = raw.trim();
        let mut text = !line.is_empty();
        let mut row: Option<String> = None;
        if comment {
            comment = !raw.contains("-->");
            text = false;
        } else if let Some(open) = fence {
            if line.starts_with(open) && line.trim_start_matches(&open[..1]).is_empty() {
                fence = None;
            }
        } else if raw.starts_with("    ") || raw.starts_with('\t') {
            // Indented code: text, never a row.
        } else if line.starts_with("<!--") {
            comment = !raw.contains("-->");
            text = false;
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
                ids.append(&mut listed);
                section = if level == 2 {
                    title.trim_matches(['#', ' ']).to_lowercase()
                } else {
                    String::new()
                };
                closed = false;
                rows = false;
                column = Column::Unread;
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
            ("programme", Some(cells)) if !closed => {
                rows = true;
                if let [key, value] = cells.as_slice()
                    && ROW_KEYS.contains(&bare(key).to_lowercase().as_str())
                {
                    listed.append(&mut listed_ids(value));
                }
            }
            ("work package" | "work packages", None) => {
                column = Column::Unread;
                if text {
                    closed = true;
                    listed.clear();
                }
            }
            ("work package" | "work packages", Some(cells)) if !closed => match column {
                Column::Unread => column = id_column(&cells).map_or(Column::Absent, Column::At),
                Column::Absent => {}
                Column::At(index) => listed.extend(
                    cells
                        .get(index)
                        .map(|cell| without_label(bare(cell)))
                        .filter(|id| id.len() == ID_LENGTH)
                        .and_then(parse_id),
                ),
            },
            _ => {}
        }
    }
    ids.append(&mut listed);
    let mut seen = HashSet::new();
    ids.retain(|id| seen.insert(*id));
    ids
}

/// The column of a table under `## Work packages` that holds the ids.
#[derive(Clone, Copy)]
enum Column {
    /// The next row is the table's heading row.
    Unread,
    Absent,
    At(usize),
}

/// The one column whose heading says that it holds the ids.
fn id_column(cells: &[&str]) -> Option<usize> {
    let names: Vec<String> = cells.iter().map(|cell| bare(cell).to_lowercase()).collect();
    for headings in ID_COLUMNS {
        let mut found = names
            .iter()
            .enumerate()
            .filter(|(_, name)| headings.contains(&name.as_str()))
            .map(|(index, _)| index);
        if let Some(index) = found.next() {
            return found.next().is_none().then_some(index);
        }
    }
    None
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

/// The full ids of a cell that holds nothing else; a cell with other text names none.
fn listed_ids(cell: &str) -> Vec<Uuid> {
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
    if rest.trim_matches(['`', '*', ',', ';', '.', ' ']).is_empty() {
        ids
    } else {
        Vec::new()
    }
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
    }

    /// The CI check answers the same cases in `scripts/ci/tests/work_package_lineage.sh`.
    #[test]
    fn a_body_names_only_the_work_packages_it_states_as_its_own() {
        let cases: Vec<Case> = serde_json::from_str(include_str!(
            "../../../scripts/ci/tests/fixtures/work_package_identity.json"
        ))
        .expect("the shared cases");
        assert!(cases.len() > 10);
        for Case { case, body, names } in cases {
            assert_eq!(named_work_packages(&body), names, "{case}");
        }
    }
}
