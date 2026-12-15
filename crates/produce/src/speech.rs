//! The Kokoro speech catalogue (#2345) — the 54 voice ids the live TTS backend accepts.
//!
//! The catalogue is mirrored by hand from its two live sources and kept exact:
//!
//! - `w2v_orchestrator/src/services/stages/audiobook/voice_catalog.py` — `_PREFIX_META` and
//!   `VOICE_CATALOG` (the server-side validation set), default `af_heart`;
//! - `w2v_frontend/src/lib/studio/kokoro-voices.ts` — `PREFIX_META` and `KOKORO_VOICE_IDS`.
//!
//! It is data, not a fetch: `GET /api/tts/voices` answers 404 on the model hosts (measured
//! 2026-12-12), so the action in `conveyor-actions` is the served list. The module is pure — no
//! store, no transport, no clock — so the catalogue is tested without a database.
//!
//! A row's language and gender come from its two-letter id prefix (`af` = American English,
//! female), exactly as the frontend's prefix map reads them. Only the default voice is marked
//! `default`; the frontend and the orchestrator agree on `af_heart`.

use serde::{Deserialize, Serialize};

/// The default narrator voice (matches `_DEFAULT_NARRATOR_VOICE` and `NARRATOR_DEFAULT_VOICE`).
pub const DEFAULT_VOICE: &str = "af_heart";

/// The 54 live Kokoro voice ids, sorted. MUST equal `VOICE_CATALOG` and `KOKORO_VOICE_IDS`.
pub const VOICE_IDS: [&str; 54] = [
    "af_alloy",
    "af_aoede",
    "af_bella",
    "af_heart",
    "af_jessica",
    "af_kore",
    "af_nicole",
    "af_nova",
    "af_river",
    "af_sarah",
    "af_sky",
    "am_adam",
    "am_echo",
    "am_eric",
    "am_fenrir",
    "am_liam",
    "am_michael",
    "am_onyx",
    "am_puck",
    "am_santa",
    "bf_alice",
    "bf_emma",
    "bf_isabella",
    "bf_lily",
    "bm_daniel",
    "bm_fable",
    "bm_george",
    "bm_lewis",
    "ef_dora",
    "em_alex",
    "em_santa",
    "ff_siwis",
    "hf_alpha",
    "hf_beta",
    "hm_omega",
    "hm_psi",
    "if_sara",
    "im_nicola",
    "jf_alpha",
    "jf_gongitsune",
    "jf_nezumi",
    "jf_tebukuro",
    "jm_kumo",
    "pf_dora",
    "pm_alex",
    "pm_santa",
    "zf_xiaobei",
    "zf_xiaoni",
    "zf_xiaoxiao",
    "zf_xiaoyi",
    "zm_yunjian",
    "zm_yunxi",
    "zm_yunxia",
    "zm_yunyang",
];

/// id prefix → (language group, BCP-47 language code, gender). Mirrors `_PREFIX_META` /
/// `PREFIX_META`; the language code is the discovery half `produce.speech`'s `language` input
/// matches (#2711 P4).
const PREFIX_META: [(&str, &str, &str, &str); 17] = [
    ("af", "American English", "en-US", "F"),
    ("am", "American English", "en-US", "M"),
    ("bf", "British English", "en-GB", "F"),
    ("bm", "British English", "en-GB", "M"),
    ("ef", "Spanish", "es-ES", "F"),
    ("em", "Spanish", "es-ES", "M"),
    ("ff", "French", "fr-FR", "F"),
    ("hf", "Hindi", "hi-IN", "F"),
    ("hm", "Hindi", "hi-IN", "M"),
    ("if", "Italian", "it-IT", "F"),
    ("im", "Italian", "it-IT", "M"),
    ("jf", "Japanese", "ja-JP", "F"),
    ("jm", "Japanese", "ja-JP", "M"),
    ("pf", "Portuguese", "pt-BR", "F"),
    ("pm", "Portuguese", "pt-BR", "M"),
    ("zf", "Mandarin Chinese", "zh-CN", "F"),
    ("zm", "Mandarin Chinese", "zh-CN", "M"),
];

/// One catalogue row: the id the backend accepts, and the display facts a picker shows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Voice {
    /// The kokoro id, e.g. `af_heart`.
    pub id: String,
    /// The display name, e.g. `Heart`.
    pub name: String,
    /// The language group, e.g. `American English`.
    pub language: String,
    /// The BCP-47 language code, e.g. `en-US`.
    pub language_code: String,
    /// `F` or `M`, from the id prefix.
    pub gender: String,
    /// Whether this is the one default narrator voice (`af_heart`).
    pub default: bool,
}

/// The whole catalogue, in id order.
pub fn catalogue() -> Vec<Voice> {
    VOICE_IDS.iter().map(|id| voice(id)).collect()
}

