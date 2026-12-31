#![forbid(unsafe_code)]
//! M5V — the caption editor's two actions (`docs/plans/merqi/M5V/video-editor-design.md`
//! §5.2 rows 16–17).
//!
//! `studio.caption_transcribe` is a transport over the tenant's ASR service: it uploads one
//! media-bin document, reads the host's timestamped segments (with word timings when the caller
//! asks for them) and stores them as one `category = 'caption'` document whose body is the
//! canonical JSON of `studio.caption-transcript/1`. The service resolution and the credential
//! order are [`super::providers::transcribe`]'s — the same BYO path (tenant `service_endpoint`
//! row, then the process environment) and sealed-credential order `studio.media_generate` uses.
//! The cues are built here, not by the transport: the host speaks seconds, the timeline speaks
//! 90 kHz ticks, and the timeline refuses overlapping cues, so a boundary that rounds into a
//! one-tick overlap is clamped and a collapsed word is dropped.
//!
//! `studio.caption_update` writes **one ordinary timeline revision** replacing the named caption
//! track's whole cue list (design §4.4). It reuses the apply path's revision writer
//! ([`write_timeline_version_tx`]) and its conflict shape ([`version_conflict`]): a stale
//! `expected_version` is the same `409 version_mismatch` carrying a `studio.conflict/1` body that
//! `studio.timeline_apply` answers, because the revision write performs the same optimistic
//! concurrency check. The post-image runs the apply's validation — the derived duration floor,
//! [`TimelineBody::validate`] and [`validate_media_tx`] — plus field-level cue checks before it,
//! so a malformed cue is a typed 422 naming the cue, never a stored invalid body.
//!
//! The caption document is not a second timeline: it is the transcription the editor started
//! from. The edit itself remains the one `category = 'timeline'` document of §3.2.

use rust_decimal::Decimal;
use rust_decimal::prelude::FromPrimitive;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use conveyor_domain::compare::{canonical_json, content_hash};
use conveyor_store as store;
use conveyor_store::document::NewDocument;

use crate::control::invalid;
use crate::documents::actions::fetch_bytes;
use crate::integrations::audio::wav_duration_secs;
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

use super::clip_ops::{probe_result_tx, probed_seconds};
use super::providers::{TranscribedSegment, TranscribedWord};
use super::timeline::{
    CaptionWord, Cue, CueStyle, TICKS_PER_SECOND, TimelineBody, TrackKind, body_value_of,
    expected_version_of, named_versions_of, studio_meta, timeline_record_tx, validate_media_tx,
    version_conflict, write_timeline_version_tx,
};

/// The stored caption transcript's document category (§3.3's role table reserves `captions` for
/// the sidecar export; this is the editable master the CaptionEditor reads).
const CAPTION_CATEGORY: &str = "caption";

/// The caption transcript body's schema discriminator.
pub const TRANSCRIPT_SCHEMA: &str = "studio.caption-transcript/1";

/// The transcript document's display title.
const TRANSCRIPT_TITLE: &str = "Caption transcript";

/// The longest language tag accepted: a BCP-47 tag is at most 35 characters (RFC 5646 §4.4.1).
const MAX_LANGUAGE_CHARS: usize = 35;

/// The cue style of §4.5's concrete example, used for every cue a transcription mints.
fn default_style() -> CueStyle {
    CueStyle {
        font: "Inter".to_owned(),
        size_pt: 48.0,
        color: "#FFFFFF".to_owned(),
        background: "#00000099".to_owned(),
        position: "bottom".to_owned(),
        max_chars_per_line: 42,
    }
}

/// `studio.caption_transcribe` input (§5.2 row 16).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CaptionTranscribeIn {
    /// The media-bin document to transcribe.
    pub media_document_id: Uuid,
    /// The ASR language hint (`en`, `pt-BR`, …).
    pub language: String,
    /// Ask the host for word-level timings (§4.4's karaoke burn-in).
    pub word_timing: bool,
}

/// `studio.caption_transcribe` output: the cues, and the caption document they were stored in.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CaptionTranscribeOut {
    /// The cue list, ready for a caption track (§4.4).
    pub cues: Vec<Cue>,
    /// The stored `studio.caption-transcript/1` document.
    pub document_id: String,
}

