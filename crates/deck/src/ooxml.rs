//! The OOXML presentation package: parts, relationships, content types and the four slide
//! bodies.
//!
//! The package is deliberately minimal rather than a clone of a PowerPoint template. It has one
//! master, one blank layout, one theme and one slide part per deck slide; the slide carries its
//! own text boxes and, for the image layout, one `<p:pic>` whose `r:embed` points at a media
//! part. There is no second source of layout truth: the same fixed geometry is what makes the
//! package deterministic.
//!
//! Everything here is ordered by construction — parts are appended in a fixed sequence, shapes
//! are numbered with small integers, relationship ids are `rIdN` — so [`package`] has no
//! timestamp, random id or map iteration to vary.

use std::borrow::Cow;

use crate::theme::ResolvedTheme;
use crate::{
    AnimationEntry, AnimationTrigger, Deck, Direction, EntranceEffect, PreparedImage, ShapeRole,
    Slide, Transition, TransitionType, entry_starts,
};

const XML_DECL: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>";
const NS_A: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
const NS_R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const NS_P: &str = "http://schemas.openxmlformats.org/presentationml/2006/main";
const NS_REL: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const NS_CT: &str = "http://schemas.openxmlformats.org/package/2006/content-types";
const NS_MC: &str = "http://schemas.openxmlformats.org/markup-compatibility/2006";
const NS_P14: &str = "http://schemas.microsoft.com/office/powerpoint/2010/main";

const REL_OFFICE_DOCUMENT: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument";
const REL_SLIDE_MASTER: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideMaster";
const REL_SLIDE_LAYOUT: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout";
const REL_THEME: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme";
const REL_SLIDE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide";
const REL_NOTES_SLIDE: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/notesSlide";
const REL_IMAGE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image";

const CT_PRESENTATION: &str =
    "application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml";
const CT_SLIDE_MASTER: &str =
    "application/vnd.openxmlformats-officedocument.presentationml.slideMaster+xml";
const CT_SLIDE_LAYOUT: &str =
    "application/vnd.openxmlformats-officedocument.presentationml.slideLayout+xml";
const CT_THEME: &str = "application/vnd.openxmlformats-officedocument.theme+xml";
const CT_SLIDE: &str = "application/vnd.openxmlformats-officedocument.presentationml.slide+xml";
const CT_NOTES_SLIDE: &str =
    "application/vnd.openxmlformats-officedocument.presentationml.notesSlide+xml";

/// A 16:9 slide: 13.333 in × 7.5 in in EMU (914400 EMU per inch).
const SLIDE_WIDTH: i64 = 12192000;
const SLIDE_HEIGHT: i64 = 6858000;

/// One shape rectangle, in EMU.
#[derive(Clone, Copy)]
struct Rect {
    x: i64,
    y: i64,
    cx: i64,
    cy: i64,
}

const TITLE_RECT: Rect = Rect {
    x: 838200,
    y: 365125,
    cx: 10515600,
    cy: 1325563,
};
const SUBTITLE_RECT: Rect = Rect {
    x: 838200,
    y: 1825625,
    cx: 10515600,
    cy: 2387600,
};
/// The body box starts below [`TITLE_RECT`]'s bottom (`1690688`), so a titled bullets slide
/// never draws its body over its heading.
const BODY_RECT: Rect = Rect {
    x: 838200,
    y: 1800000,
    cx: 10515600,
    cy: 4325963,
};
const CAPTION_RECT: Rect = Rect {
    x: 838200,
    y: 6032500,
    cx: 10515600,
    cy: 457200,
};
/// The notes layout's face text box, below the title and above the caption band.
const NOTES_RECT: Rect = Rect {
    x: 838200,
    y: 1800000,
    cx: 10515600,
    cy: 4400000,
};
/// The bounding box an image slide's picture fits inside, below the title and above the caption.
const PICTURE_BOX: Rect = Rect {
    x: 1524000,
    y: 1800000,
    cx: 9144000,
    cy: 3600000,
};

/// One XML part and its bytes. XML parts are owned; media parts borrow the image the caller
/// already loaded, so a deployment-sized deck does not hold every image in memory twice.
struct Part<'a> {
    name: String,
    data: Cow<'a, [u8]>,
}

impl<'a> Part<'a> {
    fn owned(name: impl Into<String>, xml: String) -> Self {
        Self {
            name: name.into(),
            data: Cow::Owned(xml.into_bytes()),
        }
    }

    fn media(name: String, bytes: &'a [u8]) -> Self {
        Self {
            name,
            data: Cow::Borrowed(bytes),
        }
    }
}

/// One slide's place in the package: its model, its image (when it is an image layout) and the
/// numbers the media and notes part names use.
struct SlidePlan<'a> {
    slide: &'a Slide,
    image: Option<&'a PreparedImage>,
    image_number: Option<usize>,
    notes_number: Option<usize>,
}

