#![forbid(unsafe_code)]
//! CONTENT WP2 (conveyor#2943) — chart-from-ledger, the `content.figure_plan/1` document and
//! `content.figure_check` (R7, R18; I6).
//!
//! `content.render_chart` renders deterministic bar, grouped-bar and scorecard SVG from a
//! `content.evidence_ledger/1` document through `conveyor_render::chart`. It refuses a field
//! absent from the ledger with a typed 422 before any render or plan document is written, and
//! records the source-to-render provenance in `content.figure_plan/1` (source/render document id
//! and sha256, renderer name/version, data refs, alt, caption, dimensions, origin).
//!
//! `content.figure_check` verifies a figure plan and its referenced ledger and render documents:
//! stale figures (changed ledger value without re-render, source sha mismatch, or render sha
//! mismatch), missing alt/caption/dimensions/renderer/provenance, unsafe SVG (script, event
//! handler, foreign object or external reference) and provenance mislabelling (a `data_dashboard`
//! figure captioned as live product UI; a design mock labelled as a product screenshot).
//!
//! The same plan and checks cover stills, audio and decks: [`asset_figure_entry`] and
//! [`shared_asset_plan`] build plan entries for `produce.still`, `media.generate_image`,
//! `media.generate_svg`, `produce.speech`, the `media.*` audio actions and `decks.render`; deck
//! theme tokens and Office export remain owned by #2742.

use std::collections::{BTreeMap, BTreeSet};

use conveyor_domain::TenantId;
use conveyor_store as store;
use conveyor_store::document::{DocumentPatch, DocumentRecord, NewDocument};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};

use super::checks::Finding;
use super::common;

/// The figure-plan document schema marker.
pub const FIGURE_PLAN_SCHEMA: &str = "content.figure_plan/1";
/// The `document.meta` key carrying the figure plan.
pub const FIGURE_PLAN_KEY: &str = "figure_plan";
/// The checklist version every figure-check result and finding carries.
pub const FIGURE_CHECK_CHECKLIST_VERSION: &str = "content.figure_check/1";
/// The chart render document schema marker.
pub const FIGURE_RENDER_SCHEMA: &str = "content.figure_render/1";
/// The renderer name recorded for charts rendered through `conveyor-render`.
pub const CHART_RENDERER_NAME: &str = "conveyor-render";
/// The chart renderer version.
pub const CHART_RENDERER_VERSION: &str = conveyor_render::chart::CHART_RENDERER_VERSION;
/// The closed figure kinds the shared plan accepts (figures and multimedia assets).
pub const FIGURE_KINDS: [&str; 10] = [
    "mermaid",
    "svg",
    "chart",
    "screenshot",
    "image",
    "model",
    "audio",
    "deck",
    "still",
    "video",
];
/// The provenance origins a figure may record.
pub const FIGURE_ORIGINS: [&str; 6] = [
    "data_dashboard",
    "own_page",
    "diagram_source",
    "chart_data",
    "design_mock",
    "screenshot",
];

/// The renderer identity recorded on a figure.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RendererInfo {
    /// The renderer name.
    #[serde(default)]
    pub name: String,
    /// The pinned renderer version.
    #[serde(default)]
    pub version: String,
}

/// The figure's provenance.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FigureProvenance {
    /// The origin: `data_dashboard | own_page | diagram_source | chart_data` (plus `design_mock`
    /// for a design mock that must never be labelled a product screenshot).
    #[serde(default)]
    pub origin: String,
    /// A free source note.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_note: Option<String>,
}

/// One ledger reference in a figure plan: the ledger document/record and the fields used, with
/// the value snapshot taken at render time so a changed ledger value is detected as stale.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct DataRef {
    /// The ledger document id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ledger_document_id: Option<String>,
    /// The ledger record id, when the ledger carries records.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record_id: Option<String>,
    /// The fields referenced from the ledger.
    #[serde(default)]
    pub fields: Vec<String>,
    /// The values at render time (used by the stale-figure check).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub values: BTreeMap<String, Value>,
}

/// One figure in a `content.figure_plan/1` document.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct FigureEntry {
    /// The stable figure id.
    #[serde(default)]
    pub id: String,
    /// One of [`FIGURE_KINDS`].
    #[serde(default)]
    pub kind: String,
    /// The section the figure belongs to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section_id: Option<String>,
    /// The source document id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_document_id: Option<String>,
    /// The source document sha256 (or content hash).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_sha256: Option<String>,
    /// The render document id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub render_document_id: Option<String>,
    /// The render document sha256.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub render_sha256: Option<String>,
    /// Where the render lands in the target.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub render_path: Option<String>,
    /// Alternative text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alt: Option<String>,
    /// Caption.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Pixel width.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    /// Pixel height.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    /// Audio duration in milliseconds (multimedia audio assets).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    /// Ledger data references.
    #[serde(default)]
    pub data_refs: Vec<DataRef>,
    /// The renderer name and version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub renderer: Option<RendererInfo>,
    /// The provenance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provenance: Option<FigureProvenance>,
}

/// A `content.figure_plan/1` document.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct FigurePlan {
    /// The schema marker (`content.figure_plan/1`).
    #[serde(default)]
    pub schema: String,
    /// The owning tenant slug, when recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tenant: Option<String>,
    /// The figures in plan order.
    #[serde(default)]
    pub figures: Vec<FigureEntry>,
}

fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    common::invalid(field, code, detail)
}

fn parse_figure_plan(value: &Value, field: &str) -> Result<FigurePlan, ActionError> {
    let mut plan: FigurePlan = serde_json::from_value(value.clone()).map_err(|error| {
        invalid(
            field,
            "invalid_figure_plan",
            format!("the figure plan does not match {FIGURE_PLAN_SCHEMA}: {error}"),
        )
    })?;
    if !plan.schema.trim().is_empty() && plan.schema.trim() != FIGURE_PLAN_SCHEMA {
        return Err(invalid(
            field,
            "unsupported_schema",
            format!(
                "expected schema {FIGURE_PLAN_SCHEMA}, found {:?}",
                plan.schema
            ),
        ));
    }
    plan.schema = FIGURE_PLAN_SCHEMA.to_owned();
    Ok(plan)
}

