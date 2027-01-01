//! What a project's published closure reviews record: the one reading of their open items.
//!
//! The close gate (`crates/actions/src/programme.rs`) and the FULLY DONE rule for a prerequisite
//! ([`crate::tranche_exit::project_fully_done_tx`]) both ask [`closure_reviews_gap`], so a review
//! that refuses a close also refuses the start of the work that waits on it (anchors #4725, #4677).

use chrono::{DateTime, Utc};
use uuid::Uuid;

/// A published closure review as the store reads it: id, title, body, publication time.
pub type PublishedReview = (Uuid, String, String, DateTime<Utc>);

/// Why a project's closure reviews do not record a closure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClosureReviewGap {
    /// The project was reopened and no review was published at or after that instant.
    Stale {
        /// When the project was reopened.
        reopened_at: DateTime<Utc>,
    },
    /// A counted review has no `## Open items` section.
    NoSection {
        /// The review's title.
        title: String,
    },
    /// A counted review lists an item that no later review proves resolved.
    OpenItem {
        /// The review's title.
        title: String,
        /// The first unresolved item.
        item: String,
    },
}

/// The first gap in the closure reviews that count: every one published at or after `since` (the
/// reopening, when there was one). An earlier item stops counting only when a later counted review
/// names it resolved, with proof. No review at all is no gap here; whether one is required is the
/// caller's rule.
pub fn closure_reviews_gap(
    reviews: &[PublishedReview],
    since: Option<DateTime<Utc>>,
) -> Option<ClosureReviewGap> {
    let counted: Vec<&PublishedReview> = reviews
        .iter()
        .filter(|review| since.is_none_or(|at| review.3 >= at))
        .collect();
    if let Some(reopened_at) = since
        && counted.is_empty()
    {
        return Some(ClosureReviewGap::Stale { reopened_at });
    }
    for (_, title, body, published_at) in &counted {
        let Some(items) = closure_review_open_items(body) else {
            return Some(ClosureReviewGap::NoSection {
                title: title.clone(),
            });
        };
        if closure_review_items_are_none(&items) {
            continue;
        }
        let unresolved = items.into_iter().find(|item| {
            !counted.iter().any(|later| {
                later.3 > *published_at && closure_review_resolves_item(&later.2, item)
            })
        });
        if let Some(item) = unresolved {
            return Some(ClosureReviewGap::OpenItem {
                title: title.clone(),
                item,
            });
        }
    }
    None
}

/// An item's own words: without its list marker and outer punctuation.
pub fn open_item_text(item: &str) -> &str {
    strip_list_marker(item)
        .unwrap_or(item)
        .trim_matches(is_outer_punctuation)
}

/// What an open-items section with nothing in it records: not a statement that none remains.
const EMPTY_OPEN_ITEMS: &str = "the 'Open items' section is empty; it must state that none remains";

/// The open items of every `## Open items` section of a closure review; `None` when no such
/// section exists.
///
/// Strict structure (Part 3 ruling 2026-12-31):
///
/// * a level-two heading that begins `Open items`, with or without a number before it, opens a
///   section, whatever the heading adds; every such section is read and its items concatenated;
/// * a section ends at the next level-one or level-two heading;
/// * inside a section every line that is non-empty after trim is an item — HTML comment lines
///   (`<!-- ...`) and level-three subheading lines (`### ...`) included — and a text wrapped over
///   several lines is one (see [`logical_lines`]);
/// * a section that states none (see [`closure_review_items_are_none`]) adds no item, and the
///   statement itself is returned when no section adds one; an empty section states nothing and
///   is an item;
/// * a heading that also names a discharge record (`Open items of the ... review — discharged`)
///   lists earlier items: only the entries it does not prove discharged are items.
pub fn closure_review_open_items(body: &str) -> Option<Vec<String>> {
    let mut sections: Vec<(OpenItemsHeading, Vec<String>)> = Vec::new();
    let mut reading = false;
    for line in body.lines() {
        let trimmed = line.trim();
        if let Some((level, text)) = markdown_heading(trimmed).filter(|(level, _)| *level <= 2) {
            let kind = if level == 2 {
                open_items_heading_kind(text)
            } else {
                OpenItemsHeading::Other
            };
            reading = kind != OpenItemsHeading::Other;
            if reading {
                sections.push((kind, Vec::new()));
            }
            continue;
        }
        if reading && let Some((_, lines)) = sections.last_mut() {
            lines.push(trimmed.to_owned());
        }
    }
    if sections.is_empty() {
        return None;
    }
    let mut statement = None;
    let mut items = Vec::new();
    for (kind, lines) in sections {
        let lines = logical_lines(&lines);
        if lines.is_empty() {
            items.push(EMPTY_OPEN_ITEMS.to_owned());
        } else if closure_review_items_are_none(&lines) {
            statement = lines.into_iter().next();
        } else if kind == OpenItemsHeading::Discharge {
            items.extend(discharge_unresolved_items(&lines));
        } else {
            items.extend(lines);
        }
    }
    if items.is_empty() {
        items.extend(statement);
    }
    Some(items)
}