/// Write the whole package. The error is the name of a part that does not fit ZIP32.
pub(crate) fn package(deck: &Deck, images: &[Option<PreparedImage>]) -> Result<Vec<u8>, String> {
    let notes_count = deck
        .slides
        .iter()
        .filter(|slide| matches!(slide, Slide::Notes { .. }))
        .count();
    let resolved_theme = deck
        .theme()
        .map(|theme| theme.resolved().expect("prepare validates the deck theme"));
    let theme_xml = match &resolved_theme {
        Some(theme) => theme.xml(),
        None => theme(),
    };
    let mut parts: Vec<Part<'_>> = vec![
        Part::owned(
            "[Content_Types].xml",
            content_types(deck.slides.len(), notes_count),
        ),
        Part::owned("_rels/.rels", root_relationships()),
        Part::owned("ppt/presentation.xml", presentation(deck.slides.len())),
        Part::owned(
            "ppt/_rels/presentation.xml.rels",
            presentation_relationships(deck.slides.len()),
        ),
        Part::owned(
            "ppt/slideMasters/slideMaster1.xml",
            slide_master(resolved_theme.is_some()),
        ),
        Part::owned(
            "ppt/slideMasters/_rels/slideMaster1.xml.rels",
            master_relationships(),
        ),
        Part::owned("ppt/slideLayouts/slideLayout1.xml", slide_layout()),
        Part::owned(
            "ppt/slideLayouts/_rels/slideLayout1.xml.rels",
            layout_relationships(),
        ),
        Part::owned("ppt/theme/theme1.xml", theme_xml),
    ];

    let mut plans = Vec::with_capacity(deck.slides.len());
    let mut image_number = 0;
    let mut notes_number = 0;
    for (index, slide) in deck.slides.iter().enumerate() {
        let slide_image_number = match slide {
            Slide::Image { .. } => {
                image_number += 1;
                Some(image_number)
            }
            _ => None,
        };
        let slide_notes_number = match slide {
            Slide::Notes { .. } => {
                notes_number += 1;
                Some(notes_number)
            }
            _ => None,
        };
        plans.push(SlidePlan {
            slide,
            image: images.get(index).and_then(Option::as_ref),
            image_number: slide_image_number,
            notes_number: slide_notes_number,
        });
    }

    for (index, plan) in plans.iter().enumerate() {
        let number = index + 1;
        let (xml, relationships) = slide_part(plan, deck, number, resolved_theme.as_ref());
        parts.push(Part::owned(format!("ppt/slides/slide{number}.xml"), xml));
        parts.push(Part::owned(
            format!("ppt/slides/_rels/slide{number}.xml.rels"),
            relationships,
        ));
        if let (Some(image), Some(image_number)) = (plan.image, plan.image_number) {
            parts.push(Part::media(
                format!("ppt/media/image{image_number}.{}", image.extension),
                &image.bytes,
            ));
        }
        if let Some(notes_number) = plan.notes_number {
            parts.push(Part::owned(
                format!("ppt/notesSlides/notesSlide{notes_number}.xml"),
                notes_slide(plan.slide, resolved_theme.as_ref()),
            ));
            parts.push(Part::owned(
                format!("ppt/notesSlides/_rels/notesSlide{notes_number}.xml.rels"),
                notes_relationships(number),
            ));
        }
    }

    let entries: Vec<(&str, &[u8])> = parts
        .iter()
        .map(|part| (part.name.as_str(), part.data.as_ref()))
        .collect();
    conveyor_zipstore::archive(&entries)
}

/// `[Content_Types].xml`: a default for the two relationship/XML extensions and PNG/JPEG media,
/// plus one override per part that is read as OOXML.
fn content_types(slides: usize, notes: usize) -> String {
    let mut xml = String::from(XML_DECL);
    xml.push_str(&format!("<Types xmlns=\"{NS_CT}\">"));
    xml.push_str("<Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>");
    xml.push_str("<Default Extension=\"xml\" ContentType=\"application/xml\"/>");
    xml.push_str("<Default Extension=\"png\" ContentType=\"image/png\"/>");
    xml.push_str("<Default Extension=\"jpeg\" ContentType=\"image/jpeg\"/>");
    xml.push_str(&content_type("/ppt/presentation.xml", CT_PRESENTATION));
    xml.push_str(&content_type(
        "/ppt/slideMasters/slideMaster1.xml",
        CT_SLIDE_MASTER,
    ));
    xml.push_str(&content_type(
        "/ppt/slideLayouts/slideLayout1.xml",
        CT_SLIDE_LAYOUT,
    ));
    xml.push_str(&content_type("/ppt/theme/theme1.xml", CT_THEME));
    for number in 1..=slides {
        xml.push_str(&content_type(
            &format!("/ppt/slides/slide{number}.xml"),
            CT_SLIDE,
        ));
    }
    for number in 1..=notes {
        xml.push_str(&content_type(
            &format!("/ppt/notesSlides/notesSlide{number}.xml"),
            CT_NOTES_SLIDE,
        ));
    }
    xml.push_str("</Types>");
    xml
}

fn content_type(part: &str, kind: &str) -> String {
    format!("<Override PartName=\"{part}\" ContentType=\"{kind}\"/>")
}

fn root_relationships() -> String {
    relationships_document(&relationship(
        "rId1",
        REL_OFFICE_DOCUMENT,
        "ppt/presentation.xml",
    ))
}

/// `ppt/presentation.xml`: the master, then the slides in deck order, then the two canvas
/// sizes. `rId1` is the master; slide `n` is `rId(n+1)`.
fn presentation(slides: usize) -> String {
    let mut ids = String::new();
    for number in 1..=slides {
        ids.push_str(&format!(
            "<p:sldId id=\"{}\" r:id=\"rId{}\"/>",
            255 + number,
            number + 1
        ));
    }
    format!(
        "{XML_DECL}<p:presentation xmlns:a=\"{NS_A}\" xmlns:r=\"{NS_R}\" xmlns:p=\"{NS_P}\">\
         <p:sldMasterIdLst><p:sldMasterId id=\"2147483648\" r:id=\"rId1\"/></p:sldMasterIdLst>\
         <p:sldIdLst>{ids}</p:sldIdLst>\
         <p:sldSz cx=\"{SLIDE_WIDTH}\" cy=\"{SLIDE_HEIGHT}\"/>\
         <p:notesSz cx=\"6858000\" cy=\"9144000\"/>\
         </p:presentation>"
    )
}

fn presentation_relationships(slides: usize) -> String {
    let mut body = relationship("rId1", REL_SLIDE_MASTER, "slideMasters/slideMaster1.xml");
    for number in 1..=slides {
        body.push_str(&relationship(
            &format!("rId{}", number + 1),
            REL_SLIDE,
            &format!("slides/slide{number}.xml"),
        ));
    }
    relationships_document(&body)
}

