//! The deck model as one SVG document per slide.
//!
//! This is the layout pass the PDF and the PNGs share (ADR 0007 §7: one deck model, and the
//! rendered formats must not disagree about where a box sits). It replaces nothing: the `.pptx`
//! writer lays the same model out in OOXML for PowerPoint, and this module lays it out in SVG for
//! `crates/render`. The two are allowed to differ in *fidelity* (a theme font is not reproduced),
//! never in *content*: the same text appears in both.
//!
//! Every bullet, note and caption is rendered: text is wrapped with the embedded face's real
//! advances and the type scale shrinks until the content fits the 960×540 canvas. A slide whose
//! content cannot fit even at the minimum type size is refused by [`check_layout`] during
//! validation, before either writer runs — nothing is silently dropped or run off-canvas.
//!
//! The canvas is 960×540 — 16:9, and exactly 10 × 5.625 inch at 96 dpi, which is what a slide is.

use crate::{Deck, DeckError, Slide};
use conveyor_render::text_char_advance;

/// The slide canvas width in SVG units (px at 96 dpi).
pub const WIDTH: u32 = 960;
/// The slide canvas height in SVG units.
pub const HEIGHT: u32 = 540;

/// Top and bottom margins of the text area.
const TOP: f64 = 40.0;
const BOTTOM: f64 = 504.0;
/// The vertical space every text layout must stay inside.
const AVAILABLE_HEIGHT: f64 = BOTTOM - TOP;
/// Horizontal text margins for a full-width block.
const MARGIN_X: f64 = 70.0;
const CONTENT_WIDTH: f64 = WIDTH as f64 - 2.0 * MARGIN_X;
/// A bullet's text column sits right of its dot.
const BULLET_X: f64 = 104.0;
const BULLET_DOT_X: f64 = 84.0;
const BULLET_WIDTH: f64 = WIDTH as f64 - BULLET_X - 40.0;
/// The image box (the image fits inside it preserving aspect ratio).
const IMAGE_X: f64 = 240.0;
const IMAGE_Y: f64 = 130.0;
const IMAGE_WIDTH: f64 = 480.0;
const IMAGE_HEIGHT: f64 = 300.0;
/// The image slide's title band sits above the picture; the caption band below it.
const IMAGE_TITLE_TOP: f64 = 34.0;
const IMAGE_TITLE_MAX: f64 = 78.0;
const CAPTION_TOP: f64 = 446.0;
const CAPTION_MAX: f64 = 60.0;

/// Base type sizes, in SVG units (which equal points on the 13.333 in PowerPoint slide).
const TITLE_BASE: f64 = 38.0;
const BULLET_BASE: f64 = 26.0;
const NOTES_BASE: f64 = 22.0;
const TITLE_SLIDE_TITLE_BASE: f64 = 52.0;
const TITLE_SLIDE_SUBTITLE_BASE: f64 = 26.0;
const IMAGE_TITLE_BASE: f64 = 34.0;
const CAPTION_BASE: f64 = 20.0;
/// Baseline-to-baseline leading as a multiple of the font size.
const LINE_HEIGHT: f64 = 1.2;
/// The smallest scale tried before a slide is refused as overflowing.
const MIN_SCALE_PERMILLE: i32 = 100;
const SCALE_STEP_PERMILLE: i32 = 50;

/// One SVG document per slide, in presentation order.
pub fn slides(deck: &Deck, images: &[Option<(String, Vec<u8>)>]) -> Vec<String> {
    let style = Style::for_deck(deck);
    deck.slides
        .iter()
        .enumerate()
        .map(|(index, slide)| {
            let image = images.get(index).and_then(|entry| entry.as_ref());
            match slide {
                Slide::Title { title, subtitle } => title_svg(&style, title, subtitle.as_deref()),
                Slide::Bullets { title, bullets } => bullets_svg(&style, title.as_deref(), bullets),
                Slide::Image { title, caption, .. } => {
                    image_svg(&style, title.as_deref(), caption.as_deref(), image)
                }
                Slide::Notes { title, notes } => notes_svg(&style, title, notes),
            }
        })
        .collect()
}

