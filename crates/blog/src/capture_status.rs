//! Capture status and document-date metadata extracted from a captured source document.
//!
//! A captured design record states its own lifecycle in its header (`Status: design, 2026-12-02`)
//! or a specification header (`**Date:** 2026-11-11 · **Status:** adopted 2026-11-26`), and a
//! conveyor artefact carries the **observation** date in its `date` field. Keeping the two apart is
//! BLOG-SPEC §5: a design or requirement record records what was designed or required, never built
//! behaviour, and the observation date is not the document's own date. The metadata is extracted
//! from the stored capture body deterministically (never guessed by a model) and written into the
//! dossier artefact's `note`, so slices, verifier candidates, the editor and the fixer all see
//! the same status and document date.
//!
//! The note format is a short semicolon-separated key/value list:
//! `capture_status=design; capture_date=2026-12-02` (or `capture_status=adopted;
//! capture_date=2026-11-11` for an adopted specification).

use std::collections::BTreeMap;
use std::sync::OnceLock;

use regex::Regex;

use crate::model::Dossier;

/// The key that records the source document's lifecycle status in an artefact note.
pub const CAPTURE_STATUS_KEY: &str = "capture_status";
/// The key that records the source document's own date in an artefact note.
pub const CAPTURE_DATE_KEY: &str = "capture_date";

/// What a captured source document says about its own status and date.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CaptureMetadata {
    /// The document lifecycle status, lower-cased (`design`, `built`, `live`, …).
    pub status: Option<String>,
    /// The document's own ISO `YYYY-MM-DD` date, when the capture states one.
    pub document_date: Option<String>,
}

impl CaptureMetadata {
    /// True when the capture yielded neither a status nor a document date.
    pub fn is_empty(&self) -> bool {
        self.status.is_none() && self.document_date.is_none()
    }

    /// True when the capture's status is an unbuilt/design/requirement status.
    pub fn status_is_unbuilt(&self) -> bool {
        self.status.as_deref().is_some_and(is_unbuilt_status)
    }

    /// True when the capture's status is a requirement/specification status (design material,
    /// never evidence of a built state).
    pub fn status_is_requirement(&self) -> bool {
        self.status.as_deref().is_some_and(is_requirement_status)
    }

    /// The canonical note fragment (`capture_status=design; capture_date=2026-12-02`).
    pub fn canonical_note(&self) -> Option<String> {
        let mut parts = Vec::new();
        if let Some(status) = &self.status {
            parts.push(format!("{CAPTURE_STATUS_KEY}={status}"));
        }
        if let Some(date) = &self.document_date {
            parts.push(format!("{CAPTURE_DATE_KEY}={date}"));
        }
        (!parts.is_empty()).then(|| parts.join("; "))
    }

    /// Parse metadata back out of an artefact note.
    pub fn from_note(note: &str) -> Self {
        let mut metadata = Self::default();
        for part in note.split(';') {
            let Some((key, value)) = part.trim().split_once('=') else {
                continue;
            };
            let key = key.trim().to_ascii_lowercase();
            let value = value.trim();
            if value.is_empty() {
                continue;
            }
            match key.as_str() {
                CAPTURE_STATUS_KEY => {
                    metadata.status = Some(value.to_ascii_lowercase());
                }
                CAPTURE_DATE_KEY => {
                    metadata.document_date = Some(value.to_owned());
                }
                _ => {}
            }
        }
        metadata
    }
}

/// Whether a status names material that is designed/planned but not built.
///
/// BLOG-SPEC §5: no article may describe behaviour that is not built. A source that declares
/// itself `design`, `planned`, `proposed`, `draft`, `concept`, `unbuilt` or `wip` is design
/// material, not evidence of shipped behaviour.
pub fn is_unbuilt_status(status: &str) -> bool {
    let normalized = status.trim().to_ascii_lowercase();
    if matches!(
        normalized.as_str(),
        "design"
            | "designed"
            | "planned"
            | "proposed"
            | "proposal"
            | "draft"
            | "concept"
            | "unbuilt"
            | "not-built"
            | "not_built"
            | "not built"
            | "not yet built"
            | "not-yet-built"
            | "under design"
            | "proposed design"
            | "design proposal"
            | "design draft"
            | "spec"
            | "specification"
            | "adopted"
            | "adopted requirement"
            | "adopted requirements"
            | "adopted spec"
            | "adopted specification"
            | "requirement"
            | "requirements"
            | "requirement specification"
            | "wip"
    ) {
        return true;
    }
    // A short status phrase naming design material is unbuilt unless it also names a shipped
    // state ("design review complete", "design live"). This accepts "Status: design document".
    let words: Vec<&str> = normalized.split_whitespace().collect();
    if words.is_empty() || words.len() > 4 {
        return false;
    }
    let unbuilt = words.iter().any(|word| {
        matches!(
            *word,
            "design"
                | "designed"
                | "planned"
                | "proposed"
                | "proposal"
                | "draft"
                | "concept"
                | "unbuilt"
                | "wip"
                | "spec"
                | "specification"
                | "adopted"
                | "requirement"
                | "requirements"
        )
    });
    let shipped = words.iter().any(|word| {
        matches!(
            *word,
            "built"
                | "live"
                | "shipped"
                | "implemented"
                | "deployed"
                | "production"
                | "complete"
                | "active"
                | "running"
        )
    });
    unbuilt && !shipped
}