/// The master's shape tree is empty: every slide carries its own shapes, so the master exists to
/// give the package its theme and layout, not a second source of geometry.
///
/// A themed deck adds the master background from the theme's `lt1` (the palette background);
/// an unthemed deck keeps the exact bytes it emitted before themes existed.
fn slide_master(themed: bool) -> String {
    let background = if themed {
        "<p:bg><p:bgPr><a:solidFill><a:schemeClr val=\"lt1\"/></a:solidFill><a:effectLst/></p:bgPr></p:bg>"
    } else {
        ""
    };
    format!(
        "{XML_DECL}<p:sldMaster xmlns:a=\"{NS_A}\" xmlns:r=\"{NS_R}\" xmlns:p=\"{NS_P}\">\
         <p:cSld>{background}<p:spTree>{}</p:spTree></p:cSld>\
         <p:clrMap bg1=\"lt1\" tx1=\"dk1\" bg2=\"lt2\" tx2=\"dk2\" accent1=\"accent1\" \
         accent2=\"accent2\" accent3=\"accent3\" accent4=\"accent4\" accent5=\"accent5\" \
         accent6=\"accent6\" hlink=\"hlink\" folHlink=\"folHlink\"/>\
         <p:sldLayoutIdLst><p:sldLayoutId id=\"2147483649\" r:id=\"rId1\"/></p:sldLayoutIdLst>\
         </p:sldMaster>",
        group_props()
    )
}

fn master_relationships() -> String {
    let mut body = relationship("rId1", REL_SLIDE_LAYOUT, "../slideLayouts/slideLayout1.xml");
    body.push_str(&relationship("rId2", REL_THEME, "../theme/theme1.xml"));
    relationships_document(&body)
}

fn slide_layout() -> String {
    format!(
        "{XML_DECL}<p:sldLayout xmlns:a=\"{NS_A}\" xmlns:r=\"{NS_R}\" xmlns:p=\"{NS_P}\" \
         type=\"blank\" preserve=\"1\"><p:cSld name=\"Blank\"><p:spTree>{}</p:spTree></p:cSld>\
         <p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sldLayout>",
        group_props()
    )
}

fn layout_relationships() -> String {
    relationships_document(&relationship(
        "rId1",
        REL_SLIDE_MASTER,
        "../slideMasters/slideMaster1.xml",
    ))
}

/// The default conveyor theme part, exposed so a `.thmx` export without a custom theme carries
/// the same bytes as the deck package's own `ppt/theme/theme1.xml`.
pub(crate) fn default_theme_xml() -> String {
    theme()
}

/// The theme the master references. The v1 template set does not theme individual runs, so this
/// is the smallest scheme that satisfies `a:themeElements`: a clrScheme, a fontScheme and a
/// fmtScheme with the three-entry style lists the schema requires.
fn theme() -> String {
    let mut xml = String::from(XML_DECL);
    xml.push_str(
        "<a:theme xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" \
         name=\"Conveyor\"><a:themeElements>\
         <a:clrScheme name=\"Conveyor\">\
         <a:dk1><a:sysClr val=\"windowText\" lastClr=\"000000\"/></a:dk1>\
         <a:lt1><a:sysClr val=\"window\" lastClr=\"FFFFFF\"/></a:lt1>\
         <a:dk2><a:srgbClr val=\"1F1F1F\"/></a:dk2>\
         <a:lt2><a:srgbClr val=\"F2F2F2\"/></a:lt2>\
         <a:accent1><a:srgbClr val=\"1A73E8\"/></a:accent1>\
         <a:accent2><a:srgbClr val=\"D93025\"/></a:accent2>\
         <a:accent3><a:srgbClr val=\"188038\"/></a:accent3>\
         <a:accent4><a:srgbClr val=\"F9AB00\"/></a:accent4>\
         <a:accent5><a:srgbClr val=\"9334E6\"/></a:accent5>\
         <a:accent6><a:srgbClr val=\"12B5CB\"/></a:accent6>\
         <a:hlink><a:srgbClr val=\"0563C1\"/></a:hlink>\
         <a:folHlink><a:srgbClr val=\"954F72\"/></a:folHlink>\
         </a:clrScheme>\
         <a:fontScheme name=\"Conveyor\">\
         <a:majorFont><a:latin typeface=\"Calibri\"/><a:ea typeface=\"\"/><a:cs typeface=\"\"/></a:majorFont>\
         <a:minorFont><a:latin typeface=\"Calibri\"/><a:ea typeface=\"\"/><a:cs typeface=\"\"/></a:minorFont>\
         </a:fontScheme>\
         <a:fmtScheme name=\"Conveyor\">\
         <a:fillStyleLst>\
         <a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill>\
         <a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill>\
         <a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill>\
         </a:fillStyleLst>\
         <a:lnStyleLst>\
         <a:ln w=\"9525\" cap=\"flat\" cmpd=\"sng\" algn=\"ctr\"><a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill><a:prstDash val=\"solid\"/></a:ln>\
         <a:ln w=\"25400\" cap=\"flat\" cmpd=\"sng\" algn=\"ctr\"><a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill><a:prstDash val=\"solid\"/></a:ln>\
         <a:ln w=\"38100\" cap=\"flat\" cmpd=\"sng\" algn=\"ctr\"><a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill><a:prstDash val=\"solid\"/></a:ln>\
         </a:lnStyleLst>\
         <a:effectStyleLst>\
         <a:effectStyle><a:effectLst/></a:effectStyle>\
         <a:effectStyle><a:effectLst/></a:effectStyle>\
         <a:effectStyle><a:effectLst/></a:effectStyle>\
         </a:effectStyleLst>\
         <a:bgFillStyleLst>\
         <a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill>\
         <a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill>\
         <a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill>\
         </a:bgFillStyleLst>\
         </a:fmtScheme></a:themeElements>\
         <a:objectDefaults/><a:extraClrSchemeLst/></a:theme>",
    );
    xml
}

