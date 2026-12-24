//! `produce.vo_pack` — scene-keyed voice-over synthesis, supplied-audio ingest, measured timing
//! manifest and storyboard alignment (#2739).
//!
//! The action accepts a film or persona id and an ordered scene table. Every scene without a
//! supplied `audio_document` is synthesised by invoking the registered `produce.speech` action
//! once, passing the scene's text and its optional voice, speed and language; a scene naming an
//! active `audio/wav` document skips synthesis and returns that document unchanged. Every scene
//! WAV's RIFF/WAVE header is measured, words are counted, words per second are computed, the
//! duration tolerance and optional words-per-second ceiling are checked by scene key, and the
//! measured timing manifest is stored as an `application/json` tenant document.
//!
//! ## Why this handler is detached
//!
//! The narration leg invokes `produce.speech` through the engine, which holds its own
//! transaction; the composed handler therefore uses the engine's detached arm (#1735 P3), holding
//! the pool and never an invocation transaction, exactly as `produce.walkthrough` and
//! `produce.demo_film` do.
//!
//! ## Validation before spending
//!
//! Scene-table validation (duplicate keys, an empty list, blank text without supplied audio), the
//! optional storyboard/timeline alignment (keys and scene seconds), speech-language planning and
//! the supplied document's `audio/wav` content type and WAV header are all checked before any
//! synthesis request is made. A refusal is field-scoped; a budget failure names the scene key,
//! the measured and the allowed values, and stores no timing document.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use conveyor_domain::TenantId;
use conveyor_produce::vo_pack as pure;
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::invoke::{ActionError, Authority, HandlerCtx, InvokeRequest};
use crate::registry::ActionRegistration;
use crate::spec::{
    ActionKind, ActionSpec, AgentHints, Confirm, DetachedFuture, Effect, FieldError, HandlerOutput,
    HandlerRef, SchemaRef, Scope, Tenancy,
};

/// The action's name.
pub const ACTION: &str = "produce.vo_pack";

/// The action's budget; every synthesis wait is bounded strictly inside it.
pub const TIMEOUT_MS: u32 = 900_000;

/// The chain stops this long before the engine's own deadline.
const SAFETY_MARGIN_MS: u64 = 30_000;

/// The narration leg's budget for one scene's synchronous synthesis.
const SPEECH_BUDGET_MS: u64 = 300_000;

/// The registered speech action: one synchronous external synthesis, not a job.
const SPEECH_ACTION: &str = "produce.speech";

/// The speaking rates the speech route accepts.
const SPEECH_SPEEDS: std::ops::RangeInclusive<f64> = 0.5..=2.0;

// ── the input and output ──────────────────────────────────────────────────────────────────

/// One narration scene in the ordered scene table.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SceneIn {
    /// The stable scene key the transcript, storyboard and timing manifest share.
    pub key: String,
    /// The narration text. Blank text is allowed only with a supplied `audio_document`.
    #[serde(default)]
    pub text: String,
    /// The scene's timeline budget in seconds.
    pub seconds: f64,
    /// A voice pack of the served checkpoint; absent means the service's default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice: Option<String>,
    /// Speaking rate in `[0.5, 2.0]`; absent means the service's default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<f64>,
    /// The language to speak as a BCP-47 tag (e.g. `en-US`, `nl-NL`); absent keeps the voice's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// An active `audio/wav` document to use instead of synthesising speech.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio_document: Option<Uuid>,
}

/// `produce.vo_pack` input: a film or persona id and its ordered narration scenes.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct VoPackIn {
    /// The film or persona id the voice-over pack belongs to.
    pub film: String,
    /// The ordered narration scenes (`key`, `text`, `seconds`, optional speech knobs and audio).
    pub scenes: Vec<SceneIn>,
    /// How far a measured WAV may overrun its scene `seconds`; defaults to 1.0 second.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tolerance_seconds: Option<f64>,
    /// Optional words-per-second ceiling, checked only when supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_words_per_second: Option<f64>,
    /// Optional storyboard or timeline JSON document: `{"scenes": [{"key", "seconds"}]}`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub storyboard: Option<Uuid>,
}

