#![forbid(unsafe_code)]
//! conveyor#2188 — `storyboards.export`: one board, four interchange formats.
//!
//! The board model (`crate::storyboard::BoardView`) is nested and typed; every consumer of an
//! export — a spreadsheet, an editor, an XML pipeline, a printed pack — wants the same board as a
//! flat, ordered sequence of shots. This module owns that flattening ([`PanelLine`]) and the one
//! legacy column/cue mapping each format uses, so CSV, EDL, FCPXML and PDF cannot drift apart.
//!
//! **Two ways out, one cap each.** The inline form carries the artefact as base64 beside `bytes`
//! and `sha256`, exactly as `sheets.export` does, and is capped at
//! [`crate::sheets::MAX_INLINE_BYTES`]. Past that — and for a PDF a caller wants to keep —
//! `as: "document"` writes the bytes through the documents surface's one writer
//! (`create_from_bytes`), which owns object storage, the revision row and the upload contract.
//!
//! **A read that may store.** `effect = "read"`: the subject is the caller's board. Document mode
//! only stores bytes derived from that read, through the same writer every upload uses.

use std::collections::HashMap;

use base64::Engine as _;
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::documents::actions::{NewBytesDocument, create_from_bytes};
use crate::invoke::{ActionError, HandlerCtx};
use crate::sheets::{ExportDestination, MAX_INLINE_BYTES};
use crate::spec::sha256_hex;
use crate::storyboard::{BoardView, board_view, invalid, not_found, storyboard_error};

/// The export action's name, as the broker and the registry spell it.
pub const STORYBOARDS_EXPORT: &str = "storyboards.export";

/// The frames per second every timecode in the EDL and the FCPXML is counted at.
const FPS: u64 = 24;

/// The duration a panel with no usable duration is given, in seconds.
///
/// A legacy board could carry `0` for "not decided yet"; a zero-length shot breaks every
/// timecode consumer (an EDL event with `src_in == src_out`), so the export uses the legacy
/// default rather than emitting it.
const DEFAULT_DURATION_SECONDS: f64 = 4.0;

/// The 19 legacy columns of a storyboard CSV, in order.
const CSV_COLUMNS: [&str; 19] = [
    "scene",
    "shot_key",
    "position",
    "shot_size",
    "angle",
    "movement",
    "lens",
    "duration_seconds",
    "action_description",
    "dialogue",
    "vo_text",
    "sfx_cue",
    "music_cue",
    "characters",
    "props",
    "art_style",
    "aspect_ratio",
    "transition_out",
    "status",
];

/// The interchange format of one export.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum ExportFormat {
    /// The legacy 19-column CSV.
    Csv,
    /// A CMX-3600 EDL at 24 fps.
    Edl,
    /// A Final Cut Pro XML document.
    Fcpxml,
    /// A printable pack, one card per panel.
    Pdf,
}

impl ExportFormat {
    /// The filename extension.
    fn extension(self) -> &'static str {
        match self {
            ExportFormat::Csv => "csv",
            ExportFormat::Edl => "edl",
            ExportFormat::Fcpxml => "fcpxml",
            ExportFormat::Pdf => "pdf",
        }
    }

    /// The declared MIME type. `application/xml` is on the documents allowlist for this format.
    fn media_type(self) -> &'static str {
        match self {
            ExportFormat::Csv => "text/csv",
            ExportFormat::Edl => "text/plain",
            ExportFormat::Fcpxml => "application/xml",
            ExportFormat::Pdf => "application/pdf",
        }
    }
}

/// `storyboards.export` input: one version and where to put its rendered file.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StoryboardExportIn {
    /// The version row id.
    pub id: Uuid,
    /// `csv | edl | fcpxml | pdf`.
    pub format: ExportFormat,
    /// `inline` (default) or `document`.
    #[serde(rename = "as", default)]
    pub destination: ExportDestination,
}