#[derive(Clone, Copy, PartialEq)]
enum OpenItemsHeading {
    Plain,
    Discharge,
    Other,
}

/// The trimmed lines of a section with each wrapped text joined into one line and blank lines
/// dropped: a line that opens no block of its own continues the list item or paragraph directly
/// above it.
fn logical_lines(lines: &[String]) -> Vec<String> {
    let mut joined: Vec<String> = Vec::new();
    let mut open_text = false;
    for line in lines {
        if line.is_empty() {
            open_text = false;
            continue;
        }
        let listed = strip_list_marker(line).is_some();
        let text = !is_block_line(line);
        if open_text
            && text
            && !listed
            && let Some(last) = joined.last_mut()
        {
            last.push(' ');
            last.push_str(line);
        } else {
            joined.push(line.clone());
        }
        open_text = text;
    }
    joined
}

/// Whether a line is a markdown block that neither continues a text nor is continued by one: a
/// heading, a table row, an HTML comment, a quotation, a code fence or a rule.
fn is_block_line(line: &str) -> bool {
    markdown_heading(line).is_some()
        || is_table_line(line)
        || ["<!--", ">", "```", "~~~"]
            .iter()
            .any(|start| line.starts_with(start))
        || (line.len() >= 3 && line.chars().all(|ch| matches!(ch, '-' | '*' | '_' | '=')))
}

/// Whether a line is a table row: it starts with a pipe, or it is no heading or list item and has
/// a pipe outside a code span.
fn is_table_line(line: &str) -> bool {
    line.starts_with('|')
        || (markdown_heading(line).is_none()
            && strip_list_marker(line).is_none()
            && line.split('`').step_by(2).any(|part| part.contains('|')))
}

/// Whether a heading's leading word only numbers it: `7`, `2b`, `A`, `iv`.
fn is_heading_number(word: &str) -> bool {
    word.starts_with(|ch: char| ch.is_ascii_digit())
        || word.len() == 1
        || word.chars().all(|ch| matches!(ch, 'i' | 'v' | 'x'))
}

fn open_items_heading_kind(heading: &str) -> OpenItemsHeading {
    let words: Vec<String> = lower_words(heading)
        .into_iter()
        .skip_while(|word| is_heading_number(word))
        .collect();
    if words.first().map(String::as_str) != Some("open")
        || words.get(1).map(String::as_str) != Some("items")
    {
        OpenItemsHeading::Other
    } else if heading_names_a_discharge(&words) {
        OpenItemsHeading::Discharge
    } else {
        OpenItemsHeading::Plain
    }
}

/// The words of a text, lower-cased, without punctuation.
fn lower_words(text: &str) -> Vec<String> {
    text.split(|ch: char| !ch.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_ascii_lowercase)
        .collect()
}

/// Words that say a thing is not settled yet.
const UNSETTLED_WORDS: [&str; 12] = [
    "not",
    "never",
    "open",
    "pending",
    "still",
    "unresolved",
    "undischarged",
    "partly",
    "partially",
    "remains",
    "remaining",
    "reopened",
];

/// Whether a heading's words name a discharge record: `discharged` or `resolved` as a whole word,
/// and nothing that takes it back (`Unresolved items`, `Items not resolved`, `To be resolved`).
/// The `open` of `Open items` names the list, not its state.
fn heading_names_a_discharge(words: &[String]) -> bool {
    words
        .iter()
        .any(|word| matches!(word.as_str(), "discharged" | "resolved"))
        && !words.iter().any(|word| {
            word == "be" || (word != "open" && UNSETTLED_WORDS.contains(&word.as_str()))
        })
}

