//! One slide as one self-contained HTML document.
//!
//! [`slide_page`] writes an animated page: absolutely positioned percentage layers plus a
//! frozen `window.MOTION` config and a pure `window.render(t_ms)` that writes only styles
//! from `t_ms` and the layers' data attributes. [`still_page`] writes the same composition
//! settled at its held state, with no script, for a still capture or a PNG fallback.
//!
//! The page renders with a [`PageTheme`]: the deck's full resolved theme profile
//! ([`conveyor_deck::Theme`]) when it carries one, overridden by any caller-supplied
//! [`PageOptions::theme`]. Every palette role, surface, border, font family and corner radius is
//! emitted; the font family is applied through the CSS font stack (no font bytes are embedded,
//! because the page remains self-contained and network-free). Per-shape entrance animations and
//! slide transitions from the deck's animation metadata drive the layers' data attributes and
//! the page's transition config rather than being ignored.
//!
//! Neither page carries a network URL, an external font, an external image, a clock read,
//! randomness, a timer or a CSS animation. Images travel inline as data URIs.

use std::fmt::Write as _;

use base64::Engine as _;
use conveyor_deck::{Deck, Slide, Theme};

use crate::MotionError;
use crate::plan::{DeckPlan, MotionSignature, SlideAnimation, SlidePlan, plan_hash};

/// The default font stack when neither the theme nor a brand names a family.
const DEFAULT_FONT_STACK: &str = "system-ui,-apple-system,\"Segoe UI\",sans-serif";

/// The hard page-size limit, in characters.
///
/// A page is refused rather than truncated. The limit covers a base64 image plus the
/// document with room to spare; it is a guard against an unbounded image becoming an
/// unbounded HTML string.
pub const MAX_PAGE_CHARS: usize = 4_800_000;

/// The canvas width a page uses unless the caller asks for another.
pub const DEFAULT_WIDTH: u32 = 1920;

/// The canvas height a page uses unless the caller asks for another.
pub const DEFAULT_HEIGHT: u32 = 1080;

/// An image supplied by the caller, already read from the deck's relative path.
///
/// The deck model carries a path; the page cannot read it (this crate does no IO), so the
/// caller resolves the bytes and their media type and passes them here.
#[derive(Debug, Clone, Copy)]
pub struct PageImage<'a> {
    /// `image/png` or `image/jpeg`.
    pub media_type: &'a str,
    /// The image bytes, encoded into a data URI by the page writer.
    pub bytes: &'a [u8],
}

/// The resolved visual theme one motion page renders with: the full DS3 palette set, the
/// theme's font family and its corner radius.
///
/// The default is the dark DS3 motion template; [`PageTheme::from_theme`] resolves a
/// [`conveyor_deck::Theme`] profile into the same shape (required roles, optional-role
/// fallbacks and uppercase `#RRGGBB` normalisation matching the standalone deck writer).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageTheme {
    /// The slide and page background.
    pub background: String,
    /// The card/picture surface.
    pub surface: String,
    /// The outline/border colour.
    pub border: String,
    /// Primary text.
    pub text: String,
    /// Secondary text (subtitles, captions, notes).
    pub muted: String,
    /// The primary accent (bullet markers, the accent disc glow).
    pub accent: String,
    /// The stronger accent.
    pub accent_strong: String,
    /// The soft accent wash.
    pub accent_soft: String,
    /// The brand colour (falls back to `accent` when a theme omits it).
    pub brand: String,
    /// The success colour.
    pub success: String,
    /// The danger colour.
    pub danger: String,
    /// The warning colour.
    pub warning: String,
    /// The theme font family, or `None` for the default system stack.
    pub font_family: Option<String>,
    /// The corner radius in pixels.
    pub radius: u32,
}

impl Default for PageTheme {
    fn default() -> Self {
        Self {
            background: "#0b0f14".to_owned(),
            surface: "#131a22".to_owned(),
            border: "#243040".to_owned(),
            text: "#f2f6fb".to_owned(),
            muted: "#a9b8c8".to_owned(),
            accent: "#59c2ff".to_owned(),
            accent_strong: "#3aa0d8".to_owned(),
            accent_soft: "#8fd3ff".to_owned(),
            brand: "#59c2ff".to_owned(),
            success: "#188038".to_owned(),
            danger: "#d93025".to_owned(),
            warning: "#f9ab00".to_owned(),
            font_family: None,
            radius: 0,
        }
    }
}

