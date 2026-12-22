//! Deterministic bar, grouped-bar and scorecard SVG for CONTENT (conveyor#2943, R7).
//!
//! The renderer is pure: no clock, no randomness, no filesystem, no network. Given the same
//! points and size it emits byte-identical SVG, which is what lets `content.render_chart`
//! record a stable `render_sha256` in a `content.figure_plan/1` document and lets
//! `content.figure_check` detect a render that no longer matches its source.
//!
//! The output is a static SVG document: no `<script>`, no external references, no event
//! handlers. Text is XML-escaped, so a ledger label cannot inject markup.

use super::sha256_hex;

/// The version of the chart layout rules. Part of every figure plan entry and the cache key a
/// change to layout bytes must move.
pub const CHART_RENDERER_VERSION: &str = "conveyor-render-chart/1";

/// The default chart size, in CSS pixels.
pub const DEFAULT_WIDTH: u32 = 640;
/// The default chart height, in CSS pixels.
pub const DEFAULT_HEIGHT: u32 = 360;
/// The smallest chart this renderer will lay out.
pub const MIN_DIMENSION: u32 = 64;
/// The largest chart this renderer will lay out.
pub const MAX_DIMENSION: u32 = 4096;

/// The three chart shapes `content.render_chart` renders from ledger data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChartKind {
    /// One bar per point.
    Bar,
    /// One bar per point per series, grouped by point.
    GroupedBar,
    /// Label/value cards laid out in a grid.
    Scorecard,
}

impl ChartKind {
    /// Parse the wire spelling (`bar`, `grouped_bar` / `grouped-bar`, `scorecard`).
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "bar" | "bars" => Some(Self::Bar),
            "grouped_bar" | "grouped-bar" | "groupedbar" | "grouped_bars" | "grouped-bars" => {
                Some(Self::GroupedBar)
            }
            "scorecard" | "scorecards" | "score_card" | "score-card" => Some(Self::Scorecard),
            _ => None,
        }
    }

    /// The canonical wire spelling recorded in the figure plan.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Bar => "bar",
            Self::GroupedBar => "grouped_bar",
            Self::Scorecard => "scorecard",
        }
    }
}

/// One rendered point: its visible label, its numeric value for bars, and the display string
/// used by a scorecard.
#[derive(Clone, Debug, PartialEq)]
pub struct ChartPoint {
    /// The point's label.
    pub label: String,
    /// The numeric value; ignored by the scorecard layout when `display` is non-numeric.
    pub value: f64,
    /// The deterministic display string (a number formatted without trailing zeros, or text).
    pub display: String,
}

/// One named series of points.
#[derive(Clone, Debug, PartialEq)]
pub struct ChartSeries {
    /// The series name, shown in a grouped bar's legend.
    pub name: String,
    /// The points, in plan order.
    pub points: Vec<ChartPoint>,
}

/// The rendered chart: SVG text, its dimensions and its digest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderedChart {
    /// The static SVG document.
    pub svg: String,
    /// The declared output width.
    pub width: u32,
    /// The declared output height.
    pub height: u32,
    /// Lowercase hex SHA-256 of `svg.as_bytes()`.
    pub sha256: String,
    /// [`CHART_RENDERER_VERSION`].
    pub renderer_version: &'static str,
}

/// Why a chart could not be rendered.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ChartError {
    /// No series or points were supplied.
    #[error("a chart needs at least one series with at least one point")]
    NoData,
    /// The width or height is outside [`MIN_DIMENSION`]..=[`MAX_DIMENSION`].
    #[error("chart dimension {field} = {value} is outside {MIN_DIMENSION}..={MAX_DIMENSION}")]
    InvalidDimension {
        /// `width` or `height`.
        field: &'static str,
        /// The refused value.
        value: u32,
    },
    /// A bar/grouped-bar value was not numeric.
    #[error("point {label:?} has no numeric value for a bar chart")]
    NonNumeric {
        /// The point label.
        label: String,
    },
}

