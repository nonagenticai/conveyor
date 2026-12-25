//! Production unblock P3 — deck output quality.
//!
//! These tests drive the real `conveyor-deck` rendering APIs: themed SVG/PDF/PNG must keep the
//! glyphs of a non-DejaVu theme font, SVG must carry every bullet and note, and the PPTX writer
//! must emit role typography and aspect-preserving, non-overlapping geometry for plain and
//! themed decks.

use std::collections::BTreeMap;
use std::path::Path;

use crate::support;
use conveyor_deck::{AnimationMetadata, Deck, Slide, Theme, to_pdf, to_pngs, to_pptx_in, validate};
use serde_json::{Value, json};
use uuid::Uuid;

/// A valid 4×2 PNG (2:1 aspect) as standard base64: the aspect ratio catches fixed geometry.
const PNG_4X2_BASE64: &str = "iVBORw0KGgoAAAANSUhEUgAAAAQAAAACCAIAAADwyuo0AAAAIUlEQVR4nAXBMQEAAAzCsMpBzm6UIKwClwAGD4dQU6+uPmJOCOk79J7LAAAAAElFTkSuQmCC";

fn theme() -> Theme {
    serde_json::from_value(json!({
        "name": "OpenPlanner",
        "palette": {
            "background": "#F5F6F8",
            "surface": "#FFFFFF",
            "border": "#DDE1E6",
            "text": "#1B1F24",
            "muted": "#545D68",
            "accent": "#01689B",
            "accent_strong": "#004F78",
            "accent_soft": "#E5F0F6",
            "brand": "#EE7F01",
            "success": "#26703A",
            "danger": "#B42318",
            "warning": "#8A5300"
        },
        "font_family": "Segoe UI",
        "radius": 10
    }))
    .expect("the theme profile deserializes")
}

fn pdf_pages(pdf: &[u8]) -> usize {
    let text = String::from_utf8_lossy(pdf);
    text.matches("/Type /Page").count() - text.matches("/Type /Pages").count()
}

/// A small stored-ZIP reader: local headers in order. `conveyor_deck` writes stored entries, so
/// the local size fields are the real byte bounds.
fn zip_entries(bytes: &[u8]) -> BTreeMap<String, Vec<u8>> {
    const LOCAL_FILE_HEADER_SIGNATURE: u32 = 0x0403_4b50;
    let u16_at = |at: usize| u16::from_le_bytes([bytes[at], bytes[at + 1]]);
    let u32_at =
        |at: usize| u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
    let mut out = BTreeMap::new();
    let mut at = 0usize;
    while at + 30 <= bytes.len() && u32_at(at) == LOCAL_FILE_HEADER_SIGNATURE {
        let size = u32_at(at + 18) as usize;
        let name_len = usize::from(u16_at(at + 26));
        let extra = usize::from(u16_at(at + 28));
        let name_at = at + 30;
        let data_at = name_at + name_len + extra;
        let name = String::from_utf8_lossy(&bytes[name_at..name_at + name_len]).into_owned();
        out.insert(name, bytes[data_at..data_at + size].to_vec());
        at = data_at + size;
    }
    out
}

fn part<'a>(parts: &'a BTreeMap<String, Vec<u8>>, name: &str) -> &'a str {
    std::str::from_utf8(parts.get(name).unwrap_or_else(|| panic!("missing {name}")))
        .unwrap_or_else(|_| panic!("{name} is not UTF-8"))
}

/// Balanced-tag check for the emitted XML parts (declarations, comments and CDATA are not
/// emitted by the deck writer).
fn assert_well_formed(xml: &str) {
    let mut stack: Vec<String> = Vec::new();
    let mut rest = xml;
    while let Some(open) = rest.find('<') {
        rest = &rest[open..];
        let Some(end) = rest.find('>') else {
            panic!("unterminated tag in {xml}");
        };
        let raw = &rest[1..end];
        rest = &rest[end + 1..];
        if raw.starts_with('?') {
            continue;
        }
        if let Some(name) = raw.strip_prefix('/') {
            let open = stack.pop().expect("closing tag without opening tag");
            assert_eq!(open, name.trim(), "mismatched closing tag in {xml}");
        } else {
            let self_closing = raw.ends_with('/');
            let body = if self_closing {
                raw[..raw.len() - 1].trim_end()
            } else {
                raw
            };
            let name = body.split_whitespace().next().expect("tag name");
            if !self_closing {
                stack.push(name.to_owned());
            }
        }
    }
    assert!(stack.is_empty(), "unclosed elements {stack:?} in {xml}");
}

