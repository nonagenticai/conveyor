//! #2775 — `speech.voices`: the Qwen3-TTS speaker catalogue as a registered read.
//!
//! Three properties, one per acceptance criterion: the catalogue is the nine CustomVoice
//! speakers plus the Piper Dutch voice the live TTS host accepts with exactly one default
//! (`aiden`); every row carries its documented language and gender; and an input carrying a
//! member the action did not declare is refused as invalid, not run.
//!
//! `cargo test -p conveyor-actions --test speech_voices`.

use crate::support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use conveyor_actions::integrations::audio::{
    SpeechIn, SpeechProvider, VOICE_LANGUAGE_UNSUPPORTED, plan_speech, plan_speech_with_provider,
    speech_request_body, speech_request_body_with_provider,
};
use conveyor_actions::invoke::{Authority, InvokeRequest};
use conveyor_actions::produce::VoicesIn;
use conveyor_actions::registry;
use conveyor_auth::Role;
use conveyor_produce::speech;
use serde_json::{Value, json};

/// QVOICES.1 — the catalogue is the nine served speakers with one default.
/// @verify=QVOICES.1
#[test]
fn voices_one_default() {
    let catalogue = speech::catalogue();
    assert_eq!(
        catalogue.len(),
        10,
        "the nine Qwen3-TTS CustomVoice speakers plus the Piper Dutch voice"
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
    assert_eq!(unique.len(), 10, "no duplicate ids");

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
        ("nl_NL-pim-medium", "Pim", "Dutch", "M"),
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
            "Dutch",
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
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn language_selects_a_voice_and_refuses_unsupported() {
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
        ["en-US", "ja-JP", "ko-KR", "nl-NL", "zh-CN"],
        "five language codes, sorted"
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

    // Dutch selects the Piper Dutch voice from the catalogue.
    let plan = plan_speech(&speech_in("Goedemorgen", None, Some("nl-NL")))
        .expect("nl-NL is in the speech catalogue");
    assert_eq!(plan.language.as_deref(), Some("nl-NL"));
    assert_eq!(plan.voice.as_deref(), Some("nl_NL-pim-medium"));
    let body = speech_request_body(&speech_in("Goedemorgen", None, Some("nl-NL")))
        .expect("the Dutch request is prepared");
    assert_eq!(body["language"], json!("nl-NL"));
    assert_eq!(body["voice"], json!("nl_NL-pim-medium"));
    let plan = plan_speech(&speech_in("Goedemorgen", None, Some("nl"))).expect("nl is supported");
    assert_eq!(plan.language.as_deref(), Some("nl-NL"));
    assert_eq!(plan.voice.as_deref(), Some("nl_NL-pim-medium"));

    // An unsupported language fails fast as voice_language_unsupported — no synthesis is called.
    for language in ["de-DE", "fr-FR", "es-ES"] {
        let error = plan_speech(&speech_in("Guten Morgen", None, Some(language)))
            .expect_err("the catalogue speaks no German, French or Spanish");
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
                .contains("supported languages: en-US, ja-JP, ko-KR, nl-NL, zh-CN"),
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

    // ── A tenant-configured provider is the authority for its own language (#2711 P4) ──
    let dutch = SpeechProvider {
        language: Some("nl-NL".to_owned()),
        voice: Some("nl_NL-xander".to_owned()),
    };
    // nl-NL is accepted, selecting the provider's voice and passing its language through.
    let plan =
        plan_speech_with_provider(&speech_in("Goedemorgen", None, Some("nl-NL")), Some(&dutch))
            .expect("the configured Dutch provider speaks nl-NL");
    assert_eq!(plan.language.as_deref(), Some("nl-NL"));
    assert_eq!(plan.voice.as_deref(), Some("nl_NL-xander"));
    // A bare primary subtag matches the provider's regional tag.
    let plan = plan_speech_with_provider(&speech_in("Goedemorgen", None, Some("nl")), Some(&dutch))
        .expect("nl matches nl-NL"); // bare primary subtag
    assert_eq!(plan.language.as_deref(), Some("nl-NL"));
    assert_eq!(plan.voice.as_deref(), Some("nl_NL-xander"));
    // Matching is case-insensitive, with `_` folded to `-`.
    let plan =
        plan_speech_with_provider(&speech_in("Goedemorgen", None, Some("NL-nl")), Some(&dutch))
            .expect("NL-nl matches nl-NL");
    assert_eq!(plan.language.as_deref(), Some("nl-NL"));
    assert_eq!(plan.voice.as_deref(), Some("nl_NL-xander"));
    // A caller-named voice wins over the provider's default.
    let plan = plan_speech_with_provider(
        &speech_in("Goedemorgen", Some("nl_NL-custom"), Some("nl-NL")),
        Some(&dutch),
    )
    .expect("the caller's voice is kept");
    assert_eq!(plan.voice.as_deref(), Some("nl_NL-custom"));
    // A mismatching language is refused with the provider named — never mapped onto the static
    // catalogue even when the requested language is in it (en-US).
    for language in ["de-DE", "en-US"] {
        let error = plan_speech_with_provider(
            &speech_in("Goedemorgen", None, Some(language)),
            Some(&dutch),
        )
        .expect_err("the Dutch provider speaks only nl-NL");
        assert_eq!(error.status, 422, "{error:?}");
        assert_eq!(error.code, VOICE_LANGUAGE_UNSUPPORTED, "{error:?}");
        assert!(error.detail.contains(language), "{}", error.detail);
        assert!(error.detail.contains("nl-NL"), "{}", error.detail);
        assert!(error.detail.contains("nl_NL-xander"), "{}", error.detail);
        assert!(
            error.detail.contains("supported languages: nl-NL"),
            "{}",
            error.detail
        );
        assert!(
            speech_request_body_with_provider(
                &speech_in("Goedemorgen", None, Some(language)),
                Some(&dutch)
            )
            .is_err(),
            "no request body is prepared for a mismatching language"
        );
    }
    // The prepared body carries the provider's voice and language.
    let body = speech_request_body_with_provider(
        &speech_in("Goedemorgen", None, Some("nl-NL")),
        Some(&dutch),
    )
    .expect("the matching request is prepared");
    assert_eq!(body["voice"], json!("nl_NL-xander"));
    assert_eq!(body["language"], json!("nl-NL"));
    // With no provider (or a provider with no language) the static catalogue supplies the
    // Dutch voice.
    let plan = plan_speech_with_provider(&speech_in("Goedemorgen", None, Some("nl-NL")), None)
        .expect("without a provider nl-NL selects the static Dutch voice");
    assert_eq!(plan.voice.as_deref(), Some("nl_NL-pim-medium"));
    let voice_only = SpeechProvider {
        language: None,
        voice: Some("aiden".to_owned()),
    };
    let plan = plan_speech_with_provider(
        &speech_in("Good morning", None, Some("en-US")),
        Some(&voice_only),
    )
    .expect("a provider without a language delegates to the static catalogue");
    assert_eq!(plan.voice.as_deref(), Some("aiden"));
    let plan = plan_speech_with_provider(
        &speech_in("Goedemorgen", None, Some("nl-NL")),
        Some(&voice_only),
    )
    .expect("a provider without a language delegates to the static Dutch voice");
    assert_eq!(plan.voice.as_deref(), Some("nl_NL-pim-medium"));

    // ── The provider path end to end through invoke_external ──
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    seal_licence_token(&pg, &seeded).await;
    let stub = stub_speech_host().await;
    support::register_service_endpoint(&pg, seeded.tenant, "tts", &stub.base, None).await;
    let running = support::Running::start(&pg).await;

    // Without a registered provider, nl-NL reaches the host with the static Dutch voice.
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        speech_request(&seeded, json!({"text": "Goedemorgen", "language": "nl-NL"})),
    )
    .await
    .expect("the static Dutch voice synthesises nl-NL");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(
        stub.hits.load(Ordering::SeqCst),
        1,
        "the host was called once with the static Dutch voice"
    );
    let recorded = stub
        .bodies
        .lock()
        .expect("the bodies lock")
        .first()
        .cloned()
        .expect("the recorded static Dutch body");
    assert_eq!(recorded["voice"], json!("nl_NL-pim-medium"));
    assert_eq!(recorded["language"], json!("nl-NL"));

    // Register the tenant's Dutch provider through service_endpoint.set. The action keeps the
    // destination https-only; the test then points the stored loopback row at the stub, as the
    // other studio stubs do.
    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "tts",
                "destination_url": "https://tts.stub.example/",
                "model": "qwen3-tts-test",
                "token": "test-tts-token",
                "settings": {"language": "nl-NL", "voice": "nl_NL-xander"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["service"], json!("tts"));
    sqlx::query(
        "ALTER TABLE tenant_service_endpoint
         DROP CONSTRAINT IF EXISTS tenant_service_endpoint_url_shape",
    )
    .execute(&pg.super_pool)
    .await
    .expect("drop the https-only shape for the loopback stub row");
    sqlx::query(
        "UPDATE tenant_service_endpoint SET destination_url = $1
          WHERE tenant_id = $2 AND service = 'tts'",
    )
    .bind(&stub.base)
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("point the tenant tts endpoint at the loopback stub");
    let (status, body) = running
        .invoke(
            "service_endpoint.get",
            "dev:alice",
            json!({"service": "tts"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body["output"]["settings"],
        json!({"language": "nl-NL", "voice": "nl_NL-xander"})
    );

    // The same nl-NL request now reaches the Dutch provider with its voice.
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        speech_request(&seeded, json!({"text": "Goedemorgen", "language": "nl-NL"})),
    )
    .await
    .expect("the Dutch provider synthesises nl-NL");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(
        stub.hits.load(Ordering::SeqCst),
        2,
        "the configured provider was called once more"
    );
    let recorded = stub
        .bodies
        .lock()
        .expect("the bodies lock")
        .last()
        .cloned()
        .expect("the recorded synthesis body");
    assert_eq!(recorded["voice"], json!("nl_NL-xander"));
    assert_eq!(recorded["language"], json!("nl-NL"));
    assert_eq!(recorded["text"], json!("Goedemorgen"));
    assert!(
        outcome.body["output"]["document"]["id"].as_str().is_some(),
        "the synthesis stored a document: {}",
        outcome.body
    );

    // A language the Dutch provider does not speak is refused with no further synthesis call.
    let error = conveyor_actions::invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        speech_request(
            &seeded,
            json!({"text": "Guten Morgen", "language": "de-DE"}),
        ),
    )
    .await
    .expect_err("the Dutch provider speaks no German");
    assert_eq!(error.status, 422, "{error:?}");
    assert_eq!(error.code, VOICE_LANGUAGE_UNSUPPORTED, "{error:?}");
    assert!(error.detail.contains("de-DE"), "{}", error.detail);
    assert!(error.detail.contains("nl-NL"), "{}", error.detail);
    assert_eq!(
        stub.hits.load(Ordering::SeqCst),
        2,
        "the mismatch is refused before any synthesis call"
    );
}

/// DV2-1.1 — speech.voices runs and lists the Dutch Piper voice and the nl-NL language.
/// @verify=DV2-1.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dutch_voice_is_listed_with_nl_language() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dv2-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let (status, body) = running
        .invoke("speech.voices", "dev:alice", json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    let output = &body["output"];
    let dutch = output["voices"]
        .as_array()
        .expect("voices")
        .iter()
        .find(|row| row["id"] == json!("nl_NL-pim-medium"))
        .unwrap_or_else(|| panic!("the Dutch voice is listed: {output}"));
    assert_eq!(dutch["name"], json!("Pim"));
    assert_eq!(dutch["language"], json!("Dutch"));
    assert_eq!(dutch["language_code"], json!("nl-NL"));
    assert_eq!(dutch["gender"], json!("M"));
    assert_eq!(dutch["default"], json!(false));
    assert!(
        output["languages"]
            .as_array()
            .is_some_and(|rows| rows.iter().any(|row| row == "nl-NL")),
        "the supported languages include nl-NL: {output}"
    );
}

/// DV2-1.2 — a Dutch language request selects the Piper Dutch voice; an unsupported language
/// is still refused before synthesis.
/// @verify=DV2-1.2
#[test]
fn dutch_language_selects_the_dutch_voice_and_unsupported_still_refuses() {
    let plan = plan_speech(&speech_in("Goedemorgen", None, Some("nl-NL")))
        .expect("nl-NL is in the speech catalogue");
    assert_eq!(plan.language.as_deref(), Some("nl-NL"));
    assert_eq!(plan.voice.as_deref(), Some("nl_NL-pim-medium"));
    let body = speech_request_body(&speech_in("Goedemorgen", None, Some("nl-NL")))
        .expect("the Dutch request body is prepared");
    assert_eq!(body["language"], json!("nl-NL"));
    assert_eq!(body["voice"], json!("nl_NL-pim-medium"));

    let error = plan_speech(&speech_in("Guten Morgen", None, Some("de-DE")))
        .expect_err("de-DE has no catalogue voice");
    assert_eq!(error.status, 422);
    assert_eq!(error.code, VOICE_LANGUAGE_UNSUPPORTED);
    assert!(error.detail.contains("de-DE"), "{}", error.detail);
    assert!(
        error
            .detail
            .contains("supported languages: en-US, ja-JP, ko-KR, nl-NL, zh-CN"),
        "{}",
        error.detail
    );
}

/// DV2-1.3 — the body planner used by vo_pack and demo_film selects the Dutch voice from
/// `language: nl-NL` and keeps the other language selections unchanged.
/// @verify=DV2-1.3
#[test]
fn dutch_voice_reaches_vo_pack_and_demo_film_planning() {
    let body =
        speech_request_body_with_provider(&speech_in("Goedemorgen", None, Some("nl-NL")), None)
            .expect("the static Dutch voice is selected");
    assert_eq!(body["voice"], json!("nl_NL-pim-medium"));
    assert_eq!(body["language"], json!("nl-NL"));

    for (language, voice) in [
        ("en-US", "aiden"),
        ("ja-JP", "ono_anna"),
        ("ko-KR", "sohee"),
        ("zh-CN", "dylan"),
    ] {
        let body =
            speech_request_body_with_provider(&speech_in("Hello", None, Some(language)), None)
                .unwrap_or_else(|error| panic!("{language}: {error:?}"));
        assert_eq!(body["voice"], json!(voice), "{language}");
        assert_eq!(body["language"], json!(language), "{language}");
    }
}

fn speech_request(seeded: &support::Seeded, input: Value) -> InvokeRequest {
    InvokeRequest {
        action: "produce.speech".to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: seeded.user_id,
        actor_kind: "service".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: Some("speech-voices".to_owned()),
        trace_id: None,
        depth: 0,
        app_key: "conveyor".to_owned(),
        usage: None,
        credential_alias: None,
    }
}

fn base64(bytes: &[u8]) -> String {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// A complete RIFF/WAVE file declaring exactly `seconds` at 8 kHz 8-bit mono.
fn wav_seconds(seconds: f64) -> Vec<u8> {
    let data_len = (seconds * 8000.0).round() as u32;
    let mut bytes = Vec::with_capacity(44 + data_len as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
    bytes.extend_from_slice(b"WAVE");
    bytes.extend_from_slice(b"fmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes()); // PCM
    bytes.extend_from_slice(&1u16.to_le_bytes()); // mono
    bytes.extend_from_slice(&8000u32.to_le_bytes()); // sample rate
    bytes.extend_from_slice(&8000u32.to_le_bytes()); // byte rate
    bytes.extend_from_slice(&1u16.to_le_bytes()); // block align
    bytes.extend_from_slice(&8u16.to_le_bytes()); // bits
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_len.to_le_bytes());
    bytes.resize(bytes.len() + data_len as usize, 0);
    bytes
}

struct SpeechStub {
    base: String,
    hits: Arc<AtomicUsize>,
    bodies: Arc<std::sync::Mutex<Vec<Value>>>,
}

/// The narration host's stub: every synthesis answers a one-second WAV in the speech route's
/// JSON envelope, and every request body is recorded.
async fn stub_speech_host() -> SpeechStub {
    let hits = Arc::new(AtomicUsize::new(0));
    let bodies = Arc::new(std::sync::Mutex::new(Vec::new()));
    let counter = hits.clone();
    let seen = bodies.clone();
    let app = axum::Router::new().route(
        "/api/tts/synthesize",
        axum::routing::post(move |axum::Json(body): axum::Json<Value>| {
            let counter = counter.clone();
            let seen = seen.clone();
            async move {
                counter.fetch_add(1, Ordering::SeqCst);
                seen.lock().expect("the bodies lock").push(body);
                axum::Json(json!({
                    "audio_base64": base64(&wav_seconds(1.0)),
                    "sample_rate": 8000,
                    "duration_sec": 1.0,
                    "format": "wav",
                }))
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the speech stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    SpeechStub { base, hits, bodies }
}

/// Seal the tenant's canonical `tts.token`, the credential the speech host's gate introspects.
async fn seal_licence_token(pg: &support::Pg, seeded: &support::Seeded) {
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scoped tx");
    conveyor_store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "tts.token",
        b"test-licence-token",
        "tenant",
    )
    .await
    .expect("seal the licence token");
    tx.commit().await.expect("commit the licence token");
}
