#![forbid(unsafe_code)]
//! `produce.speech` and `media.transcribe` — the two audio capabilities of the model hosts
//! (#173, SPEC_V2 §10.4).
//!
//! **Declared, not implemented.** The engine's `invoke_external` owns the HTTP call, the timeout,
//! the breaker, the idempotency claim, the audit row, the `inference_call` ledger row and — because
//! both specs declare an [`Artefact`] — the document the response carries. A `reqwest::` call in
//! this file would bypass all six and fails `crates/api/tests/externals_declared.rs`.
//!
//! **The services.** The estate's own model hosts, both already Rust and both outside this
//! repository by ADR 0007: the speech host serves TTS through `mlx_inference`, the transcription
//! host serves Whisper the same way. Their destinations are the tenant's canonical v2 service
//! rows (`tts` / `asr`); there is no deployment environment fallback and no default host. A
//! missing row is a visible `unconfigured` refusal.
//!
//! **The licence credential.** Both hosts run an armed licence gate that resolves the tenant from
//! a licence token (`POST /license/introspect`) and refuses an anonymous call: speech answers
//! `503 license_unavailable`, transcription `401 INVALID_TOKEN` (`token_not_found`) — measured
//! 2026-11-19 (#410). The tenant's own token is sealed under the canonical service secret
//! ([`SPEECH_TOKEN_SECRET`] / [`TRANSCRIBE_TOKEN_SECRET`]); the engine opens it under the
//! caller's tenant and sends it as the bearer. There is no `licence.token` fallback. An unsealed
//! tenant is refused
//! before any call, and a token the gate rejects becomes a typed conveyor refusal (never the
//! host's raw 401/503 passed through as an upstream fault).
//!
//! **Why the legacy narration route for speech.** `/api/tts/synthesize` answers the JSON envelope
//! when the request asks for JSON and raw `audio/wav` otherwise. It is the route that carries the
//! loudness premaster and the per-sentence pacing the narration pipeline depends on, and it is the
//! one contract both of the Python service's callers already agreed on. The newer
//! `/v1/audio/speech` is a byte stream with no envelope, which the artefact mechanism — a base64
//! member of the response JSON — cannot carry.
//!
//! **Why multipart for transcription.** OpenAI's transcription contract is a file upload, so the
//! handler declares an [`Upload`]: the engine fetches the named document under the caller's tenant,
//! hash-verifies it exactly as a documents byte route does, and posts one `file` part. The store
//! credential never leaves the process and the service never sees a document id.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::borrow::Cow;

use crate::invoke::ActionError;
use crate::registry::ActionRegistration;
use crate::spec::{
    ActionKind, ActionSpec, AgentHints, AgentTier, Artefact, ArtefactEncoding, Confirm, Effect,
    HandlerRef, Schema, SchemaRef, Scope, Tenancy, Upload,
};

/// The canonical speech service key.
pub const SPEECH_SERVICE: &str = "tts";

/// The canonical transcription service key.
pub const TRANSCRIBE_SERVICE: &str = "asr";

/// The canonical per-tenant sealed secret carrying the speech host's credential (`tts.token`).
///
/// The tenant-services registry declares `tts.token` as the auth for `produce.speech`; the
/// legacy shared `licence.token` is not a fallback.
pub const SPEECH_TOKEN_SECRET: &str = "tts.token";

/// The canonical per-tenant sealed secret carrying the transcription host's credential
/// (`asr.token`). The legacy shared `licence.token` is not a fallback.
pub const TRANSCRIBE_TOKEN_SECRET: &str = "asr.token";

/// The shared licence secret used by the non-catalogue licence-gated media discovery surface.
/// It is not a fallback for the catalogued `tts` / `asr` services.
pub const LICENCE_TOKEN_SECRET: &str = "licence.token";

/// The typed refusal code for a language the configured voice/provider cannot speak (#2711 P4).
pub const VOICE_LANGUAGE_UNSUPPORTED: &str = "voice_language_unsupported";

/// The envelope member the narration route puts the WAV bytes in, base64.
const SPEECH_ARTEFACT_FIELD: &str = "audio_base64";

/// The member the transcription route puts the text in.
const TRANSCRIPT_FIELD: &str = "text";

