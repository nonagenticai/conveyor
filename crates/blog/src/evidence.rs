//! Evidence-level derivation and capture grounding for the dossier.
//!
//! The manifest's `evidence:` level and the brief's RQ stances are only honest when they match
//! what the dossier actually contains. Design records and short external definitions are not
//! observations: they justify `hypothesis` only, never `demonstrated` or `measured`, and a
//! design-only article cannot support or refute a research question. These rules are pure and
//! deterministic so `blog.beat_slices` and `blog.contract_build` can enforce them before review.

use crate::capture_status::CaptureMetadata;
use crate::model::{Artefact, Dossier};

/// The ordered evidence levels: hypothesis < demonstrated < measured.
pub fn evidence_rank(level: &str) -> u8 {
    match level.trim().to_ascii_lowercase().as_str() {
        "hypothesis" => 0,
        "demonstrated" => 1,
        "measured" => 2,
        _ => 0,
    }
}

fn artefact_is_unbuilt(artefact: &Artefact) -> bool {
    let note = artefact.note.as_deref().unwrap_or("");
    on_or_empty(note).status_is_unbuilt()
}

fn on_or_empty(note: &str) -> CaptureMetadata {
    CaptureMetadata::from_note(note)
}

/// Whether an artefact is a dated observation rather than design material.
///
/// A `metric` artefact is a quantification; `deployment`, `pull_request` and `migration`
/// artefacts record something that happened. A `repo_path` artefact is a document (usually a
/// design record), not an observation; a short external capture is not an artefact either. An
/// artefact whose note records an unbuilt/design status is design material whatever its kind.
fn observational_kind(artefact: &Artefact) -> Option<u8> {
    if artefact_is_unbuilt(artefact) || artefact.date.trim().is_empty() {
        return None;
    }
    match artefact.kind.as_deref()?.trim() {
        "metric" => Some(2),
        "deployment" | "pull_request" | "migration" => Some(1),
        _ => None,
    }
}

/// The highest evidence level the dossier's dated artefact metadata justifies.
///
/// * `measured` requires a dated, non-unbuilt `metric` artefact.
/// * `demonstrated` requires a dated, non-unbuilt observation artefact (`metric`, `deployment`,
///   `pull_request`, `migration`).
/// * design records (`capture_status=design`/unbuilt), repository-path documents and short
///   external captures justify `hypothesis` only.
pub fn max_evidence_level(dossier: &Dossier) -> &'static str {
    let mut best = 0u8;
    for artefact in &dossier.artefact {
        if let Some(rank) = observational_kind(artefact) {
            best = best.max(rank);
        }
    }
    match best {
        2 => "measured",
        1 => "demonstrated",
        _ => "hypothesis",
    }
}

/// Cap a manifest evidence level at what the dossier justifies.
pub fn effective_evidence_level(manifest_level: &str, dossier: &Dossier) -> String {
    let derived = max_evidence_level(dossier);
    if evidence_rank(manifest_level) > evidence_rank(derived) {
        derived.to_owned()
    } else {
        manifest_level.trim().to_ascii_lowercase()
    }
}

/// Downgrade an RQ stance that cannot coexist with the effective evidence level.
///
/// Existing review rule: `hypothesis` coexists with neither `supports` nor `refutes`. With
/// design-only evidence the article supplies context, not support or refutation.
pub fn coherent_stance(stance: &str, effective_evidence: &str) -> String {
    let stance = stance.trim().to_ascii_lowercase();
    if evidence_rank(effective_evidence) == 0 && matches!(stance.as_str(), "supports" | "refutes") {
        "context".to_owned()
    } else {
        stance
    }
}

/// The effective RQ entries a dossier should declare for the evidence it itself justifies.
///
/// Each `RQ-n:stance` entry is normalized with [`coherent_stance`] against [`max_evidence_level`],
/// so a design-only dossier records `context` instead of the brief's `supports`/`refutes`. Entries
/// without a `:stance` pair are preserved (trimmed), and an empty list stays empty.
pub fn coherent_dossier_rqs(dossier: &Dossier) -> Vec<String> {
    let effective = max_evidence_level(dossier);
    dossier
        .meta
        .rqs
        .iter()
        .map(|entry| entry.trim())
        .filter(|entry| !entry.is_empty())
        .map(|entry| match entry.split_once(':') {
            Some((id, stance)) => {
                let id = id.trim();
                let stance = coherent_stance(stance, effective);
                if id.is_empty() {
                    entry.to_owned()
                } else {
                    format!("{id}:{stance}")
                }
            }
            None => entry.to_owned(),
        })
        .collect()
}