/// Render `kind` from `series` at `width` × `height`.
pub fn render_chart(
    kind: ChartKind,
    title: Option<&str>,
    series: &[ChartSeries],
    width: u32,
    height: u32,
) -> Result<RenderedChart, ChartError> {
    validate_dimension("width", width)?;
    validate_dimension("height", height)?;
    match kind {
        ChartKind::Bar => render_bar(title, series, width, height),
        ChartKind::GroupedBar => render_grouped_bar(title, series, width, height),
        ChartKind::Scorecard => render_scorecard(title, series, width, height),
    }
    .map(|svg| {
        let sha256 = sha256_hex(svg.as_bytes());
        RenderedChart {
            svg,
            width,
            height,
            sha256,
            renderer_version: CHART_RENDERER_VERSION,
        }
    })
}

fn validate_dimension(field: &'static str, value: u32) -> Result<(), ChartError> {
    if !(MIN_DIMENSION..=MAX_DIMENSION).contains(&value) {
        return Err(ChartError::InvalidDimension { field, value });
    }
    Ok(())
}

fn xml_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn num(value: f64) -> String {
    let rounded = (value * 100.0).round() / 100.0;
    if rounded.fract().abs() < 1e-9 {
        format!("{rounded:.0}")
    } else {
        let text = format!("{rounded:.2}");
        text.trim_end_matches('0').trim_end_matches('.').to_owned()
    }
}

