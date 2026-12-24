//! The speech catalogue (#2775, updating #2345) — the nine Qwen3-TTS CustomVoice speakers
//! plus one Piper Dutch voice.
//!
//! The live host is the estate TTS gateway (the Rust inference server fronting the
//! `mlx-audio` Qwen3-TTS sidecar, swapped from Kokoro on 2026-12-15). The checkpoint
//! `mlx-community/Qwen3-TTS-12Hz-1.7B-CustomVoice-4bit` publishes its speaker table
//! (`talker_config.spk_id`) in its own `config.json`, and the sidecar validates every
//! requested voice against it, answering 400 for an unknown name. The host still maps the
//! legacy Kokoro id `af_heart` to `aiden`, but no other Kokoro id is accepted.
//!
//! The Dutch voice is served by the same host through its Piper sidecar route (#3530): the
//! voice id is the pinned Piper model name, so a `language: "nl-NL"` request selects it without a
//! second service endpoint.
//!
//! It is data, not a fetch: this module is pure — no store, no transport, no clock — so the
//! catalogue is tested without a database. Each row's language and gender are explicit
//! facts of the speaker (the ids carry no prefix rule); only the default voice is marked
//! `default`, and `aiden` is the one the TTS host aliases `af_heart` to.

use serde::{Deserialize, Serialize};

/// The default narrator voice: an English CustomVoice speaker.
pub const DEFAULT_VOICE: &str = "aiden";

/// The served voice ids, sorted by id: the nine Qwen3-TTS CustomVoice speakers and the
/// Piper Dutch voice.
pub const VOICE_IDS: [&str; 10] = [
    "aiden",
    "dylan",
    "eric",
    "nl_NL-pim-medium",
    "ono_anna",
    "ryan",
    "serena",
    "sohee",
    "uncle_fu",
    "vivian",
];

/// id → (display name, language group, BCP-47 language code, gender). The checkpoint's
/// `talker_config.spk_id` names each speaker; the language and gender are the speaker's
/// documented voice, and the BCP-47 code is the discovery half `produce.speech`'s `language`
/// input matches (#2711 P4). The two dialect speakers are Mandarin Chinese speakers for the
/// BCP-47 code while keeping their dialect as the display language group.
const SPEAKERS: [(&str, &str, &str, &str, &str); 10] = [
    ("aiden", "Aiden", "English", "en-US", "M"),
    ("dylan", "Dylan", "Beijing dialect", "zh-CN", "M"),
    ("eric", "Eric", "Sichuan dialect", "zh-CN", "M"),
    ("nl_NL-pim-medium", "Pim", "Dutch", "nl-NL", "M"),
    ("ono_anna", "Ono Anna", "Japanese", "ja-JP", "F"),
    ("ryan", "Ryan", "English", "en-US", "M"),
    ("serena", "Serena", "Mandarin Chinese", "zh-CN", "F"),
    ("sohee", "Sohee", "Korean", "ko-KR", "F"),
    ("uncle_fu", "Uncle Fu", "Mandarin Chinese", "zh-CN", "M"),
    ("vivian", "Vivian", "Mandarin Chinese", "zh-CN", "F"),
];

/// One catalogue row: the id the service accepts, and the display facts a picker shows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Voice {
    /// The Qwen3-TTS speaker id, e.g. `aiden`.
    pub id: String,
    /// The display name, e.g. `Aiden`.
    pub name: String,
    /// The language group, e.g. `English`.
    pub language: String,
    /// The BCP-47 language code, e.g. `en-US`.
    pub language_code: String,
    /// `F` or `M`.
    pub gender: String,
    /// Whether this is the one default narrator voice (`aiden`).
    pub default: bool,
}

/// The whole catalogue, in id order.
pub fn catalogue() -> Vec<Voice> {
    VOICE_IDS.iter().map(|id| voice(id)).collect()
}

/// One row, read from its id. An id outside the catalogue yields the display-name fallback
/// (`Other`/`F`) so the function stays total; callers validate against [`VOICE_IDS`] before
/// using one.
pub fn voice(id: &str) -> Voice {
    let (name, language, language_code, gender) = speaker_meta(id);
    Voice {
        id: id.to_owned(),
        name: name.to_owned(),
        language: language.to_owned(),
        language_code: language_code.to_owned(),
        gender: gender.to_owned(),
        default: id == DEFAULT_VOICE,
    }
}

