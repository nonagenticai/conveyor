//! B06 (#1718) — the review rung's decision contract (L2), the correction scope and the bound.
//!
//! This module is the **pure contract** the editor/fixer/verifier nodes and the workflow obey;
//! the agent that produces a verdict is a fresh `agent.run` node, but the rules that make a
//! verdict usable — and that make the writer unable to certify itself — are deterministic here:
//!
//! * [`EditorVerdict`] is `PASS | FAIL | UNVERIFIABLE` **with quoted evidence**; a verdict with
//!   no quote is refused ([`validate_verdict`]); [`Verdict::Unverifiable`] is recorded and never
//!   converted to `PASS` ([`Verdict::publication_state`]).
//! * [`apply_fixer`] changes only the failing beat; every other beat is returned byte-identical.
//!   The `claim` beat carries the frozen manifest claim and is never a fixer target: the renderer
//!   requires the contract claim verbatim in that beat, so rewording it can only fail
//!   `claim_absent_from_lede`.
//! * [`request_verdict`] refuses the authoring run certifying its own draft (independence is run
//!   identity).
//! * [`RecheckLoop`] bounds the re-check at [`MAX_ATTEMPTS`] attempts; the third failure is a
//!   terminal finding naming the last verdict and **no fourth attempt is planned**.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The re-check bound: `blog.check` and the editor together run at most three attempts.
pub const MAX_ATTEMPTS: u8 = 3;

/// The judgement rows a fresh editor decides (BLOG-SPEC §13).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Row {
    /// Row 3 — the transfer section names what does not transfer.
    Transfer,
    /// Row 6 — the `evidence:` level matches what the piece shows.
    Evidence,
    /// Row 12 — the first 40 words answer the title.
    FirstFortyWords,
    /// Row 5 — design/planned/unbuilt material is not presented as built, and dates match the
    /// source capture metadata rather than the observation date.
    StatusFidelity,
    /// Row 32 — no process diary or internal machinery vocabulary reaches the prose.
    ProcessLeak,
}

impl Row {
    /// The `BLOG-SPEC` §13 checklist row this judgement maps to (`C3`, `C6`, `C12`, `C5` or
    /// `C32`).
    ///
    /// The editor judges these rows; this is the id a recorded rejection names in
    /// `approval.meta.checklist_row`, which is what the programme's rework measure groups by.
    pub fn checklist_row(self) -> &'static str {
        match self {
            Self::Transfer => "C3",
            Self::Evidence => "C6",
            Self::FirstFortyWords => "C12",
            Self::StatusFidelity => "C5",
            Self::ProcessLeak => "C32",
        }
    }

    /// The structural article beat this judgement row defaults to: row 3 is the `transfer` beat,
    /// row 6 is `evidence`, row 12 (the first 40 words) is the `claim` beat, and the status and
    /// process rows default to `evidence` when their quoted sentence cannot be located.
    ///
    /// This is the deterministic fallback row→beat map the review graph derives a fixer target
    /// from (a located quote takes precedence); it never guesses a beat outside this closed
    /// mapping.
    pub fn structural_beat(self) -> &'static str {
        match self {
            Self::Transfer => "transfer",
            Self::Evidence => "evidence",
            Self::FirstFortyWords => "claim",
            Self::StatusFidelity => "evidence",
            Self::ProcessLeak => "evidence",
        }
    }
}

/// A fresh editor's verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    /// The article meets the row.
    Pass,
    /// The article does not meet the row.
    Fail,
    /// The editor could not decide from the evidence.
    Unverifiable,
}

impl Verdict {
    /// The recorded publication state. `UNVERIFIABLE` is recorded as itself — it is never
    /// silently converted to `PASS`.
    pub fn publication_state(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Fail => "fail",
            Self::Unverifiable => "unverifiable",
        }
    }

    /// True for a verdict that clears the article.
    pub fn clears(self) -> bool {
        matches!(self, Self::Pass)
    }
}

/// One editor verdict with the quoted evidence it judged.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct EditorVerdict {
    /// Which judgement row this verdict is about.
    pub row: Row,
    /// The verdict.
    pub verdict: Verdict,
    /// The exact sentence the editor judged (the transfer sentence, the evidence-bearing sentence,
    /// or the first 40 words). Required for every verdict.
    pub quote: String,
    /// The human reason.
    pub reason: String,
    /// Every failing sentence this pass found, each with its own row and reason. A reader takes
    /// them through [`EditorVerdict::outcome`] and [`EditorVerdict::findings`], so a listed failure
    /// can never be dropped. Empty for a pass and for a verdict recorded before this field.
    #[serde(default)]
    pub failures: Vec<EditorFailure>,
}