impl PageTheme {
    /// Resolve a validated deck theme profile into the motion page's complete theme.
    ///
    /// The optional palette roles follow the deck model's deterministic fallbacks (`brand` →
    /// `accent`; success/danger/warning → the conveyor defaults), exactly as the standalone
    /// deck writer resolves them.
    pub fn from_theme(theme: &Theme) -> Result<Self, MotionError> {
        let palette = &theme.palette;
        let background = theme_colour("palette.background", &palette.background)?;
        let surface = theme_colour("palette.surface", &palette.surface)?;
        let border = theme_colour("palette.border", &palette.border)?;
        let text = theme_colour("palette.text", &palette.text)?;
        let muted = theme_colour("palette.muted", &palette.muted)?;
        let accent = theme_colour("palette.accent", &palette.accent)?;
        let accent_strong = theme_colour("palette.accent_strong", &palette.accent_strong)?;
        let accent_soft = theme_colour("palette.accent_soft", &palette.accent_soft)?;
        let brand = match palette.brand.as_deref() {
            Some(value) => theme_colour("palette.brand", value)?,
            None => accent.clone(),
        };
        let success = match palette.success.as_deref() {
            Some(value) => theme_colour("palette.success", value)?,
            None => "#188038".to_owned(),
        };
        let danger = match palette.danger.as_deref() {
            Some(value) => theme_colour("palette.danger", value)?,
            None => "#D93025".to_owned(),
        };
        let warning = match palette.warning.as_deref() {
            Some(value) => theme_colour("palette.warning", value)?,
            None => "#F9AB00".to_owned(),
        };
        let font_family = theme.font_family.trim();
        if font_family.is_empty() {
            return Err(MotionError::InvalidTheme {
                field: "font_family".to_owned(),
                reason: "a theme must name a font family".to_owned(),
            });
        }
        Ok(Self {
            background,
            surface,
            border,
            text,
            muted,
            accent,
            accent_strong,
            accent_soft,
            brand,
            success,
            danger,
            warning,
            font_family: Some(font_family.to_owned()),
            radius: theme.radius,
        })
    }

    /// Every colour role is a `#rrggbb` value and a named font is non-empty.
    pub fn validate(&self) -> Result<(), MotionError> {
        for (field, value) in [
            ("background", &self.background),
            ("surface", &self.surface),
            ("border", &self.border),
            ("text", &self.text),
            ("muted", &self.muted),
            ("accent", &self.accent),
            ("accent_strong", &self.accent_strong),
            ("accent_soft", &self.accent_soft),
            ("brand", &self.brand),
            ("success", &self.success),
            ("danger", &self.danger),
            ("warning", &self.warning),
        ] {
            if !is_hex_colour(value) {
                return Err(MotionError::InvalidTheme {
                    field: field.to_owned(),
                    reason: format!("must be a #rrggbb colour, got {value:?}"),
                });
            }
        }
        if let Some(font_family) = &self.font_family
            && font_family.trim().is_empty()
        {
            return Err(MotionError::InvalidTheme {
                field: "font_family".to_owned(),
                reason: "a theme must name a font family".to_owned(),
            });
        }
        Ok(())
    }
}

fn theme_colour(field: &str, value: &str) -> Result<String, MotionError> {
    let trimmed = value.trim();
    if !is_hex_colour(trimmed) {
        return Err(MotionError::InvalidTheme {
            field: field.to_owned(),
            reason: format!("must be a `#RRGGBB` colour, got {trimmed:?}"),
        });
    }
    Ok(format!("#{}", trimmed[1..].to_ascii_uppercase()))
}

fn is_hex_colour(value: &str) -> bool {
    value.len() == 7
        && value.starts_with('#')
        && value[1..]
            .chars()
            .all(|character| character.is_ascii_hexdigit())
}

/// The page canvas and its resolved theme.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageOptions {
    /// The canvas width in pixels.
    pub width: u32,
    /// The canvas height in pixels.
    pub height: u32,
    /// The resolved theme; when absent, the deck's own embedded theme (if any) applies, else
    /// the default dark DS3 template.
    pub theme: Option<PageTheme>,
}