/// Refuse a deck whose text cannot fit the canvas even at the minimum type size.
///
/// [`crate::prepare`] calls this, so `validate`, `to_pptx*`, `to_pdf*` and `to_pngs` all refuse
/// the same unseen slide rather than letting a format drop content or run off-canvas.
pub(crate) fn check_layout(deck: &Deck) -> Result<(), DeckError> {
    for (index, slide) in deck.slides.iter().enumerate() {
        let number = index + 1;
        match slide {
            Slide::Title { title, subtitle } => {
                if !fit_title_slide(title, subtitle.as_deref()).fits {
                    return Err(DeckError::LayoutOverflow {
                        slide: number,
                        field: "title".to_owned(),
                    });
                }
            }
            Slide::Bullets { title, bullets } => {
                if !fit_list(
                    title.as_deref(),
                    bullets,
                    TITLE_BASE,
                    BULLET_BASE,
                    CONTENT_WIDTH,
                    BULLET_WIDTH,
                )
                .fits
                {
                    return Err(DeckError::LayoutOverflow {
                        slide: number,
                        field: "bullets".to_owned(),
                    });
                }
            }
            Slide::Notes { title, notes } => {
                if !fit_list(
                    Some(title.as_str()),
                    notes,
                    TITLE_BASE,
                    NOTES_BASE,
                    CONTENT_WIDTH,
                    CONTENT_WIDTH,
                )
                .fits
                {
                    return Err(DeckError::LayoutOverflow {
                        slide: number,
                        field: "notes".to_owned(),
                    });
                }
            }
            Slide::Image { title, caption, .. } => {
                if let Some(title) = title
                    && !fit_band(title, IMAGE_TITLE_BASE, CONTENT_WIDTH, IMAGE_TITLE_MAX).fits
                {
                    return Err(DeckError::LayoutOverflow {
                        slide: number,
                        field: "title".to_owned(),
                    });
                }
                if let Some(caption) = caption
                    && !fit_band(caption, CAPTION_BASE, IMAGE_WIDTH, CAPTION_MAX).fits
                {
                    return Err(DeckError::LayoutOverflow {
                        slide: number,
                        field: "caption".to_owned(),
                    });
                }
            }
        }
    }
    Ok(())
}

/// The layout tokens for one deck: the theme's roles when it carries one, else the v1 defaults.
struct Style {
    background: String,
    font: String,
    title: String,
    subtitle: String,
    body: String,
    bullet_dot: String,
    caption: String,
    notes: String,
}

impl Style {
    fn for_deck(deck: &Deck) -> Self {
        match deck.theme().and_then(|theme| theme.resolved().ok()) {
            Some(theme) => Self {
                background: format!("#{}", theme.background),
                font: theme.font_family,
                title: format!("#{}", theme.text),
                subtitle: format!("#{}", theme.muted),
                body: format!("#{}", theme.text),
                bullet_dot: format!("#{}", theme.accent),
                caption: format!("#{}", theme.muted),
                notes: format!("#{}", theme.muted),
            },
            None => Self {
                background: "#ffffff".to_owned(),
                font: "DejaVu Sans".to_owned(),
                title: "#111111".to_owned(),
                subtitle: "#444444".to_owned(),
                body: "#222222".to_owned(),
                bullet_dot: "#335577".to_owned(),
                caption: "#555555".to_owned(),
                notes: "#333333".to_owned(),
            },
        }
    }
}

// ── text measurement and fitting ──────────────────────────────────────────────────────────

/// Choose the largest scale (`1.0` down to `0.1`, in 0.05 steps) at which `height_at` fits
/// `available`. Height falls monotonically as the scale shrinks, so a binary search finds the
/// same largest fitting scale in a handful of measurements.
fn choose_scale(mut height_at: impl FnMut(f64) -> f64, available: f64, fits: &mut bool) -> f64 {
    const STEPS: i32 = (1000 - MIN_SCALE_PERMILLE) / SCALE_STEP_PERMILLE + 1;
    let scale_at = |index: i32| f64::from(1000 - index * SCALE_STEP_PERMILLE) / 1000.0;
    let last = STEPS - 1;
    if height_at(scale_at(0)) <= available + 1e-6 {
        *fits = true;
        return scale_at(0);
    }
    if height_at(scale_at(last)) > available + 1e-6 {
        *fits = false;
        return scale_at(last);
    }
    // `low - 1` does not fit; `high` fits.
    let mut low = 1;
    let mut high = last;
    while low < high {
        let mid = (low + high) / 2;
        if height_at(scale_at(mid)) <= available + 1e-6 {
            high = mid;
        } else {
            low = mid + 1;
        }
    }
    *fits = true;
    scale_at(low)
}

