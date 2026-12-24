//! DS1–DS2: the animation model, its typed refusals and the deterministic OOXML it writes.
//!
//! The package is read back with the shared helper in `tests/support`, not with the writer's own
//! helpers, so what is asserted is the bytes the writer emitted.

use crate::support;

use std::collections::BTreeMap;
use std::path::Path;

use conveyor_deck::{
    AnimationEntry, AnimationMetadata, AnimationTrigger, Deck, DeckError, Direction,
    EntranceEffect, ShapeRole, Slide, Transition, TransitionType, to_pptx, validate,
};
use support::{assert_well_formed, current_year, entries, looks_like_uuid};

/// FNV-1a of the plain deck's whole package. It is the determinism gate: the same deck must keep
/// writing the same bytes. The pin moved once, for #3059 P3, when role typography (`sz`, `b`,
/// `algn`) and `normAutofit` were added to plain-deck text shapes.
const PLAIN_PPTX_FNV: u64 = 0x89fc_7576_f983_0d0c;
/// The plain package's byte length with role typography.
const PLAIN_PPTX_LEN: usize = 12616;

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn plain_deck() -> Deck {
    Deck {
        title: "Quarterly review".to_string(),
        slides: vec![
            Slide::Title {
                title: "Opening".to_string(),
                subtitle: Some("Q3".to_string()),
            },
            Slide::Bullets {
                title: Some("Agenda".to_string()),
                bullets: vec!["One".to_string(), "Two".to_string()],
            },
        ],
        animation: AnimationMetadata::default(),
    }
}

fn animated_deck() -> Deck {
    let mut deck = plain_deck();
    deck.title = "Animated".to_string();
    deck.animation.transitions.insert(
        AnimationMetadata::slide_key(1),
        Transition {
            kind: TransitionType::Cut,
            duration_ms: 0,
            direction: None,
        },
    );
    deck.animation.transitions.insert(
        AnimationMetadata::slide_key(2),
        Transition {
            kind: TransitionType::Wipe,
            duration_ms: 750,
            direction: Some(Direction::Left),
        },
    );
    deck.animation.animations.insert(
        AnimationMetadata::slide_key(2),
        vec![
            AnimationEntry {
                shape: ShapeRole::Body,
                effect: EntranceEffect::Fade,
                trigger: AnimationTrigger::OnClick,
                duration_ms: 500,
                delay_ms: 0,
                order: 1,
                direction: None,
            },
            AnimationEntry {
                shape: ShapeRole::Title,
                effect: EntranceEffect::Rise,
                trigger: AnimationTrigger::AfterPrevious,
                duration_ms: 750,
                delay_ms: 250,
                order: 2,
                direction: None,
            },
        ],
    );
    deck
}

fn part<'a>(archive: &'a BTreeMap<String, support::Entry>, name: &str) -> &'a str {
    std::str::from_utf8(&archive[name].data).unwrap_or_else(|_| panic!("{name} is not UTF-8"))
}