/// One slide part and its relationships. `rId1` is always the layout; an image or a notes slide
/// takes `rId2`, because no layout carries both.
///
/// After the colour map, in schema order, the slide carries its transition (when the deck sets
/// one) and its timing tree (when it animates any shape). A plain deck emits neither, so its
/// bytes are exactly the pre-animation writer's.
fn slide_part(
    plan: &SlidePlan<'_>,
    deck: &Deck,
    number: usize,
    theme: Option<&ResolvedTheme>,
) -> (String, String) {
    let mut relationships =
        relationship("rId1", REL_SLIDE_LAYOUT, "../slideLayouts/slideLayout1.xml");
    let mut shapes = String::new();
    let mut next_shape = 2;

    match plan.slide {
        Slide::Title { title, subtitle } => {
            push_text(
                theme,
                &mut shapes,
                &mut next_shape,
                Role::Title,
                TITLE_RECT,
                &[Paragraph::Plain(title)],
            );
            if let Some(subtitle) = subtitle {
                push_text(
                    theme,
                    &mut shapes,
                    &mut next_shape,
                    Role::Subtitle,
                    SUBTITLE_RECT,
                    &[Paragraph::Plain(subtitle)],
                );
            }
        }
        Slide::Bullets { title, bullets } => {
            if let Some(title) = title {
                push_text(
                    theme,
                    &mut shapes,
                    &mut next_shape,
                    Role::SlideTitle,
                    TITLE_RECT,
                    &[Paragraph::Plain(title)],
                );
            }
            let paragraphs: Vec<Paragraph<'_>> = bullets
                .iter()
                .map(|bullet| Paragraph::Bullet(bullet))
                .collect();
            push_text(
                theme,
                &mut shapes,
                &mut next_shape,
                Role::Body,
                BODY_RECT,
                &paragraphs,
            );
        }
        Slide::Image { title, caption, .. } => {
            if let Some(title) = title {
                push_text(
                    theme,
                    &mut shapes,
                    &mut next_shape,
                    Role::ImageTitle,
                    TITLE_RECT,
                    &[Paragraph::Plain(title)],
                );
            }
            let image = plan
                .image
                .expect("prepare loads an image for every image slide");
            let image_number = plan.image_number.expect("image slides are numbered");
            relationships.push_str(&relationship(
                "rId2",
                REL_IMAGE,
                &format!("../media/image{image_number}.{}", image.extension),
            ));
            shapes.push_str(&picture_shape(theme, next_shape, "rId2", image));
            next_shape += 1;
            if let Some(caption) = caption {
                push_text(
                    theme,
                    &mut shapes,
                    &mut next_shape,
                    Role::Caption,
                    CAPTION_RECT,
                    &[Paragraph::Plain(caption)],
                );
            }
        }
        Slide::Notes { title, notes } => {
            push_text(
                theme,
                &mut shapes,
                &mut next_shape,
                Role::SlideTitle,
                TITLE_RECT,
                &[Paragraph::Plain(title)],
            );
            // The rendered face (SVG/PDF/PNG) shows the notes under the title; the PPTX face
            // carries the same text so the two views agree, and the notes part keeps the
            // presenter-pane copy.
            let paragraphs: Vec<Paragraph<'_>> =
                notes.iter().map(|note| Paragraph::Plain(note)).collect();
            push_text(
                theme,
                &mut shapes,
                &mut next_shape,
                Role::Notes,
                NOTES_RECT,
                &paragraphs,
            );
            let notes_number = plan.notes_number.expect("notes slides are numbered");
            relationships.push_str(&relationship(
                "rId2",
                REL_NOTES_SLIDE,
                &format!("../notesSlides/notesSlide{notes_number}.xml"),
            ));
        }
    }

    let transition = deck
        .transition_for(number)
        .map(transition_xml)
        .unwrap_or_default();
    let entries = deck.animations_for(number);
    let timing = if entries.is_empty() {
        String::new()
    } else {
        timing_xml(plan.slide, entries)
    };

    (
        slide_xml(&shapes, &transition, &timing),
        relationships_document(&relationships),
    )
}

fn slide_xml(shapes: &str, transition: &str, timing: &str) -> String {
    format!(
        "{XML_DECL}<p:sld xmlns:a=\"{NS_A}\" xmlns:r=\"{NS_R}\" xmlns:p=\"{NS_P}\">\
         <p:cSld><p:spTree>{}</p:spTree></p:cSld>\
         <p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr>{transition}{timing}</p:sld>",
        group_props_and(shapes)
    )
}