/// Wrap `text` to `width`, summing the embedded face's per-character advances.
///
/// Explicit newlines start a new line; a single word wider than the column is hard-broken. No
/// input is truncated.
fn wrap_text(text: &str, width: f64, size: f64) -> Vec<String> {
    let space_width = text_char_advance(' ', size);
    let mut lines = Vec::new();
    for raw in text.split('\n') {
        let raw = raw.strip_suffix('\r').unwrap_or(raw);
        if raw.trim().is_empty() {
            lines.push(String::new());
            continue;
        }
        let mut current = String::new();
        let mut current_width = 0.0;
        for word in raw.split_whitespace() {
            let word_width: f64 = word.chars().map(|c| text_char_advance(c, size)).sum();
            let extra = if current.is_empty() {
                word_width
            } else {
                space_width + word_width
            };
            if current_width + extra <= width {
                if !current.is_empty() {
                    current.push(' ');
                    current_width += space_width;
                }
                current.push_str(word);
                current_width += word_width;
                continue;
            }
            if !current.is_empty() {
                lines.push(std::mem::take(&mut current));
                current_width = 0.0;
            }
            if word_width <= width {
                current = word.to_owned();
                current_width = word_width;
                continue;
            }
            let mut chunk = String::new();
            let mut chunk_width = 0.0;
            for character in word.chars() {
                let advance = text_char_advance(character, size);
                if !chunk.is_empty() && chunk_width + advance > width {
                    lines.push(std::mem::take(&mut chunk));
                    chunk_width = 0.0;
                }
                chunk.push(character);
                chunk_width += advance;
            }
            current = chunk;
            current_width = chunk_width;
        }
        if !current.is_empty() {
            lines.push(current);
        } else if lines.is_empty() {
            lines.push(String::new());
        }
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

/// A fitted title + list layout, sized for one slide.
struct ListLayout {
    title_size: f64,
    title_lines: Vec<String>,
    item_size: f64,
    items: Vec<Vec<String>>,
    fits: bool,
}

fn list_height(
    title_lines: &[String],
    items: &[Vec<String>],
    title_size: f64,
    item_size: f64,
    title_present: bool,
) -> f64 {
    let mut height = 0.0;
    if title_present {
        height += title_lines.len() as f64 * title_size * LINE_HEIGHT + title_size * 0.35;
    }
    for (index, lines) in items.iter().enumerate() {
        height += lines.len() as f64 * item_size * LINE_HEIGHT;
        if index + 1 < items.len() {
            height += item_size * 0.35;
        }
    }
    height
}

#[allow(clippy::too_many_arguments)]
fn fit_list(
    title: Option<&str>,
    items: &[String],
    title_base: f64,
    item_base: f64,
    title_width: f64,
    item_width: f64,
) -> ListLayout {
    let mut fits = false;
    let scale = choose_scale(
        |scale| {
            let title_size = title_base * scale;
            let item_size = item_base * scale;
            let title_lines = title
                .map(|title| wrap_text(title, title_width, title_size))
                .unwrap_or_default();
            let rows: Vec<Vec<String>> = items
                .iter()
                .map(|item| wrap_text(item, item_width, item_size))
                .collect();
            list_height(&title_lines, &rows, title_size, item_size, title.is_some())
        },
        AVAILABLE_HEIGHT,
        &mut fits,
    );
    let title_size = title_base * scale;
    let item_size = item_base * scale;
    let title_lines = title
        .map(|title| wrap_text(title, title_width, title_size))
        .unwrap_or_default();
    let rows: Vec<Vec<String>> = items
        .iter()
        .map(|item| wrap_text(item, item_width, item_size))
        .collect();
    ListLayout {
        title_size,
        title_lines,
        item_size,
        items: rows,
        fits,
    }
}

/// A fitted title-slide layout.
struct TitleLayout {
    title_size: f64,
    title_lines: Vec<String>,
    subtitle_size: f64,
    subtitle_lines: Vec<String>,
    total_height: f64,
    fits: bool,
}

fn fit_title_slide(title: &str, subtitle: Option<&str>) -> TitleLayout {
    const WIDTH: f64 = 800.0;
    let mut fits = false;
    let scale = choose_scale(
        |scale| {
            let title_size = TITLE_SLIDE_TITLE_BASE * scale;
            let mut height =
                wrap_text(title, WIDTH, title_size).len() as f64 * title_size * LINE_HEIGHT;
            if let Some(subtitle) = subtitle {
                let subtitle_size = TITLE_SLIDE_SUBTITLE_BASE * scale;
                height += title_size * 0.45
                    + wrap_text(subtitle, WIDTH, subtitle_size).len() as f64
                        * subtitle_size
                        * LINE_HEIGHT;
            }
            height
        },
        AVAILABLE_HEIGHT,
        &mut fits,
    );
    let title_size = TITLE_SLIDE_TITLE_BASE * scale;
    let subtitle_size = TITLE_SLIDE_SUBTITLE_BASE * scale;
    let title_lines = wrap_text(title, WIDTH, title_size);
    let subtitle_lines = subtitle
        .map(|subtitle| wrap_text(subtitle, WIDTH, subtitle_size))
        .unwrap_or_default();
    let mut total_height = title_lines.len() as f64 * title_size * LINE_HEIGHT;
    if subtitle.is_some() {
        total_height +=
            title_size * 0.45 + subtitle_lines.len() as f64 * subtitle_size * LINE_HEIGHT;
    }
    TitleLayout {
        title_size,
        title_lines,
        subtitle_size,
        subtitle_lines,
        total_height,
        fits,
    }
}

/// A fitted single text band (image-slide title or caption).
struct BandLayout {
    size: f64,
    lines: Vec<String>,
    fits: bool,
}

fn fit_band(text: &str, base_size: f64, width: f64, max_height: f64) -> BandLayout {
    let mut fits = false;
    let scale = choose_scale(
        |scale| {
            let size = base_size * scale;
            wrap_text(text, width, size).len() as f64 * size * LINE_HEIGHT
        },
        max_height,
        &mut fits,
    );
    let size = base_size * scale;
    BandLayout {
        size,
        lines: wrap_text(text, width, size),
        fits,
    }
}

// ── SVG emission ──────────────────────────────────────────────────────────────────────────

fn page(style: &Style, body: &str) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{WIDTH}" height="{HEIGHT}" viewBox="0 0 {WIDTH} {HEIGHT}"><rect width="{WIDTH}" height="{HEIGHT}" fill="{}"/>{body}</svg>"##,
        escape(&style.background)
    )
}

