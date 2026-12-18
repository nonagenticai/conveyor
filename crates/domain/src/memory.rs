#![forbid(unsafe_code)]
//! S15's work-package memory rules: the two closed vocabularies, the hot-row write contract and
//! the digest a consolidation job sends to `strata_rag`.
//!
//! Hot rows are the record (they live in `work_package_memory` and are never deleted while the
//! card exists); a digest is derived from them. This module owns the pure part — what a valid row
//! is and exactly what the digest body says — so the store and the job cannot drift apart.
//!
//! ⚠️ The `work-package: <card_id>` header is load-bearing. `strata_rag` deduplicates identical
//! normalized text across sources: without a per-card header, two cards with the same templated
//! note collide and the second gets the first's document, which pruning then deletes.

use chrono::{DateTime, Utc};
use sha2::{Digest as _, Sha256};
use thiserror::Error;
use uuid::Uuid;

/// The fixed first line of every digest body. `strata_rag` dedupe makes this mandatory.
pub const DIGEST_HEADER_PREFIX: &str = "work-package: ";

/// The largest single memory body a caller may write (characters, not bytes).
pub const MAX_BODY_CHARS: usize = 16 * 1024;

/// The largest digest body, in bytes. The upstream document limit is higher; this keeps one
/// consolidation a bounded unit of work and of embedding spend.
pub const MAX_DIGEST_BYTES: usize = 64 * 1024;

/// Appended to a rendered row whose body was shortened to fit [`MAX_DIGEST_BYTES`]. It is part
/// of the deterministic body text so a reader (and a replay) can tell a shortened row apart from
/// an intact one.
pub const TRUNCATION_MARKER: &str = " [truncated]";

/// What a memory row records.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemoryKind {
    /// Something that is true about the work.
    Fact,
    /// Something that was tried (and may have failed).
    Attempt,
    /// A choice, with its reason.
    Decision,
    /// Something that stops progress.
    Blocker,
    /// The derived consolidation row. Only the `memory.consolidate` job writes this kind.
    Digest,
}

impl MemoryKind {
    /// The value the `kind` column CHECK accepts.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Fact => "fact",
            Self::Attempt => "attempt",
            Self::Decision => "decision",
            Self::Blocker => "blocker",
            Self::Digest => "digest",
        }
    }

    /// Parse a stored value. `None` is impossible under the column CHECK.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "fact" => Some(Self::Fact),
            "attempt" => Some(Self::Attempt),
            "decision" => Some(Self::Decision),
            "blocker" => Some(Self::Blocker),
            "digest" => Some(Self::Digest),
            _ => None,
        }
    }
}

/// Who wrote a row. An agent's row is auditable as an agent's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemorySource {
    /// A model-driven executor.
    Agent,
    /// A person.
    Human,
    /// The system (a job, the runner, the conveyor itself).
    System,
}

impl MemorySource {
    /// The value the `source` column CHECK accepts.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Agent => "agent",
            Self::Human => "human",
            Self::System => "system",
        }
    }

    /// Parse a stored value. `None` is impossible under the column CHECK.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "agent" => Some(Self::Agent),
            "human" => Some(Self::Human),
            "system" => Some(Self::System),
            _ => None,
        }
    }
}

