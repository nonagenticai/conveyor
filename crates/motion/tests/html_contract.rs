//! DECKMOTION.5: the self-contained page and its pure render contract.

use base64::Engine as _;
use conveyor_deck::{AnimationMetadata, Deck, Slide};
use conveyor_motion::{
    MAX_PAGE_CHARS, MotionError, PageImage, PageOptions, plan_deck, slide_page, still_page,
};

fn sample_deck() -> Deck {
    Deck {
        title: "Quarterly review".to_string(),
        slides: vec![
            Slide::Title {
                title: "Opening".to_string(),
                subtitle: Some("Q3".to_string()),
            },
            Slide::Bullets {
                title: Some("Agenda".to_string()),
                bullets: vec!["One".to_string(), "Two".to_string(), "Three".to_string()],
            },
            Slide::Image {
                title: Some("Revenue".to_string()),
                image: "chart.png".to_string(),
                caption: Some("Q3 actuals".to_string()),
            },
            Slide::Notes {
                title: "Close".to_string(),
                notes: vec!["Thank the room".to_string()],
            },
        ],
        animation: AnimationMetadata::default(),
    }
}

fn image_deck() -> Deck {
    Deck {
        title: "Chart".to_string(),
        slides: vec![Slide::Image {
            title: Some("Revenue".to_string()),
            image: "chart.png".to_string(),
            caption: Some("Q3".to_string()),
        }],
        animation: AnimationMetadata::default(),
    }
}

const PNG: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];

// @verify=DECKMOTION.5
#[test]
fn the_page_is_self_contained_and_render_is_a_pure_function_of_t() {
    let deck = sample_deck();
    let plan = plan_deck(&deck, conveyor_motion::Style::Editorial, 7, &[12_000])
        .expect("one default duration");
    let html = slide_page(&deck, 1, None, &plan, &PageOptions::default()).expect("a bullets page");

    assert!(html.starts_with("<!doctype html>"));
    assert!(html.trim_end().ends_with("</html>"));
    assert!(html.contains("window.RENDER_DURATION_MS = 12000;"));
    assert!(html.contains("window.MOTION = Object.freeze({"));
    assert!(html.contains("window.render = function (t_ms) {"));
    assert!(html.contains("\"template\": \"animated_slide\""));
    assert!(html.contains("\"style\": \"editorial\""));
    assert!(html.contains("\"easing\": \"easeOutCubic\""));
    assert!(html.contains(&format!("\"seed\": \"{}\"", plan.seed)));
    assert!(html.contains(&format!(
        "\"plan_hash\": \"{}\"",
        conveyor_motion::plan_hash(&plan)
    )));

    for key in [
        "\"style\"",
        "\"easing\"",
        "\"stagger_ms\"",
        "\"entrance\"",
        "\"exit\"",
        "\"parallax\"",
        "\"glow_drift\"",
        "\"entrance_ms\"",
        "\"hold_ms\"",
        "\"exit_ms\"",
        "\"marks\"",
        "\"template\"",
        "\"duration_ms\"",
        "\"plan_hash\"",
        "\"seed\"",
    ] {
        assert!(html.contains(key), "MOTION is missing {key}");
    }

    // Every easing family is present exactly, with the back overshoot constant.
    assert!(html.contains("function easeOutQuint(t) { return 1 - Math.pow(1 - t, 5); }"));
    assert!(html.contains("function easeOutCubic(t) { return 1 - Math.pow(1 - t, 3); }"));
    assert!(html.contains("function easeOutBack(t) { var c1 = 1.70158;"));
    assert!(html.contains("Math.pow(2, -10 * t)"));
    assert!(html.contains("1.70158"));

    // No network, no external asset, no clock, no randomness, no timer, no CSS animation.
    for banned in [
        "http://",
        "https://",
        "<link",
        "@font-face",
        "url(",
        "Math.random",
        "Date",
        "performance",
        "setTimeout",
        "setInterval",
        "requestAnimationFrame",
        "@keyframes",
        "animation:",
        "transition:",
    ] {
        assert!(!html.contains(banned), "the page carries `{banned}`");
    }
}

