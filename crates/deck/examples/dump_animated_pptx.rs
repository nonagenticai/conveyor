//! Emit a small animated deck as a `.pptx` package.
//!
//! Owned by conveyor#2961 (RUP-SHORTCUT.9) to provide the real fixture opened by the live
//! PowerPoint-compatibility reader receipt for #1976. The deck carries every transition family
//! and the entrance effects the model supports, so a reader's own playback can be observed on a
//! package written by the production writer.
//!
//! Usage:
//!     cargo run -p conveyor-deck --example dump_animated_pptx -- <out.pptx>

use std::path::Path;
use std::process::ExitCode;

use conveyor_deck::{
    AnimationEntry, AnimationMetadata, AnimationTrigger, Deck, Direction, EntranceEffect,
    ShapeRole, Slide, Transition, TransitionType, to_pptx,
};

fn sample_deck() -> Deck {
    let mut deck = Deck {
        title: "Conveyor animation reader receipt".to_string(),
        slides: vec![
            Slide::Title {
                title: "Conveyor animation reader receipt".to_string(),
                subtitle: Some("2026-12-17 · conveyor#2961 RUP-SHORTCUT.9".to_string()),
            },
            Slide::Bullets {
                title: Some("Entrances".to_string()),
                bullets: vec![
                    "Title fades in on click".to_string(),
                    "Body rises after the title".to_string(),
                ],
            },
            Slide::Bullets {
                title: Some("Wipes and effects".to_string()),
                bullets: vec![
                    "Title appears on click".to_string(),
                    "Body wipes in with the title".to_string(),
                ],
            },
            Slide::Notes {
                title: "Speaker notes".to_string(),
                notes: vec!["This slide carries speaker notes beside the motion.".to_string()],
            },
            Slide::Title {
                title: "Thank you".to_string(),
                subtitle: Some("End of animated sample".to_string()),
            },
        ],
        animation: AnimationMetadata::default(),
    };

    let transitions = [
        (1, TransitionType::Fade, 500, None),
        (2, TransitionType::Wipe, 750, Some(Direction::Left)),
        (3, TransitionType::Push, 750, Some(Direction::Left)),
        (4, TransitionType::Dissolve, 750, None),
        (5, TransitionType::Uncover, 750, Some(Direction::Right)),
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

    deck.animation.animations.insert(
        AnimationMetadata::slide_key(2),
        vec![
            AnimationEntry {
                shape: ShapeRole::Title,
                effect: EntranceEffect::Fade,
                trigger: AnimationTrigger::OnClick,
                duration_ms: 500,
                delay_ms: 0,
                order: 1,
                direction: None,
            },
            AnimationEntry {
                shape: ShapeRole::Body,
                effect: EntranceEffect::Rise,
                trigger: AnimationTrigger::AfterPrevious,
                duration_ms: 600,
                delay_ms: 100,
                order: 2,
                direction: None,
            },
        ],
    );
    deck.animation.animations.insert(
        AnimationMetadata::slide_key(3),
        vec![
            AnimationEntry {
                shape: ShapeRole::Title,
                effect: EntranceEffect::Appear,
                trigger: AnimationTrigger::OnClick,
                duration_ms: 300,
                delay_ms: 0,
                order: 1,
                direction: None,
            },
            AnimationEntry {
                shape: ShapeRole::Body,
                effect: EntranceEffect::Wipe,
                trigger: AnimationTrigger::WithPrevious,
                duration_ms: 500,
                delay_ms: 0,
                order: 2,
                direction: Some(Direction::Down),
            },
        ],
    );

    deck
}

fn main() -> ExitCode {
    let Some(out) = std::env::args_os().nth(1) else {
        eprintln!("usage: dump_animated_pptx <out.pptx>");
        return ExitCode::from(2);
    };
    let deck = sample_deck();
    let package = match to_pptx(&deck) {
        Ok(package) => package,
        Err(error) => {
            eprintln!("could not build the animated deck: {error}");
            return ExitCode::FAILURE;
        }
    };
    if let Some(parent) = Path::new(&out)
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        && let Err(error) = std::fs::create_dir_all(parent)
    {
        eprintln!("could not create {}: {error}", parent.display());
        return ExitCode::FAILURE;
    }
    if let Err(error) = std::fs::write(&out, &package) {
        eprintln!("could not write {}: {error}", Path::new(&out).display());
        return ExitCode::FAILURE;
    }
    eprintln!(
        "wrote {} ({} bytes, {} slides)",
        Path::new(&out).display(),
        package.len(),
        deck.slides.len()
    );
    ExitCode::SUCCESS
}
