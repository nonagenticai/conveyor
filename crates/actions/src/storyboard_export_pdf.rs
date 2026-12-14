//! The printable contact sheet behind `storyboards.export` (#2188).
//!
//! Layout parity with the legacy PDF: A4 landscape (1122.52 × 793.70 px at 96 dpi), a ~12 mm
//! (45 px) margin, three columns by four rows of cards with a 15 px gutter, and a 16:9 frame
//! well at the top of every card. The well is always a bordered placeholder: conveyor stores no
//! frame, so the legacy "no frame yet" branch is the only branch, and a card can never show a
//! broken image.
//!
//! Pages are SVGs converted by `conveyor_render::pdf_from_svgs`, the same single conversion the
//! deck path uses — one layout pass, not a second renderer. The output is deterministic: no
//! clock, no generated ids, so the same board renders the same bytes.

use conveyor_render::pdf_from_svgs;

use super::storyboard_export::PanelLine;

/// A4 landscape at 96 dpi (297 mm × 210 mm), the canvas `crates/render` already guarantees.
const PAGE_WIDTH: f64 = 1122.52;
/// A4 landscape height at 96 dpi (210 mm).
const PAGE_HEIGHT: f64 = 793.70;
/// The ~12 mm page margin, in canvas units.
const MARGIN: f64 = 45.0;
/// Cards across one page.
const COLUMNS: usize = 3;
/// Cards down one page.
const ROWS: usize = 4;
/// One page of the contact sheet.
const CARDS_PER_PAGE: usize = COLUMNS * ROWS;
/// The gutter between two neighbouring cards.
const GUTTER: f64 = 15.0;
/// The top of the card grid, leaving room for the title line.
const GRID_TOP: f64 = 58.0;

/// The card width: the page width less both margins and the inter-column gutters.
const CARD_WIDTH: f64 =
    (PAGE_WIDTH - 2.0 * MARGIN - (COLUMNS - 1) as f64 * GUTTER) / COLUMNS as f64;
/// The card height: the page height less the margins, the grid top and the row gutters.
const CARD_HEIGHT: f64 =
    (PAGE_HEIGHT - MARGIN - GRID_TOP - (ROWS - 1) as f64 * GUTTER) / ROWS as f64;
/// Padding inside a card.
const CARD_PAD: f64 = 8.0;
/// The frame well's width.
const WELL_WIDTH: f64 = 140.0;
/// The frame well's height — 16:9.
const WELL_HEIGHT: f64 = WELL_WIDTH * 9.0 / 16.0;
/// The left edge of the text column beside the frame well.
const COLUMN_X: f64 = CARD_PAD + WELL_WIDTH + 8.0;
/// The first body-text baseline, below the frame well.
const TEXT_TOP: f64 = CARD_PAD + WELL_HEIGHT + 10.0;
/// Body text size.
const BODY_FONT: f64 = 7.5;
/// Body line height.
const LINE_HEIGHT: f64 = 8.3;
/// Roughly what one body line holds at `BODY_FONT` across the card's text width,
/// counted in characters — the layout never measures the face.
const BODY_CHARS_PER_LINE: usize = 76;
/// A rule between the body text and the card footer.
const DIVIDER_Y: f64 = CARD_HEIGHT - 12.0;
/// The card footer baseline.
const FOOTER_BASELINE: f64 = CARD_HEIGHT - 4.5;

/// Render the whole board as one PDF, one SVG page per twelve panels.
///
/// `lines` is already ordered by the caller. An empty board still renders one page, carrying the
/// legacy "no panels yet" line, so the action always answers with a document.
pub(crate) fn render(
    title: &str,
    lines: &[super::storyboard_export::PanelLine],
) -> Result<Vec<u8>, String> {
    let pages = pages(title, lines);
    let refs: Vec<&[u8]> = pages.iter().map(|page| page.as_bytes()).collect();
    pdf_from_svgs(&refs).map_err(|error| error.to_string())
}

/// The board's SVG pages — the layer the PDF is converted from.
///
/// Exposed to the crate's tests: a PDF carries its text as glyph outlines, so "every panel
/// appears once" cannot be asserted from the PDF bytes; it is asserted here on the page layer
/// that the one conversion consumes (conveyor#2188).
#[doc(hidden)]
pub fn pages(title: &str, lines: &[super::storyboard_export::PanelLine]) -> Vec<String> {
    if lines.is_empty() {
        let body = format!(
            r##"<text x="{:.2}" y="{:.2}" font-family="DejaVu Sans" font-size="14" fill="#555555" text-anchor="middle">This storyboard has no panels yet.</text>"##,
            PAGE_WIDTH / 2.0,
            PAGE_HEIGHT / 2.0
        );
        return vec![page_svg(title, 1, &body)];
    }

    let total_pages = lines.len().div_ceil(CARDS_PER_PAGE);
    let mut pages: Vec<String> = Vec::with_capacity(total_pages);
    for (page_index, chunk) in lines.chunks(CARDS_PER_PAGE).enumerate() {
        let mut body = String::new();
        for (cell, line) in chunk.iter().enumerate() {
            let column = cell % COLUMNS;
            let row = cell / COLUMNS;
            let x = MARGIN + column as f64 * (CARD_WIDTH + GUTTER);
            let y = GRID_TOP + row as f64 * (CARD_HEIGHT + GUTTER);
            card_svg(line, x, y, &mut body);
        }
        pages.push(page_svg(title, page_index + 1, &body));
    }
    pages
}

