//! The unit readiness **detail** parser — the Rust port of `readiness_detail()` in
//! `scripts/ci/issue_contract.py` (SPEC_V2 §5.8, D69).
//!
//! The Python module is the source of truth: the claim gate, the proof collector and the public
//! readiness record all read it. This port exists so the served unit page can render the same
//! four typed artefacts without a second parser drifting from the first. The committed fixture
//! corpus (`scripts/ci/tests/fixtures/unit_readiness/`) is the parity oracle: every rule here is
//! a line-for-line port of the Python, including the shortcuts that look odd, because the
//! published JSON must stay byte-identical in meaning.
//!
//! Pure: no I/O, no clock, no author identity. A field the parser cannot read is empty, never
//! guessed, and the body itself never enters the result.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use regex::Regex;
use serde_json::{Value, json};

/// The detail schema the published record carries (`unit-readiness-detail/v1`).
pub const SCHEMA: &str = "unit-readiness-detail/v1";

/// Every heading the unit template (and so the GitHub form) can carry, lowercased. A same-level
/// heading in this set ends the section it follows; any other same-level heading is an author's
/// subheading and stays in the section. The first nine entries are Python's
/// `CONTRACT_SECTIONS`; the rest are the template's other headings (`KNOWN_SECTIONS`).
const KNOWN_SECTIONS: [&str; 16] = [
    "goal",
    "programme",
    "references",
    "baseline",
    "user story",
    "parts and acceptance criteria",
    "dependencies",
    "definition of ready",
    "definition of done",
    "plan / audit source",
    "claim",
    "current state (measured)",
    "out of scope",
    "deployment prerequisite",
    "open questions",
    "evidence at completion",
];

/// The six INVEST criteria, each with the template's generic DoR text (`TEMPLATE_DOR_PHRASES`).
/// A row whose evidence normalises to either phrase is the template's restatement, not evidence;
/// the two spelling variants match the Python tuple exactly, including the no-dot prefix.
const INVEST: [(&str, [&str; 2]); 6] = [
    (
        "Independent",
        [
            "the unit lands without another unit's files; a real ordering is a typed dependency.",
            "the unit lands without another unit's files",
        ],
    ),
    (
        "Negotiable",
        [
            "the outcome is fixed; the implementation is settled at delivery, not in the brief.",
            "the implementation is settled at delivery",
        ],
    ),
    (
        "Valuable",
        [
            "the outcome maps to a benefit or removes a named gap.",
            "the outcome maps to a benefit or removes a named gap",
        ],
    ),
    (
        "Estimable",
        [
            "the baseline and every file are named.",
            "the baseline and every file are named",
        ],
    ),
    (
        "Small",
        [
            "one issue, one branch, one PR.",
            "one issue, one branch, one PR",
        ],
    ),
    (
        "Testable",
        [
            "every part has ≥1 bdd scenario with a `verify:` command or test target.",
            "every part has ≥1 bdd scenario",
        ],
    ),
];

/// A DoD evidence cell the author has not filled yet, however trimmed (`UNDONE_DOD_CELLS`).
const UNDONE_DOD_CELLS: [&str; 3] = ["to fill", "—", "-"];

/// `## Heading` or `### Heading`, with the trailing hashes and padding stripped (`SECTION_RE`).
static SECTION_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(#{2,3})\s+(.*?)\s*#*\s*$").expect("the section pattern is a constant")
});

/// A `### P<n>` part heading; the number is what the gaps name (`PART_RE`).
static PART_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^###\s+P(\d+)\b").expect("the part pattern is a constant"));

/// A Gherkin scenario heading; `Scenario Outline` counts once (`SCENARIO_RE`).
static SCENARIO_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?mi)^\s*Scenario(?: Outline)?:\s*(.+?)\s*$")
        .expect("the scenario pattern is a constant")
});

/// The tag that ties a scenario to its test or the issue's `Verify:` line (`VERIFY_TAG_RE`).
static VERIFY_TAG_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)@verify[=:]\s*([A-Za-z0-9._:/-]+)")
        .expect("the verify-tag pattern is a constant")
});

/// One Given/When/Then/And/But step line (`_scenario_steps`).
static STEP_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^\s*(Given|When|Then|And|But)\b(.*)$").expect("the step pattern is a constant")
});