/// The rendered board: its identity, and its bytes in one of the two forms.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct StoryboardExportOut {
    /// The artefact's MIME type.
    pub media_type: String,
    /// The artefact's length before base64, in bytes.
    pub bytes: u64,
    /// SHA-256 of the artefact, lowercase hex.
    pub sha256: String,
    /// How many panels were exported.
    pub panel_count: u64,
    /// The artefact itself, standard base64 (padded). Present in `inline` mode.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base64: Option<String>,
    /// The stored document's id. Present in `document` mode.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_id: Option<String>,
}

/// One panel flattened for an interchange format.
///
/// The fields are the union of what the four formats need: the CSV columns, the EDL event's clip
/// name and comment, the FCPXML gap's name and note, and the PDF card's text. Asset ids are
/// already resolved to names; `scene_position` is `None` for a panel no scene claims, which sorts
/// after every assigned panel.
#[derive(Clone, Debug)]
#[doc(hidden)]
pub struct PanelLine {
    /// A stable scene label (`scene-1`, …); the CSV `scene` cell.
    pub scene_label: String,
    /// The scene's board position; `None` for an unassigned panel.
    pub scene_position: Option<i32>,
    /// The scene title. Part of the shared line contract the PDF renderer compiles against;
    /// that card layout does not draw it yet, so it is unread by this crate's own formats.
    #[allow(dead_code)]
    pub scene_title: String,
    /// The scene synopsis, unread by this crate's own formats for the same reason.
    #[allow(dead_code)]
    pub scene_synopsis: String,
    /// The panel's board-wide position.
    pub position: i32,
    /// The shot key: the panel's shot number, else `shot-{position+1}`.
    pub shot: String,
    /// The shot-size vocabulary value.
    pub shot_size: String,
    /// The camera-angle vocabulary value.
    pub angle: String,
    /// The camera-movement vocabulary value.
    pub movement: String,
    /// The shot duration in seconds, never zero.
    pub duration_seconds: f64,
    /// What happens in the shot.
    pub action: String,
    /// Spoken dialogue.
    pub dialogue: String,
    /// Voice-over text.
    pub vo_text: String,
    /// Resolved character names, joined `"; "`.
    pub characters: String,
    /// Resolved prop names, joined `"; "`.
    pub props: String,
    /// The outgoing transition.
    pub transition_out: String,
    /// `approved` when the panel carries an approval stamp, else `draft`.
    pub status: String,
}

/// Render one storyboard version as the caller's chosen format.
#[crate::action(
    name = "storyboards.export",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn storyboards_export(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: StoryboardExportIn,
) -> Result<StoryboardExportOut, ActionError> {
    let view = store::storyboard::get_version_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| storyboard_error(error, "storyboards.export"))?
        .ok_or_else(not_found)?;
    let board = board_view(&view);
    let lines = panel_lines(&board);
    let title = board.storyboard.title.clone();
    let bytes = render(input.format, &title, &lines)?;
    let sha256 = sha256_hex(&bytes);
    let length = bytes.len() as u64;
    let panel_count = lines.len() as u64;
    let media_type = input.format.media_type();

    match input.destination {
        ExportDestination::Inline => {
            if bytes.len() > MAX_INLINE_BYTES {
                return Err(invalid(
                    "as",
                    "too_large",
                    format!(
                        "the {media_type} export is {} bytes; the inline cap is {MAX_INLINE_BYTES} \
                         — send `\"as\": \"document\"` to store it instead",
                        bytes.len()
                    ),
                ));
            }
            Ok(StoryboardExportOut {
                media_type: media_type.to_owned(),
                bytes: length,
                sha256,
                panel_count,
                base64: Some(base64::engine::general_purpose::STANDARD.encode(&bytes)),
                document_id: None,
            })
        }
        ExportDestination::Document => {
            let filename = format!(
                "storyboard-{}.{}",
                board.storyboard.key,
                input.format.extension()
            );
            let (document, _size) = create_from_bytes(
                tx,
                &ctx.call(),
                NewBytesDocument {
                    action: STORYBOARDS_EXPORT,
                    title: &filename,
                    content_type: media_type,
                    kind: "export",
                    project_id: None,
                    card_id: None,
                    parent_document_id: None,
                    category: None,
                    unit: None,
                    meta: None,
                },
                bytes,
            )
            .await?;
            Ok(StoryboardExportOut {
                media_type: media_type.to_owned(),
                bytes: length,
                sha256,
                panel_count,
                base64: None,
                document_id: Some(document.id),
            })
        }
    }
}

