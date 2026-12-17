//! #2738 F1 (P1) — `produce.film_storyboard`: the scene spine's identity and its budget belong
//! to the caller, never the model.
//!
//! Two properties carry the pure module:
//!
//! * a scene keeps its id, index, seconds, kind, slide/source and caller-fixed text, and the
//!   storyboard's total is the sum of its scenes (`scene_spine_produces_a_storyboard_with_preserved_identity`);
//! * an unanswered scene is refused by id and a spine outside the script budget tolerance is
//!   refused naming the shortfall/shortfall scenes or the shots to cut
//!   (`missing_scene_and_budget_overrun_are_refused_by_id`).

use conveyor_produce::film_storyboard::{self, Answer, SceneInput, SceneKind, StoryboardError};

/// The eight burger scene ids and their seconds, summing to 75,000 ms.
const SPINE: [(&str, f64, SceneKind); 8] = [
    ("B1", 8.0, SceneKind::Clip),
    ("B2", 10.0, SceneKind::Slide),
    ("B3", 8.0, SceneKind::Clip),
    ("B4", 16.0, SceneKind::Clip),
    ("B5", 8.0, SceneKind::Clip),
    ("B6", 9.0, SceneKind::Still),
    ("B7", 8.0, SceneKind::Clip),
    ("B8", 8.0, SceneKind::Clip),
];

fn scenes() -> Vec<SceneInput> {
    SPINE
        .iter()
        .map(|&(id, seconds, kind)| SceneInput {
            id: id.to_owned(),
            seconds,
            kind,
            slide: (kind == SceneKind::Slide).then(|| "S02".to_owned()),
            source: (kind == SceneKind::Clip).then(|| "part-a".to_owned()),
            on_screen_text: None,
            narration: None,
        })
        .collect()
}

fn answers_for(scenes: &[SceneInput]) -> Vec<Answer> {
    scenes
        .iter()
        .map(|scene| Answer {
            id: scene.id.clone(),
            visual: format!("visual for {}", scene.id),
            narration: format!("narration for {}", scene.id),
        })
        .collect()
}

// @verify=FST-1.1
#[test]
fn scene_spine_produces_a_storyboard_with_preserved_identity() {
    let mut scenes = scenes();
    // Caller-fixed text, including a verbatim narration with surrounding spaces.
    scenes[0].on_screen_text = Some("Welkom".to_owned());
    scenes[0].narration = Some("Welkom bij de demo.".to_owned());
    scenes[1].on_screen_text = Some("Agenda".to_owned());
    scenes[1].narration = Some("  Spreek dit letterlijk uit.  ".to_owned());

    // Answers deliberately in reverse order: binding is by id, never by position.
    let mut answers = answers_for(&scenes);
    answers.reverse();

    let board =
        film_storyboard::assemble("the burger persona demo film", 75_000, &scenes, &answers)
            .expect("the spine and answers are complete");

    assert_eq!(board.schema, "film.storyboard/1");
    assert_eq!(board.target_duration_ms, 75_000);
    assert_eq!(board.total_duration_ms, 75_000);
    assert_eq!(board.scenes.len(), 8, "eight scenes in order");

    for (index, &(id, seconds, kind)) in SPINE.iter().enumerate() {
        let scene = &board.scenes[index];
        assert_eq!(scene.id, id, "scene identity preserved at {index}");
        assert_eq!(scene.index, index as u32);
        assert_eq!(scene.seconds, seconds, "duration preserved for {id}");
        assert_eq!(scene.duration_ms, (seconds * 1000.0) as u32);
        assert_eq!(scene.kind, kind, "kind preserved for {id}");
        assert_eq!(scene.visual, format!("visual for {id}"));
    }

    assert_eq!(board.scenes[1].slide.as_deref(), Some("S02"));
    assert_eq!(board.scenes[0].source.as_deref(), Some("part-a"));
    assert_eq!(board.scenes[0].on_screen_text, "Welkom");
    assert_eq!(board.scenes[0].narration, "Welkom bij de demo.");
    assert_eq!(
        board.scenes[1].narration, "  Spreek dit letterlijk uit.  ",
        "caller narration is preserved verbatim"
    );
    assert_eq!(
        board.scenes[2].narration, "narration for B3",
        "the model fills narration only when the caller supplied none"
    );
    assert_eq!(board.scenes[2].on_screen_text, "");
}