/// Rewrite a dossier's `[meta].rqs` to the coherent stances its evidence justifies.
///
/// Called by `blog.dossier_merge` after capture metadata is attached and before the merged
/// document is written, so the merged dossier the review certifies and publish ships agrees with
/// `blog.contract_build`'s effective RQ stances without a second document rewrite.
pub fn normalize_dossier_rqs(dossier: &mut Dossier) {
    dossier.meta.rqs = coherent_dossier_rqs(dossier);
}

/// Whether an external source claim asserts conveyor implementation detail its capture does not
/// contain.
///
/// The live B-023 defect attributed "the conveyor implements this through computed queues" to a
/// 44-word lean.org definition. A claim that names conveyor asserts conveyor behaviour; when the
/// captured body never mentions conveyor, the claim exceeds the capture and belongs to the
/// repository design record instead.
pub fn claim_exceeds_capture(claim: &str, capture_body: &str) -> bool {
    let claim_lower = claim.to_ascii_lowercase();
    let body_lower = capture_body.to_ascii_lowercase();
    let mentions_conveyor = claim_lower
        .split(|ch: char| !ch.is_alphanumeric() && ch != '\'')
        .any(|word| word == "conveyor" || word == "conveyor's");
    mentions_conveyor && !body_lower.contains("conveyor")
}

/// Distinctive content terms in `claim` that do not appear in `capture_body`.
///
/// The check is deliberately deterministic and conservative: it ignores stopwords and a bounded
/// source-attribution vocabulary (`defines`, `describes`, `published`, `lexicon`, ...), strips
/// common English inflection and compares stems with a short prefix match so faithful paraphrase
/// (`places` / `placement`, `tools` / `tool`) passes. A content word absent from the capture —
/// for example `technique`, `problems`, `workplace`, `information` or `visible` added to the LEI
/// definition — is reported in claim order, case-folded and de-duplicated.
pub fn claim_unsupported_terms(claim: &str, capture_body: &str) -> Vec<String> {
    let capture_tokens: Vec<String> = content_tokens(capture_body).collect();
    let mut missing = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for token in content_tokens(claim) {
        if seen.contains(&token) {
            continue;
        }
        seen.insert(token.clone());
        if is_attribution_word(&token) {
            continue;
        }
        if capture_tokens
            .iter()
            .any(|have| token_matches(&token, have))
        {
            continue;
        }
        missing.push(token);
    }
    missing
}

/// Whether the claim's distinctive content terms are all supported by the capture body.
pub fn claim_grounded_in_capture(claim: &str, capture_body: &str) -> bool {
    claim_unsupported_terms(claim, capture_body).is_empty()
}

/// A deterministic verbatim claim sentence extracted from a captured document body, for a
/// capture that arrived without any researcher-authored claim. Skips Markdown headings and a
/// stray short uppercase artifact; prefers the first substantive line, otherwise the first
/// non-empty line.
pub fn capture_claim_text(capture_body: &str) -> Option<String> {
    let mut line_fallback: Option<String> = None;
    let mut any_fallback: Option<String> = None;
    for line in capture_body.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || is_stray_capture_line(trimmed) {
            continue;
        }
        let words = trimmed.split_whitespace().count();
        let looks_sentence =
            trimmed.contains('.') || trimmed.contains('!') || trimmed.contains('?');
        if words >= 6 && looks_sentence {
            return Some(trimmed.to_owned());
        }
        if words >= 6 && line_fallback.is_none() {
            line_fallback = Some(trimmed.to_owned());
        }
        if any_fallback.is_none() {
            any_fallback = Some(trimmed.to_owned());
        }
    }
    line_fallback.or(any_fallback)
}