fn title_svg(style: &Style, title: &str, subtitle: Option<&str>) -> String {
    let layout = fit_title_slide(title, subtitle);
    let mut body = String::new();
    let start_y = TOP + ((AVAILABLE_HEIGHT - layout.total_height) / 2.0).max(0.0);
    let title_baseline = start_y + layout.title_size;
    emit_text_block(
        &mut body,
        &layout.title_lines,
        WIDTH as f64 / 2.0,
        title_baseline,
        layout.title_size * LINE_HEIGHT,
        layout.title_size,
        true,
        true,
        &style.title,
        &style.font,
    );
    if subtitle.is_some() {
        let subtitle_baseline = start_y
            + layout.title_lines.len() as f64 * layout.title_size * LINE_HEIGHT
            + layout.title_size * 0.45
            + layout.subtitle_size;
        emit_text_block(
            &mut body,
            &layout.subtitle_lines,
            WIDTH as f64 / 2.0,
            subtitle_baseline,
            layout.subtitle_size * LINE_HEIGHT,
            layout.subtitle_size,
            true,
            false,
            &style.subtitle,
            &style.font,
        );
    }
    page(style, &body)
}

fn bullets_svg(style: &Style, title: Option<&str>, bullets: &[String]) -> String {
    let layout = fit_list(
        title,
        bullets,
        TITLE_BASE,
        BULLET_BASE,
        CONTENT_WIDTH,
        BULLET_WIDTH,
    );
    let mut body = String::new();
    let mut y = TOP;
    if title.is_some() {
        emit_text_block(
            &mut body,
            &layout.title_lines,
            MARGIN_X,
            y + layout.title_size,
            layout.title_size * LINE_HEIGHT,
            layout.title_size,
            false,
            true,
            &style.title,
            &style.font,
        );
        y += layout.title_lines.len() as f64 * layout.title_size * LINE_HEIGHT
            + layout.title_size * 0.35;
    }
    for (index, lines) in layout.items.iter().enumerate() {
        let baseline = y + layout.item_size;
        let dot_y = baseline - layout.item_size * 0.35;
        let radius = (layout.item_size * 0.19).max(1.5);
        body.push_str(&format!(
            r##"<circle cx="{}" cy="{}" r="{}" fill="{}"/>"##,
            num(BULLET_DOT_X),
            num(dot_y),
            num(radius),
            escape(&style.bullet_dot)
        ));
        emit_text_block(
            &mut body,
            lines,
            BULLET_X,
            baseline,
            layout.item_size * LINE_HEIGHT,
            layout.item_size,
            false,
            false,
            &style.body,
            &style.font,
        );
        y += lines.len() as f64 * layout.item_size * LINE_HEIGHT;
        if index + 1 < layout.items.len() {
            y += layout.item_size * 0.35;
        }
    }
    page(style, &body)
}

