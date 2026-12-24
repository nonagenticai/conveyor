//! Deck theme tests: the theme profile reaches `ppt/theme/theme1.xml` and the slide runs, and
//! the shared SVG/PDF/PNG layout uses the same palette and font family.
//!
//! The package is read back with the shared stored-ZIP and tag-level XML helpers in
//! `tests/support`, so what is asserted is the bytes the writer emitted.

use crate::support;

use std::path::Path;

use conveyor_deck::{Deck, Theme, to_pdf, to_pngs, to_pptx_in};
use support::{assert_well_formed, entries};

const THEME_HEX: [&str; 12] = [
    "F5F6F8", // background
    "FFFFFF", // surface
    "DDE1E6", // border
    "1B1F24", // text
    "545D68", // muted
    "01689B", // accent
    "004F78", // accent_strong
    "E5F0F6", // accent_soft
    "EE7F01", // brand
    "26703A", // success
    "B42318", // danger
    "8A5300", // warning
];

fn theme_json() -> serde_json::Value {
    serde_json::json!({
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
    })
}

fn theme() -> Theme {
    serde_json::from_value(theme_json()).expect("the documented theme shape deserializes")
}

fn simple_deck(theme: Option<Theme>) -> Deck {
    let mut value = serde_json::json!({
        "title": "Themed",
        "slides": [
            {"layout": "title", "title": "Opening", "subtitle": "A subtitle"},
            {"layout": "bullets", "title": "Agenda", "bullets": ["One", "Two"]}
        ]
    });
    if let Some(theme) = theme {
        value["theme"] = serde_json::to_value(&theme).expect("the theme serialises");
    }
    serde_json::from_value(value).expect("the deck deserializes through the model")
}

fn part<'a>(
    archive: &'a std::collections::BTreeMap<String, support::Entry>,
    name: &str,
) -> &'a str {
    std::str::from_utf8(&archive[name].data).unwrap_or_else(|_| panic!("{name} is not UTF-8"))
}

// @verify=DECK-TH.1.1
#[test]
fn themed_package_carries_the_theme_palette_and_fonts() {
    let deck = simple_deck(Some(theme()));
    // The deck model round-trips its top-level theme member.
    let value = serde_json::to_value(&deck).expect("the deck serialises");
    assert_eq!(value["theme"]["palette"]["accent"], "#01689B");
    assert!(!value.as_object().expect("object").contains_key("animation"));

    let package = to_pptx_in(&deck, Path::new(".")).expect("the themed deck writes");
    let archive = entries(&package);
    for (name, entry) in &archive {
        if name.ends_with(".xml") || name.ends_with(".rels") {
            let xml = std::str::from_utf8(&entry.data).unwrap_or_else(|_| panic!("{name} UTF-8"));
            assert_well_formed(xml);
        }
    }

    let theme_xml = part(&archive, "ppt/theme/theme1.xml");
    assert!(theme_xml.contains("<a:clrScheme"), "{theme_xml}");
    assert!(theme_xml.contains("<a:fontScheme"), "{theme_xml}");
    assert!(theme_xml.contains("typeface=\"Segoe UI\""), "{theme_xml}");
    for hex in THEME_HEX {
        assert!(
            theme_xml.contains(&format!("val=\"{hex}\"")),
            "theme1.xml is missing palette colour {hex}: {theme_xml}"
        );
    }

    let first = part(&archive, "ppt/slides/slide1.xml");
    assert!(
        first.contains("<a:latin typeface=\"Segoe UI\"/>"),
        "{first}"
    );
    assert!(
        first.contains("<a:solidFill><a:srgbClr val=\"1B1F24\"/></a:solidFill>"),
        "the title run carries the theme's text colour: {first}"
    );
    assert!(
        first.contains("<a:solidFill><a:srgbClr val=\"545D68\"/></a:solidFill>"),
        "the subtitle run carries the theme's muted colour: {first}"
    );
    assert!(
        first.contains("<a:prstGeom prst=\"roundRect\">"),
        "the themed shape uses the radius: {first}"
    );
    assert!(
        first.contains("<a:srgbClr val=\"FFFFFF\"/>"),
        "the themed shape has the surface fill: {first}"
    );
    assert!(
        first.contains("<a:srgbClr val=\"DDE1E6\"/>"),
        "the themed shape has the border line: {first}"
    );

    let second = part(&archive, "ppt/slides/slide2.xml");
    assert!(
        second.contains("<a:buClr><a:srgbClr val=\"01689B\"/></a:buClr>"),
        "the bullet marker uses the theme accent: {second}"
    );
    assert!(
        second.contains("<a:latin typeface=\"Segoe UI\"/>"),
        "bullet runs carry the theme font: {second}"
    );
    assert!(
        second.contains("<a:solidFill><a:srgbClr val=\"1B1F24\"/></a:solidFill>"),
        "bullet runs carry the theme text colour: {second}"
    );
}

