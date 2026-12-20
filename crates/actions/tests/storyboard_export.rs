//! conveyor#2188 — `storyboards.export`: one board as CSV, EDL, FCPXML or PDF.
//!
//! The scenarios: the CSV is the nineteen legacy columns in scene/panel order with RFC-4180
//! quoting; the EDL and FCPXML carry one timed event per panel; the PDF is a real PDF and the
//! action reports its panel count; a board never crosses a tenant boundary and an unknown format
//! is refused before any work.
//!
//! The fixture deliberately reorders the board across its scene boundary (`C`, `A`, `B`) so a
//! correct export must group by scene and then panel position, not by board position.

#[path = "support/mod.rs"]
mod support;

use base64::Engine as _;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const OTHER: &str = "dev:bob";

/// The exact legacy header the CSV must carry, in order.
const CSV_HEADER: &str = "scene,shot_key,position,shot_size,angle,movement,lens,\
duration_seconds,action_description,dialogue,vo_text,sfx_cue,music_cue,characters,props,\
art_style,aspect_ratio,transition_out,status";

fn key() -> String {
    format!("sbe-{}", Uuid::now_v7().simple())
}

/// One scene with its panels.
fn scene(title: &str, panels: Value) -> Value {
    json!({"title": title, "synopsis": "", "panels": panels})
}

/// One panel; `duration_seconds: 0.0` is the "not decided yet" value the export must default.
fn panel(shot: &str, action: &str, duration: f64, characters: &[&str], props: &[&str]) -> Value {
    json!({
        "action_description": action,
        "dialogue": "",
        "vo_text": "",
        "shot_number": shot,
        "shot_size": "CU",
        "angle": "low",
        "movement": "push_in",
        "transition_out": "cut",
        "duration_seconds": duration,
        "characters": characters,
        "props": props,
        "location": Value::Null,
    })
}

