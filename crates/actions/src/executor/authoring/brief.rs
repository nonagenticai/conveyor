//! The one message a round starts with, short enough to be sent.
//!
//! The work package and the answers people gave are never cut. The reports of earlier checks are:
//! each keeps its first error and its end, and says where a part is missing. Lengths are counted
//! as the text is sent: it is written into a JSON document, which is then one string of the
//! request, so a line break or a quotation mark takes more than one character.

use std::sync::LazyLock;

use regex::Regex;

use super::*;

/// What one round leaves of the prompt's limit for the work itself: one tool result and the call
/// that asked for it.
const WORK_ROOM: usize = 10_000;
/// The length below which the reports are not shortened any more.
pub(super) const LEAST: usize = 3_000;
/// The room a round without reports keeps free, so that a package which fits in the first round
/// also fits in a later one.
const RESERVED: usize = LEAST + 500;
/// How much of a text's first line is kept: it names the check.
const HEADING: usize = 200;

const LEFT_OUT: &str = "\n[a part of this text is left out here]\n";

static ERROR: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(
        r"(?i)##\[error\]|\w*error(?:\[|:)|\bpanicked\b|\bassert|\bexception\b|\btraceback\b|\bfatal\b|✗|✕|(?-i:\bFAIL(?:ED|URE)?\b)",
    )
    .ok()
});

/// Whether `line` states an error, and does not only count or name one.
pub(super) fn states_an_error(line: &str) -> bool {
    ERROR.as_ref().is_some_and(|error| error.is_match(line))
}

/// How many characters of the request one character of a text takes.
fn cost(c: char) -> usize {
    match c {
        '"' | '\\' => 4,
        '\n' | '\r' | '\t' | '\u{8}' | '\u{c}' => 3,
        c if c < ' ' => 7,
        _ => 1,
    }
}

fn size(text: &str) -> usize {
    text.chars().map(cost).sum()
}

/// Where the longest start of `text` ends that takes at most `room`.
fn start_of(text: &str, mut room: usize) -> usize {
    for (at, c) in text.char_indices() {
        let Some(left) = room.checked_sub(cost(c)) else {
            return at;
        };
        room = left;
    }
    text.len()
}

/// Where the longest end of `text` begins that takes at most `room`.
fn end_of(text: &str, mut room: usize) -> usize {
    for (at, c) in text.char_indices().rev() {
        let Some(left) = room.checked_sub(cost(c)) else {
            return at + c.len_utf8();
        };
        room = left;
    }
    0
}

/// `text` in at most `max` characters of the request: its first line, the part from its first
/// error and its end, with a note where something is missing.
pub(super) fn shorten(text: &str, max: usize) -> String {
    if size(text) <= max {
        return text.to_owned();
    }
    let first_line = text.find('\n').unwrap_or(text.len());
    let heading = start_of(&text[..first_line], HEADING.min(max / 4));
    let room = max.saturating_sub(size(&text[..heading]) + 2 * size(LEFT_OUT)) / 2;
    let mut line_start = 0;
    let mut error = heading;
    for line in text.split_inclusive('\n') {
        if states_an_error(line) {
            error = line_start.max(heading);
            break;
        }
        line_start += line.len();
    }
    let middle = error + start_of(&text[error..], room);
    let end = end_of(text, room).max(middle);
    let mut short = text[..heading].to_owned();
    for (from, to, gap) in [
        (error, middle, error > heading),
        (end, text.len(), end > middle),
    ] {
        if gap {
            short.push_str(LEFT_OUT);
        }
        short.push_str(&text[from..to]);
    }
    short
}

/// The most each text may take so that all of them together take at most `room`. A text that
/// needs less leaves the rest to the others.
fn share(sizes: &[usize], mut room: usize) -> usize {
    let mut sizes = sizes.to_vec();
    sizes.sort_unstable();
    for (index, size) in sizes.iter().enumerate() {
        let each = room / (sizes.len() - index);
        if *size > each {
            return each;
        }
        room -= size;
    }
    usize::MAX
}