/// Why a memory write or a digest build was refused.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum MemoryError {
    /// A row with no text is not a memory.
    #[error("the memory body is empty")]
    EmptyBody,
    /// A body over [`MAX_BODY_CHARS`].
    #[error("the memory body is {len} characters; the maximum is {max}")]
    BodyTooLong {
        /// The supplied length.
        len: usize,
        /// The cap.
        max: usize,
    },
    /// A stored `kind` the vocabulary does not know.
    #[error("unknown memory kind {0:?}")]
    UnknownKind(String),
    /// A stored `source` the vocabulary does not know.
    #[error("unknown memory source {0:?}")]
    UnknownSource(String),
    /// A digest is written only by the consolidation job, never by `memory.remember`.
    #[error("the digest kind is derived and cannot be written by an action")]
    DerivedKind,
    /// Consolidation was asked for a card with no active memory rows (none exist, or every row
    /// was excluded, superseded or expired).
    #[error("there are no active memory rows to consolidate")]
    EmptyDigest,
    /// Even the header and the minimum per-row overhead (line prefix, separator and reserved
    /// truncation marker) cannot fit [`MAX_DIGEST_BYTES`]. Bodies are shortened first, so a long
    /// body (up to 64 KiB of 4-byte UTF-8 characters from [`MAX_BODY_CHARS`]) truncates rather
    /// than failing; this only fires when not even one row's prefix can fit.
    #[error("the digest header and row prefixes exceed the digest cap")]
    DigestTooLarge,
}

/// Validate a `memory.remember` write. A digest is written only by the job, never by the action.
///
/// A self-supersede needs no check here: the row being written does not exist yet, so the id the
/// caller names can only be an earlier row (the store refuses one from another card).
pub fn validate_remember(
    kind: MemoryKind,
    _source: MemorySource,
    body: &str,
) -> Result<(), MemoryError> {
    if kind == MemoryKind::Digest {
        return Err(MemoryError::DerivedKind);
    }
    let body = body.trim();
    if body.is_empty() {
        return Err(MemoryError::EmptyBody);
    }
    if body.chars().count() > MAX_BODY_CHARS {
        return Err(MemoryError::BodyTooLong {
            len: body.chars().count(),
            max: MAX_BODY_CHARS,
        });
    }
    Ok(())
}

/// One hot row, as the consolidation query returns it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemoryLine {
    /// The row id.
    pub id: Uuid,
    /// What it records.
    pub kind: MemoryKind,
    /// Who wrote it.
    pub source: MemorySource,
    /// The text.
    pub body: String,
    /// When it was written.
    pub created_at: DateTime<Utc>,
}

/// One earlier step of a run, as the Memory section renders it (S21 step 7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepMemoryLine {
    /// The semantic identity `<position>.<attempt>` — stable across a replay, unlike the row uuid.
    pub id: String,
    /// `run_step.action`.
    pub action: String,
    /// `succeeded` or `failed` — the only statuses an earlier step can carry here.
    pub status: String,
    /// The stored output's text, its compact JSON, or the error.
    pub body: String,
}

/// The digest a consolidation job ingests, and the row facts the caller records.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Digest {
    /// The exact document body: the header line, then one line per included row.
    pub body: String,
    /// The rows the digest covers, oldest first.
    pub row_ids: Vec<Uuid>,
    /// The newest included row — the caller's dedupe identity.
    pub last_row_id: Uuid,
    /// True when at least one rendered row was shortened (or, in the extreme fallback, dropped)
    /// to stay under [`MAX_DIGEST_BYTES`].
    pub truncated: bool,
    /// Every row the query offered, including any dropped ones.
    pub rows_offered: usize,
    /// The number of rows actually rendered into the body.
    pub rows_kept: usize,
    /// Rows dropped only when even their empty lines cannot fit the byte cap (oldest first).
    pub dropped_row_ids: Vec<Uuid>,
    /// SHA-256 over the ordered active rows (identity, kind, source, timestamp and body). An
    /// unchanged set of active rows hashes identically, which makes a rebuild a no-op.
    pub content_hash: String,
}