/// The duration of a RIFF/WAVE file in seconds, or `None` when the bytes are not a complete WAV.
///
/// The transcription host answers only `{"text": …}`, so the only length the engine can price is
/// the uploaded document's own. The bytes are already in hand for the multipart part, and the parse
/// is pure — no IO and no host extension. A non-WAV upload is `None`, which the report counts as
/// unpriced, never as $0.
pub(crate) fn wav_duration_secs(bytes: &[u8]) -> Option<rust_decimal::Decimal> {
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return None;
    }
    let mut pos = 12usize;
    let mut byte_rate: Option<u32> = None;
    let mut data_len: Option<u32> = None;
    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let size = u32::from_le_bytes([
            bytes[pos + 4],
            bytes[pos + 5],
            bytes[pos + 6],
            bytes[pos + 7],
        ]) as usize;
        let body = pos + 8;
        let end = body.checked_add(size)?;
        match id {
            b"fmt " if size >= 16 && end <= bytes.len() => {
                byte_rate = Some(u32::from_le_bytes([
                    bytes[body + 8],
                    bytes[body + 9],
                    bytes[body + 10],
                    bytes[body + 11],
                ]));
            }
            b"data" => {
                // A truncated data chunk is not a measurement; the host refuses it anyway.
                if end > bytes.len() {
                    return None;
                }
                data_len = Some(u32::try_from(size).ok()?);
                break;
            }
            _ => {}
        }
        if end > bytes.len() {
            break;
        }
        // RIFF chunks are word-aligned: an odd size carries one pad byte.
        pos = end + (size & 1);
    }
    let byte_rate = byte_rate.filter(|rate| *rate > 0)?;
    let data_len = data_len?;
    Some(rust_decimal::Decimal::from(data_len) / rust_decimal::Decimal::from(byte_rate))
}

/// One accepted pronunciation: the term as written and the respelling the synthesiser reads
/// (conveyor#2416). Only accepted lexicon entries reach the speech input.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Pronunciation {
    /// The term as the narration text spells it.
    pub term: String,
    /// The respelling the synthesiser should say.
    pub pronunciation: String,
}

/// `produce.speech`: text in, one stored WAV document out.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SpeechIn {
    /// What to narrate. The synchronous route caps it at 2,400 characters.
    pub text: String,
    /// A voice pack of the served checkpoint; absent means the service's default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice: Option<String>,
    /// Speaking rate; the route accepts 0.5–2.0 and refuses anything else.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<f64>,
    /// The performance direction for this span (`audiobook.direction`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice_acting: Option<String>,
    /// The project's accepted pronunciation entries.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lexicon: Option<Vec<Pronunciation>>,
    /// The language to speak, as a BCP-47 tag (e.g. `en-US`, `en-GB`, `nl-NL`). Absent keeps the
    /// voice's own language. An unsupported language fails fast as `voice_language_unsupported`
    /// before any synthesis call (#2711 P4).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

/// The voice and canonical language one speech request resolves to (#2711 P4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpeechPlan {
    /// The voice id the request should send (the caller's own when named, otherwise the
    /// catalogue's default for the requested language; `None` only when no language was asked).
    pub voice: Option<String>,
    /// The catalogue's canonical BCP-47 language code, when a language was requested.
    pub language: Option<String>,
}

/// The settings a tenant registered for its `tts` service endpoint (`service_endpoint.set`):
/// the provider's language and default voice (#2711 P4).
///
/// When `language` is set, the provider is the authority for which languages it serves: a
/// request for a different language is refused `voice_language_unsupported` instead of being
/// mapped onto the static Qwen catalogue.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpeechProvider {
    /// The provider's language as a BCP-47 tag (e.g. `nl-NL`).
    pub language: Option<String>,
    /// The provider's default voice for that language.
    pub voice: Option<String>,
}

