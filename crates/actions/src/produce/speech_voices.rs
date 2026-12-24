//! `speech.voices` — the speech voice catalogue as a registered internal read
//! (#2775, updating #2345; Dutch Piper voice #3530).
//!
//! The registry's name grammar (CONTRACT §6, enforced at macro expansion in
//! `crates/actions-derive`) is `<resource>.<verb>` with **exactly one dot**, so the `produce`
//! family cannot carry a `produce.speech.voices` name. This action is the speech capability's
//! own read: resource `speech` (the route registry's app key for `/tts/`), verb `voices` — the
//! same noun-as-verb shape as `media.capabilities`.
//!
//! The data is pure and lives in `conveyor_produce::speech` — the nine CustomVoice speaker ids
//! the live TTS host (Qwen3-TTS) validates against plus the Piper Dutch voice; every other name
//! is a 400. This module owns only the registration, the closed empty input and the wire schema.
//! There is no store, no model and no external call: the read is of a constant this build
//! carries.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;

use conveyor_produce::speech as pure;

use crate::invoke::{ActionError, HandlerCtx};

/// `speech.voices` takes nothing, and refuses a caller who sends anything.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct VoicesIn {}

/// One voice as the wire sees it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct VoiceOut {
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
    /// Whether this is the one default narrator voice.
    pub default: bool,
}

/// The catalogue read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct VoicesOut {
    /// Every voice, in id order.
    pub voices: Vec<VoiceOut>,
    /// The one default voice id (`aiden`).
    pub default: String,
    /// Every BCP-47 language code the catalogue speaks, sorted (e.g. `en-US`, `ja-JP`, `ko-KR`, `nl-NL`, `zh-CN`).
    pub languages: Vec<String>,
}

impl From<pure::Voice> for VoiceOut {
    fn from(voice: pure::Voice) -> Self {
        Self {
            id: voice.id,
            name: voice.name,
            language: voice.language,
            language_code: voice.language_code,
            gender: voice.gender,
            default: voice.default,
        }
    }
}

/// The catalogue as the wire carries it, read from the pure constant.
fn catalogue() -> VoicesOut {
    VoicesOut {
        voices: pure::catalogue().into_iter().map(Into::into).collect(),
        default: pure::DEFAULT_VOICE.to_owned(),
        languages: pure::language_codes()
            .into_iter()
            .map(str::to_owned)
            .collect(),
    }
}

/// The catalogue read: no parameters, no effect on tenant state.
#[crate::action(
    name = "speech.voices",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn produce_speech_voices(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    _input: VoicesIn,
) -> Result<VoicesOut, ActionError> {
    Ok(catalogue())
}