/// Transcribe one media document and store its cues as a caption document.
#[crate::action(
    name = "studio.caption_transcribe",
    version = 1,
    kind = "internal",
    scopes = ["studio:write"],
    idempotent = true,
    timeout_ms = 600_000,
    effect = "spend",
    confirm = "none",
    tenancy = "tenant",
    captures_usage = true
)]
async fn studio_caption_transcribe(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CaptionTranscribeIn,
) -> Result<HandlerOutput<CaptionTranscribeOut>, ActionError> {
    let action = "studio.caption_transcribe";
    let language = input.language.trim();
    if language.is_empty() {
        return Err(invalid(
            "language",
            "required",
            "a transcription needs a language",
        ));
    }
    if language.chars().count() > MAX_LANGUAGE_CHARS {
        return Err(invalid(
            "language",
            "invalid_value",
            format!("a language tag is capped at {MAX_LANGUAGE_CHARS} characters"),
        ));
    }
    // The media row: active, with bytes, and its card/project link the caption document inherits
    // so the transcript sits beside the media it came from.
    let media = store::document::get_document_tx(&mut *tx, ctx.tenant, input.media_document_id)
        .await
        .map_err(|error| crate::documents::document_error(error, action))?
        .filter(|record| record.status == "active" && record.object_key.is_some())
        .ok_or_else(|| ActionError::resource_not_found("such media document"))?;
    let loaded = fetch_bytes(&mut *tx, ctx.tenant, input.media_document_id, action)
        .await
        .map_err(|error| {
            if error.status == 404 {
                invalid(
                    "media_document_id",
                    "not_found",
                    "no active document with bytes this tenant has",
                )
            } else {
                error
            }
        })?;

    // A WAV measures itself; any other media has the length its import probe recorded.
    let seconds = match wav_duration_secs(&loaded.bytes) {
        Some(seconds) => Some(seconds),
        None => probe_result_tx(&mut *tx, &ctx, input.media_document_id)
            .await?
            .as_ref()
            .and_then(probed_seconds)
            .and_then(Decimal::from_f64),
    };
    let segments = super::providers::transcribe(
        &mut *tx,
        &ctx,
        loaded.bytes,
        &loaded.content_type,
        language,
        input.word_timing,
        seconds,
    )
    .await?;
    let cues = cues_from_segments(&segments);

    let body = json!({
        "schema": TRANSCRIPT_SCHEMA,
        "language": language,
        "word_timing": input.word_timing,
        "cues": cues,
    });
    let created = store::document::create_document_tx(
        &mut *tx,
        ctx.tenant,
        &NewDocument {
            id: Uuid::now_v7(),
            project_id: media.project_id,
            card_id: media.card_id,
            parent_document_id: None,
            kind: "document".to_owned(),
            title: TRANSCRIPT_TITLE.to_owned(),
            status: "active".to_owned(),
            object_key: None,
            content_hash: Some(content_hash(&body)),
            body: Some(canonical_json(&body)),
            external_ref: None,
            meta: json!({
                "studio": {
                    "schema": TRANSCRIPT_SCHEMA,
                    "role": "transcript",
                    "source": "asr",
                    "language": language,
                    "media_document_id": input.media_document_id,
                }
            }),
            publishable: false,
            category: Some(CAPTION_CATEGORY.to_owned()),
            unit: None,
            created_by: Some(ctx.actor_id),
            updated_by: Some(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| crate::documents::document_error(error, action))?;
    store::document::write_document_revision_tx(
        &mut *tx,
        ctx.tenant,
        &created,
        "created",
        Some(ctx.actor_id),
    )
    .await
    .map_err(|error| crate::documents::document_error(error, action))?;

    Ok(HandlerOutput::created(CaptionTranscribeOut {
        cues,
        document_id: created.id.to_string(),
    }))
}

/// `studio.caption_update` input (§5.2 row 17).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CaptionUpdateIn {
    /// The timeline document the track belongs to.
    pub document_id: Uuid,
    /// The version the caller edited from; a stale value is the apply path's `409`.
    pub expected_version: u64,
    /// The caption track whose cue list is replaced.
    pub track_id: String,
    /// The complete replacement cue list for that track.
    pub cues: Vec<Cue>,
}

/// `studio.caption_update` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CaptionUpdateOut {
    /// The new timeline version.
    pub version: u64,
    /// The revision seq; equal to `version`.
    pub revision_seq: u64,
}