/// The texts in an earlier run's findings that can be long: a reviewer's note, a check's log.
fn long_texts(findings: &mut Value) -> Vec<&mut String> {
    let mut texts = Vec::new();
    for (_, entries) in findings.as_object_mut().into_iter().flatten() {
        for entry in entries.as_array_mut().into_iter().flatten() {
            let text = match entry {
                Value::Object(check) => check.get_mut("log"),
                note => Some(note),
            };
            if let Some(Value::String(text)) = text {
                texts.push(text);
            }
        }
    }
    texts
}

/// What a round is told.
pub(super) struct Brief<'a> {
    pub(super) spec: &'a WorkPackageSpecRecord,
    pub(super) title: &'a str,
    pub(super) answers: &'a [Answer],
    /// What an earlier run's reviewer or checks found.
    pub(super) findings: Option<&'a Value>,
    /// What this run's last round was told.
    pub(super) feedback: &'a [String],
}

impl Brief<'_> {
    /// How much the reports take when nothing is cut.
    pub(super) fn reports(&self) -> usize {
        let mut findings = self.findings.cloned().unwrap_or_default();
        let found: usize = long_texts(&mut findings)
            .into_iter()
            .map(|text| size(text))
            .sum();
        found + self.feedback.iter().map(|text| size(text)).sum::<usize>()
    }

    /// The most the round's first prompt may take, its tools included.
    pub(super) fn limit(&self) -> usize {
        DEFAULT_MAX_PROMPT_CHARS - WORK_ROOM - RESERVED.saturating_sub(self.reports())
    }

    /// The one user message of a round: fixed instructions, then everything else as marked data,
    /// with at most `room` for the reports.
    pub(super) fn message(&self, room: usize) -> String {
        let answers: Vec<Value> = self
            .answers
            .iter()
            .map(|entry| json!({"question": entry.question, "answer": entry.answer}))
            .collect();
        let mut feedback = self.feedback.to_vec();
        let mut findings = self.findings.cloned();
        let mut texts: Vec<&mut String> = feedback.iter_mut().collect();
        texts.extend(findings.as_mut().map(long_texts).unwrap_or_default());
        let sizes: Vec<usize> = texts.iter().map(|text| size(text)).collect();
        let each = share(&sizes, room);
        for text in texts {
            let short = shorten(text, each);
            *text = short;
        }
        let mut data = json!({
            "work_package": {
                "title": self.title,
                "as_a": self.spec.story_persona,
                "i_want": self.spec.story_action,
                "so_that": self.spec.story_benefit,
                "acceptance_scenarios": self.spec.feature,
            },
            "answers": answers,
            "last_round": feedback,
        });
        if let Some(findings) = findings {
            data["earlier_findings"] = findings;
        }
        format!("{INSTRUCTIONS}\n\n{data}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_size_is_what_the_request_grows_by() {
        for text in ["plain", "é\n\t\"x\\y\"\r", "\u{1}\u{8}\u{c}\u{1b}[0m"] {
            let document = json!({"text": text}).to_string();
            let empty = json!({"text": ""}).to_string();
            let sent = |text: &String| json!(text).to_string().chars().count();
            assert_eq!(size(text), sent(&document) - sent(&empty), "{text:?}");
        }
    }

    #[test]
    fn a_short_text_keeps_its_name_its_first_error_and_its_end() {
        let text = format!(
            "test failed: 2 of 9\n{}error[E1]: the first\n{}error: the last",
            "fine \"line\"\n".repeat(500),
            "more é\n".repeat(900)
        );
        for max in [300, 1_000, 6_000] {
            let short = shorten(&text, max);
            assert!(size(&short) <= max, "{max}: {}", size(&short));
            for part in [
                "test failed: 2 of 9",
                "error[E1]: the first",
                "error: the last",
            ] {
                assert!(short.contains(part), "{max}: {part} is missing: {short}");
            }
            assert_eq!(short.matches(LEFT_OUT).count(), 2, "{max}");
        }
        assert_eq!(shorten("as it is", 8), "as it is");
        // Without an error, and as one line without a break.
        let line = "x".repeat(9_000);
        let short = shorten(&line, 1_000);
        assert!(size(&short) <= 1_000 && short.contains(LEFT_OUT));
    }

    #[test]
    fn a_text_that_needs_little_leaves_its_room_to_the_others() {
        assert_eq!(share(&[10, 500, 900], 1_010), 500);
        assert_eq!(share(&[10, 20], 30), usize::MAX);
        assert_eq!(share(&[], 0), usize::MAX);
    }
}