/// SHA-256 over the ordered active rows. It covers the full row, not the truncated body, so a
/// rebuild is a no-op only when the active memory itself is unchanged.
pub fn rows_content_hash(rows: &[MemoryLine]) -> String {
    let mut ordered: Vec<&MemoryLine> = rows.iter().collect();
    ordered.sort_by_key(|row| (row.created_at, row.id));
    let mut hasher = Sha256::new();
    for row in ordered {
        hasher.update(row.id.as_bytes());
        hasher.update([0u8]);
        hasher.update(row.kind.as_str().as_bytes());
        hasher.update([0u8]);
        hasher.update(row.source.as_str().as_bytes());
        hasher.update([0u8]);
        hasher.update(row.created_at.timestamp_micros().to_le_bytes());
        hasher.update((row.body.len() as u64).to_le_bytes());
        hasher.update(row.body.as_bytes());
    }
    let digest = hasher.finalize();
    let mut hash = String::with_capacity(64);
    use std::fmt::Write as _;
    for byte in digest {
        let _ = write!(hash, "{byte:02x}");
    }
    hash
}

/// Build the digest body for one work package.
///
/// Rows are rendered oldest first. To include **every** active row within [`MAX_DIGEST_BYTES`],
/// the byte budget is shared fairly across rows and individual bodies are shortened on a UTF-8
/// character boundary with [`TRUNCATION_MARKER`] appended; only when even the empty prefixes
/// cannot fit are the oldest rows dropped (recorded in `dropped_row_ids`). The result is
/// deterministic for the same rows, which is what makes a replay write no second document.
pub fn digest(card_id: Uuid, rows: &[MemoryLine]) -> Result<Digest, MemoryError> {
    if rows.is_empty() {
        return Err(MemoryError::EmptyDigest);
    }

    let mut ordered: Vec<&MemoryLine> = rows.iter().collect();
    ordered.sort_by_key(|row| (row.created_at, row.id));
    let rows_offered = ordered.len();
    let content_hash = rows_content_hash(rows);
    let header = format!("{DIGEST_HEADER_PREFIX}{card_id}");

    let prefixes: Vec<String> = ordered.iter().map(|row| line_prefix(row)).collect();
    let marker_len = TRUNCATION_MARKER.len();

    // Reserve the marker for every row so a shortened row can always carry one. If even the
    // header, prefixes, line separators and reserved markers exceed the cap, drop the oldest
    // rows (the safety fallback; ordinary truncation shortens bodies instead).
    let mut start = 0usize;
    let mut overhead = header.len()
        + ordered.len() * (1 + marker_len)
        + prefixes.iter().map(String::len).sum::<usize>();
    let mut dropped_row_ids = Vec::new();
    while start < ordered.len() && overhead > MAX_DIGEST_BYTES {
        overhead -= 1 + marker_len + prefixes[start].len();
        dropped_row_ids.push(ordered[start].id);
        start += 1;
    }
    let kept: Vec<&MemoryLine> = ordered[start..].to_vec();
    let kept_prefixes = &prefixes[start..];
    if kept.is_empty() {
        return Err(MemoryError::DigestTooLarge);
    }

    let escaped: Vec<String> = kept.iter().map(|row| escape_body(&row.body)).collect();
    let n = kept.len();
    // Bytes available for the escaped bodies after the header, prefixes, separators and one
    // reserved marker per row.
    let content_budget = MAX_DIGEST_BYTES.saturating_sub(
        header.len() + n + kept_prefixes.iter().map(String::len).sum::<usize>() + n * marker_len,
    );

    // Water-filling: a short row keeps its whole body and returns its unused share to the
    // longer rows; the remaining rows share what is left evenly and are truncated if needed.
    let mut caps = vec![0usize; n];
    let mut open: Vec<usize> = (0..n).collect();
    let mut remaining = content_budget;
    while !open.is_empty() {
        let share = remaining / open.len();
        let mut finished = Vec::new();
        for &index in &open {
            if escaped[index].len() <= share {
                caps[index] = escaped[index].len();
                remaining -= escaped[index].len();
                finished.push(index);
            }
        }
        if finished.is_empty() {
            for &index in &open {
                caps[index] = share;
            }
            break;
        }
        open.retain(|index| !finished.contains(index));
    }

    let mut truncated = !dropped_row_ids.is_empty();
    let mut lines = Vec::with_capacity(kept.len() + 1);
    lines.push(header);
    for index in 0..kept.len() {
        let content = if escaped[index].len() > caps[index] {
            truncated = true;
            format!(
                "{}{TRUNCATION_MARKER}",
                truncate_utf8(&escaped[index], caps[index])
            )
        } else {
            escaped[index].clone()
        };
        lines.push(format!("{}{content}", kept_prefixes[index]));
    }
    let body = lines.join("\n");
    let last_row_id = kept.last().expect("kept is non-empty").id;
    Ok(Digest {
        body,
        row_ids: kept.iter().map(|row| row.id).collect(),
        last_row_id,
        truncated,
        rows_offered,
        rows_kept: kept.len(),
        dropped_row_ids,
        content_hash,
    })
}