/// Read the speech provider settings the tenant registered on its canonical v2 `tts` row, or
/// `None` when none are configured (#2711 P4).
///
/// A store error is logged and treated as "no provider settings": the static Qwen catalogue
/// remains the fallback, and a config-read failure cannot break speech. The scoped transaction is
/// rolled back before returning, so it is never held across an HTTP call.
pub async fn tenant_speech_provider(
    pool: &sqlx::PgPool,
    tenant: conveyor_domain::TenantId,
) -> Option<SpeechProvider> {
    let record = match crate::service_endpoint::registry::load_for_tenant(
        pool,
        tenant,
        SPEECH_SERVICE,
    )
    .await
    {
        Ok(record) => record,
        Err(error) => {
            tracing::warn!(%error, service = SPEECH_SERVICE, "read the tenant tts registration");
            return None;
        }
    };
    let settings = record.and_then(|row| row.settings);
    speech_provider_from_settings(settings.as_ref())
}

/// The provider language/voice a registration's closed `settings` object carries.
///
/// Pure: the caller already resolved the row (the engine path holds the endpoint record from its
/// own v2 lookup); only `language` and `voice` are read, never a model.
pub fn speech_provider_from_settings(settings: Option<&Value>) -> Option<SpeechProvider> {
    let settings = settings?;
    let string = |key: &str| {
        settings
            .get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
    };
    let language = string("language");
    let voice = string("voice");
    if language.is_none() && voice.is_none() {
        return None;
    }
    Some(SpeechProvider { language, voice })
}

/// Whether a provider's configured language serves a requested language tag.
///
/// Case-insensitive, with `_` folded to `-`: equal full tags match (`NL-nl` matches `nl-NL`),
/// and a bare primary subtag matches a regional tag with the same primary subtag (`nl` matches
/// `nl-NL`).
fn provider_language_matches(provider: &str, requested: &str) -> bool {
    let provider = provider.trim().replace('_', "-").to_ascii_lowercase();
    let requested = requested.trim().replace('_', "-").to_ascii_lowercase();
    if provider.is_empty() || requested.is_empty() {
        return false;
    }
    if provider == requested {
        return true;
    }
    let provider_primary = provider.split('-').next().unwrap_or("");
    let requested_primary = requested.split('-').next().unwrap_or("");
    provider_primary == requested_primary && (!provider.contains('-') || !requested.contains('-'))
}

/// The typed `voice_language_unsupported` refusal for a tenant-configured provider: names the
/// requested language, the provider's language and voice, and the provider's supported language
/// list.
fn provider_voice_language_unsupported(
    requested: &str,
    provider_language: &str,
    provider_voice: Option<&str>,
) -> ActionError {
    let detail = match provider_voice {
        Some(voice) => format!(
            "voice_language_unsupported: the configured speech provider speaks {provider_language} \
             with voice {voice:?}, not {requested:?}; supported languages: {provider_language}"
        ),
        None => format!(
            "voice_language_unsupported: the configured speech provider does not support \
             {requested:?}; supported languages: {provider_language}"
        ),
    };
    ActionError::new(422, VOICE_LANGUAGE_UNSUPPORTED, detail)
}

/// Validate a requested `language` against a tenant-configured provider's settings, falling back
/// to the static Qwen catalogue when no provider language is configured (#2711 P4).
///
/// When the provider declares a `language`:
/// - a matching requested language keeps the caller's voice or selects the provider's default
///   voice, and passes the provider's canonical language through;
/// - a mismatching requested language is refused `voice_language_unsupported` (never mapped onto
///   the static catalogue);
/// - an absent requested language keeps the existing behaviour.
///
/// Without a provider (or without a provider language) this is [`plan_speech`] unchanged.
pub fn plan_speech_with_provider(
    input: &SpeechIn,
    provider: Option<&SpeechProvider>,
) -> Result<SpeechPlan, ActionError> {
    let Some(provider_language) = provider
        .and_then(|provider| provider.language.as_deref())
        .map(str::trim)
        .filter(|language| !language.is_empty())
    else {
        return plan_speech(input);
    };
    let Some(requested) = input
        .language
        .as_deref()
        .map(str::trim)
        .filter(|language| !language.is_empty())
    else {
        return plan_speech(input);
    };
    if !provider_language_matches(provider_language, requested) {
        return Err(provider_voice_language_unsupported(
            requested,
            provider_language,
            provider.and_then(|provider| provider.voice.as_deref()),
        ));
    }
    Ok(SpeechPlan {
        voice: input
            .voice
            .clone()
            .or_else(|| provider.and_then(|provider| provider.voice.clone())),
        language: Some(provider_language.to_owned()),
    })
}

