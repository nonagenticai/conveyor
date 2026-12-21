//! P2 — one deck model, one layout pass, PDF and PNG from it.
//!
//! What these tests can honestly prove: the page count is the slide count in both formats, every
//! page is produced from the same SVG document, a missing image is refused with its slide and
//! field, and the bytes are deterministic. Text identity across formats is **structural** — both
//! encoders consume the same `slides()` output — and the renderer's own cross-process golden test
//! carries the byte-determinism of `usvg` → PNG/PDF.

use std::path::Path;

use conveyor_deck::{AnimationMetadata, Deck, Slide, to_pdf, to_pngs, validate};

fn deck() -> Deck {
    Deck {
        title: "Quarterly".to_string(),
        slides: vec![
            Slide::Title {
                title: "Quarterly review".to_string(),
                subtitle: Some("Synthetic".to_string()),
            },
            Slide::Bullets {
                title: Some("Findings".to_string()),
                bullets: vec!["one".to_string(), "two".to_string()],
            },
        ],
        animation: AnimationMetadata::default(),
    }
}

/// A count of page objects in the PDF. `svg2pdf` writes each page as an `/Type /Page` object and
/// the page tree as `/Type /Pages`, so the count of `/Type /Page` is exact.
fn page_count(pdf: &[u8]) -> usize {
    let text = String::from_utf8_lossy(pdf);
    text.matches("/Type /Page").count() - text.matches("/Type /Pages").count()
}

// @verify=M5A-DK-1.2
#[test]
fn one_deck_renders_to_pdf_and_png_with_the_same_text() {
    let deck = deck();
    let pdf = to_pdf(&deck, Path::new(".")).expect("the deck renders to PDF");
    let pngs = to_pngs(&deck, Path::new(".")).expect("the deck renders to PNGs");

    assert!(pdf.starts_with(b"%PDF-"), "the PDF header");
    assert!(
        pdf.ends_with(b"%%EOF\n") || pdf.ends_with(b"%%EOF"),
        "the PDF trailer"
    );
    assert_eq!(page_count(&pdf), deck.slides.len(), "one page per slide");
    assert_eq!(pngs.len(), deck.slides.len(), "one PNG per slide");
    for (index, png) in pngs.iter().enumerate() {
        assert!(
            png.starts_with(&[0x89, b'P', b'N', b'G']),
            "slide {index} is a PNG"
        );
        // 960x540 at the renderer's 2x scale rule.
        let width = u32::from_be_bytes([png[16], png[17], png[18], png[19]]);
        let height = u32::from_be_bytes([png[20], png[21], png[22], png[23]]);
        assert_eq!((width, height), (1920, 1080), "slide {index} canvas");
    }
}

#[test]
fn a_missing_image_names_its_slide_and_field() {
    let deck = Deck {
        title: "d".to_string(),
        slides: vec![Slide::Image {
            title: None,
            image: "missing.png".to_string(),
            caption: None,
        }],
        animation: AnimationMetadata::default(),
    };
    let error = to_pdf(&deck, Path::new(".")).expect_err("a missing image is refused");
    let text = error.to_string();
    assert!(text.contains("slide 1"), "{text}");
    assert!(text.contains("image"), "{text}");
    assert!(text.contains("missing.png"), "{text}");
}

#[test]
fn more_than_eight_bullets_and_nine_notes_are_rendered_not_dropped() {
    let bullets: Vec<String> = (0..10).map(|index| format!("bullet-{index}")).collect();
    let notes: Vec<String> = (0..10).map(|index| format!("note-{index}")).collect();
    let deck = Deck {
        title: "Long".to_string(),
        slides: vec![
            Slide::Bullets {
                title: Some("Ten bullets".to_string()),
                bullets,
            },
            Slide::Notes {
                title: "Ten notes".to_string(),
                notes,
            },
        ],
        animation: AnimationMetadata::default(),
    };
    validate(&deck, Path::new(".")).expect("ten bullets and ten notes fit the wrapped layout");
    let svgs = conveyor_deck::svg::slides(&deck, &[None, None]);
    for index in 0..10 {
        assert!(svgs[0].contains(&format!("bullet-{index}")), "{}", svgs[0]);
        assert!(svgs[1].contains(&format!("note-{index}")), "{}", svgs[1]);
    }
    let pdf = to_pdf(&deck, Path::new(".")).expect("the deck renders");
    assert_eq!(page_count(&pdf), 2);
}

#[test]
fn long_text_wraps_and_impossible_content_is_refused() {
    let words: Vec<String> = (0..80).map(|index| format!("token{index:02}")).collect();
    let long = Deck {
        title: "Wrapped".to_string(),
        slides: vec![Slide::Bullets {
            title: None,
            bullets: vec![words.join(" ")],
        }],
        animation: AnimationMetadata::default(),
    };
    validate(&long, Path::new(".")).expect("a long bullet wraps to fit");
    let svgs = conveyor_deck::svg::slides(&long, &[None]);
    assert!(svgs[0].matches("<text ").count() > 1, "{}", svgs[0]);
    for word in &words {
        assert!(svgs[0].contains(word), "wrapping dropped {word}");
    }

    let impossible = Deck {
        title: "Overflow".to_string(),
        slides: vec![Slide::Bullets {
            title: None,
            bullets: (0..400).map(|index| format!("bullet {index}")).collect(),
        }],
        animation: AnimationMetadata::default(),
    };
    let error = validate(&impossible, Path::new(".")).expect_err("400 bullets cannot fit");
    assert_eq!(error.code(), "layout_overflow");
    assert_eq!(
        to_pdf(&impossible, Path::new(".")).unwrap_err().code(),
        "layout_overflow"
    );
}

#[test]
fn rendering_is_deterministic_and_carries_no_timestamp() {
    let deck = deck();
    let first = to_pdf(&deck, Path::new(".")).expect("pdf");
    let second = to_pdf(&deck, Path::new(".")).expect("pdf");
    assert_eq!(first, second, "the same deck renders to the same bytes");

    let text = String::from_utf8_lossy(&first);
    for volatile in ["CreationDate", "ModDate", "/Producer (", "D:20"] {
        assert!(
            !text.contains(volatile),
            "the PDF carries {volatile}, which makes two runs differ"
        );
    }
}