/// A Markdown table's separator row cell, e.g. `---` or `:---:` (`_dod_detail`).
static SEPARATOR_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^:?-{3,}:?$").expect("the separator pattern is a constant"));

/// The first punctuation separating a DoR criterion's name from its evidence (`_dor_evidence`).
static EVIDENCE_SEPARATOR_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[—–:\-]").expect("the evidence-separator pattern is a constant"));

/// A leading `@verify=`/`@verify:` tag in a DoD row's first cell (`_scenario_cell`).
static VERIFY_PREFIX_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^@verify\s*[=:]\s*").expect("the verify-prefix pattern is a constant")
});

/// Any run of whitespace, collapsed to one space (`_normalise_evidence`).
static WHITESPACE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\s+").expect("the whitespace pattern is a constant"));

/// A `Verify:` line in a scenario body (`VERIFY_LINE_RE`, `scenario_verify_commands`).
static VERIFY_LINE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^\s*[*_`]*verify\s*:\s*(.+?)\s*$")
        .expect("the verify-line pattern is a constant")
});

/// A scenario tag on its own line (`TAG_LINE_RE`).
static TAG_LINE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^\s*(?:[-*+]\s+)?`?@verify[=:]\s*([A-Za-z0-9._:/-]+)`?\s*$")
        .expect("the tag-line pattern is a constant")
});

/// The first backticked span of a `Verify:` command (`BACKTICKED`).
static BACKTICKED_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"`([^`]+)`").expect("the backticked pattern is a constant"));

/// The commentary separator after a `Verify:` command (`_command_of`).
static VERIFY_COMMENTARY_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\s+—\s+|\s+\(\s*").expect("the verify-commentary pattern is a constant")
});

/// A `path::test` target with its extension (`TEST_TARGET_RE`).
static TEST_TARGET_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?P<path>[A-Za-z0-9_./-]+\.(?:rs|py|js|cjs|ts|sh|cpp))::(?P<name>[A-Za-z0-9_@:=<>.,\[\]-]+)$",
    )
    .expect("the test-target pattern is a constant")
});

/// A `bash scripts/ci/tests/*.sh` harness invocation (`HARNESS_RE`).
static HARNESS_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^bash\s+scripts/ci/tests/(?P<file>[A-Za-z0-9_.-]+\.sh)(?:\s+(?P<filter>\S+))?$")
        .expect("the harness pattern is a constant")
});

/// `cargo test` or its local wrapper (`CARGO_TEST_RE`).
static CARGO_TEST_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:\S*/)?cargo-guard\.py\s+test\b|^cargo\s+test\b")
        .expect("the cargo-test pattern is a constant")
});

/// A `--test <target>` flag inside a cargo test command.
static CARGO_TEST_TARGET_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:^|\s)--test[\s=]\S+").expect("the cargo-test-target pattern is a constant")
});

/// A repository script the attestation may execute (`SCRIPT_RE`).
static SCRIPT_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?:python3?(?:\s+-I)?\s+(?:scripts|docs/design/scripts)/\S+|node\s+docs/design/scripts/\S+|bash\s+scripts/\S+|(?:\./)?scripts/\S+)",
    )
    .expect("the script pattern is a constant")
});

/// A declared live/produced outcome (`PRODUCED_RE`).
static PRODUCED_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?:live\s*:|produced\s*:)").expect("the produced pattern is a constant")
});

/// The DoD evidence cell's typed produced citation (`PRODUCER_TOKEN_RE`).
static PRODUCER_TOKEN_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\bproducer\s*[:=]\s*`?([A-Za-z0-9._-]+)`?")
        .expect("the producer-token pattern is a constant")
});

/// The DoD evidence cell's produced-at head sha (`PRODUCED_AT_TOKEN_RE`).
static PRODUCED_AT_TOKEN_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:produced[_\s-]?at|head(?:_sha)?|sha)\s*[:=]\s*`?([0-9a-f]{7,40})`?")
        .expect("the produced-at-token pattern is a constant")
});

/// The DoD evidence cell's deferral date (`DEFERRED_SINCE_TOKEN_RE`).
static DEFERRED_SINCE_TOKEN_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\bdeferred(?:[\s_-]+since)?\s*[:=]\s*`?(\d{4}-\d{2}-\d{2})`?")
        .expect("the deferred-since-token pattern is a constant")
});

