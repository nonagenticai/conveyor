#![forbid(unsafe_code)]
//! `narration.*` and `audiobook.*` — verbatim phrases, acting direction, pronunciation
//! proposals and the surgical re-roll (conveyor#2416; SPEC_V2 §10.4; capability inventory
//! CI-A34/CI-A35, procedure inventory PR-P35/PR-P37/PR-P38/PR-P40/PR-P63).
//!
//! ## The rule this module exists to keep
//!
//! A narrator's words are stored **byte-for-byte** and a stage may not silently rewrite them.
//! The phrase tables carry no status column: `placed` / `pending` / `rejected` is derived from
//! the latest [`narration_phrase_event`] on the phrase's own track, which the stages write. A
//! phrase action therefore cannot write a status, and the script stage can prove which phrases
//! it injected.
//!
//! ## The surfaces
//!
//! | Action | What it is |
//! |---|---|
//! | [`narration_phrases_create`] | `narration.phrases_create` — one project-scoped phrase row |
//! | [`narration_phrases_list`] | `narration.phrases_list` — the project's phrases with derived status |
//! | [`audiobook_direction`] | `audiobook.direction` — read/update `voice_acting` and cast pins |
//! | [`narration_pronunciation_propose`] | `narration.pronunciation_propose` — the model's pronunciation proposals, stored pending |
//! | [`narration_pronunciation_accept`] | `narration.pronunciation_accept` — accept one proposal into the lexicon |
//! | [`audiobook_reroll`] | `audiobook.reroll` — splice a re-synthesised span into a chapter WAV |
//!
//! ## What is deliberately inert
//!
//! A pronunciation proposal changes nothing until it is accepted: the synthesis input is built
//! from [`narration_lexicon`] (accepted entries only), never from the proposal queue. The
//! surgical re-roll changes exactly the named byte span and leaves every other byte identical;
//! a span outside the WAV's data chunk is refused.
//!
//! ## Direction and cast resolution
//!
//! Direction and cast pins are resolved per narration span, most specific first:
//! `scene` → `chapter` → `pipeline`. A scene pin overrides the default voice the caller passes;
//! a chapter's `voice_acting` reaches every scene in it. The values travel on the
//! `produce.speech` input (`voice_acting`, `voice`, `lexicon`).

use conveyor_domain::TenantId;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

use crate::documents::actions::{DocumentOut, NewBytesDocument, create_from_bytes, fetch_bytes};
use crate::integrations::audio::{Pronunciation, SpeechIn};
use crate::invoke::{ActionError, HandlerCtx};
use crate::produce::compose;
use crate::spec::{FieldError, HandlerOutput};

/// The phrase actions' names, exactly as the registry declares them.
pub const ACTION_PHRASES_CREATE: &str = "narration.phrases_create";
pub const ACTION_PHRASES_LIST: &str = "narration.phrases_list";
pub const ACTION_DIRECTION: &str = "audiobook.direction";
pub const ACTION_PROPOSE: &str = "narration.pronunciation_propose";
pub const ACTION_ACCEPT: &str = "narration.pronunciation_accept";
pub const ACTION_REROLL: &str = "audiobook.reroll";

/// The stage name the script prompt's placements carry.
const SCRIPT_STAGE: &str = "produce.script";
/// A model call is a long completion; the engine's default would cut it off.
const PROPOSE_TIMEOUT_MS: u32 = 120_000;
/// The text cap a phrase shares with the speech route's own narration cap.
const MAX_PHRASE_CHARS: usize = 10_000;
/// The proposal call's own text cap.
const MAX_PROPOSE_CHARS: usize = 20_000;

/// The two tracks a phrase may belong to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum NarrationKind {
    /// A slide's on-screen text.
    Slide,
    /// Narration's text-to-speech text.
    Tts,
}

impl NarrationKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Slide => "slide",
            Self::Tts => "tts",
        }
    }

    fn from_db(value: &str) -> Option<Self> {
        match value {
            "slide" => Some(Self::Slide),
            "tts" => Some(Self::Tts),
            _ => None,
        }
    }
}

/// Where a phrase, direction or cast pin applies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum NarrationScope {
    Pipeline,
    Chapter,
    Scene,
    Shot,
    Slide,
}

impl NarrationScope {
    fn as_str(self) -> &'static str {
        match self {
            Self::Pipeline => "pipeline",
            Self::Chapter => "chapter",
            Self::Scene => "scene",
            Self::Shot => "shot",
            Self::Slide => "slide",
        }
    }

    fn from_db(value: &str) -> Option<Self> {
        match value {
            "pipeline" => Some(Self::Pipeline),
            "chapter" => Some(Self::Chapter),
            "scene" => Some(Self::Scene),
            "shot" => Some(Self::Shot),
            "slide" => Some(Self::Slide),
            _ => None,
        }
    }
}

