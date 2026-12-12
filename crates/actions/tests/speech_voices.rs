//! #2345 — `produce.speech_voices`: the canonical Kokoro catalogue as a registered read.
//!
//! Three properties, one per acceptance criterion: the catalogue is 54 voices with exactly one
//! default (`af_heart`); every row's language and gender follow its two-letter id prefix across
//! nine language groups; and an input carrying a member the action did not declare is refused as
//! invalid, not run.
//!
//! `cargo test -p conveyor-actions --test speech_voices`.

use conveyor_actions::produce::VoicesIn;
use conveyor_actions::registry;
use conveyor_produce::speech;
use serde_json::json;

/// VOICES.1 — the catalogue is returned with one default.
/// @verify=VOICES.1
#[test]
fn voices_one_default() {
    let catalogue = speech::catalogue();
    assert_eq!(catalogue.len(), 54, "the live kokoro set is 54 voices");

    let defaults = catalogue
        .iter()
        .filter(|row| row.default)
        .map(|row| row.id.as_str())
        .collect::<Vec<_>>();
    assert_eq!(defaults, vec!["af_heart"], "exactly one default, af_heart");
    assert_eq!(speech::DEFAULT_VOICE, "af_heart");

    // The source constant is sorted and unique; the served rows keep that order.
    let ids = catalogue
        .iter()
        .map(|row| row.id.as_str())
        .collect::<Vec<_>>();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    assert_eq!(ids, sorted, "the catalogue is in id order");
    let mut unique = ids.clone();
    unique.dedup();
    assert_eq!(unique.len(), 54, "no duplicate ids");

    // The action is registered, as an internal read a member may call.
    let spec = registry()
        .get("produce.speech_voices")
        .expect("produce.speech_voices is registered");
    assert_eq!(spec.effect.as_str(), "read");
    assert_eq!(spec.scope_names(), vec!["capabilities:read"]);
    assert!(spec.idempotent, "a constant read is idempotent");
}

/// VOICES.2 — every voice carries its language and gender.
/// @verify=VOICES.2
#[test]
fn voices_language_gender() {
    let catalogue = speech::catalogue();

    // One row per prefix pins the display name rule and the full prefix map.
    let expected = [
        ("af_bella", "Bella", "American English", "F"),
        ("am_santa", "Santa", "American English", "M"),
        ("bf_emma", "Emma", "British English", "F"),
        ("bm_george", "George", "British English", "M"),
        ("ef_dora", "Dora", "Spanish", "F"),
        ("em_alex", "Alex", "Spanish", "M"),
        ("ff_siwis", "Siwis", "French", "F"),
        ("hf_alpha", "Alpha", "Hindi", "F"),
        ("hm_psi", "Psi", "Hindi", "M"),
        ("if_sara", "Sara", "Italian", "F"),
        ("im_nicola", "Nicola", "Italian", "M"),
        ("jf_gongitsune", "Gongitsune", "Japanese", "F"),
        ("jm_kumo", "Kumo", "Japanese", "M"),
        ("pf_dora", "Dora", "Portuguese", "F"),
        ("pm_santa", "Santa", "Portuguese", "M"),
        ("zf_xiaobei", "Xiaobei", "Mandarin Chinese", "F"),
        ("zm_yunyang", "Yunyang", "Mandarin Chinese", "M"),
    ];
    for (id, name, language, gender) in expected {
        let row = catalogue
            .iter()
            .find(|row| row.id == id)
            .unwrap_or_else(|| panic!("{id} is in the catalogue"));
        assert_eq!(row.name, name, "{id} name");
        assert_eq!(row.language, language, "{id} language");
        assert_eq!(row.gender, gender, "{id} gender");
    }

    let mut languages = catalogue
        .iter()
        .map(|row| row.language.as_str())
        .collect::<Vec<_>>();
    languages.sort_unstable();
    languages.dedup();
    assert_eq!(
        languages,
        [
            "American English",
            "British English",
            "French",
            "Hindi",
            "Italian",
            "Japanese",
            "Mandarin Chinese",
            "Portuguese",
            "Spanish",
        ],
        "nine language groups, each derived from the id prefix"
    );
}

/// VOICES.3 — the action refuses input it did not declare.
/// @verify=VOICES.3
#[test]
fn voices_rejects_unknown() {
    let empty = serde_json::from_value::<VoicesIn>(json!({}));
    assert!(empty.is_ok(), "the empty object is the declared shape");

    let refused = serde_json::from_value::<VoicesIn>(json!({"voice": "af_heart"}));
    let error = refused.expect_err("an undeclared member is refused");
    assert!(
        error.to_string().contains("unknown field"),
        "the refusal names the unknown member: {error}"
    );

    // The engine validates against the generated schema before deserialising; that schema
    // closes the object, so the refusal is the action's contract, not only serde's.
    let spec = registry()
        .get("produce.speech_voices")
        .expect("produce.speech_voices is registered");
    assert_eq!(
        spec.input_schema()["additionalProperties"],
        json!(false),
        "the input schema closes the object"
    );
}