/// Validate a requested `language` against the voice catalogue and choose a voice when the
/// caller named none (#2711 P4).
///
/// A request without `language` resolves to the caller's own voice fields unchanged — existing
/// callers keep their behaviour. A requested language that no catalogue voice speaks (for
/// example `nl-NL` / `nl` on the Qwen3-TTS catalogue) is the typed `422`
/// [`VOICE_LANGUAGE_UNSUPPORTED`]; a named voice that does not speak the requested language is
/// the same refusal. Pure: no I/O and no HTTP call.
pub fn plan_speech(input: &SpeechIn) -> Result<SpeechPlan, ActionError> {
    let requested = match input
        .language
        .as_deref()
        .map(str::trim)
        .filter(|language| !language.is_empty())
    {
        Some(language) => language,
        None => {
            return Ok(SpeechPlan {
                voice: input.voice.clone(),
                language: None,
            });
        }
    };
    if let Some(voice) = input.voice.as_deref() {
        let row = conveyor_produce::speech::voice(voice);
        let canonical = conveyor_produce::speech::canonical_language(requested);
        if canonical.is_none()
            || !conveyor_produce::speech::language_matches_voice(&row.language_code, requested)
        {
            return Err(voice_language_unsupported(
                requested,
                Some((voice, row.language_code.clone())),
            ));
        }
        return Ok(SpeechPlan {
            voice: Some(voice.to_owned()),
            language: Some(row.language_code),
        });
    }
    let Some(canonical) = conveyor_produce::speech::canonical_language(requested) else {
        return Err(voice_language_unsupported(requested, None));
    };
    match conveyor_produce::speech::voice_for_language(canonical) {
        Some(voice) => Ok(SpeechPlan {
            voice: Some(voice.to_owned()),
            language: Some(canonical.to_owned()),
        }),
        None => Err(voice_language_unsupported(requested, None)),
    }
}

/// The typed `voice_language_unsupported` refusal, naming the requested language and — when an
/// explicit voice disagreed — that voice's own language.
fn voice_language_unsupported(requested: &str, voice: Option<(&str, String)>) -> ActionError {
    let supported = conveyor_produce::speech::language_codes().join(", ");
    let detail = match voice {
        Some((voice, voice_language)) => format!(
            "voice_language_unsupported: voice {voice:?} speaks {voice_language}, not {requested:?}; \
             supported languages: {supported}"
        ),
        None => format!(
            "voice_language_unsupported: the configured speech provider does not support \
             {requested:?}; supported languages: {supported}"
        ),
    };
    ActionError::new(422, VOICE_LANGUAGE_UNSUPPORTED, detail)
}

/// Plan, validate and serialise a `produce.speech` request body (#2711 P4).
///
/// The body is the caller's input with the validated canonical `language` and the selected
/// `voice` filled in. Callers that invoke `produce.speech` with a `language` should post this
/// body, so an unsupported language is refused before any synthesis HTTP call is made.
pub fn speech_request_body(input: &SpeechIn) -> Result<Value, ActionError> {
    speech_request_body_with_provider(input, None)
}

/// Plan, validate and serialise a `produce.speech` request body against a tenant-configured
/// provider's settings (#2711 P4).
///
/// Identical to [`speech_request_body`] except that a provider language, when configured, is the
/// authority for which languages the endpoint speaks.
pub fn speech_request_body_with_provider(
    input: &SpeechIn,
    provider: Option<&SpeechProvider>,
) -> Result<Value, ActionError> {
    let plan = plan_speech_with_provider(input, provider)?;
    let mut body = serde_json::to_value(input).map_err(ActionError::serialize)?;
    if let Some(object) = body.as_object_mut() {
        if let Some(voice) = plan.voice {
            object.insert("voice".to_owned(), Value::String(voice));
        }
        if let Some(language) = plan.language {
            object.insert("language".to_owned(), Value::String(language));
        }
    }
    Ok(body)
}