/// A phrase's derived state. Never stored: the latest event on the phrase's own track decides.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PhraseStatus {
    Pending,
    Placed,
    Rejected,
}

impl PhraseStatus {
    fn from_event(state: Option<&str>) -> Self {
        match state {
            Some("placed") => Self::Placed,
            Some("rejected") => Self::Rejected,
            _ => Self::Pending,
        }
    }
}

/// `narration.phrases_create` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PhraseCreateIn {
    /// The project the phrase belongs to.
    pub project_id: Uuid,
    /// `slide` or `tts`.
    pub kind: NarrationKind,
    /// `pipeline`, `chapter`, `scene`, `shot` or `slide`.
    pub scope: NarrationScope,
    /// The chapter/scene/shot/slide key; empty for `pipeline`.
    #[serde(default)]
    pub scope_key: String,
    /// The author's words, stored exactly as supplied.
    pub text: String,
}

/// `narration.phrases_list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PhraseListIn {
    /// The project whose phrases are read.
    pub project_id: Uuid,
    /// Restrict to one track.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<NarrationKind>,
    /// Restrict to one scope.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<NarrationScope>,
}

/// One phrase as every read returns it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PhraseOut {
    pub id: Uuid,
    pub kind: NarrationKind,
    pub scope: NarrationScope,
    pub scope_key: String,
    pub text: String,
    /// Derived from the latest event on `kind`'s track.
    pub status: PhraseStatus,
}

/// One row of the phrase list SQL.
#[derive(sqlx::FromRow)]
struct PhraseRow {
    id: Uuid,
    kind: String,
    scope: String,
    scope_key: String,
    text: String,
    latest_state: Option<String>,
}

impl PhraseRow {
    fn into_out(self) -> Result<PhraseOut, ActionError> {
        let kind = NarrationKind::from_db(&self.kind).ok_or_else(ActionError::internal)?;
        let scope = NarrationScope::from_db(&self.scope).ok_or_else(ActionError::internal)?;
        Ok(PhraseOut {
            id: self.id,
            kind,
            scope,
            scope_key: self.scope_key,
            text: self.text,
            status: PhraseStatus::from_event(self.latest_state.as_deref()),
        })
    }
}

/// Validate the scope/key pair: only `pipeline` carries an empty key.
fn validate_scope_key(
    scope: NarrationScope,
    scope_key: &str,
    field: &'static str,
) -> Result<(), ActionError> {
    let invalid = if scope == NarrationScope::Pipeline {
        !scope_key.is_empty()
    } else {
        scope_key.is_empty()
    };
    if invalid {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: field.to_owned(),
            code: "invalid_value".to_owned(),
            detail: if scope == NarrationScope::Pipeline {
                "a pipeline scope carries an empty scope_key".to_owned()
            } else {
                format!("a {} scope needs a scope_key", scope.as_str())
            },
        }]));
    }
    Ok(())
}

/// The phrase-list projection, shared by the list and the create response.
const PHRASE_SELECT: &str = "\
SELECT p.id, p.kind, p.scope, p.scope_key, p.text,
       (SELECT e.state
          FROM narration_phrase_event e
         WHERE e.tenant_id = p.tenant_id AND e.phrase_id = p.id AND e.track = p.kind
         ORDER BY e.created_at DESC, e.id DESC
         LIMIT 1) AS latest_state
  FROM narration_phrase p";

async fn list_phrases(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    kind: Option<NarrationKind>,
    scope: Option<NarrationScope>,
) -> Result<Vec<PhraseOut>, ActionError> {
    let sql = format!(
        "{PHRASE_SELECT} WHERE p.tenant_id = $1 AND p.project_id = $2 \
         AND ($3::text IS NULL OR p.kind = $3) AND ($4::text IS NULL OR p.scope = $4) \
         ORDER BY p.created_at ASC, p.id ASC"
    );
    let rows: Vec<PhraseRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(kind.map(NarrationKind::as_str))
        .bind(scope.map(NarrationScope::as_str))
        .fetch_all(conn)
        .await
        .map_err(|error| {
            tracing::error!(%error, action = ACTION_PHRASES_LIST, "list narration phrases");
            ActionError::internal()
        })?;
    rows.into_iter().map(PhraseRow::into_out).collect()
}