/// One failing sentence an editor pass reports.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct EditorFailure {
    /// The judgement row the sentence fails.
    pub row: Row,
    /// The exact failing sentence. Required.
    pub quote: String,
    /// Why it fails.
    pub reason: String,
}

impl EditorVerdict {
    /// The verdict the gates use: a `pass` that also lists a failing sentence is a `fail`.
    pub fn outcome(&self) -> Verdict {
        if self.verdict.clears() && !self.failures.is_empty() {
            Verdict::Fail
        } else {
            self.verdict
        }
    }

    /// The pass as single-sentence verdicts, in reported order.
    ///
    /// A failing pass yields its own sentence and every listed one, without a repeat of the same
    /// row and quotation. A `pass` that lists failures yields only the listed sentences: its own
    /// quotation is the sentence it accepted. Any other verdict yields itself.
    pub fn findings(&self) -> Vec<EditorVerdict> {
        let single = |row: Row, verdict: Verdict, quote: &str, reason: &str| EditorVerdict {
            row,
            verdict,
            quote: quote.to_owned(),
            reason: reason.to_owned(),
            failures: Vec::new(),
        };
        let outcome = self.outcome();
        let mut findings: Vec<EditorVerdict> = Vec::new();
        if self.verdict == outcome {
            findings.push(single(self.row, outcome, &self.quote, &self.reason));
        }
        if outcome == Verdict::Fail {
            for failure in &self.failures {
                if !findings.iter().any(|known| {
                    known.row == failure.row && known.quote.trim() == failure.quote.trim()
                }) {
                    findings.push(single(
                        failure.row,
                        outcome,
                        &failure.quote,
                        &failure.reason,
                    ));
                }
            }
        }
        findings
    }
}

/// Why a verdict is unusable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerdictError {
    /// A verdict carries no quoted evidence.
    MissingQuote,
}

impl std::fmt::Display for VerdictError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingQuote => {
                write!(
                    f,
                    "verdict_requires_quote: a verdict must quote the evidence it judged"
                )
            }
        }
    }
}

impl std::error::Error for VerdictError {}

/// A verdict is usable only when it, and every failure it lists, quotes the evidence it judged.
pub fn validate_verdict(verdict: &EditorVerdict) -> Result<(), VerdictError> {
    if verdict.quote.trim().is_empty()
        || verdict
            .failures
            .iter()
            .any(|failure| failure.quote.trim().is_empty())
    {
        return Err(VerdictError::MissingQuote);
    }
    Ok(())
}

// ── separation of duties ────────────────────────────────────────────────────────────────────

/// Why the L2 judgement was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CertificationError {
    /// The verdict was requested within the run that wrote the draft.
    SameRun,
}

impl std::fmt::Display for CertificationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SameRun => write!(
                f,
                "self_certification_refused: the authoring run cannot judge its own draft"
            ),
        }
    }
}

impl std::error::Error for CertificationError {}

/// Request an L2 verdict: the verifier run must differ from the writer run.
pub fn request_verdict(writer_run: &str, verifier_run: &str) -> Result<(), CertificationError> {
    if writer_run.trim() == verifier_run.trim() {
        return Err(CertificationError::SameRun);
    }
    Ok(())
}

// ── the fixer's scope ───────────────────────────────────────────────────────────────────────

/// The article as an ordered set of beats.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ArticleSections {
    /// The beat ids, in order.
    pub order: Vec<String>,
    /// Each beat's text.
    pub beats: BTreeMap<String, String>,
}

/// What the fixer receives: the failing beat, its replacement and the minimal dossier slice.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FixerRequest {
    /// The beat the fix may change.
    pub failing_beat: String,
    /// The replacement text for exactly that beat.
    pub replacement: String,
    /// The claim ids whose `blog.dossier_slice` the fixer was given (it sees no other evidence).
    #[serde(default)]
    pub slice_claim_ids: Vec<String>,
}

/// The beat that carries the frozen manifest claim verbatim; never a fixer target.
pub const FROZEN_CLAIM_BEAT: &str = "claim";