/// Flatten a board into its ordered panel lines.
///
/// Scenes sort by position and panels by position; a panel no scene claims (`scene_position:
/// None`) sorts last. The store already orders both, so this is a defensive total order rather
/// than a repair — a reorder across scenes moves a board position past a scene boundary, and the
/// export must still group by scene.
pub(crate) fn panel_lines(board: &BoardView) -> Vec<PanelLine> {
    let names: HashMap<&str, &str> = board
        .assets
        .iter()
        .map(|asset| (asset.id.as_str(), asset.name.as_str()))
        .collect();
    let resolve = |ids: &[String]| {
        ids.iter()
            .map(|id| names.get(id.as_str()).copied().unwrap_or(id.as_str()))
            .collect::<Vec<_>>()
            .join("; ")
    };

    let mut lines = Vec::new();
    for scene in &board.scenes {
        for panel in &scene.panels {
            let shot = if panel.shot_number.trim().is_empty() {
                format!("shot-{}", panel.position + 1)
            } else {
                panel.shot_number.clone()
            };
            lines.push(PanelLine {
                scene_label: format!("scene-{}", scene.position + 1),
                scene_position: Some(scene.position),
                scene_title: scene.title.clone(),
                scene_synopsis: scene.synopsis.clone(),
                position: panel.position,
                shot,
                shot_size: panel.shot_size.clone(),
                angle: panel.angle.clone(),
                movement: panel.movement.clone(),
                duration_seconds: if panel.duration_seconds > 0.0 {
                    panel.duration_seconds
                } else {
                    DEFAULT_DURATION_SECONDS
                },
                action: panel.action_description.clone(),
                dialogue: panel.dialogue.clone(),
                vo_text: panel.vo_text.clone(),
                characters: resolve(&panel.characters),
                props: resolve(&panel.props),
                transition_out: panel.transition_out.clone(),
                status: if panel.approved_at.is_some() {
                    "approved".to_owned()
                } else {
                    "draft".to_owned()
                },
            });
        }
    }
    lines.sort_by_key(|line| (line.scene_position.unwrap_or(i32::MAX), line.position));
    lines
}

/// Render the lines as the chosen format.
fn render(format: ExportFormat, title: &str, lines: &[PanelLine]) -> Result<Vec<u8>, ActionError> {
    Ok(match format {
        ExportFormat::Csv => render_csv(lines),
        ExportFormat::Edl => render_edl(title, lines),
        ExportFormat::Fcpxml => render_fcpxml(title, lines),
        ExportFormat::Pdf => {
            super::storyboard_export_pdf::render(title, lines).map_err(|detail| {
                tracing::error!(%detail, "the storyboard PDF renderer failed");
                ActionError::internal()
            })?
        }
    })
}

/// The CSV: the exact 19 legacy columns, one row per panel, RFC-4180 minimal quoting.
fn render_csv(lines: &[PanelLine]) -> Vec<u8> {
    let mut out = String::new();
    push_csv_row(&mut out, &CSV_COLUMNS);
    for line in lines {
        let position = line.position.to_string();
        let duration = line.duration_seconds.to_string();
        push_csv_row(
            &mut out,
            &[
                &line.scene_label,
                &line.shot,
                &position,
                &line.shot_size,
                &line.angle,
                &line.movement,
                // `lens` has no column in the board model.
                "",
                &duration,
                &line.action,
                &line.dialogue,
                &line.vo_text,
                // `sfx_cue` and `music_cue` have no column in the board model.
                "",
                "",
                &line.characters,
                &line.props,
                // `art_style` and `aspect_ratio` have no column in the board model.
                "",
                "",
                &line.transition_out,
                &line.status,
            ],
        );
    }
    out.into_bytes()
}