fn image_svg(
    style: &Style,
    title: Option<&str>,
    caption: Option<&str>,
    image: Option<&(String, Vec<u8>)>,
) -> String {
    let mut body = String::new();
    if let Some(title) = title {
        let band = fit_band(title, IMAGE_TITLE_BASE, CONTENT_WIDTH, IMAGE_TITLE_MAX);
        emit_text_block(
            &mut body,
            &band.lines,
            MARGIN_X,
            IMAGE_TITLE_TOP + band.size,
            band.size * LINE_HEIGHT,
            band.size,
            false,
            true,
            &style.title,
            &style.font,
        );
    }
    if let Some((media_type, bytes)) = image {
        body.push_str(&format!(
            r##"<image x="{}" y="{}" width="{}" height="{}" preserveAspectRatio="xMidYMid meet" xlink:href="data:{media_type};base64,{}"/>"##,
            num(IMAGE_X),
            num(IMAGE_Y),
            num(IMAGE_WIDTH),
            num(IMAGE_HEIGHT),
            base64(bytes)
        ));
    }
    if let Some(caption) = caption {
        let band = fit_band(caption, CAPTION_BASE, IMAGE_WIDTH, CAPTION_MAX);
        emit_text_block(
            &mut body,
            &band.lines,
            IMAGE_X + IMAGE_WIDTH / 2.0,
            CAPTION_TOP + band.size,
            band.size * LINE_HEIGHT,
            band.size,
            true,
            false,
            &style.caption,
            &style.font,
        );
    }
    page(style, &body)
}

fn notes_svg(style: &Style, title: &str, notes: &[String]) -> String {
    let layout = fit_list(
        Some(title),
        notes,
        TITLE_BASE,
        NOTES_BASE,
        CONTENT_WIDTH,
        CONTENT_WIDTH,
    );
    let mut body = String::new();
    let mut y = TOP;
    emit_text_block(
        &mut body,
        &layout.title_lines,
        MARGIN_X,
        y + layout.title_size,
        layout.title_size * LINE_HEIGHT,
        layout.title_size,
        false,
        true,
        &style.title,
        &style.font,
    );
    y += layout.title_lines.len() as f64 * layout.title_size * LINE_HEIGHT
        + layout.title_size * 0.35;
    for (index, lines) in layout.items.iter().enumerate() {
        emit_text_block(
            &mut body,
            lines,
            MARGIN_X,
            y + layout.item_size,
            layout.item_size * LINE_HEIGHT,
            layout.item_size,
            false,
            false,
            &style.notes,
            &style.font,
        );
        y += lines.len() as f64 * layout.item_size * LINE_HEIGHT;
        if index + 1 < layout.items.len() {
            y += layout.item_size * 0.35;
        }
    }
    page(style, &body)
}

#[allow(clippy::too_many_arguments)]
fn emit_text_block(
    body: &mut String,
    lines: &[String],
    x: f64,
    first_baseline: f64,
    line_height: f64,
    size: f64,
    centered: bool,
    bold: bool,
    fill: &str,
    font: &str,
) {
    let anchor = if centered {
        r#" text-anchor="middle""#
    } else {
        ""
    };
    let weight = if bold { r#" font-weight="bold""# } else { "" };
    for (index, line) in lines.iter().enumerate() {
        let y = first_baseline + index as f64 * line_height;
        body.push_str(&format!(
            r##"<text x="{}" y="{}"{anchor} font-family="{}" font-size="{}"{weight} fill="{}">{}</text>"##,
            num(x),
            num(y),
            escape(font),
            num(size),
            escape(fill),
            escape(line)
        ));
    }
}

/// Format a layout coordinate deterministically: integers without a decimal point, others with
/// at most two decimals.
fn num(value: f64) -> String {
    let rounded = value.round();
    if (value - rounded).abs() < 1e-6 {
        format!("{}", rounded as i64)
    } else {
        let text = format!("{value:.2}");
        text.trim_end_matches('0').trim_end_matches('.').to_owned()
    }
}

/// XML text escaping. Validation refuses characters XML cannot carry; skipping them here keeps a
/// direct call from producing malformed XML. The five predefined entities are the rest.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            other if crate::is_xml_char(other) => out.push(other),
            _ => {}
        }
    }
    out
}

