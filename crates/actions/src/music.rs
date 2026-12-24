//! The tenant music library and the run's one attached audio bed — conveyor#1820 U2 (the
//! register/list/attach half) and conveyor#2434 (the full lifecycle: attested upload, update,
//! retire, audition and the categorized manifest). The behaviour source is
//! `w2v_orchestrator@7826376` `src/api/routes/tenancy/music.py` and
//! `src/api/schemas/tenant_music.py`.
//!
//! Actions: `music.upload|register|list|update|delete|content|attach`. A track is a stored audio
//! document plus the tenant's **recorded human claim** of rights; the platform cannot verify a
//! right, so the claim is stored as text and attributed, never judged. The container is sniffed
//! from the bytes (mp3/wav/ogg/flac) — the client's declared type is never trusted in the
//! upload path. `music.attach` snapshots the claim onto the run's single attachment row, so the
//! compile read carries the claim that authorised this bed; a retired track leaves the library
//! at once while an existing attachment still resolves its snapshotted claim.
//!
//! Every leg is the local record: no external call, no spend, no egress.

use base64::Engine as _;
use chrono::{DateTime, Utc};
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::{invalid, run_error, store_error};
use crate::documents::actions::fetch_bytes;
use crate::documents::actions::{NewBytesDocument, create_from_bytes};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

/// The longest title a track may carry.
const MAX_TITLE_CHARS: usize = 200;
/// An attestation is a signed paragraph, not a document upload.
const MAX_ATTESTATION_CHARS: usize = 4000;
/// The longest description a track may carry (w2v `DESCRIPTION_MAX_LENGTH`).
const MAX_DESCRIPTION_CHARS: usize = 500;
/// The upload cap: the document path's 10 MiB upload cap (`documents::MAX_UPLOAD_BYTES`). The
/// manifest's `limits.max_bytes` names this same figure, so it is the cap the server enforces.
const MAX_MUSIC_BYTES: usize = crate::documents::MAX_UPLOAD_BYTES;
/// The four library categories (w2v `TenantSoundCategory`).
const CATEGORIES: [&str; 4] = ["music", "ambient", "accent", "transition"];
/// Sniffed container → (extension, content type) (w2v `AUDIO_FORMATS`).
const AUDIO_FORMATS: [(&str, &str, &str); 4] = [
    ("mp3", "mp3", "audio/mpeg"),
    ("wav", "wav", "audio/wav"),
    ("ogg", "ogg", "audio/ogg"),
    ("flac", "flac", "audio/flac"),
];

fn default_category() -> String {
    "music".to_owned()
}

// ── views ────────────────────────────────────────────────────────────────────────────────

/// One registered track as the wire sees it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TrackOut {
    /// Row id.
    pub id: Uuid,
    /// The tenant-prefixed catalogue id (`tenant_<slug>`); cannot shadow a built-in id.
    pub sound_id: String,
    /// The audio document whose bytes are the track.
    pub document: Uuid,
    /// The display title.
    pub title: String,
    /// The tenant's description.
    pub description: String,
    /// The library category: `music | ambient | accent | transition`.
    pub category: String,
    /// The tenant's recorded rights claim.
    pub attestation: String,
    /// The caller who made the recorded rights claim.
    pub rights_attested_by: Uuid,
    /// The user who registered it.
    pub created_by: Uuid,
    /// The registration instant.
    pub created_at: DateTime<Utc>,
    /// The measured duration in seconds.
    pub duration_s: f64,
    /// The stored byte length.
    pub bytes: i64,
    /// The sniffed container's content type.
    pub content_type: String,
    /// The sniffed container key (`mp3 | wav | ogg | flac`).
    pub format: String,
}

/// One accepted container in the limits document.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct FormatOut {
    /// The sniffed container (`mp3`, `wav`, `ogg`, `flac`).
    pub format: String,
    /// The suggested file extension.
    pub extension: String,
    /// The content type the container is stored as.
    pub content_type: String,
}

/// The upload constraints the server enforces, carried on the list so clients hardcode nothing.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LimitsOut {
    /// Largest accepted upload in bytes.
    pub max_bytes: i64,
    /// No duration cap (any decodable, non-zero duration is accepted).
    pub max_duration_s: Option<f64>,
    /// Longest accepted description.
    pub max_description_length: usize,
    /// The accepted categories.
    pub categories: Vec<String>,
    /// The accepted containers; the format is sniffed from the bytes.
    pub formats: Vec<FormatOut>,
}

/// The library read (the manifest the pipeline selects from).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ListOut {
    /// Every live track of the caller's tenant, newest first.
    pub tracks: Vec<TrackOut>,
    /// The limits the server enforces.
    pub limits: LimitsOut,
}

