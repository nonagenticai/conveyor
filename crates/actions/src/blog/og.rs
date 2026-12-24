#![forbid(unsafe_code)]
//! `blog.og_render` — compose the 1200×630 Open Graph card and store it as a PNG document.
//!
//! The card is composed as an SVG document (one canvas, one font family, no clock, no random id)
//! and rasterised through the workspace's one in-tree renderer (`conveyor-render`, `usvg` +
//! `resvg`). The plan's `media.render_html` path enqueues a media job and therefore cannot answer
//! inside a single action; the slice instruction is explicit that an in-tree rendering library is
//! the reuse here, and that no browser dependency is added. The raster is pinned to exactly
//! 1200×630, the dimensions the page declares for `og:image`.
//!
//! The manifest is a *reviewed* one: B09's contract check has already bounded the title. This
//! action still refuses a title over 60 characters, because a publish that silently truncates the
//! title is a lie printed on every share card. The 60-character cap also bounds the wrap: a fourth
//! line needs at least 63 characters (two adjacent line pairs summing to at least 30 characters
//! each, plus the three break spaces), so a capped title can never reach one. The old
//! `title_too_many_lines` refusal was therefore unreachable and is deleted (R04).
//!
//! **Contract correction.** The plan's acceptance `When` originally said "renders it through
//! media.render_html". That is not the delivered design: `media.render_html` enqueues a media job
//! (a browser pod) and cannot return a document id synchronously; the corrected scenario says
//! "rasterises it through the in-tree resvg renderer". The 1200×630 and ≤3-line assertions are
//! unchanged.

use conveyor_render::svg_to_png_sized;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;

use crate::documents::actions::{NewBytesDocument, create_from_bytes};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::{FieldError, HandlerOutput};

/// The card canvas: 1200×630 is the Open Graph / Twitter summary_large_image size.
pub const CARD_WIDTH: u32 = 1200;
/// The card canvas height.
pub const CARD_HEIGHT: u32 = 630;
/// The title cap, in characters (BLOG-SPEC §10 / B09's manifest rule).
pub const TITLE_MAX_CHARS: usize = 60;
/// The title cap, in lines on the card.
pub const TITLE_MAX_LINES: usize = 3;
/// The title's wrap width, in characters. A word longer than this keeps its own line.
const TITLE_LINE_CHARS: usize = 30;
/// The claim's wrap width and line cap.
const CLAIM_LINE_CHARS: usize = 62;
const CLAIM_MAX_LINES: usize = 2;

fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

/// `blog.og_render` input: the reviewed manifest fields the card shows.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OgRenderIn {
    /// The article title, at most 60 characters.
    pub title: String,
    /// The article's claim (one sentence).
    pub claim: String,
    /// The series the article belongs to.
    pub series: String,
    /// The audience the article is written for.
    pub audience: String,
    /// The OG slug (`/assets/og/blog-<slug>.png`).
    pub og_slug: String,
    /// A template reference. Only the built-in card template exists today; a non-empty value
    /// other than `default` is refused rather than ignored.
    #[serde(default)]
    pub template: Option<String>,
}

impl OgRenderIn {
    fn check(&self) -> Result<(), ActionError> {
        if let Some(template) = self.template.as_deref() {
            let template = template.trim();
            if !template.is_empty() && template != "default" {
                return Err(invalid(
                    "template",
                    "unknown_template",
                    format!(
                        "{template:?} is not a card template this build renders (use \"default\")"
                    ),
                ));
            }
        }
        for (field, value) in [
            ("title", &self.title),
            ("claim", &self.claim),
            ("series", &self.series),
            ("audience", &self.audience),
            ("og_slug", &self.og_slug),
        ] {
            if value.trim().is_empty() {
                return Err(invalid(field, "required", "must not be empty"));
            }
        }
        if self.title.chars().count() > TITLE_MAX_CHARS {
            return Err(invalid(
                "title",
                "title_too_long",
                format!(
                    "the card title is {} characters; the cap is {TITLE_MAX_CHARS}",
                    self.title.chars().count()
                ),
            ));
        }
        Ok(())
    }
}