// @verify=DECKMOTION.1
#[test]
fn an_animated_deck_round_trips_and_a_plain_deck_is_unchanged() {
    // A deck written before the member existed deserializes, and serializes without it.
    let json = serde_json::to_string(&plain_deck()).expect("serialize the plain deck");
    assert!(!json.contains("animation"), "{json}");
    let from_json: Deck = serde_json::from_str(&json).expect("deserialize the plain deck");
    assert_eq!(from_json, plain_deck());

    // The whole package, not only the slide part, is byte-identical to the base commit's writer.
    let package = to_pptx(&plain_deck()).expect("write the plain deck");
    assert_eq!(
        package.len(),
        PLAIN_PPTX_LEN,
        "the plain package changed size"
    );
    assert_eq!(
        fnv1a(&package),
        PLAIN_PPTX_FNV,
        "the plain package's bytes changed"
    );
    let archive = entries(&package);
    for (name, entry) in &archive {
        if name.ends_with(".xml") {
            let xml = std::str::from_utf8(&entry.data).expect("XML parts are UTF-8");
            assert!(
                !xml.contains("<p:transition"),
                "{name} carries a transition"
            );
            assert!(!xml.contains("<p:timing"), "{name} carries a timing tree");
        }
    }

    // The animated deck keeps its metadata through JSON, in the documented field names.
    let animated = animated_deck();
    let json = serde_json::to_string(&animated).expect("serialize the animated deck");
    assert!(json.contains("\"animation\""), "{json}");
    assert!(json.contains("\"slide_2\""), "{json}");
    assert!(json.contains("\"type\":\"fade\""), "{json}");
    assert!(json.contains("\"trigger\":\"after_previous\""), "{json}");
    let back: Deck = serde_json::from_str(&json).expect("deserialize the animated deck");
    assert_eq!(back, animated);
    assert_eq!(back.animations_for(2).len(), 2);
    assert_eq!(
        back.transition_for(2).map(|transition| transition.kind),
        Some(TransitionType::Wipe)
    );
    assert!(back.animations_for(1).is_empty());
    assert!(back.transition_for(1).is_some(), "the cut is on slide 1");

    // The canonical key helpers and the canonical role ids.
    assert_eq!(AnimationMetadata::slide_key(12), "slide_12");
    assert_eq!(AnimationMetadata::parse_slide_key("slide_12"), Some(12));
    for bad in [
        "slide_0",
        "slide_01",
        "slide_",
        "slide_one",
        "Slide_1",
        "slide_2x",
        "2",
    ] {
        assert_eq!(AnimationMetadata::parse_slide_key(bad), None, "{bad}");
    }
    assert!(AnimationMetadata::default().is_empty());
    assert!(!animated.animation.is_empty());

    let title_only = Slide::Title {
        title: "T".to_string(),
        subtitle: None,
    };
    assert_eq!(
        title_only.shape_roles(),
        vec![ShapeRole::Title, ShapeRole::Subtitle]
    );
    assert!(title_only.has_shape(ShapeRole::Title));
    assert!(!title_only.has_shape(ShapeRole::Subtitle));
    assert_eq!(conveyor_deck::shape_id(ShapeRole::Title), 2);
    assert_eq!(conveyor_deck::shape_id(ShapeRole::Subtitle), 3);
    assert_eq!(conveyor_deck::shape_id(ShapeRole::Body), 3);
    assert_eq!(conveyor_deck::shape_id(ShapeRole::Picture), 3);
    assert_eq!(conveyor_deck::shape_id(ShapeRole::Caption), 4);

    // The stated caps are the model's.
    assert_eq!(conveyor_deck::MAX_ANIMATIONS_PER_SLIDE, 32);
    assert_eq!(conveyor_deck::MAX_ANIMATION_DURATION_MS, 60_000);
    assert_eq!(conveyor_deck::MAX_ANIMATION_TIMELINE_MS, 60_000);
    assert_eq!(conveyor_deck::MAX_TRANSITION_DURATION_MS, 5_000);
}

// ── the refusals ────────────────────────────────────────────────────────────────────────────

fn base_deck() -> Deck {
    Deck {
        title: "Refusals".to_string(),
        slides: vec![
            Slide::Title {
                title: "Opening".to_string(),
                subtitle: Some("Q3".to_string()),
            },
            Slide::Bullets {
                title: Some("Agenda".to_string()),
                bullets: vec!["One".to_string()],
            },
        ],
        animation: AnimationMetadata::default(),
    }
}

/// A valid entry: slide 2's body, on click, 500 ms, no delay, first.
fn entry(shape: ShapeRole, effect: EntranceEffect) -> AnimationEntry {
    AnimationEntry {
        shape,
        effect,
        trigger: AnimationTrigger::OnClick,
        duration_ms: 500,
        delay_ms: 0,
        order: 1,
        direction: None,
    }
}

fn with_animations(key: &str, entries: Vec<AnimationEntry>) -> Deck {
    let mut deck = base_deck();
    deck.animation.animations.insert(key.to_string(), entries);
    deck
}

fn with_transition(key: &str, transition: Transition) -> Deck {
    let mut deck = base_deck();
    deck.animation
        .transitions
        .insert(key.to_string(), transition);
    deck
}