/// One run's attached bed.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AttachOut {
    /// The run the bed belongs to.
    pub run_id: Uuid,
    /// The attached track.
    pub track: TrackOut,
    /// The attestation snapshotted at attach time.
    pub attestation: String,
    /// The user who attached it.
    pub attached_by: Uuid,
    /// The latest attach instant; a re-attach moves it.
    pub attached_at: DateTime<Utc>,
}

/// The retire acknowledgement.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RetiredOut {
    /// The retired track's row id.
    pub id: Uuid,
    /// True once the track is retired (soft-deleted and off the list).
    pub retired: bool,
}

/// One audition read's bytes (base64), honouring an optional HTTP-style byte range.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ContentOut {
    /// The track whose bytes these are.
    pub track_id: Uuid,
    /// The sniffed content type.
    pub content_type: String,
    /// The requested slice, base64 (the whole file when no range was named).
    pub content_base64: String,
    /// The sha256 the stored document was verified against.
    pub content_hash: String,
    /// The byte length of this slice.
    pub byte_len: i64,
    /// The byte length of the whole track.
    pub total_bytes: i64,
    /// The range this slice answered, echoed as sent.
    pub range: Option<String>,
}

// ── inputs ───────────────────────────────────────────────────────────────────────────────

/// `music.upload` input: bytes, title, category, description and the tenant's rights claim.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct UploadIn {
    /// The audio bytes, base64 (standard alphabet, padded).
    pub content_base64: String,
    /// The display title; at most 200 characters.
    pub title: String,
    /// `music | ambient | accent | transition`; defaults to `music`.
    #[serde(default = "default_category")]
    pub category: String,
    /// The tenant's description; at most 500 characters; defaults to empty.
    #[serde(default)]
    pub description: String,
    /// The tenant's recorded rights claim; must not be empty.
    pub attestation: String,
    /// The catalogue slug (`a-z`, `0-9`, `_`, 1–48 characters); derived from the title when absent.
    #[serde(default)]
    pub slug: Option<String>,
}

/// `music.register` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RegisterIn {
    /// The stored audio document to register, by id.
    pub document: Uuid,
    /// The display title; at most 200 characters.
    pub title: String,
    /// The tenant's recorded rights claim; at most 4000 characters.
    pub attestation: String,
}

/// `music.list` takes nothing: the tenant is the scope.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ListIn {}

/// `music.update` input: an attested change to the description and/or category.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateIn {
    /// The track to change.
    pub track_id: Uuid,
    /// The new category, when it changes.
    #[serde(default)]
    pub category: Option<String>,
    /// The new description, when it changes.
    #[serde(default)]
    pub description: Option<String>,
    /// A fresh, non-empty rights claim naming the change and its author.
    pub attestation: String,
}

/// `music.delete` input: retire one live track.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DeleteIn {
    /// The track to retire.
    pub track_id: Uuid,
}

/// `music.content` input: audition one live track, optionally a byte range.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ContentIn {
    /// The track to audition.
    pub track_id: Uuid,
    /// An HTTP-style range: `bytes=start-end`, `bytes=start-` or `bytes=-suffix`.
    #[serde(default)]
    pub range: Option<String>,
}

/// `music.attach` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AttachIn {
    /// The run to attach the bed to.
    pub run_id: Uuid,
    /// The library track to attach.
    pub track_id: Uuid,
}

fn track_out(row: &store::music::MusicTrackRow) -> TrackOut {
    let fallback_sound_id = format!("tenant_{}", row.id.to_string().replace('-', ""));
    TrackOut {
        id: row.id,
        sound_id: row.sound_id.clone().unwrap_or(fallback_sound_id),
        document: row.document_id,
        title: row.title.clone(),
        description: row.description.clone(),
        category: row.category.clone(),
        attestation: row.attestation.clone(),
        rights_attested_by: row.rights_attested_by.unwrap_or(row.created_by),
        created_by: row.created_by,
        created_at: row.created_at,
        duration_s: row.duration_s,
        bytes: row.byte_len,
        content_type: row.content_type.clone(),
        format: row.format.clone(),
    }
}

fn limits_out() -> LimitsOut {
    LimitsOut {
        max_bytes: MAX_MUSIC_BYTES as i64,
        max_duration_s: None,
        max_description_length: MAX_DESCRIPTION_CHARS,
        categories: CATEGORIES.iter().map(|c| (*c).to_owned()).collect(),
        formats: AUDIO_FORMATS
            .iter()
            .map(|(format, extension, content_type)| FormatOut {
                format: (*format).to_owned(),
                extension: (*extension).to_owned(),
                content_type: (*content_type).to_owned(),
            })
            .collect(),
    }
}

// ── validation helpers ───────────────────────────────────────────────────────────────────

fn validate_title(raw: &str) -> Result<&str, ActionError> {
    let title = raw.trim();
    if title.is_empty() {
        return Err(invalid("title", "required", "must not be empty"));
    }
    if title.chars().count() > MAX_TITLE_CHARS {
        return Err(invalid(
            "title",
            "too_long",
            format!("must be at most {MAX_TITLE_CHARS} characters"),
        ));
    }
    Ok(title)
}