/// One scene's measured timing as the action returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SceneTimingOut {
    pub key: String,
    pub seconds: f64,
    pub duration_seconds: f64,
    pub text: String,
    pub words: usize,
    pub words_per_second: f64,
    pub wav_document_id: Uuid,
}

/// The film's totals across its scenes.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TotalsOut {
    pub scene_count: usize,
    pub seconds: f64,
    pub duration_seconds: f64,
    pub words: usize,
    pub words_per_second: f64,
    pub max_scene_words_per_second: f64,
}

/// What the caller receives: the stored WAV document per scene key, the measured scenes in
/// storyboard order (or narration order when no storyboard was supplied), and the stored timing
/// manifest document id.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct VoPackOut {
    pub film: String,
    /// The stored `audio/wav` document id per scene key.
    pub documents: BTreeMap<String, Uuid>,
    /// The stored JSON timing manifest document.
    pub timing_document_id: Uuid,
    /// The measured scenes in storyboard order (narration order without a storyboard).
    pub scenes: Vec<SceneTimingOut>,
    pub totals: TotalsOut,
}

/// A supplied scene WAV: its document id and the header-measured duration.
struct SuppliedAudio {
    document_id: Uuid,
    duration_seconds: f64,
}

// ── helpers ───────────────────────────────────────────────────────────────────────────────

fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

fn refusal_error(refusal: pure::Refusal) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: refusal.field,
        code: refusal.code.to_owned(),
        detail: refusal.detail,
    }])
}

/// The duration of a RIFF/WAVE file in seconds, or `None` when the bytes carry no readable header.
fn wav_seconds(bytes: &[u8]) -> Option<f64> {
    crate::integrations::audio::wav_duration_secs(bytes)
        .and_then(|duration| duration.to_string().parse::<f64>().ok())
        .filter(|seconds| seconds.is_finite() && *seconds >= 0.0)
}