/// The two per-criterion patterns: the bold DoR label at the row's start (`_criterion_line`) and
/// the criterion word for locating its evidence (`_dor_evidence`).
struct CriterionRes {
    label: Regex,
    word: Regex,
}

/// The criteria's patterns, compiled once; [`INVEST`] and this array share one order.
static CRITERION_RES: LazyLock<[CriterionRes; 6]> = LazyLock::new(|| {
    std::array::from_fn(|index| {
        let criterion = regex::escape(INVEST[index].0);
        CriterionRes {
            label: Regex::new(&format!(
                r"(?i)^\s*(?:[-*]\s*\[[ xX]\]\s*)?\*\*{criterion}\*\*"
            ))
            .expect("the INVEST label pattern is a constant"),
            word: Regex::new(&format!(r"(?i)\b{criterion}\b"))
                .expect("the INVEST word pattern is a constant"),
        }
    })
});

/// The unit's typed artefacts, safe to publish (SPEC_V2 §5.8, D69).
///
/// The body's story sentence, every scenario's Given/When/Then with its `@verify` key, the six
/// INVEST rows with their evidence, the DoD rows with their `Verify` command, and each
/// scenario's proof route. A field the parser cannot read is empty, never guessed; the body
/// itself and any author identity never enter the result.
pub fn detail(body: &str) -> Value {
    json!({
        "schema": SCHEMA,
        "story": story_text(body),
        "scenarios": scenario_detail(body),
        "invest": invest_detail(body),
        "dod": dod_detail(body),
        "routes": route_detail(body),
    })
}

/// The lines under a `## Heading` or `### Heading`, or `None` when it is absent.
///
/// The section ends at the next heading of the same or a shallower level, so an h3 section ends
/// at the next `###` or `##`, and an h2 section ends at the next `##` or `#`. A same-level
/// heading that names another contract section ends it too; the author's `### P1 — …`
/// subheadings inside `### Parts…` must stay (`section_lines`).
fn section_lines<'a>(body: &'a str, heading: &str) -> Option<Vec<&'a str>> {
    let wanted = heading.trim().to_lowercase();
    let lines: Vec<&str> = body.lines().collect();
    for (index, line) in lines.iter().enumerate() {
        let Some(captures) = SECTION_RE.captures(line) else {
            continue;
        };
        let name = captures.get(2).map_or("", |m| m.as_str());
        if name.trim().to_lowercase() != wanted {
            continue;
        }
        let level = captures.get(1).map_or(0, |m| m.as_str().len());
        let mut content = Vec::new();
        for following in &lines[index + 1..] {
            if let Some(next) = SECTION_RE.captures(following) {
                let next_level = next.get(1).map_or(0, |m| m.as_str().len());
                let next_name = next.get(2).map_or("", |m| m.as_str()).trim().to_lowercase();
                if next_level < level
                    || (next_level == level && KNOWN_SECTIONS.contains(&next_name.as_str()))
                {
                    break;
                }
            }
            content.push(*following);
        }
        return Some(content);
    }
    None
}

/// `(P<n>, block text)` for every part in `Parts and acceptance criteria`, in order.
///
/// A section with no `### P<n>` heading is one block named `P1`; an absent section has no
/// blocks — the section gap names the larger defect (`_part_blocks`).
fn part_blocks(body: &str) -> Vec<(String, String)> {
    let Some(parts) = section_lines(body, "Parts and acceptance criteria") else {
        return Vec::new();
    };
    let text = parts.join("\n");
    let headings: Vec<(usize, String)> = PART_RE
        .captures_iter(&text)
        .map(|captures| {
            (
                captures.get(0).map_or(0, |m| m.start()),
                format!("P{}", captures.get(1).map_or("", |m| m.as_str())),
            )
        })
        .collect();
    if headings.is_empty() {
        return if text.trim().is_empty() {
            Vec::new()
        } else {
            vec![("P1".to_owned(), text)]
        };
    }
    let mut blocks = Vec::with_capacity(headings.len());
    for (index, (start, part)) in headings.iter().enumerate() {
        let end = headings
            .get(index + 1)
            .map_or(text.len(), |(next, _)| *next);
        blocks.push((part.clone(), text[*start..end].to_owned()));
    }
    blocks
}

/// The step group a scenario line belongs to; `And`/`But` join the current one.
#[derive(Clone, Copy)]
enum StepGroup {
    Given,
    When,
    Then,
}