/// Why the fixer was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FixerError {
    /// The failing beat is not in the article.
    UnknownBeat(String),
    /// The fixer tried to rewrite the frozen manifest claim beat.
    FrozenClaim,
}

impl std::fmt::Display for FixerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownBeat(beat) => {
                write!(f, "unknown_beat: '{beat}' is not a beat of the article")
            }
            Self::FrozenClaim => write!(
                f,
                "frozen_claim_immutable: the claim beat carries the frozen manifest claim and the \
                 fixer may not change it"
            ),
        }
    }
}

impl std::error::Error for FixerError {}

/// Apply a fix: only the failing beat changes; every other beat is returned byte-identical. The
/// frozen `claim` beat is refused: the renderer requires the contract claim verbatim there.
pub fn apply_fixer(
    sections: &ArticleSections,
    request: &FixerRequest,
) -> Result<ArticleSections, FixerError> {
    if request.failing_beat == FROZEN_CLAIM_BEAT {
        return Err(FixerError::FrozenClaim);
    }
    if !sections.beats.contains_key(&request.failing_beat) {
        return Err(FixerError::UnknownBeat(request.failing_beat.clone()));
    }
    let mut next = sections.clone();
    next.beats
        .insert(request.failing_beat.clone(), request.replacement.clone());
    Ok(next)
}

/// The beat ids whose text changed between two versions (the fixer-scope assertion).
pub fn changed_beats(before: &ArticleSections, after: &ArticleSections) -> Vec<String> {
    before
        .order
        .iter()
        .filter(|beat| before.beats.get(*beat) != after.beats.get(*beat))
        .cloned()
        .collect()
}

/// Locate every structural beat whose text contains `sentence` (the quoted span), in article
/// order.
///
/// The failing sentence comes from the claim map over the article body or the editor's quote; a
/// duplicated sentence may occur in more than one beat (for example the same design-only sentence
/// in `evidence` and `frontier`), so every beat that carries it is returned rather than only the
/// first. An exact substring match is tried first, then a whitespace-normalised match (a renderer
/// may collapse runs of whitespace), then a marker-stripped match (an editor quote may omit
/// internal markers). No match is an empty vector: the caller fails closed rather than guessing.
pub fn beats_for_text(sections: &ArticleSections, sentence: &str) -> Vec<String> {
    let needle = sentence.trim();
    if needle.is_empty() {
        return Vec::new();
    }
    let exact: Vec<String> = sections
        .order
        .iter()
        .filter(|beat| {
            sections
                .beats
                .get(*beat)
                .is_some_and(|text| text.contains(needle))
        })
        .cloned()
        .collect();
    if !exact.is_empty() {
        return exact;
    }
    let collapse = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    // An editor quote may omit internal markers (`{{claim:…}}`, `{{cite:…}}`) that sit inside the
    // authored beat, so fall back to matching over marker-stripped, whitespace-collapsed text.
    let strip_markers = |text: &str| {
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(start) = rest.find("{{") {
            let body = &rest[start + 2..];
            if (body.starts_with("claim:") || body.starts_with("cite:"))
                && let Some(end) = body.find("}}")
            {
                out.push_str(&rest[..start]);
                rest = &body[end + 2..];
                continue;
            }
            out.push_str(&rest[..start + 2]);
            rest = body;
        }
        out.push_str(rest);
        out
    };
    // Collapse whitespace and drop the stray space a removed marker can leave before punctuation,
    // so the authored `as designed {{claim:id}}.` matches the editor's `as designed.` quote.
    let normalize_quote = |text: &str| {
        let stripped = strip_markers(text);
        let mut out = String::with_capacity(stripped.len());
        let mut pending_space = false;
        for ch in stripped.chars() {
            if ch.is_whitespace() {
                pending_space = true;
                continue;
            }
            if pending_space
                && !out.is_empty()
                && !matches!(ch, ',' | '.' | ';' | ':' | '!' | '?' | ')' | ']' | '}')
            {
                out.push(' ');
            }
            pending_space = false;
            out.push(ch);
        }
        out
    };
    let needle_collapsed = collapse(needle);
    if needle_collapsed.is_empty() {
        return Vec::new();
    }
    let needle_plain = normalize_quote(&needle_collapsed);
    let collapsed: Vec<String> = sections
        .order
        .iter()
        .filter(|beat| {
            sections
                .beats
                .get(*beat)
                .is_some_and(|text| collapse(text).contains(&needle_collapsed))
        })
        .cloned()
        .collect();
    if !collapsed.is_empty() {
        return collapsed;
    }
    sections
        .order
        .iter()
        .filter(|beat| {
            sections
                .beats
                .get(*beat)
                .is_some_and(|text| normalize_quote(text).contains(&needle_plain))
        })
        .cloned()
        .collect()
}

