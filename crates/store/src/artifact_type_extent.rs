//! WP-EXTENT — the TOGAF chart core-vs-extension extent of a diagram `artifact_type`.
//!
//! The adopted taxonomy (`docs/plans/architecture/preliminary/artifact-taxonomy-and-metadata.md`
//! §1 "Chart groups") records the TOGAF chart's four groups: catalogues, matrices, core diagrams
//! and extension diagrams. The conveyor standard already records catalogues, matrices and
//! diagrams as `artifact_kind`; this module validates the separate core/extension extent carried
//! only by a `diagram` row (`artifact_type.chart_extent`, migration 0263).
//!
//! The chart itself is committed at
//! `docs/conveyor-strategy-architecture-2026-12-19/04-originals/TOGAF-ADM-Non-Agentic-English-Reviewed.pptx`
//! (Slide 58; summary in `03-sources/01-deck-togaf-adm-non-agentic.md`). Catalogues and matrices
//! are their own chart groups, not core/extension diagrams, so an extent applies only to
//! `artifact_kind = "diagram"`. A diagram the committed chart does not place in either group
//! keeps `None` / NULL (unmeasured), never a guessed value.

/// The two valid TOGAF chart diagram extents.
pub const CHART_EXTENTS: [&str; 2] = ["core", "extension"];

/// Why a proposed `(artifact_kind, chart_extent)` pair is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChartExtentError {
    /// The extent is not `core` or `extension`.
    Unknown,
    /// An extent attaches only to a `diagram` row.
    NotDiagram,
}

impl std::fmt::Display for ChartExtentError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unknown => f.write_str("chart_extent must be core or extension"),
            Self::NotDiagram => f.write_str("chart_extent applies only to a diagram artifact type"),
        }
    }
}

impl std::error::Error for ChartExtentError {}

/// True when `extent` is one of the two TOGAF chart diagram extents.
pub fn is_chart_extent(extent: &str) -> bool {
    CHART_EXTENTS.contains(&extent)
}

/// Validate an optional chart extent for a proposed `artifact_type` row.
///
/// `None` is valid for every kind: catalogues and matrices carry no core/extension extent, and a
/// diagram the committed TOGAF chart does not classify stays unmeasured.
pub fn validate_chart_extent(
    artifact_kind: &str,
    chart_extent: Option<&str>,
) -> Result<(), ChartExtentError> {
    let Some(extent) = chart_extent else {
        return Ok(());
    };
    if artifact_kind != "diagram" {
        return Err(ChartExtentError::NotDiagram);
    }
    if !is_chart_extent(extent) {
        return Err(ChartExtentError::Unknown);
    }
    Ok(())
}