/// A markdown heading line's level and text, or `None` when the line is not a heading.
fn markdown_heading(line: &str) -> Option<(usize, &str)> {
    let trimmed = line.trim();
    let hashes = trimmed.bytes().take_while(|byte| *byte == b'#').count();
    if hashes == 0 || hashes > 6 {
        return None;
    }
    let rest = &trimmed[hashes..];
    let text = rest.strip_prefix(' ')?;
    Some((hashes, text.trim()))
}

/// Whether the section records no open item: exactly one line that is the explicit closed-set
/// form (`None.` / `No open items.`, case-insensitive, optional trailing period). An empty list
/// is **not** a statement of none — a section that is empty or has only blank lines fails.
pub fn closure_review_items_are_none(items: &[String]) -> bool {
    match items {
        [only] => {
            let normalised = only
                .trim()
                .trim_end_matches('.')
                .trim()
                .to_ascii_lowercase();
            normalised == "none" || normalised == "no open items"
        }
        _ => false,
    }
}

struct DischargeRow {
    item: String,
    status_resolved: bool,
    has_proof: bool,
}

/// Rows of every markdown table under a discharge/resolution heading that names an item column
/// and a status column. The evidence (or carrier) column must be substantive to count as
/// proof.
fn discharge_table_rows(lines: &[String]) -> Vec<DischargeRow> {
    let mut rows = Vec::new();
    let mut header: Option<(usize, usize, Option<usize>, Option<usize>)> = None;
    for line in lines {
        let trimmed = line.trim();
        if !is_table_line(trimmed) {
            if !trimmed.is_empty() {
                header = None;
            }
            continue;
        }
        let cells = table_cells(trimmed);
        if cells.is_empty() || is_separator_row(&cells) {
            continue;
        }
        let Some((item_col, status_col, evidence_col, carrier_col)) = header else {
            let lower: Vec<String> = cells.iter().map(|cell| cell.to_ascii_lowercase()).collect();
            let item_col = lower.iter().position(|cell| cell.contains("item"));
            let status_col = lower
                .iter()
                .position(|cell| cell.contains("status") || cell.contains("state"));
            let evidence_col = lower
                .iter()
                .position(|cell| cell.contains("evidence") || cell.contains("proof"));
            let carrier_col = lower.iter().position(|cell| cell.contains("carrier"));
            if let (Some(item_col), Some(status_col)) = (item_col, status_col) {
                header = Some((item_col, status_col, evidence_col, carrier_col));
            }
            continue;
        };
        let item = cells.get(item_col).cloned().unwrap_or_default();
        let status = cells.get(status_col).cloned().unwrap_or_default();
        let proof = evidence_col
            .and_then(|index| cells.get(index))
            .or_else(|| carrier_col.and_then(|index| cells.get(index)))
            .cloned()
            .unwrap_or_default();
        rows.push(DischargeRow {
            item,
            status_resolved: status_is_resolved(&status),
            has_proof: proof_is_substantive(&proof),
        });
    }
    rows
}

fn table_cells(line: &str) -> Vec<String> {
    let mut trimmed = line.trim();
    if let Some(stripped) = trimmed.strip_prefix('|') {
        trimmed = stripped;
    }
    if let Some(stripped) = trimmed.strip_suffix('|') {
        trimmed = stripped;
    }
    trimmed
        .split('|')
        .map(|cell| cell.trim().to_owned())
        .collect()
}

fn is_separator_row(cells: &[String]) -> bool {
    !cells.is_empty()
        && cells.iter().all(|cell| {
            let cell = cell.trim();
            !cell.is_empty() && cell.chars().all(|ch| matches!(ch, '-' | ':' | ' '))
        })
}

const RESOLVED_WORDS: [&str; 6] = [
    "discharged",
    "resolved",
    "closed",
    "done",
    "complete",
    "completed",
];

/// The word a cell or a line tail leads with, lower-cased, past punctuation.
fn leading_word(text: &str) -> String {
    text.trim_start_matches(|ch: char| is_outer_punctuation(ch) || ch == '(')
        .chars()
        .take_while(|ch| ch.is_ascii_alphabetic())
        .collect::<String>()
        .to_ascii_lowercase()
}

fn status_is_resolved(status: &str) -> bool {
    RESOLVED_WORDS.contains(&leading_word(status).as_str())
        && !lower_words(status)
            .iter()
            .any(|word| UNSETTLED_WORDS.contains(&word.as_str()))
}