// ── pure chart helpers ───────────────────────────────────────────────────────────────────

fn lookup_path(root: &Value, path: &str) -> Option<Value> {
    let mut current = root;
    for segment in path.split('.') {
        if segment.is_empty() {
            return None;
        }
        current = match current {
            Value::Object(map) => map.get(segment)?,
            Value::Array(items) => {
                let index: usize = segment.parse().ok()?;
                items.get(index)?
            }
            _ => return None,
        };
    }
    Some(current.clone())
}

fn find_record<'a>(ledger: &'a Value, record_id: &str) -> Option<&'a Value> {
    for key in ["records", "data", "datasets", "entries"] {
        let Some(container) = ledger.get(key) else {
            continue;
        };
        match container {
            Value::Array(items) => {
                if let Some(found) = items.iter().find(|item| {
                    item.get("id")
                        .or_else(|| item.get("record_id"))
                        .and_then(Value::as_str)
                        == Some(record_id)
                }) {
                    return Some(found);
                }
            }
            Value::Object(map) => {
                if let Some(found) = map.get(record_id) {
                    return Some(found);
                }
            }
            _ => {}
        }
    }
    None
}

/// Resolve one field from a `content.evidence_ledger/1` value. Supports a record-scoped lookup
/// (`record_id` under `records`/`data`/`datasets`/`entries`), the common data maps
/// (`data`/`fields`/`values`/`metrics`) and dotted/indexed paths on the ledger root.
pub fn resolve_ledger_value(ledger: &Value, record_id: Option<&str>, field: &str) -> Option<Value> {
    let field = field.trim();
    if field.is_empty() {
        return None;
    }
    if let Some(record_id) = record_id.map(str::trim).filter(|value| !value.is_empty()) {
        if let Some(record) = find_record(ledger, record_id) {
            if let Some(found) = record
                .get("fields")
                .and_then(|fields| lookup_path(fields, field))
                .or_else(|| lookup_path(record, field))
            {
                return Some(found);
            }
        }
    }
    for key in ["data", "fields", "values", "metrics"] {
        if let Some(container) = ledger.get(key) {
            if let Some(found) = lookup_path(container, field) {
                return Some(found);
            }
        }
    }
    if record_id.is_none()
        && let Some(Value::Array(items)) = ledger.get("data")
        && items.len() == 1
    {
        if let Some(found) = items[0]
            .get("fields")
            .and_then(|fields| lookup_path(fields, field))
            .or_else(|| lookup_path(&items[0], field))
        {
            return Some(found);
        }
    }
    lookup_path(ledger, field)
}

fn format_number(value: f64) -> String {
    let rounded = (value * 100.0).round() / 100.0;
    if rounded.fract().abs() < 1e-9 {
        format!("{rounded:.0}")
    } else {
        let text = format!("{rounded:.2}");
        text.trim_end_matches('0').trim_end_matches('.').to_owned()
    }
}

fn sanitize_id(id: &str) -> String {
    let mut out = String::new();
    for ch in id.chars() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.') {
            out.push(ch);
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    let out = out.trim_matches('-').to_owned();
    if out.is_empty() {
        common::hex(id.as_bytes())[..12].to_owned()
    } else {
        out
    }
}

fn render_plan_body(plan: &FigurePlan) -> String {
    let mut body = String::from("# Figure plan\n\n");
    body.push_str(&format!("Schema: {}\n\n", plan.schema));
    if plan.figures.is_empty() {
        body.push_str("No figures.\n");
        return body;
    }
    for figure in &plan.figures {
        body.push_str(&format!(
            "- `{}` ({}) {}\n",
            figure.id,
            figure.kind,
            figure.caption.as_deref().unwrap_or("")
        ));
    }
    body
}

// ── content.render_chart ─────────────────────────────────────────────────────────────────

/// One chart point referencing a ledger field.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChartPointIn {
    /// The visible label; defaults to the field name.
    #[serde(default, alias = "name", alias = "title")]
    pub label: String,
    /// The ledger field path (`metrics.pass_rate`, `records.0.score`, …).
    #[serde(
        default,
        alias = "path",
        alias = "field_ref",
        alias = "metric",
        alias = "key"
    )]
    pub field: String,
    /// The ledger record id, when the ledger stores named records.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record_id: Option<String>,
}

/// One chart series.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChartSeriesIn {
    /// The series name (the legend in a grouped bar).
    #[serde(default)]
    pub name: String,
    /// The points in a bar/grouped-bar series or scorecard items.
    #[serde(default, alias = "items", alias = "values", alias = "bars")]
    pub points: Vec<ChartPointIn>,
}

/// A nested chart spec accepted under `chart`/`spec`.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChartSpecIn {
    /// `bar`, `grouped_bar` or `scorecard`.
    #[serde(default, alias = "kind", alias = "type")]
    pub chart_type: Option<String>,
    /// The chart title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Series.
    #[serde(default)]
    pub series: Vec<ChartSeriesIn>,
    /// Top-level items (bar/scorecard shorthand).
    #[serde(default, alias = "points")]
    pub items: Vec<ChartPointIn>,
    /// Optional extra data refs.
    #[serde(default)]
    pub data_refs: Vec<DataRef>,
}