// @verify=DECK-TH.1.2
#[test]
fn themed_pdf_and_png_use_the_theme_tokens() {
    let themed = simple_deck(Some(theme()));
    let plain = simple_deck(None);

    let themed_svg = conveyor_deck::svg::slides(&themed, &[None, None]);
    let plain_svg = conveyor_deck::svg::slides(&plain, &[None, None]);
    assert!(
        themed_svg[0].contains("fill=\"#F5F6F8\""),
        "the themed page background: {}",
        themed_svg[0]
    );
    assert!(
        themed_svg[0].contains("font-family=\"Segoe UI\""),
        "the themed font family: {}",
        themed_svg[0]
    );
    assert!(
        themed_svg[0].contains("fill=\"#1B1F24\""),
        "the themed title colour: {}",
        themed_svg[0]
    );
    assert!(
        themed_svg[0].contains("fill=\"#545D68\""),
        "the themed subtitle colour: {}",
        themed_svg[0]
    );
    assert!(
        themed_svg[1].contains("fill=\"#01689B\""),
        "the themed bullet dot uses the accent: {}",
        themed_svg[1]
    );
    assert!(
        plain_svg[0].contains("fill=\"#ffffff\""),
        "the unthemed background is unchanged: {}",
        plain_svg[0]
    );
    assert!(
        plain_svg[0].contains("font-family=\"DejaVu Sans\""),
        "the unthemed font is unchanged: {}",
        plain_svg[0]
    );

    let themed_pdf = to_pdf(&themed, Path::new(".")).expect("themed PDF");
    let plain_pdf = to_pdf(&plain, Path::new(".")).expect("plain PDF");
    assert!(themed_pdf.starts_with(b"%PDF-"));
    assert_ne!(
        themed_pdf, plain_pdf,
        "PDF must be rendered from the themed SVG layout"
    );

    let themed_pngs = to_pngs(&themed, Path::new(".")).expect("themed PNGs");
    let plain_pngs = to_pngs(&plain, Path::new(".")).expect("plain PNGs");
    assert_eq!(themed_pngs.len(), 2);
    assert_eq!(plain_pngs.len(), 2);
    for (index, (themed_png, plain_png)) in themed_pngs.iter().zip(&plain_pngs).enumerate() {
        assert!(themed_png.starts_with(&[0x89, b'P', b'N', b'G']));
        assert_ne!(
            themed_png, plain_png,
            "slide {index}'s themed PNG must differ from the unthemed PNG"
        );
    }
}

/// A themed deck whose only difference from another is its title text. If the renderer drops
/// glyphs for an unregistered theme font, both render to the same background-only image bytes.
fn themed_deck_titled(title: &str) -> Deck {
    serde_json::from_value(serde_json::json!({
        "title": "Themed",
        "theme": theme_json(),
        "slides": [{"layout": "title", "title": title, "subtitle": "A subtitle"}]
    }))
    .expect("the themed title deck deserializes")
}

#[test]
fn themed_render_keeps_glyphs_for_a_non_dejavu_font_family() {
    let first = themed_deck_titled("Visible heading");
    let second = themed_deck_titled("Completely different");
    assert!(
        first.theme().expect("theme").font_family != "DejaVu Sans",
        "the test must exercise a non-DejaVu theme family"
    );

    let first_png = to_pngs(&first, Path::new(".")).expect("themed png");
    let second_png = to_pngs(&second, Path::new(".")).expect("themed png");
    assert_ne!(
        first_png[0], second_png[0],
        "the themed PNG dropped the title glyphs instead of using the fallback face"
    );

    let first_pdf = to_pdf(&first, Path::new(".")).expect("themed pdf");
    let second_pdf = to_pdf(&second, Path::new(".")).expect("themed pdf");
    assert_ne!(
        first_pdf, second_pdf,
        "the themed PDF dropped the title glyphs instead of using the fallback face"
    );
}

#[test]
fn an_incomplete_theme_is_refused_by_field_and_absent_theme_keeps_plain_bytes() {
    fn parse_theme(value: serde_json::Value) -> Theme {
        serde_json::from_value::<Theme>(value).expect("the theme profile deserializes")
    }
    let mut incomplete = theme_json();
    incomplete["palette"]
        .as_object_mut()
        .expect("object")
        .remove("text");
    let mut deck = simple_deck(None);
    deck.set_theme(Some(parse_theme(incomplete)));
    let error = conveyor_deck::validate(&deck, Path::new("."))
        .expect_err("a theme missing a required role is refused");
    assert_eq!(error.code(), "invalid_theme");
    assert!(error.to_string().contains("palette.text"), "{error}");

    let plain = simple_deck(None);
    let first = to_pptx_in(&plain, Path::new(".")).expect("plain write");
    let second = to_pptx_in(&plain, Path::new(".")).expect("plain write");
    assert_eq!(first, second);
    let archive = entries(&first);
    let theme_xml = part(&archive, "ppt/theme/theme1.xml");
    assert!(
        theme_xml.contains("name=\"Conveyor\""),
        "an unthemed deck keeps the conveyor theme: {theme_xml}"
    );
    let slide = part(&archive, "ppt/slides/slide1.xml");
    assert!(
        !slide.contains("<a:latin typeface="),
        "an unthemed slide carries no themed run font: {slide}"
    );
    assert!(
        !part(&archive, "ppt/slideMasters/slideMaster1.xml").contains("<p:bg>"),
        "an unthemed master keeps its bytes"
    );
}