/// Parse a storyboard or timeline document into its scene keys and seconds.
///
/// The document is JSON carrying a `scenes` array (the `produce.film_storyboard` document), a
/// `chapters` array (the `produce.film_timeline` document) or a bare array of entries. Each
/// entry's key is its `key`, `scene_key` or `id` (non-empty, unique); its seconds come from
/// `seconds`, else `duration_seconds`, else `duration_ms / 1000`, else the difference of
/// `end_seconds` and `start_seconds` when both are present, and must be positive and finite.
fn parse_storyboard(bytes: &[u8]) -> Result<Vec<pure::StoryboardScene>, String> {
    let value: Value = serde_json::from_slice(bytes)
        .map_err(|error| format!("storyboard is not JSON: {error}"))?;
    let entries = if let Some(scenes) = value.get("scenes").and_then(Value::as_array) {
        scenes
    } else if let Some(chapters) = value.get("chapters").and_then(Value::as_array) {
        chapters
    } else if let Some(scenes) = value.as_array() {
        scenes
    } else {
        return Err(
            "storyboard must carry a `scenes` or `chapters` array of `{key, seconds}`".to_owned(),
        );
    };
    if entries.is_empty() {
        return Err("storyboard carries no scenes".to_owned());
    }
    let mut scenes = Vec::with_capacity(entries.len());
    let mut seen = std::collections::BTreeSet::new();
    for (index, entry) in entries.iter().enumerate() {
        let key = entry
            .get("key")
            .or_else(|| entry.get("scene_key"))
            .or_else(|| entry.get("id"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|key| !key.is_empty())
            .ok_or_else(|| format!("storyboard scene {index} needs a non-empty `key`"))?;
        if !seen.insert(key.to_owned()) {
            return Err(format!("storyboard repeats scene key {key:?}"));
        }
        let seconds = entry
            .get("seconds")
            .and_then(Value::as_f64)
            .or_else(|| entry.get("duration_seconds").and_then(Value::as_f64))
            .or_else(|| {
                entry
                    .get("duration_ms")
                    .and_then(Value::as_f64)
                    .map(|ms| ms / 1000.0)
            })
            .or_else(|| {
                let start = entry.get("start_seconds").and_then(Value::as_f64)?;
                let end = entry.get("end_seconds").and_then(Value::as_f64)?;
                Some(end - start)
            })
            .filter(|seconds| seconds.is_finite() && *seconds > 0.0)
            .ok_or_else(|| format!("storyboard scene {index} ({key}) needs positive `seconds`"))?;
        scenes.push(pure::StoryboardScene {
            key: key.to_owned(),
            seconds,
        });
    }
    Ok(scenes)
}

/// Read and hash-verify one active tenant document's bytes.
async fn fetch_document(
    pool: &PgPool,
    tenant: TenantId,
    document_id: Uuid,
) -> Result<crate::documents::actions::LoadedDocument, ActionError> {
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(|error| {
        tracing::error!(%error, "vo_pack: scope a document read");
        ActionError::internal()
    })?;
    let loaded = crate::documents::actions::fetch_bytes(&mut tx, tenant, document_id, ACTION).await;
    let _ = tx.rollback().await;
    loaded
}

/// Store the measured timing manifest as an active `application/json` tenant document.
async fn store_timing_document(
    pool: &PgPool,
    ctx: &HandlerCtx,
    film: &str,
    bytes: Vec<u8>,
) -> Result<Uuid, ActionError> {
    let mut tx = store::begin_scoped(pool, ctx.tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, "vo_pack: scope the timing document write");
            ActionError::internal()
        })?;
    let title = format!("{film} voice-over timing");
    let (document, _size) = crate::documents::actions::create_from_bytes(
        &mut tx,
        &ctx.call(),
        crate::documents::actions::NewBytesDocument {
            action: ACTION,
            title: &title,
            content_type: "application/json",
            kind: "document",
            project_id: None,
            card_id: None,
            parent_document_id: None,
            category: None,
            unit: None,
            meta: Some(json!({"action": ACTION, "step": "timing", "film": film})),
        },
        bytes,
    )
    .await?;
    tx.commit().await.map_err(|error| {
        tracing::error!(%error, "vo_pack: commit the timing document");
        ActionError::internal()
    })?;
    Uuid::parse_str(&document.id).map_err(|error| {
        tracing::error!(%error, "vo_pack: the stored timing document id is not a UUID");
        ActionError::internal()
    })
}

// ── the handler ───────────────────────────────────────────────────────────────────────────

fn vo_pack_handler(pool: &PgPool, ctx: HandlerCtx, input: Value) -> DetachedFuture<'_> {
    Box::pin(async move {
        let input: VoPackIn = serde_json::from_value(input).map_err(ActionError::from_serde)?;
        let outcome = compose(pool, &ctx, input).await?;
        let value = serde_json::to_value(outcome).map_err(ActionError::serialize)?;
        Ok(HandlerOutput::ok(value))
    })
}