/// `content.render_chart` input.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RenderChartIn {
    /// The figure id recorded in the plan.
    #[serde(alias = "figure_id")]
    pub id: String,
    /// The active `content.evidence_ledger/1` document.
    #[serde(alias = "ledger_id")]
    pub ledger_document_id: Uuid,
    /// `bar`, `grouped_bar` or `scorecard`.
    #[serde(
        default,
        alias = "kind",
        alias = "type",
        skip_serializing_if = "Option::is_none"
    )]
    pub chart_type: Option<String>,
    /// The chart title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Series (bar, grouped bar, scorecard).
    #[serde(default)]
    pub series: Vec<ChartSeriesIn>,
    /// Top-level items (bar/scorecard shorthand).
    #[serde(default, alias = "points", alias = "values")]
    pub items: Vec<ChartPointIn>,
    /// An optional nested chart spec.
    #[serde(default, alias = "spec")]
    pub chart: Option<ChartSpecIn>,
    /// The provenance origin, when supplied directly instead of in `provenance`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    /// Alternative text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alt: Option<String>,
    /// Caption.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Output width; defaults to 640 (bar) or 480 (scorecard).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    /// Output height; defaults to 360 (bar) or 240 (scorecard).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    /// The section the figure belongs to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section_id: Option<String>,
    /// The provenance; defaults to `chart_data`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provenance: Option<FigureProvenance>,
    /// A source note used when `provenance` is absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_note: Option<String>,
    /// The target render path; defaults to `figures/<id>.svg`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub render_path: Option<String>,
    /// The existing figure-plan document to update, when one is already open.
    #[serde(
        default,
        alias = "plan_document_id",
        skip_serializing_if = "Option::is_none"
    )]
    pub figure_plan_document_id: Option<Uuid>,
}

/// `content.render_chart` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RenderChartOut {
    /// The stored figure-plan document id.
    pub figure_plan_document_id: String,
    /// The figure-plan document version.
    pub figure_plan_version: i64,
    /// The updated figure plan.
    pub figure_plan: FigurePlan,
    /// The figure entry recorded in the plan.
    pub figure: FigureEntry,
    /// The stored render document id.
    pub render_document_id: String,
    /// The render sha256.
    pub render_sha256: String,
    /// The source sha256.
    pub source_sha256: String,
    /// The rendered width.
    pub width: u32,
    /// The rendered height.
    pub height: u32,
    /// The renderer name and version.
    pub renderer: RendererInfo,
    /// The canonical chart type (`bar`, `grouped_bar`, `scorecard`).
    pub chart_type: String,
}