/// The rights claim is the whole point of the row: an empty or blank claim is a refusal that
/// names the field, not a track with an unverifiable provenance.
fn validate_attestation(raw: &str) -> Result<&str, ActionError> {
    let attestation = raw.trim();
    if attestation.is_empty() {
        return Err(invalid(
            "attestation",
            "required",
            "a music track needs the tenant's recorded rights attestation; the attestation is \
             empty",
        ));
    }
    if attestation.chars().count() > MAX_ATTESTATION_CHARS {
        return Err(invalid(
            "attestation",
            "too_long",
            format!("must be at most {MAX_ATTESTATION_CHARS} characters"),
        ));
    }
    Ok(attestation)
}

fn validate_category(raw: &str) -> Result<String, ActionError> {
    let category = raw.trim();
    if !CATEGORIES.contains(&category) {
        return Err(invalid(
            "category",
            "invalid_value",
            format!("category must be one of {CATEGORIES:?}"),
        ));
    }
    Ok(category.to_owned())
}

fn validate_description(raw: &str) -> Result<String, ActionError> {
    let description = raw.trim();
    if description.chars().count() > MAX_DESCRIPTION_CHARS {
        return Err(invalid(
            "description",
            "too_long",
            format!("must be at most {MAX_DESCRIPTION_CHARS} characters"),
        ));
    }
    Ok(description.to_owned())
}

/// The tenant-prefixed catalogue id: `tenant_<slug>` from an explicit slug, else a slug derived
/// from the title (falling back to the row id's last 12 hex digits). A tenant id always carries
/// the `tenant_` prefix so it can never shadow a built-in catalogue id.
fn sound_id_for(slug: Option<&str>, title: &str, id: Uuid) -> Result<String, ActionError> {
    if let Some(raw) = slug {
        let slug = raw.trim().to_ascii_lowercase();
        if slug.is_empty()
            || slug.len() > 48
            || !slug
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        {
            return Err(invalid(
                "slug",
                "invalid_value",
                "slug must be 1-48 characters of a-z, 0-9 and _",
            ));
        }
        return Ok(format!("tenant_{slug}"));
    }
    let lower = title.to_ascii_lowercase();
    let mut slug: String = lower
        .chars()
        .map(|c| {
            if c.is_ascii_lowercase() || c.is_ascii_digit() {
                c
            } else {
                '_'
            }
        })
        .collect();
    while slug.contains("__") {
        slug = slug.replace("__", "_");
    }
    let trimmed: String = slug.trim_matches('_').chars().take(48).collect();
    if trimmed.is_empty() {
        Ok(format!("tenant_{}", id_tail(id)))
    } else {
        Ok(format!("tenant_{trimmed}"))
    }
}

/// The last 12 hex digits of a row id: the w2v fallback catalogue suffix when a title has no
/// usable characters.
fn id_tail(id: Uuid) -> String {
    let hex = id.to_string().replace('-', "");
    hex[hex.len().saturating_sub(12)..].to_owned()
}

// ── audio sniffing and duration ───────────────────────────────────────────────────────────

/// The container `bytes` really is, from its magic bytes, or `None` (w2v `sniff_audio_format`).
pub(crate) fn sniff_audio_format(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"fLaC") {
        return Some("flac");
    }
    if bytes.starts_with(b"OggS") {
        return Some("ogg");
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WAVE" {
        return Some("wav");
    }
    if bytes.starts_with(b"ID3") {
        return Some("mp3");
    }
    if len_sync(bytes) {
        return Some("mp3");
    }
    None
}

fn len_sync(bytes: &[u8]) -> bool {
    bytes.len() >= 2 && bytes[0] == 0xff && (bytes[1] & 0xe0) == 0xe0
}

/// The duration in seconds of a complete container, or `None` when it cannot be decoded or
/// carries no duration.
fn duration_secs(bytes: &[u8], format: &str) -> Option<f64> {
    match format {
        "wav" => crate::integrations::audio::wav_duration_secs(bytes)
            .and_then(|decimal| decimal.to_string().parse::<f64>().ok()),
        "flac" => flac_duration_secs(bytes),
        "ogg" => ogg_duration_secs(bytes),
        "mp3" => mp3_duration_secs(bytes),
        _ => None,
    }
}