/// The Given/When/Then steps of one scenario (`_scenario_steps`).
fn scenario_steps(segment: &str) -> (Vec<String>, Vec<String>, Vec<String>) {
    let mut steps = (Vec::new(), Vec::new(), Vec::new());
    let mut target: Option<StepGroup> = None;
    for line in segment.lines() {
        let Some(captures) = STEP_RE.captures(line) else {
            continue;
        };
        let keyword = captures.get(1).map_or("", |m| m.as_str()).to_lowercase();
        match keyword.as_str() {
            "given" => target = Some(StepGroup::Given),
            "when" => target = Some(StepGroup::When),
            "then" => target = Some(StepGroup::Then),
            _ => {}
        }
        let text = captures.get(2).map_or("", |m| m.as_str()).trim().to_owned();
        match target {
            Some(StepGroup::Given) => steps.0.push(text),
            Some(StepGroup::When) => steps.1.push(text),
            Some(StepGroup::Then) => steps.2.push(text),
            None => {}
        }
    }
    steps
}

/// Each scenario's stable key, name, part and steps, in body order (`_scenario_detail`).
///
/// The key is the nearest `@verify` tag above the scenario, so a renamed scenario keeps the
/// pairing a human wrote. No tag leaves the key empty: the contract gate refuses it, and the
/// public record withholds the key rather than inventing one.
fn scenario_detail(body: &str) -> Vec<Value> {
    let mut scenarios = Vec::new();
    for (part, block) in part_blocks(body) {
        let headings: Vec<_> = SCENARIO_RE.captures_iter(&block).collect();
        let tags: Vec<_> = VERIFY_TAG_RE.captures_iter(&block).collect();
        for (index, heading) in headings.iter().enumerate() {
            let start = heading.get(0).map_or(0, |m| m.start());
            let segment_start = heading.get(0).map_or(0, |m| m.end());
            let end = headings
                .get(index + 1)
                .and_then(|next| next.get(0))
                .map_or(block.len(), |m| m.start());
            let mut key = String::new();
            for tag in &tags {
                if tag.get(0).map_or(usize::MAX, |m| m.start()) > start {
                    break;
                }
                key = tag.get(1).map_or("", |m| m.as_str()).to_owned();
            }
            let name = heading.get(1).map_or("", |m| m.as_str()).trim().to_owned();
            let (given, when, then) = scenario_steps(&block[segment_start..end]);
            scenarios.push(json!({
                "key": key,
                "name": name,
                "part": part,
                "given": given,
                "when": when,
                "then": then,
            }));
        }
    }
    scenarios
}

/// The six INVEST rows with this unit's evidence and whether the gate reads it as met
/// (`_invest_detail`).
fn invest_detail(body: &str) -> Vec<Value> {
    let content = section_lines(body, "Definition of ready").unwrap_or_default();
    let states = dor_states(body);
    INVEST
        .iter()
        .enumerate()
        .map(|(index, (criterion, _))| {
            let regexes = &CRITERION_RES[index];
            let line = content.iter().find(|line| regexes.label.is_match(line));
            let evidence = match line {
                Some(line) => dor_evidence(line, regexes),
                None => String::new(),
            };
            json!({
                "criterion": criterion,
                "evidence": evidence,
                "met": states.get(criterion) == Some(&"evidence"),
            })
        })
        .collect()
}

/// The DoR label for `criterion`, anchored to the bold label at the row's start
/// (`_criterion_line`): the prose inside another criterion's evidence may contain the ordinary
/// word, and matching anywhere would attribute that row to this criterion.
fn criterion_line(line: &str, index: usize) -> bool {
    CRITERION_RES[index].label.is_match(line)
}

/// The text after the criterion's name and separator, or `''` when the row has none
/// (`_dor_evidence`).
fn dor_evidence(line: &str, regexes: &CriterionRes) -> String {
    let rest = match regexes.word.find(line) {
        Some(found) => &line[found.end()..],
        None => line,
    };
    match EVIDENCE_SEPARATOR_RE.find(rest) {
        Some(separator) => rest[separator.end()..].trim().to_owned(),
        None => rest.trim().to_owned(),
    }
}