/// Plan and serialise a `produce.speech` HTTP body from the folded v2 registration settings,
/// including the row's top-level `model` (folded into `settings` by the engine) when present.
///
/// This is the wire body only: callers that pass an input document to the compiled action must
/// use [`speech_request_body_with_provider`], because `SpeechIn` does not declare `model`.
pub fn speech_body_from_settings(
    input: &SpeechIn,
    settings: Option<&Value>,
) -> Result<Value, ActionError> {
    let provider = speech_provider_from_settings(settings);
    let mut body = speech_request_body_with_provider(input, provider.as_ref())?;
    let model = settings
        .and_then(|value| value.get("model"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|model| !model.is_empty());
    if let Some(model) = model
        && let Some(object) = body.as_object_mut()
    {
        object.insert("model".to_owned(), Value::String(model.to_owned()));
    }
    Ok(body)
}

/// `media.transcribe`: one stored audio document in, a transcript document out.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TranscribeIn {
    /// The audio document to transcribe, by id.
    pub document: uuid::Uuid,
}

/// The speech request schema.
///
/// Hand-written for the same reason `media.generate_image`'s is: the range on `speed` must be in
/// the schema the caller sees, not only in the service's own validation, so an impossible rate is
/// refused before a synthesis is spent.
fn speech_input() -> Schema {
    schemars::json_schema!({
        "type": "object",
        "additionalProperties": false,
        "required": ["text"],
        "properties": {
            "text": {
                "type": "string",
                "maxLength": 2400,
                "description": "What to narrate (at most 2,400 characters for a synchronous call; the host caps its 210 s request budget there)."
            },
            "voice": {
                "type": "string",
                "description": "A voice pack of the served checkpoint; absent means the service's default."
            },
            "speed": {
                "type": "number",
                "minimum": 0.5,
                "maximum": 2.0,
                "description": "Speaking rate. Outside 0.5–2.0 the service refuses the request."
            },
            "voice_acting": {
                "type": "string",
                "description": "The performance direction for this span (`audiobook.direction`)."
            },
            "lexicon": {
                "type": "array",
                "description": "The project's accepted pronunciations; an unaccepted proposal is never sent.",
                "items": {
                    "type": "object",
                    "additionalProperties": false,
                    "required": ["term", "pronunciation"],
                    "properties": {
                        "term": {"type": "string"},
                        "pronunciation": {"type": "string"}
                    }
                }
            },
            "language": {
                "type": "string",
                "description": "The language to speak as a BCP-47 tag (e.g. en-US, en-GB, nl-NL). An unsupported language fails fast with voice_language_unsupported before synthesis."
            }
        }
    })
}

/// The transcription request schema.
fn transcribe_input() -> Schema {
    schemars::json_schema!({
        "type": "object",
        "additionalProperties": false,
        "required": ["document"],
        "properties": {
            "document": {
                "type": "string",
                "format": "uuid",
                "description": "The audio document to transcribe, by id."
            }
        }
    })
}

/// What a caller receives from either action: the service's own body, plus the stored document.
fn audio_output() -> Schema {
    schemars::json_schema!({
        "type": "object",
        "description": "The model host's response, passed through, plus the stored document.",
        "additionalProperties": true,
        "properties": {
            "document": {
                "type": ["object", "null"],
                "description": "The tenant document the bytes or transcript were stored as.",
                "additionalProperties": true
            }
        }
    })
}

/// `produce.speech`.
fn speech() -> ActionSpec {
    ActionSpec {
        name: Cow::Borrowed("produce.speech"),
        version: 1,
        kind: ActionKind::External,
        input: SchemaRef::Compiled(speech_input),
        output: SchemaRef::Compiled(audio_output),
        // The production family's write scope: narrating is authoring the deliverable, exactly as
        // a render is.
        scopes: Cow::Borrowed(&[Scope::CapabilitiesWrite]),
        // A replay with the same key returns the first clip — one synthesis, one charge.
        idempotent: true,
        // The host is shared with the image renders and the transcriptions, so the budget absorbs
        // the queue ahead of the ask as well as the ask itself. Sync text is capped at 2,400
        // characters (the host's 210 s budget covers ~2,400 chars at the measured 33-37 chars/s);
        // longer narration uses the host's async job path.
        timeout_ms: 1_200_000,
        // Synthesis costs the tenant money and deletes nothing (§11.4).
        effect: Effect::Spend,
        confirm: Confirm::None,
        tenancy: Tenancy::Tenant,
        agent: AgentHints {
            tier: AgentTier::None,
            proposal_required: false,
        },
        task_capable: false,
        captures_usage: true,
        artefact: Some(Artefact {
            field: SPEECH_ARTEFACT_FIELD,
            encoding: ArtefactEncoding::Base64,
            content_type: "audio/wav",
            title: "Narration",
        }),
        approval_target: None,
        handler: HandlerRef::External {
            service: Cow::Borrowed(SPEECH_SERVICE),
            method: Cow::Borrowed("POST"),
            path: Cow::Borrowed("/api/tts/synthesize"),
            // The host's licence gate is armed: an anonymous call is `503 license_unavailable`.
            auth: Some(Cow::Borrowed(SPEECH_TOKEN_SECRET)),
            auth_optional: false,
            upload: None,
        },
    }
}

