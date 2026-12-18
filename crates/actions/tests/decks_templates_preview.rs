//! #2346 — the deck toolkit's catalogue and preview actions: `decks.templates` and
//! `decks.slide_preview` (which also stores a slide in document mode).
//!
//! Both handlers are pure reads over the deck model, so these tests call the handler bodies
//! directly (the same path `decks.render`'s unit tests take) with no database and no invocation
//! transaction. They pin the catalogue's four layouts and their examples, that each example is a
//! real [`conveyor_deck::Slide`] that serialises back through the tag, and that a single slide
//! renders to a PNG while an out-of-range index is a typed `slide_index` refusal.

use base64::Engine as _;
use conveyor_actions::deck::{
    DeckDestination, DeckSlidePreviewIn, ThemeDocument, ThemeInput, deck_templates, slide_preview,
};
use conveyor_deck::{AnimationMetadata, Deck, Slide};

/// Two slides that need no image file on disk: a title card and a bullets card.
fn deck() -> Deck {
    Deck {
        title: "Preview".to_owned(),
        slides: vec![
            Slide::Title {
                title: "Opening".to_owned(),
                subtitle: Some("Synthetic".to_owned()),
            },
            Slide::Bullets {
                title: Some("Findings".to_owned()),
                bullets: vec!["one".to_owned(), "two".to_owned()],
            },
        ],
        animation: AnimationMetadata::default(),
    }
}

/// @verify=DECKTPL.1
#[test]
fn templates_four_layouts() {
    let out = deck_templates();
    assert_eq!(out.count, 4, "the v1 set is four layouts");
    assert_eq!(out.layouts.len(), 4);

    let names: Vec<&str> = out.layouts.iter().map(|t| t.layout.as_str()).collect();
    assert_eq!(
        names,
        ["title", "bullets", "image", "notes"],
        "catalogue order"
    );

    let by_layout = |name: &str| {
        out.layouts
            .iter()
            .find(|t| t.layout == name)
            .unwrap_or_else(|| panic!("missing layout {name}"))
    };

    assert_eq!(by_layout("title").required, ["title"]);
    assert_eq!(by_layout("title").optional, ["subtitle"]);
    assert_eq!(by_layout("bullets").required, ["bullets"]);
    assert_eq!(by_layout("bullets").optional, ["title"]);
    assert_eq!(by_layout("image").required, ["image"]);
    assert_eq!(by_layout("image").optional, ["title", "caption"]);
    assert_eq!(by_layout("notes").required, ["title", "notes"]);
    assert!(by_layout("notes").optional.is_empty());
}

/// @verify=DECKTPL.2
#[test]
fn templates_examples_parse() {
    for template in deck_templates().layouts {
        // The example is a model value; written to JSON and read back through the same tagged
        // enum, it must survive unchanged and carry the layout name the catalogue declared.
        let value = serde_json::to_value(&template.example).expect("the example serialises");
        assert_eq!(
            value["layout"].as_str(),
            Some(template.layout.as_str()),
            "the example carries its layout tag"
        );
        let parsed: Slide =
            serde_json::from_value(value).expect("the example parses back through the enum");
        assert_eq!(parsed, template.example, "round-trip is lossless");
    }
}

/// @verify=DECKPREV.1
#[test]
fn preview_renders_png() {
    let input = DeckSlidePreviewIn {
        deck: deck(),
        slide_index: 2,
        base: ".".to_owned(),
        theme: None,
        destination: DeckDestination::Inline,
    };
    let out = slide_preview(&input).expect("the second slide renders");

    assert_eq!(out.format, "png");
    assert_eq!(out.media_type, "image/png");
    assert_eq!(out.slide_index, 2, "the response echoes the 1-based slide");

    let png = base64::engine::general_purpose::STANDARD
        .decode(&out.base64)
        .expect("the preview is base64");
    assert_eq!(png.len() as u64, out.bytes, "the reported length");
    assert_eq!(
        conveyor_actions::spec::sha256_hex(&png),
        out.sha256,
        "the reported hash"
    );
    assert!(
        png.starts_with(&[0x89, b'P', b'N', b'G']),
        "the preview is a PNG"
    );
}

/// @verify=DECKPREV.2
#[test]
fn preview_rejects_range() {
    for index in [0, 3] {
        let input = DeckSlidePreviewIn {
            deck: deck(),
            slide_index: index,
            base: ".".to_owned(),
            theme: None,
            destination: DeckDestination::Inline,
        };
        let error = slide_preview(&input).expect_err("an out-of-range index is refused");
        assert_eq!(error.status, 422, "slide_index {index}");
        assert_eq!(error.errors[0].field, "slide_index", "slide_index {index}");
        assert_eq!(error.errors[0].code, "out_of_range", "slide_index {index}");
    }
}

fn preview_theme() -> serde_json::Value {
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

#[test]
fn preview_applies_inline_theme_and_refuses_unknown_names() {
    let plain = slide_preview(&DeckSlidePreviewIn {
        deck: deck(),
        slide_index: 1,
        base: ".".to_owned(),
        theme: None,
        destination: DeckDestination::Inline,
    })
    .expect("the plain preview renders");

    let theme: conveyor_deck::Theme =
        serde_json::from_value(preview_theme()).expect("the theme profile parses");
    let themed = slide_preview(&DeckSlidePreviewIn {
        deck: deck(),
        slide_index: 1,
        base: ".".to_owned(),
        theme: Some(ThemeInput::Inline(theme)),
        destination: DeckDestination::Inline,
    })
    .expect("the themed preview renders");
    assert_ne!(
        plain.sha256, themed.sha256,
        "an inline theme must change the rendered PNG"
    );

    let unknown = slide_preview(&DeckSlidePreviewIn {
        deck: deck(),
        slide_index: 1,
        base: ".".to_owned(),
        theme: Some(ThemeInput::Named("midnight".to_owned())),
        destination: DeckDestination::Inline,
    })
    .expect_err("an unknown theme name is refused");
    assert_eq!(unknown.status, 422);
    assert_eq!(unknown.errors[0].field, "theme");
    assert_eq!(unknown.errors[0].code, "unsupported");

    let stored = slide_preview(&DeckSlidePreviewIn {
        deck: deck(),
        slide_index: 1,
        base: ".".to_owned(),
        theme: Some(ThemeInput::Document(ThemeDocument {
            document_id: uuid::Uuid::nil(),
        })),
        destination: DeckDestination::Inline,
    })
    .expect_err("a stored theme needs the invocation path");
    assert_eq!(stored.status, 422);
    assert_eq!(stored.errors[0].field, "theme");
    assert_eq!(stored.errors[0].code, "unsupported");

    let document = slide_preview(&DeckSlidePreviewIn {
        deck: deck(),
        slide_index: 1,
        base: ".".to_owned(),
        theme: None,
        destination: DeckDestination::Document,
    })
    .expect_err("document output needs the invocation path");
    assert_eq!(document.status, 422);
    assert_eq!(document.errors[0].field, "as");
    assert_eq!(document.errors[0].code, "unsupported");
}