/// Standard base64 with padding — the data URI form an SVG image reference needs.
fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let a = chunk[0] as u32;
        let b = chunk.get(1).copied().unwrap_or(0) as u32;
        let c = chunk.get(2).copied().unwrap_or(0) as u32;
        let triple = (a << 16) | (b << 8) | c;
        out.push(TABLE[(triple >> 18) as usize & 0x3f] as char);
        out.push(TABLE[(triple >> 12) as usize & 0x3f] as char);
        out.push(if chunk.len() > 1 {
            TABLE[(triple >> 6) as usize & 0x3f] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[triple as usize & 0x3f] as char
        } else {
            '='
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::AnimationMetadata;

    fn deck(slides: Vec<Slide>) -> Deck {
        Deck {
            title: "deck".to_string(),
            slides,
            animation: AnimationMetadata::default(),
        }
    }

    #[test]
    fn a_title_slide_carries_its_text_and_no_unescaped_markup() {
        let deck = deck(vec![Slide::Title {
            title: "A & B <c>".to_string(),
            subtitle: Some("sub".to_string()),
        }]);
        let svg = slides(&deck, &[None]);
        assert!(svg[0].contains("A &amp; B &lt;c&gt;"), "{}", svg[0]);
        assert!(!svg[0].contains("<c>"));
        assert!(svg[0].contains("sub"));
    }

    #[test]
    fn every_bullet_and_note_is_rendered() {
        let bullets: Vec<String> = (0..12).map(|index| format!("bullet-{index:02}")).collect();
        let notes: Vec<String> = (0..12).map(|index| format!("note-{index:02}")).collect();
        let deck = deck(vec![
            Slide::Bullets {
                title: None,
                bullets,
            },
            Slide::Notes {
                title: "Speaker notes".to_string(),
                notes,
            },
        ]);
        let svg = slides(&deck, &[None, None]);
        for index in 0..12 {
            let bullet = format!("bullet-{index:02}");
            assert!(
                svg[0].contains(&bullet),
                "bullet {index} is missing: {}",
                svg[0]
            );
            let note = format!("note-{index:02}");
            assert!(
                svg[1].contains(&note),
                "note {index} is missing: {}",
                svg[1]
            );
        }
    }

    #[test]
    fn long_text_wraps_without_dropping_words() {
        let words: Vec<String> = (0..80).map(|index| format!("word{index:03}")).collect();
        let long = words.join(" ");
        let deck = deck(vec![Slide::Bullets {
            title: None,
            bullets: vec![long],
        }]);
        let svg = slides(&deck, &[None]);
        assert!(
            svg[0].matches("<text ").count() > 1,
            "a long bullet must wrap to several lines: {}",
            svg[0]
        );
        for word in &words {
            assert!(svg[0].contains(word), "{word} was dropped");
        }
        assert!(
            !svg[0].contains("word080"),
            "a word past the end was invented"
        );
    }

    #[test]
    fn an_impossible_slide_is_refused_as_overflow() {
        let bullets: Vec<String> = (0..400).map(|index| format!("bullet {index}")).collect();
        let deck = deck(vec![Slide::Bullets {
            title: None,
            bullets,
        }]);
        let error = check_layout(&deck).expect_err("400 bullets cannot fit the canvas");
        assert_eq!(error.code(), "layout_overflow");
    }

    #[test]
    fn base64_pads_and_encodes_the_known_vectors() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foob"), "Zm9vYg==");
        assert_eq!(base64(b"fooba"), "Zm9vYmE=");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn every_slide_is_a_16_by_9_canvas() {
        let deck = deck(vec![Slide::Notes {
            title: "n".to_string(),
            notes: vec!["one".to_string()],
        }]);
        let svg = slides(&deck, &[None]);
        assert!(svg[0].contains(r##"width="960" height="540""##));
        assert_eq!(WIDTH * 9, HEIGHT * 16);
    }
}