/// The visible `<text>` content of an SVG with wrapped lines joined by spaces, so a bullet that
/// wraps across several `<text>` elements reads as one contiguous string again.
fn svg_text(svg: &str) -> String {
    let mut text = String::new();
    let mut rest = svg;
    while let Some(open) = rest.find("<text ") {
        rest = &rest[open..];
        let content_start = rest.find('>').expect("an SVG text tag closes") + 1;
        rest = &rest[content_start..];
        let close = rest.find("</text>").expect("an SVG text element closes");
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(&rest[..close]);
        rest = &rest[close + "</text>".len()..];
    }
    text
}

/// The `<p:sp>` chunk whose name starts with `label ` (e.g. `Title 2`, `Body 3`).
fn shape<'a>(slide: &'a str, label: &str) -> &'a str {
    let needle = format!("name=\"{label} ");
    slide
        .split("<p:sp>")
        .skip(1)
        .find(|chunk| chunk.contains(needle.as_str()))
        .unwrap_or_else(|| panic!("no {label} shape in {slide}"))
}

fn picture(slide: &str) -> &str {
    let start = slide
        .find("<p:pic>")
        .expect("the image slide carries a picture");
    let end = slide[start..].find("</p:pic>").expect("the picture closes") + start;
    &slide[start..end + "</p:pic>".len()]
}

fn attr<'a>(tag: &'a str, name: &str) -> &'a str {
    let needle = format!("{name}=\"");
    let start = tag
        .find(needle.as_str())
        .unwrap_or_else(|| panic!("no {name} attribute in {tag}"))
        + needle.len();
    let end = tag[start..].find('"').expect("attribute quote closes") + start;
    &tag[start..end]
}

/// The first `<a:xfrm>`'s offset and extent, in EMU.
fn xfrm(xml: &str) -> (i64, i64, i64, i64) {
    let off_start = xml.find("<a:off ").expect("an a:off");
    let off_end = xml[off_start..].find("/>").expect("a:off closes") + off_start;
    let off = &xml[off_start..off_end];
    let ext_start = xml.find("<a:ext ").expect("an a:ext");
    let ext_end = xml[ext_start..].find("/>").expect("a:ext closes") + ext_start;
    let ext = &xml[ext_start..ext_end];
    (
        attr(off, "x").parse().expect("x is an integer"),
        attr(off, "y").parse().expect("y is an integer"),
        attr(ext, "cx").parse().expect("cx is an integer"),
        attr(ext, "cy").parse().expect("cy is an integer"),
    )
}