fn refusal(deck: &Deck) -> DeckError {
    validate(deck, Path::new(".")).expect_err("the animation must be refused")
}

#[test]
fn refusals_are_typed() {
    // An unknown or canonically illegal key, in either map.
    for key in [
        "slide_3",
        "slide_0",
        "slide_01",
        "slide_one",
        "Slide_1",
        "2",
    ] {
        let error = refusal(&with_animations(
            key,
            vec![entry(ShapeRole::Body, EntranceEffect::Fade)],
        ));
        assert!(
            matches!(error, DeckError::AnimationSlideKey { .. }),
            "{key}: {error:?}"
        );
        assert_eq!(error.code(), "animation_slide_key", "{key}");
    }
    let error = refusal(&with_transition(
        "slide_3",
        Transition {
            kind: TransitionType::Cut,
            duration_ms: 0,
            direction: None,
        },
    ));
    assert!(
        matches!(error, DeckError::AnimationSlideKey { .. }),
        "{error:?}"
    );

    // More than 32 entries on one slide.
    let many: Vec<AnimationEntry> = (1..=33)
        .map(|order| AnimationEntry {
            trigger: if order == 1 {
                AnimationTrigger::OnClick
            } else {
                AnimationTrigger::WithPrevious
            },
            order: u16::try_from(order).expect("small"),
            ..entry(ShapeRole::Body, EntranceEffect::Fade)
        })
        .collect();
    let error = refusal(&with_animations("slide_2", many));
    assert!(
        matches!(
            error,
            DeckError::AnimationTooMany {
                slide: 2,
                count: 33
            }
        ),
        "{error:?}"
    );
    assert_eq!(error.code(), "animation_too_many");

    // A role the layout does not carry.
    let error = refusal(&with_animations(
        "slide_1",
        vec![entry(ShapeRole::Body, EntranceEffect::Fade)],
    ));
    assert!(
        matches!(
            error,
            DeckError::AnimationRoleNotCarried {
                slide: 1,
                role: ShapeRole::Body
            }
        ),
        "{error:?}"
    );
    assert_eq!(error.code(), "animation_role_not_carried");

    // A role the layout carries but this slide does not: a null subtitle, a null bullet title,
    // and a null image caption.
    let mut absent = with_animations(
        "slide_1",
        vec![entry(ShapeRole::Subtitle, EntranceEffect::Fade)],
    );
    if let Slide::Title { subtitle, .. } = &mut absent.slides[0] {
        *subtitle = None;
    }
    let error = refusal(&absent);
    assert!(
        matches!(
            error,
            DeckError::AnimationRoleAbsent {
                slide: 1,
                role: ShapeRole::Subtitle
            }
        ),
        "{error:?}"
    );
    assert_eq!(error.code(), "animation_role_absent");

    let mut absent = with_animations(
        "slide_2",
        vec![entry(ShapeRole::Title, EntranceEffect::Fade)],
    );
    if let Slide::Bullets { title, .. } = &mut absent.slides[1] {
        *title = None;
    }
    let error = refusal(&absent);
    assert!(
        matches!(
            error,
            DeckError::AnimationRoleAbsent {
                slide: 2,
                role: ShapeRole::Title
            }
        ),
        "{error:?}"
    );

    let mut captionless = Deck {
        title: "Image".to_string(),
        slides: vec![Slide::Image {
            title: None,
            image: "missing.png".to_string(),
            caption: None,
        }],
        animation: AnimationMetadata::default(),
    };
    captionless.animation.animations.insert(
        AnimationMetadata::slide_key(1),
        vec![entry(ShapeRole::Caption, EntranceEffect::Fade)],
    );
    let error = refusal(&captionless);
    assert!(
        matches!(
            error,
            DeckError::AnimationRoleAbsent {
                slide: 1,
                role: ShapeRole::Caption
            }
        ),
        "{error:?}"
    );

    // Order must strictly increase in array order.
    for (first, second) in [(2_u16, 2_u16), (2, 1)] {
        let error = refusal(&with_animations(
            "slide_2",
            vec![
                AnimationEntry {
                    order: first,
                    ..entry(ShapeRole::Body, EntranceEffect::Fade)
                },
                AnimationEntry {
                    trigger: AnimationTrigger::WithPrevious,
                    order: second,
                    ..entry(ShapeRole::Title, EntranceEffect::Fade)
                },
            ],
        ));
        assert!(
            matches!(error, DeckError::AnimationOrder { slide: 2, .. }),
            "{first} then {second}: {error:?}"
        );
        assert_eq!(error.code(), "animation_order");
    }

    // The first entry must be an on-click entry.
    for trigger in [
        AnimationTrigger::WithPrevious,
        AnimationTrigger::AfterPrevious,
    ] {
        let error = refusal(&with_animations(
            "slide_2",
            vec![AnimationEntry {
                trigger,
                ..entry(ShapeRole::Body, EntranceEffect::Fade)
            }],
        ));
        assert!(
            matches!(
                error,
                DeckError::AnimationFirstTrigger {
                    slide: 2,
                    trigger: _
                }
            ),
            "{trigger:?}: {error:?}"
        );
        assert_eq!(error.code(), "animation_first_trigger");
    }

    // Duration must be positive and no more than 60 000 ms.
    for duration_ms in [0, conveyor_deck::MAX_ANIMATION_DURATION_MS + 1] {
        let error = refusal(&with_animations(
            "slide_2",
            vec![AnimationEntry {
                duration_ms,
                ..entry(ShapeRole::Body, EntranceEffect::Fade)
            }],
        ));
        assert!(
            matches!(
                error,
                DeckError::AnimationDuration {
                    slide: 2,
                    shape: _,
                    duration_ms: _
                }
            ),
            "{duration_ms}: {error:?}"
        );
        assert_eq!(error.code(), "animation_duration");
    }

    // The cumulative timeline inside one click group is capped at 60 000 ms.
    let late_click = AnimationEntry {
        delay_ms: conveyor_deck::MAX_ANIMATION_TIMELINE_MS,
        ..entry(ShapeRole::Body, EntranceEffect::Fade)
    };
    let late_after = AnimationEntry {
        trigger: AnimationTrigger::AfterPrevious,
        delay_ms: conveyor_deck::MAX_ANIMATION_TIMELINE_MS,
        order: 2,
        ..entry(ShapeRole::Title, EntranceEffect::Fade)
    };
    let late_with = AnimationEntry {
        trigger: AnimationTrigger::WithPrevious,
        delay_ms: conveyor_deck::MAX_ANIMATION_TIMELINE_MS,
        order: 2,
        ..entry(ShapeRole::Title, EntranceEffect::Fade)
    };
    for entries in [
        vec![late_click.clone()],
        vec![entry(ShapeRole::Body, EntranceEffect::Fade), late_after],
        vec![entry(ShapeRole::Body, EntranceEffect::Fade), late_with],
    ] {
        let error = refusal(&with_animations("slide_2", entries));
        assert!(
            matches!(error, DeckError::AnimationTimeline { slide: 2, .. }),
            "{error:?}"
        );
        assert_eq!(error.code(), "animation_timeline");
    }

    // Direction belongs only on effects that use one; on rise it must be up.
    for (effect, direction) in [
        (EntranceEffect::Fade, Direction::Up),
        (EntranceEffect::Appear, Direction::Left),
        (EntranceEffect::Rise, Direction::Down),
    ] {
        let error = refusal(&with_animations(
            "slide_2",
            vec![AnimationEntry {
                direction: Some(direction),
                ..entry(ShapeRole::Body, effect)
            }],
        ));
        assert!(
            matches!(
                error,
                DeckError::AnimationDirection {
                    slide: 2,
                    effect: _,
                    direction: _
                }
            ),
            "{effect:?} {direction:?}: {error:?}"
        );
        assert_eq!(error.code(), "animation_direction");
    }

    // The transitions: over the 5 000 ms cap, a cut that is not instant, and a direction on the
    // three kinds that carry none.
    for transition in [
        Transition {
            kind: TransitionType::Wipe,
            duration_ms: conveyor_deck::MAX_TRANSITION_DURATION_MS + 1,
            direction: None,
        },
        Transition {
            kind: TransitionType::Cut,
            duration_ms: 100,
            direction: None,
        },
    ] {
        let error = refusal(&with_transition("slide_1", transition));
        assert!(
            matches!(
                error,
                DeckError::TransitionDuration {
                    slide: 1,
                    duration_ms: _
                }
            ),
            "{error:?}"
        );
        assert_eq!(error.code(), "transition_duration");
    }
    for (kind, direction) in [
        (TransitionType::Fade, Direction::Left),
        (TransitionType::Cut, Direction::Up),
        (TransitionType::Dissolve, Direction::Right),
    ] {
        let error = refusal(&with_transition(
            "slide_1",
            Transition {
                kind,
                duration_ms: 0,
                direction: Some(direction),
            },
        ));
        assert!(
            matches!(
                error,
                DeckError::TransitionDirection {
                    slide: 1,
                    kind: _,
                    direction: _
                }
            ),
            "{kind:?} {direction:?}: {error:?}"
        );
        assert_eq!(error.code(), "transition_direction");
    }

    // The writer refuses exactly what validate refuses: one path, before any write.
    let invalid = with_animations(
        "slide_2",
        vec![AnimationEntry {
            duration_ms: 0,
            ..entry(ShapeRole::Body, EntranceEffect::Fade)
        }],
    );
    assert_eq!(
        conveyor_deck::check_animation(&invalid),
        Err(refusal(&invalid))
    );
    assert_eq!(
        to_pptx(&invalid).expect_err("the writer refuses too"),
        refusal(&invalid)
    );

    // Valid edges: rise up, wipe/mask with any direction, instantaneous cuts, and a zero-delay
    // with-previous chain.
    let mut valid = with_animations(
        "slide_2",
        vec![
            entry(ShapeRole::Body, EntranceEffect::Rise),
            AnimationEntry {
                trigger: AnimationTrigger::WithPrevious,
                direction: Some(Direction::Down),
                order: 2,
                ..entry(ShapeRole::Title, EntranceEffect::Wipe)
            },
            AnimationEntry {
                trigger: AnimationTrigger::WithPrevious,
                direction: Some(Direction::Left),
                order: 3,
                duration_ms: conveyor_deck::MAX_ANIMATION_DURATION_MS,
                ..entry(ShapeRole::Body, EntranceEffect::Mask)
            },
        ],
    );
    valid.animation.transitions.insert(
        AnimationMetadata::slide_key(1),
        Transition {
            kind: TransitionType::Cut,
            duration_ms: 0,
            direction: None,
        },
    );
    valid.animation.transitions.insert(
        AnimationMetadata::slide_key(2),
        Transition {
            kind: TransitionType::Push,
            duration_ms: conveyor_deck::MAX_TRANSITION_DURATION_MS,
            direction: Some(Direction::Down),
        },
    );
    validate(&valid, Path::new(".")).expect("every valid edge is accepted");
}