/// Render a bar, grouped-bar or scorecard figure from ledger data and record it in a plan.
#[crate::action(
    name = "content.render_chart",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn content_render_chart(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RenderChartIn,
) -> Result<RenderChartOut, ActionError> {
    let action = "content.render_chart";
    let id = common::clean_required("id", &input.id)?;
    let spec = input.chart.clone().unwrap_or_default();
    let raw_type = input
        .chart_type
        .as_deref()
        .or(spec.chart_type.as_deref())
        .unwrap_or("")
        .trim();
    let kind = conveyor_render::chart::ChartKind::parse(raw_type).ok_or_else(|| {
        invalid(
            "chart_type",
            "invalid_chart_type",
            format!("chart_type must be bar, grouped_bar or scorecard, not {raw_type:?}"),
        )
    })?;
    let title = input
        .title
        .clone()
        .or_else(|| spec.title.clone())
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty());
    let series_in: Vec<ChartSeriesIn> = if !input.series.is_empty() {
        input.series.clone()
    } else if !spec.series.is_empty() {
        spec.series.clone()
    } else if !input.items.is_empty() {
        vec![ChartSeriesIn {
            name: "value".to_owned(),
            points: input.items.clone(),
        }]
    } else if !spec.items.is_empty() {
        vec![ChartSeriesIn {
            name: "value".to_owned(),
            points: spec.items.clone(),
        }]
    } else {
        Vec::new()
    };
    if series_in.iter().all(|series| series.points.is_empty()) {
        return Err(invalid(
            "series",
            "required",
            "a chart needs at least one series or item",
        ));
    }
    let alt = common::clean_required("alt", input.alt.as_deref().unwrap_or(""))?;
    let caption = common::clean_required("caption", input.caption.as_deref().unwrap_or(""))?;
    let (default_width, default_height) = match kind {
        conveyor_render::chart::ChartKind::Scorecard => (480, 240),
        _ => (
            conveyor_render::chart::DEFAULT_WIDTH,
            conveyor_render::chart::DEFAULT_HEIGHT,
        ),
    };
    let width = input.width.unwrap_or(default_width);
    let height = input.height.unwrap_or(default_height);
    for (field, value) in [("width", width), ("height", height)] {
        if !(conveyor_render::chart::MIN_DIMENSION..=conveyor_render::chart::MAX_DIMENSION)
            .contains(&value)
        {
            return Err(invalid(
                field,
                "out_of_range",
                format!(
                    "{field} must be between {} and {}",
                    conveyor_render::chart::MIN_DIMENSION,
                    conveyor_render::chart::MAX_DIMENSION
                ),
            ));
        }
    }

    let (ledger_document, ledger_bytes) =
        common::document_bytes_tx(&mut *tx, ctx.tenant, input.ledger_document_id, action).await?;
    let ledger = ledger_document
        .meta
        .get("evidence_ledger")
        .cloned()
        .or_else(|| {
            serde_json::from_slice::<Value>(&ledger_bytes)
                .ok()
                .filter(Value::is_object)
        })
        .ok_or_else(|| {
            invalid(
                "ledger_document_id",
                "not_an_evidence_ledger",
                "the document carries no meta.evidence_ledger",
            )
        })?;
    if let Some(schema) = ledger.get("schema").and_then(Value::as_str)
        && !schema.trim().is_empty()
        && schema.trim() != super::evidence::EVIDENCE_LEDGER_SCHEMA
    {
        return Err(invalid(
            "ledger_document_id",
            "not_an_evidence_ledger",
            format!(
                "expected schema {}, found {schema:?}",
                super::evidence::EVIDENCE_LEDGER_SCHEMA
            ),
        ));
    }

    let mut resolved_series: Vec<conveyor_render::chart::ChartSeries> = Vec::new();
    let mut used_fields: Vec<String> = Vec::new();
    let mut values_by_field: BTreeMap<String, Value> = BTreeMap::new();
    let mut record_ids: BTreeSet<String> = BTreeSet::new();
    for (series_index, series) in series_in.iter().enumerate() {
        let mut points = Vec::new();
        for (point_index, point) in series.points.iter().enumerate() {
            let field = point.field.trim();
            if field.is_empty() {
                return Err(invalid(
                    &format!("series[{series_index}].points[{point_index}].field"),
                    "required",
                    "a chart point needs a ledger field",
                ));
            }
            let label = if point.label.trim().is_empty() {
                field.to_owned()
            } else {
                point.label.trim().to_owned()
            };
            let value = resolve_ledger_value(&ledger, point.record_id.as_deref(), field)
                .ok_or_else(|| {
                    invalid(
                        &format!("series[{series_index}].points[{point_index}].field"),
                        "ledger_field_missing",
                        format!("field {field:?} is absent from the evidence ledger"),
                    )
                })?;
            let (numeric, display) = match kind {
                conveyor_render::chart::ChartKind::Scorecard => match &value {
                    Value::Number(number) => {
                        let number = number.as_f64().unwrap_or(0.0);
                        (number, format_number(number))
                    }
                    Value::String(text) => (0.0, text.clone()),
                    Value::Bool(flag) => (
                        if *flag { 1.0 } else { 0.0 },
                        if *flag {
                            "true".to_owned()
                        } else {
                            "false".to_owned()
                        },
                    ),
                    Value::Null => {
                        return Err(invalid(
                            &format!("series[{series_index}].points[{point_index}].field"),
                            "ledger_field_missing",
                            format!("field {field:?} is null in the evidence ledger"),
                        ));
                    }
                    other => (0.0, other.to_string()),
                },
                _ => {
                    let number = value.as_f64().ok_or_else(|| {
                        invalid(
                            &format!("series[{series_index}].points[{point_index}].field"),
                            "non_numeric_field",
                            format!("field {field:?} is not numeric in the evidence ledger"),
                        )
                    })?;
                    (number, format_number(number))
                }
            };
            points.push(conveyor_render::chart::ChartPoint {
                label,
                value: numeric,
                display,
            });
            if !used_fields.iter().any(|used| used == field) {
                used_fields.push(field.to_owned());
            }
            values_by_field.insert(field.to_owned(), value);
            if let Some(record_id) = point
                .record_id
                .as_deref()
                .map(str::trim)
                .filter(|v| !v.is_empty())
            {
                record_ids.insert(record_id.to_owned());
            }
        }
        let name = if series.name.trim().is_empty() {
            format!("series {}", series_index + 1)
        } else {
            series.name.trim().to_owned()
        };
        resolved_series.push(conveyor_render::chart::ChartSeries { name, points });
    }
    let record_id = if record_ids.len() == 1 {
        record_ids.into_iter().next()
    } else {
        None
    };
    let mut data_refs = Vec::new();
    if !used_fields.is_empty() {
        let mut values = BTreeMap::new();
        for field in &used_fields {
            if let Some(value) = values_by_field.get(field) {
                values.insert(field.clone(), value.clone());
            }
        }
        data_refs.push(DataRef {
            ledger_document_id: Some(input.ledger_document_id.to_string()),
            record_id,
            fields: used_fields,
            values,
        });
    }
    let mut provenance = input
        .provenance
        .clone()
        .unwrap_or_else(|| FigureProvenance {
            origin: "chart_data".to_owned(),
            source_note: input.source_note.clone(),
        });
    if provenance.origin.trim().is_empty() {
        provenance.origin = "chart_data".to_owned();
    }
    if provenance.source_note.is_none() {
        provenance.source_note = input.source_note.clone();
    }

    let rendered = conveyor_render::chart::render_chart(
        kind,
        title.as_deref(),
        &resolved_series,
        width,
        height,
    )
    .map_err(|error| invalid("chart_type", "chart_render_failed", error.to_string()))?;

    let source_sha256 = ledger_document
        .content_hash
        .clone()
        .filter(|hash| common::is_sha256(hash))
        .unwrap_or_else(|| sha256_hex(&ledger_bytes));
    let actor = common::recorded_actor(ctx.actor_id);
    let render_meta = json!({
        "content_type": "image/svg+xml",
        "size_bytes": rendered.svg.len() as i64,
        "sha256": rendered.sha256.clone(),
        "schema": FIGURE_RENDER_SCHEMA,
        "renderer": {"name": CHART_RENDERER_NAME, "version": CHART_RENDERER_VERSION},
        "chart_type": kind.as_str(),
        "figure_id": id,
    });
    let render_document = store::document::create_document_tx(
        &mut *tx,
        ctx.tenant,
        &NewDocument {
            id: Uuid::now_v7(),
            project_id: None,
            card_id: None,
            parent_document_id: None,
            kind: "document".to_owned(),
            title: format!("Figure render {id}"),
            status: "active".to_owned(),
            object_key: None,
            content_hash: Some(rendered.sha256.clone()),
            body: Some(rendered.svg.clone()),
            external_ref: None,
            meta: render_meta,
            publishable: false,
            category: None,
            unit: None,
            created_by: actor,
            updated_by: actor,
        },
    )
    .await
    .map_err(|error| crate::documents::document_error(error, action))?;
    store::document::write_document_revision_tx(
        &mut *tx,
        ctx.tenant,
        &render_document,
        "created",
        actor,
    )
    .await
    .map_err(|error| crate::documents::document_error(error, action))?;
    crate::documents::emit_document_event(
        &mut *tx,
        &ctx,
        crate::documents::DOCUMENT_CREATED,
        render_document.id,
        json!({
            "id": render_document.id,
            "version": render_document.version.get(),
            "schema": FIGURE_RENDER_SCHEMA,
            "figure_id": id,
        }),
    )
    .await?;

    let renderer = RendererInfo {
        name: CHART_RENDERER_NAME.to_owned(),
        version: CHART_RENDERER_VERSION.to_owned(),
    };
    let entry = FigureEntry {
        id: id.clone(),
        kind: "chart".to_owned(),
        section_id: input.section_id.clone(),
        source_document_id: Some(input.ledger_document_id.to_string()),
        source_sha256: Some(source_sha256.clone()),
        render_document_id: Some(render_document.id.to_string()),
        render_sha256: Some(rendered.sha256.clone()),
        render_path: input
            .render_path
            .clone()
            .map(|path| path.trim().to_owned())
            .filter(|path| !path.is_empty())
            .or(Some(format!("figures/{}.svg", sanitize_id(&id)))),
        alt: Some(alt),
        caption: Some(caption),
        width: Some(rendered.width),
        height: Some(rendered.height),
        duration_ms: None,
        data_refs,
        renderer: Some(renderer.clone()),
        provenance: Some(provenance),
    };

    let (plan_document_id, plan_version, updated_plan) =
        if let Some(plan_id) = input.figure_plan_document_id {
            let current = common::load_active_document_tx(
                &mut *tx,
                ctx.tenant,
                plan_id,
                "figure_plan_document_id",
                action,
            )
            .await?;
            let raw_plan = current.meta.get(FIGURE_PLAN_KEY).cloned().ok_or_else(|| {
                invalid(
                    "figure_plan_document_id",
                    "not_a_figure_plan",
                    "the document carries no meta.figure_plan",
                )
            })?;
            let mut plan = parse_figure_plan(&raw_plan, "figure_plan_document_id")?;
            if let Some(index) = plan.figures.iter().position(|figure| figure.id == entry.id) {
                plan.figures[index] = entry.clone();
            } else {
                plan.figures.push(entry.clone());
            }
            let body = render_plan_body(&plan);
            let body_sha = common::hex(&Sha256::digest(body.as_bytes()));
            let mut meta = match current.meta.clone() {
                Value::Object(map) => map,
                _ => serde_json::Map::new(),
            };
            meta.insert("content_type".to_owned(), json!("text/markdown"));
            meta.insert("size_bytes".to_owned(), json!(body.len() as i64));
            meta.insert("sha256".to_owned(), json!(body_sha));
            meta.insert("schema".to_owned(), json!(FIGURE_PLAN_SCHEMA));
            meta.insert(
                FIGURE_PLAN_KEY.to_owned(),
                serde_json::to_value(&plan).map_err(|_| ActionError::internal())?,
            );
            let patch = DocumentPatch {
                meta: Some(Value::Object(meta)),
                body: Some(body),
                content_hash: Some(body_sha),
                updated_by: actor,
                ..Default::default()
            };
            let updated = store::document::update_document_revisioned_tx(
                &mut *tx,
                ctx.tenant,
                current.id,
                current.version,
                &patch,
                "figure_plan_updated",
                actor,
            )
            .await
            .map_err(|error| crate::documents::document_error(error, action))?;
            crate::documents::emit_document_event(
                &mut *tx,
                &ctx,
                crate::documents::DOCUMENT_UPDATED,
                updated.id,
                json!({
                    "id": updated.id,
                    "version": updated.version.get(),
                    "schema": FIGURE_PLAN_SCHEMA,
                    "figure_id": entry.id,
                }),
            )
            .await?;
            (updated.id, common::version_i64(updated.version), plan)
        } else {
            let plan = FigurePlan {
                schema: FIGURE_PLAN_SCHEMA.to_owned(),
                tenant: None,
                figures: vec![entry.clone()],
            };
            let body = render_plan_body(&plan);
            let body_sha = common::hex(&Sha256::digest(body.as_bytes()));
            let plan_value = serde_json::to_value(&plan).map_err(|_| ActionError::internal())?;
            let meta = json!({
                "content_type": "text/markdown",
                "size_bytes": body.len() as i64,
                "sha256": body_sha,
                "schema": FIGURE_PLAN_SCHEMA,
                "figure_plan": plan_value,
            });
            let created = store::document::create_document_tx(
                &mut *tx,
                ctx.tenant,
                &NewDocument {
                    id: Uuid::now_v7(),
                    project_id: None,
                    card_id: None,
                    parent_document_id: None,
                    kind: "document".to_owned(),
                    title: format!("Figure plan {id}"),
                    status: "active".to_owned(),
                    object_key: None,
                    content_hash: Some(body_sha),
                    body: Some(body),
                    external_ref: None,
                    meta,
                    publishable: false,
                    category: None,
                    unit: None,
                    created_by: actor,
                    updated_by: actor,
                },
            )
            .await
            .map_err(|error| crate::documents::document_error(error, action))?;
            store::document::write_document_revision_tx(
                &mut *tx, ctx.tenant, &created, "created", actor,
            )
            .await
            .map_err(|error| crate::documents::document_error(error, action))?;
            crate::documents::emit_document_event(
                &mut *tx,
                &ctx,
                crate::documents::DOCUMENT_CREATED,
                created.id,
                json!({
                    "id": created.id,
                    "version": created.version.get(),
                    "schema": FIGURE_PLAN_SCHEMA,
                    "figure_id": entry.id,
                }),
            )
            .await?;
            let version = common::version_i64(created.version);
            (created.id, version, plan)
        };

    Ok(RenderChartOut {
        figure_plan_document_id: plan_document_id.to_string(),
        figure_plan_version: plan_version,
        figure_plan: updated_plan,
        figure: entry,
        render_document_id: render_document.id.to_string(),
        render_sha256: rendered.sha256,
        source_sha256,
        width: rendered.width,
        height: rendered.height,
        renderer,
        chart_type: kind.as_str().to_owned(),
    })
}