/// `narration.phrases_create`: one project-scoped phrase, byte-for-byte.
#[crate::action(
    name = "narration.phrases_create",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn narration_phrases_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PhraseCreateIn,
) -> Result<HandlerOutput<PhraseOut>, ActionError> {
    if input.text.is_empty() {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: "text".to_owned(),
            code: "too_short".to_owned(),
            detail: "a phrase is at least one character".to_owned(),
        }]));
    }
    if input.text.chars().count() > MAX_PHRASE_CHARS {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: "text".to_owned(),
            code: "too_long".to_owned(),
            detail: format!("a phrase is capped at {MAX_PHRASE_CHARS} characters"),
        }]));
    }
    validate_scope_key(input.scope, &input.scope_key, "scope_key")?;

    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO narration_phrase (tenant_id, project_id, kind, scope, scope_key, text)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING id",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(input.project_id)
    .bind(input.kind.as_str())
    .bind(input.scope.as_str())
    .bind(&input.scope_key)
    .bind(&input.text)
    .fetch_one(&mut *tx)
    .await
    .map_err(|error| {
        tracing::error!(%error, action = ACTION_PHRASES_CREATE, "insert narration phrase");
        ActionError::internal()
    })?;

    Ok(HandlerOutput::created(PhraseOut {
        id,
        kind: input.kind,
        scope: input.scope,
        scope_key: input.scope_key,
        text: input.text,
        status: PhraseStatus::Pending,
    }))
}

/// `narration.phrases_list`: the project's phrases with their derived status.
#[crate::action(
    name = "narration.phrases_list",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn narration_phrases_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PhraseListIn,
) -> Result<Vec<PhraseOut>, ActionError> {
    list_phrases(
        &mut *tx,
        ctx.tenant,
        input.project_id,
        input.kind,
        input.scope,
    )
    .await
}

/// Record one stage's decision on a phrase's track. The status is never written to the phrase;
/// this is the only writer of the derived state's evidence.
pub async fn record_phrase_event_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    phrase_id: Uuid,
    track: NarrationKind,
    state: PhraseStatus,
    stage: &str,
) -> Result<(), ActionError> {
    let state = match state {
        PhraseStatus::Placed => "placed",
        PhraseStatus::Rejected => "rejected",
        PhraseStatus::Pending => {
            return Err(ActionError::internal());
        }
    };
    sqlx::query(
        "INSERT INTO narration_phrase_event (tenant_id, phrase_id, track, state, stage)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(tenant.as_uuid())
    .bind(phrase_id)
    .bind(track.as_str())
    .bind(state)
    .bind(stage)
    .execute(conn)
    .await
    .map_err(|error| {
        tracing::error!(%error, "record narration phrase event");
        ActionError::internal()
    })?;
    Ok(())
}

/// One phrase as the script prompt sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScriptPhrase {
    pub id: Uuid,
    pub scope: NarrationScope,
    pub scope_key: String,
    pub text: String,
    pub status: PhraseStatus,
}

/// The project's `tts` phrases with their derived status, for the script stage.
pub(crate) async fn script_phrases_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<Vec<ScriptPhrase>, ActionError> {
    let rows: Vec<PhraseRow> = sqlx::query_as(AssertSqlSafe(format!(
        "{PHRASE_SELECT} WHERE p.tenant_id = $1 AND p.project_id = $2 AND p.kind = 'tts' \
         ORDER BY p.created_at ASC, p.id ASC"
    )))
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_all(conn)
    .await
    .map_err(|error| {
        tracing::error!(%error, action = "produce.script", "read the project's narration phrases");
        ActionError::internal()
    })?;
    let mut phrases = Vec::with_capacity(rows.len());
    for row in rows {
        let out = row.into_out()?;
        phrases.push(ScriptPhrase {
            id: out.id,
            scope: out.scope,
            scope_key: out.scope_key,
            text: out.text,
            status: out.status,
        });
    }
    Ok(phrases)
}

/// The phrases the script stage injects: not rejected, and either pipeline-wide or scoped to
/// the chapter being written. A phrase for another chapter is not this chapter's instruction.
pub fn matching_script_phrases<'a>(
    phrases: &'a [ScriptPhrase],
    chapter: Option<&str>,
) -> Vec<&'a ScriptPhrase> {
    phrases
        .iter()
        .filter(|phrase| phrase.status != PhraseStatus::Rejected)
        .filter(|phrase| match phrase.scope {
            NarrationScope::Pipeline => true,
            NarrationScope::Chapter => chapter == Some(phrase.scope_key.as_str()),
            NarrationScope::Scene | NarrationScope::Shot | NarrationScope::Slide => false,
        })
        .collect()
}

/// Mark the phrases the script stage injected as placed on the `tts` track.
pub(crate) async fn place_script_phrases_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    phrases: &[&ScriptPhrase],
) -> Result<(), ActionError> {
    for phrase in phrases {
        record_phrase_event_tx(
            &mut *conn,
            tenant,
            phrase.id,
            NarrationKind::Tts,
            PhraseStatus::Placed,
            SCRIPT_STAGE,
        )
        .await?;
    }
    Ok(())
}

/// `audiobook.direction` input. A call with only `project_id` is a read; any update member
/// writes before the whole state is read back.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DirectionIn {
    /// The project whose direction is read or updated.
    pub project_id: Uuid,
    /// The performance direction; setting it upserts the row at `scope`/`scope_key`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice_acting: Option<String>,
    /// Only `span` is accepted; a coarser granularity would contradict the per-span contract.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acting_granularity: Option<String>,
    /// The direction's scope; `pipeline` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<NarrationScope>,
    /// The direction's chapter/scene/shot/slide key; empty for `pipeline`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope_key: Option<String>,
    /// Cast pins to upsert, each naming its own scope.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cast_pins: Option<Vec<CastPinIn>>,
}