/// Replace one caption track's cues as exactly one timeline revision.
#[crate::action(
    name = "studio.caption_update",
    version = 1,
    kind = "internal",
    scopes = ["studio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn studio_caption_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CaptionUpdateIn,
) -> Result<HandlerOutput<CaptionUpdateOut>, ActionError> {
    let action = "studio.caption_update";
    let expected = expected_version_of(input.expected_version)?;
    validate_cues(&input.cues)?;

    let record = timeline_record_tx(&mut *tx, &ctx, input.document_id).await?;
    let head_value = body_value_of(&record, action)?;
    let mut body: TimelineBody = serde_json::from_value(head_value.clone()).map_err(|error| {
        tracing::error!(%error, document = %record.id, action, "studio: the timeline body is out of schema");
        ActionError::new(
            422,
            "timeline_invalid",
            format!("the body does not match studio.timeline/1: {error}"),
        )
    })?;
    let Some(track) = body
        .tracks
        .iter_mut()
        .find(|track| track.id == input.track_id)
    else {
        return Err(invalid(
            "track_id",
            "track_not_found",
            format!("the timeline has no track {:?}", input.track_id),
        ));
    };
    if track.kind != TrackKind::Caption {
        return Err(invalid(
            "track_id",
            "not_a_caption_track",
            format!(
                "the track {:?} is a {:?} track; only a caption track carries cues",
                input.track_id, track.kind
            ),
        ));
    }
    if track.locked {
        return Err(ActionError::new(
            409,
            "track_locked",
            format!(
                "the track {} is locked; unlock it before its cues change",
                input.track_id
            ),
        ));
    }
    let cue_count = input.cues.len();
    track.captions = input.cues;

    // The apply path's post-image: the derived duration floor (§4.1), the structural check
    // (§4.6) and the media-resolvable check. Only the cues moved, so the clip half of the floor
    // is already inside the head's duration (every write path validated it).
    raise_duration_floor(&mut body);
    body.validate()
        .map_err(|detail| ActionError::new(422, "timeline_invalid", detail))?;
    validate_media_tx(&mut *tx, &ctx, &body).await?;

    let named_versions = named_versions_of(&record.meta, record.id)?;
    let operation = json!({
        "kind": "caption_update",
        "track_id": input.track_id,
        "cues": cue_count,
    });
    let meta = studio_meta(&record.meta, &named_versions, operation.clone())?;
    let body_value = serde_json::to_value(&body).map_err(|_| ActionError::internal())?;
    // The revision writer performs the same optimistic-concurrency check as an apply; a stale
    // base is the same `409 version_mismatch` with the same `studio.conflict/1` body. A caption
    // update submits no RFC 6902 operations, so the conflict carries an empty `ops` array.
    let updated = write_timeline_version_tx(
        &mut *tx,
        &ctx,
        &record,
        expected,
        canonical_json(&body_value),
        content_hash(&body_value),
        meta,
        "updated",
        action,
        |current| {
            version_conflict(
                input.document_id,
                input.expected_version,
                current,
                &[],
                None,
                &head_value,
            )
        },
    )
    .await?;
    let version = updated.version.get();
    Ok(HandlerOutput::ok(CaptionUpdateOut {
        version,
        revision_seq: version,
    })
    .with_etag(crate::board::etag_of(
        i64::try_from(version).unwrap_or(i64::MAX),
    )))
}

/// Build a caption track's cue list from the host's segments.
///
/// The host's segments are chronological, but a boundary can round into a one-tick overlap at
/// 90 kHz and §4.4 refuses overlapping cues. Each cue's start is therefore clamped to the
/// previous cue's end, and a cue that collapses is widened by one tick so its text is never
/// silently lost. A blank segment is skipped (there is no cue text to show); unlike
/// `media.captions`, a transcription with no speech at all is an empty list, not a refusal —
/// there is no shot plan here whose coverage the segments must satisfy.
fn cues_from_segments(segments: &[TranscribedSegment]) -> Vec<Cue> {
    let mut cues: Vec<Cue> = Vec::with_capacity(segments.len());
    for segment in segments {
        let text = segment.text.trim();
        if text.is_empty() {
            continue;
        }
        let previous_end = cues.last().map_or(0, |cue: &Cue| cue.end_ticks);
        let start = ticks(segment.start).max(previous_end);
        let mut end = ticks(segment.end);
        if end <= start {
            end = start.saturating_add(1);
        }
        // Saturation at `u64::MAX` (an absurd host value) would leave a zero-length cue.
        if end <= start {
            continue;
        }
        cues.push(Cue {
            id: format!("cue_{}", Uuid::now_v7()),
            start_ticks: start,
            end_ticks: end,
            text: text.to_owned(),
            words: cue_words(&segment.words, start, end),
            style: default_style(),
        });
    }
    cues
}