/// A deterministic, document-derived claim sentence for a `repo_path` brief artefact.
///
/// `selector` is the optional section suffix from the brief artefact (for example
/// `§4.7 computed queues` or `§1 Presence`). When it names a heading in `body`, only that
/// section's prose is considered and sentences sharing the selector's distinctive label terms
/// are preferred (so a brief naming `§4.7 computed queues` selects the document's computed-queue
/// statement rather than an unrelated opening sentence). The returned text is cleaned Markdown
/// prose drawn from the document; nothing is invented when the document carries no usable line.
pub fn repo_document_claim_text(body: &str, selector: Option<&str>) -> Option<String> {
    let body = body.trim();
    if body.is_empty() {
        return None;
    }
    let scope = selector
        .and_then(|selector| repo_section_text(body, selector))
        .unwrap_or_else(|| body.to_owned());
    let wanted = selector_distinctive_terms(selector);
    let candidates = repo_claim_candidates(&scope);
    if candidates.is_empty() {
        return capture_claim_text(&scope).or_else(|| capture_claim_text(body));
    }
    let mut best: Option<(usize, usize, String)> = None;
    for candidate in candidates.iter() {
        let lower = candidate.to_ascii_lowercase();
        let tokens: Vec<String> = lower
            .split(|character: char| !character.is_alphanumeric() && character != '\'')
            .map(str::to_owned)
            .collect();
        let score = wanted
            .iter()
            .filter(|term| {
                tokens
                    .iter()
                    .any(|token| token == *term || token_matches(term, token))
            })
            .count();
        let words = candidate.split_whitespace().count();
        // Prefer candidates matching the brief section label, then a substantive sentence that
        // carries terminal punctuation, then document order.
        let sentence_bonus = usize::from(
            candidate.contains('.') || candidate.contains('!') || candidate.contains('?'),
        );
        let key = (score, sentence_bonus + words.min(30));
        if best
            .as_ref()
            .is_none_or(|(best_score, best_bonus, _)| key > (*best_score, *best_bonus))
        {
            best = Some((key.0, key.1, candidate.clone()));
        }
    }
    best.map(|(_, _, text)| text)
        .or_else(|| capture_claim_text(&scope))
        .or_else(|| capture_claim_text(body))
}

/// Frame a document-derived claim with the requirement/design attribution its metadata requires.
///
/// A requirement or adopted specification records a requirement, not a built state; a design
/// record proposes a design. Adding the attribution keeps the claim honest for the review
/// requirement-vs-built guard and the article writer's status-fidelity prompt.
pub fn frame_repo_claim(claim: &str, metadata: &CaptureMetadata) -> String {
    let claim = claim.trim();
    if claim.is_empty() {
        return String::new();
    }
    if metadata.status_is_requirement() {
        let status = metadata.status.as_deref().unwrap_or("adopted");
        return format!(
            "The {status} specification records a requirement, not a built state: {claim}"
        );
    }
    if metadata.status_is_unbuilt() {
        let status = metadata.status.as_deref().unwrap_or("design");
        if status.to_ascii_lowercase().contains("design") {
            return format!("The {status} record states: {claim}");
        }
        return format!("The {status} design record states: {claim}");
    }
    claim.to_owned()
}

/// The text of the Markdown section `selector` names in `body`, from its heading to the next
/// heading of the same or a higher level. Returns `None` when no heading matches.
fn repo_section_text(body: &str, selector: &str) -> Option<String> {
    let selector = selector.trim();
    let id = selector_section_id(selector);
    let label_terms = selector_distinctive_terms(Some(selector));
    let lines: Vec<&str> = body.lines().collect();
    let mut start: Option<(usize, usize)> = None;
    for (index, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start();
        if !trimmed.starts_with('#') {
            continue;
        }
        let level = trimmed
            .chars()
            .take_while(|character| *character == '#')
            .count();
        let heading = trimmed.trim_start_matches('#').trim();
        let heading_lower = heading.to_ascii_lowercase();
        let matches = id.as_deref().is_some_and(|id| {
            heading
                .split(|character: char| !character.is_alphanumeric() && character != '.')
                .any(|token| token.trim_matches('.') == id)
        }) || (id.is_none()
            && !label_terms.is_empty()
            && label_terms
                .iter()
                .any(|term| heading_lower.contains(term.as_str())));
        match start {
            None => {
                if matches {
                    start = Some((index, level));
                }
            }
            Some((start_index, start_level)) => {
                if level <= start_level {
                    return Some(lines[start_index..index].join("\n"));
                }
            }
        }
    }
    start.map(|(start_index, _)| lines[start_index..].join("\n"))
}