/// Whether a status names a requirement/specification (adopted or unbuilt) rather than a built
/// state. The deterministic requirement-vs-built guard uses this to refuse present-tense claims
/// backed only by an adopted spec or requirement record.
pub fn is_requirement_status(status: &str) -> bool {
    let normalized = status.trim().to_ascii_lowercase();
    if matches!(
        normalized.as_str(),
        "adopted"
            | "adopted requirement"
            | "adopted requirements"
            | "adopted spec"
            | "adopted specification"
            | "requirement"
            | "requirements"
            | "requirement specification"
            | "spec"
            | "specification"
            | "specified"
    ) {
        return true;
    }
    normalized.starts_with("adopted ")
}

fn status_line_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?im)(?:^|[·|;][ \t]*)\*{0,2}status\*{0,2}[ \t]*:[ \t]*\*{0,2}[ \t]*([A-Za-z][A-Za-z0-9_-]*(?:[ \t]+[A-Za-z][A-Za-z0-9_-]*){0,3})(?:[ \t]*(?:,|[·|])?[ \t]*(\d{4}-\d{2}-\d{2}))?",
        )
        .expect("capture status line regex")
    })
}

fn date_field_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?im)(?:^|[·|;][ \t]*)\*{0,2}(?:date|dated)\*{0,2}[ \t]*:[ \t]*\*{0,2}[ \t]*(\d{4}-\d{2}-\d{2})",
        )
        .expect("capture date field regex")
    })
}

fn dated_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?im)^\s*(?:>\s*)?(?:dated|date)\s*:?\s*(\d{4}-\d{2}-\d{2})\s*\.?\s*$")
            .expect("capture dated regex")
    })
}

fn heading_date_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?m)^\s*#\s+.*?(?:[(—–-]\s*)?(\d{4}-\d{2}-\d{2})\b")
            .expect("heading date regex")
    })
}

/// Extract the lifecycle status and document date from a captured document body.
///
/// Scans the leading part of the document (the header lines where a record states its status),
/// and falls back to an explicit unbuilt statement such as "records nothing as built" so a design
/// record that omits the status line is still classified as design material. Nothing is inferred
/// when the body carries neither; the caller then treats the status as unknown.
pub fn parse_capture_metadata(body: &str) -> CaptureMetadata {
    // Only the leading header block carries the document's own lifecycle status and date; a later
    // "Status:" in prose (an example, a table cell) is not the document's status. A specification
    // such as SPEC_V2 places its metadata line after a short title/prelude (line 19).
    const HEADER_SCAN_LINES: usize = 40;
    let head: String = body
        .lines()
        .take(HEADER_SCAN_LINES)
        .collect::<Vec<_>>()
        .join("\n");
    let mut metadata = CaptureMetadata::default();
    let mut status_date = None;
    if let Some(captures) = status_line_regex().captures(&head) {
        if let Some(status) = captures.get(1) {
            let status = status
                .as_str()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .to_ascii_lowercase();
            if !status.is_empty() {
                metadata.status = Some(status);
            }
        }
        if let Some(date) = captures.get(2) {
            status_date = Some(date.as_str().to_owned());
        }
    }
    if let Some(captures) = date_field_regex().captures(&head)
        && let Some(date) = captures.get(1)
    {
        metadata.document_date = Some(date.as_str().to_owned());
    }
    if metadata.document_date.is_none() {
        metadata.document_date = status_date;
    }
    if metadata.document_date.is_none()
        && let Some(captures) = dated_regex().captures(&head)
        && let Some(date) = captures.get(1)
    {
        metadata.document_date = Some(date.as_str().to_owned());
    }
    if metadata.document_date.is_none()
        && let Some(captures) = heading_date_regex().captures(&head)
        && let Some(date) = captures.get(1)
    {
        metadata.document_date = Some(date.as_str().to_owned());
    }
    if metadata.status.is_none() {
        // Only an explicit design-record statement in the opening lines may classify a capture
        // without a Status header; a live document mentioning "not built" in prose must not.
        let early = body
            .lines()
            .take(HEADER_SCAN_LINES)
            .collect::<Vec<_>>()
            .join("\n")
            .to_ascii_lowercase();
        if early.contains("records nothing as built")
            || early.contains("unbuilt design")
            || early.contains("design record, not built")
        {
            metadata.status = Some("design".to_owned());
        } else if early.contains("records the requirement, not a built state") {
            metadata.status = Some("requirement".to_owned());
        }
    }
    metadata
}