pub fn proof_is_substantive(cell: &str) -> bool {
    let trimmed = cell.trim();
    if trimmed.is_empty() {
        return false;
    }
    let lower = trimmed.to_ascii_lowercase();
    if matches!(
        lower.as_str(),
        "-" | "—" | "–" | "n/a" | "na" | "none" | "null" | "tbd" | "todo" | "pending"
    ) {
        return false;
    }
    trimmed.chars().any(|ch| ch.is_ascii_alphanumeric())
}

/// The entries of a discharge record that it does not prove discharged: table rows without a
/// resolved status and proof, and list lines without a stated outcome and proof. Prose beside
/// them is an entry only under a subheading that says its matter is not settled, and such a
/// subheading with nothing under it is one itself; a record with no entry at all is read line by
/// line.
fn discharge_unresolved_items(lines: &[String]) -> Vec<String> {
    let rows = discharge_table_rows(lines);
    let read_every_line =
        rows.is_empty() && !lines.iter().any(|line| strip_list_marker(line).is_some());
    let has_rows = !rows.is_empty();
    let mut open: Vec<String> = rows
        .into_iter()
        .filter(|row| !(row.status_resolved && row.has_proof) && !row.item.trim().is_empty())
        .map(|row| row.item)
        .collect();
    let entries: Vec<&String> = if read_every_line {
        lines.iter().filter(|line| !is_table_line(line)).collect()
    } else {
        discharge_entries(lines)
    };
    if !has_rows && entries.is_empty() {
        return vec![EMPTY_OPEN_ITEMS.to_owned()];
    }
    open.extend(
        entries
            .into_iter()
            .filter(|line| {
                !line.char_indices().any(|(at, ch)| {
                    !ch.is_alphanumeric()
                        && RESOLVED_WORDS.contains(&leading_word(&line[at..]).as_str())
                        && states_a_proved_outcome(&line[at..])
                })
            })
            .cloned(),
    );
    open
}

/// The list lines of a discharge record, the prose under an unsettled subheading unless it states
/// that none remains, and each unsettled subheading with nothing under it. A deeper heading stays
/// under the unsettled one unless it names a discharge.
fn discharge_entries(lines: &[String]) -> Vec<&String> {
    let mut entries = Vec::new();
    let mut unsettled: Option<usize> = None;
    for (at, line) in lines.iter().enumerate() {
        if let Some((level, heading)) = markdown_heading(line) {
            let words = lower_words(heading);
            if heading_names_a_discharge(&words) {
                unsettled = None;
            } else if unsettled.is_none_or(|above| level <= above) {
                unsettled = says_unsettled(&words).then_some(level);
            }
            let next = lines.get(at + 1).map(|next| markdown_heading(next));
            let nothing_under = match next {
                None => true,
                Some(Some((below, _))) => below <= level,
                Some(None) => false,
            };
            if unsettled.is_some() && nothing_under {
                entries.push(line);
            }
        } else if strip_list_marker(line).is_some()
            || (unsettled.is_some()
                && !is_table_line(line)
                && !closure_review_items_are_none(std::slice::from_ref(line)))
        {
            entries.push(line);
        }
    }
    entries
}

/// Whether a subheading's words say that its matter is not settled.
fn says_unsettled(words: &[String]) -> bool {
    words
        .iter()
        .any(|word| UNSETTLED_WORDS.contains(&word.as_str()))
}

/// Whether a **later** published closure review `later_body` names `item` as resolved, with
/// proof.
///
/// Accepted forms, under any heading that names a discharge record (see
/// [`heading_names_a_discharge`]; at any level, e.g. `### Open items of the 2026-12-21 review —
/// discharged`):
///
/// 1. a markdown table row with an item column (`item`), a status column (`status`/`state`)
///    and an evidence or carrier column (`evidence`/`proof`/`carrier`): the item cell is the
///    earlier item (equal after normalising whitespace, case, the list marker and outer
///    punctuation), the status cell starts with a resolved word (`discharged`, `resolved`,
///    `closed`, `done`, `complete`, `completed`) and the evidence (or carrier) cell is
///    substantive (`-`, `—`, `n/a`, `none` are not proof);
/// 2. a non-table line (wrapped lines joined) that begins with the whole item, followed by its outcome or evidence and
///    a proof token (see [`states_a_proved_outcome`]).
pub fn closure_review_resolves_item(later_body: &str, item: &str) -> bool {
    let wanted = normalise_open_item_text(item);
    if wanted.is_empty() {
        return false;
    }
    let mut discharge_level = None;
    let mut sections: Vec<Vec<String>> = Vec::new();
    let mut reading = false;
    for line in later_body.lines() {
        let trimmed = line.trim();
        if let Some((level, heading)) = markdown_heading(trimmed) {
            let words = lower_words(heading);
            if heading_names_a_discharge(&words) {
                discharge_level = Some(level);
                reading = true;
            } else if discharge_level.is_some_and(|open| level > open) {
                // A subheading stays in the record unless it says its items are not settled.
                reading = !says_unsettled(&words);
            } else {
                discharge_level = None;
                reading = false;
            }
            if reading {
                sections.push(Vec::new());
            }
            continue;
        }
        if reading && let Some(lines) = sections.last_mut() {
            lines.push(trimmed.to_owned());
        }
    }
    sections
        .iter()
        .any(|lines| discharge_section_resolves(&logical_lines(lines), &wanted))
}