/// One page: the white A4 landscape field, the board title as a small header, the page body and
/// the `page N` footer.
fn page_svg(title: &str, number: usize, body: &str) -> String {
    let title_text = escape(&clip(title, 96));
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="1122.52" height="793.70" viewBox="0 0 1122.52 793.70"><rect width="1122.52" height="793.70" fill="#ffffff"/><text x="{MARGIN}" y="40" font-family="DejaVu Sans" font-size="16" font-weight="bold" fill="#111111">{title_text}</text>{body}<text x="{MARGIN}" y="772" font-family="DejaVu Sans" font-size="9" fill="#555555">page {number}</text></svg>"##
    )
}

/// One panel card at `(x, y)` on the page.
fn card_svg(line: &PanelLine, x: f64, y: f64, out: &mut String) {
    let width = CARD_WIDTH;
    let height = CARD_HEIGHT;
    out.push_str(&format!(
        r##"<rect x="{x:.2}" y="{y:.2}" width="{width:.2}" height="{height:.2}" fill="#fbfbfc" stroke="#c8ccd4"/>"##
    ));

    // The 16:9 frame well. Conveyor stores no frame, so this is always the placeholder branch.
    let well_x = x + CARD_PAD;
    let well_y = y + CARD_PAD;
    let well_text_x = well_x + WELL_WIDTH / 2.0;
    let well_text_y = well_y + WELL_HEIGHT / 2.0 + 2.7;
    out.push_str(&format!(
        r##"<rect x="{well_x:.2}" y="{well_y:.2}" width="{WELL_WIDTH:.2}" height="{WELL_HEIGHT:.2}" fill="#eef0f4" stroke="#b8bec8"/><text x="{well_text_x:.2}" y="{well_text_y:.2}" font-family="DejaVu Sans" font-size="7.5" fill="#8a8f99" text-anchor="middle">no frame stored</text>"##
    ));

    // Headline and camera line, beside the well.
    let headline = format!(
        "{} · {}",
        clip(&line.shot, 20),
        duration_label(line.duration_seconds)
    );
    let headline_y = y + CARD_PAD + 12.0;
    out.push_str(&format!(
        r##"<text x="{:.2}" y="{headline_y:.2}" font-family="DejaVu Sans" font-size="10" font-weight="bold" fill="#111111">{}</text>"##,
        x + COLUMN_X,
        escape(&headline)
    ));
    let camera = clip(
        &format!(
            "{} · {} · {}",
            clip(&line.shot_size, 12),
            clip(&line.angle, 12),
            clip(&line.movement, 12)
        ),
        38,
    );
    let camera_y = y + CARD_PAD + 28.0;
    out.push_str(&format!(
        r##"<text x="{:.2}" y="{camera_y:.2}" font-family="DejaVu Sans" font-size="7.5" fill="#4b5563">{}</text>"##,
        x + COLUMN_X,
        escape(&camera)
    ));

    // Body text: action, then dialogue and voice-over only when they carry something.
    let action = wrap(&clip(&line.action, 160), BODY_CHARS_PER_LINE, 3);
    let dialogue = if line.dialogue.trim().is_empty() {
        Vec::new()
    } else {
        wrap(
            &format!("Dialogue: {}", clip(&line.dialogue, 120)),
            BODY_CHARS_PER_LINE,
            2,
        )
    };
    let voice_over = if line.vo_text.trim().is_empty() {
        Vec::new()
    } else {
        wrap(
            &format!("VO: {}", clip(&line.vo_text, 120)),
            BODY_CHARS_PER_LINE,
            2,
        )
    };
    let mut cursor = y + TEXT_TOP;
    for chunk in action
        .iter()
        .chain(dialogue.iter())
        .chain(voice_over.iter())
    {
        out.push_str(&format!(
            r##"<text x="{:.2}" y="{cursor:.2}" font-family="DejaVu Sans" font-size="{BODY_FONT}" fill="#222222">{}</text>"##,
            x + CARD_PAD,
            escape(chunk)
        ));
        cursor += LINE_HEIGHT;
    }

    // Footer: the panel's own identity.
    let divider_x2 = x + CARD_WIDTH - CARD_PAD;
    let divider_y = y + DIVIDER_Y;
    out.push_str(&format!(
        r##"<line x1="{:.2}" y1="{divider_y:.2}" x2="{divider_x2:.2}" y2="{divider_y:.2}" stroke="#e2e5ea"/>"##,
        x + CARD_PAD
    ));
    let footer = format!(
        "{} · #{} · {}",
        clip(&line.scene_label, 20),
        line.position.saturating_add(1),
        clip(&line.status, 20)
    );
    let footer_y = y + FOOTER_BASELINE;
    out.push_str(&format!(
        r##"<text x="{:.2}" y="{footer_y:.2}" font-family="DejaVu Sans" font-size="6.5" fill="#6b7280">{}</text>"##,
        x + CARD_PAD,
        escape(&footer)
    ));
}

