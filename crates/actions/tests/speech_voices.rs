//! #2775 — `speech.voices`: the Qwen3-TTS speaker catalogue as a registered read.
//!
//! Three properties, one per acceptance criterion: the catalogue is the nine CustomVoice
//! speakers the live TTS host accepts with exactly one default (`aiden`); every row carries
//! its documented language and gender; and an input carrying a member the action did not
//! declare is refused as invalid, not run.
//!
//! `cargo test -p conveyor-actions --test speech_voices`.

use conveyor_actions::integrations::audio::{
    SpeechIn, VOICE_LANGUAGE_UNSUPPORTED, plan_speech, speech_request_body,
};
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

fn speech_in(text: &str, voice: Option<&str>, language: Option<&str>) -> SpeechIn {
    SpeechIn {
        text: text.to_owned(),
        voice: voice.map(str::to_owned),
        speed: None,
        voice_acting: None,
        lexicon: None,
        language: language.map(str::to_owned),
    }
}

/// DF-U4.1 — every voice carries its BCP-47 language code; a supported language selects a voice
/// for it and an unsupported language (Dutch on the Qwen3-TTS catalogue) is refused
/// `voice_language_unsupported` before any synthesis call.
/// @verify=DF-U4.1
#[test]
fn language_selects_a_voice_and_refuses_unsupported() {
    // speech.voices exposes the language: every catalogue row carries a BCP-47 code, and the
    // action's served output schema carries the language field.
    let catalogue = speech::catalogue();
    for row in &catalogue {
        assert!(
            !row.language_code.is_empty() && row.language_code.contains('-'),
            "{} carries a BCP-47 language code: {:?}",
            row.id,
            row.language_code
        );
    }
    let codes = speech::language_codes();
    assert_eq!(
        codes,
        ["en-US", "ja-JP", "ko-KR", "zh-CN"],
        "four language codes, sorted"
    );
    let voices_out = registry()
        .get("speech.voices")
        .expect("speech.voices is registered")
        .output_schema()
        .to_string();
    assert!(
        voices_out.contains("\"language_code\""),
        "speech.voices exposes each voice's language_code: {voices_out}"
    );
    assert!(
        voices_out.contains("\"languages\""),
        "speech.voices exposes the supported language list: {voices_out}"
    );
    let default = catalogue
        .iter()
        .find(|row| row.id == "aiden")
        .expect("aiden is in the catalogue");
    assert_eq!(default.language_code, "en-US");

    // A supported language selects a voice for it and passes the canonical language through.
    let plan = plan_speech(&speech_in("Good morning", None, Some("ja-JP")))
        .expect("ja-JP is in the Qwen3-TTS catalogue");
    assert_eq!(plan.language.as_deref(), Some("ja-JP"));
    assert_eq!(plan.voice.as_deref(), Some("ono_anna"));
    let body = speech_request_body(&speech_in("Good morning", None, Some("ja-JP")))
        .expect("the supported request is prepared");
    assert_eq!(body["language"], json!("ja-JP"));
    assert_eq!(body["voice"], json!("ono_anna"));

    // A bare primary subtag resolves to the default voice's language.
    let plan = plan_speech(&speech_in("Good morning", None, Some("en"))).expect("en is supported");
    assert_eq!(plan.language.as_deref(), Some("en-US"));
    assert_eq!(plan.voice.as_deref(), Some("aiden"));

    // An unsupported language fails fast as voice_language_unsupported — no synthesis is called.
    for language in ["nl-NL", "nl", "de-DE"] {
        let error = plan_speech(&speech_in("Goedemorgen", None, Some(language)))
            .expect_err("the Qwen3-TTS catalogue speaks no Dutch or German");
        assert_eq!(error.status, 422, "{error:?}");
        assert_eq!(error.code, VOICE_LANGUAGE_UNSUPPORTED, "{error:?}");
        assert!(
            error.detail.contains("voice_language_unsupported"),
            "the detail names the refusal: {}",
            error.detail
        );
        assert!(
            error.detail.contains(language),
            "the detail names the requested language: {}",
            error.detail
        );
        assert!(
            error
                .detail
                .contains("supported languages: en-US, ja-JP, ko-KR, zh-CN"),
            "the detail names the supported languages: {}",
            error.detail
        );
        assert!(
            speech_request_body(&speech_in("Goedemorgen", None, Some(language))).is_err(),
            "no request body is prepared for an unsupported language"
        );
    }

    // An explicit voice that does not speak the requested language is refused the same way.
    let error = plan_speech(&speech_in("Goedemorgen", Some("aiden"), Some("nl-NL")))
        .expect_err("aiden speaks English, not Dutch");
    assert_eq!(error.code, VOICE_LANGUAGE_UNSUPPORTED);
    assert!(error.detail.contains("aiden"), "{}", error.detail);

    // The matching explicit voice is kept; an absent language keeps the caller's fields.
    let plan = plan_speech(&speech_in("Good morning", Some("aiden"), Some("en-US")))
        .expect("aiden speaks en-US");
    assert_eq!(plan.voice.as_deref(), Some("aiden"));
    assert_eq!(plan.language.as_deref(), Some("en-US"));
    let plan = plan_speech(&speech_in("Good morning", Some("aiden"), None))
        .expect("no language keeps the existing behaviour");
    assert_eq!(plan.voice.as_deref(), Some("aiden"));
    assert_eq!(plan.language, None);

    // The action schema admits the optional language member and keeps it optional.
    let spec = registry()
        .get("produce.speech")
        .expect("produce.speech is registered");
    let schema = spec.input_schema();
    assert_eq!(
        schema["properties"]["language"]["type"],
        json!("string"),
        "the served schema declares language: {schema}"
    );
    assert_eq!(
        schema["required"],
        json!(["text"]),
        "language stays optional and text stays required"
    );
    let parsed = serde_json::from_value::<SpeechIn>(json!({
        "text": "Good morning",
        "language": "en-US"
    }));
    assert!(parsed.is_ok(), "SpeechIn accepts language: {parsed:?}");
}
