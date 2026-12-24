//! `media.captions` — a stored audio document's transcript mapped to per-shot SRT/VTT cues
//! (#1819 U1).
//!
//! A run's shot list carries a declared duration per shot; the ASR host returns timestamped
//! segments for the whole audio. This action joins the two: each segment is placed in the shot
//! whose cumulative window contains its start, and the export is serialised with **absolute**
//! times (the shot window's start plus the shot-local cue), so one caption file can be attached to
//! the assembled video.
//!
//! **Why an internal action with its own transport.** The composition is not a passthrough: the
//! transcription call is one leg, and the other legs — the shot-window mapping, the blank-text
//! refusal and the stored export — are local and transactional, which no
//! [`HandlerRef::External`](crate::spec::HandlerRef::External) can express. The shape mirrors
//! `produce.rs`: the transport owns its own timeout and error mapping, which is the one reason
//! this file is on the no-reqwest allowlist (`crates/api/tests/externals_declared.rs`).
//!
//! **The destination.** Resolved from the tenant's canonical v2 `asr` registration row
//! (`conveyor#3209`): there is no deployment environment fallback, and a missing row or
//! destination is the typed `unconfigured(asr)` refusal. The row's top-level `model`, when
//! present, is forwarded with the transcription request.
//!
//! **The credential.** The tenant's sealed `asr.token` is tried first (the canonical service
//! credential), then `licence.token` for the ASR host's licence gate. The ASR host's gate
//! resolves the tenant from the token itself and refuses an anonymous call: it reads the
//! credential from `X-Tenant-Id: Bearer <token>` first and `Authorization` second (#410,
//! measured 2026-11-19). The opened token is presented in both headers; an unsealed tenant is
//! refused before any call, and a gate refusal stays a typed conveyor refusal rather than a
//! passthrough 401/503.

use std::time::Duration;

use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::documents::actions::{DocumentOut, NewBytesDocument, create_from_bytes, fetch_bytes};
use crate::integrations::audio::LICENCE_TOKEN_SECRET;
use crate::integrations::jobs::{self, JobAttempt, JobCall};
use crate::invoke::{ActionError, HandlerCtx, bearer_from_secret, licence_refusal_marker};
use crate::service_endpoint::gateway::join_endpoint;
use crate::service_endpoint::probe::{ClientError, guarded_client};
use crate::spec::FieldError;

/// The action name, exactly as the registry declares it.
pub const ACTION: &str = "media.captions";

/// The canonical transcription service key.
const SERVICE: &str = "asr";

/// The route the ASR host mounts for an OpenAI-shaped transcription.
const PATH: &str = "/v1/audio/transcriptions";

/// The host shares one queue with the estate's speech and image work; the same budget
/// `media.transcribe` declares covers a long narration plus the wait behind a render.
const TIMEOUT_MS: u32 = 600_000;

/// The stored type of an SRT export. Both caption types are on the document allowlist
/// (`documents::ALLOWED_CONTENT_TYPES`) and both are checked for UTF-8 in `bytes_match_type`.
const SRT_CONTENT_TYPE: &str = "application/x-subrip";
/// The stored type of a WebVTT export.
const VTT_CONTENT_TYPE: &str = "text/vtt";

/// The export format the caller asks for; the serialiser and the stored content type follow it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum CaptionFormat {
    /// SubRip: `HH:MM:SS,mmm` timestamps and numbered cues.
    Srt,
    /// WebVTT: a `WEBVTT` header and `HH:MM:SS.mmm` timestamps.
    Vtt,
}

impl CaptionFormat {
    /// The document type the export is stored as.
    fn content_type(self) -> &'static str {
        match self {
            Self::Srt => SRT_CONTENT_TYPE,
            Self::Vtt => VTT_CONTENT_TYPE,
        }
    }

    /// The export document's display title.
    fn title(self) -> &'static str {
        match self {
            Self::Srt => "Captions (.srt)",
            Self::Vtt => "Captions (.vtt)",
        }
    }
}

/// One shot of the timeline the caller declares: its position and how long it runs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CaptionShotIn {
    /// The shot's position, `0..n` in order; it is the `shot_index` the cues are returned under.
    pub index: u32,
    /// The shot's duration in milliseconds; at least 1.
    pub duration_ms: u32,
}

/// `media.captions` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CaptionsIn {
    /// The stored audio document to transcribe, by id.
    pub document: Uuid,
    /// The shot list the transcript is cut into, in timeline order; at least one shot.
    pub shots: Vec<CaptionShotIn>,
    /// `srt` or `vtt`; the export is stored in this format.
    pub format: CaptionFormat,
}