/// FLAC: the STREAMINFO block carries the sample rate (20 bits) and total samples (36 bits).
fn flac_duration_secs(bytes: &[u8]) -> Option<f64> {
    if bytes.len() < 4 + 4 + 34 || &bytes[0..4] != b"fLaC" {
        return None;
    }
    let header = 4usize;
    if bytes[header] & 0x7f != 0 {
        return None; // the first metadata block must be STREAMINFO
    }
    let length = ((bytes[header + 1] as usize) << 16)
        | ((bytes[header + 2] as usize) << 8)
        | bytes[header + 3] as usize;
    if length < 34 || header + 4 + 34 > bytes.len() {
        return None;
    }
    let body = &bytes[header + 4..header + 4 + 34];
    let sample_rate =
        ((body[10] as u32) << 12) | ((body[11] as u32) << 4) | ((body[12] as u32) >> 4);
    let total_samples = (((body[13] & 0x0f) as u64) << 32)
        | u32::from_be_bytes([body[14], body[15], body[16], body[17]]) as u64;
    if sample_rate == 0 || total_samples == 0 {
        return None;
    }
    Some(total_samples as f64 / sample_rate as f64)
}

/// Ogg: the identification header carries the sample rate (Opus granule positions are 48 kHz)
/// and the last page's granule position is the total sample count.
fn ogg_duration_secs(bytes: &[u8]) -> Option<f64> {
    if bytes.len() < 27 || &bytes[0..4] != b"OggS" {
        return None;
    }
    let mut sample_rate: Option<u32> = None;
    let mut granule: Option<u64> = None;
    let mut pos = 0usize;
    while pos + 27 <= bytes.len() && &bytes[pos..pos + 4] == b"OggS" {
        let segments = bytes[pos + 26] as usize;
        if pos + 27 + segments > bytes.len() {
            break;
        }
        let body_len: usize = bytes[pos + 27..pos + 27 + segments]
            .iter()
            .map(|segment| *segment as usize)
            .sum();
        let body_start = pos + 27 + segments;
        let body_end = body_start + body_len;
        if body_end > bytes.len() {
            break;
        }
        if pos == 0 {
            let body = &bytes[body_start..body_end];
            if body.starts_with(b"\x01vorbis") && body.len() >= 16 {
                sample_rate = Some(u32::from_le_bytes([body[12], body[13], body[14], body[15]]));
            } else if body.starts_with(b"OpusHead") && body.len() >= 16 {
                // An Opus granule position counts 48 kHz samples, whatever the input rate.
                sample_rate = Some(48_000);
            }
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&bytes[pos + 6..pos + 14]);
        let position = i64::from_le_bytes(raw);
        if position >= 0 {
            granule = Some(position as u64);
        }
        pos = body_end;
    }
    let sample_rate = sample_rate?;
    let total = granule?;
    if sample_rate == 0 || total == 0 {
        return None;
    }
    Some(total as f64 / sample_rate as f64)
}

const MP3_BITRATES_V1_L1: [u32; 16] = [
    0, 32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448, 0,
];
const MP3_BITRATES_V1_L2: [u32; 16] = [
    0, 32, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 384, 0,
];
const MP3_BITRATES_V1_L3: [u32; 16] = [
    0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 0,
];
const MP3_BITRATES_V2_L1: [u32; 16] = [
    0, 32, 48, 56, 64, 80, 96, 112, 128, 144, 160, 176, 192, 224, 256, 0,
];
const MP3_BITRATES_V2_L2: [u32; 16] = [
    0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160, 0,
];
const MP3_BITRATES_V2_L3: [u32; 16] = [
    0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160, 0,
];