// @verify=UNBLOCK.4
#[test]
fn themed_render_keeps_text_and_svg_content() {
    let long_words: Vec<String> = (0..40)
        .map(|index| format!("wrap-token-{index:02}"))
        .collect();
    let mut bullets: Vec<String> = (0..10)
        .map(|index| format!("bullet-token-{index:02}"))
        .collect();
    bullets[9] = format!("bullet-token-09 {}", long_words.join(" "));
    let notes: Vec<String> = (0..10)
        .map(|index| format!("note-token-{index:02}"))
        .collect();

    let mut deck = Deck {
        title: "Themed output".to_string(),
        slides: vec![
            Slide::Title {
                title: "Visible theme title".to_string(),
                subtitle: Some("Visible theme subtitle".to_string()),
            },
            Slide::Bullets {
                title: Some("Ten bullets".to_string()),
                bullets: bullets.clone(),
            },
            Slide::Notes {
                title: "Ten notes".to_string(),
                notes: notes.clone(),
            },
        ],
        animation: AnimationMetadata::default(),
    };
    deck.set_theme(Some(theme()));
    validate(&deck, Path::new(".")).expect("the themed deck validates");

    // SVG carries every bullet and note, plus the title text and the theme font family.
    let svgs = conveyor_deck::svg::slides(&deck, &[None, None, None]);
    assert_eq!(svgs.len(), 3);
    assert!(svgs[0].contains("Visible theme title"), "{}", svgs[0]);
    assert!(svgs[0].contains("Visible theme subtitle"), "{}", svgs[0]);
    assert!(svgs[0].contains("font-family=\"Segoe UI\""), "{}", svgs[0]);
    let bullet_text = svg_text(&svgs[1]);
    for bullet in &bullets {
        let start = bullet
            .split_whitespace()
            .next()
            .expect("each bullet has a start token");
        assert!(
            bullet_text.split_whitespace().any(|word| word == start),
            "SVG silently dropped bullet start token {start:?}: {}",
            svgs[1]
        );
        assert!(
            bullet_text.contains(bullet),
            "SVG silently dropped bullet {bullet:?}: {}",
            svgs[1]
        );
    }
    for word in &long_words {
        assert!(
            bullet_text.split_whitespace().any(|token| token == word),
            "SVG wrapping dropped {word}: {}",
            svgs[1]
        );
    }
    assert!(
        svgs[1].matches("<text ").count() > bullets.len() + 1,
        "the long bullet must wrap to extra lines: {}",
        svgs[1]
    );
    for note in &notes {
        assert!(
            svgs[2].contains(note),
            "SVG silently dropped note {note:?}: {}",
            svgs[2]
        );
    }

    // PDF and PNG keep the glyphs even though "Segoe UI" is not the embedded DejaVu Sans: two
    // decks differing only in their title text must produce different pages. If the theme font
    // resolves to nothing, both pages are the same background-only image.
    let pdf = to_pdf(&deck, Path::new(".")).expect("the themed PDF renders");
    let pngs = to_pngs(&deck, Path::new(".")).expect("the themed PNGs render");
    assert!(pdf.starts_with(b"%PDF-"));
    assert_eq!(pdf_pages(&pdf), 3, "one PDF page per slide");
    assert_eq!(pngs.len(), 3);
    for png in &pngs {
        assert!(
            png.starts_with(&[0x89, b'P', b'N', b'G']),
            "each slide is a PNG"
        );
    }

    let mut variant = deck.clone();
    variant.slides[0] = Slide::Title {
        title: "An entirely different heading".to_string(),
        subtitle: Some("And a different subtitle".to_string()),
    };
    let variant_pdf = to_pdf(&variant, Path::new(".")).expect("the variant PDF renders");
    let variant_pngs = to_pngs(&variant, Path::new(".")).expect("the variant PNGs render");
    assert_ne!(
        pdf, variant_pdf,
        "the themed PDF dropped its text glyphs (no fallback face for Segoe UI)"
    );
    assert_ne!(
        pngs[0], variant_pngs[0],
        "the themed PNG dropped its text glyphs (no fallback face for Segoe UI)"
    );
}

fn styled_deck(theme: Option<Theme>) -> Deck {
    let mut deck = Deck {
        title: "Styled".to_string(),
        slides: vec![
            Slide::Title {
                title: "Opening".to_string(),
                subtitle: Some("A subtitle".to_string()),
            },
            Slide::Bullets {
                title: Some("Agenda".to_string()),
                bullets: vec!["First point".to_string(), "Second point".to_string()],
            },
            Slide::Image {
                title: Some("Figure".to_string()),
                image: format!("data:image/png;base64,{PNG_4X2_BASE64}"),
                caption: Some("A caption".to_string()),
            },
            Slide::Notes {
                title: "Speaker notes".to_string(),
                notes: vec!["First note".to_string(), "Second note".to_string()],
            },
        ],
        animation: AnimationMetadata::default(),
    };
    deck.set_theme(theme);
    deck
}