impl Default for PageOptions {
    fn default() -> Self {
        Self {
            width: DEFAULT_WIDTH,
            height: DEFAULT_HEIGHT,
            theme: None,
        }
    }
}

/// Render one slide as an animated, self-contained HTML document.
///
/// `index` is 0-based and must address both `deck.slides` and `plan.slides`. An image
/// layout requires [`PageImage`]; a non-image layout must not receive one.
pub fn slide_page(
    deck: &Deck,
    index: usize,
    image: Option<PageImage<'_>>,
    plan: &DeckPlan,
    opts: &PageOptions,
) -> Result<String, MotionError> {
    build_page(deck, index, image, plan, opts, PageMode::Animated)
}

/// Render one slide as a static, self-contained HTML document settled at its held state.
///
/// The composition, text and image are identical to [`slide_page`]; the document carries no
/// script and every layer is written visible, so a headless capture needs no JavaScript.
pub fn still_page(
    deck: &Deck,
    index: usize,
    image: Option<PageImage<'_>>,
    plan: &DeckPlan,
    opts: &PageOptions,
) -> Result<String, MotionError> {
    build_page(deck, index, image, plan, opts, PageMode::Still)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PageMode {
    Animated,
    Still,
}

impl PageMode {
    fn is_still(self) -> bool {
        matches!(self, Self::Still)
    }
}

/// One absolutely positioned layer and everything the render function reads from it.
struct LayerSpec {
    role: &'static str,
    mark: u32,
    dur: u32,
    effect: String,
    exit: &'static str,
    direction: Option<String>,
    depth: u32,
    style: String,
    body: String,
}

/// The resolved entrance timing and effect for one layer: the slide's declared animation for the
/// layer's shape when it has one, else the seeded signature default.
struct EntranceChoice {
    effect: String,
    dur: u32,
    mark: u32,
    direction: Option<String>,
}

fn entrance_choice(
    animation: &SlideAnimation,
    shape: Option<&'static str>,
    signature: &MotionSignature,
    entrance_ms: u32,
    mark: u32,
) -> EntranceChoice {
    if let Some(shape) = shape
        && let Some(entry) = animation.entrances.get(shape)
    {
        return EntranceChoice {
            effect: entry.effect.clone(),
            dur: entry.duration_ms,
            mark: entry.start_ms.saturating_add(mark),
            direction: entry.direction.clone(),
        };
    }
    EntranceChoice {
        effect: signature.entrance.as_str().to_owned(),
        dur: entrance_ms,
        mark,
        direction: None,
    }
}

fn build_page(
    deck: &Deck,
    index: usize,
    image: Option<PageImage<'_>>,
    plan: &DeckPlan,
    opts: &PageOptions,
    mode: PageMode,
) -> Result<String, MotionError> {
    let slide_count = deck.slides.len();
    if index >= slide_count {
        return Err(MotionError::SlideIndex {
            index,
            slides: slide_count,
        });
    }
    if plan.slides.len() != slide_count {
        return Err(MotionError::PlanLength {
            plans: plan.slides.len(),
            slides: slide_count,
        });
    }
    let slide = &deck.slides[index];
    let slide_plan = &plan.slides[index];
    let is_bullets = matches!(slide, Slide::Bullets { .. });
    if is_bullets != matches!(slide_plan, SlidePlan::AnimatedSlide(_)) {
        return Err(MotionError::PlanMismatch { index });
    }

    let theme = match &opts.theme {
        Some(theme) => theme.clone(),
        None => match deck.theme() {
            Some(theme) => PageTheme::from_theme(theme)?,
            None => PageTheme::default(),
        },
    };
    theme.validate()?;

    let data_uri = if let Slide::Image { .. } = slide {
        let supplied = image.ok_or(MotionError::MissingImage { index })?;
        if !matches!(supplied.media_type, "image/png" | "image/jpeg") {
            return Err(MotionError::UnsupportedImageType {
                media_type: supplied.media_type.to_string(),
            });
        }
        Some(format!(
            "data:{};base64,{}",
            supplied.media_type,
            base64::engine::general_purpose::STANDARD.encode(supplied.bytes)
        ))
    } else if image.is_some() {
        return Err(MotionError::UnexpectedImage { index });
    } else {
        None
    };

    let signature = &plan.signature;
    let slide_animation = slide_plan.animation();
    let timeline = slide_plan.timeline();
    let duration_ms = slide_plan.duration_ms();
    let entrance_ms = timeline.entrance_ms;
    let still = mode.is_still();
    let visible = if still { "opacity:1;" } else { "" };

    let height = opts.height.max(1);
    let title_px = (u64::from(height) * 9 / 100).max(8);
    let subtitle_px = (u64::from(height) * 4 / 100).max(7);
    let bullet_px = (u64::from(height) * 35 / 1000).max(7);
    let caption_px = (u64::from(height) * 3 / 100).max(6);
    let note_px = bullet_px;

    let mut layers = Vec::new();
    layers.push(LayerSpec {
        role: "accent",
        mark: 0,
        dur: entrance_ms,
        effect: signature.entrance.as_str().to_owned(),
        exit: signature.exit.as_str(),
        direction: None,
        depth: signature.parallax_permille,
        style: format!("left:58%;top:-12%;width:72%;height:72%;{visible}"),
        body: String::new(),
    });

    match slide {
        Slide::Title { title, subtitle } => {
            let entrance =
                entrance_choice(slide_animation, Some("title"), signature, entrance_ms, 0);
            layers.push(text_layer(
                "title",
                &entrance,
                signature,
                format!("left:8%;top:28%;width:84%;font-size:{title_px}px;{visible}"),
                title,
            ));
            if let Some(subtitle) = subtitle {
                let entrance =
                    entrance_choice(slide_animation, Some("subtitle"), signature, entrance_ms, 0);
                layers.push(text_layer(
                    "subtitle",
                    &entrance,
                    signature,
                    format!("left:8%;top:48%;width:84%;font-size:{subtitle_px}px;{visible}"),
                    subtitle,
                ));
            }
        }
        Slide::Bullets { title, bullets } => {
            if let Some(title) = title {
                let entrance =
                    entrance_choice(slide_animation, Some("title"), signature, entrance_ms, 0);
                layers.push(text_layer(
                    "title",
                    &entrance,
                    signature,
                    format!("left:8%;top:12%;width:84%;font-size:{title_px}px;{visible}"),
                    title,
                ));
            }
            let count = bullets.len().max(1);
            for (bullet_index, bullet) in bullets.iter().enumerate() {
                let mark = timeline.marks.get(bullet_index).copied().unwrap_or(0);
                let entrance =
                    entrance_choice(slide_animation, Some("body"), signature, entrance_ms, mark);
                let top = 34 + (bullet_index as u64 * 56 / count as u64) as u32;
                layers.push(text_layer(
                    "bullet",
                    &entrance,
                    signature,
                    format!("left:10%;top:{top}%;width:80%;font-size:{bullet_px}px;{visible}"),
                    bullet,
                ));
            }
        }
        Slide::Image { title, caption, .. } => {
            if let Some(title) = title {
                let entrance =
                    entrance_choice(slide_animation, Some("title"), signature, entrance_ms, 0);
                layers.push(text_layer(
                    "title",
                    &entrance,
                    signature,
                    format!("left:8%;top:8%;width:84%;font-size:{title_px}px;{visible}"),
                    title,
                ));
            }
            let uri = data_uri.expect("an image layout supplied its data URI above");
            let entrance =
                entrance_choice(slide_animation, Some("picture"), signature, entrance_ms, 0);
            layers.push(LayerSpec {
                role: "picture",
                mark: entrance.mark,
                dur: entrance.dur,
                effect: entrance.effect,
                exit: signature.exit.as_str(),
                direction: entrance.direction,
                depth: 0,
                style: format!("left:18%;top:18%;width:64%;height:58%;{visible}"),
                body: format!("<img alt=\"\" src=\"{uri}\">"),
            });
            if let Some(caption) = caption {
                let entrance =
                    entrance_choice(slide_animation, Some("caption"), signature, entrance_ms, 0);
                layers.push(text_layer(
                    "caption",
                    &entrance,
                    signature,
                    format!("left:8%;top:80%;width:84%;font-size:{caption_px}px;{visible}"),
                    caption,
                ));
            }
        }
        Slide::Notes { title, notes } => {
            let entrance =
                entrance_choice(slide_animation, Some("title"), signature, entrance_ms, 0);
            layers.push(text_layer(
                "title",
                &entrance,
                signature,
                format!("left:8%;top:12%;width:84%;font-size:{title_px}px;{visible}"),
                title,
            ));
            let count = notes.len().max(1);
            for (note_index, note) in notes.iter().enumerate() {
                let mark = timeline.marks.get(note_index + 1).copied().unwrap_or(0);
                let entrance = entrance_choice(slide_animation, None, signature, entrance_ms, mark);
                let top = 32 + (note_index as u64 * 54 / count as u64) as u32;
                layers.push(text_layer(
                    "note",
                    &entrance,
                    signature,
                    format!("left:8%;top:{top}%;width:84%;font-size:{note_px}px;{visible}"),
                    note,
                ));
            }
        }
    }

    let mut page = String::with_capacity(16_384);
    page.push_str("<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n");
    writeln!(
        page,
        "<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>{} - slide {}</title>",
        escape(&deck.title),
        index + 1
    )
    .expect("writing to a String cannot fail");
    page.push_str("<style>\n");
    let accent_glow = rgba_of(&theme.accent, "0.32");
    let accent_soft_glow = rgba_of(&theme.accent_soft, "0.18");
    let font_css = theme_font_css(&theme);
    writeln!(
        page,
        concat!(
            "*{{box-sizing:border-box}}\n",
            "html,body{{margin:0;padding:0;background:{background};color:{text};font-family:{font}}}\n",
            "#stage{{position:relative;overflow:hidden;width:{width}px;height:{height}px;",
            "background:{background};color:{text};font-family:{font};",
            "border:1px solid {border};border-radius:{radius}px;",
            "--theme-surface:{surface};--theme-accent-strong:{accent_strong};",
            "--theme-accent-soft:{accent_soft};--theme-brand:{brand};",
            "--theme-success:{success};--theme-danger:{danger};--theme-warning:{warning}}}\n",
            ".layer{{position:absolute;opacity:0;will-change:opacity,transform,clip-path}}\n",
            ".layer[data-role=\"accent\"]{{background:radial-gradient(circle at 50% 40%,",
            "{accent_glow},{accent_soft_glow} 55%,rgba(0,0,0,0) 68%),{surface};",
            "border:1px solid {accent_strong};border-radius:50%}}\n",
            ".layer[data-role=\"title\"]{{font-weight:700;line-height:1.08;color:{text};",
            "letter-spacing:-0.02em;text-shadow:0 0 {glow_px}px rgba(255,255,255,{glow_alpha})}}\n",
            ".layer[data-role=\"subtitle\"]{{font-weight:400;line-height:1.25;color:{muted}}}\n",
            ".layer[data-role=\"bullet\"]{{font-weight:500;line-height:1.25;padding-left:1.4em;",
            "color:{text}}}\n",
            ".layer[data-role=\"bullet\"]::before{{content:\"\";position:absolute;left:0.1em;",
            "top:0.62em;width:0.42em;height:0.42em;border-radius:50%;background:{accent};",
            "border:1px solid {brand}}}\n",
            ".layer[data-role=\"picture\"]{{background:{surface};border:1px solid {border};",
            "border-radius:{radius}px;overflow:hidden}}\n",
            ".layer[data-role=\"picture\"] img{{display:block;width:100%;height:100%;",
            "object-fit:contain}}\n",
            ".layer[data-role=\"caption\"],.layer[data-role=\"note\"]{{font-weight:400;",
            "line-height:1.25;color:{muted}}}"
        ),
        background = theme.background,
        surface = theme.surface,
        border = theme.border,
        text = theme.text,
        muted = theme.muted,
        accent = theme.accent,
        accent_strong = theme.accent_strong,
        accent_soft = theme.accent_soft,
        brand = theme.brand,
        success = theme.success,
        danger = theme.danger,
        warning = theme.warning,
        width = opts.width.max(1),
        height = height,
        radius = theme.radius,
        font = font_css,
        accent_glow = accent_glow,
        accent_soft_glow = accent_soft_glow,
        glow_px = 6 + signature.glow_permille / 200,
        glow_alpha = permille_decimal(signature.glow_permille),
    )
    .expect("writing to a String cannot fail");
    page.push_str("</style>\n</head>\n<body>\n<div id=\"stage\">\n");
    for layer in &layers {
        write_layer(&mut page, layer);
    }
    page.push_str("</div>\n");
    if !still {
        write_script(&mut page, plan, slide_plan, duration_ms);
    }
    page.push_str("</body>\n</html>\n");

    let chars = page.chars().count();
    if chars > MAX_PAGE_CHARS {
        return Err(MotionError::PageTooLarge {
            chars,
            max: MAX_PAGE_CHARS,
        });
    }
    Ok(page)
}

fn text_layer(
    role: &'static str,
    entrance: &EntranceChoice,
    signature: &MotionSignature,
    style: String,
    text: &str,
) -> LayerSpec {
    LayerSpec {
        role,
        mark: entrance.mark,
        dur: entrance.dur,
        effect: entrance.effect.clone(),
        exit: signature.exit.as_str(),
        direction: entrance.direction.clone(),
        depth: 0,
        style,
        body: escape(text),
    }
}

fn write_layer(page: &mut String, layer: &LayerSpec) {
    let direction = match &layer.direction {
        Some(direction) => format!(" data-direction=\"{}\"", escape(direction)),
        None => String::new(),
    };
    writeln!(
        page,
        "<div class=\"layer\" data-role=\"{}\" data-mark=\"{}\" data-dur=\"{}\" \
         data-effect=\"{}\" data-exit=\"{}\" data-depth=\"{}\"{} style=\"{}\">{}</div>",
        layer.role,
        layer.mark,
        layer.dur,
        layer.effect,
        layer.exit,
        layer.depth,
        direction,
        layer.style,
        layer.body,
    )
    .expect("writing to a String cannot fail");
}

/// A CSS font-family value for a named theme family: quoted, escaped and falling back to a
/// sans-serif stack (the same stack the standalone deck names in its theme part).
fn css_font_family(font_family: &str) -> String {
    let mut escaped = String::with_capacity(font_family.len() + 2);
    escaped.push('"');
    for character in font_family.trim().chars() {
        match character {
            '\\' | '"' => {
                escaped.push('\\');
                escaped.push(character);
            }
            '<' | '>' | '{' | '}' | ';' | '\n' | '\r' => {
                let _ = write!(escaped, "\\{:x} ", character as u32);
            }
            other => escaped.push(other),
        }
    }
    escaped.push('"');
    escaped
}

fn theme_font_css(theme: &PageTheme) -> String {
    match &theme.font_family {
        Some(family) => format!("{},sans-serif", css_font_family(family)),
        None => DEFAULT_FONT_STACK.to_owned(),
    }
}

/// The three channels of a validated `#rrggbb` colour.
fn rgb(value: &str) -> Option<(u8, u8, u8)> {
    if !is_hex_colour(value) {
        return None;
    }
    let channel = |range: std::ops::Range<usize>| u8::from_str_radix(&value[range], 16).ok();
    Some((channel(1..3)?, channel(3..5)?, channel(5..7)?))
}

fn rgba_of(value: &str, alpha: &str) -> String {
    match rgb(value) {
        Some((red, green, blue)) => format!("rgba({red},{green},{blue},{alpha})"),
        None => format!("rgba(0,0,0,{alpha})"),
    }
}

/// `0.350` for 350 permille; the page's `parallax` and `glow_drift` are JSON numbers.
fn permille_decimal(permille: u32) -> String {
    format!("{}.{:03}", permille / 1000, permille % 1000)
}

fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            _ => escaped.push(character),
        }
    }
    escaped
}