fn selector_section_id(selector: &str) -> Option<String> {
    let selector = selector.trim();
    let after = selector
        .strip_prefix('§')
        .or_else(|| selector.strip_prefix("section "))
        .or_else(|| selector.strip_prefix("Section "))?;
    let token: String = after
        .trim_start()
        .chars()
        .take_while(|character| {
            character.is_ascii_alphanumeric() || *character == '.' || *character == '-'
        })
        .collect();
    (!token.is_empty()).then_some(token)
}

/// Distinctive label terms in a brief section selector (for example `computed`, `queues` for
/// `§4.7 computed queues`), excluding the section number and stopwords.
fn selector_distinctive_terms(selector: Option<&str>) -> Vec<String> {
    let Some(selector) = selector else {
        return Vec::new();
    };
    let mut terms = Vec::new();
    for raw in selector.split(|character: char| !character.is_alphanumeric()) {
        let token = raw.to_ascii_lowercase();
        if token.chars().count() < 3
            || token.chars().all(|character| character.is_ascii_digit())
            || is_stopword(&token)
            || matches!(token.as_str(), "section" | "heading" | "locator")
            || terms.iter().any(|existing| existing == &token)
        {
            continue;
        }
        terms.push(token);
    }
    terms
}

/// Clean non-heading prose and table-row candidates drawn from a document section.
fn repo_claim_candidates(scope: &str) -> Vec<String> {
    let mut candidates = Vec::new();
    let mut in_code_fence = false;
    for line in scope.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            in_code_fence = !in_code_fence;
            continue;
        }
        if in_code_fence || trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        // Document metadata headers (status/date/repo/port) are not claims about the subject.
        let lower = trimmed.to_ascii_lowercase();
        if lower.starts_with("**date:**")
            || lower.starts_with("**status:**")
            || lower.starts_with("**repo:**")
            || lower.starts_with("**host:**")
            || lower.starts_with("**port:**")
            || lower.starts_with("**relationship to")
            || lower.starts_with("status:")
        {
            continue;
        }
        let cleaned_line = if trimmed.starts_with('|') {
            let cells: Vec<String> = trimmed
                .trim_matches('|')
                .split('|')
                .map(|cell| clean_markdown(cell.trim()))
                .filter(|cell| {
                    !cell.is_empty()
                        && !cell.chars().all(|character| matches!(character, '-' | ':'))
                })
                .collect();
            if cells.is_empty() {
                continue;
            }
            cells.join("; ")
        } else {
            let stripped = trimmed
                .trim_start_matches(|character: char| matches!(character, '-' | '*' | '>' | '+'))
                .trim_start()
                .trim_start_matches(|character: char| character.is_ascii_digit())
                .trim_start_matches(|character: char| matches!(character, '.' | ')'))
                .trim_start();
            clean_markdown(stripped)
        };
        if cleaned_line.split_whitespace().count() < 4
            || crate::claim_map::process_leak_reason(&cleaned_line).is_some()
        {
            continue;
        }
        for sentence in split_sentences(&cleaned_line) {
            let words = sentence.split_whitespace().count();
            if words >= 4 && crate::claim_map::process_leak_reason(&sentence).is_none() {
                candidates.push(sentence);
            }
        }
        if trimmed.starts_with('|')
            && !candidates.last().is_some_and(|last| last == &cleaned_line)
            && cleaned_line.split_whitespace().count() >= 4
        {
            candidates.push(cleaned_line);
        }
    }
    candidates
}