#[test]
fn every_layer_carries_the_render_data_attributes() {
    let deck = sample_deck();
    let plan = plan_deck(&deck, conveyor_motion::Style::Editorial, 7, &[12_000]).expect("valid");
    let html = slide_page(&deck, 1, None, &plan, &PageOptions::default()).expect("a bullets page");

    let chunks: Vec<&str> = html.split("<div class=\"layer\"").skip(1).collect();
    // Accent + title + three bullets.
    assert_eq!(chunks.len(), 5);
    for chunk in &chunks {
        let tag = &chunk[..chunk.find('>').expect("a complete opening tag")];
        for attribute in [
            "data-role=",
            "data-mark=",
            "data-dur=",
            "data-effect=",
            "data-exit=",
            "data-depth=",
        ] {
            assert!(tag.contains(attribute), "tag `{tag}` misses {attribute}");
        }
    }

    // The accent is the only layer with depth; every other layer is flat.
    for chunk in &chunks {
        let tag = &chunk[..chunk.find('>').expect("a complete opening tag")];
        if tag.contains("data-role=\"accent\"") {
            assert!(
                tag.contains(&format!(
                    "data-depth=\"{}\"",
                    plan.signature.parallax_permille
                )),
                "the accent layer must carry the signature depth: {tag}"
            );
        } else {
            assert!(
                tag.contains("data-depth=\"0\""),
                "flat layer expected: {tag}"
            );
        }
    }

    // The bullets stagger: marks 0, 129, 258 for the editorial seed.
    assert!(html.contains("data-role=\"bullet\" data-mark=\"129\""));
    assert!(html.contains("data-role=\"bullet\" data-mark=\"258\""));
}

#[test]
fn text_is_escaped_and_the_image_is_a_data_uri() {
    let deck = Deck {
        title: "A & B <C>".to_string(),
        slides: vec![Slide::Bullets {
            title: Some("<script>alert(\"x\")</script>".to_string()),
            bullets: vec![
                "Alice & Bob".to_string(),
                "<img src=x onerror=alert(1)>".to_string(),
            ],
        }],
        animation: AnimationMetadata::default(),
    };
    let plan = plan_deck(&deck, conveyor_motion::Style::Calm, 1, &[5_000]).expect("valid");
    let html = slide_page(&deck, 0, None, &plan, &PageOptions::default()).expect("a bullets page");

    assert!(html.contains("A &amp; B &lt;C&gt;"));
    assert!(html.contains("&lt;script&gt;alert(&quot;x&quot;)&lt;/script&gt;"));
    assert!(!html.contains("<script>alert"));
    assert!(html.contains("Alice &amp; Bob"));
    assert!(html.contains("&lt;img src=x onerror=alert(1)&gt;"));
    assert!(!html.contains("<img src=x"));

    // An image slide's picture is inline: a data URI, never a relative or network URL.
    let deck = image_deck();
    let plan = plan_deck(&deck, conveyor_motion::Style::Calm, 1, &[5_000]).expect("valid");
    let page = slide_page(
        &deck,
        0,
        Some(PageImage {
            media_type: "image/png",
            bytes: &PNG,
        }),
        &plan,
        &PageOptions::default(),
    )
    .expect("an image page");
    let encoded = base64::engine::general_purpose::STANDARD.encode(PNG);
    assert!(page.contains(&format!("src=\"data:image/png;base64,{encoded}\"")));
    assert!(!page.contains("chart.png"));
    assert!(!page.contains("http://") && !page.contains("https://"));
}

#[test]
fn an_image_is_embedded_as_a_data_uri() {
    let deck = image_deck();
    let plan = plan_deck(&deck, conveyor_motion::Style::Calm, 1, &[5_000]).expect("valid");
    let html = slide_page(
        &deck,
        0,
        Some(PageImage {
            media_type: "image/png",
            bytes: &PNG,
        }),
        &plan,
        &PageOptions::default(),
    )
    .expect("an image page");

    let encoded = base64::engine::general_purpose::STANDARD.encode(PNG);
    assert!(html.contains(&format!("src=\"data:image/png;base64,{encoded}\"")));
    assert!(!html.contains("chart.png"));
    assert!(!html.contains("http://"));
    assert!(!html.contains("https://"));

    let jpeg = slide_page(
        &deck,
        0,
        Some(PageImage {
            media_type: "image/jpeg",
            bytes: &PNG,
        }),
        &plan,
        &PageOptions::default(),
    )
    .expect("a jpeg page");
    assert!(jpeg.contains("src=\"data:image/jpeg;base64,"));
}

#[test]
fn a_still_page_is_settled_and_carries_no_script() {
    let deck = image_deck();
    let plan = plan_deck(&deck, conveyor_motion::Style::Punchy, 9, &[5_000]).expect("valid");
    let html = still_page(
        &deck,
        0,
        Some(PageImage {
            media_type: "image/png",
            bytes: &PNG,
        }),
        &plan,
        &PageOptions::default(),
    )
    .expect("a still page");

    assert!(!html.contains("<script"));
    assert!(!html.contains("window.MOTION"));
    assert!(!html.contains("window.render"));
    assert!(html.contains("opacity:1;"));
    let encoded = base64::engine::general_purpose::STANDARD.encode(PNG);
    assert!(html.contains(&format!("src=\"data:image/png;base64,{encoded}\"")));
    assert!(html.contains("data-role=\"picture\""));
    assert!(html.contains("data-role=\"title\""));
}