/// One cue, timed from the start of its shot.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct CaptionCueOut {
    /// Seconds from the start of the shot.
    pub start: f64,
    /// Seconds from the start of the shot; at most the shot's duration.
    pub end: f64,
    /// The ASR segment's text, never split across shots.
    pub text: String,
}

/// One shot's cues. A shot with no cue is omitted from [`CaptionsOut::captions`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ShotCaptionOut {
    /// The shot's declared index.
    pub shot_index: u32,
    /// The shot's cues, in transcript order.
    pub cues: Vec<CaptionCueOut>,
}

/// `media.captions` output: the per-shot cues, the format, and the stored export document.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CaptionsOut {
    /// One entry per shot that carries cues; a cue-less shot is omitted.
    pub captions: Vec<ShotCaptionOut>,
    /// The format the export was stored in.
    pub format: CaptionFormat,
    /// The tenant document the export was stored as.
    pub document: DocumentOut,
}

/// The ASR host's `response_format=verbose_json` answer, read only for its segments.
#[derive(Debug, Deserialize)]
struct VerboseJson {
    /// Absent in a body that carries no transcript at all; read as "no speech".
    #[serde(default)]
    segments: Vec<AsrSegment>,
}

/// One timestamped segment of the host's answer. The envelope carries more members (`words`,
/// `language`, `duration`, …); they are deliberately not modelled, so they can never leak into
/// the action's output.
#[derive(Debug, Deserialize)]
struct AsrSegment {
    /// Seconds from the start of the audio.
    start: f64,
    /// Seconds from the start of the audio.
    end: f64,
    /// What was said.
    text: String,
}

/// One shot's window on the audio: cumulative durations, converted to seconds once.
#[derive(Clone, Copy, Debug, PartialEq)]
struct ShotWindow {
    index: u32,
    start: f64,
    end: f64,
    duration: f64,
}

/// One cue on the audio's own timeline — the shot window's start plus the shot-local cue — which
/// is what the serialisers write.
#[derive(Clone, Debug, PartialEq)]
struct AbsoluteCue {
    start: f64,
    end: f64,
    text: String,
}

/// A `422` naming the field, with the code the caller can act on.
fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

/// Validate the shot list and turn it into contiguous half-open windows in seconds.
///
/// The indices must be `0..n` in order: the output keys cues by `shot_index`, so a gap or a
/// reordering would make two shots answer to one index.
fn shot_windows(shots: &[CaptionShotIn]) -> Result<Vec<ShotWindow>, ActionError> {
    if shots.is_empty() {
        return Err(invalid("shots", "empty", "must contain at least 1 shot"));
    }
    let mut windows = Vec::with_capacity(shots.len());
    let mut start_ms: u64 = 0;
    for (position, shot) in shots.iter().enumerate() {
        if shot.index as usize != position {
            return Err(invalid(
                &format!("shots.{position}.index"),
                "out_of_order",
                format!(
                    "shot indices must be 0..{} in order; found {} at position {position}",
                    shots.len() - 1,
                    shot.index
                ),
            ));
        }
        if shot.duration_ms == 0 {
            return Err(invalid(
                &format!("shots.{position}.duration_ms"),
                "invalid_value",
                "must be at least 1 millisecond",
            ));
        }
        let duration_ms = u64::from(shot.duration_ms);
        windows.push(ShotWindow {
            index: shot.index,
            start: start_ms as f64 / 1000.0,
            end: (start_ms + duration_ms) as f64 / 1000.0,
            duration: duration_ms as f64 / 1000.0,
        });
        start_ms += duration_ms;
    }
    Ok(windows)
}

/// Parse the host's verbose_json answer into its segments.
fn parse_segments(body: &[u8]) -> Result<Vec<AsrSegment>, ActionError> {
    let verbose: VerboseJson = serde_json::from_slice(body).map_err(|error| {
        tracing::warn!(%error, "media.captions: the transcription host's answer is not verbose_json");
        ActionError::upstream_failed(SERVICE, 502)
    })?;
    Ok(verbose.segments)
}

/// False when the host answered with no segment text at all — the caller's typed refusal.
fn has_speech(segments: &[AsrSegment]) -> bool {
    segments
        .iter()
        .any(|segment| !segment.text.trim().is_empty())
}