/// One cast pin in the direction update.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CastPinIn {
    pub scope: NarrationScope,
    #[serde(default)]
    pub scope_key: String,
    /// A Qwen3-TTS speaker id (the `speech.voices` catalogue), e.g. `aiden`.
    pub voice: String,
}

/// One stored direction row.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DirectionRowOut {
    pub scope: NarrationScope,
    pub scope_key: String,
    pub voice_acting: String,
    pub acting_granularity: String,
}

/// One stored cast pin.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CastPinOut {
    pub scope: NarrationScope,
    pub scope_key: String,
    pub voice: String,
}

/// The project's whole direction state.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DirectionOut {
    pub directions: Vec<DirectionRowOut>,
    pub cast_pins: Vec<CastPinOut>,
}

/// `span` is the only acting granularity: the direction is applied per narration span.
pub fn validate_acting_granularity(value: Option<&str>) -> Result<&'static str, ActionError> {
    match value {
        None | Some("span") => Ok("span"),
        Some(_) => Err(ActionError::invalid_input(vec![FieldError {
            field: "acting_granularity".to_owned(),
            code: "invalid_value".to_owned(),
            detail: "the only acting granularity is `span`".to_owned(),
        }])),
    }
}

#[derive(sqlx::FromRow)]
struct DirectionRow {
    scope: String,
    scope_key: String,
    voice_acting: String,
    acting_granularity: String,
}

#[derive(sqlx::FromRow)]
struct CastPinRow {
    scope: String,
    scope_key: String,
    voice: String,
}

async fn read_direction(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<DirectionOut, ActionError> {
    let directions: Vec<DirectionRow> = sqlx::query_as(
        "SELECT scope, scope_key, voice_acting, acting_granularity
           FROM narration_direction
          WHERE tenant_id = $1 AND project_id = $2
          ORDER BY scope, scope_key",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(|error| {
        tracing::error!(%error, action = ACTION_DIRECTION, "read narration direction");
        ActionError::internal()
    })?;
    let pins: Vec<CastPinRow> = sqlx::query_as(
        "SELECT scope, scope_key, voice
           FROM narration_cast_pin
          WHERE tenant_id = $1 AND project_id = $2
          ORDER BY scope, scope_key",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(|error| {
        tracing::error!(%error, action = ACTION_DIRECTION, "read narration cast pins");
        ActionError::internal()
    })?;
    let directions = directions
        .into_iter()
        .map(|row| {
            Ok(DirectionRowOut {
                scope: NarrationScope::from_db(&row.scope).ok_or_else(ActionError::internal)?,
                scope_key: row.scope_key,
                voice_acting: row.voice_acting,
                acting_granularity: row.acting_granularity,
            })
        })
        .collect::<Result<Vec<_>, ActionError>>()?;
    let cast_pins = pins
        .into_iter()
        .map(|row| {
            Ok(CastPinOut {
                scope: NarrationScope::from_db(&row.scope).ok_or_else(ActionError::internal)?,
                scope_key: row.scope_key,
                voice: row.voice,
            })
        })
        .collect::<Result<Vec<_>, ActionError>>()?;
    Ok(DirectionOut {
        directions,
        cast_pins,
    })
}