fn discharge_section_resolves(lines: &[String], wanted: &str) -> bool {
    discharge_table_rows(lines).iter().any(|row| {
        row.status_resolved && row.has_proof && normalise_open_item_text(&row.item) == wanted
    }) || lines
        .iter()
        .filter(|line| !is_table_line(line))
        .any(|line| discharge_line_resolves(line, wanted))
}

/// Whether a line begins with the whole of `wanted` and then states its proved outcome.
fn discharge_line_resolves(line: &str, wanted: &str) -> bool {
    let text = line
        .to_ascii_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let text = strip_list_marker(&text).unwrap_or(&text);
    text.trim_start_matches(is_outer_punctuation)
        .strip_prefix(wanted)
        .is_some_and(|rest| {
            rest.chars().next().is_some_and(|ch| !ch.is_alphanumeric())
                && states_a_proved_outcome(rest)
        })
}

/// Whether the text after an item states its outcome or evidence with proof: it leads with a
/// resolved word, an evidence word (`see`, `evidence`, `proof`, `by`, `per`) or the proof itself,
/// says nothing unsettled outside a code span, and carries a proof token.
fn states_a_proved_outcome(text: &str) -> bool {
    let text = text.trim_start_matches(|ch: char| is_outer_punctuation(ch) || ch == '(');
    let lower = text.to_ascii_lowercase();
    let lead = leading_word(text);
    let leads = lower.starts_with(['`', '#'])
        || RESOLVED_WORDS.contains(&lead.as_str())
        || matches!(
            lead.as_str(),
            "see" | "evidence" | "proof" | "by" | "per" | "issue" | "http" | "https"
        );
    let spoken: String = lower.split('`').step_by(2).collect::<Vec<_>>().join(" ");
    leads
        && !lower_words(&spoken)
            .iter()
            .any(|word| UNSETTLED_WORDS.contains(&word.as_str()))
        && has_proof_token(text)
}

fn is_outer_punctuation(ch: char) -> bool {
    ch.is_whitespace() || matches!(ch, '.' | ',' | ';' | ':' | '-' | '—' | '–')
}

fn normalise_open_item_text(text: &str) -> String {
    let lowered = text.to_ascii_lowercase();
    let collapsed = lowered.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed = collapsed.trim();
    let stripped = strip_list_marker(trimmed).unwrap_or(trimmed);
    stripped.trim_matches(is_outer_punctuation).to_owned()
}

fn strip_list_marker(text: &str) -> Option<&str> {
    for prefix in ["- ", "* ", "+ "] {
        if let Some(rest) = text.strip_prefix(prefix) {
            return Some(rest.trim());
        }
    }
    let digits = text.chars().take_while(|ch| ch.is_ascii_digit()).count();
    if digits > 0 {
        let rest = &text[digits..];
        if let Some(rest) = rest.strip_prefix(". ").or_else(|| rest.strip_prefix(") ")) {
            return Some(rest.trim());
        }
    }
    None
}