/// MPEG audio: walk the frame headers from the first frame after an optional ID3v2 tag, summing
/// the samples each frame carries. A file with no decodable frame has no duration.
fn mp3_duration_secs(bytes: &[u8]) -> Option<f64> {
    let mut pos = 0usize;
    if bytes.len() >= 10 && &bytes[0..3] == b"ID3" {
        let flags = bytes[5];
        let size = ((bytes[6] as usize & 0x7f) << 21)
            | ((bytes[7] as usize & 0x7f) << 14)
            | ((bytes[8] as usize & 0x7f) << 7)
            | (bytes[9] as usize & 0x7f);
        pos = 10 + size + if flags & 0x10 != 0 { 10 } else { 0 };
    }
    let mut sample_rate: Option<u32> = None;
    let mut samples: u64 = 0;
    while pos + 4 <= bytes.len() {
        let b1 = bytes[pos + 1];
        let b2 = bytes[pos + 2];
        let valid_sync = bytes[pos] == 0xff && (b1 & 0xe0) == 0xe0;
        let version = (b1 >> 3) & 0x03; // 3 = MPEG1, 2 = MPEG2, 0 = MPEG2.5, 1 = reserved
        let layer = (b1 >> 1) & 0x03; // 1 = III, 2 = II, 3 = I
        let bitrate_index = (b2 >> 4) & 0x0f;
        let rate_index = (b2 >> 2) & 0x03;
        let padding = (b2 >> 1) & 0x01;
        let header_ok = valid_sync
            && version != 1
            && layer != 0
            && bitrate_index != 0
            && bitrate_index != 15
            && rate_index != 3;
        if !header_ok {
            if sample_rate.is_none() {
                pos += 1;
                continue;
            }
            break;
        }
        let rate = match version {
            3 => [44_100u32, 48_000, 32_000][rate_index as usize],
            2 => [22_050u32, 24_000, 16_000][rate_index as usize],
            _ => [11_025u32, 12_000, 8_000][rate_index as usize],
        };
        let bitrate = match (version, layer) {
            (3, 1) => MP3_BITRATES_V1_L3[bitrate_index as usize],
            (3, 2) => MP3_BITRATES_V1_L2[bitrate_index as usize],
            (3, 3) => MP3_BITRATES_V1_L1[bitrate_index as usize],
            (_, 1) => MP3_BITRATES_V2_L3[bitrate_index as usize],
            (_, 2) => MP3_BITRATES_V2_L2[bitrate_index as usize],
            _ => MP3_BITRATES_V2_L1[bitrate_index as usize],
        };
        let samples_per_frame: u64 = match layer {
            3 => 384,
            2 => 1152,
            _ => {
                if version == 3 {
                    1152
                } else {
                    576
                }
            }
        };
        let frame_len = match layer {
            3 => (12 * bitrate as usize * 1000 / rate as usize) + padding as usize,
            2 => (144 * bitrate as usize * 1000 / rate as usize) + padding as usize,
            _ => {
                if version == 3 {
                    (144 * bitrate as usize * 1000 / rate as usize) + padding as usize
                } else {
                    (72 * bitrate as usize * 1000 / rate as usize) + padding as usize
                }
            }
        };
        if frame_len < 4 || pos + frame_len > bytes.len() {
            break;
        }
        sample_rate = Some(rate);
        samples += samples_per_frame;
        pos += frame_len;
    }
    let sample_rate = sample_rate?;
    if samples == 0 {
        return None;
    }
    Some(samples as f64 / sample_rate as f64)
}

/// Parse an HTTP-style byte range against `len`; inclusive end.
fn parse_range(raw: &str, len: usize) -> Result<(usize, usize), ActionError> {
    let invalid_range = || {
        invalid(
            "range",
            "invalid_value",
            "a range is `bytes=start-end`, `bytes=start-` or `bytes=-suffix`",
        )
    };
    let spec = raw.strip_prefix("bytes=").ok_or_else(invalid_range)?;
    if spec.contains(',') {
        return Err(invalid("range", "invalid_value", "one range per read"));
    }
    let (start_raw, end_raw) = spec.split_once('-').ok_or_else(invalid_range)?;
    if len == 0 {
        return Err(ActionError::new(
            416,
            "range_not_satisfiable",
            "the track has no bytes",
        ));
    }
    if start_raw.is_empty() {
        let suffix: usize = end_raw.parse().map_err(|_| invalid_range())?;
        if suffix == 0 {
            return Err(ActionError::new(
                416,
                "range_not_satisfiable",
                "the range names no byte",
            ));
        }
        let suffix = suffix.min(len);
        return Ok((len - suffix, len - 1));
    }
    let start: usize = start_raw.parse().map_err(|_| invalid_range())?;
    if start >= len {
        return Err(ActionError::new(
            416,
            "range_not_satisfiable",
            format!("the track is {len} bytes; the range starts at {start}"),
        ));
    }
    let end = if end_raw.is_empty() {
        len - 1
    } else {
        end_raw.parse::<usize>().map_err(|_| invalid_range())?
    };
    if end < start {
        return Err(ActionError::new(
            416,
            "range_not_satisfiable",
            "the range ends before it starts",
        ));
    }
    Ok((start, end.min(len - 1)))
}

// ── actions ──────────────────────────────────────────────────────────────────────────────