/// The `422` for a transcription that carries no speech text to time.
fn no_speech_text() -> ActionError {
    ActionError::new(
        422,
        "no-speech-text",
        "media.captions: the transcription host returned no segment carrying speech text (the \
         verbose_json's `segments` were absent, empty, or all blank); there is no speech text to \
         map to the shot list, so no captions document was written",
    )
}

/// Map each segment to the shot whose window contains its start, and build both views of the
/// cues: per-shot (shot-local seconds) and absolute (window start + local cue).
///
/// The text is never split: a segment that crosses a shot boundary stays whole in the shot where
/// it starts, and its end is clipped to that shot. A blank segment carries nothing and is skipped.
/// A non-blank segment starting outside every declared window is **refused**: the shot plan must
/// cover the audio the host transcribed, and dropping the text silently would produce a caption
/// export that is missing words the video actually says.
fn map_segments(
    windows: &[ShotWindow],
    segments: &[AsrSegment],
) -> Result<(Vec<ShotCaptionOut>, Vec<AbsoluteCue>), ActionError> {
    let mut per_shot: Vec<Vec<CaptionCueOut>> = windows.iter().map(|_| Vec::new()).collect();
    for (index, segment) in segments.iter().enumerate() {
        if segment.text.trim().is_empty() {
            continue;
        }
        let Some((position, window)) = windows
            .iter()
            .enumerate()
            .find(|(_, window)| segment.start >= window.start && segment.start < window.end)
        else {
            let plan_seconds = windows.last().map(|window| window.end).unwrap_or_default();
            return Err(ActionError::new(
                422,
                "segment-outside-shots",
                format!(
                    "media.captions: transcript segment {index} starts at {:.3}s, outside every                      shot window (the plan covers {plan_seconds:.3}s of audio); expand the shot                      plan or trim the audio rather than losing the segment's text",
                    segment.start
                ),
            ));
        };
        let start = segment.start - window.start;
        let mut end = segment.end.min(window.end) - window.start;
        if end <= start {
            // A segment whose end collapsed (or precedes its start) still says something in this
            // shot: hold the cue for the shot's whole duration rather than write a zero-length one.
            end = window.duration;
        }
        per_shot[position].push(CaptionCueOut {
            start,
            end,
            text: segment.text.clone(),
        });
    }

    let mut captions = Vec::new();
    let mut absolute = Vec::new();
    for (position, cues) in per_shot.into_iter().enumerate() {
        if cues.is_empty() {
            continue;
        }
        let window = windows[position];
        for cue in &cues {
            absolute.push(AbsoluteCue {
                start: window.start + cue.start,
                end: window.start + cue.end,
                text: cue.text.clone(),
            });
        }
        captions.push(ShotCaptionOut {
            shot_index: window.index,
            cues,
        });
    }
    Ok((captions, absolute))
}

/// `HH:MM:SS<separator>mmm` — a comma for SRT, a dot for WebVTT.
fn timestamp(seconds: f64, separator: char) -> String {
    let total_ms = (seconds.max(0.0) * 1000.0).round() as u64;
    format!(
        "{:02}:{:02}:{:02}{separator}{:03}",
        total_ms / 3_600_000,
        (total_ms / 60_000) % 60,
        (total_ms / 1000) % 60,
        total_ms % 1000,
    )
}

/// The SubRip export: numbered cues with comma-separated absolute timestamps.
fn srt(cues: &[AbsoluteCue]) -> String {
    let mut out = String::new();
    for (number, cue) in cues.iter().enumerate() {
        out.push_str(&(number + 1).to_string());
        out.push('\n');
        out.push_str(&timestamp(cue.start, ','));
        out.push_str(" --> ");
        out.push_str(&timestamp(cue.end, ','));
        out.push('\n');
        out.push_str(&cue.text);
        out.push_str("\n\n");
    }
    out
}

/// The WebVTT export: the `WEBVTT` header and dot-separated absolute timestamps.
fn vtt(cues: &[AbsoluteCue]) -> String {
    let mut out = String::from("WEBVTT\n\n");
    for cue in cues {
        out.push_str(&timestamp(cue.start, '.'));
        out.push_str(" --> ");
        out.push_str(&timestamp(cue.end, '.'));
        out.push('\n');
        out.push_str(&cue.text);
        out.push_str("\n\n");
    }
    out
}

