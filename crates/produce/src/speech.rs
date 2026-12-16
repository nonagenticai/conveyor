//! The Qwen3-TTS speech catalogue (#2775, updating #2345) — the nine CustomVoice speakers
//! the live TTS host actually accepts.
//!
//! The live host is the estate TTS gateway (the Rust inference server fronting the
//! `mlx-audio` Qwen3-TTS sidecar, swapped from Kokoro on 2026-12-15). The checkpoint
//! `mlx-community/Qwen3-TTS-12Hz-1.7B-CustomVoice-4bit` publishes its speaker table
//! (`talker_config.spk_id`) in its own `config.json`, and the sidecar validates every
//! requested voice against it, answering 400 for an unknown name. The host still maps the
//! legacy Kokoro id `af_heart` to `aiden`, but no other Kokoro id is accepted.
//!
//! It is data, not a fetch: this module is pure — no store, no transport, no clock — so the
//! catalogue is tested without a database. Each row's language and gender are explicit
//! facts of the speaker (the ids carry no prefix rule); only the default voice is marked
//! `default`, and `aiden` is the one the TTS host aliases `af_heart` to.

use serde::{Deserialize, Serialize};

/// The default narrator voice: an English CustomVoice speaker.
pub const DEFAULT_VOICE: &str = "aiden";

/// The nine Qwen3-TTS CustomVoice speakers, sorted by id.
pub const VOICE_IDS: [&str; 9] = [
    "aiden", "dylan", "eric", "ono_anna", "ryan", "serena", "sohee", "uncle_fu", "vivian",
];

/// id → (display name, language group, gender). The checkpoint's `talker_config.spk_id`
/// names each speaker; the language and gender are the speaker's documented voice.
const SPEAKERS: [(&str, &str, &str, &str); 9] = [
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

/// One catalogue row: the id the service accepts, and the display facts a picker shows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Voice {
    /// The Qwen3-TTS speaker id, e.g. `aiden`.
    pub id: String,
    /// The display name, e.g. `Aiden`.
    pub name: String,
    /// The language group, e.g. `English`.
    pub language: String,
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
    let (name, language, gender) = speaker_meta(id);
    Voice {
        id: id.to_owned(),
        name: name.to_owned(),
        language: language.to_owned(),
        gender: gender.to_owned(),
        default: id == DEFAULT_VOICE,
    }
}

/// The display name of an id, for surfaces that only know the string.
pub fn name_of(id: &str) -> String {
    speaker_meta(id).0.to_owned()
}

fn speaker_meta(id: &str) -> (&'static str, &'static str, &'static str) {
    for &(candidate, name, language, gender) in &SPEAKERS {
        if candidate == id {
            return (name, language, gender);
        }
    }
    ("Other", "Other", "F")
}