/// Whether a line carries a reference to evidence: a code span, a URL, `#<n>` or `issue:<n>`, a
/// file path, an identifier with letters and digits, or a run or commit id. A date is not one.
fn has_proof_token(line: &str) -> bool {
    if line.split('`').skip(1).step_by(2).any(proof_is_substantive) {
        return true;
    }
    let lower = line.to_ascii_lowercase();
    if lower.contains("http://") || lower.contains("https://") {
        return true;
    }
    if let Some(index) = lower.find("issue:")
        && lower[index + 6..]
            .chars()
            .next()
            .is_some_and(|ch| ch.is_ascii_digit())
    {
        return true;
    }
    let chars: Vec<char> = line.chars().collect();
    for pair in chars.windows(2) {
        if pair[0] == '#' && pair[1].is_ascii_digit() {
            return true;
        }
    }
    lower.split_whitespace().any(|token| {
        let token =
            token.trim_matches(|ch: char| !ch.is_ascii_alphanumeric() && ch != '-' && ch != '_');
        let letters = token.chars().any(|ch| ch.is_ascii_alphabetic());
        let digits = token.chars().any(|ch| ch.is_ascii_digit());
        (letters && digits && token.len() >= 3)
            || (letters && token.contains('/') && token.contains('.'))
            || (digits && token.len() >= 7 && token.chars().all(|ch| ch.is_ascii_hexdigit()))
    })
}

#[cfg(test)]
mod tests {
    use super::{
        EMPTY_OPEN_ITEMS, closure_review_items_are_none, closure_review_open_items,
        closure_review_resolves_item,
    };

    /// The same vectors as `scripts/ci/tests/test_claim_truth.py`.
    #[test]
    fn wrapped_numbered_and_unsettled_items_are_read() {
        let record = "## Open items of the earlier review — discharged\n\n";
        let table = "| Open item | Carrier | Status | Evidence |\n|---|---|---|---|\n\
                     | the settled item | #1 | discharged — done | `proof.json` |\n";
        let none = "\n## Open items\n\nNone.\n";
        for (body, expected) in [
            (
                format!("## 7. Open items\n\n- the leftover item\n{none}"),
                vec!["- the leftover item"],
            ),
            (
                "## Open items\n\n1. the leftover\n   item\n2. a second\n\nA paragraph\nin two \
                 lines.\n"
                    .to_owned(),
                vec![
                    "1. the leftover item",
                    "2. a second",
                    "A paragraph in two lines.",
                ],
            ),
            (
                "## Open items\n\nNone.\nThe receipt is missing.\n".to_owned(),
                vec!["None. The receipt is missing."],
            ),
            (
                format!("{record}- the settled item — closed,\n  see `proof.json`\n{none}"),
                vec!["None."],
            ),
            (
                format!(
                    "{record}- the leftover item — closed, `proof.json`,\n  still unsigned\n{none}"
                ),
                vec!["- the leftover item — closed, `proof.json`, still unsigned"],
            ),
            (
                format!("{record}{table}\n### Still open\n\nThe leftover item.\n{none}"),
                vec!["The leftover item."],
            ),
            (
                format!("{record}{table}\n### Notes\n\nThe table is complete.\n{none}"),
                vec!["None."],
            ),
            (
                format!("{record}{table}\n### Still open\n\nNone.\n{none}"),
                vec!["None."],
            ),
            (
                format!("{record}{table}\n### The receipt is still missing\n{none}"),
                vec!["### The receipt is still missing"],
            ),
            (
                format!("{record}{table}\n- the `a|b` probe is missing\n{none}"),
                vec!["- the `a|b` probe is missing"],
            ),
        ] {
            assert_eq!(
                closure_review_open_items(&body).as_deref(),
                Some(
                    expected
                        .iter()
                        .map(|item| (*item).to_owned())
                        .collect::<Vec<_>>()
                        .as_slice()
                ),
                "{body}"
            );
        }
    }

    /// A later review discharges a wrapped item by quoting it whole, on one line or wrapped.
    #[test]
    fn a_wrapped_quote_resolves_the_whole_item() {
        let item = "1. the sandbox proof has no receipt and nobody owns it";
        for (record, resolved) in [
            (
                "- the sandbox proof has no receipt\n  and nobody owns it — closed, `r.json`",
                true,
            ),
            (
                "- the sandbox proof has no receipt and nobody owns it — closed,\n  `r.json`",
                true,
            ),
            (
                "- the sandbox proof has no receipt\n\n  and nobody owns it — closed, `r.json`",
                false,
            ),
            (
                "- the sandbox proof has no receipt — closed, `r.json`",
                false,
            ),
        ] {
            assert_eq!(
                closure_review_resolves_item(&format!("### Resolved items\n\n{record}\n"), item),
                resolved,
                "{record}"
            );
        }
    }