/// A transition element, after the slide's colour map.
///
/// A cut is a plain element: it is instant, so there is no duration to preserve. Every other
/// kind is wrapped in `mc:AlternateContent` — the `p14` choice carries the duration in
/// milliseconds, and the fallback is the same transition without it, so a consumer that does not
/// know `p14` still sees the effect.
fn transition_xml(transition: &Transition) -> String {
    let speed = match transition.duration_ms {
        0..=500 => "fast",
        501..=1000 => "med",
        _ => "slow",
    };
    let element = match transition.kind {
        TransitionType::Cut => "<p:cut/>".to_string(),
        TransitionType::Fade => "<p:fade/>".to_string(),
        TransitionType::Dissolve => "<p:dissolve/>".to_string(),
        TransitionType::Wipe => format!(
            "<p:wipe dir=\"{}\"/>",
            direction_letter(transition.direction.unwrap_or(Direction::Up))
        ),
        TransitionType::Push => format!(
            "<p:push dir=\"{}\"/>",
            direction_letter(transition.direction.unwrap_or(Direction::Left))
        ),
        TransitionType::Cover => format!(
            "<p:cover dir=\"{}\"/>",
            direction_letter(transition.direction.unwrap_or(Direction::Left))
        ),
        TransitionType::Uncover => format!(
            "<p:uncover dir=\"{}\"/>",
            direction_letter(transition.direction.unwrap_or(Direction::Left))
        ),
    };
    if transition.kind == TransitionType::Cut {
        return format!("<p:transition spd=\"{speed}\" advClick=\"1\">{element}</p:transition>");
    }
    format!(
        "<mc:AlternateContent xmlns:mc=\"{NS_MC}\"><mc:Choice Requires=\"p14\">\
         <p:transition xmlns:p14=\"{NS_P14}\" spd=\"{speed}\" advClick=\"1\" \
         p14:dur=\"{duration}\">{element}</p:transition></mc:Choice>\
         <mc:Fallback><p:transition spd=\"{speed}\" advClick=\"1\">{element}</p:transition>\
         </mc:Fallback></mc:AlternateContent>",
        duration = transition.duration_ms
    )
}

/// The single-letter direction attribute OOXML uses.
fn direction_letter(direction: Direction) -> &'static str {
    match direction {
        Direction::Left => "l",
        Direction::Right => "r",
        Direction::Up => "u",
        Direction::Down => "d",
    }
}

/// The single-word direction a wipe filter uses.
fn direction_word(direction: Direction) -> &'static str {
    match direction {
        Direction::Left => "left",
        Direction::Right => "right",
        Direction::Up => "up",
        Direction::Down => "down",
    }
}

/// The role-to-shape-id map of a slide as [`slide_part`] emits it: shapes are numbered from 2 in
/// layout order, so an absent optional title numbers the shapes after it one lower.
fn role_shape_ids(slide: &Slide) -> Vec<(ShapeRole, usize)> {
    match slide {
        Slide::Title { subtitle, .. } => {
            let mut ids = vec![(ShapeRole::Title, 2)];
            if subtitle.is_some() {
                ids.push((ShapeRole::Subtitle, 3));
            }
            ids
        }
        Slide::Bullets { title, .. } => {
            if title.is_some() {
                vec![(ShapeRole::Title, 2), (ShapeRole::Body, 3)]
            } else {
                vec![(ShapeRole::Body, 2)]
            }
        }
        Slide::Image { title, caption, .. } => {
            let mut ids = Vec::new();
            let mut next = 2;
            if title.is_some() {
                ids.push((ShapeRole::Title, next));
                next += 1;
            }
            ids.push((ShapeRole::Picture, next));
            next += 1;
            if caption.is_some() {
                ids.push((ShapeRole::Caption, next));
            }
            ids
        }
        Slide::Notes { .. } => vec![(ShapeRole::Title, 2)],
    }
}

/// The shape id a role was emitted with on this slide.
fn emitted_shape_id(slide: &Slide, role: ShapeRole) -> usize {
    role_shape_ids(slide)
        .into_iter()
        .find(|(candidate, _)| *candidate == role)
        .map(|(_, id)| id)
        .expect("prepare refuses an animation on a shape the slide does not carry")
}

/// Allocate the timing tree's `p:cTn` ids in document order: root is 1, the main sequence is 2,
/// then every group, effect and behaviour takes the next integer as it is written.
struct TimingIds {
    next: u32,
}

impl TimingIds {
    fn new() -> Self {
        Self { next: 3 }
    }

    fn next(&mut self) -> u32 {
        let id = self.next;
        self.next += 1;
        id
    }
}

/// The slide's timing tree and, for a bullets slide that animates its body, its build list.
///
/// One `p:par` click group per on-click entry; every entry is a `p:par` effect whose behaviour
/// is a visibility set plus the effect itself. The starts follow [`entry_starts`], the same
/// arithmetic validation caps, so the written tree and the validated timeline cannot disagree.
fn timing_xml(slide: &Slide, entries: &[AnimationEntry]) -> String {
    let starts = entry_starts(entries);
    let mut ids = TimingIds::new();
    let mut groups = String::new();
    let mut group: Option<(u32, String)> = None;
    for (entry, start) in entries.iter().zip(starts.iter()) {
        if entry.trigger == AnimationTrigger::OnClick {
            if let Some((group_id, body)) = group.take() {
                push_click_group(&mut groups, group_id, &body);
            }
            group = Some((ids.next(), String::new()));
        }
        let effect = effect_xml(slide, entry, *start, &mut ids);
        group
            .as_mut()
            .expect("validation refuses a first entry that is not on click")
            .1
            .push_str(&effect);
    }
    if let Some((group_id, body)) = group.take() {
        push_click_group(&mut groups, group_id, &body);
    }

    let mut build = String::new();
    if matches!(slide, Slide::Bullets { .. })
        && entries.iter().any(|entry| entry.shape == ShapeRole::Body)
    {
        build = format!(
            "<p:bldLst><p:bldP spid=\"{}\" grpId=\"0\" build=\"p\"/></p:bldLst>",
            emitted_shape_id(slide, ShapeRole::Body)
        );
    }

    format!(
        "<p:timing><p:tnLst><p:par><p:cTn id=\"1\" nodeType=\"tmRoot\"><p:childTnLst>\
         <p:seq concurrent=\"1\" nextAc=\"seek\"><p:cTn id=\"2\" nodeType=\"mainSeq\">\
         <p:childTnLst>{groups}</p:childTnLst></p:cTn></p:seq>\
         </p:childTnLst></p:cTn></p:par></p:tnLst>{build}</p:timing>"
    )
}

fn push_click_group(groups: &mut String, id: u32, effects: &str) {
    groups.push_str(&format!(
        "<p:par><p:cTn id=\"{id}\" fill=\"hold\"><p:stCondLst>\
         <p:cond delay=\"indefinite\"/></p:stCondLst><p:childTnLst>{effects}\
         </p:childTnLst></p:cTn></p:par>"
    ));
}