#[test]
fn the_title_and_notes_layouts_render_their_own_layers() {
    let deck = sample_deck();
    let plan = plan_deck(&deck, conveyor_motion::Style::Calm, 3, &[6_000]).expect("valid");

    let title = slide_page(&deck, 0, None, &plan, &PageOptions::default()).expect("a title page");
    assert!(title.contains("data-role=\"title\""));
    assert!(title.contains("data-role=\"subtitle\""));
    assert!(title.contains("Opening"));
    assert!(title.contains("Q3"));

    let notes = slide_page(&deck, 3, None, &plan, &PageOptions::default()).expect("a notes page");
    assert!(notes.contains("data-role=\"title\""));
    assert!(notes.contains("Close"));
    // The notes layout renders its note paragraphs, not the title alone.
    assert!(notes.contains("data-role=\"note\""));
    assert!(notes.contains("Thank the room"));
}

#[test]
fn the_full_theme_profile_reaches_the_animated_and_still_pages() {
    let mut deck = sample_deck();
    deck.set_theme(Some(conveyor_deck::Theme {
        name: Some("OpenPlanner".to_owned()),
        palette: conveyor_deck::Palette {
            background: "#F5F6F8".to_owned(),
            surface: "#FFFFFF".to_owned(),
            border: "#DDE1E6".to_owned(),
            text: "#1B1F24".to_owned(),
            muted: "#545D68".to_owned(),
            accent: "#01689B".to_owned(),
            accent_strong: "#004F78".to_owned(),
            accent_soft: "#E5F0F6".to_owned(),
            brand: Some("#EE7F01".to_owned()),
            success: Some("#26703A".to_owned()),
            danger: Some("#B42318".to_owned()),
            warning: Some("#8A5300".to_owned()),
        },
        font_family: "Segoe UI".to_owned(),
        radius: 10,
    }));
    let plan = plan_deck(&deck, conveyor_motion::Style::Editorial, 7, &[12_000]).expect("valid");
    for page in [
        slide_page(&deck, 1, None, &plan, &PageOptions::default()).expect("an animated page"),
        still_page(&deck, 1, None, &plan, &PageOptions::default()).expect("a still page"),
    ] {
        for needle in [
            "#F5F6F8",
            "#FFFFFF",
            "#DDE1E6",
            "#1B1F24",
            "#545D68",
            "#01689B",
            "#004F78",
            "#E5F0F6",
            "#EE7F01",
            "#26703A",
            "#B42318",
            "#8A5300",
            "font-family:\"Segoe UI\",sans-serif",
            "border-radius:10px",
            "rgba(1,104,155,0.32)",
        ] {
            assert!(page.contains(needle), "the page misses {needle}: {page}");
        }
    }
}

#[test]
fn deck_animation_reaches_the_plan_and_the_rendered_page() {
    use conveyor_deck::{
        AnimationEntry, AnimationTrigger, Direction, EntranceEffect, ShapeRole, Transition,
        TransitionType,
    };

    let mut deck = sample_deck();
    deck.animation.animations.insert(
        "slide_2".to_owned(),
        vec![AnimationEntry {
            shape: ShapeRole::Body,
            effect: EntranceEffect::Wipe,
            trigger: AnimationTrigger::OnClick,
            duration_ms: 300,
            delay_ms: 50,
            order: 1,
            direction: Some(Direction::Left),
        }],
    );
    deck.animation.transitions.insert(
        "slide_2".to_owned(),
        Transition {
            kind: TransitionType::Fade,
            duration_ms: 500,
            direction: None,
        },
    );
    let plan =
        plan_deck(&deck, conveyor_motion::Style::Calm, 3, &[6_000]).expect("valid animation");
    let animation = plan.slides[1].animation();
    let body = animation.entrances.get("body").expect("body entrance");
    assert_eq!(body.effect, "wipe");
    assert_eq!(body.direction.as_deref(), Some("left"));
    assert_eq!(body.start_ms, 50);
    assert_eq!(body.duration_ms, 300);
    let transition = animation.transition.as_ref().expect("transition");
    assert_eq!(
        (transition.kind.as_str(), transition.duration_ms),
        ("fade", 500)
    );

    let html = slide_page(&deck, 1, None, &plan, &PageOptions::default()).expect("a page");
    assert!(
        html.contains("data-role=\"bullet\" data-mark=\"50\""),
        "{html}"
    );
    assert!(html.contains("data-dur=\"300\""), "{html}");
    assert!(html.contains("data-effect=\"wipe\""), "{html}");
    assert!(html.contains("data-direction=\"left\""), "{html}");
    assert!(
        html.contains("\"transition\": {\"kind\":\"fade\",\"duration_ms\":500}"),
        "{html}"
    );

    let plain = sample_deck();
    let plain_plan = plan_deck(&plain, conveyor_motion::Style::Calm, 3, &[6_000]).expect("valid");
    assert_ne!(
        conveyor_motion::plan_hash(&plan),
        conveyor_motion::plan_hash(&plain_plan),
        "animation changes the plan identity"
    );
}