async fn compose(
    pool: &PgPool,
    ctx: &HandlerCtx,
    input: VoPackIn,
) -> Result<VoPackOut, ActionError> {
    let film = input.film.trim().to_owned();
    if film.is_empty() {
        return Err(invalid(
            "film",
            "too_short",
            "a voice-over pack needs a film or persona id",
        ));
    }
    let tolerance_seconds = input
        .tolerance_seconds
        .unwrap_or(pure::DEFAULT_TOLERANCE_SECONDS);
    if !tolerance_seconds.is_finite() || tolerance_seconds < 0.0 {
        return Err(invalid(
            "tolerance_seconds",
            "invalid_value",
            "tolerance_seconds must be a non-negative number",
        ));
    }
    if let Some(max) = input.max_words_per_second
        && (!max.is_finite() || max <= 0.0)
    {
        return Err(invalid(
            "max_words_per_second",
            "invalid_value",
            "max_words_per_second must be a positive number",
        ));
    }

    let mut pure_scenes = Vec::with_capacity(input.scenes.len());
    for (index, scene) in input.scenes.iter().enumerate() {
        if let Some(speed) = scene.speed
            && (!speed.is_finite() || !SPEECH_SPEEDS.contains(&speed))
        {
            return Err(invalid(
                &format!("scenes.{index}.speed"),
                "invalid_value",
                format!(
                    "must be in [{}, {}]",
                    SPEECH_SPEEDS.start(),
                    SPEECH_SPEEDS.end()
                ),
            ));
        }
        pure_scenes.push(pure::SceneInput {
            key: scene.key.trim().to_owned(),
            text: scene.text.clone(),
            seconds: scene.seconds,
            has_supplied_audio: scene.audio_document.is_some(),
        });
    }
    pure::validate_scenes(&pure_scenes).map_err(refusal_error)?;

    // Optional storyboard/timeline alignment (keys and scene seconds) before any synthesis.
    let aligned_indices: Vec<usize> = match input.storyboard {
        Some(storyboard_id) => {
            let loaded = fetch_document(pool, ctx.tenant, storyboard_id)
                .await
                .map_err(|error| {
                    invalid(
                        "storyboard",
                        "invalid_value",
                        format!("storyboard document: {}", error.detail),
                    )
                })?;
            let storyboard = parse_storyboard(&loaded.bytes)
                .map_err(|detail| invalid("storyboard", "invalid_value", detail))?;
            let aligned =
                pure::align_to_storyboard(&pure_scenes, &storyboard).map_err(refusal_error)?;
            let index_by_key: BTreeMap<&str, usize> = pure_scenes
                .iter()
                .enumerate()
                .map(|(index, scene)| (scene.key.as_str(), index))
                .collect();
            aligned
                .iter()
                .map(|scene| {
                    index_by_key
                        .get(scene.key.as_str())
                        .copied()
                        .ok_or_else(ActionError::internal)
                })
                .collect::<Result<Vec<_>, _>>()?
        }
        None => (0..input.scenes.len()).collect(),
    };

    // Preflight every synthesis plan before any synthesis is spent: an unsupported language is
    // refused by field with zero calls. The tenant's registered speech provider (when any) is
    // the authority for which languages the endpoint speaks (#2711 P4).
    let provider = crate::integrations::audio::tenant_speech_provider(pool, ctx.tenant).await;
    let mut speech_bodies: Vec<Option<Value>> = (0..input.scenes.len()).map(|_| None).collect();
    for (index, scene) in input.scenes.iter().enumerate() {
        if scene.audio_document.is_some() {
            continue;
        }
        let speech = crate::integrations::audio::SpeechIn {
            text: scene.text.trim().to_owned(),
            voice: scene.voice.clone(),
            speed: scene.speed,
            voice_acting: None,
            lexicon: None,
            language: scene.language.clone(),
        };
        let body = crate::integrations::audio::speech_request_body_with_provider(
            &speech,
            provider.as_ref(),
        )
        .map_err(|error| {
            invalid(
                &format!("scenes.{index}.language"),
                error.code,
                error.detail,
            )
        })?;
        speech_bodies[index] = Some(body);
    }

    // Preflight every supplied audio document: an active `audio/wav` document with a readable
    // RIFF/WAVE header, before any synthesis.
    let mut supplied: Vec<Option<SuppliedAudio>> = (0..input.scenes.len()).map(|_| None).collect();
    for (index, scene) in input.scenes.iter().enumerate() {
        let Some(document_id) = scene.audio_document else {
            continue;
        };
        let field = format!("scenes.{index}.audio_document");
        let key = scene.key.trim();
        let loaded = fetch_document(pool, ctx.tenant, document_id)
            .await
            .map_err(|error| {
                invalid(
                    &field,
                    "invalid_value",
                    format!("scene {key}: supplied audio_document: {}", error.detail),
                )
            })?;
        if loaded.content_type != "audio/wav" {
            return Err(invalid(
                &field,
                "invalid_value",
                format!(
                    "scene {key}: supplied audio_document is {:?}, not audio/wav",
                    loaded.content_type
                ),
            ));
        }
        let Some(duration_seconds) = wav_seconds(&loaded.bytes) else {
            return Err(invalid(
                &field,
                "invalid_wav",
                format!("scene {key}: supplied audio_document has no valid WAV header"),
            ));
        };
        supplied[index] = Some(SuppliedAudio {
            document_id,
            duration_seconds,
        });
    }

    // Synthesise each scene without a supplied document, once, in aligned order; measure every
    // WAV's header duration.
    let deadline = Instant::now() + Duration::from_millis(u64::from(TIMEOUT_MS) - SAFETY_MARGIN_MS);
    let mut audio_documents: BTreeMap<String, Uuid> = BTreeMap::new();
    let mut measurements = Vec::with_capacity(aligned_indices.len());
    for &index in &aligned_indices {
        let key = input.scenes[index].key.trim().to_owned();
        let (document_id, duration_seconds) = match supplied[index].take() {
            Some(audio) => (audio.document_id, audio.duration_seconds),
            None => {
                let body = speech_bodies[index]
                    .take()
                    .ok_or_else(ActionError::internal)?;
                let speech_deadline = step_deadline(deadline, SPEECH_BUDGET_MS);
                let document_id = synthesise(pool, ctx, body, speech_deadline).await?;
                let loaded = fetch_document(pool, ctx.tenant, document_id)
                    .await
                    .map_err(|error| {
                        tracing::error!(%error, %document_id, "vo_pack: read the synthesised WAV");
                        error
                    })?;
                let duration_seconds = if loaded.content_type == "audio/wav" {
                    wav_seconds(&loaded.bytes)
                } else {
                    None
                };
                let Some(duration_seconds) = duration_seconds else {
                    return Err(invalid(
                        &format!("scenes.{index}.audio_document"),
                        "invalid_wav",
                        format!("scene {key}: the synthesised document has no valid WAV header"),
                    ));
                };
                (document_id, duration_seconds)
            }
        };
        audio_documents.insert(key, document_id);
        measurements.push(pure::SceneMeasurement {
            duration_seconds,
            wav_document_id: document_id.to_string(),
        });
    }

    let ordered_scenes: Vec<pure::SceneInput> = aligned_indices
        .iter()
        .map(|&index| pure_scenes[index].clone())
        .collect();
    let manifest = pure::build_timing_manifest(
        &film,
        &ordered_scenes,
        &measurements,
        tolerance_seconds,
        input.max_words_per_second,
    )
    .map_err(refusal_error)?;
    let bytes = serde_json::to_vec_pretty(&manifest).map_err(ActionError::serialize)?;
    let timing_document_id = store_timing_document(pool, ctx, &film, bytes).await?;

    let scenes = manifest
        .scenes
        .iter()
        .map(|scene| {
            let wav_document_id = Uuid::parse_str(&scene.wav_document_id).map_err(|error| {
                tracing::error!(%error, "vo_pack: the measured document id is not a UUID");
                ActionError::internal()
            })?;
            Ok(SceneTimingOut {
                key: scene.key.clone(),
                seconds: scene.seconds,
                duration_seconds: scene.duration_seconds,
                text: scene.text.clone(),
                words: scene.words,
                words_per_second: scene.words_per_second,
                wav_document_id,
            })
        })
        .collect::<Result<Vec<_>, ActionError>>()?;
    let totals = TotalsOut {
        scene_count: manifest.totals.scene_count,
        seconds: manifest.totals.seconds,
        duration_seconds: manifest.totals.duration_seconds,
        words: manifest.totals.words,
        words_per_second: manifest.totals.words_per_second,
        max_scene_words_per_second: manifest.totals.max_scene_words_per_second,
    };
    Ok(VoPackOut {
        film: manifest.film,
        documents: audio_documents,
        timing_document_id,
        scenes,
        totals,
    })
}