/// `media.transcribe`.
fn transcribe() -> ActionSpec {
    ActionSpec {
        name: Cow::Borrowed("media.transcribe"),
        version: 1,
        kind: ActionKind::External,
        input: SchemaRef::Compiled(transcribe_input),
        output: SchemaRef::Compiled(audio_output),
        scopes: Cow::Borrowed(&[Scope::CapabilitiesWrite]),
        // The same audio and the same key produce the same transcript; a replay returns the first.
        idempotent: true,
        // Transcription is linear in audio length, and the same host serves the estate's speech and
        // image work from one queue: ten minutes covers a long narration plus the wait behind a
        // render.
        timeout_ms: 600_000,
        // A model call that also creates a document: money, not deletion.
        effect: Effect::Spend,
        confirm: Confirm::None,
        tenancy: Tenancy::Tenant,
        agent: AgentHints {
            tier: AgentTier::None,
            proposal_required: false,
        },
        task_capable: false,
        captures_usage: true,
        artefact: Some(Artefact {
            field: TRANSCRIPT_FIELD,
            encoding: ArtefactEncoding::Utf8,
            content_type: "text/plain",
            title: "Transcript",
        }),
        approval_target: None,
        handler: HandlerRef::External {
            service: Cow::Borrowed(TRANSCRIBE_SERVICE),
            method: Cow::Borrowed("POST"),
            path: Cow::Borrowed("/v1/audio/transcriptions"),
            // The host rejects a request with no licence token: `401 INVALID_TOKEN`.
            auth: Some(Cow::Borrowed(TRANSCRIBE_TOKEN_SECRET)),
            auth_optional: false,
            upload: Some(Upload {
                input: "document",
                field: "file",
            }),
        },
    }
}