/// The composed card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OgCard {
    /// The SVG document.
    pub svg: String,
    /// The title as it is laid out on the card.
    pub title_lines: Vec<String>,
}

/// Compose the deterministic card SVG.
///
/// Same input ⇒ same bytes: no clock, no generated id, no hash-map iteration. The title is
/// word-wrapped to at most three lines. A fourth line is impossible under the 60-character cap
/// (R04), and `wrap` itself never exceeds `max_lines`; the fallback keeps the title on one line if
/// that invariant were ever broken, rather than dropping it from the card.
pub fn compose_card(input: &OgRenderIn) -> Result<OgCard, ActionError> {
    input.check()?;
    let title_lines = wrap(&input.title, TITLE_LINE_CHARS, TITLE_MAX_LINES)
        .unwrap_or_else(|| vec![input.title.trim().to_owned()]);
    // The claim may be long; it is bounded on the card with an ellipsis, and the ellipsis is the
    // honest signal that the card shows a summary, while the page carries the whole sentence.
    let claim_lines = wrap(&input.claim, CLAIM_LINE_CHARS, CLAIM_MAX_LINES)
        .ok_or_else(|| invalid("claim", "claim_too_long", "the claim does not fit the card"))?;

    let mut svg = String::new();
    svg.push_str(&format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{CARD_WIDTH}" height="{CARD_HEIGHT}" viewBox="0 0 {CARD_WIDTH} {CARD_HEIGHT}">"#
    ));
    svg.push_str(&format!(
        r##"<rect width="{CARD_WIDTH}" height="{CARD_HEIGHT}" fill="#0f172a"/>"##
    ));
    svg.push_str(r##"<rect x="0" y="0" width="18" height="630" fill="#38bdf8"/>"##);
    // The series eyebrow.
    svg.push_str(&format!(
        r##"<text x="72" y="96" font-family="DejaVu Sans" font-size="24" fill="#38bdf8">{}</text>"##,
        escape(&input.series)
    ));
    // The title: bold, one `<text>` per line so the layout is explicit rather than a renderer's
    // own wrap.
    let title_size = if title_lines.len() >= TITLE_MAX_LINES {
        52
    } else {
        64
    };
    for (index, line) in title_lines.iter().enumerate() {
        let y = 210 + index as i64 * (title_size + 16);
        svg.push_str(&format!(
            r##"<text x="72" y="{y}" font-family="DejaVu Sans" font-weight="bold" font-size="{title_size}" fill="#f8fafc">{}</text>"##,
            escape(line)
        ));
    }
    // The claim, under the title.
    for (index, line) in claim_lines.iter().enumerate() {
        let y = 468 + index as i64 * 34;
        svg.push_str(&format!(
            r##"<text x="72" y="{y}" font-family="DejaVu Sans" font-size="28" fill="#cbd5e1">{}</text>"##,
            escape(line)
        ));
    }
    // The audience and the slug footer.
    svg.push_str(&format!(
        r##"<text x="72" y="576" font-family="DejaVu Sans" font-size="20" fill="#94a3b8">{}</text>"##,
        escape(&input.audience)
    ));
    svg.push_str(&format!(
        r##"<text x="1128" y="576" text-anchor="end" font-family="DejaVu Sans" font-size="20" fill="#64748b">{}</text>"##,
        escape(&input.og_slug)
    ));
    svg.push_str("</svg>");
    Ok(OgCard { svg, title_lines })
}

/// `blog.og_render` output.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct OgRenderOut {
    /// The stored PNG document id.
    pub document_id: String,
    /// Always `image/png`.
    pub content_type: String,
    /// The declared card width (1200).
    pub width: u32,
    /// The declared card height (630).
    pub height: u32,
    /// The title as laid out (at most three lines).
    pub title_lines: Vec<String>,
    /// Lowercase hex SHA-256 of the PNG bytes.
    pub sha256: String,
}