fn truncate(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        text.to_owned()
    } else {
        let mut out: String = text.chars().take(max_chars.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

const PALETTE: [&str; 6] = [
    "#4f46e5", "#0ea5e9", "#10b981", "#f59e0b", "#ef4444", "#8b5cf6",
];

struct Frame {
    left: f64,
    right: f64,
    top: f64,
    bottom: f64,
    plot_width: f64,
    plot_height: f64,
}

fn frame(width: u32, height: u32) -> Frame {
    let width = f64::from(width);
    let height = f64::from(height);
    let left = 56.0;
    let right = 24.0;
    let top = 48.0;
    let bottom = 44.0;
    Frame {
        left,
        right,
        top,
        bottom,
        plot_width: (width - left - right).max(1.0),
        plot_height: (height - top - bottom).max(1.0),
    }
}

fn open_svg(title: Option<&str>, width: u32, height: u32) -> String {
    let title = title
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .unwrap_or("Chart");
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" \
         viewBox=\"0 0 {width} {height}\" role=\"img\">\
         <title>{}</title>\
         <rect x=\"0\" y=\"0\" width=\"{width}\" height=\"{height}\" fill=\"#ffffff\"/>",
        xml_escape(title)
    )
}

fn chart_title(title: Option<&str>, frame: &Frame) -> String {
    let Some(title) = title.map(str::trim).filter(|t| !t.is_empty()) else {
        return String::new();
    };
    format!(
        "<text x=\"{}\" y=\"28\" font-family=\"sans-serif\" font-size=\"16\" font-weight=\"600\" \
         fill=\"#0f172a\">{}</text>",
        num(frame.left),
        xml_escape(&truncate(title, 72))
    )
}

fn bars_svg(
    title: Option<&str>,
    series: &[ChartSeries],
    width: u32,
    height: u32,
    grouped: bool,
) -> Result<String, ChartError> {
    let nonempty: Vec<&ChartSeries> = series
        .iter()
        .filter(|series| !series.points.is_empty())
        .collect();
    if nonempty.is_empty() {
        return Err(ChartError::NoData);
    }
    let f = frame(width, height);
    let max_points = nonempty
        .iter()
        .map(|series| series.points.len())
        .max()
        .unwrap_or(0);
    if max_points == 0 {
        return Err(ChartError::NoData);
    }
    let mut max_abs = 0.0_f64;
    for series in &nonempty {
        for point in &series.points {
            if !point.value.is_finite() {
                return Err(ChartError::NonNumeric {
                    label: point.label.clone(),
                });
            }
            max_abs = max_abs.max(point.value.abs());
        }
    }
    let scale_max = if max_abs > 0.0 { max_abs } else { 1.0 };
    let baseline = f.top + f.plot_height;
    let mut svg = open_svg(title, width, height);
    svg.push_str(&chart_title(title, &f));
    // Baseline and axis labels.
    svg.push_str(&format!(
        "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"#cbd5e1\" stroke-width=\"1\"/>\
         <text x=\"{}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"10\" fill=\"#64748b\" \
         text-anchor=\"end\">{}</text>",
        num(f.left),
        num(baseline),
        num(f.left + f.plot_width),
        num(baseline),
        num(f.left - 8.0),
        num(f.top + 10.0),
        num(scale_max)
    ));
    svg.push_str(&format!(
        "<text x=\"{}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"10\" fill=\"#64748b\" \
         text-anchor=\"end\">0</text>",
        num(f.left - 8.0),
        num(baseline)
    ));

    let series_count = if grouped { nonempty.len() } else { 1 };
    let slot = f.plot_width / max_points as f64;
    let group_width = (slot * 0.8).max(1.0);
    let bar_width = (group_width / series_count as f64).max(1.0);

    if grouped && nonempty.len() > 1 {
        let mut legend_x = f.left;
        for (index, series) in nonempty.iter().enumerate() {
            let color = PALETTE[index % PALETTE.len()];
            svg.push_str(&format!(
                "<rect x=\"{}\" y=\"34\" width=\"10\" height=\"10\" fill=\"{color}\"/>\
                 <text x=\"{}\" y=\"43\" font-family=\"sans-serif\" font-size=\"10\" \
                 fill=\"#334155\">{}</text>",
                num(legend_x),
                num(legend_x + 14.0),
                xml_escape(&truncate(&series.name, 24))
            ));
            legend_x += 120.0;
        }
    }

    for point_index in 0..max_points {
        let group_x = f.left + point_index as f64 * slot + (slot - group_width) / 2.0;
        let mut label: Option<&str> = None;
        let series_indices: Vec<usize> = if grouped {
            (0..nonempty.len()).collect()
        } else {
            vec![0]
        };
        for (draw_index, series_index) in series_indices.into_iter().enumerate() {
            let series = nonempty[series_index];
            let Some(point) = series.points.get(point_index) else {
                continue;
            };
            if label.is_none() {
                label = Some(point.label.as_str());
            }
            let bar_height = (point.value.abs() / scale_max * f.plot_height).max(0.0);
            let x = group_x + draw_index as f64 * bar_width;
            let y = if point.value >= 0.0 {
                baseline - bar_height
            } else {
                baseline
            };
            let color = PALETTE[series_index % PALETTE.len()];
            svg.push_str(&format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{color}\"/>\
                 <text x=\"{}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"10\" \
                 fill=\"#334155\" text-anchor=\"middle\">{}</text>",
                num(x),
                num(y),
                num((bar_width * 0.92).max(1.0)),
                num(bar_height),
                num(x + bar_width / 2.0),
                num((y - 4.0).max(f.top + 10.0)),
                xml_escape(&truncate(&point.display, 12))
            ));
        }
        if let Some(label) = label {
            svg.push_str(&format!(
                "<text x=\"{}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"11\" \
                 fill=\"#334155\" text-anchor=\"middle\">{}</text>",
                num(group_x + group_width / 2.0),
                num(baseline + 20.0),
                xml_escape(&truncate(label, 18))
            ));
        }
    }
    svg.push_str("</svg>");
    Ok(svg)
}

fn render_bar(
    title: Option<&str>,
    series: &[ChartSeries],
    width: u32,
    height: u32,
) -> Result<String, ChartError> {
    // A bar chart uses the first non-empty series' points; multiple series with a bar request
    // are drawn as a single bar series in plan order so no supplied value is silently dropped.
    let nonempty: Vec<&ChartSeries> = series
        .iter()
        .filter(|series| !series.points.is_empty())
        .collect();
    if nonempty.is_empty() {
        return Err(ChartError::NoData);
    }
    if nonempty.len() == 1 {
        return bars_svg(title, &[nonempty[0].clone()], width, height, false);
    }
    let mut points = Vec::new();
    for series in nonempty {
        points.extend(series.points.iter().cloned());
    }
    let combined = ChartSeries {
        name: "value".to_owned(),
        points,
    };
    bars_svg(title, &[combined], width, height, false)
}