/// Locate the first structural beat whose text contains `sentence`, in article order.
///
/// The single-beat convenience over [`beats_for_text`]; review targeting uses `beats_for_text` so
/// a sentence duplicated across beats targets every beat that carries it.
pub fn beat_for_text(sections: &ArticleSections, sentence: &str) -> Option<String> {
    beats_for_text(sections, sentence).into_iter().next()
}

/// The structural beat a deterministic `blog.check` finding rule names, when it names one.
///
/// Only rules whose contract is a single beat map here; any other rule returns `None` so the
/// caller refuses typed instead of guessing a beat for a manifest, slug or title finding.
pub fn beat_for_check_rule(rule: &str) -> Option<&'static str> {
    match rule {
        rule if rule.starts_with("transfer.") => Some("transfer"),
        rule if rule.starts_with("evidence.") => Some("evidence"),
        // Citations live in the evidence beat; the declared/cited parity rules point there.
        "sources.declared_not_cited"
        | "sources.cited_not_declared"
        | "sources.citation_outside_span" => Some("evidence"),
        // External citation coverage names its section in the message; `classical` is the primary
        // target fallback when no section is readable.
        "sources.external_uncited" => Some("classical"),
        _ => None,
    }
}

/// Whether a deterministic check rule is a citation/source-parity rule whose finding may name
/// an article section or carry a citation span.
fn is_citation_finding_rule(rule: &str) -> bool {
    matches!(
        rule,
        crate::contract::rules::SOURCES_DECLARED_NOT_CITED
            | crate::contract::rules::SOURCES_CITED_NOT_DECLARED
            | crate::contract::rules::SOURCES_CITATION_OUTSIDE_SPAN
            | crate::contract::rules::SOURCES_EXTERNAL_UNCITED
    )
}

/// The article beat section named in a check finding message (`section '<beat>'`), when it is a
/// real beat id.
fn beat_section_from_message(message: &str) -> Option<&str> {
    let rest = message.split("section '").nth(1)?;
    let section = rest.split('\'').next()?.trim();
    crate::render::BEATS
        .iter()
        .find(|beat| **beat == section)
        .copied()
}

/// The citation span text embedded in a ledger finding message (`... citation (<inner>) ...`).
fn citation_inner_from_message(message: &str) -> Option<&str> {
    let rest = message.split_once("citation (")?.1;
    let inner = rest.split(')').next()?.trim();
    (!inner.is_empty()).then_some(inner)
}