fn write_script(page: &mut String, plan: &DeckPlan, slide_plan: &SlidePlan, duration_ms: u32) {
    let signature = &plan.signature;
    let timeline = slide_plan.timeline();
    page.push_str("<script>\n");
    writeln!(page, "window.RENDER_DURATION_MS = {duration_ms};")
        .expect("writing to a String cannot fail");
    page.push_str("window.MOTION = Object.freeze({\n");
    writeln!(page, "  \"style\": \"{}\",", plan.style.as_str())
        .expect("writing to a String cannot fail");
    writeln!(page, "  \"easing\": \"{}\",", signature.easing.as_str())
        .expect("writing to a String cannot fail");
    writeln!(page, "  \"stagger_ms\": {},", signature.stagger_ms)
        .expect("writing to a String cannot fail");
    writeln!(page, "  \"entrance\": \"{}\",", signature.entrance.as_str())
        .expect("writing to a String cannot fail");
    writeln!(page, "  \"exit\": \"{}\",", signature.exit.as_str())
        .expect("writing to a String cannot fail");
    writeln!(
        page,
        "  \"parallax\": {},",
        permille_decimal(signature.parallax_permille)
    )
    .expect("writing to a String cannot fail");
    writeln!(
        page,
        "  \"glow_drift\": {},",
        permille_decimal(signature.glow_permille)
    )
    .expect("writing to a String cannot fail");
    writeln!(page, "  \"entrance_ms\": {},", timeline.entrance_ms)
        .expect("writing to a String cannot fail");
    writeln!(page, "  \"hold_ms\": {},", timeline.hold_ms)
        .expect("writing to a String cannot fail");
    writeln!(page, "  \"exit_ms\": {},", timeline.exit_ms)
        .expect("writing to a String cannot fail");
    page.push_str("  \"marks\": [");
    for (mark_index, mark) in timeline.marks.iter().enumerate() {
        if mark_index > 0 {
            page.push_str(", ");
        }
        write!(page, "{mark}").expect("writing to a String cannot fail");
    }
    page.push_str("],\n");
    writeln!(page, "  \"template\": \"{}\",", slide_plan.template())
        .expect("writing to a String cannot fail");
    writeln!(page, "  \"duration_ms\": {duration_ms},").expect("writing to a String cannot fail");
    writeln!(page, "  \"plan_hash\": \"{}\",", plan_hash(plan))
        .expect("writing to a String cannot fail");
    let transition_json = match &slide_plan.animation().transition {
        Some(transition) => serde_json::to_string(transition).unwrap_or_else(|_| "null".to_owned()),
        None => "null".to_owned(),
    };
    writeln!(page, "  \"transition\": {},", transition_json)
        .expect("writing to a String cannot fail");
    writeln!(page, "  \"seed\": \"{}\"", plan.seed).expect("writing to a String cannot fail");
    page.push_str("});\n");
    page.push_str(EASING_JS);
    page.push_str(RENDER_JS);
    page.push_str("</script>\n");
}