/// Upload one rights-attested track: sniff the container from the bytes, measure the duration,
/// store the document and register the row.
#[crate::action(
    name = "music.upload",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = false,
    timeout_ms = 60000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn music_upload(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: UploadIn,
) -> Result<HandlerOutput<TrackOut>, ActionError> {
    let action = "music.upload";
    let attestation = validate_attestation(&input.attestation)?;
    let category = validate_category(&input.category)?;
    let title = validate_title(&input.title)?;
    let description = validate_description(&input.description)?;
    let id = Uuid::now_v7();
    let sound_id = sound_id_for(input.slug.as_deref(), title, id)?;

    let bytes = base64::engine::general_purpose::STANDARD
        .decode(input.content_base64.trim())
        .map_err(|_| invalid("content_base64", "invalid_value", "not base64"))?;
    if bytes.is_empty() {
        return Err(invalid("content_base64", "required", "empty upload"));
    }
    if bytes.len() > MAX_MUSIC_BYTES {
        return Err(invalid(
            "content_base64",
            "too_large",
            format!(
                "audio exceeds the {} MiB limit",
                MAX_MUSIC_BYTES / (1024 * 1024)
            ),
        ));
    }
    let Some(format) = sniff_audio_format(&bytes) else {
        return Err(invalid(
            "content_base64",
            "unsupported_audio",
            "the file is not MP3, WAV, OGG or FLAC audio",
        ));
    };
    let Some(duration_s) = duration_secs(&bytes, format) else {
        return Err(invalid(
            "content_base64",
            "undecodable_audio",
            "the audio could not be decoded or has no duration",
        ));
    };
    if !duration_s.is_finite() || duration_s <= 0.0 {
        return Err(invalid(
            "content_base64",
            "undecodable_audio",
            "the audio could not be decoded or has no duration",
        ));
    }
    let Some((_, _, content_type)) = AUDIO_FORMATS.iter().find(|(fmt, _, _)| *fmt == format) else {
        return Err(ActionError::internal());
    };

    if store::music::music_track_sound_id_taken_tx(&mut *tx, ctx.tenant, &sound_id)
        .await
        .map_err(|error| store_error(error, action))?
    {
        return Err(ActionError::new(
            409,
            "conflict",
            format!("{sound_id:?} is already in use (or still retiring); choose another slug"),
        ));
    }

    let byte_len = bytes.len() as i64;
    let call = ctx.call();
    let (document, _version) = create_from_bytes(
        &mut *tx,
        &call,
        NewBytesDocument {
            action,
            title,
            content_type,
            kind: "document",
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
    let document_id = Uuid::parse_str(&document.id).map_err(|error| {
        tracing::error!(%error, "music.upload: the stored document id is not a UUID");
        ActionError::internal()
    })?;

    let row = store::music::music_track_create_tx(
        &mut *tx,
        ctx.tenant,
        &store::music::NewMusicTrack {
            id,
            document_id,
            title,
            attestation,
            created_by: ctx.actor_id,
            sound_id: &sound_id,
            category: &category,
            description: &description,
            content_type,
            format,
            duration_s,
            byte_len,
            rights_attested_by: ctx.actor_id,
        },
    )
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(HandlerOutput::created(track_out(&row)))
}

/// Register one rights-attested track over an already-stored audio document.
#[crate::action(
    name = "music.register",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn music_register(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RegisterIn,
) -> Result<TrackOut, ActionError> {
    let action = "music.register";
    let title = validate_title(&input.title)?;
    let attestation = validate_attestation(&input.attestation)?;

    let document = store::document::get_document_tx(&mut *tx, ctx.tenant, input.document)
        .await
        .map_err(|error| crate::documents::document_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("document"))?;
    let content_type = document
        .meta
        .get("content_type")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("");
    if document.status != "active" || document.object_key.is_none() {
        return Err(invalid(
            "document",
            "not_ready",
            format!("document {} is not an active, stored document", document.id),
        ));
    }
    let Some((format, _, _)) = AUDIO_FORMATS
        .iter()
        .find(|(_, _, allowed)| *allowed == content_type)
    else {
        let allowed: Vec<&str> = AUDIO_FORMATS.iter().map(|(_, _, ctype)| *ctype).collect();
        return Err(invalid(
            "document",
            "not_audio",
            format!(
                "document {} is {content_type:?}; a music track must be one of {allowed:?}",
                document.id
            ),
        ));
    };
    let byte_len = document
        .meta
        .get("size_bytes")
        .and_then(serde_json::Value::as_i64)
        .unwrap_or(0);

    let id = Uuid::now_v7();
    let mut sound_id = sound_id_for(None, title, id)?;
    if store::music::music_track_sound_id_taken_tx(&mut *tx, ctx.tenant, &sound_id)
        .await
        .map_err(|error| store_error(error, action))?
    {
        sound_id = format!("tenant_{}", id_tail(id));
    }

    let row = store::music::music_track_create_tx(
        &mut *tx,
        ctx.tenant,
        &store::music::NewMusicTrack {
            id,
            document_id: document.id,
            title,
            attestation,
            created_by: ctx.actor_id,
            sound_id: &sound_id,
            category: "music",
            description: "",
            content_type,
            format,
            duration_s: 0.0,
            byte_len,
            rights_attested_by: ctx.actor_id,
        },
    )
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(track_out(&row))
}

/// Read the tenant's library and the limits it enforces (the manifest the pipeline selects from).
#[crate::action(
    name = "music.list",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn music_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    _input: ListIn,
) -> Result<ListOut, ActionError> {
    let rows = store::music::music_track_list_tx(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| store_error(error, "music.list"))?;
    Ok(ListOut {
        tracks: rows.iter().map(track_out).collect(),
        limits: limits_out(),
    })
}

/// Change a live track's category, description and rights claim under a fresh attestation.
#[crate::action(
    name = "music.update",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn music_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: UpdateIn,
) -> Result<TrackOut, ActionError> {
    let action = "music.update";
    let attestation = validate_attestation(&input.attestation)?.to_owned();
    let current = store::music::music_track_get_tx(&mut *tx, ctx.tenant, input.track_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("music track"))?;
    let category = match input.category.as_deref() {
        Some(raw) => validate_category(raw)?,
        None => current.category.clone(),
    };
    let description = match input.description.as_deref() {
        Some(raw) => validate_description(raw)?,
        None => current.description.clone(),
    };
    let row = store::music::music_track_update_tx(
        &mut *tx,
        ctx.tenant,
        input.track_id,
        &category,
        &description,
        &attestation,
        ctx.actor_id,
    )
    .await
    .map_err(|error| store_error(error, action))?
    .ok_or_else(|| ActionError::resource_not_found("music track"))?;
    Ok(track_out(&row))
}