fn render_grouped_bar(
    title: Option<&str>,
    series: &[ChartSeries],
    width: u32,
    height: u32,
) -> Result<String, ChartError> {
    bars_svg(title, series, width, height, true)
}

fn render_scorecard(
    title: Option<&str>,
    series: &[ChartSeries],
    width: u32,
    height: u32,
) -> Result<String, ChartError> {
    let points: Vec<&ChartPoint> = series
        .iter()
        .flat_map(|series| series.points.iter())
        .collect();
    if points.is_empty() {
        return Err(ChartError::NoData);
    }
    let f = frame(width, height);
    let columns = points.len().clamp(1, 3);
    let rows = points.len().div_ceil(columns).max(1);
    let cell_width = f.plot_width / columns as f64;
    let cell_height = f.plot_height / rows as f64;
    let gap = 12.0;
    let mut svg = open_svg(title, width, height);
    svg.push_str(&chart_title(title, &f));
    for (index, point) in points.iter().enumerate() {
        let row = index / columns;
        let column = index % columns;
        let x = f.left + column as f64 * cell_width;
        let y = f.top + row as f64 * cell_height;
        let inner_width = (cell_width - gap).max(1.0);
        let inner_height = (cell_height - gap).max(1.0);
        let display = if point.display.is_empty() {
            num(point.value)
        } else {
            point.display.clone()
        };
        svg.push_str(&format!(
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"6\" fill=\"#f8fafc\" \
             stroke=\"#e2e8f0\" stroke-width=\"1\"/>\
             <text x=\"{}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"12\" fill=\"#475569\">{}</text>\
             <text x=\"{}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"24\" font-weight=\"700\" \
             fill=\"#0f172a\">{}</text>",
            num(x),
            num(y),
            num(inner_width),
            num(inner_height),
            num(x + 12.0),
            num(y + 24.0),
            xml_escape(&truncate(&point.label, 28)),
            num(x + 12.0),
            num(y + inner_height - 16.0),
            xml_escape(&truncate(&display, 20))
        ));
    }
    svg.push_str("</svg>");
    Ok(svg)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point(label: &str, value: f64) -> ChartPoint {
        ChartPoint {
            label: label.to_owned(),
            value,
            display: num(value),
        }
    }

    #[test]
    fn the_same_points_render_byte_identical_svg() {
        let series = vec![ChartSeries {
            name: "pass".to_owned(),
            points: vec![point("baseline", 0.70), point("candidate", 0.82)],
        }];
        let first = render_chart(ChartKind::Bar, Some("Pass rate"), &series, 640, 360)
            .expect("the bar chart renders");
        let second = render_chart(ChartKind::Bar, Some("Pass rate"), &series, 640, 360)
            .expect("the bar chart renders");
        assert_eq!(first.svg, second.svg);
        assert_eq!(first.sha256, second.sha256);
        assert!(first.svg.starts_with("<svg "));
        assert!(first.svg.contains("http://www.w3.org/2000/svg"));
        assert!(!first.svg.contains("<script"));
    }

    #[test]
    fn text_is_xml_escaped() {
        let series = vec![ChartSeries {
            name: "x".to_owned(),
            points: vec![point("<&\"'>", 1.0)],
        }];
        let rendered = render_chart(ChartKind::Scorecard, Some("<title>"), &series, 480, 240)
            .expect("the scorecard renders");
        assert!(rendered.svg.contains("&lt;title&gt;"));
        assert!(!rendered.svg.contains("<title><title>"));
    }

    #[test]
    fn an_empty_series_is_refused() {
        assert_eq!(
            render_chart(ChartKind::Bar, None, &[], 640, 360).unwrap_err(),
            ChartError::NoData
        );
    }
}
