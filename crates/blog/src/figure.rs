//! R02 (#1941) — the typed figure plan.
//!
//! BLOG-SPEC §11 allows seven figure kinds. A figure is a committed **source-and-render pair**
//! assigned to one of the seven argument beats; the prose refers to it with `{{figure:<id>}}`, and
//! `blog.render` splices it into that beat's section. This module owns only the plan: parsing the
//! `{ "figures": [ … ] }` document and refusing what §11 refuses. It performs no I/O, consults no
//! clock and renders nothing, so the same plan always produces the same verdict.

use std::collections::BTreeSet;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The seven figure kinds BLOG-SPEC §11 allows.
pub const KINDS: [&str; 7] = [
    "mermaid",
    "bpmn",
    "chart",
    "screenshot",
    "image",
    "model",
    "found",
];

/// The seven argument beats a figure may be assigned to.
pub const BEATS: [&str; 7] = [
    "claim",
    "classical",
    "transfer",
    "mechanism",
    "evidence",
    "frontier",
    "action",
];

/// One figure: a committed source-and-render pair assigned to an argument beat.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Figure {
    /// The stable id the prose refers to with `{{figure:<id>}}`.
    pub id: String,
    /// One of [`KINDS`].
    pub kind: String,
    /// One of [`BEATS`].
    pub beat: String,
    /// The committed source path (the diagram source, the chart input, the original media).
    pub source: String,
    /// The committed render path (the element the article carries).
    pub render: String,
    /// The figure's alternative text.
    pub alt: String,
}

/// The figure plan document: `{ "figures": [ … ] }`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FigurePlan {
    /// The article's figures, in plan order.
    pub figures: Vec<Figure>,
}

/// Why a figure plan was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FigureError {
    /// The kind is not one of [`KINDS`].
    KindUnknown { id: String, kind: String },
    /// The id appears more than once, so `{{figure:<id>}}` cannot name one figure.
    IdDuplicate { id: String },
    /// The beat is not one of [`BEATS`], or is not assigned by the article.
    BeatUnknown { id: String, beat: String },
    /// The committed source path is missing.
    SourceMissing { id: String },
    /// The committed render path is missing.
    RenderMissing { id: String },
    /// The alternative text is missing.
    AltMissing { id: String },
    /// The plan carries no figures.
    PlanEmpty,
    /// The document is not a figure plan at all (a structural refusal).
    PlanInvalid { detail: String },
}

impl FigureError {
    /// The stable refusal code the workflow branches on.
    pub fn code(&self) -> &'static str {
        match self {
            FigureError::KindUnknown { .. } => "figure_kind_unknown",
            FigureError::IdDuplicate { .. } => "figure_id_duplicate",
            FigureError::BeatUnknown { .. } => "figure_beat_unknown",
            FigureError::SourceMissing { .. } => "figure_source_missing",
            FigureError::RenderMissing { .. } => "figure_render_missing",
            FigureError::AltMissing { .. } => "figure_alt_missing",
            FigureError::PlanEmpty => "figure_plan_empty",
            FigureError::PlanInvalid { .. } => "figure_plan_invalid",
        }
    }
}

impl std::fmt::Display for FigureError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FigureError::KindUnknown { id, kind } => write!(
                f,
                "figure '{id}' has unknown kind '{kind}' (allowed: {})",
                KINDS.join(", ")
            ),
            FigureError::IdDuplicate { id } => {
                write!(f, "figure id '{id}' appears more than once")
            }
            FigureError::BeatUnknown { id, beat } => write!(
                f,
                "figure '{id}' is assigned to unknown or unassigned beat '{beat}' (allowed: {})",
                BEATS.join(", ")
            ),
            FigureError::SourceMissing { id } => {
                write!(f, "figure '{id}' has no committed source")
            }
            FigureError::RenderMissing { id } => {
                write!(f, "figure '{id}' has no committed render")
            }
            FigureError::AltMissing { id } => write!(f, "figure '{id}' has no alt text"),
            FigureError::PlanEmpty => write!(f, "the figure plan has no figures"),
            FigureError::PlanInvalid { detail } => {
                write!(f, "the figure plan is not a valid plan document: {detail}")
            }
        }
    }
}

impl std::error::Error for FigureError {}

/// Parse the plan document `{ "figures": [ … ] }`, strictly: an unknown field on the plan or on
/// an entry is a structural refusal. An empty `figures` list parses; [`FigurePlan::check`] refuses
/// it.
pub fn parse(json_like: &serde_json::Value) -> Result<FigurePlan, FigureError> {
    serde_json::from_value::<FigurePlan>(json_like.clone()).map_err(|error| {
        FigureError::PlanInvalid {
            detail: error.to_string(),
        }
    })
}

impl FigurePlan {
    /// Refuse the plan unless every figure has a known kind, a unique id, an assigned beat, and a
    /// non-empty committed source, render and alt.
    ///
    /// `beats` is the set of argument beats the article assigns; a beat outside [`BEATS`] or
    /// absent from `beats` is `figure_beat_unknown`.
    pub fn check(&self, beats: &[&str]) -> Result<(), FigureError> {
        if self.figures.is_empty() {
            return Err(FigureError::PlanEmpty);
        }
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        for figure in &self.figures {
            if !KINDS.contains(&figure.kind.as_str()) {
                return Err(FigureError::KindUnknown {
                    id: figure.id.clone(),
                    kind: figure.kind.clone(),
                });
            }
            if !seen.insert(figure.id.as_str()) {
                return Err(FigureError::IdDuplicate {
                    id: figure.id.clone(),
                });
            }
            if !BEATS.contains(&figure.beat.as_str()) || !beats.contains(&figure.beat.as_str()) {
                return Err(FigureError::BeatUnknown {
                    id: figure.id.clone(),
                    beat: figure.beat.clone(),
                });
            }
            if figure.source.trim().is_empty() {
                return Err(FigureError::SourceMissing {
                    id: figure.id.clone(),
                });
            }
            if figure.render.trim().is_empty() {
                return Err(FigureError::RenderMissing {
                    id: figure.id.clone(),
                });
            }
            if figure.alt.trim().is_empty() {
                return Err(FigureError::AltMissing {
                    id: figure.id.clone(),
                });
            }
        }
        Ok(())
    }
}

/// The figure with `id`, or `None` when the plan carries no such id.
pub fn lookup<'a>(plan: &'a FigurePlan, id: &str) -> Option<&'a Figure> {
    plan.figures.iter().find(|figure| figure.id == id)
}