    /// The closed set: an explicit `None.` / `No open items.` only; an empty section is not none.
    ///
    /// @verify=CLOSEGATE.1 — an empty open-items section, a comment-only section, a subheading
    /// line with content, or an item in a further `## Open items` section refuses the close.
    #[test]
    fn a_closure_review_open_items_section_needs_an_explicit_none() {
        for item in ["None.", "none", "No open items.", "no open items."] {
            let body = format!("## Open items\n\n{item}\n\n## Decision\n\nClose.\n");
            let items = closure_review_open_items(&body).expect("the section is present");
            assert!(
                closure_review_items_are_none(&items),
                "{item:?} must read as no open item"
            );
        }
        for body in [
            "## Open items\n\n## Decision\n\nClose.\n",
            "## Open items\n\n   \n\n## Decision\n\nClose.\n",
            "## Open items\n\n<!-- owner: PM -->\n\n## Decision\n\nClose.\n",
            "## Open items\n\n### Follow-up on the receipt\n\n## Decision\n\nClose.\n",
            "## Open items\n\nNone.\n\n## Decision\n\nClose.\n\n## Open items\n\n\
             1. a later item\n\n## Notes\n\nEnd.\n",
        ] {
            let items = closure_review_open_items(body).expect("the section is present");
            assert!(
                !closure_review_items_are_none(&items),
                "{body:?} must not read as no open item: {items:?}"
            );
        }
    }

    #[test]
    fn a_closure_review_open_items_section_is_extracted_until_the_next_heading() {
        let body = "# Closure review\n\n## Open items\n\n<!-- owner: PM -->\n\n1. the sandbox \
                    proof has no receipt\n2. the seed row is stale\n\n## Decision\n\nClose.\n";
        let items = closure_review_open_items(body).expect("the section is present");
        assert_eq!(
            items,
            vec![
                "<!-- owner: PM -->".to_owned(),
                "1. the sandbox proof has no receipt".to_owned(),
                "2. the seed row is stale".to_owned()
            ]
        );
        assert!(!closure_review_items_are_none(&items));
    }

    /// Every `## Open items` section is read, not only the first: a later section's item is
    /// still an open item.
    #[test]
    fn every_open_items_section_is_read() {
        let body = "# Closure review\n\n## Open items\n\nNone.\n\n## Decision\n\nClose.\n\n\
                    ## Open items\n\n1. the leftover item\n\n## Notes\n\nEnd.\n";
        let items = closure_review_open_items(body).expect("a section exists");
        assert!(
            !closure_review_items_are_none(&items),
            "the second section is open: {items:?}"
        );
        assert!(
            items.iter().any(|item| item.contains("the leftover item")),
            "the second section's item is read: {items:?}"
        );
    }

    /// A subheading line inside the section carries content and is an open item.
    #[test]
    fn an_item_in_a_subheading_is_open() {
        let body = "## Open items\n\n### The receipt is still missing\n\n## Decision\n\nClose.\n";
        let items = closure_review_open_items(body).expect("the section is present");
        assert!(
            items
                .iter()
                .any(|item| item == "### The receipt is still missing")
        );
        assert!(!closure_review_items_are_none(&items));
    }

    /// The standard's skeleton lesson ("what remains … `none` when nothing does") is authoring
    /// guidance, not a statement that nothing remains; an unfinished review is open. A review with
    /// no section cannot certify "none", so the parser reports it as absent.
    #[test]
    fn the_authoring_placeholder_is_open_and_a_mixed_section_is_open() {
        let placeholder = "## Open items\n\nWhat remains, with an owner and a next step; `none` \
                           when nothing does.\n\n## Decision\n\nClose.\n";
        assert!(!closure_review_items_are_none(
            &closure_review_open_items(placeholder).expect("the section is present")
        ));
        let mixed = "## Open items\n\nNone.\n\n1. one leftover\n\n## Decision\n\nClose.\n";
        assert!(!closure_review_items_are_none(
            &closure_review_open_items(mixed).expect("the section is present")
        ));
        assert!(closure_review_open_items("# Closure review\n\n## Decision\n\nClose.\n").is_none());
    }

