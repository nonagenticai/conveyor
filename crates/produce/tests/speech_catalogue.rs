//! #2775, #3530 — the speech voice catalogue in `conveyor_produce::speech`.
//!
//! `cargo test -p conveyor-produce --test speech_catalogue`.

use conveyor_produce::speech;

/// QVOICES.4 — the pure catalogue is the nine Qwen speakers plus the Piper Dutch voice, no prefix rule.
/// @verify=QVOICES.4
#[test]
fn the_catalogue_is_the_served_speaker_set() {
    assert_eq!(speech::VOICE_IDS.len(), 10);
    let ids = speech::catalogue()
        .into_iter()
        .map(|row| row.id)
        .collect::<Vec<_>>();
    assert_eq!(
        ids,
        speech::VOICE_IDS,
        "the rows are the constant, in order"
    );
    assert_eq!(speech::DEFAULT_VOICE, "aiden");
}

#[test]
fn a_name_is_the_explicit_speaker_name() {
    assert_eq!(speech::name_of("aiden"), "Aiden");
    assert_eq!(speech::name_of("ono_anna"), "Ono Anna");
    assert_eq!(speech::name_of("uncle_fu"), "Uncle Fu");
    // Unknown ids stay total and are visibly outside the served set.
    assert_eq!(speech::name_of("af_heart"), "Other");
}