/// Retire a live track: off the library at once, while an existing attachment still resolves
/// the row and its snapshotted claim.
#[crate::action(
    name = "music.delete",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn music_delete(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DeleteIn,
) -> Result<RetiredOut, ActionError> {
    let action = "music.delete";
    let row = store::music::music_track_retire_tx(&mut *tx, ctx.tenant, input.track_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("music track"))?;
    Ok(RetiredOut {
        id: row.id,
        retired: true,
    })
}

/// Audition one live track's bytes for the caller's tenant, optionally a byte range.
#[crate::action(
    name = "music.content",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn music_content(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ContentIn,
) -> Result<ContentOut, ActionError> {
    let action = "music.content";
    let track = store::music::music_track_get_tx(&mut *tx, ctx.tenant, input.track_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("music track"))?;
    let loaded = fetch_bytes(&mut *tx, ctx.tenant, track.document_id, action).await?;
    let total_bytes = loaded.bytes.len() as i64;
    let range = input
        .range
        .as_deref()
        .map(str::trim)
        .filter(|raw| !raw.is_empty());
    let (slice, range) = match range {
        None => (&loaded.bytes[..], None),
        Some(raw) => {
            let (start, end) = parse_range(raw, loaded.bytes.len())?;
            (&loaded.bytes[start..=end], Some(raw.to_owned()))
        }
    };
    let content_type = if track.content_type.is_empty() {
        loaded.content_type.clone()
    } else {
        track.content_type.clone()
    };
    Ok(ContentOut {
        track_id: track.id,
        content_type,
        content_base64: base64::engine::general_purpose::STANDARD.encode(slice),
        content_hash: loaded.content_hash,
        byte_len: slice.len() as i64,
        total_bytes,
        range,
    })
}