/// Invoke the registered `produce.speech` action once with one planned request body and return
/// its stored WAV document id.
async fn synthesise(
    pool: &PgPool,
    ctx: &HandlerCtx,
    body: Value,
    deadline: Instant,
) -> Result<Uuid, ActionError> {
    let output = invoke_step_before(pool, ctx, "vo_pack", SPEECH_ACTION, body, deadline).await?;
    output_document_id("vo_pack", &output)
}

/// Invoke one registered action through the engine and return its output value.
async fn invoke_step(
    pool: &PgPool,
    ctx: &HandlerCtx,
    step: &'static str,
    action: &str,
    input: Value,
) -> Result<Value, ActionError> {
    let request = InvokeRequest {
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: ctx.approval_id,
        actor_id: ctx.actor_id,
        actor_kind: ctx.actor_kind.clone(),
        role: ctx.role,
        policy: ctx.policy.clone(),
        authority: Authority::Internal,
        request_id: ctx.request_id.clone(),
        trace_id: None,
        depth: ctx.depth.saturating_add(1),
        app_key: ctx.app_key.clone(),
        usage: ctx.usage.clone(),
        credential_alias: None,
    };
    let outcome = crate::invoke::invoke(pool, crate::registry::registry(), ctx.tenant, request)
        .await
        .map_err(|error| {
            tracing::warn!(
                action,
                step,
                status = error.status,
                code = error.code,
                detail = %error.detail,
                "vo_pack: a composed action refused"
            );
            ActionError::new(
                error.status,
                error.code,
                format!("{step}: {}: {}", error.code, error.detail),
            )
        })?;
    outcome.body.get("output").cloned().ok_or_else(|| {
        tracing::error!(
            action,
            step,
            "vo_pack: the composed action returned no output"
        );
        ActionError::internal()
    })
}