/// A duration as the legacy card showed it: `2.5s`, or `4s` when the value is whole.
fn duration_label(seconds: f64) -> String {
    if !seconds.is_finite() {
        return "0s".to_string();
    }
    let rounded = (seconds.max(0.0) * 10.0).round() / 10.0;
    if (rounded - rounded.trunc()).abs() < f64::EPSILON {
        format!("{}s", rounded as i64)
    } else {
        format!("{rounded:.1}s")
    }
}

/// Character-count wrapping, no font measuring: normalise the whitespace, then take fixed
/// chunks. If the text does not fit in `max_lines`, the last line ends in an ellipsis.
fn wrap(text: &str, per_line: usize, max_lines: usize) -> Vec<String> {
    let normalized = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let chars: Vec<char> = normalized.chars().collect();
    let mut lines: Vec<String> = Vec::new();
    let mut start = 0;
    while start < chars.len() && lines.len() < max_lines {
        let end = (start + per_line).min(chars.len());
        lines.push(chars[start..end].iter().collect());
        start = end;
    }
    if start < chars.len()
        && let Some(last) = lines.last_mut()
    {
        let keep: String = last.chars().take(per_line.saturating_sub(3)).collect();
        *last = format!("{keep}...");
    }
    lines
}

/// Sanitise and clip one dynamic string to `max_chars` characters, ending in an ellipsis when it
/// was cut. Control characters become spaces so the embedded face never meets one it cannot
/// draw; counting is by `char`, so a multi-byte character is never split.
fn clip(text: &str, max_chars: usize) -> String {
    let cleaned: String = text
        .chars()
        .map(|character| match character {
            '\n' | '\r' | '\t' => ' ',
            character if (character as u32) < 0x20 || character == '\u{7f}' => ' ',
            character => character,
        })
        .collect();
    if cleaned.chars().count() <= max_chars {
        cleaned
    } else {
        let mut out: String = cleaned.chars().take(max_chars.saturating_sub(3)).collect();
        out.push_str("...");
        out
    }
}

/// XML text escaping — the five characters that would otherwise change the document.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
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

    fn panel(index: i32) -> PanelLine {
        PanelLine {
            scene_label: "Sc 1".to_string(),
            scene_title: "Opening".to_string(),
            scene_synopsis: "A quiet street.".to_string(),
            shot: format!("S{index}"),
            shot_size: "WS".to_string(),
            angle: "High".to_string(),
            movement: "Pan left".to_string(),
            action: "The courier crosses the street & checks the door.".to_string(),
            dialogue: "Anybody home?".to_string(),
            vo_text: "Three days earlier.".to_string(),
            characters: "Courier".to_string(),
            props: "Parcel".to_string(),
            transition_out: "Cut".to_string(),
            status: "approved".to_string(),
            scene_position: Some(0),
            position: index,
            duration_seconds: 2.5,
        }
    }

    #[test]
    fn a_three_line_board_renders_a_pdf() {
        let lines = vec![panel(0), panel(1), panel(2)];
        let bytes = render("Boarding house", &lines).expect("a board renders");
        assert!(bytes.starts_with(b"%PDF-"), "not a PDF: {:?}", &bytes[..4]);
        assert!(!bytes.is_empty());
    }

    #[test]
    fn an_empty_board_still_renders_a_pdf() {
        let bytes = render("Boarding house", &[]).expect("an empty board renders");
        assert!(bytes.starts_with(b"%PDF-"), "not a PDF: {:?}", &bytes[..4]);
    }

    // Every panel appears exactly once in the document and each frame well carries the named
    // placeholder — asserted on the SVG page layer the PDF is converted from, because a PDF's
    // text is glyph outlines. The tag lives on the integration test (`tests/storyboard_export.rs`),
    // the only place the delivery contract accepts a binding.
    #[test]
    fn every_panel_has_a_card_and_the_named_placeholder() {
        let lines = vec![panel(0), panel(1), panel(2)];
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

    #[test]
    fn twelve_panels_fill_one_page_and_thirteen_start_a_second() {
        let twelve: Vec<_> = (0..12).map(panel).collect();
        assert_eq!(pages("Boarding house", &twelve).len(), 1);
        let thirteen: Vec<_> = (0..13).map(panel).collect();
        let two = pages("Boarding house", &thirteen);
        assert_eq!(two.len(), 2);
        assert_eq!(two[1].matches("no frame stored").count(), 1);
    }
}