/// A two-scene, three-panel board in the primary tenant, reordered to `2A, 1A, 1B`.
async fn seeded_board(running: &support::Running) -> String {
    let (status, body) = running
        .invoke(
            "storyboards.create",
            TOKEN,
            json!({
                "key": key(),
                "title": "Night watch",
                "verbatim_items": [],
                "assets": [
                    {"kind": "character", "key": "mara", "name": "Mara"},
                    {"kind": "prop", "key": "lantern", "name": "Lantern"},
                ],
                "scenes": [
                    scene("Rooftop", json!([
                        panel("1A", "she waits, then runs", 2.0, &["Mara"], &["Lantern"]),
                        panel("1B", "the jump", 3.0, &[], &[]),
                    ])),
                    scene("Alley", json!([panel("2A", "he turns", 0.0, &[], &[])])),
                ],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let board = body["output"].clone();
    let id = board["id"].as_str().expect("the board id").to_owned();

    // (shot_number, id, lock_version) for every panel, in board order.
    let mut pairs: Vec<(String, String, i64)> = Vec::new();
    for scene in board["scenes"].as_array().expect("scenes") {
        for panel in scene["panels"].as_array().expect("panels") {
            pairs.push((
                panel["shot_number"].as_str().expect("a shot").to_owned(),
                panel["id"].as_str().expect("a panel id").to_owned(),
                panel["lock_version"].as_i64().expect("a lock"),
            ));
        }
    }
    let moves: Vec<Value> = ["2A", "1A", "1B"]
        .iter()
        .map(|shot| {
            let (_, id, lock) = pairs
                .iter()
                .find(|(name, _, _)| name == shot)
                .unwrap_or_else(|| panic!("no panel {shot}"));
            json!({"id": id, "lock_version": lock})
        })
        .collect();
    let (status, body) = running
        .invoke(
            "storyboards.reorder",
            TOKEN,
            json!({"id": id, "panels": moves}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    id
}

/// Invoke the export and return the status, body and decoded artefact.
async fn export(
    running: &support::Running,
    token: &str,
    id: &str,
    format: &str,
) -> (u16, Value, Vec<u8>) {
    let (status, body) = running
        .invoke(
            "storyboards.export",
            token,
            json!({"id": id, "format": format, "as": "inline"}),
            None,
            None,
            None,
        )
        .await;
    let bytes = body["output"]["base64"]
        .as_str()
        .map(|encoded| {
            base64::engine::general_purpose::STANDARD
                .decode(encoded)
                .expect("the artefact is base64")
        })
        .unwrap_or_default();
    (status, body, bytes)
}

/// The CSV rows' `shot_key` column, in order.
fn shot_keys(csv: &str) -> Vec<String> {
    csv.lines()
        .skip(1)
        .map(|line| line.split(',').nth(1).unwrap_or_default().to_owned())
        .collect()
}

// @verify=SBE.1.1 — the CSV: the exact legacy header, one row per panel in scene/panel order,
// RFC-4180 quoting of a comma-bearing cell, and asset ids resolved to names.
#[tokio::test]
async fn csv_is_the_legacy_columns_in_scene_order() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let id = seeded_board(&running).await;

    let (status, body, bytes) = export(&running, TOKEN, &id, "csv").await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["media_type"], "text/csv");
    assert_eq!(body["output"]["panel_count"], 3, "{body}");
    let csv = String::from_utf8(bytes.clone()).expect("CSV is UTF-8");
    assert_eq!(csv.len() as u64, body["output"]["bytes"], "{body}");

    let mut rows = csv.lines();
    assert_eq!(rows.next(), Some(CSV_HEADER), "the legacy header");
    assert_eq!(
        shot_keys(&csv),
        ["1A", "1B", "2A"],
        "scene then panel order, not board position order: {csv}"
    );
    // The comma-bearing action description is quoted; the resolved names are `; `-joined.
    assert!(csv.contains("\"she waits, then runs\""), "{csv}");
    let first = rows
        .find(|row| row.starts_with("scene-1,1A,"))
        .expect("the 1A row");
    assert!(
        first.contains("Mara") && first.contains("Lantern"),
        "{first}"
    );
    // The zero duration was defaulted to the legacy 4 seconds.
    assert!(
        rows.any(|row| row.starts_with("scene-2,2A,") && row.contains(",4,")),
        "the zero duration was not defaulted: {csv}"
    );
}

// @verify=SBE.1.2 — the EDL: TITLE and FCM at 24 fps with one event per panel; the FCPXML: three
// gaps, the sequence's total duration and every closing tag.
#[tokio::test]
async fn edl_and_fcpxml_carry_one_event_per_panel() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let id = seeded_board(&running).await;

    let (status, body, bytes) = export(&running, TOKEN, &id, "edl").await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["media_type"], "text/plain");
    let edl = String::from_utf8(bytes).expect("EDL is UTF-8");
    let lines: Vec<&str> = edl.lines().collect();
    assert_eq!(lines[0], "TITLE: Night watch");
    assert_eq!(lines[1], "FCM: NON-DROP FRAME");
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.contains("  AX       V     C        "))
            .count(),
        3,
        "{edl}"
    );
    // Panel A: 2 s. Panel B: 3 s. Panel C: 4 s (defaulted), so the record runs to 9 s.
    assert!(
        edl.contains(
            "001  AX       V     C        00:00:00:00 00:00:02:00 00:00:00:00 00:00:02:00"
        ),
        "{edl}"
    );
    assert!(
        edl.contains(
            "003  AX       V     C        00:00:00:00 00:00:04:00 00:00:05:00 00:00:09:00"
        ),
        "{edl}"
    );
    assert_eq!(edl.matches("* FROM CLIP NAME: ").count(), 3, "{edl}");

    let (status, body, bytes) = export(&running, TOKEN, &id, "fcpxml").await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["media_type"], "application/xml");
    let xml = String::from_utf8(bytes).expect("FCPXML is UTF-8");
    assert!(
        xml.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"),
        "{xml}"
    );
    assert!(xml.contains("<!DOCTYPE fcpxml>"));
    assert!(xml.contains("<fcpxml version=\"1.9\">"));
    assert_eq!(xml.matches("<gap ").count(), 3, "{xml}");
    // 48 + 72 + 96 frames.
    assert!(xml.contains("duration=\"216/24s\""), "{xml}");
    assert!(
        xml.contains("</spine></sequence></project></event></library>"),
        "{xml}"
    );
}