/// `audiobook.direction`: read, and update when the input carries a direction or pins.
#[crate::action(
    name = "audiobook.direction",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn audiobook_direction(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DirectionIn,
) -> Result<DirectionOut, ActionError> {
    if let Some(voice_acting) = input.voice_acting.as_deref() {
        if voice_acting.is_empty() {
            return Err(ActionError::invalid_input(vec![FieldError {
                field: "voice_acting".to_owned(),
                code: "too_short".to_owned(),
                detail: "a direction is at least one character".to_owned(),
            }]));
        }
        let granularity = validate_acting_granularity(input.acting_granularity.as_deref())?;
        let scope = input.scope.unwrap_or(NarrationScope::Pipeline);
        let scope_key = input.scope_key.as_deref().unwrap_or_default();
        validate_scope_key(scope, scope_key, "scope_key")?;
        sqlx::query(
            "INSERT INTO narration_direction
                 (tenant_id, project_id, scope, scope_key, voice_acting, acting_granularity)
             VALUES ($1, $2, $3, $4, $5, $6)
             ON CONFLICT (tenant_id, project_id, scope, scope_key)
             DO UPDATE SET voice_acting = EXCLUDED.voice_acting,
                           acting_granularity = EXCLUDED.acting_granularity,
                           updated_at = now()",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(input.project_id)
        .bind(scope.as_str())
        .bind(scope_key)
        .bind(voice_acting)
        .bind(granularity)
        .execute(&mut *tx)
        .await
        .map_err(|error| {
            tracing::error!(%error, action = ACTION_DIRECTION, "upsert narration direction");
            ActionError::internal()
        })?;
    } else if input.acting_granularity.is_some() {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: "acting_granularity".to_owned(),
            code: "invalid_value".to_owned(),
            detail: "acting_granularity is only meaningful with voice_acting".to_owned(),
        }]));
    }

    if let Some(pins) = &input.cast_pins {
        for pin in pins {
            if pin.voice.is_empty() {
                return Err(ActionError::invalid_input(vec![FieldError {
                    field: "cast_pins".to_owned(),
                    code: "invalid_value".to_owned(),
                    detail: "a cast pin names a non-empty voice".to_owned(),
                }]));
            }
            validate_scope_key(pin.scope, &pin.scope_key, "cast_pins")?;
            sqlx::query(
                "INSERT INTO narration_cast_pin (tenant_id, project_id, scope, scope_key, voice)
                 VALUES ($1, $2, $3, $4, $5)
                 ON CONFLICT (tenant_id, project_id, scope, scope_key)
                 DO UPDATE SET voice = EXCLUDED.voice, updated_at = now()",
            )
            .bind(ctx.tenant.as_uuid())
            .bind(input.project_id)
            .bind(pin.scope.as_str())
            .bind(&pin.scope_key)
            .bind(&pin.voice)
            .execute(&mut *tx)
            .await
            .map_err(|error| {
                tracing::error!(%error, action = ACTION_DIRECTION, "upsert narration cast pin");
                ActionError::internal()
            })?;
        }
    }

    read_direction(&mut *tx, ctx.tenant, input.project_id).await
}

/// A narration span's identity: the chapter it belongs to and the scene being synthesised.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpanContext {
    pub chapter: String,
    pub scene: String,
}

fn most_specific<'a, T>(
    rows: &'a [T],
    span: &SpanContext,
    scope: impl Fn(&T) -> NarrationScope,
    key: impl Fn(&T) -> &str,
) -> Option<&'a T> {
    for (wanted, wanted_key) in [
        (NarrationScope::Scene, span.scene.as_str()),
        (NarrationScope::Chapter, span.chapter.as_str()),
        (NarrationScope::Pipeline, ""),
    ] {
        if let Some(row) = rows
            .iter()
            .find(|row| scope(row) == wanted && key(row) == wanted_key)
        {
            return Some(row);
        }
    }
    None
}

/// The direction that governs a span: scene, then chapter, then pipeline.
pub fn direction_for_span<'a>(
    directions: &'a [DirectionRowOut],
    span: &SpanContext,
) -> Option<&'a DirectionRowOut> {
    most_specific(
        directions,
        span,
        |row| row.scope,
        |row| row.scope_key.as_str(),
    )
}

/// The cast pin that governs a span: scene, then chapter, then pipeline.
pub fn cast_pin_for_span<'a>(pins: &'a [CastPinOut], span: &SpanContext) -> Option<&'a CastPinOut> {
    most_specific(pins, span, |row| row.scope, |row| row.scope_key.as_str())
}

/// The `produce.speech` input for one scene: the span's direction, the pinned voice (over the
/// caller's default), and only the accepted lexicon entries.
pub fn speech_input_for_scene(
    directions: &[DirectionRowOut],
    pins: &[CastPinOut],
    lexicon: Vec<Pronunciation>,
    span: &SpanContext,
    text: String,
    default_voice: Option<String>,
) -> SpeechIn {
    let voice_acting = direction_for_span(directions, span)
        .map(|row| row.voice_acting.clone())
        .filter(|value| !value.is_empty());
    let voice = cast_pin_for_span(pins, span)
        .map(|row| row.voice.clone())
        .or(default_voice);
    SpeechIn {
        text,
        voice,
        speed: None,
        voice_acting,
        lexicon: if lexicon.is_empty() {
            None
        } else {
            Some(lexicon)
        },
        language: None,
    }
}

/// Build a scene's speech input from the stored direction, pins and accepted lexicon.
pub async fn speech_input_for_scene_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    span: &SpanContext,
    text: String,
    default_voice: Option<String>,
) -> Result<SpeechIn, ActionError> {
    let direction = read_direction(&mut *conn, tenant, project_id).await?;
    let lexicon = lexicon_tx(&mut *conn, tenant, project_id).await?;
    Ok(speech_input_for_scene(
        &direction.directions,
        &direction.cast_pins,
        lexicon,
        span,
        text,
        default_voice,
    ))
}

/// A proposal's review state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ProposalStatus {
    Pending,
    Accepted,
    Rejected,
}