/// The comparison form of an evidence cell (`_normalise_evidence`).
fn normalise_evidence(text: &str) -> String {
    let text = text.replace(['`', '*'], "").to_lowercase();
    let collapsed = WHITESPACE_RE.replace_all(&text, " ");
    let trimmed = collapsed.trim();
    trimmed
        .trim_matches(|c: char| c == ' ' || c == '.' || c == ';' || c == ':')
        .to_owned()
}

/// Per INVEST criterion: `missing`, `restatement` or `evidence` (`_dor_states`).
///
/// A criterion is `missing` with no bold label, `restatement` when any labelled row carries the
/// template's generic text (or its `<…>` placeholder), and `evidence` only when every labelled
/// row names this unit's own facts.
fn dor_states(body: &str) -> BTreeMap<&'static str, &'static str> {
    let mut states: BTreeMap<&'static str, &'static str> = INVEST
        .iter()
        .map(|(criterion, _)| (*criterion, "missing"))
        .collect();
    let Some(content) = section_lines(body, "Definition of ready") else {
        return states;
    };
    for (index, (criterion, phrases)) in INVEST.iter().enumerate() {
        let regexes = &CRITERION_RES[index];
        let rows: Vec<&str> = content
            .iter()
            .copied()
            .filter(|line| criterion_line(line, index))
            .collect();
        if rows.is_empty() {
            continue;
        }
        let mut state = "evidence";
        for line in rows {
            let evidence = dor_evidence(line, regexes);
            let normalised = normalise_evidence(&evidence);
            if normalised.is_empty()
                || evidence.trim_start().starts_with('<')
                || phrases
                    .iter()
                    .any(|phrase| normalised == normalise_evidence(phrase))
            {
                state = "restatement";
                break;
            }
        }
        states.insert(*criterion, state);
    }
    states
}

/// The DoD table's rows: the scenario id, its evidence cell, and whether it is filled
/// (`_dod_detail`).
fn dod_detail(body: &str) -> Vec<Value> {
    let Some(content) = section_lines(body, "Definition of done") else {
        return Vec::new();
    };
    let mut rows = Vec::new();
    let mut header = true;
    let mut evidence_index = 1usize;
    let mut verify_index = 2usize;
    for line in content {
        let stripped = line.trim();
        if !stripped.starts_with('|') {
            header = true;
            continue;
        }
        let cells = table_cells(stripped);
        if !cells.is_empty() && cells.iter().all(|cell| SEPARATOR_RE.is_match(cell)) {
            continue;
        }
        if header {
            header = false;
            evidence_index = cells
                .iter()
                .position(|cell| cell.to_lowercase().contains("evidence"))
                .unwrap_or(1);
            verify_index = cells
                .iter()
                .position(|cell| cell.to_lowercase().contains("verify"))
                .unwrap_or(evidence_index + 1);
            continue;
        }
        let value = cells.get(evidence_index).cloned().unwrap_or_default();
        let verify = cells.get(verify_index).cloned().unwrap_or_default();
        let normalised = normalise_evidence(&value);
        rows.push(json!({
            "scenario": scenario_cell(cells.first().map_or("", |cell| cell.as_str())),
            "evidence": value,
            "evidenced": !normalised.is_empty()
                && !UNDONE_DOD_CELLS.contains(&normalised.as_str()),
            "verify": if verify.is_empty() { String::new() } else { command_of(&verify) },
        }));
    }
    rows
}

/// The command a `Verify:` line carries: its first backticked span, else the leading clause
/// (`_command_of`).
fn command_of(raw: &str) -> String {
    if let Some(captures) = BACKTICKED_RE.captures(raw) {
        if let Some(inner) = captures.get(1) {
            return inner.as_str().trim().to_owned();
        }
    }
    VERIFY_COMMENTARY_RE
        .split(raw)
        .next()
        .unwrap_or("")
        .trim()
        .trim_matches('`')
        .trim()
        .to_owned()
}

/// `(offset, id)` for every scenario tag on its own line (`_tag_locations`).
fn tag_locations(text: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let mut offset = 0usize;
    for line in text.split_inclusive('\n') {
        let stripped = line.strip_suffix('\n').unwrap_or(line);
        if let Some(captures) = TAG_LINE_RE.captures(stripped) {
            if let Some(id) = captures.get(1) {
                out.push((offset + id.start(), id.as_str().to_owned()));
            }
        }
        offset += line.len();
    }
    out
}

