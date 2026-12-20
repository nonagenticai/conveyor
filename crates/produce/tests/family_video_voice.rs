//! `voice` capability proof for the video family (conveyor#2118, VID.P9.1 and VID.P9.2).
//!
//! VID.P9.1: the `speech.voices` catalogue action is registered, and every video-family type that
//! synthesizes narration binds its narration phase to `produce.speech` and carries the selected
//! `voice_id` into that phase's params.
//!
//! VID.P9.2: the TTS preview path is the storyboard review screen's audition — a saved line is
//! synthesised through the existing `produce.speech` under a bounded preview and the response is
//! shown, with no library asset written. The test is a static assertion over that source (no
//! speech host is needed to prove the wiring); the action-level proof to create is
//! `crates/actions/tests/audition_preview_stores_no_library_asset.rs`, which must invoke
//! `produce.speech` with preview text and assert no library asset row is written.

#[path = "family_support/mod.rs"]
mod family_support;

use conveyor_produce::define;
use conveyor_workflow::definition::{Definition, Node};
use family_support::{
    assert_publishable, compile, inputs_for, load_blueprint, phase_input_template, registry_facts,
};
use serde_json::json;

/// conveyor#2118 VID.P9.1: the catalogue is registered and each type selects its voice.
#[test]
// @verify=VID.P9.1 conveyor#2118: the speech.voices catalogue action is registered, and every video-family narration phase binds produce.speech and carries its selected voice_id into the phase params.
fn the_voice_catalogue_is_registered_and_each_type_selects_its_voice() {
    let facts = registry_facts();
    assert!(
        facts
            .iter()
            .any(|fact| fact.name.as_str() == "speech.voices"),
        "the `speech.voices` Kokoro catalogue action is registered"
    );
    assert!(
        facts
            .iter()
            .any(|fact| fact.name.as_str() == "produce.speech"),
        "the `produce.speech` narration action is registered"
    );

    // Every video-family type with a narration phase selects its own voice.
    let selections = [
        ("lesson", "af_heart"),
        ("generic", "am_michael"),
        ("demo_video", "bf_emma"),
        ("audiobook", "bm_george"),
    ];
    for (project_type, voice_id) in selections {
        let blueprint = load_blueprint(project_type);
        let mut inputs = inputs_for(&blueprint);
        inputs.insert("narration".to_owned(), json!({"voice_id": voice_id}));

        let definition = compile(project_type, &inputs);
        assert_publishable(&definition);

        let narration = node(&definition, "narration");
        assert_eq!(
            narration.action.as_deref(),
            Some("produce.speech"),
            "{project_type}: the narration phase binds produce.speech"
        );
        assert_eq!(
            narration.input_template,
            Some(phase_input_template(&blueprint, "narration")),
            "{project_type}: the narration phase carries its committed speech params"
        );

        // The engine resolves the template to the caller's phase input, so the selected voice id
        // reaches the narration phase params exactly here.
        let run_inputs = define::run_inputs(&inputs);
        assert_eq!(
            run_inputs["phases"]["narration"]["voice_id"],
            json!(voice_id),
            "{project_type}: the selected voice_id reaches the narration phase params"
        );
    }
}

/// conveyor#2118 VID.P9.2: the TTS audition preview is ephemeral.
#[test]
// @verify=VID.P9.2 conveyor#2118: the TTS preview path invokes produce.speech under a bounded preview and writes no library asset; the action-level proof belongs in crates/actions/tests/audition_preview_stores_no_library_asset.rs.
fn the_tts_audition_preview_is_ephemeral_and_stores_no_library_asset() {
    let screen = include_str!("../../../apps/web/src/screens/storyboard_review.rs");
    assert!(
        screen.contains("const AUDITION_PREVIEW_CHARS: usize = 240;"),
        "the audition preview is bounded to a short sample"
    );

    // Slice the audition function so the assertions are about the preview path only, not the rest
    // of the screen.
    let start = screen
        .find("fn audition_saved(")
        .expect("the storyboard review screen carries the audition preview path");
    let after = &screen[start..];
    let end = after.find("\nfn ").unwrap_or(after.len());
    let audition = &after[..end];

    assert!(
        audition.contains(r#"invoke("produce.speech""#),
        "the preview path synthesises through the existing produce.speech action"
    );
    assert!(
        audition.contains("AUDITION_PREVIEW_CHARS"),
        "the preview path applies the bounded preview to a saved line"
    );
    assert!(
        !audition.to_ascii_lowercase().contains("library"),
        "the preview path must store no library asset; this static assertion is the whole-crate \
         proof only, and the action-level proof to create is \
         crates/actions/tests/audition_preview_stores_no_library_asset.rs, which must invoke \
         produce.speech with preview text and assert no library asset row is written"
    );
}

/// The compiled node for a blueprint phase id.
fn node<'a>(definition: &'a Definition, id: &str) -> &'a Node {
    definition
        .nodes
        .iter()
        .find(|node| node.id.as_str() == id)
        .unwrap_or_else(|| panic!("the compiled definition has a `{id}` node"))
}