// ── content.figure_check ─────────────────────────────────────────────────────────────────

/// `content.figure_check` input.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FigureCheckIn {
    /// The active `content.figure_plan/1` document to check.
    #[serde(
        default,
        alias = "plan_document_id",
        skip_serializing_if = "Option::is_none"
    )]
    pub figure_plan_document_id: Option<Uuid>,
    /// An inline `content.figure_plan/1` document (alias `plan`).
    #[serde(default, alias = "plan", skip_serializing_if = "Option::is_none")]
    pub figure_plan: Option<Value>,
    /// An optional evidence ledger document id used when a data_ref names none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ledger_document_id: Option<Uuid>,
    /// An inline evidence ledger used when a data_ref names none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ledger: Option<Value>,
}

/// `content.figure_check` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct FigureCheckOut {
    /// Whether no error finding remains.
    pub ok: bool,
    /// The pinned figure-check checklist version.
    pub checklist_version: String,
    /// How many figures were checked.
    pub checked: usize,
    /// The stable findings, sorted deterministically.
    pub findings: Vec<Finding>,
}

fn figure_error(rule: &str, code: &str, block_id: &str, detail: impl Into<String>) -> Finding {
    Finding {
        code: code.to_owned(),
        rule: rule.to_owned(),
        block_id: block_id.to_owned(),
        severity: "error".to_owned(),
        detail: detail.into(),
        checklist_version: FIGURE_CHECK_CHECKLIST_VERSION.to_owned(),
    }
}