/// Cut a segment's word timings to the cue: trimmed, inside `[cue_start, cue_end]`, ascending
/// and non-overlapping. A word that collapses is dropped — a zero-length karaoke token has
/// nothing to highlight.
fn cue_words(words: &[TranscribedWord], cue_start: u64, cue_end: u64) -> Vec<CaptionWord> {
    let mut out: Vec<CaptionWord> = Vec::new();
    for word in words {
        let text = word.text.trim();
        if text.is_empty() {
            continue;
        }
        let mut start = ticks(word.start).clamp(cue_start, cue_end);
        let end = ticks(word.end).clamp(cue_start, cue_end);
        if let Some(previous) = out.last() {
            start = start.max(previous.end_ticks);
        }
        if end <= start {
            continue;
        }
        out.push(CaptionWord {
            text: text.to_owned(),
            start_ticks: start,
            end_ticks: end,
        });
    }
    out
}

/// Seconds to the timeline's 90 kHz ticks. A negative or NaN host value floors at zero, and the
/// cast saturates rather than wrapping.
fn ticks(seconds: f64) -> u64 {
    (seconds.max(0.0) * f64::from(TICKS_PER_SECOND)).round() as u64
}

/// The field-level half of §4.4, checked before the head is even read: ids unique and present,
/// cue ranges positive and ascending without overlap, word timings inside their cue and
/// non-overlapping, and a finite positive font size. [`TimelineBody::validate`] re-checks every
/// one of these on the post-image (and the ids no other object shares); this pass exists so the
/// caller is told *which* cue of the submission is wrong.
fn validate_cues(cues: &[Cue]) -> Result<(), ActionError> {
    let mut ids = std::collections::BTreeSet::new();
    let mut previous_end: Option<u64> = None;
    for (index, cue) in cues.iter().enumerate() {
        if cue.id.trim().is_empty() {
            return Err(invalid(
                &format!("cues[{index}].id"),
                "required",
                "a cue needs a stable id",
            ));
        }
        if !ids.insert(cue.id.as_str()) {
            return Err(invalid(
                &format!("cues[{index}].id"),
                "duplicate_id",
                format!("the cue id {:?} appears twice", cue.id),
            ));
        }
        if cue.end_ticks <= cue.start_ticks {
            return Err(invalid(
                &format!("cues[{index}].end_ticks"),
                "invalid_value",
                format!(
                    "cue {:?} ends at {} but starts at {}; the range must be positive",
                    cue.id, cue.end_ticks, cue.start_ticks
                ),
            ));
        }
        if let Some(end) = previous_end
            && cue.start_ticks < end
        {
            return Err(invalid(
                &format!("cues[{index}].start_ticks"),
                "overlap",
                format!(
                    "cue {:?} starts at {} before the previous cue ends at {end}; cues are \
                     sorted and never overlap",
                    cue.id, cue.start_ticks
                ),
            ));
        }
        previous_end = Some(cue.end_ticks);
        if !cue.style.size_pt.is_finite() || cue.style.size_pt <= 0.0 {
            return Err(invalid(
                &format!("cues[{index}].style.size_pt"),
                "invalid_value",
                format!("cue {:?} needs a finite positive font size", cue.id),
            ));
        }
        let mut previous_word_end: Option<u64> = None;
        for (position, word) in cue.words.iter().enumerate() {
            if word.end_ticks <= word.start_ticks {
                return Err(invalid(
                    &format!("cues[{index}].words[{position}].end_ticks"),
                    "invalid_value",
                    format!(
                        "word {:?} has a non-positive range ({}..{})",
                        word.text, word.start_ticks, word.end_ticks
                    ),
                ));
            }
            if word.start_ticks < cue.start_ticks || word.end_ticks > cue.end_ticks {
                return Err(invalid(
                    &format!("cues[{index}].words[{position}]"),
                    "outside_cue",
                    format!("word {:?} escapes its cue's range", word.text),
                ));
            }
            if let Some(end) = previous_word_end
                && word.start_ticks < end
            {
                return Err(invalid(
                    &format!("cues[{index}].words[{position}].start_ticks"),
                    "overlap",
                    format!("word {:?} overlaps the previous word", word.text),
                ));
            }
            previous_word_end = Some(word.end_ticks);
        }
    }
    Ok(())
}