/// Attach one track to a run; a re-attach replaces the run's bed.
#[crate::action(
    name = "music.attach",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn music_attach(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AttachIn,
) -> Result<AttachOut, ActionError> {
    let action = "music.attach";
    // Both parents resolve in the caller's tenant BEFORE the write (CONTRACT §2): the FKs are
    // single-column references and bypass RLS, so a foreign id must read as absent here.
    // `music_track_get_tx` excludes retired tracks: a retired row is not offered for a new pick.
    let track = store::music::music_track_get_tx(&mut *tx, ctx.tenant, input.track_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("music track"))?;
    store::run::get_run_tx(&mut *tx, ctx.tenant, input.run_id)
        .await
        .map_err(|error| run_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("run"))?;

    let attachment = store::music::music_attach_tx(
        &mut *tx,
        ctx.tenant,
        input.run_id,
        track.id,
        &track.attestation,
        ctx.actor_id,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(AttachOut {
        run_id: attachment.run_id,
        track: track_out(&track),
        attestation: attachment.attestation,
        attached_by: attachment.attached_by,
        attached_at: attachment.updated_at,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wav(seconds_numerator: u32, byte_rate: u32) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"RIFF");
        bytes.extend_from_slice(&36u32.to_le_bytes());
        bytes.extend_from_slice(b"WAVEfmt ");
        bytes.extend_from_slice(&16u32.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&24_000u32.to_le_bytes());
        bytes.extend_from_slice(&byte_rate.to_le_bytes());
        bytes.extend_from_slice(&2u16.to_le_bytes());
        bytes.extend_from_slice(&16u16.to_le_bytes());
        bytes.extend_from_slice(b"data");
        bytes.extend_from_slice(&seconds_numerator.to_le_bytes());
        bytes.resize(44 + seconds_numerator as usize, 0);
        bytes
    }

    #[test]
    fn sniffs_the_four_containers_from_magic_bytes() {
        assert_eq!(sniff_audio_format(&wav(0, 48_000)), Some("wav"));
        assert_eq!(sniff_audio_format(b"fLaC\0\0\0\0"), Some("flac"));
        assert_eq!(sniff_audio_format(b"OggS\0\0\0\0"), Some("ogg"));
        assert_eq!(sniff_audio_format(b"ID3rest"), Some("mp3"));
        assert_eq!(sniff_audio_format(&[0xff, 0xfb, 0, 0]), Some("mp3"));
        assert_eq!(sniff_audio_format(b"not audio"), None);
    }

    #[test]
    fn measures_a_wav_duration() {
        // 48_000 bytes of 16-bit mono at 24 kHz is one second.
        let bytes = wav(48_000, 48_000);
        let seconds = duration_secs(&bytes, "wav").expect("a complete wav");
        assert!((seconds - 1.0).abs() < 1e-9, "{seconds}");
        assert!(duration_secs(&bytes[..20], "wav").is_none());
    }

    #[test]
    fn measures_a_flac_duration_from_streaminfo() {
        let mut bytes = b"fLaC".to_vec();
        // STREAMINFO: not last, type 0, length 34.
        bytes.extend_from_slice(&[0x00, 0x00, 0x00, 0x22]);
        let mut body = [0u8; 34];
        // sample rate 48_000 = 0x0BB80: bits 80..100.
        body[10] = 0x0b;
        body[11] = 0xb8;
        body[12] = 0x00;
        // total samples 96_000 = 0x17700 in bits 108..144.
        body[13] = 0x00;
        body[14..18].copy_from_slice(&96_000u32.to_be_bytes());
        bytes.extend_from_slice(&body);
        let seconds = duration_secs(&bytes, "flac").expect("a streaminfo");
        assert!((seconds - 2.0).abs() < 1e-9, "{seconds}");
    }

    #[test]
    fn measures_an_ogg_duration_from_the_last_granule() {
        let mut bytes = Vec::new();
        // Page 0: Vorbis identification header (sample rate 8_000).
        let mut ident = Vec::from(*b"\x01vorbis");
        ident.extend_from_slice(&0u32.to_le_bytes()); // version
        ident.push(1); // channels
        ident.extend_from_slice(&8_000u32.to_le_bytes()); // rate
        let page0 = ogg_page(0, &[ident.len() as u8], &ident);
        bytes.extend_from_slice(&page0);
        // Page 1: last granule 16_000 → 2 seconds at 8 kHz.
        let page1 = ogg_page(16_000, &[0], &[]);
        bytes.extend_from_slice(&page1);
        let seconds = duration_secs(&bytes, "ogg").expect("a vorbis stream");
        assert!((seconds - 2.0).abs() < 1e-9, "{seconds}");
    }

    fn ogg_page(granule: i64, segments: &[u8], body: &[u8]) -> Vec<u8> {
        let mut page = Vec::new();
        page.extend_from_slice(b"OggS");
        page.push(0); // version
        page.push(0); // header type
        page.extend_from_slice(&granule.to_le_bytes());
        page.extend_from_slice(&1u32.to_le_bytes()); // serial
        page.extend_from_slice(&0u32.to_le_bytes()); // sequence
        page.extend_from_slice(&0u32.to_le_bytes()); // checksum
        page.push(segments.len() as u8);
        page.extend_from_slice(segments);
        page.extend_from_slice(body);
        page
    }

    #[test]
    fn measures_an_mp3_duration_from_its_frames() {
        // Two MPEG1 Layer III frames, 128 kbps, 44.1 kHz: 144*128000/44100 = 417 bytes each.
        let frame_len = 417usize;
        let mut frame = vec![0u8; frame_len];
        frame[0] = 0xff;
        frame[1] = 0xfb; // MPEG1, Layer III, no CRC
        frame[2] = 0x90; // 128 kbps, 44.1 kHz, no padding
        frame[3] = 0x00;
        let mut bytes = frame.clone();
        bytes.extend_from_slice(&frame);
        let seconds = duration_secs(&bytes, "mp3").expect("two frames");
        let want = 2.0 * 1152.0 / 44_100.0;
        assert!((seconds - want).abs() < 1e-9, "{seconds} vs {want}");
        assert!(duration_secs(&[0u8; 32], "mp3").is_none());
    }

    #[test]
    fn parses_an_http_range() {
        assert_eq!(parse_range("bytes=0-9", 100).unwrap(), (0, 9));
        assert_eq!(parse_range("bytes=90-", 100).unwrap(), (90, 99));
        assert_eq!(parse_range("bytes=-10", 100).unwrap(), (90, 99));
        assert_eq!(parse_range("bytes=95-200", 100).unwrap(), (95, 99));
        assert!(parse_range("bytes=100-", 100).is_err());
        assert!(parse_range("0-9", 100).is_err());
    }

    #[test]
    fn builds_a_tenant_prefixed_catalogue_id() {
        let id = Uuid::nil();
        assert_eq!(
            sound_id_for(Some("closing_bed"), "x", id).unwrap(),
            "tenant_closing_bed"
        );
        assert_eq!(
            sound_id_for(None, "Closing Bed (take 1)", id).unwrap(),
            "tenant_closing_bed_take_1"
        );
        assert!(sound_id_for(Some("Bad Slug!"), "x", id).is_err());
        assert!(
            sound_id_for(None, "!!!", id)
                .unwrap()
                .starts_with("tenant_")
        );
    }
}