/// The four easing functions, exactly as the w2v vocabulary defines them.
///
/// The lookup accepts both the vocabulary spelling (`easeOutQuint`, what `MOTION.easing`
/// carries) and the serde snake_case spelling, so a plan serialized through the model and
/// replayed into this script still resolves the same curve.
const EASING_JS: &str = concat!(
    "function easeOutQuint(t) { return 1 - Math.pow(1 - t, 5); }\n",
    "function easeOutCubic(t) { return 1 - Math.pow(1 - t, 3); }\n",
    "function easeOutBack(t) { var c1 = 1.70158; var c3 = c1 + 1; ",
    "return 1 + c3 * Math.pow(t - 1, 3) + c1 * Math.pow(t - 1, 2); }\n",
    "function easeOutExpo(t) { return t >= 1 ? 1 : 1 - Math.pow(2, -10 * t); }\n",
    "var EASE = {\n",
    "  \"easeOutQuint\": easeOutQuint, \"ease_out_quint\": easeOutQuint,\n",
    "  \"easeOutCubic\": easeOutCubic, \"ease_out_cubic\": easeOutCubic,\n",
    "  \"easeOutBack\": easeOutBack, \"ease_out_back\": easeOutBack,\n",
    "  \"easeOutExpo\": easeOutExpo, \"ease_out_expo\": easeOutExpo\n",
    "};\n",
);

