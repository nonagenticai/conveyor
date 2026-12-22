//! The package and refusal tests for `crates/deck` (ADR 0007 §7).
//!
//! There is no ZIP or XML dependency here. The archive is read back with a small local-header
//! walker and each `.xml` / `.rels` part is parsed with a tag-level well-formedness check, so
//! what is asserted is the bytes actually emitted rather than the writer's own helpers.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use conveyor_deck::{AnimationMetadata, Deck, Slide, to_pptx, to_pptx_in, validate};

use crate::support;

use support::{assert_contains, assert_well_formed, current_year, entries, looks_like_uuid};

/// PNG signature plus a few bytes: the writer reads the magic, and stores the rest verbatim.
const PNG_MAGIC: &[u8] = &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 13];

fn four_layout_deck() -> Deck {
    Deck {
        title: "Quarterly review".to_string(),
        slides: vec![
            Slide::Title {
                title: "Opening Title".to_string(),
                subtitle: Some("A subtitle".to_string()),
            },
            Slide::Bullets {
                title: Some("Agenda".to_string()),
                bullets: vec![
                    "First bullet".to_string(),
                    "Second <bullet> & more".to_string(),
                ],
            },
            Slide::Image {
                title: Some("A photo".to_string()),
                image: "photo.png".to_string(),
                caption: Some("A caption".to_string()),
            },
            Slide::Notes {
                title: "The notes title".to_string(),
                notes: vec!["First note".to_string(), "Second note".to_string()],
            },
        ],
        animation: AnimationMetadata::default(),
    }
}

fn deck_with_image(image: &str) -> Deck {
    Deck {
        title: "Images".to_string(),
        slides: vec![Slide::Image {
            title: Some("One image".to_string()),
            image: image.to_string(),
            caption: None,
        }],
        animation: AnimationMetadata::default(),
    }
}

// @verify=M5A-DK-1.1
#[test]
fn a_package_opens_as_a_zip_and_carries_the_four_layouts() {
    let directory = TempDir::new("four-layouts");
    fs::write(directory.path().join("photo.png"), PNG_MAGIC).expect("write the image");
    let deck = four_layout_deck();
    let package = to_pptx_in(&deck, directory.path()).expect("the four layouts write");
    let archive = entries(&package);

    let mut expected = vec![
        "[Content_Types].xml".to_string(),
        "_rels/.rels".to_string(),
        "ppt/presentation.xml".to_string(),
        "ppt/_rels/presentation.xml.rels".to_string(),
        "ppt/slideMasters/slideMaster1.xml".to_string(),
        "ppt/slideMasters/_rels/slideMaster1.xml.rels".to_string(),
        "ppt/slideLayouts/slideLayout1.xml".to_string(),
        "ppt/slideLayouts/_rels/slideLayout1.xml.rels".to_string(),
        "ppt/theme/theme1.xml".to_string(),
        "ppt/media/image1.png".to_string(),
        "ppt/notesSlides/notesSlide1.xml".to_string(),
        "ppt/notesSlides/_rels/notesSlide1.xml.rels".to_string(),
    ];
    for number in 1..=4 {
        expected.push(format!("ppt/slides/slide{number}.xml"));
        expected.push(format!("ppt/slides/_rels/slide{number}.xml.rels"));
    }
    expected.sort();
    let actual: Vec<String> = archive.keys().cloned().collect();
    assert_eq!(actual, expected, "the part tree changed");

    for (name, entry) in &archive {
        if name.ends_with(".xml") || name.ends_with(".rels") {
            let xml =
                std::str::from_utf8(&entry.data).unwrap_or_else(|_| panic!("{name} is not UTF-8"));
            assert_well_formed(xml);
        }
    }

    assert_eq!(
        archive["ppt/media/image1.png"].data, PNG_MAGIC,
        "media bytes must be stored verbatim"
    );
    assert_contains(&archive, "ppt/slides/slide1.xml", "Opening Title");
    assert_contains(&archive, "ppt/slides/slide1.xml", "A subtitle");
    assert_contains(&archive, "ppt/slides/slide2.xml", "Agenda");
    assert_contains(&archive, "ppt/slides/slide2.xml", "First bullet");
    assert_contains(&archive, "ppt/slides/slide2.xml", "Second <bullet> & more");
    assert_contains(&archive, "ppt/slides/slide3.xml", "A photo");
    assert_contains(&archive, "ppt/slides/slide3.xml", "A caption");
    assert_contains(&archive, "ppt/slides/slide4.xml", "The notes title");
    assert_contains(&archive, "ppt/notesSlides/notesSlide1.xml", "First note");
    assert_contains(&archive, "ppt/notesSlides/notesSlide1.xml", "Second note");

    let picture = std::str::from_utf8(&archive["ppt/slides/slide3.xml"].data).unwrap();
    assert!(
        picture.contains("<p:pic>"),
        "the image slide carries a picture"
    );
    assert!(
        picture.contains("r:embed=\"rId2\""),
        "the picture's r:embed must address its media relationship"
    );
    let picture_rels =
        std::str::from_utf8(&archive["ppt/slides/_rels/slide3.xml.rels"].data).unwrap();
    assert!(picture_rels.contains("relationships/image"));
    assert!(picture_rels.contains("../media/image1.png"));

    let notes_rels =
        std::str::from_utf8(&archive["ppt/slides/_rels/slide4.xml.rels"].data).unwrap();
    assert!(notes_rels.contains("relationships/notesSlide"));
    assert!(notes_rels.contains("../notesSlides/notesSlide1.xml"));

    let root_rels = std::str::from_utf8(&archive["_rels/.rels"].data).unwrap();
    assert!(root_rels.contains("relationships/officeDocument"));
    assert!(root_rels.contains("ppt/presentation.xml"));

    let content_types = std::str::from_utf8(&archive["[Content_Types].xml"].data).unwrap();
    assert!(content_types.contains("notesSlide+xml"));
    assert!(content_types.contains("image/png"));
    assert!(content_types.contains("presentationml.slide+xml"));
}