impl ProposalStatus {
    fn from_db(value: &str) -> Option<Self> {
        match value {
            "pending" => Some(Self::Pending),
            "accepted" => Some(Self::Accepted),
            "rejected" => Some(Self::Rejected),
            _ => None,
        }
    }
}

/// `narration.pronunciation_propose` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProposeIn {
    /// The project the proposals belong to.
    pub project_id: Uuid,
    /// The chapter being planned.
    #[serde(default)]
    pub chapter: String,
    /// The chapter text the model reads.
    pub text: String,
}

/// One stored pronunciation proposal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ProposalOut {
    pub id: Uuid,
    pub term: String,
    pub pronunciation: String,
    pub status: ProposalStatus,
}

/// The pending proposal queue the propose action returns.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ProposeOut {
    pub proposals: Vec<ProposalOut>,
}

/// `narration.pronunciation_accept` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AcceptIn {
    /// The proposal to accept into the lexicon.
    pub proposal: Uuid,
}

/// The accepted proposal and the project's accepted lexicon.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AcceptOut {
    pub proposal: ProposalOut,
    pub lexicon: Vec<Pronunciation>,
}

#[derive(sqlx::FromRow)]
struct ProposalRow {
    id: Uuid,
    project_id: Uuid,
    term: String,
    pronunciation: String,
    status: String,
}

impl ProposalRow {
    fn into_out(self) -> Result<ProposalOut, ActionError> {
        Ok(ProposalOut {
            id: self.id,
            term: self.term,
            pronunciation: self.pronunciation,
            status: ProposalStatus::from_db(&self.status).ok_or_else(ActionError::internal)?,
        })
    }
}

/// Store a batch of proposed pronunciations as pending rows. A term already pending or already
/// in the accepted lexicon is not proposed again; nothing is applied here.
pub async fn store_proposals_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    chapter: &str,
    proposals: &[(String, String)],
) -> Result<Vec<ProposalOut>, ActionError> {
    for (term, pronunciation) in proposals {
        if term.is_empty() || pronunciation.is_empty() {
            continue;
        }
        let _inserted: Option<Uuid> = sqlx::query_scalar(
            "INSERT INTO narration_pronunciation_proposal
                 (tenant_id, project_id, chapter, term, pronunciation)
             SELECT $1, $2, $3, $4, $5
              WHERE NOT EXISTS (
                    SELECT 1 FROM narration_pronunciation_proposal p
                     WHERE p.tenant_id = $1 AND p.project_id = $2 AND p.term = $4
                       AND p.status = 'pending')
                AND NOT EXISTS (
                    SELECT 1 FROM narration_lexicon l
                     WHERE l.tenant_id = $1 AND l.project_id = $2 AND l.term = $4)
             RETURNING id",
        )
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(chapter)
        .bind(term)
        .bind(pronunciation)
        .fetch_optional(&mut *conn)
        .await
        .map_err(|error| {
            tracing::error!(%error, action = ACTION_PROPOSE, "store a pronunciation proposal");
            ActionError::internal()
        })?;
    }
    pending_proposals_tx(&mut *conn, tenant, project_id).await
}

async fn pending_proposals_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<Vec<ProposalOut>, ActionError> {
    let rows: Vec<ProposalRow> = sqlx::query_as(
        "SELECT id, project_id, term, pronunciation, status
           FROM narration_pronunciation_proposal
          WHERE tenant_id = $1 AND project_id = $2 AND status = 'pending'
          ORDER BY created_at ASC, id ASC",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(|error| {
        tracing::error!(%error, action = ACTION_PROPOSE, "list pending pronunciation proposals");
        ActionError::internal()
    })?;
    rows.into_iter().map(ProposalRow::into_out).collect()
}

/// The accepted lexicon, in term order. Only accepted entries ever reach the speech input.
pub async fn lexicon_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<Vec<Pronunciation>, ActionError> {
    let rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT term, pronunciation
           FROM narration_lexicon
          WHERE tenant_id = $1 AND project_id = $2
          ORDER BY term",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(|error| {
        tracing::error!(%error, action = ACTION_ACCEPT, "read the narration lexicon");
        ActionError::internal()
    })?;
    Ok(rows
        .into_iter()
        .map(|(term, pronunciation)| Pronunciation {
            term,
            pronunciation,
        })
        .collect())
}