/// The pure render function: `t_ms` plus the layers' data attributes in, styles out.
const RENDER_JS: &str = concat!(
    "window.render = function (t_ms) {\n",
    "  var motion = window.MOTION;\n",
    "  var ease = EASE[motion.easing] || easeOutQuint;\n",
    "  var duration = motion.duration_ms;\n",
    "  var exit_start = duration - motion.exit_ms;\n",
    "  var t = t_ms;\n",
    "  if (t < 0) { t = 0; }\n",
    "  if (t > duration) { t = duration; }\n",
    "  var layers = document.querySelectorAll(\".layer\");\n",
    "  for (var i = 0; i < layers.length; i += 1) {\n",
    "    var el = layers[i];\n",
    "    var mark = parseInt(el.getAttribute(\"data-mark\"), 10) || 0;\n",
    "    var dur = parseInt(el.getAttribute(\"data-dur\"), 10) || 1;\n",
    "    var effect = el.getAttribute(\"data-effect\");\n",
    "    var exit = el.getAttribute(\"data-exit\");\n",
    "    var direction = el.getAttribute(\"data-direction\") || \"right\";\n",
    "    var depth = parseInt(el.getAttribute(\"data-depth\"), 10) || 0;\n",
    "    var p = (t - mark) / dur;\n",
    "    if (p < 0) { p = 0; }\n",
    "    if (p > 1) { p = 1; }\n",
    "    var e = ease(p);\n",
    "    var q = (t - exit_start) / motion.exit_ms;\n",
    "    if (q < 0) { q = 0; }\n",
    "    if (q > 1) { q = 1; }\n",
    "    var x = ease(q);\n",
    "    var opacity = 1;\n",
    "    var dy = 0;\n",
    "    var clip_right = 0;\n",
    "    var clip_left = 0;\n",
    "    var clip_top = 0;\n",
    "    var clip_bottom = 0;\n",
    "    if (effect === \"appear\") { opacity = t < mark ? 0 : 1; }\n",
    "    if (effect === \"fade\") { opacity = e; }\n",
    "    if (effect === \"rise\") { opacity = e; dy = (1 - e) * 24; }\n",
    "    if (effect === \"wipe\" || effect === \"mask\") {\n",
    "      var hidden = (1 - e) * 100;\n",
    "      if (direction === \"left\") { clip_left = hidden; }\n",
    "      else if (direction === \"up\") { clip_top = hidden; }\n",
    "      else if (direction === \"down\") { clip_bottom = hidden; }\n",
    "      else { clip_right = hidden; }\n",
    "    }\n",
    "    if (exit === \"fade\") { opacity = opacity * (1 - x); }\n",
    "    if (exit === \"fall\") { opacity = opacity * (1 - x); dy = dy + x * 24; }\n",
    "    if (exit === \"wipe\") { clip_left = Math.max(clip_left, x * 100); }\n",
    "    var transition = motion.transition;\n",
    "    if (transition && transition.duration_ms > 0) {\n",
    "      var tq = (t - (duration - transition.duration_ms)) / transition.duration_ms;\n",
    "      if (tq < 0) { tq = 0; }\n",
    "      if (tq > 1) { tq = 1; }\n",
    "      var tx = ease(tq);\n",
    "      if (transition.kind === \"fade\" || transition.kind === \"dissolve\") {\n",
    "        opacity = opacity * (1 - tx);\n",
    "      }\n",
    "      if (transition.kind === \"wipe\") {\n",
    "        var gone = tx * 100;\n",
    "        var tdir = transition.direction || \"right\";\n",
    "        if (tdir === \"left\") { clip_right = Math.max(clip_right, gone); }\n",
    "        else if (tdir === \"up\") { clip_bottom = Math.max(clip_bottom, gone); }\n",
    "        else if (tdir === \"down\") { clip_top = Math.max(clip_top, gone); }\n",
    "        else { clip_left = Math.max(clip_left, gone); }\n",
    "      }\n",
    "    }\n",
    "    if (depth !== 0 && duration > 0) {\n",
    "      dy = dy + (t / duration - 0.5) * (depth / 1000) * 120;\n",
    "    }\n",
    "    el.style.opacity = String(opacity);\n",
    "    el.style.transform = \"translate3d(0,\" + dy + \"%,0)\";\n",
    "    el.style.clipPath = \"inset(\" + clip_top + \"% \" + clip_right + \"% \" + clip_bottom + \"% \" + clip_left + \"%)\";\n",
    "  }\n",
    "};\n",
);