// @verify=UNBLOCK.5
#[test]
fn pptx_styles_roles_and_preserves_image_aspect() {
    for (label, theme) in [("plain", None), ("themed", Some(theme()))] {
        let deck = styled_deck(theme);
        validate(&deck, Path::new(".")).expect("the styled deck validates");
        let package = to_pptx_in(&deck, Path::new(".")).expect("the deck writes");
        let parts = zip_entries(&package);
        for (name, data) in &parts {
            if name.ends_with(".xml") || name.ends_with(".rels") {
                let xml = std::str::from_utf8(data).unwrap_or_else(|_| panic!("{name} UTF-8"));
                assert_well_formed(xml);
                assert!(
                    !xml.contains("<a:rPr lang=\"en-US\" dirty=\"0\"/>"),
                    "{label}: {name} still emits a bare rPr: {xml}"
                );
            }
        }

        // Slide 1: title slide roles — large bold centred title, regular centred subtitle.
        let slide1 = part(&parts, "ppt/slides/slide1.xml");
        let title = shape(slide1, "Title");
        assert!(title.contains("sz=\"5200\""), "{label} title size: {title}");
        assert!(title.contains("b=\"1\""), "{label} title weight: {title}");
        assert!(
            title.contains("algn=\"ctr\""),
            "{label} title align: {title}"
        );
        let subtitle = shape(slide1, "Subtitle");
        assert!(
            subtitle.contains("sz=\"2600\""),
            "{label} subtitle size: {subtitle}"
        );
        assert!(
            subtitle.contains("b=\"0\""),
            "{label} subtitle weight: {subtitle}"
        );
        assert!(
            subtitle.contains("algn=\"ctr\""),
            "{label} subtitle align: {subtitle}"
        );

        // Slide 2: content title and bullet body.
        let slide2 = part(&parts, "ppt/slides/slide2.xml");
        let heading = shape(slide2, "Title");
        assert!(
            heading.contains("sz=\"3800\""),
            "{label} heading size: {heading}"
        );
        assert!(
            heading.contains("b=\"1\""),
            "{label} heading weight: {heading}"
        );
        assert!(
            heading.contains("algn=\"l\""),
            "{label} heading align: {heading}"
        );
        let body = shape(slide2, "Body");
        assert!(body.contains("sz=\"2600\""), "{label} body size: {body}");
        assert!(body.contains("b=\"0\""), "{label} body weight: {body}");
        assert!(body.contains("algn=\"l\""), "{label} body align: {body}");
        assert!(body.contains("buChar"), "{label} body bullets: {body}");

        // Slide 3: image title, caption, and aspect-preserving picture geometry.
        let slide3 = part(&parts, "ppt/slides/slide3.xml");
        let image_title = shape(slide3, "Title");
        assert!(
            image_title.contains("sz=\"3400\""),
            "{label} image title: {image_title}"
        );
        assert!(
            image_title.contains("b=\"1\""),
            "{label} image title weight: {image_title}"
        );
        let caption = shape(slide3, "Caption");
        assert!(
            caption.contains("sz=\"2000\""),
            "{label} caption size: {caption}"
        );
        assert!(
            caption.contains("b=\"0\""),
            "{label} caption weight: {caption}"
        );
        assert!(
            caption.contains("algn=\"ctr\""),
            "{label} caption align: {caption}"
        );

        let pic = picture(slide3);
        let (_, title_y, _, title_cy) = xfrm(image_title);
        let (pic_x, pic_y, pic_cx, pic_cy) = xfrm(pic);
        assert!(
            title_y + title_cy <= pic_y,
            "{label}: the title box ({title_y}+{title_cy}) overlaps the picture at y={pic_y}"
        );
        // The 4×2 fixture is 2:1; the picture extent must keep that aspect, not stretch to the
        // fixed 9144000×4800000 box.
        assert!(
            (pic_cx * 2 - pic_cy * 4).abs() <= 2,
            "{label}: picture extent {pic_cx}×{pic_cy} does not preserve the 4×2 aspect"
        );
        assert!(
            pic_x >= 0 && pic_y >= 0 && pic_x + pic_cx <= 12192000 && pic_y + pic_cy <= 6858000,
            "{label}: the picture lies outside the slide"
        );
        assert!(
            !(pic_cx == 9_144_000 && pic_cy == 4_800_000),
            "{label}: the old stretched fixed geometry survived"
        );

        // Slide 4: notes layout carries role typography on the face and in the notes pane.
        let slide4 = part(&parts, "ppt/slides/slide4.xml");
        let notes_face = shape(slide4, "Notes");
        assert!(
            notes_face.contains("sz=\"2200\""),
            "{label} notes face: {notes_face}"
        );
        assert!(
            notes_face.contains("b=\"0\""),
            "{label} notes face weight: {notes_face}"
        );
        assert!(
            notes_face.contains("algn=\"l\""),
            "{label} notes face align: {notes_face}"
        );
        let notes_part = part(&parts, "ppt/notesSlides/notesSlide1.xml");
        assert!(
            notes_part.contains("sz=\"1400\""),
            "{label} notes pane: {notes_part}"
        );
        assert!(
            notes_part.contains("b=\"0\""),
            "{label} notes pane weight: {notes_part}"
        );
        assert!(
            notes_part.contains("algn=\"l\""),
            "{label} notes pane align: {notes_part}"
        );

        if label == "themed" {
            assert!(
                slide1.contains("<a:latin typeface=\"Segoe UI\"/>"),
                "themed runs carry the theme font: {slide1}"
            );
            assert!(
                slide2.contains("<a:latin typeface=\"Segoe UI\"/>"),
                "themed runs carry the theme font: {slide2}"
            );
            assert!(
                image_title.contains("<a:latin typeface=\"Segoe UI\"/>"),
                "themed runs carry the theme font: {image_title}"
            );
            assert!(
                notes_part.contains("<a:latin typeface=\"Segoe UI\"/>"),
                "themed notes carry the theme font: {notes_part}"
            );
        } else {
            assert!(
                !slide1.contains("<a:latin typeface="),
                "the plain deck keeps its no-themed-font contract: {slide1}"
            );
        }
    }
}