/// Accept one pending proposal into the lexicon. Accepting an already-accepted proposal is the
/// same read (idempotent); a rejected one is refused.
pub(crate) async fn accept_proposal_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    proposal_id: Uuid,
) -> Result<AcceptOut, ActionError> {
    let row: Option<ProposalRow> = sqlx::query_as(
        "SELECT id, project_id, term, pronunciation, status
           FROM narration_pronunciation_proposal
          WHERE tenant_id = $1 AND id = $2
          FOR UPDATE",
    )
    .bind(tenant.as_uuid())
    .bind(proposal_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(|error| {
        tracing::error!(%error, action = ACTION_ACCEPT, "read the pronunciation proposal");
        ActionError::internal()
    })?;
    let Some(row) = row else {
        return Err(ActionError::resource_not_found(
            "such pronunciation proposal",
        ));
    };
    match ProposalStatus::from_db(&row.status) {
        Some(ProposalStatus::Rejected) => {
            return Err(ActionError::invalid_input(vec![FieldError {
                field: "proposal".to_owned(),
                code: "invalid_value".to_owned(),
                detail: "the proposal was rejected and cannot be accepted".to_owned(),
            }]));
        }
        Some(ProposalStatus::Pending) => {
            sqlx::query(
                "UPDATE narration_pronunciation_proposal
                    SET status = 'accepted', decided_at = now()
                  WHERE tenant_id = $1 AND id = $2",
            )
            .bind(tenant.as_uuid())
            .bind(proposal_id)
            .execute(&mut *conn)
            .await
            .map_err(|error| {
                tracing::error!(%error, action = ACTION_ACCEPT, "accept the pronunciation proposal");
                ActionError::internal()
            })?;
            sqlx::query(
                "INSERT INTO narration_lexicon
                     (tenant_id, project_id, term, pronunciation, proposal_id)
                 VALUES ($1, $2, $3, $4, $5)
                 ON CONFLICT (tenant_id, project_id, term)
                 DO UPDATE SET pronunciation = EXCLUDED.pronunciation,
                               proposal_id = EXCLUDED.proposal_id",
            )
            .bind(tenant.as_uuid())
            .bind(row.project_id)
            .bind(&row.term)
            .bind(&row.pronunciation)
            .bind(row.id)
            .execute(&mut *conn)
            .await
            .map_err(|error| {
                tracing::error!(%error, action = ACTION_ACCEPT, "write the lexicon entry");
                ActionError::internal()
            })?;
        }
        Some(ProposalStatus::Accepted) | None => {}
    }
    let proposal = ProposalOut {
        id: row.id,
        term: row.term,
        pronunciation: row.pronunciation,
        status: ProposalStatus::Accepted,
    };
    let lexicon = lexicon_tx(&mut *conn, tenant, row.project_id).await?;
    Ok(AcceptOut { proposal, lexicon })
}

/// The model's answer shape for the propose action.
#[derive(Debug, Deserialize)]
struct ModelProposals {
    #[serde(default)]
    proposals: Vec<ModelProposal>,
}

#[derive(Debug, Deserialize)]
struct ModelProposal {
    #[serde(default)]
    term: String,
    #[serde(default)]
    pronunciation: String,
}

/// `narration.pronunciation_propose`: the model's pronunciations stored pending, never applied.
#[crate::action(
    name = "narration.pronunciation_propose",
    version = 1,
    kind = "internal",
    scopes = ["model:write"],
    idempotent = false,
    timeout_ms = 120_000,
    effect = "spend",
    confirm = "none",
    tenancy = "tenant"
)]
async fn narration_pronunciation_propose(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProposeIn,
) -> Result<ProposeOut, ActionError> {
    if input.text.trim().is_empty() {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: "text".to_owned(),
            code: "too_short".to_owned(),
            detail: "the chapter text is at least one non-space character".to_owned(),
        }]));
    }
    if input.text.chars().count() > MAX_PROPOSE_CHARS {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: "text".to_owned(),
            code: "too_long".to_owned(),
            detail: format!("the proposal text is capped at {MAX_PROPOSE_CHARS} characters"),
        }]));
    }
    let system = "You propose text-to-speech pronunciations for a narration script. Answer with \
                  a single JSON object and nothing else: {\"proposals\": [{\"term\": \"<word as \
                  written>\", \"pronunciation\": \"<a respelling a synthesiser will read \
                  correctly>\"}]}. Only include words a synthesiser is likely to mispronounce. \
                  Never change the term's spelling.";
    let user = format!("Chapter: {}\nText:\n{}", input.chapter, input.text.as_str());
    let content = compose::ask(
        &mut *tx,
        &ctx,
        compose::Ask {
            action: ACTION_PROPOSE,
            system,
            user: &user,
            model: None,
            max_tokens: None,
            timeout_ms: PROPOSE_TIMEOUT_MS,
        },
    )
    .await?;
    let answer: ModelProposals = compose::parse(ACTION_PROPOSE, &content)?;
    let proposals: Vec<(String, String)> = answer
        .proposals
        .into_iter()
        .filter(|proposal| !proposal.term.is_empty() && !proposal.pronunciation.is_empty())
        .map(|proposal| (proposal.term, proposal.pronunciation))
        .collect();
    let proposals = store_proposals_tx(
        &mut *tx,
        ctx.tenant,
        input.project_id,
        &input.chapter,
        &proposals,
    )
    .await?;
    Ok(ProposeOut { proposals })
}