/// One digest line's fixed prefix (`- [kind/source] `).
fn line_prefix(row: &MemoryLine) -> String {
    format!("- [{}/{}] ", row.kind.as_str(), row.source.as_str())
}

/// Escape newlines so a multi-line body stays one record per row.
fn escape_body(body: &str) -> String {
    body.trim()
        .replace("\r\n", "\\n")
        .replace(['\n', '\r'], "\\n")
}

/// Truncate a UTF-8 string to at most `max_bytes`, never splitting a character.
fn truncate_utf8(text: &str, max_bytes: usize) -> &str {
    if text.len() <= max_bytes {
        return text;
    }
    let mut end = max_bytes;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

/// The upstream `source_id` every digest for this card uses.
pub fn digest_source_id(card_id: Uuid) -> String {
    format!("conveyor:work:{card_id}")
}

/// The upstream `source_run` a consolidation writes under. The id is the consolidation's own,
/// so `except_run` can keep the new document and prune every older one.
pub fn digest_source_run(consolidation_id: Uuid) -> String {
    consolidation_id.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn at(seconds: i64) -> DateTime<Utc> {
        Utc.timestamp_opt(seconds, 0).single().expect("valid")
    }

    fn line(id: u8, kind: MemoryKind, source: MemorySource, body: &str, at_s: i64) -> MemoryLine {
        MemoryLine {
            id: Uuid::from_u128(id as u128),
            kind,
            source,
            body: body.to_owned(),
            created_at: at(at_s),
        }
    }

    #[test]
    fn vocabularies_round_trip_and_reject_unknown_values() {
        for kind in [
            MemoryKind::Fact,
            MemoryKind::Attempt,
            MemoryKind::Decision,
            MemoryKind::Blocker,
            MemoryKind::Digest,
        ] {
            assert_eq!(MemoryKind::parse(kind.as_str()), Some(kind));
        }
        for source in [
            MemorySource::Agent,
            MemorySource::Human,
            MemorySource::System,
        ] {
            assert_eq!(MemorySource::parse(source.as_str()), Some(source));
        }
        assert_eq!(MemoryKind::parse("opinion"), None);
        assert_eq!(MemorySource::parse("robot"), None);
    }

    #[test]
    fn a_remember_write_needs_text_and_refuses_the_derived_kind() {
        assert_eq!(
            validate_remember(MemoryKind::Fact, MemorySource::Agent, "   "),
            Err(MemoryError::EmptyBody)
        );
        assert_eq!(
            validate_remember(MemoryKind::Digest, MemorySource::System, "x"),
            Err(MemoryError::DerivedKind)
        );
        assert!(validate_remember(MemoryKind::Fact, MemorySource::Agent, "ok").is_ok());
    }

    #[test]
    fn the_header_is_the_first_line_and_rows_are_oldest_first() {
        let card = Uuid::from_u128(7);
        let rows = vec![
            line(2, MemoryKind::Decision, MemorySource::Human, "chose B", 200),
            line(1, MemoryKind::Fact, MemorySource::Agent, "found A", 100),
        ];
        let digest = digest(card, &rows).expect("digest");
        assert_eq!(
            digest.body,
            format!("work-package: {card}\n- [fact/agent] found A\n- [decision/human] chose B")
        );
        assert_eq!(digest.row_ids, vec![rows[1].id, rows[0].id]);
        assert_eq!(digest.last_row_id, rows[0].id);
        assert!(!digest.truncated);
        assert_eq!(digest.rows_offered, 2);
        assert_eq!(digest.rows_kept, 2);
        assert!(digest.dropped_row_ids.is_empty());
        assert_eq!(digest.content_hash.len(), 64);
    }

    #[test]
    fn a_multiline_body_stays_one_line() {
        let rows = vec![line(
            1,
            MemoryKind::Blocker,
            MemorySource::System,
            "line one\nline two",
            100,
        )];
        let digest = digest(Uuid::from_u128(7), &rows).expect("digest");
        assert!(
            digest
                .body
                .ends_with("- [blocker/system] line one\\nline two")
        );
        assert_eq!(digest.body.lines().count(), 2);
    }

    #[test]
    fn truncation_shortens_bodies_and_keeps_every_row() {
        let card = Uuid::from_u128(7);
        let big = "x".repeat(MAX_DIGEST_BYTES / 2);
        let rows = vec![
            line(1, MemoryKind::Fact, MemorySource::Agent, &big, 100),
            line(2, MemoryKind::Fact, MemorySource::Agent, &big, 200),
            line(3, MemoryKind::Fact, MemorySource::Agent, &big, 300),
        ];
        let digest = digest(card, &rows).expect("digest");
        assert!(digest.truncated);
        assert_eq!(digest.rows_offered, 3);
        assert_eq!(digest.rows_kept, 3);
        assert!(digest.dropped_row_ids.is_empty());
        assert_eq!(digest.row_ids, vec![rows[0].id, rows[1].id, rows[2].id]);
        assert!(
            digest.body.len() <= MAX_DIGEST_BYTES,
            "{}",
            digest.body.len()
        );
        assert!(digest.body.starts_with(&format!("work-package: {card}\n")));
        assert_eq!(
            digest.body.matches(TRUNCATION_MARKER).count(),
            3,
            "every shortened row carries the marker"
        );
    }

    #[test]
    fn multibyte_bodies_truncate_on_character_boundaries_within_the_byte_cap() {
        let card = Uuid::from_u128(7);
        // 16 KiB characters of a 4-byte code point = 64 KiB of UTF-8 before any line prefix.
        let body = "😀".repeat(MAX_BODY_CHARS);
        let rows = vec![line(1, MemoryKind::Fact, MemorySource::Agent, &body, 100)];
        let digest = digest(card, &rows).expect("a 4-byte body must truncate, not fail");
        assert!(digest.truncated);
        assert_eq!(digest.rows_kept, 1);
        assert!(digest.body.len() <= MAX_DIGEST_BYTES);
        assert!(digest.body.contains(TRUNCATION_MARKER));
        // The body is valid UTF-8 by construction; every character survived intact.
        assert!(std::str::from_utf8(digest.body.as_bytes()).is_ok());
    }

    #[test]
    fn the_extreme_fallback_drops_the_oldest_rows_and_records_them() {
        let card = Uuid::from_u128(7);
        let rows: Vec<MemoryLine> = (0..2400u128)
            .map(|index| MemoryLine {
                id: Uuid::from_u128(1000 + index),
                kind: MemoryKind::Fact,
                source: MemorySource::Agent,
                body: "x".to_owned(),
                created_at: at(1000 + i64::try_from(index).expect("fits i64")),
            })
            .collect();
        let digest = digest(card, &rows).expect("digest");
        assert!(digest.truncated);
        assert_eq!(digest.rows_offered, 2400);
        assert_eq!(
            digest.rows_kept,
            2400 - digest.dropped_row_ids.len(),
            "every non-dropped row is kept"
        );
        assert!(
            !digest.dropped_row_ids.is_empty(),
            "the byte cap forces the oldest rows out"
        );
        let dropped = digest.dropped_row_ids.len();
        let expected_dropped: Vec<Uuid> = rows[..dropped].iter().map(|row| row.id).collect();
        assert_eq!(
            digest.dropped_row_ids, expected_dropped,
            "the dropped rows are the oldest ones, in order"
        );
        let kept: Vec<Uuid> = rows[dropped..].iter().map(|row| row.id).collect();
        assert_eq!(digest.row_ids, kept, "kept rows stay oldest first");
        assert_eq!(
            digest.last_row_id,
            rows.last().expect("rows").id,
            "the newest row is kept and is the dedupe identity"
        );
        assert!(
            digest.body.len() <= MAX_DIGEST_BYTES,
            "{} > {MAX_DIGEST_BYTES}",
            digest.body.len()
        );
        assert!(
            digest.body.starts_with(&format!("work-package: {card}\n")),
            "the header is present"
        );
        assert_eq!(digest.content_hash, rows_content_hash(&rows));
        assert!(
            digest.body.contains(TRUNCATION_MARKER),
            "the remaining rows are shortened to fit"
        );

        // Derive the drop count from the cap math: every row carries the same overhead (line
        // separator, reserved truncation marker and prefix), so the oldest rows are dropped one
        // by one until that overhead fits the cap.
        let prefix_len = line_prefix(&rows[0]).len();
        let header_len = format!("{DIGEST_HEADER_PREFIX}{card}").len();
        let per_row = 1 + TRUNCATION_MARKER.len() + prefix_len;
        let mut overhead = header_len + rows.len() * per_row;
        let mut expected_dropped = 0usize;
        while overhead > MAX_DIGEST_BYTES {
            overhead -= per_row;
            expected_dropped += 1;
        }
        assert_eq!(
            digest.dropped_row_ids.len(),
            expected_dropped,
            "exactly the rows that bring the overhead under the cap are dropped"
        );
    }

    #[test]
    fn the_digest_truncates_at_the_exact_byte_cap_boundary() {
        let card = Uuid::from_u128(7);
        let header_len = format!("{DIGEST_HEADER_PREFIX}{card}").len();
        let prefix_len =
            line_prefix(&line(1, MemoryKind::Fact, MemorySource::Agent, "", 100)).len();
        // One truncation marker is reserved for every row, so the largest intact body leaves
        // that reservation unused; one byte more forces truncation and fills the cap exactly.
        let max_intact = MAX_DIGEST_BYTES - header_len - 1 - prefix_len - TRUNCATION_MARKER.len();

        let fits = "x".repeat(max_intact);
        let rows = vec![line(1, MemoryKind::Fact, MemorySource::Agent, &fits, 100)];
        let at_boundary = digest(card, &rows).expect("digest at the boundary");
        assert!(
            !at_boundary.truncated,
            "a body at the exact content budget is intact"
        );
        assert!(!at_boundary.body.contains(TRUNCATION_MARKER));
        assert_eq!(
            at_boundary.body.len(),
            MAX_DIGEST_BYTES - TRUNCATION_MARKER.len()
        );

        let over = "x".repeat(max_intact + 1);
        let rows = vec![line(1, MemoryKind::Fact, MemorySource::Agent, &over, 100)];
        let over_boundary = digest(card, &rows).expect("digest one byte over the boundary");
        assert!(over_boundary.truncated, "one byte more forces truncation");
        assert_eq!(over_boundary.body.matches(TRUNCATION_MARKER).count(), 1);
        assert_eq!(over_boundary.body.len(), MAX_DIGEST_BYTES);
        assert!(over_boundary.body.len() <= MAX_DIGEST_BYTES);
        assert!(
            over_boundary
                .body
                .starts_with(&format!("work-package: {card}\n"))
        );
    }

    #[test]
    fn truncation_keeps_a_short_row_intact_and_marks_only_the_long_row() {
        let card = Uuid::from_u128(7);
        let short = "keep me";
        let long = "😀".repeat(MAX_BODY_CHARS);
        let rows = vec![
            line(1, MemoryKind::Fact, MemorySource::Agent, short, 100),
            line(2, MemoryKind::Fact, MemorySource::Agent, &long, 200),
        ];
        let digest = digest(card, &rows).expect("digest");
        assert!(digest.truncated);
        assert_eq!(digest.rows_offered, 2);
        assert_eq!(digest.rows_kept, 2, "the short body keeps the whole row");
        assert!(digest.dropped_row_ids.is_empty());
        assert!(digest.body.len() <= MAX_DIGEST_BYTES);
        let lines: Vec<&str> = digest.body.lines().collect();
        let expected_short = format!("- [fact/agent] {short}");
        assert_eq!(
            lines.get(1).copied(),
            Some(expected_short.as_str()),
            "the short row is rendered verbatim: {}",
            digest.body
        );
        let long_line = lines.get(2).expect("the long row line");
        assert!(
            long_line.starts_with("- [fact/agent] "),
            "the long row keeps its prefix: {long_line}"
        );
        assert!(
            long_line.ends_with(TRUNCATION_MARKER),
            "only the long row is marked: {long_line}"
        );
        assert_eq!(
            digest.body.matches(TRUNCATION_MARKER).count(),
            1,
            "exactly one row is shortened: {}",
            digest.body
        );
        assert!(
            !digest.body.contains(&long),
            "the full long body does not fit"
        );
        assert_eq!(digest.row_ids, vec![rows[0].id, rows[1].id]);
    }

    #[test]
    fn the_content_hash_changes_only_when_the_active_rows_change() {
        let card = Uuid::from_u128(7);
        let rows = vec![
            line(1, MemoryKind::Fact, MemorySource::Agent, "same", 100),
            line(2, MemoryKind::Decision, MemorySource::Human, "other", 200),
        ];
        let first = digest(card, &rows).expect("digest");
        let second = digest(card, &rows).expect("digest");
        assert_eq!(first.content_hash, second.content_hash);
        assert_eq!(first.content_hash, rows_content_hash(&rows));

        // The hash is canonical: reordering the input rows leaves it unchanged.
        let reordered = vec![rows[1].clone(), rows[0].clone()];
        assert_eq!(rows_content_hash(&rows), rows_content_hash(&reordered));
        assert_eq!(first.content_hash, rows_content_hash(&reordered));

        // Every identity field is covered, not only the body.
        let mut body = rows.clone();
        body[0].body = "diff".to_owned();
        assert_ne!(first.content_hash, rows_content_hash(&body));
        let mut kind = rows.clone();
        kind[0].kind = MemoryKind::Attempt;
        assert_ne!(first.content_hash, rows_content_hash(&kind));
        let mut source = rows.clone();
        source[0].source = MemorySource::System;
        assert_ne!(first.content_hash, rows_content_hash(&source));
        let mut created_at = rows.clone();
        created_at[0].created_at = at(101);
        assert_ne!(first.content_hash, rows_content_hash(&created_at));
        let mut id = rows.clone();
        id[0].id = Uuid::from_u128(99);
        assert_ne!(first.content_hash, rows_content_hash(&id));
    }

    #[test]
    fn an_empty_set_is_not_a_digest() {
        assert_eq!(
            digest(Uuid::from_u128(7), &[]),
            Err(MemoryError::EmptyDigest)
        );
    }

    #[test]
    fn source_identifiers_are_scoped_to_the_card_and_the_run() {
        let card = Uuid::from_u128(7);
        let consolidation = Uuid::from_u128(9);
        assert_eq!(digest_source_id(card), format!("conveyor:work:{card}"));
        assert_eq!(digest_source_run(consolidation), consolidation.to_string());
    }
}