// @verify=FST-1.2
#[test]
fn missing_scene_and_budget_overrun_are_refused_by_id() {
    // An unanswered scene is refused by id, never filled from a neighbour.
    let scenes = scenes();
    let answers: Vec<Answer> = answers_for(&scenes)
        .into_iter()
        .filter(|answer| answer.id != "B4")
        .collect();
    let error =
        film_storyboard::assemble("the burger persona demo film", 75_000, &scenes, &answers)
            .expect_err("B4 has no visual");
    assert_eq!(error.code(), "missing_scene");
    assert_eq!(error.field(), "scenes");
    match &error {
        StoryboardError::MissingScene { offending } => {
            assert_eq!(offending.len(), 1);
            assert_eq!(offending[0], "B4");
        }
        other => panic!("expected a missing-scene refusal, got {other:?}"),
    }
    assert!(error.to_string().contains("B4"), "{error}");

    // An overrun spine names the scenes to cut: eight 12s scenes run 96,000 ms against 75,000 ms;
    // the upper bound is 82,500 ms, so B7 is the first crossing and B7/B8 are named.
    let mut over = scenes.clone();
    for scene in &mut over {
        scene.seconds = 12.0;
    }
    let over_answers = answers_for(&over);
    let error =
        film_storyboard::assemble("the burger persona demo film", 75_000, &over, &over_answers)
            .expect_err("96,000 ms cannot pass a 75,000 ms budget");
    assert_eq!(error.code(), "over_budget");
    assert_eq!(error.field(), "scenes");
    match &error {
        StoryboardError::Over {
            target_ms,
            actual_ms,
            offending,
            ..
        } => {
            assert_eq!(*target_ms, 75_000);
            assert_eq!(*actual_ms, 96_000);
            let ids: Vec<&str> = offending.iter().map(String::as_str).collect();
            assert_eq!(ids, ["B7", "B8"]);
        }
        other => panic!("expected an over-budget refusal, got {other:?}"),
    }
    let text = error.to_string();
    assert!(text.contains("B7") && text.contains("B8"), "{text}");

    // A spine far under tolerance names the shortfall and every scene id: 60,000 ms against
    // 75,000 ms is 7,500 ms short of the 67,500 ms floor.
    let mut short = scenes;
    for scene in &mut short {
        scene.seconds = 7.5;
    }
    let short_answers = answers_for(&short);
    let error = film_storyboard::assemble(
        "the burger persona demo film",
        75_000,
        &short,
        &short_answers,
    )
    .expect_err("60,000 ms cannot pass a 75,000 ms budget");
    assert_eq!(error.code(), "under_budget");
    assert_eq!(error.field(), "scenes");
    match &error {
        StoryboardError::Under {
            target_ms,
            actual_ms,
            short_by_ms,
            scenes,
        } => {
            assert_eq!(*target_ms, 75_000);
            assert_eq!(*actual_ms, 60_000);
            assert_eq!(*short_by_ms, 7_500);
            let ids: Vec<&str> = scenes.iter().map(String::as_str).collect();
            assert_eq!(ids, ["B1", "B2", "B3", "B4", "B5", "B6", "B7", "B8"]);
        }
        other => panic!("expected an under-budget refusal, got {other:?}"),
    }
    let text = error.to_string();
    assert!(text.contains("7500"), "the shortfall is named: {text}");
    assert!(
        text.contains("B1") && text.contains("B8"),
        "scene ids are named: {text}"
    );
}