/// `narration.pronunciation_accept`: accept one proposal into the lexicon.
#[crate::action(
    name = "narration.pronunciation_accept",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn narration_pronunciation_accept(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AcceptIn,
) -> Result<AcceptOut, ActionError> {
    accept_proposal_tx(&mut *tx, ctx.tenant, input.proposal).await
}

/// A byte span inside a WAV's `data` chunk.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ByteSpan {
    /// Inclusive start byte, relative to the data chunk.
    pub start: u64,
    /// Exclusive end byte, relative to the data chunk.
    pub end: u64,
}

/// Why a re-roll's span was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum RerollError {
    #[error("the document is not a complete RIFF/WAVE file")]
    NotWave,
    #[error("the span is empty: start must be before end")]
    EmptySpan,
    #[error("the span runs past the audio's data chunk")]
    OutOfRange,
    #[error("the replacement is not exactly the span's length")]
    LengthMismatch,
}

/// The offset and length of a WAV's `data` chunk, or `None` when the bytes are not a complete
/// RIFF/WAVE file.
pub fn wav_data_range(bytes: &[u8]) -> Option<(usize, usize)> {
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return None;
    }
    let mut pos = 12usize;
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
        if id == b"data" {
            if end > bytes.len() {
                return None;
            }
            return Some((body, size));
        }
        if end > bytes.len() {
            return None;
        }
        // RIFF chunks are word-aligned: an odd size carries one pad byte.
        pos = end + (size & 1);
    }
    None
}

/// Splice a re-synthesised span into a WAV, changing only the span's bytes.
///
/// The replacement must be exactly the span's length, so every byte outside the span keeps its
/// offset and value; a span outside the data chunk, an empty span or a non-WAV document is
/// refused before anything is copied.
pub fn splice_wav_span(
    original: &[u8],
    span: ByteSpan,
    replacement: &[u8],
) -> Result<Vec<u8>, RerollError> {
    let (offset, length) = wav_data_range(original).ok_or(RerollError::NotWave)?;
    let start = usize::try_from(span.start).map_err(|_| RerollError::OutOfRange)?;
    let end = usize::try_from(span.end).map_err(|_| RerollError::OutOfRange)?;
    if start >= end {
        return Err(RerollError::EmptySpan);
    }
    if end > length {
        return Err(RerollError::OutOfRange);
    }
    if replacement.len() != end - start {
        return Err(RerollError::LengthMismatch);
    }
    let mut spliced = original.to_vec();
    spliced[offset + start..offset + end].copy_from_slice(replacement);
    Ok(spliced)
}

/// `audiobook.reroll` input: the chapter audio, the flagged span and the re-synthesised span.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RerollIn {
    /// The produced chapter audio (a stored `audio/wav` document).
    pub document: Uuid,
    /// The QA finding's span inside the chapter's audio data.
    pub span: ByteSpan,
    /// The re-synthesised span as a stored document, exactly the span's length.
    pub replacement: Uuid,
}

/// What the re-roll stored.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RerollOut {
    /// The new document: the chapter with only the span replaced.
    pub document: DocumentOut,
    /// The span that changed.
    pub span: ByteSpan,
    /// The number of bytes replaced.
    pub changed_bytes: u64,
}

impl From<RerollError> for ActionError {
    fn from(error: RerollError) -> Self {
        let field = match error {
            RerollError::LengthMismatch => "replacement",
            _ => "span",
        };
        ActionError::invalid_input(vec![FieldError {
            field: field.to_owned(),
            code: "invalid_value".to_owned(),
            detail: error.to_string(),
        }])
    }
}

/// `audiobook.reroll`: replace exactly the flagged span in a produced chapter's audio.
#[crate::action(
    name = "audiobook.reroll",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = false,
    timeout_ms = 60000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn audiobook_reroll(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RerollIn,
) -> Result<HandlerOutput<RerollOut>, ActionError> {
    let original = fetch_bytes(&mut *tx, ctx.tenant, input.document, ACTION_REROLL).await?;
    let replacement = fetch_bytes(&mut *tx, ctx.tenant, input.replacement, ACTION_REROLL).await?;
    let spliced = splice_wav_span(&original.bytes, input.span, &replacement.bytes)?;
    let changed_bytes = input.span.end - input.span.start;
    let (document, _size) = create_from_bytes(
        &mut *tx,
        &ctx.call(),
        NewBytesDocument {
            action: ACTION_REROLL,
            title: "Narration re-roll",
            content_type: "audio/wav",
            kind: "document",
            project_id: None,
            card_id: None,
            parent_document_id: Some(input.document),
            category: None,
            unit: None,
            meta: Some(json!({
                "span": {"start": input.span.start, "end": input.span.end},
                "source_document": input.document,
                "replacement_document": input.replacement,
            })),
        },
        spliced,
    )
    .await?;
    Ok(HandlerOutput::created(RerollOut {
        document,
        span: input.span,
        changed_bytes,
    }))
}
