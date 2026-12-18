//! DECKMOTION.4: the seeded signature, the timeline arithmetic and the deck plan.
//!
//! The pinned signatures are the reference planner's own outputs for the same
//! `sha256("{style}|{seed}")` stream, computed with the w2v formulas (permille = round(f, 3)
//! * 1000). A port that changes a table, a byte index or a rounding rule fails here.

use conveyor_deck::{AnimationMetadata, Deck, Slide};
use conveyor_motion::{
    Easing, Entrance, Exit, MotionError, MotionSignature, PageOptions, SlidePlan, Style,
    motion_signature, plan_card_timing, plan_deck, plan_hash, round_ties_even, slide_page,
    stable_seed,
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

#[test]
fn stable_seed_is_the_big_endian_sha256_head() {
    assert_eq!(stable_seed("project-alpha"), 2_436_767_838_149_974_351);
    assert_eq!(
        stable_seed("quarterly-review-2026"),
        4_195_364_701_287_499_389
    );
    // Same id, same seed; two ids, two seeds.
    assert_eq!(stable_seed("project-alpha"), stable_seed("project-alpha"));
    assert_ne!(stable_seed("project-alpha"), stable_seed("project-beta"));
}

// @verify=DECKMOTION.4
#[test]
fn each_style_resolves_to_its_band_and_the_timeline_sums_exactly() {
    let cases = [
        (
            Style::Calm,
            Easing::EaseOutQuint,
            140,
            40,
            [Entrance::Fade, Entrance::Rise],
            [Exit::Fade, Exit::Fall],
            200,
            150,
            100,
            100,
        ),
        (
            Style::Editorial,
            Easing::EaseOutCubic,
            100,
            40,
            [Entrance::Rise, Entrance::Mask],
            [Exit::Fade, Exit::Wipe],
            350,
            200,
            200,
            150,
        ),
        (
            Style::Punchy,
            Easing::EaseOutBack,
            70,
            30,
            [Entrance::Wipe, Entrance::Mask],
            [Exit::Wipe, Exit::Fall],
            550,
            250,
            350,
            200,
        ),
        (
            Style::Energetic,
            Easing::EaseOutExpo,
            50,
            30,
            [Entrance::Mask, Entrance::Wipe],
            [Exit::Wipe, Exit::Fall],
            700,
            250,
            500,
            250,
        ),
    ];
    for (
        style,
        easing,
        stagger_base,
        stagger_span,
        entrances,
        exits,
        parallax_base,
        parallax_span,
        glow_base,
        glow_span,
    ) in cases
    {
        for seed in [0u64, 1, 42, 12_345, u64::MAX] {
            let signature = motion_signature(style, seed);
            assert_eq!(signature.easing, easing, "{style:?} seed {seed}");
            assert!(
                (stagger_base..=stagger_base + stagger_span).contains(&signature.stagger_ms),
                "{style:?} seed {seed}: stagger {} outside its band",
                signature.stagger_ms
            );
            assert!(
                entrances.contains(&signature.entrance),
                "{style:?} seed {seed}: entrance {:?}",
                signature.entrance
            );
            assert!(
                exits.contains(&signature.exit),
                "{style:?} seed {seed}: exit {:?}",
                signature.exit
            );
            assert!(
                (parallax_base..=parallax_base + parallax_span)
                    .contains(&signature.parallax_permille),
                "{style:?} seed {seed}: parallax {} outside its band",
                signature.parallax_permille
            );
            assert!(
                (glow_base..=glow_base + glow_span).contains(&signature.glow_permille),
                "{style:?} seed {seed}: glow {} outside its band",
                signature.glow_permille
            );

            // The timeline fills the real clip: entrance + hold + exit equals the duration
            // exactly, and the per-element marks are the stagger steps.
            let timeline = plan_card_timing(12_000, 4, &signature);
            assert_eq!(
                timeline.entrance_ms + timeline.hold_ms + timeline.exit_ms,
                12_000,
                "{style:?} seed {seed}: the timeline must sum exactly"
            );
            assert_eq!(
                timeline.marks,
                (0..4)
                    .map(|index| index as u32 * timeline.stagger_ms)
                    .collect::<Vec<u32>>(),
                "{style:?} seed {seed}: marks are the stagger steps"
            );
        }
    }
}

#[test]
fn the_reference_seeds_pin_every_band_pick() {
    assert_eq!(
        motion_signature(Style::Calm, 12_345),
        MotionSignature {
            easing: Easing::EaseOutQuint,
            stagger_ms: 147,
            entrance: Entrance::Fade,
            exit: Exit::Fall,
            parallax_permille: 279,
            glow_permille: 109,
        }
    );
    assert_eq!(
        motion_signature(Style::Editorial, 7),
        MotionSignature {
            easing: Easing::EaseOutCubic,
            stagger_ms: 129,
            entrance: Entrance::Rise,
            exit: Exit::Wipe,
            parallax_permille: 502,
            glow_permille: 344,
        }
    );
    assert_eq!(
        motion_signature(Style::Punchy, 42),
        MotionSignature {
            easing: Easing::EaseOutBack,
            stagger_ms: 89,
            entrance: Entrance::Wipe,
            exit: Exit::Wipe,
            parallax_permille: 595,
            glow_permille: 400,
        }
    );
    assert_eq!(
        motion_signature(Style::Energetic, u64::MAX),
        MotionSignature {
            easing: Easing::EaseOutExpo,
            stagger_ms: 59,
            entrance: Entrance::Wipe,
            exit: Exit::Fall,
            parallax_permille: 913,
            glow_permille: 643,
        }
    );
}

#[test]
fn round_half_even_is_pinned() {
    assert_eq!(round_ties_even(0.5), 0);
    assert_eq!(round_ties_even(1.5), 2);
    assert_eq!(round_ties_even(2.5), 2);
    assert_eq!(round_ties_even(3.5), 4);
    assert_eq!(round_ties_even(0.0), 0);
    assert_eq!(round_ties_even(2.4), 2);
    assert_eq!(round_ties_even(2.6), 3);
}

#[test]
fn the_timeline_sums_exactly_and_the_marks_stagger() {
    let signature = motion_signature(Style::Calm, 12_345);
    let timeline = plan_card_timing(12_000, 3, &signature);
    assert_eq!(timeline.entrance_ms, 2_640);
    assert_eq!(timeline.hold_ms, 7_680);
    assert_eq!(timeline.exit_ms, 1_680);
    assert_eq!(
        timeline.entrance_ms + timeline.hold_ms + timeline.exit_ms,
        12_000
    );
    // The signature's 147 ms rhythm fits inside 2640 / 3.
    assert_eq!(timeline.stagger_ms, 147);
    assert_eq!(timeline.marks, vec![0, 147, 294]);

    // A large clip keeps the same fractions and still sums exactly.
    let long = plan_card_timing(120_000, 7, &signature);
    assert_eq!(long.entrance_ms, 26_400);
    assert_eq!(long.hold_ms, 76_800);
    assert_eq!(long.exit_ms, 16_800);
    assert_eq!(long.entrance_ms + long.hold_ms + long.exit_ms, 120_000);
    assert_eq!(long.marks, vec![0, 147, 294, 441, 588, 735, 882]);
}

#[test]
fn the_stagger_is_capped_to_the_entrance_budget() {
    let signature = motion_signature(Style::Calm, 12_345);
    // 1000 ms -> entrance 220; 220 / 3 = 73, below the signature's 147.
    let timeline = plan_card_timing(1_000, 3, &signature);
    assert_eq!(timeline.entrance_ms, 220);
    assert_eq!(timeline.hold_ms, 640);
    assert_eq!(timeline.exit_ms, 140);
    assert_eq!(timeline.stagger_ms, 73);
    assert_eq!(timeline.marks, vec![0, 73, 146]);
    assert!(timeline.stagger_ms * 3 <= timeline.entrance_ms);

    // One element gets the whole entrance budget, capped by the signature.
    let single = plan_card_timing(100, 1, &signature);
    assert_eq!(single.stagger_ms, 22);
    assert_eq!(single.marks, vec![0]);
    assert_eq!(single.entrance_ms + single.hold_ms + single.exit_ms, 100);

    // No element, no marks.
    let empty = plan_card_timing(12_000, 0, &signature);
    assert_eq!(empty.stagger_ms, 0);
    assert!(empty.marks.is_empty());
}

#[test]
fn plan_deck_assigns_the_template_and_timeline_per_layout() {
    let deck = sample_deck();
    let plan = plan_deck(&deck, Style::Editorial, 7, &[12_000]).expect("one default duration");
    assert_eq!(plan.style, Style::Editorial);
    assert_eq!(plan.seed, 7);
    assert_eq!(plan.signature, motion_signature(Style::Editorial, 7));
    assert_eq!(plan.slides.len(), 4);
    assert_eq!(plan.slides[0].template(), "animated_title_card");
    assert_eq!(plan.slides[0].duration_ms(), 12_000);
    assert_eq!(plan.slides[0].timeline().marks, vec![0]);

    assert_eq!(plan.slides[1].template(), "animated_slide");
    assert_eq!(plan.slides[1].timeline().marks, vec![0, 129, 258]);
    assert_eq!(plan.slides[2].template(), "animated_title_card");
    assert_eq!(plan.slides[3].template(), "animated_title_card");

    // One duration per slide stays index-aligned.
    let sized = plan_deck(&deck, Style::Calm, 0, &[1_000, 2_000, 3_000, 4_000])
        .expect("one duration per slide");
    assert_eq!(
        sized
            .slides
            .iter()
            .map(SlidePlan::duration_ms)
            .collect::<Vec<_>>(),
        vec![1_000, 2_000, 3_000, 4_000]
    );
    assert_eq!(sized.slides[1].timeline().marks, vec![0, 146, 292]);
}

#[test]
fn an_empty_bullet_list_plans_one_element() {
    let deck = Deck {
        title: "Edge".to_string(),
        slides: vec![Slide::Bullets {
            title: None,
            bullets: Vec::new(),
        }],
        animation: AnimationMetadata::default(),
    };
    let plan = plan_deck(&deck, Style::Calm, 0, &[100]).expect("the model refuses this later");
    match &plan.slides[0] {
        SlidePlan::AnimatedSlide(slide) => assert_eq!(slide.timeline.marks, vec![0]),
        other => panic!("expected an animated slide, got {other:?}"),
    }
}

#[test]
fn the_planner_refuses_bad_durations() {
    let deck = sample_deck();
    assert_eq!(
        plan_deck(&deck, Style::Calm, 0, &[1_000, 2_000]),
        Err(MotionError::DurationCount {
            slides: 4,
            durations: 2,
        })
    );
    assert_eq!(
        plan_deck(&deck, Style::Calm, 0, &[100, 100, 99, 100]),
        Err(MotionError::DurationRange {
            slide: 3,
            duration_ms: 99,
        })
    );
    assert_eq!(
        plan_deck(&deck, Style::Calm, 0, &[120_001]),
        Err(MotionError::DurationRange {
            slide: 1,
            duration_ms: 120_001,
        })
    );
    assert!(plan_deck(&deck, Style::Calm, 0, &[100, 100, 100, 120_000]).is_ok());
}

// @verify=DECKMOTION.3
#[test]
fn the_same_seed_and_deck_produce_identical_html_and_plan_hash() {
    let deck = sample_deck();
    let plan = plan_deck(&deck, Style::Calm, 12_345, &[12_000]).expect("valid durations");
    let same = plan_deck(&deck, Style::Calm, 12_345, &[12_000]).expect("valid durations");
    assert_eq!(plan, same);
    let hash = plan_hash(&plan);
    assert_eq!(hash, plan_hash(&same));
    assert_eq!(hash.len(), 16);

    // The page is a pure function of the same deck, seed and plan: two builds are identical.
    let first = slide_page(&deck, 1, None, &plan, &PageOptions::default()).expect("a page");
    let second = slide_page(&deck, 1, None, &same, &PageOptions::default()).expect("a page");
    assert_eq!(first, second, "the same inputs must produce identical HTML");
    assert!(
        hash.chars()
            .all(|character| character.is_ascii_hexdigit() && !character.is_ascii_uppercase())
    );

    let restyled = plan_deck(&deck, Style::Energetic, 12_345, &[12_000]).expect("valid");
    assert_ne!(hash, plan_hash(&restyled));
    let reseeded = plan_deck(&deck, Style::Calm, 12_346, &[12_000]).expect("valid");
    assert_ne!(hash, plan_hash(&reseeded));
    let retimed = plan_deck(&deck, Style::Calm, 12_345, &[12_001]).expect("valid");
    assert_ne!(hash, plan_hash(&retimed));
}

#[test]
fn plan_deck_refuses_animation_values_the_motion_page_cannot_render() {
    use conveyor_deck::{
        AnimationEntry, AnimationTrigger, Direction, EntranceEffect, ShapeRole, Transition,
        TransitionType,
    };

    let mut bad_key = sample_deck();
    bad_key.animation.transitions.insert(
        "slide_9".to_owned(),
        Transition {
            kind: TransitionType::Fade,
            duration_ms: 100,
            direction: None,
        },
    );
    assert_eq!(
        plan_deck(&bad_key, Style::Calm, 0, &[1_000]),
        Err(MotionError::AnimationKey {
            key: "slide_9".to_owned(),
            slides: 4,
        })
    );

    let mut push = sample_deck();
    push.animation.transitions.insert(
        "slide_2".to_owned(),
        Transition {
            kind: TransitionType::Push,
            duration_ms: 500,
            direction: None,
        },
    );
    assert_eq!(
        plan_deck(&push, Style::Calm, 0, &[1_000]),
        Err(MotionError::TransitionUnsupported {
            slide: 2,
            kind: "push".to_owned(),
            detail:
                "a single-slide motion page cannot render a slide-to-slide push, cover or uncover"
                    .to_owned(),
        })
    );

    let mut absent_shape = sample_deck();
    absent_shape.animation.animations.insert(
        "slide_1".to_owned(),
        vec![AnimationEntry {
            shape: ShapeRole::Body,
            effect: EntranceEffect::Fade,
            trigger: AnimationTrigger::OnClick,
            duration_ms: 100,
            delay_ms: 0,
            order: 1,
            direction: None,
        }],
    );
    assert!(matches!(
        plan_deck(&absent_shape, Style::Calm, 0, &[1_000]),
        Err(MotionError::AnimationUnsupported { slide: 1, .. })
    ));

    let mut bad_direction = sample_deck();
    bad_direction.animation.animations.insert(
        "slide_2".to_owned(),
        vec![AnimationEntry {
            shape: ShapeRole::Body,
            effect: EntranceEffect::Rise,
            trigger: AnimationTrigger::OnClick,
            duration_ms: 100,
            delay_ms: 0,
            order: 1,
            direction: Some(Direction::Left),
        }],
    );
    assert!(matches!(
        plan_deck(&bad_direction, Style::Calm, 0, &[1_000]),
        Err(MotionError::AnimationUnsupported { slide: 2, .. })
    ));

    let mut duplicate = sample_deck();
    duplicate.animation.animations.insert(
        "slide_2".to_owned(),
        vec![
            AnimationEntry {
                shape: ShapeRole::Body,
                effect: EntranceEffect::Fade,
                trigger: AnimationTrigger::OnClick,
                duration_ms: 100,
                delay_ms: 0,
                order: 1,
                direction: None,
            },
            AnimationEntry {
                shape: ShapeRole::Body,
                effect: EntranceEffect::Wipe,
                trigger: AnimationTrigger::AfterPrevious,
                duration_ms: 100,
                delay_ms: 0,
                order: 2,
                direction: None,
            },
        ],
    );
    assert!(matches!(
        plan_deck(&duplicate, Style::Calm, 0, &[1_000]),
        Err(MotionError::AnimationUnsupported { slide: 2, .. })
    ));
}

#[test]
fn the_model_serializes_with_snake_case_vocabulary_names() {
    let signature = motion_signature(Style::Calm, 12_345);
    let value = serde_json::to_value(signature).expect("the signature serializes");
    assert_eq!(value["easing"], "ease_out_quint");
    assert_eq!(value["entrance"], "fade");
    assert_eq!(value["exit"], "fall");
    assert_eq!(value["stagger_ms"], 147);
    assert_eq!(value["parallax_permille"], 279);
    assert_eq!(value["glow_permille"], 109);

    let style = serde_json::to_value(Style::Energetic).expect("the style serializes");
    assert_eq!(style, "energetic");
}