fn collapse_ws(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Whether authored beat text carries a `{{cite:<inner>}}` marker or a rendered citation span
/// with exactly the given citation text.
fn text_has_citation(text: &str, target: &str) -> bool {
    let mut rest = text;
    while let Some(start) = rest.find("{{cite:") {
        let after = &rest[start + "{{cite:".len()..];
        let Some(end) = after.find("}}") else {
            break;
        };
        if collapse_ws(after[..end].trim()) == target {
            return true;
        }
        rest = &after[end + 2..];
    }
    let mut rest = text;
    const OPEN: &str = "<span class=\"cite\">(";
    const CLOSE: &str = ")</span>";
    while let Some(start) = rest.find(OPEN) {
        let after = &rest[start + OPEN.len()..];
        let Some(end) = after.find(CLOSE) else {
            break;
        };
        if collapse_ws(after[..end].trim()) == target {
            return true;
        }
        rest = &after[end + CLOSE.len()..];
    }
    false
}

/// Locate the authored beat that carries the citation span named in a check finding message.
fn beat_for_citation_inner(sections: &ArticleSections, inner: &str) -> Option<String> {
    let target = collapse_ws(inner);
    sections
        .order
        .iter()
        .find(|beat| {
            sections
                .beats
                .get(*beat)
                .is_some_and(|text| text_has_citation(text, &target))
        })
        .cloned()
}

/// The structural beat a deterministic `blog.check` finding names, preferring the article
/// section named in a citation finding's message over the rule's fallback beat.
pub fn beat_for_check_finding(rule: &str, message: &str) -> Option<String> {
    if is_citation_finding_rule(rule)
        && let Some(section) = beat_section_from_message(message)
    {
        return Some(section.to_owned());
    }
    beat_for_check_rule(rule).map(str::to_owned)
}

/// The structural beat a deterministic `blog.check` finding names, using the finding message's
/// named section and then the authored beat slices to locate the offending citation span before
/// falling back to the rule's structural beat. This keeps a citation URL mismatch in `mechanism`
/// routed to `mechanism` instead of the `evidence` fallback.
pub fn beat_for_check_finding_with_sections(
    rule: &str,
    message: &str,
    sections: &ArticleSections,
) -> Option<String> {
    if is_citation_finding_rule(rule)
        && let Some(section) = beat_section_from_message(message)
    {
        return Some(section.to_owned());
    }
    if is_citation_finding_rule(rule)
        && let Some(inner) = citation_inner_from_message(message)
        && let Some(beat) = beat_for_citation_inner(sections, inner)
    {
        return Some(beat);
    }
    beat_for_check_finding(rule, message)
}

// ── the bounded re-check ────────────────────────────────────────────────────────────────────

/// The outcome of one check+editor attempt.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum Attempt {
    /// The article still fails; carries the failing verdict and a finding message.
    StillFailing {
        /// The failing verdict (the editor's verdict, or `fail` when the fact-verification
        /// convergence failed).
        verdict: Verdict,
        /// The finding the attempt produced.
        finding: String,
    },
    /// The article passes.
    Passed,
}

/// What the loop plans next.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum Decision {
    /// Run another check+editor attempt.
    Recheck,
    /// The article passed.
    Passed,
    /// The attempt budget is spent; stop with a terminal finding naming the last verdict.
    Terminal {
        /// The terminal finding.
        finding: String,
        /// The last verdict's recorded state.
        last_verdict: String,
        /// The attempts made.
        attempts: u8,
    },
}

/// Why a further attempt was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoopError {
    /// The attempt budget is already spent.
    Exhausted,
}

impl std::fmt::Display for LoopError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Exhausted => write!(f, "recheck_exhausted: no fourth attempt is planned"),
        }
    }
}

impl std::error::Error for LoopError {}

/// A bounded re-check: at most [`MAX_ATTEMPTS`] attempts.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct RecheckLoop {
    attempts: u8,
    last: Option<Verdict>,
    passed: bool,
    /// The finding of the most recent failing attempt, so the terminal decision names the
    /// failed sentence(s) or check finding rather than only the verdict.
    last_finding: Option<String>,
}

impl RecheckLoop {
    /// A fresh loop.
    pub fn new() -> Self {
        Self::default()
    }

    /// The attempts made so far.
    pub fn attempts(&self) -> u8 {
        self.attempts
    }

    /// Record one attempt's outcome. Refused once the budget is spent.
    pub fn record(&mut self, attempt: Attempt) -> Result<(), LoopError> {
        if self.passed || self.attempts >= MAX_ATTEMPTS {
            return Err(LoopError::Exhausted);
        }
        match attempt {
            Attempt::Passed => {
                self.passed = true;
                self.attempts += 1;
            }
            Attempt::StillFailing { verdict, finding } => {
                self.last = Some(verdict);
                self.last_finding = Some(finding);
                self.attempts += 1;
            }
        }
        Ok(())
    }

    /// What the loop plans next.
    pub fn decision(&self) -> Decision {
        if self.passed {
            return Decision::Passed;
        }
        if self.attempts >= MAX_ATTEMPTS {
            let last = self.last.unwrap_or(Verdict::Unverifiable);
            let detail = self
                .last_finding
                .as_deref()
                .map(str::trim)
                .filter(|finding| !finding.is_empty())
                .map(|finding| format!(": {finding}"))
                .unwrap_or_default();
            return Decision::Terminal {
                finding: format!(
                    "the article still fails after {MAX_ATTEMPTS} attempts; the last verdict was {}{detail}",
                    last.publication_state()
                ),
                last_verdict: last.publication_state().to_string(),
                attempts: self.attempts,
            };
        }
        Decision::Recheck
    }
}