/// The distinct `@verify` ids of the parts' scenarios, in body order (`scenario_verify_ids`).
fn scenario_verify_ids(body: &str) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    for (_part, block) in part_blocks(body) {
        for (_pos, value) in tag_locations(&block) {
            if !ids.contains(&value) {
                ids.push(value);
            }
        }
    }
    ids
}

/// Whether the cell names this `@verify` id as a whole token (`_cell_names`).
///
/// Python writes this as regex look-around; the Rust regex crate has neither, so the two
/// boundary checks are made directly against the ASCII id characters.
fn cell_names(cell: &str, value: &str) -> bool {
    if value.is_empty() {
        return false;
    }
    let bytes = cell.as_bytes();
    for (index, _) in cell.match_indices(value) {
        let before = index == 0 || !is_id_char(bytes[index - 1]);
        let end = index + value.len();
        let after = end == bytes.len() || !is_id_char(bytes[end]);
        if before && after {
            return true;
        }
    }
    false
}

/// Whether a byte is one of `ID_CHARS`' `[A-Za-z0-9._:/-]`.
fn is_id_char(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b':' | b'/' | b'-')
}

/// Each `@verify` id mapped to its bound `Verify:` command (`scenario_verify_commands`).
fn scenario_verify_commands(body: &str) -> BTreeMap<String, String> {
    let mut commands: BTreeMap<String, String> = BTreeMap::new();
    let mut order: Vec<String> = Vec::new();
    for line in body.lines() {
        if let Some(verify) = VERIFY_LINE_RE.captures(line) {
            let raw = verify.get(1).map_or("", |m| m.as_str());
            let unassigned: Vec<String> = order
                .iter()
                .filter(|value| !commands.contains_key(*value))
                .cloned()
                .collect();
            let named = unassigned
                .iter()
                .find(|value| cell_names(raw, value.as_str()))
                .cloned();
            let target = named.or_else(|| unassigned.first().cloned());
            if let Some(target) = target {
                commands.insert(target, command_of(raw));
            }
            continue;
        }
        if let Some(tag) = TAG_LINE_RE.captures(line) {
            if let Some(value) = tag.get(1) {
                let id = value.as_str().to_owned();
                if !order.contains(&id) {
                    order.push(id);
                }
            }
        }
    }
    commands
}

/// `(route, detail)` for one `Verify:` command, mirroring Python `verify_route()` and the
/// generated decision table `scripts/ci/verify_route_rules.py`.
fn verify_route(command: &str) -> (&'static str, String) {
    let cmd = command.trim().trim_matches('`').trim();
    let (test_target, ext) = match TEST_TARGET_RE.captures(cmd) {
        Some(captures) => {
            let path = captures.name("path").map_or("", |m| m.as_str());
            let ext = path.rsplit('.').next().unwrap_or("").to_lowercase();
            let kind = match ext.as_str() {
                "rs" => "rs",
                "ts" | "js" => "ts_js",
                _ => "other",
            };
            (kind, ext)
        }
        None => ("none", String::new()),
    };
    let empty = cmd.is_empty();
    let produced = PRODUCED_RE.is_match(cmd);
    let harness = HARNESS_RE.is_match(cmd);
    let cargo_test = CARGO_TEST_RE.is_match(cmd);
    let cargo_test_has_target = CARGO_TEST_TARGET_RE.is_match(cmd);
    let script = SCRIPT_RE.is_match(cmd);
    if empty {
        return ("refused", "no `Verify:` command on the scenario".to_owned());
    }
    if produced {
        return ("produced", cmd.to_owned());
    }
    if test_target == "rs" {
        return ("test:rust", cmd.to_owned());
    }
    if test_target == "ts_js" {
        return ("test:web", cmd.to_owned());
    }
    if test_target == "other" {
        return (
            "refused",
            format!(
                "`{cmd}` names a `.`{ext}` target the pipeline has no executed corpus for; cite a `scripts/ci/tests/*.sh` harness instead"
            ),
        );
    }
    if harness {
        return ("harness", cmd.to_owned());
    }
    if cargo_test && cargo_test_has_target {
        return ("test:rust", cmd.to_owned());
    }
    if cargo_test && !cargo_test_has_target {
        return (
            "refused",
            format!(
                "`{cmd}` names no test target, so no executed node can prove the scenario; add `--test <target>` or cite `path::test`"
            ),
        );
    }
    if script {
        return ("script", cmd.to_owned());
    }
    (
        "refused",
        format!(
            "`{cmd}` is inline code or prose, not a repository artifact; move the acceptance into a `scripts/ci/tests/*.sh` harness that prints `ok: <id>` and cite that"
        ),
    )
}