fn non_empty(value: Option<&str>) -> bool {
    value.is_some_and(|value| !value.trim().is_empty())
}

fn is_design_mock(provenance: &FigureProvenance) -> bool {
    provenance.origin.eq_ignore_ascii_case("design_mock")
        || provenance
            .source_note
            .as_deref()
            .map(|note| {
                let lower = note.to_ascii_lowercase();
                lower.contains("design mock")
                    || lower.contains("mockup")
                    || lower.contains("mock-up")
            })
            .unwrap_or(false)
}

fn claims_live_product_ui(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    lower.contains("live product ui")
        || lower.contains("live product interface")
        || lower.contains("live product dashboard")
        || lower.contains("live ui")
        || (lower.contains("live") && lower.contains("product ui"))
}

fn claims_product_screenshot(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    lower.contains("product screenshot")
        || lower.contains("screenshot of the product")
        || lower.contains("live product screenshot")
        || (lower.contains("screenshot") && lower.contains("product"))
}

fn document_id_from_str(raw: &str) -> Option<Uuid> {
    Uuid::parse_str(raw.trim()).ok()
}

async fn load_doc_bytes(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    action: &str,
) -> Result<(DocumentRecord, Vec<u8>), ActionError> {
    common::document_bytes_tx(conn, tenant, id, action).await
}

fn ledger_value_from_record(record: &DocumentRecord, bytes: &[u8]) -> Option<Value> {
    if let Some(ledger) = record.meta.get("evidence_ledger") {
        if ledger.is_object() {
            return Some(ledger.clone());
        }
    }
    if let Some(body) = record.body.as_deref() {
        if let Ok(parsed) = serde_json::from_str::<Value>(body)
            && parsed.is_object()
        {
            return Some(parsed);
        }
    }
    serde_json::from_slice::<Value>(bytes)
        .ok()
        .filter(Value::is_object)
}

