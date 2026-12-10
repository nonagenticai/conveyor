//! One slide as one self-contained HTML document.
//!
//! [`slide_page`] writes an animated page: absolutely positioned percentage layers plus a
//! frozen `window.MOTION` config and a pure `window.render(t_ms)` that writes only styles
//! from `t_ms` and the layers' data attributes. [`still_page`] writes the same composition
//! settled at its held state, with no script, for a still capture or a PNG fallback.
//!
//! Neither page carries a network URL, an external font, an external image, a clock read,
//! randomness, a timer or a CSS animation. Images travel inline as data URIs.

use std::fmt::Write as _;

use base64::Engine as _;
use conveyor_deck::{Deck, Slide};

use crate::MotionError;
use crate::plan::{DeckPlan, MotionSignature, SlidePlan, plan_hash};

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

/// The page canvas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageOptions {
    /// The canvas width in pixels.
    pub width: u32,
    /// The canvas height in pixels.
    pub height: u32,
}

impl Default for PageOptions {
    fn default() -> Self {
        Self {
            width: DEFAULT_WIDTH,
            height: DEFAULT_HEIGHT,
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
    effect: &'static str,
    exit: &'static str,
    depth: u32,
    style: String,
    body: String,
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

    let mut layers = Vec::new();
    layers.push(LayerSpec {
        role: "accent",
        mark: 0,
        dur: entrance_ms,
        effect: signature.entrance.as_str(),
        exit: signature.exit.as_str(),
        depth: signature.parallax_permille,
        style: format!("left:58%;top:-12%;width:72%;height:72%;{visible}"),
        body: String::new(),
    });

    match slide {
        Slide::Title { title, subtitle } => {
            layers.push(text_layer(
                "title",
                0,
                entrance_ms,
                signature,
                format!("left:8%;top:28%;width:84%;font-size:{title_px}px;{visible}"),
                title,
            ));
            if let Some(subtitle) = subtitle {
                layers.push(text_layer(
                    "subtitle",
                    0,
                    entrance_ms,
                    signature,
                    format!("left:8%;top:48%;width:84%;font-size:{subtitle_px}px;{visible}"),
                    subtitle,
                ));
            }
        }
        Slide::Bullets { title, bullets } => {
            if let Some(title) = title {
                layers.push(text_layer(
                    "title",
                    0,
                    entrance_ms,
                    signature,
                    format!("left:8%;top:12%;width:84%;font-size:{title_px}px;{visible}"),
                    title,
                ));
            }
            let count = bullets.len().max(1);
            for (bullet_index, bullet) in bullets.iter().enumerate() {
                let mark = timeline.marks.get(bullet_index).copied().unwrap_or(0);
                let top = 34 + (bullet_index as u64 * 56 / count as u64) as u32;
                layers.push(text_layer(
                    "bullet",
                    mark,
                    entrance_ms,
                    signature,
                    format!("left:10%;top:{top}%;width:80%;font-size:{bullet_px}px;{visible}"),
                    bullet,
                ));
            }
        }
        Slide::Image { title, caption, .. } => {
            if let Some(title) = title {
                layers.push(text_layer(
                    "title",
                    0,
                    entrance_ms,
                    signature,
                    format!("left:8%;top:8%;width:84%;font-size:{title_px}px;{visible}"),
                    title,
                ));
            }
            let uri = data_uri.expect("an image layout supplied its data URI above");
            layers.push(LayerSpec {
                role: "picture",
                mark: 0,
                dur: entrance_ms,
                effect: signature.entrance.as_str(),
                exit: signature.exit.as_str(),
                depth: 0,
                style: format!("left:18%;top:18%;width:64%;height:58%;{visible}"),
                body: format!("<img alt=\"\" src=\"{uri}\">"),
            });
            if let Some(caption) = caption {
                layers.push(text_layer(
                    "caption",
                    0,
                    entrance_ms,
                    signature,
                    format!("left:8%;top:80%;width:84%;font-size:{caption_px}px;{visible}"),
                    caption,
                ));
            }
        }
        Slide::Notes { title, .. } => {
            // Notes are speaker notes: they belong to the notes part, never the slide face.
            layers.push(text_layer(
                "title",
                0,
                entrance_ms,
                signature,
                format!("left:8%;top:30%;width:84%;font-size:{title_px}px;{visible}"),
                title,
            ));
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
    writeln!(
        page,
        concat!(
            "*{{box-sizing:border-box}}\n",
            "html,body{{margin:0;padding:0;background:#070a0e}}\n",
            "#stage{{position:relative;overflow:hidden;width:{width}px;height:{height}px;",
            "background:#0b0f14;color:#f2f6fb;",
            "font-family:system-ui,-apple-system,\"Segoe UI\",sans-serif}}\n",
            ".layer{{position:absolute;opacity:0;will-change:opacity,transform,clip-path}}\n",
            ".layer[data-role=\"accent\"]{{background:radial-gradient(circle at 50% 40%,",
            "rgba(89,194,255,0.32),rgba(89,194,255,0) 68%);border-radius:50%}}\n",
            ".layer[data-role=\"title\"]{{font-weight:700;line-height:1.08;",
            "letter-spacing:-0.02em;text-shadow:0 0 {glow_px}px rgba(255,255,255,{glow_alpha})}}\n",
            ".layer[data-role=\"subtitle\"]{{font-weight:400;line-height:1.25;color:#a9b8c8}}\n",
            ".layer[data-role=\"bullet\"]{{font-weight:500;line-height:1.25;padding-left:1.4em}}\n",
            ".layer[data-role=\"bullet\"]::before{{content:\"\";position:absolute;left:0.1em;",
            "top:0.62em;width:0.42em;height:0.42em;border-radius:50%;background:#59c2ff}}\n",
            ".layer[data-role=\"picture\"] img{{display:block;width:100%;height:100%;",
            "object-fit:contain}}\n",
            ".layer[data-role=\"caption\"]{{font-weight:400;line-height:1.25;color:#a9b8c8}}",
        ),
        width = opts.width.max(1),
        height = height,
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
    mark: u32,
    dur: u32,
    signature: &MotionSignature,
    style: String,
    text: &str,
) -> LayerSpec {
    LayerSpec {
        role,
        mark,
        dur,
        effect: signature.entrance.as_str(),
        exit: signature.exit.as_str(),
        depth: 0,
        style,
        body: escape(text),
    }
}

fn write_layer(page: &mut String, layer: &LayerSpec) {
    writeln!(
        page,
        "<div class=\"layer\" data-role=\"{}\" data-mark=\"{}\" data-dur=\"{}\" \
         data-effect=\"{}\" data-exit=\"{}\" data-depth=\"{}\" style=\"{}\">{}</div>",
        layer.role,
        layer.mark,
        layer.dur,
        layer.effect,
        layer.exit,
        layer.depth,
        layer.style,
        layer.body,
    )
    .expect("writing to a String cannot fail");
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
    "    if (effect === \"fade\") { opacity = e; }\n",
    "    if (effect === \"rise\") { opacity = e; dy = (1 - e) * 24; }\n",
    "    if (effect === \"wipe\" || effect === \"mask\") { clip_right = (1 - e) * 100; }\n",
    "    if (exit === \"fade\") { opacity = opacity * (1 - x); }\n",
    "    if (exit === \"fall\") { opacity = opacity * (1 - x); dy = dy + x * 24; }\n",
    "    if (exit === \"wipe\") { clip_left = x * 100; }\n",
    "    if (depth !== 0 && duration > 0) {\n",
    "      dy = dy + (t / duration - 0.5) * (depth / 1000) * 120;\n",
    "    }\n",
    "    el.style.opacity = String(opacity);\n",
    "    el.style.transform = \"translate3d(0,\" + dy + \"%,0)\";\n",
    "    el.style.clipPath = \"inset(0 \" + clip_right + \"% 0 \" + clip_left + \"%)\";\n",
    "  }\n",
    "};\n",
);