/// Compose the card, rasterise it at exactly 1200×630, and store the PNG as a tenant document.
#[crate::action(
    name = "blog.og_render",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 60000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_og_render(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: OgRenderIn,
) -> Result<HandlerOutput<OgRenderOut>, ActionError> {
    let action = "blog.og_render";
    let card = compose_card(&input)?;
    let png = svg_to_png_sized(card.svg.as_bytes(), CARD_WIDTH, CARD_HEIGHT).map_err(|error| {
        tracing::error!(%error, "blog.og_render: rasterise the card");
        ActionError::new(500, "render_failed", "the card could not be rasterised")
    })?;
    let sha256 = crate::spec::sha256_hex(&png);
    let title = format!("OG card: {}", input.title);
    let (created, _version) = create_from_bytes(
        &mut *tx,
        &ctx.call(),
        NewBytesDocument {
            action,
            title: &title,
            content_type: "image/png",
            kind: "document",
            project_id: None,
            card_id: None,
            parent_document_id: None,
            category: None,
            unit: None,
            meta: Some(serde_json::json!({
                "og_slug": input.og_slug,
                "width": CARD_WIDTH,
                "height": CARD_HEIGHT,
                "title_lines": card.title_lines,
            })),
        },
        png,
    )
    .await?;
    Ok(HandlerOutput::created(OgRenderOut {
        document_id: created.id,
        content_type: "image/png".to_owned(),
        width: CARD_WIDTH,
        height: CARD_HEIGHT,
        title_lines: card.title_lines,
        sha256,
    }))
}

/// Word-wrap `text` to at most `max_lines` lines of at most `width` characters.
///
/// A single word longer than `width` keeps its own line (never broken mid-word). Returns `None`
/// when the text needs more than `max_lines` lines; the last line gets an ellipsis when the text
/// was cut, so a truncated card says so.
fn wrap(text: &str, width: usize, max_lines: usize) -> Option<Vec<String>> {
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let next_len = if current.is_empty() {
            word.chars().count()
        } else {
            current.chars().count() + 1 + word.chars().count()
        };
        if next_len > width && !current.is_empty() {
            lines.push(std::mem::take(&mut current));
            if lines.len() == max_lines {
                break;
            }
            current.push_str(word);
        } else if current.is_empty() {
            current.push_str(word);
        } else {
            current.push(' ');
            current.push_str(word);
        }
    }
    if lines.len() < max_lines && !current.is_empty() {
        lines.push(current);
    }
    if lines.len() > max_lines {
        return None;
    }
    // If words remain (the loop broke early), mark the last line as truncated.
    let consumed: usize = lines
        .iter()
        .map(|line| line.split_whitespace().count())
        .sum();
    if consumed < text.split_whitespace().count()
        && let Some(last) = lines.last_mut()
    {
        last.push('…');
    }
    Some(lines)
}

/// Minimal XML text escaping for the five predefined entities.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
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

    fn manifest(title: &str) -> OgRenderIn {
        OgRenderIn {
            title: title.to_owned(),
            claim: "A reviewed article about a real, measured thing.".to_owned(),
            series: "Lineage".to_owned(),
            audience: "engineers".to_owned(),
            og_slug: "lineage-article".to_owned(),
            template: None,
        }
    }

    #[test]
    fn the_title_is_at_most_sixty_characters_and_three_lines() {
        let title = "One branch, one commit, one pull request, no merge";
        assert!(title.chars().count() <= TITLE_MAX_CHARS);
        let card = compose_card(&manifest(title)).expect("a reviewed title");
        assert!(
            card.title_lines.len() <= TITLE_MAX_LINES,
            "{:?}",
            card.title_lines
        );
    }

    #[test]
    fn the_card_is_deterministic() {
        let input = manifest("The same manifest renders the same bytes");
        let first = compose_card(&input).expect("first");
        let second = compose_card(&input).expect("second");
        assert_eq!(first.svg, second.svg);
    }

    #[test]
    fn a_title_over_sixty_characters_is_refused() {
        let error = compose_card(&manifest(&"a".repeat(61))).expect_err("too long");
        assert_eq!(error.status, 422);
        assert_eq!(error.errors[0].code, "title_too_long");
    }

    #[test]
    fn the_canvas_is_declared_at_the_og_size() {
        let card = compose_card(&manifest("A measured claim")).expect("card");
        assert!(
            card.svg.contains(r#"width="1200" height="630""#),
            "{}",
            card.svg
        );
    }
}