/// Invoke one registered action bounded by the step's own deadline (synchronous legs).
async fn invoke_step_before(
    pool: &PgPool,
    ctx: &HandlerCtx,
    step: &'static str,
    action: &str,
    input: Value,
    deadline: Instant,
) -> Result<Value, ActionError> {
    let left = deadline.saturating_duration_since(Instant::now());
    if left.is_zero() {
        return Err(synchronous_step_timeout(step));
    }
    match tokio::time::timeout(left, invoke_step(pool, ctx, step, action, input)).await {
        Ok(result) => result,
        Err(_) => Err(synchronous_step_timeout(step)),
    }
}

fn synchronous_step_timeout(step: &'static str) -> ActionError {
    tracing::warn!(step, "vo_pack: the synchronous step's deadline elapsed");
    ActionError::new(
        504,
        "vo-pack-step-timeout",
        format!(
            "{step}: the step did not finish before its deadline inside the chain's \
             {TIMEOUT_MS} ms budget"
        ),
    )
}

fn step_deadline(chain: Instant, budget_ms: u64) -> Instant {
    let step = Instant::now() + Duration::from_millis(budget_ms);
    if step < chain { step } else { chain }
}

fn output_document_id(step: &'static str, output: &Value) -> Result<Uuid, ActionError> {
    output
        .get("document")
        .and_then(|document| document.get("id"))
        .and_then(Value::as_str)
        .and_then(|id| Uuid::parse_str(id).ok())
        .ok_or_else(|| {
            tracing::error!(step, %output, "vo_pack: the composed action stored no document");
            ActionError::internal()
        })
}

// ── registration ──────────────────────────────────────────────────────────────────────────

fn vo_pack_input() -> schemars::Schema {
    schemars::schema_for!(VoPackIn)
}

fn vo_pack_output() -> schemars::Schema {
    schemars::schema_for!(VoPackOut)
}

fn vo_pack_spec() -> ActionSpec {
    ActionSpec {
        name: Cow::Borrowed(ACTION),
        version: 1,
        kind: ActionKind::Internal,
        input: SchemaRef::Compiled(vo_pack_input),
        output: SchemaRef::Compiled(vo_pack_output),
        // It synthesises narration through the speech capability and stores documents.
        scopes: Cow::Borrowed(&[Scope::CapabilitiesWrite]),
        idempotent: false,
        timeout_ms: TIMEOUT_MS,
        effect: Effect::Spend,
        confirm: Confirm::None,
        tenancy: Tenancy::Tenant,
        agent: AgentHints::default(),
        task_capable: false,
        captures_usage: false,
        artefact: None,
        approval_target: None,
        // Detached: no invocation transaction is held while the narration legs run (#1735 P3).
        handler: HandlerRef::Detached(vo_pack_handler),
    }
}
inventory::submit! { ActionRegistration::new(vo_pack_spec) }