// ── the package ─────────────────────────────────────────────────────────────────────────────

fn transition_deck() -> Deck {
    let mut deck = Deck {
        title: "Transitions".to_string(),
        slides: (1..=7)
            .map(|number| Slide::Title {
                title: format!("Slide {number}"),
                subtitle: None,
            })
            .collect(),
        animation: AnimationMetadata::default(),
    };
    let transitions = [
        (1, TransitionType::Cut, 0, None),
        (2, TransitionType::Fade, 300, None),
        (3, TransitionType::Dissolve, 750, None),
        (4, TransitionType::Wipe, 750, Some(Direction::Down)),
        (5, TransitionType::Push, 1200, None),
        (6, TransitionType::Cover, 500, None),
        (7, TransitionType::Uncover, 500, Some(Direction::Right)),
    ];
    for (slide, kind, duration_ms, direction) in transitions {
        deck.animation.transitions.insert(
            AnimationMetadata::slide_key(slide),
            Transition {
                kind,
                duration_ms,
                direction,
            },
        );
    }
    deck
}

// @verify=DECKMOTION.2
#[test]
fn the_pptx_carries_the_transition_and_the_timing_tree() {
    let package = to_pptx(&animated_deck()).expect("write the animated deck");
    let archive = entries(&package);
    for (name, entry) in &archive {
        if name.ends_with(".xml") || name.ends_with(".rels") {
            assert_well_formed(std::str::from_utf8(&entry.data).expect("XML parts are UTF-8"));
        }
    }
    let slide1 = part(&archive, "ppt/slides/slide1.xml");
    let slide2 = part(&archive, "ppt/slides/slide2.xml");

    // Slide 1 carries an instant cut: plain, after the color map, with no timing tree.
    let cut = r#"<p:transition spd="fast" advClick="1"><p:cut/></p:transition>"#;
    assert!(slide1.contains(cut), "{slide1}");
    assert!(!slide1.contains("mc:AlternateContent"), "{slide1}");
    assert!(!slide1.contains("<p:timing"), "{slide1}");
    assert!(slide1.find("<p:transition").expect("cut") > slide1.find("<p:clrMapOvr").expect("clr"));

    // Slide 2's wipe is wrapped so c14-capable consumers see its duration.
    let wipe = concat!(
        r#"<mc:AlternateContent xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006">"#,
        r#"<mc:Choice Requires="p14">"#,
        r#"<p:transition xmlns:p14="http://schemas.microsoft.com/office/powerpoint/2010/main" spd="med" advClick="1" p14:dur="750">"#,
        r#"<p:wipe dir="l"/></p:transition></mc:Choice>"#,
        r#"<mc:Fallback><p:transition spd="med" advClick="1"><p:wipe dir="l"/></p:transition></mc:Fallback>"#,
        r#"</mc:AlternateContent>"#
    );
    assert!(slide2.contains(wipe), "{slide2}");
    let clr = slide2.find("<p:clrMapOvr>").expect("clr");
    let transition = slide2.find("<mc:AlternateContent").expect("transition");
    let timing = slide2.find("<p:timing>").expect("timing");
    assert!(clr < transition && transition < timing, "{slide2}");

    // The timing tree's documented spine, with the canonical shape ids (title 2, body 3).
    for needle in [
        concat!(
            r#"<p:timing><p:tnLst><p:par><p:cTn id="1" nodeType="tmRoot"><p:childTnLst>"#,
            r#"<p:seq concurrent="1" nextAc="seek"><p:cTn id="2" nodeType="mainSeq"><p:childTnLst>"#
        ),
        concat!(
            r#"<p:cTn id="3" fill="hold"><p:stCondLst><p:cond delay="indefinite"/></p:stCondLst>"#,
            r#"<p:childTnLst><p:par><p:cTn id="4""#
        ),
        concat!(
            r#"<p:cTn id="4" presetID="10" presetClass="entr" fill="hold" grpId="0" nodeType="clickEffect">"#,
            r#"<p:stCondLst><p:cond delay="0"/></p:stCondLst>"#
        ),
        concat!(
            r#"<p:cTn id="7" presetID="26" presetClass="entr" fill="hold" grpId="0" nodeType="afterEffect">"#,
            r#"<p:stCondLst><p:cond delay="750"/></p:stCondLst>"#
        ),
        r#"<p:attrName>style.visibility</p:attrName>"#,
        r#"<p:strVal val="visible"/>"#,
        r#"<p:animEffect transition="in" filter="fade">"#,
        r#"<p:attrName>ppt_y</p:attrName>"#,
        r##"<p:strVal val="#ppt_y+0.08"/>"##,
        r##"<p:strVal val="#ppt_y"/>"##,
        r#"<p:bldLst><p:bldP spid="3" grpId="0" build="p"/></p:bldLst>"#,
    ] {
        assert!(slide2.contains(needle), "slide2 lacks {needle}");
    }
    assert!(slide2.contains(r#"<p:spTgt spid="3"/>"#), "{slide2}");
    assert!(slide2.contains(r#"<p:spTgt spid="2"/>"#), "{slide2}");
    assert!(slide2.contains(r#"</p:timing>"#), "{slide2}");

    // Every transition kind maps to its own element, direction and speed.
    let package = to_pptx(&transition_deck()).expect("write the transition deck");
    let archive = entries(&package);
    let expected = [
        (
            "ppt/slides/slide1.xml",
            r#"<p:transition spd="fast" advClick="1"><p:cut/></p:transition>"#,
        ),
        (
            "ppt/slides/slide2.xml",
            r#"p14:dur="300"><p:fade/></p:transition>"#,
        ),
        (
            "ppt/slides/slide3.xml",
            r#"spd="med" advClick="1" p14:dur="750"><p:dissolve/></p:transition>"#,
        ),
        (
            "ppt/slides/slide4.xml",
            r#"spd="med" advClick="1" p14:dur="750"><p:wipe dir="d"/></p:transition>"#,
        ),
        (
            "ppt/slides/slide5.xml",
            r#"spd="slow" advClick="1" p14:dur="1200"><p:push dir="l"/></p:transition>"#,
        ),
        (
            "ppt/slides/slide6.xml",
            r#"spd="fast" advClick="1" p14:dur="500"><p:cover dir="l"/></p:transition>"#,
        ),
        (
            "ppt/slides/slide7.xml",
            r#"spd="fast" advClick="1" p14:dur="500"><p:uncover dir="r"/></p:transition>"#,
        ),
    ];
    for (name, needle) in expected {
        let xml = part(&archive, name);
        assert!(xml.contains(needle), "{name} lacks {needle}");
        assert_well_formed(xml);
    }

    // Appear is a visibility set alone; wipe and mask are wipe filters, the mask an alias.
    let mut effects = Deck {
        title: "Effects".to_string(),
        slides: vec![Slide::Bullets {
            title: Some("Agenda".to_string()),
            bullets: vec!["One".to_string()],
        }],
        animation: AnimationMetadata::default(),
    };
    effects.animation.animations.insert(
        AnimationMetadata::slide_key(1),
        vec![
            entry(ShapeRole::Title, EntranceEffect::Appear),
            AnimationEntry {
                trigger: AnimationTrigger::WithPrevious,
                order: 2,
                ..entry(ShapeRole::Body, EntranceEffect::Wipe)
            },
            AnimationEntry {
                trigger: AnimationTrigger::WithPrevious,
                order: 3,
                direction: Some(Direction::Down),
                ..entry(ShapeRole::Body, EntranceEffect::Mask)
            },
        ],
    );
    let package = to_pptx(&effects).expect("write the effects deck");
    let archive = entries(&package);
    let slide = part(&archive, "ppt/slides/slide1.xml");
    assert_well_formed(slide);
    assert!(slide.contains(r#"filter="wipe(up)""#), "{slide}");
    assert!(slide.contains(r#"filter="wipe(down)""#), "{slide}");
    assert_eq!(slide.matches(r#"filter=""#).count(), 2, "{slide}");
    assert_eq!(slide.matches("style.visibility").count(), 3, "{slide}");
    assert!(slide.contains(r#"<p:bldP spid="3""#), "{slide}");
}

// DECKMOTION.3's tag binds in `crates/motion/tests/motion.rs` (one file per id); this test is
// the PPTX half of the same scenario and must stay green with it.
#[test]
fn the_same_deck_writes_identical_animated_packages() {
    let deck = animated_deck();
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

/// @verify=DF-U3.2 — image slides carry their entrance animations, transitions and notes into
/// the pptx and pdf, and the JSON model round-trips with the animation metadata intact.
#[test]
fn image_slides_keep_animation_metadata() {
    use conveyor_deck::{
        DeckNotes, check_animation, to_pdf_with_notes, to_pptx_in, to_pptx_in_with_notes,
        validate_with_notes,
    };
    const PNG_1X1_BASE64: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=";
    let image = format!("data:image/png;base64,{PNG_1X1_BASE64}");
    let mut animation = AnimationMetadata::default();
    animation.animations.insert(
        AnimationMetadata::slide_key(1),
        vec![
            AnimationEntry {
                shape: ShapeRole::Picture,
                effect: EntranceEffect::Fade,
                trigger: AnimationTrigger::OnClick,
                duration_ms: 500,
                delay_ms: 0,
                order: 1,
                direction: None,
            },
            AnimationEntry {
                shape: ShapeRole::Caption,
                effect: EntranceEffect::Rise,
                trigger: AnimationTrigger::AfterPrevious,
                duration_ms: 400,
                delay_ms: 0,
                order: 2,
                direction: None,
            },
        ],
    );
    animation.animations.insert(
        AnimationMetadata::slide_key(2),
        vec![AnimationEntry {
            shape: ShapeRole::Picture,
            effect: EntranceEffect::Wipe,
            trigger: AnimationTrigger::OnClick,
            duration_ms: 600,
            delay_ms: 0,
            order: 1,
            direction: Some(Direction::Left),
        }],
    );
    animation.transitions.insert(
        AnimationMetadata::slide_key(1),
        Transition {
            kind: TransitionType::Fade,
            duration_ms: 500,
            direction: None,
        },
    );
    animation.transitions.insert(
        AnimationMetadata::slide_key(2),
        Transition {
            kind: TransitionType::Push,
            duration_ms: 300,
            direction: Some(Direction::Left),
        },
    );
    let deck = Deck {
        title: "Animated screenshots".to_string(),
        slides: vec![
            Slide::Image {
                title: Some("Dashboard".to_string()),
                image: image.clone(),
                caption: Some("Main screen".to_string()),
            },
            Slide::Image {
                title: None,
                image,
                caption: None,
            },
        ],
        animation: animation.clone(),
    };
    let mut notes = DeckNotes::default();
    notes.insert(
        1,
        vec![
            "Point at the chart".to_string(),
            "Say the metric".to_string(),
        ],
    );

    validate_with_notes(&deck, Path::new("."), &notes).expect("the image slides validate");
    assert_eq!(check_animation(&deck), Ok(()));
    let json = serde_json::to_string(&deck).expect("the deck serialises");
    let parsed: Deck = serde_json::from_str(&json).expect("the deck parses");
    assert_eq!(
        parsed.animation, animation,
        "animation metadata round-trips"
    );

    let pptx = to_pptx_in_with_notes(&deck, Path::new("."), &notes).expect("the pptx writes");
    assert_eq!(
        pptx,
        to_pptx_in_with_notes(&deck, Path::new("."), &notes).expect("the pptx writes twice"),
        "the package is deterministic"
    );
    let archive = entries(&pptx);
    assert!(
        archive.contains_key("ppt/media/image1.png"),
        "the first image is embedded"
    );
    assert!(
        archive.contains_key("ppt/media/image2.png"),
        "the second image is embedded"
    );
    let first = part(&archive, "ppt/slides/slide1.xml");
    assert!(first.contains("<p:pic>"), "{first}");
    assert!(first.contains("<p:timing>"), "{first}");
    assert!(first.contains("presetID=\"10\""), "the fade entry: {first}");
    assert!(first.contains("presetID=\"26\""), "the rise entry: {first}");
    assert!(first.contains("<p:fade/>"), "the fade transition: {first}");
    let second = part(&archive, "ppt/slides/slide2.xml");
    assert!(
        second.contains("presetID=\"22\""),
        "the wipe entry: {second}"
    );
    assert!(
        second.contains("<p:push dir=\"l\"/>"),
        "the push transition: {second}"
    );
    let notes_xml = part(&archive, "ppt/notesSlides/notesSlide1.xml");
    assert!(notes_xml.contains("Point at the chart"), "{notes_xml}");

    let pdf = to_pdf_with_notes(&deck, Path::new("."), &notes).expect("the pdf renders");
    assert!(pdf.starts_with(b"%PDF-"), "the PDF header");
    let text = String::from_utf8_lossy(&pdf);
    let pages = text.matches("/Type /Page").count() - text.matches("/Type /Pages").count();
    assert_eq!(pages, 2, "one page per slide");
    let plain = to_pptx_in(&deck, Path::new(".")).expect("the deck still writes without notes");
    assert!(entries(&plain).contains_key("ppt/slides/slide1.xml"));
}