fn clean_markdown(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(character) = chars.next() {
        match character {
            '*' | '`' => {}
            '\\' => {
                if let Some(next) = chars.next() {
                    out.push(next);
                }
            }
            _ => out.push(character),
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn split_sentences(text: &str) -> Vec<String> {
    let characters: Vec<char> = text.chars().collect();
    let mut sentences = Vec::new();
    let mut start = 0usize;
    let mut index = 0usize;
    while index < characters.len() {
        let character = characters[index];
        if matches!(character, '.' | '!' | '?') {
            let at_boundary = characters
                .get(index + 1)
                .is_none_or(|next| next.is_whitespace());
            // A decimal or a file-extension dot does not end a sentence.
            let previous_digit = index > 0 && characters[index - 1].is_ascii_digit();
            let next_digit = characters
                .get(index + 1)
                .is_some_and(|next| next.is_ascii_digit());
            if at_boundary && !(character == '.' && (previous_digit || next_digit)) {
                let sentence: String = characters[start..=index].iter().copied().collect();
                let sentence = sentence.trim();
                if !sentence.is_empty() {
                    sentences.push(sentence.to_owned());
                }
                start = index + 1;
            }
        }
        index += 1;
    }
    let sentence: String = characters[start..].iter().copied().collect();
    let sentence = sentence.trim();
    if !sentence.is_empty() {
        sentences.push(sentence.to_owned());
    }
    sentences
}

/// The minimum number of distinctive terms a claim must share with a capture sentence before it
/// counts as a substantive claim drawn from that capture.
const MIN_SUBSTANTIVE_CAPTURE_TERMS: usize = 3;
/// The minimum distinctive-term count a capture sentence must carry before it is worth adding
/// as a deterministic source claim.
const MIN_EXTRACTED_CAPTURE_SENTENCE_TERMS: usize = 4;

/// Distinctive terms of one capture sentence, de-duplicated in order.
fn sentence_distinctive_terms(sentence: &str) -> Vec<String> {
    let mut terms: Vec<String> = Vec::new();
    for term in distinctive_terms(sentence) {
        if !terms.contains(&term) {
            terms.push(term);
        }
    }
    terms
}

/// Sentence-like content chunks of a captured page body.
///
/// Markdown headings, stray uppercase artifacts and short title/fragment lines are skipped.
/// Punctuation boundaries split a paragraph into sentences; a long unpunctuated line is kept as
/// one candidate. This is deliberately small and deterministic (the capture is plain Markdown).
fn capture_content_sentences(capture_body: &str) -> Vec<String> {
    let mut sentences: Vec<String> = Vec::new();
    let push_candidate = |text: &str, sentences: &mut Vec<String>| {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return;
        }
        let words = trimmed.split_whitespace().count();
        let punctuated = trimmed.contains('.') || trimmed.contains('!') || trimmed.contains('?');
        if words >= 6 || (punctuated && words >= 4) {
            sentences.push(trimmed.to_owned());
        }
    };
    for line in capture_body.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || is_stray_capture_line(trimmed) {
            continue;
        }
        let mut current = String::new();
        let mut chars = trimmed.chars().peekable();
        while let Some(ch) = chars.next() {
            current.push(ch);
            if matches!(ch, '.' | '!' | '?') && chars.peek().is_none_or(|next| next.is_whitespace())
            {
                push_candidate(&current, &mut sentences);
                current.clear();
            }
        }
        push_candidate(&current, &mut sentences);
    }
    // A captured page often opens with short title/header lines ("Visual Management - Lean
    // Enterprise Institute") that share the source name with an attribution-only claim. When the
    // capture has a longer sentence, drop those leading short candidates so a title line cannot
    // count as a claim's substantive content.
    if let Some(first_long) = sentences
        .iter()
        .position(|sentence| sentence.split_whitespace().count() >= 8)
    {
        sentences = sentences.split_off(first_long);
    }
    sentences
}

/// Whether `claim` draws substantive content from one capture sentence: it shares at least three
/// distinctive terms and at least half of the sentence's distinctive terms (the same stem/prefix
/// matching as [`claim_unsupported_terms`]). A bare attribution ("X is a term defined in Y's
/// lexicon") fails this test and the capture sentence is added verbatim.
fn claim_covers_capture_sentence(claim: &str, sentence: &str) -> bool {
    let terms = sentence_distinctive_terms(sentence);
    if terms.len() < MIN_SUBSTANTIVE_CAPTURE_TERMS {
        return false;
    }
    let claim_terms = distinctive_terms(claim);
    let matched = terms
        .iter()
        .filter(|term| {
            claim_terms
                .iter()
                .any(|have| terms_match(term.as_str(), have.as_str()))
        })
        .count();
    matched >= MIN_SUBSTANTIVE_CAPTURE_TERMS && matched * 2 >= terms.len()
}

/// The capture's most substantive sentence when the supplied external claims are all thin
/// attribution-only statements (or `None` when a claim already draws substantive content from the
/// capture, or the capture carries no substantive sentence).
///
/// The live B-023 retry defect: a 44-word lean.org definition capture was summarised into
/// "Visual Management is a term defined in the Lean Enterprise Institute lexicon." The
/// unsupported-term guard accepts that claim because it adds no term outside the capture, while
/// the definition itself is absent from the dossier. Compose and merge append the captured
/// sentence verbatim so the writer/verifier have a faithful claim to cite. An empty claim list
/// keeps the existing [`capture_claim_text`] fallback.
pub fn missing_capture_claim_text(claim_texts: &[String], capture_body: &str) -> Option<String> {
    if claim_texts.is_empty() {
        return capture_claim_text(capture_body);
    }
    let sentences = capture_content_sentences(capture_body);
    if sentences.iter().any(|sentence| {
        claim_texts
            .iter()
            .any(|claim| claim_covers_capture_sentence(claim, sentence))
    }) {
        return None;
    }
    let best = sentences
        .into_iter()
        .max_by_key(|sentence| sentence_distinctive_terms(sentence).len())?;
    if sentence_distinctive_terms(&best).len() < MIN_EXTRACTED_CAPTURE_SENTENCE_TERMS {
        return None;
    }
    Some(best)
}

/// Lowercase alphanumeric tokens with length >= 3, excluding stopwords.
fn content_tokens(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split(|ch: char| !ch.is_alphanumeric() && ch != '\'')
        .filter_map(|raw| {
            let token = raw
                .trim_matches('\'')
                .to_ascii_lowercase()
                .trim_end_matches("'s")
                .to_string();
            let core: String = token
                .chars()
                .filter(|ch| ch.is_alphanumeric())
                .collect::<String>();
            if core.chars().count() < 3
                || core.chars().all(|ch| ch.is_ascii_digit())
                || is_stopword(&core)
            {
                None
            } else {
                Some(core)
            }
        })
}

fn is_stopword(token: &str) -> bool {
    matches!(
        token,
        "the"
            | "and"
            | "for"
            | "with"
            | "that"
            | "this"
            | "from"
            | "into"
            | "onto"
            | "over"
            | "under"
            | "about"
            | "above"
            | "below"
            | "between"
            | "among"
            | "through"
            | "within"
            | "without"
            | "against"
            | "during"
            | "before"
            | "after"
            | "while"
            | "because"
            | "although"
            | "though"
            | "unless"
            | "until"
            | "since"
            | "where"
            | "when"
            | "which"
            | "who"
            | "whom"
            | "whose"
            | "what"
            | "why"
            | "how"
            | "there"
            | "here"
            | "then"
            | "than"
            | "also"
            | "only"
            | "just"
            | "very"
            | "more"
            | "most"
            | "some"
            | "such"
            | "many"
            | "much"
            | "each"
            | "every"
            | "both"
            | "either"
            | "neither"
            | "other"
            | "another"
            | "same"
            | "own"
            | "all"
            | "any"
            | "one"
            | "two"
            | "three"
            | "are"
            | "was"
            | "were"
            | "been"
            | "being"
            | "is"
            | "be"
            | "am"
            | "has"
            | "have"
            | "had"
            | "does"
            | "did"
            | "done"
            | "doing"
            | "will"
            | "would"
            | "should"
            | "could"
            | "may"
            | "might"
            | "must"
            | "shall"
            | "can"
            | "not"
            | "but"
            | "its"
            | "it's"
            | "their"
            | "they"
            | "them"
            | "these"
            | "those"
            | "you"
            | "your"
            | "yours"
            | "we"
            | "our"
            | "ours"
            | "he"
            | "she"
            | "him"
            | "her"
            | "his"
            | "hers"
            | "i"
            | "my"
            | "mine"
            | "me"
            | "us"
            | "anyone"
            | "everyone"
            | "someone"
            | "nobody"
            | "everything"
            | "anything"
            | "something"
            | "nothing"
    )
}

/// Source-attribution and reporting vocabulary a faithful paraphrase may use even when the
/// capture wording does not repeat it.
fn is_attribution_word(token: &str) -> bool {
    matches!(
        token,
        "define"
            | "defines"
            | "defined"
            | "defining"
            | "definition"
            | "describe"
            | "describes"
            | "described"
            | "describing"
            | "description"
            | "state"
            | "states"
            | "stated"
            | "stating"
            | "say"
            | "says"
            | "said"
            | "saying"
            | "write"
            | "writes"
            | "wrote"
            | "written"
            | "writing"
            | "argue"
            | "argues"
            | "argued"
            | "arguing"
            | "suggest"
            | "suggests"
            | "suggested"
            | "note"
            | "notes"
            | "noted"
            | "publish"
            | "publishes"
            | "published"
            | "publisher"
            | "lexicon"
            | "entry"
            | "term"
            | "glossary"
            | "article"
            | "post"
            | "page"
            | "site"
            | "source"
            | "report"
            | "reports"
            | "reported"
            | "author"
            | "authors"
            | "according"
            | "framework"
            | "guide"
            | "review"
            | "summary"
            | "edition"
            | "title"
            | "named"
            | "call"
            | "calls"
            | "called"
            | "give"
            | "gives"
            | "given"
            | "provide"
            | "provides"
            | "provided"
            | "allow"
            | "allows"
            | "allowed"
            | "enable"
            | "enables"
            | "enabled"
            | "help"
            | "helps"
            | "helped"
            | "show"
            | "shows"
            | "shown"
            | "showed"
            | "showing"
            | "record"
            | "records"
            | "recorded"
            | "recording"
            | "capture"
            | "captures"
            | "captured"
            | "capturing"
            | "section"
            | "sections"
            | "pages"
            | "chapter"
            | "chapters"
            | "locator"
            | "locators"
            | "url"
            | "urls"
            | "cover"
            | "covers"
            | "covering"
            | "covered"
            | "mean"
            | "means"
            | "meant"
            | "use"
            | "uses"
            | "used"
            | "require"
            | "requires"
            | "required"
            | "involve"
            | "involves"
            | "involved"
            | "include"
            | "includes"
            | "included"
            | "represent"
            | "represents"
            | "consider"
            | "considered"
            | "regard"
            | "regarded"
            | "see"
            | "sees"
            | "seen"
            | "seek"
            | "seeks"
            | "sought"
            | "cite"
            | "cites"
            | "cited"
            | "citing"
            | "citation"
            | "quote"
            | "quotes"
            | "quoted"
    )
}

/// Distinctive content terms of a text (stopwords and source-attribution words removed).
pub fn distinctive_terms(text: &str) -> Vec<String> {
    content_tokens(text)
        .filter(|token| !is_attribution_word(token))
        .collect()
}

/// Whether two terms name the same concept under the light stem/prefix match.
pub fn terms_match(left: &str, right: &str) -> bool {
    token_matches(left, right)
}

/// A light English stem for matching inflected forms without a dictionary dependency.
fn stem(token: &str) -> String {
    let mut stem = token.to_ascii_lowercase();
    if stem.len() > 5 && stem.ends_with("ment") {
        stem.truncate(stem.len() - 4);
    } else if stem.len() > 4 && stem.ends_with("ing") {
        stem.truncate(stem.len() - 3);
    } else if stem.len() > 4 && (stem.ends_with("ies") || stem.ends_with("ied")) {
        stem.truncate(stem.len() - 3);
        stem.push('y');
    } else if stem.len() > 4 && stem.ends_with("ed") {
        stem.truncate(stem.len() - 2);
    } else if stem.len() > 3 && stem.ends_with('s') && !stem.ends_with("ss") {
        stem.truncate(stem.len() - 1);
    }
    stem
}

fn token_matches(claim_token: &str, capture_token: &str) -> bool {
    if claim_token == capture_token {
        return true;
    }
    let left = stem(claim_token);
    let right = stem(capture_token);
    if left == right {
        return true;
    }
    let common = left
        .chars()
        .zip(right.chars())
        .take_while(|(a, b)| a == b)
        .count();
    let shorter = left.chars().count().min(right.chars().count());
    common >= 5 && (common == shorter || common >= 6)
}

/// Whether a short all-uppercase line is a stray scraper artifact rather than page content.
pub fn is_stray_capture_line(line: &str) -> bool {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.len() > 3 {
        return false;
    }
    trimmed.chars().all(|ch| ch.is_ascii_uppercase())
}

/// Remove a stray leading short all-uppercase artifact line (such as `MU`) from captured text
/// while preserving the rest of the Markdown byte-for-byte. A clean capture is returned unchanged.
pub fn clean_capture_text(text: &str) -> String {
    let mut lines: Vec<&str> = text.lines().collect();
    while let Some(first) = lines.first() {
        let trimmed = first.trim();
        if trimmed.is_empty() {
            lines.remove(0);
            continue;
        }
        if is_stray_capture_line(trimmed) {
            lines.remove(0);
            continue;
        }
        break;
    }
    // Preserve a trailing newline style only when the original had one; join with \n.
    let mut out = lines.join("\n");
    if text.ends_with('\n') && !out.ends_with('\n') && !out.is_empty() {
        out.push('\n');
    }
    out
}