/// Per scenario: its id, the route its `Verify:` maps to, and the command when refused
/// (`_route_detail`).
fn route_detail(body: &str) -> Vec<Value> {
    let commands = scenario_verify_commands(body);
    let evidence_by_id: BTreeMap<String, String> = dod_detail(body)
        .iter()
        .map(|row| {
            (
                row["scenario"].as_str().unwrap_or("").to_owned(),
                row["evidence"].as_str().unwrap_or("").to_owned(),
            )
        })
        .collect();
    let mut rows = Vec::new();
    for verify_id in scenario_verify_ids(body) {
        let command = commands.get(&verify_id).map(String::as_str).unwrap_or("");
        let (route, detail) = verify_route(command);
        let mut row = serde_json::Map::new();
        row.insert("id".to_owned(), json!(verify_id.clone()));
        row.insert("route".to_owned(), json!(route));
        if route == "refused" {
            row.insert("reason".to_owned(), json!(detail));
        }
        if route == "produced" {
            let evidence = evidence_by_id
                .get(&verify_id)
                .map(String::as_str)
                .unwrap_or("");
            if let Some(producer) = PRODUCER_TOKEN_RE.captures(evidence).and_then(|c| c.get(1)) {
                row.insert("producer".to_owned(), json!(producer.as_str()));
            }
            if let Some(produced_at) = PRODUCED_AT_TOKEN_RE
                .captures(evidence)
                .and_then(|c| c.get(1))
            {
                row.insert("produced_at".to_owned(), json!(produced_at.as_str()));
            }
            if let Some(since) = DEFERRED_SINCE_TOKEN_RE
                .captures(evidence)
                .and_then(|c| c.get(1))
            {
                row.insert("deferred_since".to_owned(), json!(since.as_str()));
            }
        }
        rows.push(Value::Object(row));
    }
    rows
}

/// A DoD row's first cell as its `@verify` id: emphasis and the tag prefix removed
/// (`_scenario_cell`).
fn scenario_cell(cell: &str) -> String {
    let value = cell.replace(['`', '*'], "");
    let value = VERIFY_PREFIX_RE.replace(value.trim(), "");
    value.trim().to_owned()
}

/// A Markdown table line's cells, trimmed (`stripped.strip("|").split("|")`).
fn table_cells(line: &str) -> Vec<String> {
    line.trim_matches('|')
        .split('|')
        .map(|cell| cell.trim().to_owned())
        .collect()
}

/// The `User story` sentence, whitespace-normalised to one line (`''` when absent,
/// `_story_text`).
fn story_text(body: &str) -> String {
    let content = section_lines(body, "User story").unwrap_or_default();
    content
        .iter()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The key is the nearest tag above the scenario, never a tag below it.
    #[test]
    fn each_scenario_takes_the_nearest_verify_tag_above_it() {
        let body = r#"## Parts and acceptance criteria

### P1 — one part

@verify=P1.1
Scenario: the first scenario
  Given a body
  When it parses
  Then the key is P1.1

@verify=P1.2
Scenario: the second scenario
  Given another body
  When it parses
  Then the key is P1.2

@verify=P1.3
"#;
        let value = detail(body);
        let keys: Vec<&str> = value["scenarios"]
            .as_array()
            .map(|rows| {
                rows.iter()
                    .map(|row| row["key"].as_str().unwrap_or(""))
                    .collect()
            })
            .unwrap_or_default();
        assert_eq!(keys, ["P1.1", "P1.2"]);
    }

    /// No Parts section means no scenarios and no DoD rows, and every INVEST row defaults.
    #[test]
    fn a_body_with_no_parts_section_has_empty_lists() {
        let value = detail("## Goal\n\nA body with no delivery contract.\n");
        assert_eq!(value["story"], json!(""));
        assert_eq!(value["scenarios"], json!([]));
        assert_eq!(value["dod"], json!([]));
        let invest = value["invest"].as_array().cloned().unwrap_or_default();
        assert_eq!(invest.len(), 6);
        for row in &invest {
            assert_eq!(row["evidence"], json!(""));
            assert_eq!(row["met"], json!(false));
        }
    }
}