/// Check a figure plan for staleness, incomplete metadata, unsafe SVG and provenance mislabelling.
#[crate::action(
    name = "content.figure_check",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn content_figure_check(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: FigureCheckIn,
) -> Result<FigureCheckOut, ActionError> {
    let action = "content.figure_check";
    let plan = if let Some(inline) = input.figure_plan.as_ref() {
        parse_figure_plan(inline, "figure_plan")?
    } else if let Some(document_id) = input.figure_plan_document_id {
        let document = common::load_active_document_tx(
            &mut *tx,
            ctx.tenant,
            document_id,
            "figure_plan_document_id",
            action,
        )
        .await?;
        let raw = document.meta.get(FIGURE_PLAN_KEY).cloned().ok_or_else(|| {
            invalid(
                "figure_plan_document_id",
                "not_a_figure_plan",
                "the document carries no meta.figure_plan",
            )
        })?;
        parse_figure_plan(&raw, "figure_plan_document_id")?
    } else {
        return Err(invalid(
            "figure_plan",
            "required",
            "pass figure_plan_document_id or an inline figure_plan",
        ));
    };

    let mut findings: Vec<Finding> = Vec::new();
    for (index, entry) in plan.figures.iter().enumerate() {
        let raw_id = entry.id.trim().to_owned();
        let block_id = if raw_id.is_empty() {
            format!("figure-{}", index + 1)
        } else {
            raw_id.clone()
        };
        if raw_id.is_empty() {
            findings.push(figure_error(
                "figure.metadata",
                "id_missing",
                &block_id,
                "a figure carries no id",
            ));
        }
        let kind = entry.kind.trim().to_ascii_lowercase();
        if kind.is_empty() {
            findings.push(figure_error(
                "figure.metadata",
                "kind_missing",
                &block_id,
                "a figure carries no kind",
            ));
        } else if !FIGURE_KINDS.contains(&kind.as_str()) {
            findings.push(figure_error(
                "figure.metadata",
                "kind_unknown",
                &block_id,
                format!(
                    "figure kind {kind:?} is not one of {}",
                    FIGURE_KINDS.join(", ")
                ),
            ));
        }
        if !non_empty(entry.alt.as_deref()) {
            findings.push(figure_error(
                "figure.metadata",
                "alt_missing",
                &block_id,
                "a figure carries no alt text",
            ));
        }
        if !non_empty(entry.caption.as_deref()) {
            findings.push(figure_error(
                "figure.metadata",
                "caption_missing",
                &block_id,
                "a figure carries no caption",
            ));
        }
        if kind == "audio" {
            if !entry.duration_ms.is_some_and(|duration| duration > 0) {
                findings.push(figure_error(
                    "figure.metadata",
                    "duration_missing",
                    &block_id,
                    "an audio asset carries no positive duration_ms",
                ));
            }
        } else if !entry.width.is_some_and(|width| width > 0)
            || !entry.height.is_some_and(|height| height > 0)
        {
            findings.push(figure_error(
                "figure.metadata",
                "dimensions_missing",
                &block_id,
                "a figure carries no positive width and height",
            ));
        }
        let renderer_ok = entry.renderer.as_ref().is_some_and(|renderer| {
            !renderer.name.trim().is_empty() && !renderer.version.trim().is_empty()
        });
        if !renderer_ok {
            findings.push(figure_error(
                "figure.metadata",
                "renderer_missing",
                &block_id,
                "a figure carries no renderer name and version",
            ));
        }
        match entry.provenance.as_ref() {
            None => findings.push(figure_error(
                "figure.provenance",
                "provenance_missing",
                &block_id,
                "a figure carries no provenance",
            )),
            Some(provenance) if provenance.origin.trim().is_empty() => findings.push(figure_error(
                "figure.provenance",
                "provenance_missing",
                &block_id,
                "a figure provenance carries no origin",
            )),
            Some(provenance) => {
                let caption_text = entry.caption.as_deref().unwrap_or("");
                let alt_text = entry.alt.as_deref().unwrap_or("");
                if provenance.origin.eq_ignore_ascii_case("data_dashboard")
                    && (claims_live_product_ui(caption_text) || claims_live_product_ui(alt_text))
                {
                    findings.push(figure_error(
                        "figure.provenance",
                        "provenance_mislabeled",
                        &block_id,
                        "a data_dashboard figure must not be captioned as live product UI",
                    ));
                }
                if is_design_mock(provenance)
                    && (claims_product_screenshot(caption_text)
                        || claims_product_screenshot(alt_text))
                {
                    findings.push(figure_error(
                        "figure.provenance",
                        "provenance_mislabeled",
                        &block_id,
                        "a design mock must not be labelled as a product screenshot",
                    ));
                }
            }
        }

        let source_id = entry
            .source_document_id
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty());
        let source_sha = entry
            .source_sha256
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty());
        if source_id.is_none() {
            findings.push(figure_error(
                "figure.metadata",
                "source_missing",
                &block_id,
                "a figure carries no source document id",
            ));
        }
        if source_sha.is_none() {
            findings.push(figure_error(
                "figure.metadata",
                "source_sha_missing",
                &block_id,
                "a figure carries no source sha256",
            ));
        }
        if let (Some(source_id), Some(source_sha)) = (source_id, source_sha) {
            match document_id_from_str(source_id) {
                None => findings.push(figure_error(
                    "figure.metadata",
                    "source_document_invalid",
                    &block_id,
                    "the source document id is not a UUID",
                )),
                Some(id) => match load_doc_bytes(&mut *tx, ctx.tenant, id, action).await {
                    Err(_) => findings.push(figure_error(
                        "figure.stale",
                        "source_document_missing",
                        &block_id,
                        format!("source document {id} is missing or inactive"),
                    )),
                    Ok((_, bytes)) => {
                        let current = common::hex(&Sha256::digest(&bytes));
                        if current != source_sha {
                            findings.push(figure_error(
                                "figure.stale",
                                "stale_figure",
                                &block_id,
                                format!(
                                    "source document {id} changed since render (sha256 {current}, recorded {source_sha}); re-render required"
                                ),
                            ));
                        }
                    }
                },
            }
        }

        let render_id = entry
            .render_document_id
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty());
        let render_sha = entry
            .render_sha256
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty());
        if render_id.is_none() {
            findings.push(figure_error(
                "figure.metadata",
                "render_missing",
                &block_id,
                "a figure carries no render document id",
            ));
        }
        if render_sha.is_none() {
            findings.push(figure_error(
                "figure.metadata",
                "render_sha_missing",
                &block_id,
                "a figure carries no render sha256",
            ));
        }
        if let (Some(render_id), Some(render_sha)) = (render_id, render_sha) {
            match document_id_from_str(render_id) {
                None => findings.push(figure_error(
                    "figure.metadata",
                    "render_document_invalid",
                    &block_id,
                    "the render document id is not a UUID",
                )),
                Some(id) => match load_doc_bytes(&mut *tx, ctx.tenant, id, action).await {
                    Err(_) => findings.push(figure_error(
                        "figure.stale",
                        "render_document_missing",
                        &block_id,
                        format!("render document {id} is missing or inactive"),
                    )),
                    Ok((record, bytes)) => {
                        let current = common::hex(&Sha256::digest(&bytes));
                        if current != render_sha {
                            findings.push(figure_error(
                                "figure.stale",
                                "stale_figure",
                                &block_id,
                                format!(
                                    "render sha256 {current} does not match the recorded {render_sha}"
                                ),
                            ));
                        }
                        let content_type = record
                            .meta
                            .get("content_type")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_ascii_lowercase();
                        let looks_svg = matches!(kind.as_str(), "mermaid" | "svg" | "chart")
                            || content_type.contains("svg")
                            || {
                                let trimmed = bytes
                                    .iter()
                                    .position(|byte| !byte.is_ascii_whitespace())
                                    .map(|start| &bytes[start..])
                                    .unwrap_or(&[]);
                                trimmed.starts_with(b"<svg") || trimmed.starts_with(b"<?xml")
                            };
                        if looks_svg {
                            match std::str::from_utf8(&bytes) {
                                Err(_) => findings.push(figure_error(
                                    "figure.svg_safety",
                                    "unsafe_svg",
                                    &block_id,
                                    "the render document is not UTF-8 SVG",
                                )),
                                Ok(text) => {
                                    if let Err(error) =
                                        conveyor_media::svg_safety::validate_static_svg(text)
                                    {
                                        findings.push(figure_error(
                                            "figure.svg_safety",
                                            "unsafe_svg",
                                            &block_id,
                                            format!("{}: {}", error.code, error.detail),
                                        ));
                                    }
                                }
                            }
                        }
                    }
                },
            }
        }

        // Ledger value freshness: compare the recorded snapshot with the current ledger value.
        for reference in &entry.data_refs {
            if reference.fields.is_empty() && reference.values.is_empty() {
                continue;
            }
            let raw_ledger_id = reference
                .ledger_document_id
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .or(entry.source_document_id.as_deref())
                .map(str::to_owned);
            let ledger_value = if let Some(inline) = input.ledger.clone() {
                Some(inline)
            } else if let Some(raw) = raw_ledger_id
                && let Some(id) = document_id_from_str(&raw)
            {
                match load_doc_bytes(&mut *tx, ctx.tenant, id, action).await {
                    Ok((record, bytes)) => ledger_value_from_record(&record, &bytes),
                    Err(_) => {
                        findings.push(figure_error(
                            "figure.stale",
                            "ledger_document_missing",
                            &block_id,
                            format!("ledger document {id} is missing or inactive"),
                        ));
                        None
                    }
                }
            } else if let Some(raw) = input.ledger_document_id {
                match load_doc_bytes(&mut *tx, ctx.tenant, raw, action).await {
                    Ok((record, bytes)) => ledger_value_from_record(&record, &bytes),
                    Err(_) => {
                        findings.push(figure_error(
                            "figure.stale",
                            "ledger_document_missing",
                            &block_id,
                            format!("ledger document {raw} is missing or inactive"),
                        ));
                        None
                    }
                }
            } else {
                None
            };
            if let Some(ledger_value) = ledger_value {
                for field in &reference.fields {
                    let Some(recorded) = reference.values.get(field) else {
                        continue;
                    };
                    let current =
                        resolve_ledger_value(&ledger_value, reference.record_id.as_deref(), field);
                    if current.as_ref() != Some(recorded) {
                        findings.push(figure_error(
                            "figure.stale",
                            "stale_figure",
                            &block_id,
                            format!(
                                "ledger field {field:?} changed since render; re-render required"
                            ),
                        ));
                    }
                }
            }
        }
    }

    findings.sort_by(|left, right| {
        (
            left.block_id.as_str(),
            left.rule.as_str(),
            left.code.as_str(),
            left.detail.as_str(),
        )
            .cmp(&(
                right.block_id.as_str(),
                right.rule.as_str(),
                right.code.as_str(),
                right.detail.as_str(),
            ))
    });
    findings.dedup_by(|left, right| {
        left.block_id == right.block_id && left.rule == right.rule && left.code == right.code
    });
    Ok(FigureCheckOut {
        ok: findings.is_empty(),
        checklist_version: FIGURE_CHECK_CHECKLIST_VERSION.to_owned(),
        checked: plan.figures.len(),
        findings,
    })
}