/// The derived duration floor of §4.1 on the post-image: the maximum cue end (clip ends already
/// sit inside the head's duration) rounded up to a whole frame. It mirrors the timeline's private
/// `derive_duration` over the only member a caption update can move; `TimelineBody::validate`
/// then enforces the floor it sets.
fn raise_duration_floor(body: &mut TimelineBody) {
    let cue_end = body
        .tracks
        .iter()
        .flat_map(|track| track.captions.iter())
        .map(|cue| cue.end_ticks)
        .max()
        .unwrap_or(0);
    let max_end = body.duration_ticks.max(cue_end);
    let [frame_num, frame_den] = body.timebase.frame_rate;
    if frame_num == 0 || frame_den == 0 {
        return; // `validate` names the malformed timebase
    }
    let frame =
        u128::from(body.timebase.ticks_per_second) * u128::from(frame_den) / u128::from(frame_num);
    if frame == 0 {
        return;
    }
    let rounded = u128::from(max_end).div_ceil(frame) * frame;
    if let Ok(derived) = u64::try_from(rounded)
        && body.duration_ticks < derived
    {
        body.duration_ticks = derived;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn segment(start: f64, end: f64, text: &str) -> TranscribedSegment {
        TranscribedSegment {
            start,
            end,
            text: text.to_owned(),
            words: Vec::new(),
        }
    }

    #[test]
    fn seconds_become_ticks_and_a_blank_segment_produces_no_cue() {
        let cues = cues_from_segments(&[
            segment(0.0, 1.5, " first line "),
            segment(1.5, 2.0, "   "),
            segment(2.0, 3.25, "second line"),
        ]);
        assert_eq!(cues.len(), 2, "a blank segment carries no cue text");
        assert_eq!(cues[0].text, "first line");
        assert_eq!(cues[0].start_ticks, 0);
        assert_eq!(cues[0].end_ticks, 135_000);
        assert_eq!(cues[1].start_ticks, 180_000);
        assert_eq!(cues[1].end_ticks, 292_500);
        assert!(cues.iter().all(|cue| cue.id.starts_with("cue_")));
        assert_eq!(cues[0].style.size_pt, 48.0);
    }

    #[test]
    fn a_boundary_that_rounds_into_an_overlap_is_clamped() {
        // 0.000005s rounds to one tick; the next segment starts at the same second but its own
        // rounded start would sit one tick before the first cue's rounded end.
        let cues = cues_from_segments(&[segment(0.0, 0.000006, "a"), segment(0.000005, 1.0, "b")]);
        assert_eq!(cues[0].end_ticks, 1);
        assert_eq!(
            cues[1].start_ticks, 1,
            "the second cue starts where the first ends"
        );
        assert!(cues[1].end_ticks > cues[1].start_ticks);
    }

    #[test]
    fn a_collapsed_segment_is_widened_rather_than_lost() {
        let cues = cues_from_segments(&[segment(1.0, 1.0, "held")]);
        assert_eq!(cues.len(), 1, "the text is not dropped");
        assert_eq!(cues[0].end_ticks, cues[0].start_ticks + 1);
    }

    #[test]
    fn words_are_trimmed_clamped_and_made_non_overlapping() {
        let words = [
            super::super::providers::TranscribedWord {
                text: " hello".to_owned(),
                start: 0.1,
                end: 0.4,
            },
            // Escapes the cue's end; clipped to it.
            super::super::providers::TranscribedWord {
                text: "world".to_owned(),
                start: 0.3,
                end: 9.0,
            },
            // Collapses after clamping; dropped.
            super::super::providers::TranscribedWord {
                text: " ".to_owned(),
                start: 0.5,
                end: 0.6,
            },
        ];
        let cut = cue_words(&words, 0, 45_000);
        assert_eq!(cut.len(), 2);
        assert_eq!(cut[0].text, "hello");
        assert_eq!(cut[0].start_ticks, 9_000);
        assert_eq!(cut[0].end_ticks, 36_000);
        assert_eq!(
            cut[1].start_ticks, 36_000,
            "the second word starts where the first ends"
        );
        assert_eq!(cut[1].end_ticks, 45_000);
    }

    #[test]
    fn the_cue_validation_names_the_bad_cue() {
        let style = default_style();
        let cue = |id: &str, start: u64, end: u64| Cue {
            id: id.to_owned(),
            start_ticks: start,
            end_ticks: end,
            text: "line".to_owned(),
            words: Vec::new(),
            style: style.clone(),
        };
        let reversed =
            validate_cues(&[cue("cue_a", 10, 10)]).expect_err("an empty range is refused");
        assert_eq!(reversed.status, 422);
        assert_eq!(reversed.errors[0].field, "cues[0].end_ticks");

        let overlapping = validate_cues(&[cue("cue_a", 0, 10), cue("cue_b", 5, 15)])
            .expect_err("overlap is refused");
        assert_eq!(overlapping.errors[0].field, "cues[1].start_ticks");
        assert_eq!(overlapping.errors[0].code, "overlap");

        let duplicate = validate_cues(&[cue("cue_a", 0, 5), cue("cue_a", 5, 10)])
            .expect_err("a duplicate id is refused");
        assert_eq!(duplicate.errors[0].code, "duplicate_id");

        validate_cues(&[cue("cue_a", 0, 10), cue("cue_b", 10, 20)]).expect("touching cues are ok");
    }
}