/// One effect: the visibility set that makes the shape appear, then the behaviour of its
/// entrance effect.
fn effect_xml(slide: &Slide, entry: &AnimationEntry, start_ms: u32, ids: &mut TimingIds) -> String {
    let shape = emitted_shape_id(slide, entry.shape);
    let node_type = match entry.trigger {
        AnimationTrigger::OnClick => "clickEffect",
        AnimationTrigger::WithPrevious => "withEffect",
        AnimationTrigger::AfterPrevious => "afterEffect",
    };
    let preset = match entry.effect {
        EntranceEffect::Appear => 1,
        EntranceEffect::Fade => 10,
        EntranceEffect::Wipe | EntranceEffect::Mask => 22,
        EntranceEffect::Rise => 26,
    };
    let effect_id = ids.next();
    let set_id = ids.next();
    let mut behaviours = String::new();
    match entry.effect {
        EntranceEffect::Appear => {}
        EntranceEffect::Fade => behaviours.push_str(&fade_xml(entry.duration_ms, shape, ids)),
        EntranceEffect::Rise => {
            behaviours.push_str(&fade_xml(entry.duration_ms, shape, ids));
            behaviours.push_str(&rise_xml(entry.duration_ms, shape, ids));
        }
        EntranceEffect::Wipe | EntranceEffect::Mask => {
            let filter = format!(
                "wipe({})",
                direction_word(entry.direction.unwrap_or(Direction::Up))
            );
            behaviours.push_str(&anim_effect_xml(&filter, entry.duration_ms, shape, ids));
        }
    }
    format!(
        "<p:par><p:cTn id=\"{effect_id}\" presetID=\"{preset}\" presetClass=\"entr\" \
         fill=\"hold\" grpId=\"0\" nodeType=\"{node_type}\"><p:stCondLst>\
         <p:cond delay=\"{start_ms}\"/></p:stCondLst><p:childTnLst>\
         <p:set><p:cBhvr><p:cTn id=\"{set_id}\" dur=\"1\" fill=\"hold\"><p:stCondLst>\
         <p:cond delay=\"0\"/></p:stCondLst></p:cTn><p:tgtEl><p:spTgt spid=\"{shape}\"/>\
         </p:tgtEl><p:attrNameLst><p:attrName>style.visibility</p:attrName></p:attrNameLst>\
         </p:cBhvr><p:to><p:strVal val=\"visible\"/></p:to></p:set>{behaviours}\
         </p:childTnLst></p:cTn></p:par>"
    )
}

fn fade_xml(duration_ms: u32, shape: usize, ids: &mut TimingIds) -> String {
    anim_effect_xml("fade", duration_ms, shape, ids)
}

fn anim_effect_xml(filter: &str, duration_ms: u32, shape: usize, ids: &mut TimingIds) -> String {
    let id = ids.next();
    format!(
        "<p:animEffect transition=\"in\" filter=\"{filter}\"><p:cBhvr>\
         <p:cTn id=\"{id}\" dur=\"{duration_ms}\"/><p:tgtEl><p:spTgt spid=\"{shape}\"/>\
         </p:tgtEl></p:cBhvr></p:animEffect>"
    )
}

/// Rise: a fade plus a vertical move from 8% below the shape's position to its position.
fn rise_xml(duration_ms: u32, shape: usize, ids: &mut TimingIds) -> String {
    let id = ids.next();
    format!(
        "<p:anim><p:cBhvr><p:cTn id=\"{id}\" dur=\"{duration_ms}\" fill=\"hold\"/>\
         <p:tgtEl><p:spTgt spid=\"{shape}\"/></p:tgtEl><p:attrNameLst>\
         <p:attrName>ppt_y</p:attrName></p:attrNameLst></p:cBhvr><p:tavLst>\
         <p:tav tm=\"0\"><p:val><p:strVal val=\"#ppt_y+0.08\"/></p:val></p:tav>\
         <p:tav tm=\"100000\"><p:val><p:strVal val=\"#ppt_y\"/></p:val></p:tav>\
         </p:tavLst></p:anim>"
    )
}

fn group_props() -> String {
    group_props_and("")
}

/// The group shape every `p:spTree` starts with, plus the shapes that follow it.
fn group_props_and(shapes: &str) -> String {
    format!(
        "<p:nvGrpSpPr><p:cNvPr id=\"1\" name=\"\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>\
         <p:grpSpPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"0\" cy=\"0\"/>\
         <a:chOff x=\"0\" y=\"0\"/><a:chExt cx=\"0\" cy=\"0\"/></a:xfrm></p:grpSpPr>{shapes}"
    )
}

/// The typography and colour role of one text shape.
///
/// Sizes are in hundredths of a point, matching DrawingML's `sz` attribute. Because the deck
/// canvas is 960×540 SVG units and the PowerPoint slide is 13.333 in × 7.5 in (960×540 pt), one
/// SVG unit is one point, so these sizes agree with the SVG layout's roles.
#[derive(Clone, Copy)]
enum Role {
    /// A title slide's heading.
    Title,
    /// A title slide's subtitle.
    Subtitle,
    /// A content slide's heading (bullets, notes, image).
    SlideTitle,
    /// An image slide's heading.
    ImageTitle,
    /// A bullets slide's body.
    Body,
    /// An image slide's caption.
    Caption,
    /// The notes layout's text on the slide face.
    Notes,
    /// The notes part's presenter-pane text.
    NotesPane,
}