/// Every BCP-47 language code the catalogue speaks, sorted and unique (`en-US`, `ja-JP`,
/// `ko-KR`, `nl-NL`, `zh-CN`).
pub fn language_codes() -> Vec<&'static str> {
    let mut codes: Vec<&'static str> = SPEAKERS.iter().map(|&(_, _, _, code, _)| code).collect();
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
/// catalogue language with that subtag. `None` is a language no catalogue voice speaks.
pub fn canonical_language(requested: &str) -> Option<&'static str> {
    let wanted = normalise_language(requested);
    if wanted.is_empty() {
        return None;
    }
    for &(_, _, _, code, _) in &SPEAKERS {
        if normalise_language(code) == wanted {
            return Some(code);
        }
    }
    let primary = wanted.split('-').next().unwrap_or("");
    if primary.is_empty() {
        return None;
    }
    let default_code = SPEAKERS
        .iter()
        .find(|&&(id, _, _, _, _)| id == DEFAULT_VOICE)
        .map(|&(_, _, _, code, _)| code);
    if let Some(code) = default_code
        && normalise_language(code).split('-').next() == Some(primary)
    {
        return Some(code);
    }
    let mut codes = language_codes();
    codes.dedup();
    codes
        .into_iter()
        .find(|code| normalise_language(code).split('-').next() == Some(primary))
}

/// The default voice id for a requested language tag, or `None` when no catalogue voice speaks
/// it. `en` selects `aiden` (the default); `ja-JP` selects `ono_anna`; `nl-NL` selects the Piper
/// Dutch voice; `zh-CN` selects the first Mandarin speaker in id order.
pub fn voice_for_language(requested: &str) -> Option<&'static str> {
    let canonical = canonical_language(requested)?;
    let default_code = speaker_meta(DEFAULT_VOICE).2;
    if normalise_language(default_code) == normalise_language(canonical) {
        return Some(DEFAULT_VOICE);
    }
    VOICE_IDS
        .iter()
        .copied()
        .find(|id| speaker_meta(id).2 == canonical)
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

/// The display name of an id, for surfaces that only know the string.
pub fn name_of(id: &str) -> String {
    speaker_meta(id).0.to_owned()
}

/// The (name, language group, language code, gender) tuple for a speaker id, with the
/// frontend's fallback.
fn speaker_meta(id: &str) -> (&'static str, &'static str, &'static str, &'static str) {
    for &(candidate, name, language, language_code, gender) in &SPEAKERS {
        if candidate == id {
            return (name, language, language_code, gender);
        }
    }
    ("Other", "Other", "und", "F")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_catalogue_mirrors_the_live_set() {
        assert_eq!(VOICE_IDS.len(), 10);
        let ids = catalogue()
            .into_iter()
            .map(|row| row.id)
            .collect::<Vec<_>>();
        assert_eq!(ids, VOICE_IDS, "the rows are the constant, in order");
    }

    #[test]
    fn a_name_is_the_speakers_display_name() {
        assert_eq!(name_of("aiden"), "Aiden");
        assert_eq!(name_of("ono_anna"), "Ono Anna");
        assert_eq!(name_of("uncle_fu"), "Uncle Fu");
    }

    #[test]
    fn language_codes_are_sorted_and_unique() {
        assert_eq!(
            language_codes(),
            ["en-US", "ja-JP", "ko-KR", "nl-NL", "zh-CN"]
        );
    }

    #[test]
    fn a_language_selects_a_speaker_in_it() {
        assert_eq!(canonical_language("en"), Some("en-US"));
        assert_eq!(canonical_language("zh"), Some("zh-CN"));
        assert_eq!(canonical_language("nl-NL"), Some("nl-NL"));
        assert_eq!(canonical_language("nl"), Some("nl-NL"));
        assert_eq!(canonical_language("de-DE"), None);
        assert_eq!(voice_for_language("en"), Some("aiden"));
        assert_eq!(voice_for_language("en-US"), Some("aiden"));
        assert_eq!(voice_for_language("ja-JP"), Some("ono_anna"));
        assert_eq!(voice_for_language("ko-KR"), Some("sohee"));
        assert_eq!(voice_for_language("zh-CN"), Some("dylan"));
        assert_eq!(voice_for_language("nl-NL"), Some("nl_NL-pim-medium"));
        assert_eq!(voice_for_language("nl"), Some("nl_NL-pim-medium"));
        assert_eq!(voice_for_language("de-DE"), None);
        assert!(language_matches_voice("en-US", "en"));
        assert!(language_matches_voice("en-US", "en-US"));
        assert!(!language_matches_voice("en-US", "en-GB"));
        assert!(!language_matches_voice("ja-JP", "zh-CN"));
    }
}
