//! #2739 — the pure half of `produce.vo_pack`: validation, timing budgets and storyboard
//! alignment, proved without a model, a store or an HTTP stub.

use conveyor_produce::vo_pack::{
    DEFAULT_TOLERANCE_SECONDS, SceneInput, SceneMeasurement, StoryboardScene, align_to_storyboard,
    build_timing_manifest, validate_scenes,
};

fn scene(key: &str, text: &str, seconds: f64) -> SceneInput {
    SceneInput {
        key: key.to_owned(),
        text: text.to_owned(),
        seconds,
        has_supplied_audio: false,
    }
}

/// VOP-1.3 — duplicate keys, an empty scene list and a blank scene without audio are refused
/// with a field-scoped code; a blank scene with supplied audio is allowed.
/// @verify=VOP-1.3
#[test]
fn duplicate_empty_and_blank_scenes_are_refused() {
    // Duplicate key B1.
    let duplicate = vec![
        scene("B1", "Een korte regel", 2.0),
        scene("B1", "Nog een korte regel", 2.0),
    ];
    let refusal = validate_scenes(&duplicate).expect_err("a duplicate key is refused");
    assert!(!refusal.field.is_empty(), "the refusal is field-scoped");
    assert!(!refusal.code.is_empty(), "the refusal carries a code");
    assert_eq!(refusal.field, "scenes.1.key");
    assert_eq!(refusal.code, "duplicate");
    assert!(refusal.detail.contains("B1"), "{}", refusal.detail);

    // Empty scene list.
    let refusal = validate_scenes(&[]).expect_err("an empty scene list is refused");
    assert_eq!(refusal.field, "scenes");
    assert_eq!(refusal.code, "too_short");

    // Blank text and no supplied audio.
    let blank = vec![scene("B1", "   ", 2.0)];
    let refusal = validate_scenes(&blank).expect_err("blank text without audio is refused");
    assert_eq!(refusal.field, "scenes.0.text");
    assert_eq!(refusal.code, "too_short");
    assert!(refusal.detail.contains("B1"), "{}", refusal.detail);

    // Blank text with a supplied audio_document is accepted.
    let supplied = vec![SceneInput {
        key: "B1".to_owned(),
        text: String::new(),
        seconds: 2.0,
        has_supplied_audio: true,
    }];
    assert!(validate_scenes(&supplied).is_ok());

    let valid = vec![scene("B1", "Een korte regel", 2.0)];
    assert!(validate_scenes(&valid).is_ok());
}

/// VOP-2.2 — a scene over the duration tolerance or over the words-per-second ceiling is refused
/// naming the scene key and the measured and allowed values; no timing manifest is produced.
/// @verify=VOP-2.2
#[test]
fn over_budget_scene_is_refused_by_key() {
    // 12.0 second WAV for an 8 second scene at tolerance 0.5 (allowed 8.5 seconds).
    let scenes = vec![scene("B1", "Een korte regel", 8.0)];
    let measured = vec![SceneMeasurement {
        duration_seconds: 12.0,
        wav_document_id: "wav-b1".to_owned(),
    }];
    let refusal = build_timing_manifest("burger", &scenes, &measured, 0.5, None)
        .expect_err("12.0 seconds exceeds the allowed 8.5 seconds");
    assert_eq!(refusal.code, "over_budget");
    assert!(refusal.field.contains("B1"), "{}", refusal.field);
    assert!(refusal.detail.contains("B1"), "{}", refusal.detail);
    assert!(refusal.detail.contains("12"), "{}", refusal.detail);
    assert!(refusal.detail.contains("8.5"), "{}", refusal.detail);

    // 20 words in 5 seconds = 4 words/sec over max_words_per_second 3.0.
    let text = vec!["woord"; 20].join(" ");
    let scenes = vec![scene("B2", &text, 5.0)];
    let measured = vec![SceneMeasurement {
        duration_seconds: 5.0,
        wav_document_id: "wav-b2".to_owned(),
    }];
    let refusal = build_timing_manifest(
        "burger",
        &scenes,
        &measured,
        DEFAULT_TOLERANCE_SECONDS,
        Some(3.0),
    )
    .expect_err("4 words/sec exceeds the 3.0 limit");
    assert_eq!(refusal.code, "over_budget");
    assert!(refusal.field.contains("B2"), "{}", refusal.field);
    assert!(refusal.detail.contains("B2"), "{}", refusal.detail);
    assert!(refusal.detail.contains("4"), "{}", refusal.detail);
    assert!(refusal.detail.contains("3"), "{}", refusal.detail);
    // Both calls returned Err, so no timing manifest exists to store.
}

/// VOP-3.1 — narration keys must equal the storyboard scene set (naming missing and extra keys)
/// and a matching set is returned in storyboard order.
/// @verify=VOP-3.1
#[test]
fn narration_keys_must_match_storyboard_keys() {
    let storyboard = vec![
        StoryboardScene {
            key: "B1".to_owned(),
            seconds: 8.0,
        },
        StoryboardScene {
            key: "B2".to_owned(),
            seconds: 8.0,
        },
        StoryboardScene {
            key: "B3".to_owned(),
            seconds: 8.0,
        },
    ];
    let narration = vec![
        scene("B1", "Een korte regel", 8.0),
        scene("B3", "Nog een regel", 8.0),
        scene("B9", "Een extra regel", 8.0),
    ];
    let refusal = align_to_storyboard(&narration, &storyboard).expect_err("the key sets differ");
    assert_eq!(refusal.code, "key_mismatch");
    assert!(
        refusal.detail.contains("missing") && refusal.detail.contains("B2"),
        "the refusal names the missing key: {}",
        refusal.detail
    );
    assert!(
        refusal.detail.contains("extra") && refusal.detail.contains("B9"),
        "the refusal names the extra key: {}",
        refusal.detail
    );

    // An aligned set comes back in storyboard order, never narration order.
    let reordered = vec![
        scene("B3", "Derde", 8.0),
        scene("B1", "Eerste", 8.0),
        scene("B2", "Tweede", 8.0),
    ];
    let aligned = align_to_storyboard(&reordered, &storyboard).expect("the keys match");
    let keys: Vec<&str> = aligned.iter().map(|row| row.key.as_str()).collect();
    assert_eq!(keys, ["B1", "B2", "B3"]);
}

/// VOP-3.2 — a scene's seconds disagreeing with the storyboard is refused with a field-scoped
/// code naming the scene key and both values.
/// @verify=VOP-3.2
#[test]
fn scene_seconds_mismatch_is_refused_by_key() {
    let storyboard = vec![StoryboardScene {
        key: "B1".to_owned(),
        seconds: 8.0,
    }];
    let narration = vec![scene("B1", "Een korte regel", 10.0)];
    let refusal = align_to_storyboard(&narration, &storyboard)
        .expect_err("10 seconds disagrees with the 8 second storyboard scene");
    assert_eq!(refusal.code, "storyboard_mismatch");
    assert!(!refusal.field.is_empty(), "the refusal is field-scoped");
    assert!(refusal.field.contains("seconds"), "{}", refusal.field);
    assert!(refusal.detail.contains("B1"), "{}", refusal.detail);
    assert!(refusal.detail.contains("8"), "{}", refusal.detail);
    assert!(refusal.detail.contains("10"), "{}", refusal.detail);
}