#[test]
fn identical_inputs_produce_identical_html() {
    let deck = sample_deck();
    let plan = plan_deck(&deck, conveyor_motion::Style::Calm, 12_345, &[12_000]).expect("valid");
    let first = slide_page(&deck, 1, None, &plan, &PageOptions::default()).expect("valid");
    let second = slide_page(&deck, 1, None, &plan, &PageOptions::default()).expect("valid");
    assert_eq!(first, second);

    let other = plan_deck(&deck, conveyor_motion::Style::Punchy, 12_345, &[12_000]).expect("valid");
    let changed = slide_page(&deck, 1, None, &other, &PageOptions::default()).expect("valid");
    assert_ne!(first, changed);
}

#[test]
fn the_page_writer_refuses_mismatched_or_missing_inputs() {
    let deck = sample_deck();
    let plan = plan_deck(&deck, conveyor_motion::Style::Calm, 0, &[5_000]).expect("valid");
    let opts = PageOptions::default();

    assert_eq!(
        slide_page(&deck, 4, None, &plan, &opts),
        Err(MotionError::SlideIndex {
            index: 4,
            slides: 4
        })
    );

    let mut bullets_first = sample_deck();
    bullets_first.slides[0] = Slide::Bullets {
        title: None,
        bullets: vec!["One".to_string()],
    };
    assert_eq!(
        slide_page(&bullets_first, 0, None, &plan, &opts),
        Err(MotionError::PlanMismatch { index: 0 })
    );

    let shorter = Deck {
        title: "Short".to_string(),
        slides: vec![Slide::Title {
            title: "Only".to_string(),
            subtitle: None,
        }],
        animation: AnimationMetadata::default(),
    };
    assert_eq!(
        slide_page(&shorter, 0, None, &plan, &opts),
        Err(MotionError::PlanLength {
            plans: 4,
            slides: 1,
        })
    );

    let image = image_deck();
    let image_plan = plan_deck(&image, conveyor_motion::Style::Calm, 0, &[5_000]).expect("valid");
    assert_eq!(
        slide_page(&image, 0, None, &image_plan, &opts),
        Err(MotionError::MissingImage { index: 0 })
    );
    assert_eq!(
        slide_page(
            &image,
            0,
            Some(PageImage {
                media_type: "image/gif",
                bytes: &PNG,
            }),
            &image_plan,
            &opts,
        ),
        Err(MotionError::UnsupportedImageType {
            media_type: "image/gif".to_string(),
        })
    );
    assert_eq!(
        slide_page(
            &deck,
            0,
            Some(PageImage {
                media_type: "image/png",
                bytes: &PNG,
            }),
            &plan,
            &opts,
        ),
        Err(MotionError::UnexpectedImage { index: 0 })
    );
}

#[test]
fn an_oversized_page_is_refused_instead_of_truncated() {
    let deck = image_deck();
    let plan = plan_deck(&deck, conveyor_motion::Style::Calm, 0, &[5_000]).expect("valid");
    // 3.7 MB base64-encodes to ~4.93 M characters, past the 4.8 M limit.
    let bytes = vec![0u8; 3_700_000];
    let error = slide_page(
        &deck,
        0,
        Some(PageImage {
            media_type: "image/png",
            bytes: &bytes,
        }),
        &plan,
        &PageOptions::default(),
    )
    .expect_err("an oversized page is refused");
    match error {
        MotionError::PageTooLarge { chars, max } => {
            assert_eq!(max, MAX_PAGE_CHARS);
            assert!(chars > max, "chars {chars} vs max {max}");
        }
        other => panic!("expected PageTooLarge, got {other:?}"),
    }
}

#[test]
fn the_sources_use_no_clock_random_environment_or_io() {
    for name in ["plan.rs", "html.rs"] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("src")
            .join(name);
        let source = std::fs::read_to_string(&path).expect("the source is readable");
        for banned in [
            "std::time",
            "SystemTime",
            "Instant",
            "std::env",
            "rand::",
            "std::fs",
            "std::net",
            "chrono",
        ] {
            assert!(
                !source.contains(banned),
                "{name} must stay pure but contains `{banned}`"
            );
        }
    }
}