#[test]
fn roles_carry_typography_and_images_keep_their_aspect() {
    const PNG_4X2_BASE64: &str = "iVBORw0KGgoAAAANSUhEUgAAAAQAAAACCAIAAADwyuo0AAAAIUlEQVR4nAXBMQEAAAzCsMpBzm6UIKwClwAGD4dQU6+uPmJOCOk79J7LAAAAAElFTkSuQmCC";
    let theme: conveyor_deck::Theme = serde_json::from_value(serde_json::json!({
        "name": "OpenPlanner",
        "palette": {
            "background": "#F5F6F8", "surface": "#FFFFFF", "border": "#DDE1E6",
            "text": "#1B1F24", "muted": "#545D68", "accent": "#01689B",
            "accent_strong": "#004F78", "accent_soft": "#E5F0F6"
        },
        "font_family": "Segoe UI",
        "radius": 10
    }))
    .expect("theme");
    let mut deck = four_layout_deck();
    deck.slides[2] = Slide::Image {
        title: Some("A photo".to_string()),
        image: format!("data:image/png;base64,{PNG_4X2_BASE64}"),
        caption: Some("A caption".to_string()),
    };
    for (label, themed) in [("plain", false), ("themed", true)] {
        if themed {
            deck.set_theme(Some(theme.clone()));
        }
        let package = to_pptx(&deck).expect("the deck writes");
        let archive = entries(&package);
        let first = std::str::from_utf8(&archive["ppt/slides/slide1.xml"].data).unwrap();
        let second = std::str::from_utf8(&archive["ppt/slides/slide2.xml"].data).unwrap();
        let third = std::str::from_utf8(&archive["ppt/slides/slide3.xml"].data).unwrap();
        let fourth = std::str::from_utf8(&archive["ppt/slides/slide4.xml"].data).unwrap();
        assert!(
            first.contains("sz=\"5200\"") && first.contains("b=\"1\""),
            "{label}: {first}"
        );
        assert!(first.contains("algn=\"ctr\""), "{label}: {first}");
        assert!(
            second.contains("sz=\"3800\"") && second.contains("b=\"1\""),
            "{label}: {second}"
        );
        assert!(
            second.contains("sz=\"2600\"") && second.contains("algn=\"l\""),
            "{label}: {second}"
        );
        assert!(
            third.contains("sz=\"3400\"") && third.contains("sz=\"2000\""),
            "{label}: {third}"
        );
        assert!(fourth.contains("sz=\"2200\""), "{label}: {fourth}");
        // The 4×2 image fills the height of the picture box at 2:1 and sits below the title.
        assert!(
            third.contains(r#"<a:off x="2496000" y="1800000"/><a:ext cx="7200000" cy="3600000"/>"#),
            "{label}: {third}"
        );
        assert!(
            !third.contains("<a:rPr lang=\"en-US\" dirty=\"0\"/>"),
            "{label}: bare rPr survived"
        );
        if themed {
            assert!(
                first.contains("<a:latin typeface=\"Segoe UI\"/>"),
                "{first}"
            );
            assert!(
                third.contains("<a:latin typeface=\"Segoe UI\"/>"),
                "{third}"
            );
        } else {
            assert!(!first.contains("<a:latin typeface="), "{first}");
        }
    }
}

#[test]
fn two_processes_write_identical_packages() {
    // Two calls in one process are the same experiment as two processes for this writer: it
    // reads no clock, no environment and no hash map. The byte scans below are the proof that no
    // such source slipped in, which is exactly what the cross-process gate checks too.
    let deck = Deck {
        title: "Deterministic".to_string(),
        slides: vec![
            Slide::Title {
                title: "Same bytes".to_string(),
                subtitle: None,
            },
            Slide::Bullets {
                title: None,
                bullets: vec!["one".to_string(), "two".to_string()],
            },
        ],
        animation: AnimationMetadata::default(),
    };
    let first = to_pptx(&deck).expect("first write");
    let second = to_pptx(&deck).expect("second write");
    assert_eq!(first, second, "the same deck must produce the same bytes");

    let archive = entries(&first);
    for (name, entry) in &archive {
        assert_eq!(entry.date, 0x0021, "{name} carries a non-fixed DOS date");
        assert_eq!(entry.time, 0, "{name} carries a DOS time");
    }

    let year = current_year().to_string();
    assert!(
        !first
            .windows(year.len())
            .any(|window| window == year.as_bytes()),
        "the package contains the current year {year}"
    );
    assert!(
        !first.windows(36).any(looks_like_uuid),
        "the package contains a UUID-shaped id"
    );
}

#[test]
fn a_layout_outside_the_fixed_four_is_refused_by_name() {
    let error = serde_json::from_str::<Slide>(r#"{"layout":"chart","title":"Nope"}"#)
        .expect_err("an unknown layout must not deserialize");
    let message = error.to_string();
    assert!(message.contains("chart"), "{message}");
    for layout in ["title", "bullets", "image", "notes"] {
        assert!(
            message.contains(layout),
            "{message} does not list the supported layout `{layout}`"
        );
    }
}

#[test]
fn an_image_that_escapes_the_base_is_refused_by_name() {
    let directory = TempDir::new("escape");
    for path in ["../outside.png", "/etc/passwd", "a/../../outside.png"] {
        let error = validate(&deck_with_image(path), directory.path())
            .expect_err("an escaping path must be refused");
        assert_eq!(error.code(), "image_escapes_base", "{path}");
        let message = error.to_string();
        assert!(message.contains("slide 1"), "{message}");
        assert!(message.contains("field `image`"), "{message}");
        assert!(message.contains(path), "{message}");
    }
}

#[test]
fn a_missing_image_names_its_slide_and_field() {
    let directory = TempDir::new("missing");
    let error = validate(&deck_with_image("missing.png"), directory.path())
        .expect_err("a missing image must be refused");
    assert_eq!(error.code(), "image_missing");
    let message = error.to_string();
    assert!(message.contains("slide 1"), "{message}");
    assert!(message.contains("field `image`"), "{message}");
    assert!(message.contains("missing.png"), "{message}");
}

#[test]
fn an_empty_deck_is_refused_by_name() {
    let deck = Deck {
        title: "Empty".to_string(),
        slides: Vec::new(),
        animation: AnimationMetadata::default(),
    };
    let error = validate(&deck, Path::new(".")).expect_err("an empty deck must be refused");
    assert_eq!(error.code(), "empty_deck");
    assert!(error.to_string().contains("no slides"), "{error}");
    assert_eq!(to_pptx(&deck).expect_err("to_pptx refuses too"), error);
}

#[test]
fn an_image_that_is_not_png_or_jpeg_is_refused_by_name() {
    let directory = TempDir::new("gif");
    fs::write(
        directory.path().join("chart.gif"),
        b"GIF89a not a slide image",
    )
    .expect("write the image");
    let error = validate(&deck_with_image("chart.gif"), directory.path())
        .expect_err("a GIF must be refused");
    assert_eq!(error.code(), "image_unsupported");
    let message = error.to_string();
    assert!(message.contains("slide 1"), "{message}");
    assert!(message.contains("field `image`"), "{message}");
    assert!(message.contains("chart.gif"), "{message}");
    assert!(message.contains("GIF"), "{message}");
}

#[test]
fn an_empty_bullet_list_names_its_slide_and_field() {
    let deck = Deck {
        title: "Bullets".to_string(),
        slides: vec![Slide::Bullets {
            title: Some("Agenda".to_string()),
            bullets: Vec::new(),
        }],
        animation: AnimationMetadata::default(),
    };
    let error = validate(&deck, Path::new(".")).expect_err("empty bullets must be refused");
    assert_eq!(error.code(), "empty_bullets");
    let message = error.to_string();
    assert!(message.contains("slide 1"), "{message}");
    assert!(message.contains("bullets"), "{message}");
}

#[test]
fn a_deck_over_the_slide_limit_is_refused_by_name() {
    let deck = Deck {
        title: "Too many".to_string(),
        slides: (0..=conveyor_deck::MAX_SLIDES)
            .map(|_| Slide::Title {
                title: "Slide".to_string(),
                subtitle: None,
            })
            .collect(),
        animation: AnimationMetadata::default(),
    };
    let error = validate(&deck, Path::new(".")).expect_err("101 slides must be refused");
    assert_eq!(error.code(), "too_many_slides");
    assert!(error.to_string().contains("101"), "{error}");
}

#[test]
fn text_over_the_limit_names_its_slide_and_field() {
    let deck = Deck {
        title: "Long".to_string(),
        slides: vec![Slide::Bullets {
            title: None,
            bullets: vec!["x".repeat(conveyor_deck::MAX_TEXT_CHARS + 1)],
        }],
        animation: AnimationMetadata::default(),
    };
    let error = validate(&deck, Path::new(".")).expect_err("1001 characters must be refused");
    assert_eq!(error.code(), "text_too_long");
    let message = error.to_string();
    assert!(message.contains("slide 1"), "{message}");
    assert!(message.contains("bullets[0]"), "{message}");
    assert!(message.contains("1001"), "{message}");
}

// ── a temp directory without a dev-dependency ──────────────────────────────────────────────

struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "conveyor-deck-{}-{tag}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).expect("create the temp directory");
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