    /// The accepted resolution forms: a discharged table row with a carrier and evidence, or a
    /// line under a discharge heading naming the item with a proof token.
    #[test]
    fn a_later_review_resolves_an_item_by_table_or_line_with_proof() {
        let table = "## Evidence\n\n### Open items of the earlier review — discharged\n\n\
                     | Open item | Carrier | Status | Evidence |\n|---|---|---|---|\n\
                     | the sandbox proof has no receipt | #4321 (CLOSED) | discharged — done | `docs/receipt.json` |\n";
        assert!(closure_review_resolves_item(
            table,
            "1. the sandbox proof has no receipt"
        ));
        let no_evidence = "### Open items — discharged\n\n\
                            | Open item | Carrier | Status | Evidence |\n|---|---|---|---|\n\
                            | the sandbox proof has no receipt | #4321 | discharged | - |\n";
        assert!(!closure_review_resolves_item(
            no_evidence,
            "1. the sandbox proof has no receipt"
        ));
        let open_status = "### Open items — discharged\n\n\
                           | Open item | Status | Evidence |\n|---|---|---|\n\
                           | the sandbox proof has no receipt | open | `docs/receipt.json` |\n";
        assert!(!closure_review_resolves_item(
            open_status,
            "1. the sandbox proof has no receipt"
        ));
        let other_item = "### Open items — discharged\n\n\
                          | Open item | Status | Evidence |\n|---|---|---|\n\
                          | a different item | discharged | `docs/receipt.json` |\n";
        assert!(!closure_review_resolves_item(
            other_item,
            "1. the sandbox proof has no receipt"
        ));
        let line = "### Resolved items\n\n\
                    - the sandbox proof has no receipt — see `docs/receipt.json`\n";
        assert!(closure_review_resolves_item(
            line,
            "1. the sandbox proof has no receipt"
        ));
        let line_no_proof = "### Resolved items\n\n\
                             - the sandbox proof has no receipt — closed\n";
        assert!(!closure_review_resolves_item(
            line_no_proof,
            "1. the sandbox proof has no receipt"
        ));
        assert!(!closure_review_resolves_item(
            "## Open items\n\nNone.\n",
            "1. the sandbox proof has no receipt"
        ));
    }

    /// CLOSEGATE.12 — an earlier item is discharged only by an entry that names the whole item,
    /// states its outcome and cites its evidence.
    #[test]
    fn a_discharge_names_the_whole_item_its_outcome_and_its_evidence() {
        let item = "1. the sandbox proof has no receipt";
        for (record, expected) in [
            (
                "### Resolved items\n\n- the sandbox proof has no receipt — closed, `r.json`",
                true,
            ),
            (
                "### Resolved items\n\n#### Detail\n\n- the sandbox proof has no receipt: see #12",
                true,
            ),
            (
                "### Resolved items\n\n- the sandbox proof has no receipt — still open, see `r.json`",
                false,
            ),
            (
                "### Resolved items\n\n- the sandbox proof has no receipt or owner — see `r.json`",
                false,
            ),
            (
                "### Resolved items\n\n- the sandbox proof — closed, `r.json`",
                false,
            ),
            (
                "### Resolved items\n\n- the sandbox proof has no receipt — closed 2026-12-30",
                false,
            ),
            (
                "### Items not resolved\n\n- the sandbox proof has no receipt — closed, `r.json`",
                false,
            ),
            (
                "### Resolved items\n\n| Item | Status | Evidence |\n|---|---|---|\n\
                 | the sandbox proof has no receipt | resolved: not yet | `r.json` |",
                false,
            ),
        ] {
            assert_eq!(
                closure_review_resolves_item(record, item),
                expected,
                "{record}"
            );
        }
    }

    /// CLOSEGATE.1 — every section whose heading begins `Open items` is read, and a section
    /// that states none adds nothing to the others.
    #[test]
    fn a_suffixed_or_empty_open_items_section_is_read() {
        for (body, expected) in [
            (
                "## Open items\n\nNone.\n\n## Open items\n\nNone.\n",
                vec!["None."],
            ),
            (
                "## Open items (tranche 2)\n\n1. later\n\n## Open items\n\nNone.\n",
                vec!["1. later"],
            ),
            (
                "## Open items — unresolved\n\n- later\n\n## Open items\n\nNone.\n",
                vec!["- later"],
            ),
            (
                "## Open items — discharged\n\n- first — closed, `r.json`\n- later — see `r.json`\n",
                vec!["- later — see `r.json`"],
            ),
            (
                "## Open items\n\n## Decision\n\nClose.\n",
                vec![EMPTY_OPEN_ITEMS],
            ),
        ] {
            assert_eq!(
                closure_review_open_items(body).expect("the section is present"),
                expected,
                "{body}"
            );
        }
    }
}