/// Write one CSV record (RFC-4180, minimal quoting, `\n` terminator).
fn push_csv_row(out: &mut String, cells: &[&str]) {
    for (index, cell) in cells.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        push_csv_cell(out, cell);
    }
    out.push('\n');
}

/// Write one CSV field, quoting it only when it carries a delimiter, a quote or a line break.
fn push_csv_cell(out: &mut String, cell: &str) {
    if !cell.contains([',', '"', '\n', '\r']) {
        out.push_str(cell);
        return;
    }
    out.push('"');
    for ch in cell.chars() {
        if ch == '"' {
            out.push('"');
        }
        out.push(ch);
    }
    out.push('"');
}

/// The EDL: a CMX-3600 event per panel at 24 fps.
///
/// Each panel is its own source clip, so its source timecode starts at `00:00:00:00` and runs to
/// its duration; the record timecode is the program timeline and is cumulative.
fn render_edl(title: &str, lines: &[PanelLine]) -> Vec<u8> {
    let mut out = format!("TITLE: {title}\nFCM: NON-DROP FRAME\n");
    let mut elapsed = 0_u64;
    for (index, line) in lines.iter().enumerate() {
        let frames = frames(line.duration_seconds);
        out.push_str(&format!(
            "{:03}  AX       V     C        {} {} {} {}\n",
            index + 1,
            timecode(0),
            timecode(frames),
            timecode(elapsed),
            timecode(elapsed + frames),
        ));
        out.push_str(&format!("* FROM CLIP NAME: {}\n", line.shot));
        let comment = comment_text(line);
        if !comment.is_empty() {
            out.push_str(&format!("* {comment}\n"));
        }
        elapsed += frames;
    }
    out.into_bytes()
}

/// The FCPXML: one `<gap>` per panel, laid end to end, with its action or dialogue as a note.
fn render_fcpxml(title: &str, lines: &[PanelLine]) -> Vec<u8> {
    let total: u64 = lines.iter().map(|line| frames(line.duration_seconds)).sum();
    let title = xml_escape(title);
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE fcpxml>\n<fcpxml version=\"1.9\">\n",
    );
    out.push_str(
        "<resources><format id=\"r1\" name=\"FFVideoFormat1080p24\" frameDuration=\"1/24s\" \
         width=\"1920\" height=\"1080\"/></resources>\n",
    );
    out.push_str(&format!(
        "<library><event name=\"{title}\"><project name=\"{title}\"><sequence format=\"r1\" \
         duration=\"{total}/24s\" tcStart=\"0s\" tcFormat=\"NDF\"><spine>\n"
    ));
    let mut offset = 0_u64;
    for line in lines {
        let frames = frames(line.duration_seconds);
        out.push_str(&format!(
            "<gap name=\"{}\" offset=\"{offset}/24s\" duration=\"{frames}/24s\" start=\"0s\">",
            xml_escape(&line.shot),
        ));
        let note = comment_text(line);
        if !note.is_empty() {
            out.push_str(&format!("<note>{}</note>", xml_escape(note)));
        }
        out.push_str("</gap>\n");
        offset += frames;
    }
    out.push_str("</spine></sequence></project></event></library>\n</fcpxml>\n");
    out.into_bytes()
}

/// The panel's most useful one-line comment: its action, else its dialogue.
fn comment_text(line: &PanelLine) -> &str {
    if !line.action.trim().is_empty() {
        &line.action
    } else if !line.dialogue.trim().is_empty() {
        &line.dialogue
    } else {
        ""
    }
}

/// A duration as whole frames, never zero (a zero-length event breaks every timecode consumer).
fn frames(seconds: f64) -> u64 {
    (seconds * FPS as f64).round().max(1.0) as u64
}