/// Attach capture metadata to an artefact note, preserving any unrelated existing note text.
///
/// The canonical keys always win: a note that already carries a stale `capture_status` is
/// replaced rather than duplicated.
pub fn annotate_note(existing: Option<&str>, metadata: &CaptureMetadata) -> Option<String> {
    let Some(canonical) = metadata.canonical_note() else {
        return existing.map(str::to_owned);
    };
    let Some(existing) = existing.map(str::trim).filter(|note| !note.is_empty()) else {
        return Some(canonical);
    };
    // Drop any prior capture_status/capture_date pairs from the existing note, then append the
    // canonical pair once.
    let retained: Vec<&str> = existing
        .split(';')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .filter(|part| {
            let key = part
                .split_once('=')
                .map(|(key, _)| key.trim().to_ascii_lowercase());
            !matches!(
                key.as_deref(),
                Some(CAPTURE_STATUS_KEY) | Some(CAPTURE_DATE_KEY)
            )
        })
        .collect();
    if retained.is_empty() {
        Some(canonical)
    } else {
        Some(format!("{}; {canonical}", retained.join("; ")))
    }
}

/// Apply per-source capture metadata to every artefact whose claim belongs to that source.
///
/// The source map is keyed by source id. An artefact whose claim resolves to no source is left
/// untouched; an artefact already carrying the canonical metadata keeps one copy.
pub fn apply_to_dossier(
    dossier: &mut Dossier,
    metadata_by_source: &BTreeMap<String, CaptureMetadata>,
) {
    if metadata_by_source.is_empty() {
        return;
    }
    let mut claim_source: BTreeMap<String, String> = BTreeMap::new();
    let mut claim_text_source: BTreeMap<String, String> = BTreeMap::new();
    for source in &dossier.source {
        for claim in &source.claim {
            let id = claim
                .stable_id
                .clone()
                .unwrap_or_else(|| claim.content_id(&dossier.meta.slug, &source.id));
            claim_source.insert(id, source.id.clone());
            claim_text_source
                .entry(crate::normalize(&claim.text))
                .or_insert_with(|| source.id.clone());
        }
    }
    for artefact in &mut dossier.artefact {
        let source_id = claim_source.get(&artefact.claim).cloned().or_else(|| {
            claim_text_source
                .get(&crate::normalize(&artefact.claim))
                .cloned()
        });
        let Some(metadata) = source_id
            .as_deref()
            .and_then(|id| metadata_by_source.get(id))
        else {
            continue;
        };
        if metadata.is_empty() {
            continue;
        }
        artefact.note = annotate_note(artefact.note.as_deref(), metadata);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_design_header_status_and_date() {
        let body = "# Presence — the design record\n\nStatus: design, 2026-12-02. Owner requirement: x\n\nIt records nothing as built; the parts land on the unit's own branch.\n";
        let meta = parse_capture_metadata(body);
        assert_eq!(meta.status.as_deref(), Some("design"));
        assert_eq!(meta.document_date.as_deref(), Some("2026-12-02"));
        assert!(meta.status_is_unbuilt());
    }

    #[test]
    fn parses_a_multiword_unbuilt_status_and_ignores_prose_dates() {
        let body =
            "# Design note\n\nStatus: not yet built, 2026-12-02\n\nUpdated date: 2026-12-05\n";
        let meta = parse_capture_metadata(body);
        assert_eq!(meta.status.as_deref(), Some("not yet built"));
        assert_eq!(meta.document_date.as_deref(), Some("2026-12-02"));
        assert!(meta.status_is_unbuilt());
    }

    #[test]
    fn a_live_document_mentioning_not_built_prose_is_not_design() {
        let body = "# Live service report\n\nStatus: live, 2026-12-02\n\nThe roadmap lists features not built yet; the service is live.\n";
        let meta = parse_capture_metadata(body);
        assert_eq!(meta.status.as_deref(), Some("live"));
        assert!(!meta.status_is_unbuilt());
        let headerless = "# Live service report\n\nFeatures not yet built are listed below.\n";
        let meta = parse_capture_metadata(headerless);
        assert!(!meta.status_is_unbuilt(), "{meta:?}");
        let design_record = "# Design note\n\nIt records nothing as built.\n";
        let meta = parse_capture_metadata(design_record);
        assert!(meta.status_is_unbuilt(), "{meta:?}");
    }

    #[test]
    fn a_design_document_status_is_unbuilt() {
        let meta = parse_capture_metadata("Status: design document, 2026-12-02");
        assert_eq!(meta.status.as_deref(), Some("design document"));
        assert!(meta.status_is_unbuilt());
        assert_eq!(meta.document_date.as_deref(), Some("2026-12-02"));
    }

    #[test]
    fn notes_round_trip_and_preserve_other_text() {
        let meta = CaptureMetadata {
            status: Some("design".to_owned()),
            document_date: Some("2026-12-02".to_owned()),
        };
        let note = annotate_note(Some("section: §1 Presence"), &meta).expect("note");
        let parsed = CaptureMetadata::from_note(&note);
        assert_eq!(parsed, meta);
        assert!(note.contains("section: §1 Presence"));
        let again = annotate_note(Some(&note), &meta).expect("note");
        assert_eq!(again, note, "re-applying does not duplicate the metadata");
    }
}