/// Transcribe a stored audio document and store its transcript as per-shot captions.
#[crate::action(
    name = "media.captions",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 600_000,
    effect = "spend",
    confirm = "none",
    tenancy = "tenant"
)]
async fn media_captions(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CaptionsIn,
) -> Result<CaptionsOut, ActionError> {
    let windows = shot_windows(&input.shots)?;
    let loaded = fetch_bytes(tx, ctx.tenant, input.document, ACTION).await?;

    // The canonical v2 registration row: destination and top-level model, no environment leg.
    let record = crate::service_endpoint::registry::read_row(&mut *tx, ctx.tenant, SERVICE)
        .await
        .map_err(|error| {
            tracing::error!(%error, action = ACTION, "read the tenant ASR registration");
            ActionError::internal()
        })?
        .ok_or_else(|| ActionError::tenant_service_unconfigured(SERVICE))?;
    let base = record
        .destination_url
        .as_deref()
        .map(str::trim)
        .filter(|base| !base.is_empty())
        .ok_or_else(|| ActionError::tenant_service_unconfigured(SERVICE))?
        .to_owned();
    let model = record
        .model
        .as_deref()
        .map(str::trim)
        .filter(|model| !model.is_empty())
        .map(str::to_owned);

    // The tenant's sealed credential: the canonical `asr.token` first, then the licence token the
    // ASR host's gate introspects. The host resolves the tenant from the token itself, so a bare
    // tenant id is refused as an invalid token (#410).
    let canonical_secret = crate::service_endpoint::service::credential_name(SERVICE);
    let mut token = None;
    for name in [canonical_secret.as_str(), LICENCE_TOKEN_SECRET] {
        match store::secret::open_named_tx(&mut *tx, ctx.tenant, name).await {
            Ok(bytes) => {
                if let Some(found) = bearer_from_secret(bytes) {
                    token = Some(found);
                    break;
                }
            }
            Err(store::secret::SecretError::NotFound) => {}
            Err(error) => return Err(crate::documents::secret_error(error, ACTION)),
        }
    }
    let token = token.ok_or_else(|| ActionError::licence_unconfigured(ctx.tenant))?;

    let content_type = loaded.content_type.clone();
    let bearer = format!("Bearer {token}");
    let headers = vec![
        (
            reqwest::header::AUTHORIZATION.as_str().to_owned(),
            bearer.clone(),
        ),
        ("X-Tenant-Id".to_owned(), bearer.clone()),
    ];
    let job_input = serde_json::json!({
        "audio_base64": jobs::encode_base64(&loaded.bytes),
        "filename": jobs::upload_filename(&content_type),
        "word_timestamps": false,
        "return_srt": false,
    });
    // This transport owns its own timeout and error mapping, exactly as `produce.rs` does.
    let client = match guarded_client(&base, Some(Duration::from_millis(u64::from(TIMEOUT_MS))))
        .await
    {
        Ok(client) => client,
        Err(ClientError::Refused(refusal)) => {
            tracing::warn!(
                service = SERVICE,
                action = ACTION,
                reason = refusal.reason_code,
                "the ASR destination was refused by policy"
            );
            return Err(crate::service_endpoint::probe::refusal_action_error(
                &refusal,
            ));
        }
        Err(ClientError::Unreachable(detail)) => {
            tracing::warn!(service = SERVICE, action = ACTION, %detail, "the ASR destination is unreachable");
            return Err(ActionError::upstream_failed(SERVICE, 502));
        }
    };
    let (status, body) = match jobs::run(JobCall {
        client: &client,
        base: &base,
        headers: &headers,
        kind: "transcription",
        input: &job_input,
        timeout_ms: TIMEOUT_MS,
        poll_interval: None,
        service: SERVICE,
        action: ACTION,
    })
    .await
    {
        // The ASR job stores the TranscriptionResponse JSON; its `segments[].{start,end,text}`
        // is the same shape the verbose_json parser reads.
        JobAttempt::Answer { status, body, .. } => (status, bytes::Bytes::from(body)),
        JobAttempt::Unsupported => {
            let part = reqwest::multipart::Part::bytes(loaded.bytes)
                .file_name("upload")
                .mime_str(&content_type)
                .map_err(|_| ActionError::internal())?;
            let mut form = reqwest::multipart::Form::new()
                .part("file", part)
                .text("response_format", "verbose_json");
            if let Some(model) = model {
                form = form.text("model", model);
            }
            let response = client
                .post(join_endpoint(&base, PATH))
                .header(reqwest::header::AUTHORIZATION, bearer.clone())
                .header("X-Tenant-Id", bearer)
                .multipart(form)
                .send()
                .await
                .map_err(|error| {
                    if error.is_timeout() {
                        ActionError::timeout(ACTION, TIMEOUT_MS)
                    } else {
                        ActionError::upstream_failed(SERVICE, 502)
                    }
                })?;
            let status = response.status();
            if status.is_redirection() {
                return Err(crate::service_endpoint::probe::redirect_action_error());
            }
            let body = response
                .bytes()
                .await
                .map_err(|_| ActionError::upstream_failed(SERVICE, status.as_u16()))?;
            (status, body)
        }
        JobAttempt::Timeout => return Err(ActionError::timeout(ACTION, TIMEOUT_MS)),
        JobAttempt::Unreachable => return Err(ActionError::upstream_failed(SERVICE, 502)),
    };
    if status.is_redirection() {
        return Err(crate::service_endpoint::probe::redirect_action_error());
    }
    if !status.is_success() {
        let upstream: String = String::from_utf8_lossy(&body).chars().take(512).collect();
        if let Some(marker) =
            licence_refusal_marker(Some(LICENCE_TOKEN_SECRET), status.as_u16(), &body)
        {
            tracing::warn!(
                service = SERVICE,
                status = status.as_u16(),
                marker,
                upstream = %upstream,
                "media.captions: the licence gate did not admit the tenant's credential"
            );
            return Err(ActionError::licence_refused(SERVICE, ctx.tenant, marker));
        }
        tracing::warn!(
            service = SERVICE,
            status = status.as_u16(),
            upstream = %upstream,
            "media.captions: the transcription host refused the call"
        );
        return Err(ActionError::upstream_failed(SERVICE, status.as_u16()));
    }

    let segments = parse_segments(&body)?;
    if !has_speech(&segments) {
        return Err(no_speech_text());
    }
    let (captions, absolute) = map_segments(&windows, &segments)?;
    let bytes = match input.format {
        CaptionFormat::Srt => srt(&absolute).into_bytes(),
        CaptionFormat::Vtt => vtt(&absolute).into_bytes(),
    };
    let (document, _size) = create_from_bytes(
        tx,
        &ctx.call(),
        NewBytesDocument {
            action: ACTION,
            title: input.format.title(),
            content_type: input.format.content_type(),
            kind: "export",
            project_id: None,
            card_id: None,
            parent_document_id: None,
            category: None,
            unit: None,
            meta: None,
        },
        bytes,
    )
    .await?;
    Ok(CaptionsOut {
        captions,
        format: input.format,
        document,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shots(durations: &[u32]) -> Vec<CaptionShotIn> {
        durations
            .iter()
            .enumerate()
            .map(|(index, duration_ms)| CaptionShotIn {
                index: index as u32,
                duration_ms: *duration_ms,
            })
            .collect()
    }

    fn segment(start: f64, end: f64, text: &str) -> AsrSegment {
        AsrSegment {
            start,
            end,
            text: text.to_owned(),
        }
    }

    #[test]
    fn the_windows_are_the_cumulative_shot_durations() {
        let windows = shot_windows(&shots(&[2000, 3000])).expect("valid shots");
        assert_eq!(
            windows[0],
            ShotWindow {
                index: 0,
                start: 0.0,
                end: 2.0,
                duration: 2.0,
            }
        );
        assert_eq!(
            windows[1],
            ShotWindow {
                index: 1,
                start: 2.0,
                end: 5.0,
                duration: 3.0,
            }
        );
    }

    #[test]
    fn an_empty_out_of_order_or_zero_length_shot_list_is_refused() {
        assert!(shot_windows(&[]).is_err(), "an empty list has no window");
        let out_of_order = vec![
            CaptionShotIn {
                index: 1,
                duration_ms: 1000,
            },
            CaptionShotIn {
                index: 0,
                duration_ms: 1000,
            },
        ];
        assert!(
            shot_windows(&out_of_order).is_err(),
            "the indices must be 0..n in order"
        );
        assert!(
            shot_windows(&[CaptionShotIn {
                index: 0,
                duration_ms: 0,
            }])
            .is_err(),
            "a zero-length shot has no window"
        );
    }

    #[test]
    fn segments_map_to_shot_local_cues_and_absolute_export_times() {
        let windows = shot_windows(&shots(&[2000, 3000])).expect("valid shots");
        let segments = [segment(0.5, 1.5, "first"), segment(2.5, 4.0, "second")];
        let (captions, absolute) = map_segments(&windows, &segments).expect("mapped");
        assert_eq!(captions.len(), 2);
        assert_eq!(captions[0].shot_index, 0);
        assert_eq!(
            captions[0].cues,
            vec![CaptionCueOut {
                start: 0.5,
                end: 1.5,
                text: "first".to_owned(),
            }],
            "the first segment is 0.5–1.5s into the first shot"
        );
        assert_eq!(captions[1].shot_index, 1);
        assert_eq!(
            captions[1].cues,
            vec![CaptionCueOut {
                start: 0.5,
                end: 2.0,
                text: "second".to_owned(),
            }],
            "a segment starting 2.5s in is 0.5s into the second shot"
        );
        assert_eq!(
            absolute[1],
            AbsoluteCue {
                start: 2.5,
                end: 4.0,
                text: "second".to_owned(),
            }
        );
    }

    #[test]
    fn a_segment_stays_in_the_shot_it_starts_in_and_is_clipped_to_it() {
        let windows = shot_windows(&shots(&[2000])).expect("valid shots");
        let (captions, _) = map_segments(&windows, &[segment(1.5, 3.0, "tail")]).expect("clipped");
        assert_eq!(
            captions[0].cues[0],
            CaptionCueOut {
                start: 1.5,
                end: 2.0,
                text: "tail".to_owned(),
            },
            "the text is never split; its end is clipped to the shot"
        );
        let (captions, _) =
            map_segments(&windows, &[segment(0.5, 0.25, "odd")]).expect("collapsed");
        assert_eq!(
            captions[0].cues[0],
            CaptionCueOut {
                start: 0.5,
                end: 2.0,
                text: "odd".to_owned(),
            },
            "a collapsed end becomes the shot's duration"
        );
    }

    #[test]
    fn a_blank_segment_produces_no_cue_and_an_unmapped_segment_is_refused() {
        let windows = shot_windows(&shots(&[2000])).expect("valid shots");
        let (captions, absolute) =
            map_segments(&windows, &[segment(0.0, 1.0, "  ")]).expect("a blank segment is skipped");
        assert!(captions.is_empty(), "{captions:?}");
        assert!(absolute.is_empty(), "{absolute:?}");

        // The plan covers 2.0s; a non-blank segment starting at 3.0s would lose its text if it
        // were dropped, so it is refused instead.
        let error = map_segments(&windows, &[segment(3.0, 4.0, "beyond")])
            .expect_err("a segment outside every shot must be refused");
        assert_eq!(error.code, "segment-outside-shots", "{}", error.detail);
    }

    #[test]
    fn only_a_segment_carrying_text_is_speech() {
        assert!(!has_speech(&[]), "no segments is no speech");
        assert!(
            !has_speech(&[segment(0.0, 1.0, " ")]),
            "an all-blank answer is no speech"
        );
        assert!(
            has_speech(&[segment(0.0, 1.0, " "), segment(1.0, 2.0, "heard")]),
            "any non-blank segment is speech"
        );
    }

    #[test]
    fn a_body_without_segments_parses_as_no_speech() {
        let parsed =
            parse_segments(br#"{"language":"en","duration":4.0}"#).expect("a verbose_json");
        assert!(!has_speech(&parsed));
        assert!(
            parse_segments(b"not json").is_err(),
            "the host broke its contract"
        );
    }

    #[test]
    fn srt_numbers_its_cues_and_uses_comma_timestamps() {
        let cues = vec![
            AbsoluteCue {
                start: 0.5,
                end: 1.5,
                text: "first".to_owned(),
            },
            AbsoluteCue {
                start: 2.5,
                end: 4.0,
                text: "second".to_owned(),
            },
        ];
        assert_eq!(
            srt(&cues),
            "1\n00:00:00,500 --> 00:00:01,500\nfirst\n\n2\n00:00:02,500 --> 00:00:04,000\nsecond\n\n"
        );
    }

    #[test]
    fn vtt_starts_with_the_header_and_uses_dot_timestamps() {
        let cues = vec![AbsoluteCue {
            start: 0.5,
            end: 1.5,
            text: "first".to_owned(),
        }];
        let text = vtt(&cues);
        assert!(text.starts_with("WEBVTT\n\n"), "{text}");
        assert!(
            text.contains("00:00:00.500 --> 00:00:01.500\nfirst"),
            "{text}"
        );
    }

    #[test]
    fn timestamps_roll_over_minutes_and_hours() {
        assert_eq!(timestamp(0.0, ','), "00:00:00,000");
        assert_eq!(timestamp(3661.25, '.'), "01:01:01.250");
    }
}