/// One SMPTE `HH:MM:SS:FF` timecode at 24 fps, non-drop frame.
fn timecode(frame: u64) -> String {
    let seconds = frame / FPS;
    format!(
        "{:02}:{:02}:{:02}:{:02}",
        seconds / 3600,
        (seconds / 60) % 60,
        seconds % 60,
        frame % FPS
    )
}

/// XML-escape a value for element text or a double-quoted attribute.
fn xml_escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(position: i32, shot: &str, duration: f64) -> PanelLine {
        PanelLine {
            scene_label: "scene-1".to_owned(),
            scene_position: Some(0),
            scene_title: "Rooftop".to_owned(),
            scene_synopsis: "Night.".to_owned(),
            position,
            shot: shot.to_owned(),
            shot_size: "CU".to_owned(),
            angle: "low".to_owned(),
            movement: "push_in".to_owned(),
            duration_seconds: duration,
            action: "she waits, then runs".to_owned(),
            dialogue: "Go!".to_owned(),
            vo_text: String::new(),
            characters: "Mara".to_owned(),
            props: "Lantern; Rope".to_owned(),
            transition_out: "cut".to_owned(),
            status: "draft".to_owned(),
        }
    }

    #[test]
    fn csv_quotes_only_what_needs_it() {
        let csv = String::from_utf8(render_csv(&[line(0, "1A", 2.0)])).expect("csv is UTF-8");
        let mut rows = csv.lines();
        assert_eq!(rows.next().expect("a header"), CSV_COLUMNS.join(","));
        let row = rows.next().expect("one data row");
        assert!(row.contains("\"she waits, then runs\""), "{row}");
        assert!(row.starts_with("scene-1,1A,0,CU,low,push_in,,2,"), "{row}");
        assert!(row.ends_with(",Mara,Lantern; Rope,,,cut,draft"), "{row}");
        assert_eq!(rows.next(), None);
    }

    #[test]
    fn edl_timecodes_are_cumulative_at_24_fps() {
        let lines = [line(0, "1A", 2.0), line(1, "1B", 3.5)];
        let edl = String::from_utf8(render_edl("Night watch", &lines)).expect("edl is UTF-8");
        let lines: Vec<&str> = edl.lines().collect();
        assert_eq!(lines[0], "TITLE: Night watch");
        assert_eq!(lines[1], "FCM: NON-DROP FRAME");
        // Every panel is its own source clip: source starts at zero; record is cumulative.
        assert_eq!(
            lines[2],
            "001  AX       V     C        00:00:00:00 00:00:02:00 00:00:00:00 00:00:02:00"
        );
        assert_eq!(lines[3], "* FROM CLIP NAME: 1A");
        assert_eq!(lines[4], "* she waits, then runs");
        // 3.5 s is 84 frames: source 00:00:00:00 → 00:00:03:12, record 00:00:02:00 → 00:00:05:12.
        assert!(
            lines[5].ends_with("00:00:00:00 00:00:03:12 00:00:02:00 00:00:05:12"),
            "{edl}"
        );
    }

    #[test]
    fn fcpxml_escapes_and_closes_every_tag() {
        let mut panel = line(0, "1A", 2.0);
        panel.action = "she waits <then> runs & \"fast\"".to_owned();
        let xml = String::from_utf8(render_fcpxml("Night & day", &[panel])).expect("UTF-8");
        assert!(xml.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"));
        assert!(xml.contains("<!DOCTYPE fcpxml>"));
        assert!(xml.contains("<fcpxml version=\"1.9\">"));
        assert!(xml.contains("<event name=\"Night &amp; day\">"));
        assert_eq!(xml.matches("<gap ").count(), 1);
        assert!(xml.contains("<note>she waits &lt;then&gt; runs &amp; &quot;fast&quot;</note>"));
        assert!(xml.contains("duration=\"48/24s\""));
        assert!(xml.ends_with("</spine></sequence></project></event></library>\n</fcpxml>\n"));
    }
}
