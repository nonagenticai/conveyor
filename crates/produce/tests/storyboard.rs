//! #1725 P7 (S8) — `produce.storyboard`: ids and order belong to the caller, never the model.
//!
//! Three properties carry the action, and none needs a model:
//!
//! * a frame keeps the shot's id, index and duration (`frames_keep_the_shot_identity`);
//! * an answer for an id the caller never sent is ignored, and the first answer for an id wins
//!   (`unknown_ids_are_ignored_and_the_first_answer_wins`);
//! * a shot the model did not answer for is refused by id, not filled from a neighbour
//!   (`a_shot_without_a_visual_is_refused_by_id`).

use conveyor_produce::storyboard::{self, Answer, Shot, StoryboardError};

/// The shots a script would hand over.
fn shots() -> Vec<Shot> {
    vec![
        Shot {
            id: "0a1b2c3d4e5f".to_string(),
            description: "the empty grid".to_string(),
            duration_ms: 3_000,
        },
        Shot {
            id: "1a2b3c4d5e6f".to_string(),
            description: "the camera pushes in".to_string(),
            duration_ms: 7_000,
        },
    ]
}

#[test]
fn frames_keep_the_shot_identity() {
    let answers = vec![
        Answer {
            id: "1a2b3c4d5e6f".to_string(),
            visual: "a slow push toward the grid".to_string(),
            on_screen_text: "IDs must survive".to_string(),
        },
        // Deliberately out of order: the binding is by id, never by position.
        Answer {
            id: "0a1b2c3d4e5f".to_string(),
            visual: "an empty grid, one cell lit".to_string(),
            on_screen_text: String::new(),
        },
    ];
    let board = storyboard::assemble(&shots(), &answers).expect("every shot is answered");
    assert_eq!(board.frames.len(), 2);
    assert_eq!(board.frames[0].id, "0a1b2c3d4e5f");
    assert_eq!(board.frames[0].index, 0);
    assert_eq!(board.frames[0].duration_ms, 3_000);
    assert_eq!(board.frames[0].visual, "an empty grid, one cell lit");
    assert_eq!(board.frames[1].id, "1a2b3c4d5e6f");
    assert_eq!(board.frames[1].index, 1);
    assert_eq!(board.frames[1].duration_ms, 7_000);
    assert_eq!(board.frames[1].on_screen_text, "IDs must survive");
}

#[test]
fn unknown_ids_are_ignored_and_the_first_answer_wins() {
    let answers = vec![
        Answer {
            id: "0a1b2c3d4e5f".to_string(),
            visual: "the first answer".to_string(),
            on_screen_text: String::new(),
        },
        Answer {
            id: "0a1b2c3d4e5f".to_string(),
            visual: "the duplicate answer".to_string(),
            on_screen_text: String::new(),
        },
        Answer {
            id: "ffffeeeedddd".to_string(),
            visual: "a shot nobody asked for".to_string(),
            on_screen_text: String::new(),
        },
        Answer {
            id: "1a2b3c4d5e6f".to_string(),
            visual: "the second shot".to_string(),
            on_screen_text: String::new(),
        },
    ];
    let board = storyboard::assemble(&shots(), &answers).expect("the shots are answered");
    assert_eq!(board.frames.len(), 2);
    assert_eq!(board.frames[0].visual, "the first answer");
    assert_eq!(board.frames[1].visual, "the second shot");
}

#[test]
fn a_shot_without_a_visual_is_refused_by_id() {
    let answers = vec![Answer {
        id: "0a1b2c3d4e5f".to_string(),
        visual: "the empty grid".to_string(),
        on_screen_text: String::new(),
    }];
    let error = storyboard::assemble(&shots(), &answers).expect_err("the second shot is blank");
    assert_eq!(
        error,
        StoryboardError::MissingVisual {
            offending: vec!["1a2b3c4d5e6f".to_string()]
        }
    );
    assert!(error.to_string().contains("1a2b3c4d5e6f"));
}

#[test]
fn on_screen_text_is_optional() {
    let answers = vec![
        Answer {
            id: "0a1b2c3d4e5f".to_string(),
            visual: "the grid".to_string(),
            on_screen_text: "  ".to_string(),
        },
        Answer {
            id: "1a2b3c4d5e6f".to_string(),
            visual: "  the push  ".to_string(),
            on_screen_text: "  IDS SURVIVE  ".to_string(),
        },
    ];
    let board = storyboard::assemble(&shots(), &answers).expect("both shots are answered");
    assert_eq!(board.frames[0].on_screen_text, "");
    assert_eq!(board.frames[1].visual, "the push");
    assert_eq!(board.frames[1].on_screen_text, "IDS SURVIVE");
}
