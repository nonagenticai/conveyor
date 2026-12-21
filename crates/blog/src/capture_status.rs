//! Capture status and document-date metadata extracted from a captured source document.
//!
//! A captured design record states its own lifecycle in its header (`Status: design, 2026-12-02`)
//! and a conveyor artefact carries the **observation** date in its `date` field. Keeping the
//! two apart is BLOG-SPEC §5: a design record records what was designed, never built behaviour,
//! and the observation date is not the document's own date. The metadata is extracted from the
//! stored capture body deterministically (never guessed by a model) and written into the
//! dossier artefact's `note`, so slices, verifier candidates, the editor and the fixer all see
//! the same status and document date.
//!
//! The note format is a short semicolon-separated key/value list:
//! `capture_status=design; capture_date=2026-12-02`.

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

    /// True when the capture's status is an unbuilt/design status.
    pub fn status_is_unbuilt(&self) -> bool {
        self.status.as_deref().is_some_and(is_unbuilt_status)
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
    matches!(
        status.trim().to_ascii_lowercase().as_str(),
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
            | "spec"
            | "specification"
            | "wip"
    )
}

fn status_line_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?im)^\s*(?:>\s*)?status\s*:\s*([A-Za-z][A-Za-z0-9_-]*(?:\s+[A-Za-z][A-Za-z0-9_-]*)?)\s*(?:,\s*(\d{4}-\d{2}-\d{2}))?",
        )
        .expect("capture status line regex")
    })
}

fn dated_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?im)\b(?:dated|date)\s*:?\s*(\d{4}-\d{2}-\d{2})\b")
            .expect("capture dated regex")
    })
}

/// Extract the lifecycle status and document date from a captured document body.
///
/// Scans the leading part of the document (the header lines where a record states its status),
/// and falls back to an explicit unbuilt statement such as "records nothing as built" so a design
/// record that omits the status line is still classified as design material. Nothing is inferred
/// when the body carries neither; the caller then treats the status as unknown.
pub fn parse_capture_metadata(body: &str) -> CaptureMetadata {
    // Only the leading lines carry the document's own header; a later "Status:" in prose (an
    // example, a table cell) is not the document's lifecycle status.
    let head: String = body.lines().take(80).collect::<Vec<_>>().join("\n");
    let mut metadata = CaptureMetadata::default();
    if let Some(captures) = status_line_regex().captures(&head) {
        if let Some(status) = captures.get(1) {
            let status = status.as_str().trim().to_ascii_lowercase();
            if !status.is_empty() {
                metadata.status = Some(status);
            }
        }
        if let Some(date) = captures.get(2) {
            metadata.document_date = Some(date.as_str().to_owned());
        }
    }
    if metadata.document_date.is_none()
        && let Some(captures) = dated_regex().captures(&head)
        && let Some(date) = captures.get(1)
    {
        metadata.document_date = Some(date.as_str().to_owned());
    }
    if metadata.status.is_none() {
        let lower = head.to_ascii_lowercase();
        if lower.contains("records nothing as built")
            || lower.contains("not yet built")
            || lower.contains("not built")
            || lower.contains("unbuilt")
        {
            metadata.status = Some("design".to_owned());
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