inventory::submit! { ActionRegistration::new(speech) }
inventory::submit! { ActionRegistration::new(transcribe) }

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(name: &str) -> ActionSpec {
        crate::registry::registry()
            .get(name)
            .unwrap_or_else(|| panic!("{name} is not registered"))
            .clone()
    }

    #[test]
    fn speech_declares_its_contract() {
        let spec = spec("produce.speech");
        assert_eq!(spec.kind, ActionKind::External);
        assert_eq!(spec.effect, Effect::Spend);
        assert!(spec.captures_usage, "a synthesis is a model call");
        assert_eq!(
            spec.timeout_ms, 1_200_000,
            "narration shares the render host's queue (#571)"
        );
        assert_eq!(spec.scope_names(), vec!["capabilities:write"]);
        let artefact = spec
            .artefact
            .expect("the clip is stored, not returned only");
        assert_eq!(artefact.field, "audio_base64");
        assert_eq!(artefact.encoding, ArtefactEncoding::Base64);
        assert_eq!(artefact.content_type, "audio/wav");
        match spec.handler {
            HandlerRef::External {
                service,
                method,
                path,
                auth,
                auth_optional,
                upload,
                ..
            } => {
                assert_eq!(service, "tts");
                assert_eq!(method, "POST");
                assert_eq!(path, "/api/tts/synthesize");
                assert_eq!(
                    auth.as_deref(),
                    Some(SPEECH_TOKEN_SECRET),
                    "the host's licence gate is armed on the canonical tts.token (#410)"
                );
                assert!(
                    !auth_optional,
                    "an unsealed tenant must be refused, not sent anonymously"
                );
                assert!(upload.is_none(), "speech sends JSON, not a file");
            }
            HandlerRef::Internal(_)
            | HandlerRef::Workflow
            | HandlerRef::Broker
            | HandlerRef::ToolDestination
            | HandlerRef::Detached(_) => {
                panic!("produce.speech must be a declared external action")
            }
        }
    }

    #[test]
    fn transcription_uploads_a_document_and_stores_the_text() {
        let spec = spec("media.transcribe");
        assert_eq!(spec.kind, ActionKind::External);
        assert_eq!(spec.effect, Effect::Spend);
        assert!(spec.captures_usage, "a transcription is a model call");
        let artefact = spec.artefact.expect("the transcript is stored");
        assert_eq!(artefact.field, "text");
        assert_eq!(artefact.encoding, ArtefactEncoding::Utf8);
        assert_eq!(artefact.content_type, "text/plain");
        match spec.handler {
            HandlerRef::External {
                service,
                path,
                auth,
                auth_optional,
                upload,
                ..
            } => {
                assert_eq!(service, "asr");
                assert_eq!(path, "/v1/audio/transcriptions");
                assert_eq!(
                    auth.as_deref(),
                    Some(TRANSCRIBE_TOKEN_SECRET),
                    "the host rejects a request with no licence token on the canonical asr.token (#410)"
                );
                assert!(
                    !auth_optional,
                    "an unsealed tenant must be refused, not sent anonymously"
                );
                let upload = upload.expect("transcription is a multipart upload");
                assert_eq!(upload.input, "document");
                assert_eq!(upload.field, "file");
            }
            HandlerRef::Internal(_)
            | HandlerRef::Workflow
            | HandlerRef::Broker
            | HandlerRef::ToolDestination
            | HandlerRef::Detached(_) => {
                panic!("media.transcribe must be a declared external action")
            }
        }
    }

    #[test]
    fn both_input_schemas_are_closed() {
        for name in ["produce.speech", "media.transcribe"] {
            assert_eq!(
                spec(name).input_schema()["additionalProperties"],
                serde_json::json!(false),
                "{name}: the input schema must refuse unknown fields"
            );
        }
    }

    /// The schema the caller sees and the type the handler receives must not drift: a range the
    /// schema omits is a request that reaches a synthesis and is refused by the service instead.
    #[test]
    fn the_speech_schema_and_the_type_agree() {
        let schema = spec("produce.speech").input_schema();
        assert_eq!(schema["required"], serde_json::json!(["text"]));
        assert_eq!(
            schema["properties"]["speed"]["minimum"],
            serde_json::json!(0.5)
        );
        assert_eq!(
            schema["properties"]["speed"]["maximum"],
            serde_json::json!(2.0)
        );
        let value = serde_json::json!({"text": "hello", "speed": 1.0});
        assert!(serde_json::from_value::<SpeechIn>(value).is_ok());
    }

    #[test]
    fn a_wav_duration_is_read_from_the_header() {
        assert_eq!(
            wav_duration_secs(&wav(2)),
            Some(rust_decimal::Decimal::new(2, 0))
        );
        assert_eq!(
            wav_duration_secs(&wav(0)),
            Some(rust_decimal::Decimal::ZERO),
            "a zero-length data chunk is zero seconds, not an unknown"
        );
        assert_eq!(wav_duration_secs(b"not a wave file"), None);
        assert_eq!(wav_duration_secs(&wav(1)[..20]), None, "truncated");
    }

    /// A header-shaped fixture whose data chunk really carries `seconds` of silence.
    fn wav(seconds: u32) -> Vec<u8> {
        let byte_rate = 48_000u32;
        let data = byte_rate * seconds;
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"RIFF");
        bytes.extend_from_slice(&(36 + data).to_le_bytes());
        bytes.extend_from_slice(b"WAVEfmt ");
        bytes.extend_from_slice(&16u32.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes()); // PCM
        bytes.extend_from_slice(&1u16.to_le_bytes()); // mono
        bytes.extend_from_slice(&24_000u32.to_le_bytes());
        bytes.extend_from_slice(&byte_rate.to_le_bytes());
        bytes.extend_from_slice(&2u16.to_le_bytes()); // block align
        bytes.extend_from_slice(&16u16.to_le_bytes()); // bits
        bytes.extend_from_slice(b"data");
        bytes.extend_from_slice(&data.to_le_bytes());
        bytes.resize(bytes.len() + data as usize, 0);
        bytes
    }
}