// @verify=G3-DECK-QC
/// GTM G3: `produce.qc` judges a stored deck output (`media.generate_deck` / `produce.deck`
/// `as: "document"`) through its `deck_documents` input, derives slide/page evidence from the
/// stored bytes, and keeps its media-job input working.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn produce_qc_judges_a_stored_deck_document_against_deck_requirements() {
    const PPTX: &str = "application/vnd.openxmlformats-officedocument.presentationml.presentation";
    const PDF: &str = "application/pdf";
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let token = "dev:alice";

    let (status, generated) = running
        .invoke(
            "media.generate_deck",
            token,
            json!({
                "title": "QC deck",
                "slides": [
                    {"layout": "title", "title": "Opening", "subtitle": "Synthetic"},
                    {"layout": "bullets", "title": "Findings", "bullets": ["one", "two"]}
                ]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "media.generate_deck: {generated}");
    let generated_out = generated.get("output").unwrap_or(&generated);
    let document_id = generated_out["document_id"]
        .as_str()
        .expect("the deck document id")
        .to_owned();

    // A three-slide floor fails a two-slide deck with the deck finding naming the document.
    let (status, body) = running
        .invoke(
            "produce.qc",
            token,
            json!({
                "deck_documents": [document_id],
                "deck_requirements": {"min_slides": 3}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "produce.qc deck fail: {body}");
    let out = body.get("output").unwrap_or(&body);
    assert_eq!(out["verdict"], json!("fail"), "{body}");
    assert_eq!(
        out["findings"][0]["code"],
        json!("slides_below_min"),
        "{body}"
    );
    assert_eq!(
        out["findings"][0]["document_id"],
        json!(document_id),
        "{body}"
    );
    assert_eq!(out["findings"][0]["job_id"], Value::Null, "{body}");
    assert_eq!(out["decks"][0]["document_id"], json!(document_id), "{body}");
    assert_eq!(out["decks"][0]["content_type"], json!(PPTX), "{body}");
    assert_eq!(out["decks"][0]["slides"], json!(2), "{body}");
    assert!(
        out["decks"][0]["bytes"].as_u64().expect("bytes") > 0,
        "{body}"
    );
    assert_eq!(
        out["decks"][0]["sha256"].as_str().expect("sha256").len(),
        64,
        "{body}"
    );

    // The same two-slide deck passes a two-slide window.
    let (status, body) = running
        .invoke(
            "produce.qc",
            token,
            json!({
                "deck_documents": [document_id],
                "deck_requirements": {"min_slides": 2, "max_slides": 2}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "produce.qc deck pass: {body}");
    let out = body.get("output").unwrap_or(&body);
    assert_eq!(out["verdict"], json!("pass"), "{body}");
    assert_eq!(out["findings"], json!([]), "{body}");
    assert_eq!(out["decks"][0]["slides"], json!(2), "{body}");

    // The PDF deck output counts its pages too.
    let (status, generated_pdf) = running
        .invoke(
            "media.generate_deck",
            token,
            json!({
                "title": "QC PDF deck",
                "slides": [
                    {"layout": "title", "title": "Opening"},
                    {"layout": "bullets", "title": "Findings", "bullets": ["one"]}
                ],
                "formats": ["pdf"]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "media.generate_deck pdf: {generated_pdf}");
    let pdf_out = generated_pdf.get("output").unwrap_or(&generated_pdf);
    let pdf_document_id = pdf_out["document_id"]
        .as_str()
        .expect("the pdf document id")
        .to_owned();
    let (status, body) = running
        .invoke(
            "produce.qc",
            token,
            json!({
                "deck_documents": [pdf_document_id],
                "deck_requirements": {"min_slides": 2, "max_slides": 2}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "produce.qc pdf: {body}");
    let out = body.get("output").unwrap_or(&body);
    assert_eq!(out["verdict"], json!("pass"), "{body}");
    assert_eq!(out["decks"][0]["content_type"], json!(PDF), "{body}");
    assert_eq!(out["decks"][0]["slides"], json!(2), "{body}");

    // A missing deck document is a 200 fail with evidence_unavailable.
    let (status, body) = running
        .invoke(
            "produce.qc",
            token,
            json!({"deck_documents": [Uuid::now_v7()]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "produce.qc missing deck: {body}");
    let out = body.get("output").unwrap_or(&body);
    assert_eq!(out["verdict"], json!("fail"), "{body}");
    assert_eq!(
        out["findings"][0]["code"],
        json!("evidence_unavailable"),
        "{body}"
    );
    assert!(
        out.get("decks").is_none(),
        "no deck evidence for a missing document: {body}"
    );

    // A stored non-deck document is unsupported_evidence.
    let html_document: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, kind, title, status, object_key, content_hash, meta)
         VALUES ($1, 'document', 'Not a deck', 'active', 'ignored/html', $2,
                 '{\"content_type\":\"text/html\"}'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind("a".repeat(64))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the non-deck document row");
    let (status, body) = running
        .invoke(
            "produce.qc",
            token,
            json!({"deck_documents": [html_document]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "produce.qc non-deck: {body}");
    let out = body.get("output").unwrap_or(&body);
    assert_eq!(out["verdict"], json!("fail"), "{body}");
    assert_eq!(
        out["findings"][0]["code"],
        json!("unsupported_evidence"),
        "{body}"
    );
    assert_eq!(
        out["findings"][0]["document_id"],
        json!(html_document.to_string()),
        "{body}"
    );

    // The input needs at least one job or deck document, and no duplicate deck document.
    let (status, body) = running
        .invoke(
            "produce.qc",
            token,
            json!({"jobs": [], "deck_documents": []}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "produce.qc empty input: {body}");
    let (status, body) = running
        .invoke(
            "produce.qc",
            token,
            json!({"deck_documents": [document_id, document_id]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "produce.qc duplicate deck: {body}");
}