// ── shared multimedia asset plan (P4 / R18) ──────────────────────────────────────────────

/// One shared multimedia/asset entry: stills, audio, decks or any figure plan asset.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AssetFigureIn {
    /// The asset id.
    pub id: String,
    /// The asset kind (`image`, `svg`, `audio`, `deck`, …).
    pub kind: String,
    /// The section id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section_id: Option<String>,
    /// The source document id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_document_id: Option<String>,
    /// The source sha256.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_sha256: Option<String>,
    /// The render document id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub render_document_id: Option<String>,
    /// The render sha256.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub render_sha256: Option<String>,
    /// The target render path.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub render_path: Option<String>,
    /// Alt text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alt: Option<String>,
    /// Caption.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Width in pixels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    /// Height in pixels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    /// Audio duration in milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    /// Renderer name and version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub renderer: Option<RendererInfo>,
    /// Provenance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provenance: Option<FigureProvenance>,
    /// Ledger data references.
    #[serde(default)]
    pub data_refs: Vec<DataRef>,
    /// The existing action that produced the asset (`produce.still`, `decks.render`, …).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
}

fn default_origin_for_kind(kind: &str) -> &'static str {
    match kind {
        "chart" => "chart_data",
        "mermaid" | "svg" => "diagram_source",
        _ => "own_page",
    }
}

/// Build one shared `content.figure_plan/1` entry for a still, audio item, deck or figure.
pub fn asset_figure_entry(input: AssetFigureIn) -> FigureEntry {
    let kind = input.kind.trim().to_ascii_lowercase();
    let renderer = input.renderer.or_else(|| {
        input.action.as_deref().map(|action| RendererInfo {
            name: action.trim().to_owned(),
            version: "1".to_owned(),
        })
    });
    let provenance = input.provenance.or_else(|| {
        Some(FigureProvenance {
            origin: default_origin_for_kind(&kind).to_owned(),
            source_note: input
                .action
                .as_deref()
                .map(|action| format!("rendered by {action}")),
        })
    });
    FigureEntry {
        id: input.id.trim().to_owned(),
        kind,
        section_id: input.section_id,
        source_document_id: input.source_document_id,
        source_sha256: input.source_sha256,
        render_document_id: input.render_document_id,
        render_sha256: input.render_sha256,
        render_path: input.render_path,
        alt: input.alt,
        caption: input.caption,
        width: input.width,
        height: input.height,
        duration_ms: input.duration_ms,
        data_refs: input.data_refs,
        renderer,
        provenance,
    }
}

/// Build a `content.figure_plan/1` covering stills, audio and decks over the shared plan shape.
pub fn shared_asset_plan(figures: Vec<AssetFigureIn>) -> FigurePlan {
    FigurePlan {
        schema: FIGURE_PLAN_SCHEMA.to_owned(),
        tenant: None,
        figures: figures.into_iter().map(asset_figure_entry).collect(),
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    common::hex(&Sha256::digest(bytes))
}
