//! #2775 — `speech.voices`: the Qwen3-TTS speaker catalogue as a registered read.
//!
//! Three properties, one per acceptance criterion: the catalogue is the nine CustomVoice
//! speakers the live TTS host accepts with exactly one default (`aiden`); every row carries
//! its documented language and gender; and an input carrying a member the action did not
//! declare is refused as invalid, not run.
//!
//! `cargo test -p conveyor-actions --test speech_voices`.

use conveyor_actions::produce::VoicesIn;
use conveyor_actions::registry;
use conveyor_produce::speech;
use serde_json::json;

/// QVOICES.1 — the catalogue is the nine served speakers with one default.
/// @verify=QVOICES.1
#[test]
fn voices_one_default() {
    let catalogue = speech::catalogue();
    assert_eq!(
        catalogue.len(),
        9,
        "the live Qwen3-TTS CustomVoice set is nine speakers"
    );

    let defaults = catalogue
        .iter()
        .filter(|row| row.default)
        .map(|row| row.id.as_str())
        .collect::<Vec<_>>();
    assert_eq!(defaults, vec!["aiden"], "exactly one default, aiden");
    assert_eq!(speech::DEFAULT_VOICE, "aiden");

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
    assert_eq!(unique.len(), 9, "no duplicate ids");

    // The action is registered, as an internal read a member may call.
    let spec = registry()
        .get("speech.voices")
        .expect("speech.voices is registered");
    assert_eq!(spec.effect.as_str(), "read");
    assert_eq!(spec.scope_names(), vec!["capabilities:read"]);
    assert!(spec.idempotent, "a constant read is idempotent");
}

/// QVOICES.2 — every row carries its documented language and gender.
/// @verify=QVOICES.2
#[test]
fn voices_language_gender() {
    let catalogue = speech::catalogue();

    let expected = [
        ("aiden", "Aiden", "English", "M"),
        ("dylan", "Dylan", "Beijing dialect", "M"),
        ("eric", "Eric", "Sichuan dialect", "M"),
        ("ono_anna", "Ono Anna", "Japanese", "F"),
        ("ryan", "Ryan", "English", "M"),
        ("serena", "Serena", "Mandarin Chinese", "F"),
        ("sohee", "Sohee", "Korean", "F"),
        ("uncle_fu", "Uncle Fu", "Mandarin Chinese", "M"),
        ("vivian", "Vivian", "Mandarin Chinese", "F"),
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
            "Beijing dialect",
            "English",
            "Japanese",
            "Korean",
            "Mandarin Chinese",
            "Sichuan dialect",
        ],
        "the speakers' explicit language groups"
    );
}

/// QVOICES.3 — the action refuses input it did not declare.
/// @verify=QVOICES.3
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
        .get("speech.voices")
        .expect("speech.voices is registered");
    assert_eq!(
        spec.input_schema()["additionalProperties"],
        json!(false),
        "the input schema closes the object"
    );
}