impl Role {
    fn name(self) -> &'static str {
        match self {
            Self::Title | Self::SlideTitle | Self::ImageTitle => "Title",
            Self::Subtitle => "Subtitle",
            Self::Body => "Body",
            Self::Caption => "Caption",
            Self::Notes => "Notes",
            Self::NotesPane => "Notes Placeholder",
        }
    }

    fn size(self) -> u32 {
        match self {
            Self::Title => 5200,
            Self::Subtitle => 2600,
            Self::SlideTitle => 3800,
            Self::ImageTitle => 3400,
            Self::Body => 2600,
            Self::Caption => 2000,
            Self::Notes => 2200,
            Self::NotesPane => 1400,
        }
    }

    fn bold(self) -> bool {
        matches!(self, Self::Title | Self::SlideTitle | Self::ImageTitle)
    }

    fn align(self) -> &'static str {
        match self {
            Self::Title | Self::Subtitle | Self::Caption => "ctr",
            _ => "l",
        }
    }

    fn colour<'a>(self, theme: &'a ResolvedTheme) -> &'a str {
        match self {
            Self::Subtitle | Self::Caption | Self::Notes | Self::NotesPane => &theme.muted,
            _ => &theme.text,
        }
    }
}

/// One paragraph of a text shape: a plain line, or a bulleted line.
enum Paragraph<'a> {
    Plain(&'a str),
    Bullet(&'a str),
}

fn push_text(
    theme: Option<&ResolvedTheme>,
    shapes: &mut String,
    next_shape: &mut usize,
    role: Role,
    rect: Rect,
    paragraphs: &[Paragraph<'_>],
) {
    shapes.push_str(&text_shape(theme, *next_shape, role, rect, paragraphs));
    *next_shape += 1;
}

fn text_shape(
    theme: Option<&ResolvedTheme>,
    id: usize,
    role: Role,
    rect: Rect,
    paragraphs: &[Paragraph<'_>],
) -> String {
    let label = role.name();
    match theme {
        None => format!(
            "<p:sp><p:nvSpPr><p:cNvPr id=\"{id}\" name=\"{label} {id}\"/>\
             <p:cNvSpPr txBox=\"1\"/><p:nvPr/></p:nvSpPr>\
             <p:spPr><a:xfrm><a:off x=\"{x}\" y=\"{y}\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm>\
             <a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom><a:noFill/></p:spPr>\
             <p:txBody><a:bodyPr wrap=\"square\" rtlCol=\"0\"><a:normAutofit/></a:bodyPr><a:lstStyle/>{body}</p:txBody></p:sp>",
            x = rect.x,
            y = rect.y,
            cx = rect.cx,
            cy = rect.cy,
            body = paragraphs_xml(None, role, paragraphs)
        ),
        Some(theme) => {
            let geometry = if theme.radius == 0 {
                "<a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom>".to_owned()
            } else {
                let min_side = rect.cx.min(rect.cy).max(1);
                let adjustment = (i64::from(theme.radius) * 9525 * 100_000 / min_side).min(50_000);
                format!(
                    "<a:prstGeom prst=\"roundRect\"><a:avLst>\
                     <a:gd name=\"adj\" fmla=\"val {adjustment}\"/></a:avLst></a:prstGeom>"
                )
            };
            format!(
                "<p:sp><p:nvSpPr><p:cNvPr id=\"{id}\" name=\"{label} {id}\"/>\
                 <p:cNvSpPr txBox=\"1\"/><p:nvPr/></p:nvSpPr>\
                 <p:spPr><a:xfrm><a:off x=\"{x}\" y=\"{y}\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm>\
                 {geometry}<a:solidFill><a:srgbClr val=\"{surface}\"/></a:solidFill>\
                 <a:ln w=\"9525\"><a:solidFill><a:srgbClr val=\"{border}\"/></a:solidFill></a:ln>\
                 </p:spPr>\
                 <p:txBody><a:bodyPr wrap=\"square\" rtlCol=\"0\"><a:normAutofit/></a:bodyPr><a:lstStyle/>{body}</p:txBody></p:sp>",
                x = rect.x,
                y = rect.y,
                cx = rect.cx,
                cy = rect.cy,
                surface = theme.surface,
                border = theme.border,
                body = paragraphs_xml(Some(theme), role, paragraphs)
            )
        }
    }
}

/// One run's properties: role size/weight, and — for a themed deck — the role's colour and the
/// theme's font family. An unthemed run inherits `fntScheme`'s minor font from `theme1.xml`.
fn run_properties(theme: Option<&ResolvedTheme>, role: Role) -> String {
    let weight = if role.bold() { 1 } else { 0 };
    match theme {
        Some(theme) => format!(
            "<a:rPr lang=\"en-US\" sz=\"{size}\" b=\"{weight}\" dirty=\"0\">\
             <a:solidFill><a:srgbClr val=\"{colour}\"/></a:solidFill>\
             <a:latin typeface=\"{font}\"/></a:rPr>",
            size = role.size(),
            colour = role.colour(theme),
            font = escape(&theme.font_family),
        ),
        None => format!(
            "<a:rPr lang=\"en-US\" sz=\"{size}\" b=\"{weight}\" dirty=\"0\"/>",
            size = role.size(),
        ),
    }
}

fn paragraphs_xml(
    theme: Option<&ResolvedTheme>,
    role: Role,
    paragraphs: &[Paragraph<'_>],
) -> String {
    let mut body = String::new();
    let run = run_properties(theme, role);
    for paragraph in paragraphs {
        match paragraph {
            Paragraph::Plain(text) => {
                let text = escape(text);
                body.push_str(&format!(
                    "<a:p><a:pPr algn=\"{}\"/><a:r>{run}\
                     <a:t xml:space=\"preserve\">{text}</a:t></a:r></a:p>",
                    role.align(),
                ));
            }
            Paragraph::Bullet(text) => {
                let text = escape(text);
                let bullet_font = match theme {
                    Some(theme) => escape(&theme.font_family),
                    None => "Arial".to_owned(),
                };
                let bullet_colour = match theme {
                    Some(theme) => {
                        format!("<a:buClr><a:srgbClr val=\"{}\"/></a:buClr>", theme.accent)
                    }
                    None => String::new(),
                };
                body.push_str(&format!(
                    "<a:p><a:pPr marL=\"342900\" indent=\"-342900\" algn=\"l\">\
                     {bullet_colour}<a:buFont typeface=\"{bullet_font}\"/>\
                     <a:buChar char=\"&#8226;\"/></a:pPr><a:r>{run}\
                     <a:t xml:space=\"preserve\">{text}</a:t></a:r></a:p>",
                ));
            }
        }
    }
    if body.is_empty() {
        body.push_str("<a:p/>");
    }
    body
}

/// Fit an image of the given pixel dimensions inside `frame`, preserving aspect ratio and
/// centring the result — the OOXML equivalent of SVG `preserveAspectRatio="xMidYMid meet"`.
fn fit_picture(frame: Rect, width: Option<u32>, height: Option<u32>) -> Rect {
    let (image_width, image_height) = match (width, height) {
        (Some(width), Some(height)) if width > 0 && height > 0 => {
            (i128::from(width), i128::from(height))
        }
        _ => (1, 1),
    };
    let frame_width = i128::from(frame.cx);
    let frame_height = i128::from(frame.cy);
    let (extent_x, extent_y) = if frame_width * image_height <= frame_height * image_width {
        let extent_x = frame_width;
        let extent_y = (frame_width * image_height / image_width).max(1);
        (extent_x, extent_y)
    } else {
        let extent_y = frame_height;
        let extent_x = (frame_height * image_width / image_height).max(1);
        (extent_x, extent_y)
    };
    let cx = i64::try_from(extent_x).unwrap_or(i64::MAX);
    let cy = i64::try_from(extent_y).unwrap_or(i64::MAX);
    Rect {
        x: frame.x + (frame.cx - cx) / 2,
        y: frame.y + (frame.cy - cy) / 2,
        cx,
        cy,
    }
}

fn picture_shape(
    theme: Option<&ResolvedTheme>,
    id: usize,
    relationship_id: &str,
    image: &PreparedImage,
) -> String {
    let outline = match theme {
        Some(theme) => format!(
            "<a:ln w=\"9525\"><a:solidFill><a:srgbClr val=\"{}\"/></a:solidFill></a:ln>",
            theme.border
        ),
        None => String::new(),
    };
    let fitted = fit_picture(PICTURE_BOX, image.width, image.height);
    format!(
        "<p:pic><p:nvPicPr><p:cNvPr id=\"{id}\" name=\"Picture {id}\"/>\
         <p:cNvPicPr><a:picLocks noChangeAspect=\"1\"/></p:cNvPicPr><p:nvPr/></p:nvPicPr>\
         <p:blipFill><a:blip r:embed=\"{relationship_id}\"/><a:stretch><a:fillRect/></a:stretch></p:blipFill>\
         <p:spPr><a:xfrm><a:off x=\"{x}\" y=\"{y}\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm>\
         <a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom>{outline}</p:spPr></p:pic>",
        x = fitted.x,
        y = fitted.y,
        cx = fitted.cx,
        cy = fitted.cy,
    )
}

/// `ppt/notesSlides/notesSlideN.xml`: one body placeholder carrying the notes paragraphs.
fn notes_slide(slide: &Slide, theme: Option<&ResolvedTheme>) -> String {
    let Slide::Notes { notes, .. } = slide else {
        unreachable!("notes_slide is called only for the notes layout");
    };
    let paragraphs: Vec<Paragraph<'_>> = notes.iter().map(|note| Paragraph::Plain(note)).collect();
    format!(
        "{XML_DECL}<p:notes xmlns:a=\"{NS_A}\" xmlns:r=\"{NS_R}\" xmlns:p=\"{NS_P}\">\
         <p:cSld><p:spTree><p:nvGrpSpPr><p:cNvPr id=\"1\" name=\"\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>\
         <p:grpSpPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"0\" cy=\"0\"/>\
         <a:chOff x=\"0\" y=\"0\"/><a:chExt cx=\"0\" cy=\"0\"/></a:xfrm></p:grpSpPr>\
         <p:sp><p:nvSpPr><p:cNvPr id=\"2\" name=\"Notes Placeholder 1\"/>\
         <p:cNvSpPr><a:spLocks noGrp=\"1\"/></p:cNvSpPr>\
         <p:nvPr><p:ph type=\"body\" idx=\"1\"/></p:nvPr></p:nvSpPr>\
         <p:spPr><a:xfrm><a:off x=\"685800\" y=\"685800\"/><a:ext cx=\"5486400\" cy=\"7772400\"/></a:xfrm>\
         <a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></p:spPr>\
         <p:txBody><a:bodyPr/><a:lstStyle/>{body}</p:txBody></p:sp></p:spTree></p:cSld>\
         <p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:notes>",
        body = paragraphs_xml(theme, Role::NotesPane, &paragraphs)
    )
}

fn notes_relationships(slide_number: usize) -> String {
    relationships_document(&relationship(
        "rId1",
        REL_SLIDE,
        &format!("../slides/slide{slide_number}.xml"),
    ))
}

fn relationships_document(body: &str) -> String {
    format!("{XML_DECL}<Relationships xmlns=\"{NS_REL}\">{body}</Relationships>")
}

fn relationship(id: &str, kind: &str, target: &str) -> String {
    format!("<Relationship Id=\"{id}\" Type=\"{kind}\" Target=\"{target}\"/>")
}

/// Escape text for an XML text node. Quotes are escaped too: the same helper is safe if a caller
/// later interpolates a value into an attribute.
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
            // Validation refuses XML-invalid characters; a defensive writer never emits one.
            _ => {}
        }
    }
    out
}