/// One row, read from its id. An id outside the catalogue still yields a row (the prefix
/// fallback is `Other`/`F`, matching the frontend), but callers validate against [`VOICE_IDS`]
/// before using one.
pub fn voice(id: &str) -> Voice {
    let (language, language_code, gender) = prefix_meta(id);
    Voice {
        id: id.to_owned(),
        name: name_of(id),
        language: language.to_owned(),
        language_code: language_code.to_owned(),
        gender: gender.to_owned(),
        default: id == DEFAULT_VOICE,
    }
}

/// Every BCP-47 language code the catalogue speaks, sorted and unique (`en-US`, `en-GB`, …).
pub fn language_codes() -> Vec<&'static str> {
    let mut codes: Vec<&'static str> = PREFIX_META.iter().map(|&(_, _, code, _)| code).collect();
    codes.sort_unstable();
    codes.dedup();
    codes
}

/// Normalise a language tag: trimmed, `_` folded to `-`, lower case.
fn normalise_language(raw: &str) -> String {
    raw.trim().replace('_', "-").to_ascii_lowercase()
}

/// The catalogue's canonical code for a requested tag: an exact match wins; a bare primary
/// subtag matches the default voice's language when possible (`en` → `en-US`), then the first
/// catalogue language with that subtag. `None` is an unsupported language (`nl-NL`, `nl`).
pub fn canonical_language(requested: &str) -> Option<&'static str> {
    let wanted = normalise_language(requested);
    if wanted.is_empty() {
        return None;
    }
    for &(_, _, code, _) in &PREFIX_META {
        if normalise_language(code) == wanted {
            return Some(code);
        }
    }
    let primary = wanted.split('-').next().unwrap_or("");
    if primary.is_empty() {
        return None;
    }
    let default_code = PREFIX_META
        .iter()
        .find(|&&(prefix, _, _, _)| Some(prefix) == DEFAULT_VOICE.get(..2))
        .map(|&(_, _, code, _)| code);
    if let Some(code) = default_code
        && normalise_language(code).split('-').next() == Some(primary)
    {
        return Some(code);
    }
    PREFIX_META
        .iter()
        .find(|&&(_, _, code, _)| normalise_language(code).split('-').next() == Some(primary))
        .map(|&(_, _, code, _)| code)
}

/// The default voice id for a requested language tag, or `None` when no catalogue voice speaks
/// it. `en` selects `af_heart` (the default); `en-GB` selects a British voice in id order.
pub fn voice_for_language(requested: &str) -> Option<&'static str> {
    let canonical = canonical_language(requested)?;
    let prefix = PREFIX_META
        .iter()
        .find(|&&(_, _, code, _)| code == canonical)
        .map(|&(prefix, _, _, _)| prefix)?;
    if DEFAULT_VOICE.get(..2) == Some(prefix) {
        return Some(DEFAULT_VOICE);
    }
    VOICE_IDS
        .iter()
        .copied()
        .find(|id| id.get(..2) == Some(prefix))
}

/// Whether a voice's own language code can serve the requested tag: an exact tag match, or a
/// bare primary subtag (`en`) matching the voice's primary subtag.
pub fn language_matches_voice(voice_code: &str, requested: &str) -> bool {
    let requested = normalise_language(requested);
    if requested.is_empty() {
        return false;
    }
    let voice_code = normalise_language(voice_code);
    if voice_code == requested {
        return true;
    }
    if requested.contains('-') {
        return false;
    }
    voice_code.split('-').next() == Some(requested.as_str())
}

/// The display name: the id suffix with `_` as a space, each word capitalised
/// (`af_heart` → `Heart`, `jf_gongitsune` → `Gongitsune`).
pub fn name_of(id: &str) -> String {
    let suffix = id.split_once('_').map_or(id, |(_, suffix)| suffix);
    suffix
        .split('_')
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The (language, language code, gender) triple for an id's two-letter prefix, with the
/// frontend's fallback.
fn prefix_meta(id: &str) -> (&'static str, &'static str, &'static str) {
    let prefix = id.get(..2).unwrap_or(id);
    for &(candidate, language, language_code, gender) in &PREFIX_META {
        if candidate == prefix {
            return (language, language_code, gender);
        }
    }
    ("Other", "und", "F")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_catalogue_mirrors_the_live_set() {
        assert_eq!(VOICE_IDS.len(), 54);
        let ids = catalogue()
            .into_iter()
            .map(|row| row.id)
            .collect::<Vec<_>>();
        assert_eq!(ids, VOICE_IDS, "the rows are the constant, in order");
    }

    #[test]
    fn a_name_is_its_suffix_capitalised() {
        assert_eq!(name_of("af_heart"), "Heart");
        assert_eq!(name_of("jf_gongitsune"), "Gongitsune");
        assert_eq!(name_of("zm_yunxia"), "Yunxia");
    }
}