// The PDF at the action level: the renderer produced a real PDF and the action reports the
// board's panel count. SBE.1.3's content claim (every panel once, the named placeholder) is
// asserted on the SVG page layer in `storyboard_export_pdf.rs`, where it can fail.
#[tokio::test]
async fn pdf_is_a_real_pdf() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let id = seeded_board(&running).await;

    let (status, body, bytes) = export(&running, TOKEN, &id, "pdf").await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["media_type"], "application/pdf");
    assert_eq!(body["output"]["panel_count"], 3, "{body}");
    assert!(
        bytes.starts_with(b"%PDF-"),
        "not a PDF: {:?}",
        &bytes[..4.min(bytes.len())]
    );
}

// @verify=SBE.1.3 — the document carries every panel exactly once, each frame well names the
// placeholder, the text is XML-escaped and two runs are byte-identical. Asserted on the SVG page
// layer the PDF is converted from: a PDF's text is glyph outlines, so its content cannot be
// asserted from the bytes (#2188's audit found the old assertion vacuous).
#[test]
fn the_pdf_page_layer_carries_every_panel_and_the_named_placeholder() {
    use conveyor_actions::storyboard_export::PanelLine;
    use conveyor_actions::storyboard_export_pdf::pages;

    let line = |index: i32| PanelLine {
        scene_label: "scene-1".to_owned(),
        scene_position: Some(0),
        scene_title: "Opening".to_owned(),
        scene_synopsis: "A quiet street.".to_owned(),
        position: index,
        shot: format!("S{index}"),
        shot_size: "WS".to_owned(),
        angle: "High".to_owned(),
        movement: "Pan left".to_owned(),
        duration_seconds: 2.5,
        action: "The courier crosses & checks the door.".to_owned(),
        dialogue: "Anybody home?".to_owned(),
        vo_text: "Three days earlier.".to_owned(),
        characters: "Courier".to_owned(),
        props: "Parcel".to_owned(),
        transition_out: "Cut".to_owned(),
        status: "approved".to_owned(),
    };
    let lines: Vec<_> = (0..3).map(line).collect();
    let sheet = pages("Boarding house", &lines);
    assert_eq!(sheet.len(), 1, "three panels fit one page");
    let page = &sheet[0];
    for line in &lines {
        assert_eq!(
            page.matches(&line.shot).count(),
            1,
            "{} appears once",
            line.shot
        );
    }
    assert_eq!(page.matches("no frame stored").count(), lines.len());
    assert!(page.contains("&amp;"), "the ampersand is escaped");
    assert!(!page.contains(" & "), "no raw ampersand survives");
    assert_eq!(pages("Boarding house", &lines), sheet, "deterministic");
}

// @verify=SBE.1.4 — tenant isolation: a second tenant's export of the board is 404, and an
// unknown format string is refused by deserialization before any work.
#[tokio::test]
async fn another_tenant_cannot_export_the_board() {
    let pg = support::Pg::fresh().await;
    let _alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let _bob = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let running = support::Running::start(&pg).await;
    let id = seeded_board(&running).await;

    let (status, body) = running
        .invoke(
            "storyboards.export",
            OTHER,
            json!({"id": id, "format": "csv", "as": "inline"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{body}");
    assert_eq!(body["type"], "storyboard.not_found", "{body}");
}

/// `ExportFormat` accepts exactly the four wire spellings; anything else fails at deserialization.
#[test]
fn an_unknown_format_is_a_deserialization_error() {
    use conveyor_actions::storyboard_export::ExportFormat;
    for (spelling, format) in [
        ("csv", ExportFormat::Csv),
        ("edl", ExportFormat::Edl),
        ("fcpxml", ExportFormat::Fcpxml),
        ("pdf", ExportFormat::Pdf),
    ] {
        let parsed: ExportFormat =
            serde_json::from_value(json!(spelling)).expect("a known format parses");
        assert_eq!(parsed, format);
    }
    let refused = serde_json::from_value::<ExportFormat>(json!("tiff"));
    assert!(refused.is_err(), "an unknown format parsed: {refused:?}");
    let refused = serde_json::from_value::<ExportFormat>(json!("CSV"));
    assert!(
        refused.is_err(),
        "the wire spelling is lowercase: {refused:?}"
    );
}
