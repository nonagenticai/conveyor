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

use conveyor_auth::Role;
use conveyor_domain::TenantId;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::PgConnection;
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
/// The stage name a proposal decision carries.
const PRONUNCIATION_STAGE: &str = "audiobook.plan";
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
    let rows: Vec<PhraseRow> = sqlx::query_as(&sql)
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
pub(crate) async fn record_phrase_event_tx(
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
    let rows: Vec<PhraseRow> = sqlx::query_as(&format!(
        "{PHRASE_SELECT} WHERE p.tenant_id = $1 AND p.project_id = $2 AND p.kind = 'tts' \
         ORDER BY p.created_at ASC, p.id ASC"
    ))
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
pub(crate) fn matching_script_phrases<'a>(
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
    /// A Kokoro voice pack id, e.g. `af_heart`.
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
pub(crate) fn validate_acting_granularity(
    value: Option<&str>,
) -> Result<&'static str, ActionError> {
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
    }
}

/// Build a scene's speech input from the stored direction, pins and accepted lexicon.
pub(crate) async fn speech_input_for_scene_tx(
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
pub(crate) async fn store_proposals_tx(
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
pub(crate) async fn lexicon_tx(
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
fn wav_data_range(bytes: &[u8]) -> Option<(usize, usize)> {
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

// ── tests ────────────────────────────────────────────────────────────────────────────────
//
// The store-backed scenarios run against a fresh Postgres 19 database per test: the same
// contract `crates/actions/tests/support/` applies (its own database, the estate's two roles,
// the embedded migrations). `TEST_DATABASE_URL` is the superuser URL CI and the local gate
// provide; without it the tests fail closed rather than skipping — a DB test that silently
// proves nothing is exactly the green this unit cannot afford.
#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::postgres::PgPoolOptions;
    use sqlx::{AssertSqlSafe, PgPool};

    const ROLES_SQL: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/db-roles.sql"
    ));

    /// Drops the test database even when the setup after `CREATE DATABASE` panics.
    struct DbGuard {
        admin_url: String,
        name: String,
    }

    impl Drop for DbGuard {
        fn drop(&mut self) {
            let admin_url = self.admin_url.clone();
            let name = self.name.clone();
            let _ = std::thread::spawn(move || {
                let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                else {
                    return;
                };
                runtime.block_on(async move {
                    if let Ok(admin) = PgPool::connect(&admin_url).await {
                        let _ = sqlx::query(AssertSqlSafe(format!(
                            "DROP DATABASE IF EXISTS \"{name}\" WITH (FORCE)"
                        )))
                        .execute(&admin)
                        .await;
                        admin.close().await;
                    }
                });
            })
            .join();
        }
    }

    struct TestDb {
        _guard: DbGuard,
        runtime: PgPool,
        tenant: TenantId,
    }

    fn with_database(url: &str, database: &str, credentials: Option<(&str, &str)>) -> String {
        let mut parsed = url::Url::parse(url).expect("TEST_DATABASE_URL is a URL");
        parsed.set_path(&format!("/{database}"));
        if let Some((user, password)) = credentials {
            parsed.set_username(user).expect("a settable user");
            parsed
                .set_password(Some(password))
                .expect("a settable password");
        }
        parsed.to_string()
    }

    async fn test_db() -> TestDb {
        let admin_url = std::env::var("TEST_DATABASE_URL")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .expect("TEST_DATABASE_URL must name a superuser Postgres 19 database");
        let name = format!(
            "conveyor_n_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        );
        let admin = PgPoolOptions::new()
            .max_connections(2)
            .connect(&admin_url)
            .await
            .expect("connect to the test server as superuser");
        sqlx::query(AssertSqlSafe(format!("CREATE DATABASE \"{name}\"")))
            .execute(&admin)
            .await
            .expect("create the test database");
        admin.close().await;
        // Armed the instant the database exists: everything below may panic, and a leaked test
        // database fills the shared server exactly the way `tests/support/`'s guard prevents.
        let guard = DbGuard {
            admin_url: admin_url.clone(),
            name: name.clone(),
        };

        let super_pool = PgPoolOptions::new()
            .max_connections(2)
            .connect(&with_database(&admin_url, &name, None))
            .await
            .expect("connect the test database as superuser");
        sqlx::raw_sql(ROLES_SQL)
            .execute(&super_pool)
            .await
            .expect("scripts/db-roles.sql");
        super_pool.close().await;

        let owner = PgPoolOptions::new()
            .max_connections(5)
            .connect(&with_database(
                &admin_url,
                &name,
                Some(("conveyor_migrate", "conveyor_migrate_dev")),
            ))
            .await
            .expect("connect as conveyor_migrate");
        conveyor_store::migrate(&owner)
            .await
            .expect("migrate the test database");

        let runtime = PgPoolOptions::new()
            .max_connections(5)
            .connect(&with_database(
                &admin_url,
                &name,
                Some(("conveyor_runtime", "conveyor_runtime_dev")),
            ))
            .await
            .expect("connect as conveyor_runtime");

        let tenant_id: Uuid =
            sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ($1, $2) RETURNING id")
                .bind(format!("narration-{name}"))
                .bind("Narration test tenant")
                .fetch_one(&owner)
                .await
                .expect("insert the tenant");
        let tenant = TenantId::from_uuid(tenant_id).expect("non-nil tenant");

        TestDb {
            _guard: guard,
            runtime,
            tenant,
        }
    }

    fn handler_ctx(tenant: TenantId, action: &'static str) -> HandlerCtx {
        HandlerCtx {
            tenant,
            actor_id: Uuid::nil(),
            actor_kind: "service".to_owned(),
            role: Role::KataExecutor,
            policy: Default::default(),
            channel: None,
            request_id: None,
            depth: 0,
            version: None,
            if_match: None,
            action,
            app_key: "narration-test".to_owned(),
            approval_id: None,
            usage: None,
            build: crate::build::BuildIdentity::from_env(),
            sources: crate::sources::IntegrationSources::from_env(),
        }
    }

    fn phrase_input(
        project_id: Uuid,
        kind: NarrationKind,
        scope: NarrationScope,
        key: &str,
        text: &str,
    ) -> PhraseCreateIn {
        PhraseCreateIn {
            project_id,
            kind,
            scope,
            scope_key: key.to_owned(),
            text: text.to_owned(),
        }
    }

    async fn create_phrase(
        tx: &mut PgConnection,
        tenant: TenantId,
        input: PhraseCreateIn,
    ) -> PhraseOut {
        narration_phrases_create(&mut *tx, handler_ctx(tenant, ACTION_PHRASES_CREATE), input)
            .await
            .expect("create the phrase")
            .value
    }

    async fn list_project(
        tx: &mut PgConnection,
        tenant: TenantId,
        project: Uuid,
    ) -> Vec<PhraseOut> {
        narration_phrases_list(
            &mut *tx,
            handler_ctx(tenant, ACTION_PHRASES_LIST),
            PhraseListIn {
                project_id: project,
                kind: None,
                scope: None,
            },
        )
        .await
        .expect("list the phrases")
    }

    /// @verify=NAR.P1.1 — the create/list round trip keeps the author's bytes.
    #[tokio::test]
    async fn phrase_rows_round_trip() {
        assert_eq!(ACTION_PHRASES_CREATE, "narration.phrases_create");
        assert_eq!(ACTION_PHRASES_LIST, "narration.phrases_list");
        let db = test_db().await;
        let mut tx = conveyor_store::begin_scoped(&db.runtime, db.tenant)
            .await
            .expect("scoped tx");
        let project = Uuid::now_v7();
        let text = "read 1.0 as one point oh — “Kokoro”, exactly.";
        let created = create_phrase(
            &mut tx,
            db.tenant,
            phrase_input(
                project,
                NarrationKind::Tts,
                NarrationScope::Chapter,
                "chapter-1",
                text,
            ),
        )
        .await;
        assert_eq!(created.text, text);
        assert_eq!(created.status, PhraseStatus::Pending);
        assert_eq!(created.kind, NarrationKind::Tts);
        assert_eq!(created.scope, NarrationScope::Chapter);
        assert_eq!(created.scope_key, "chapter-1");

        let listed = list_project(&mut tx, db.tenant, project).await;
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, created.id);
        assert_eq!(listed[0].text, text, "the list is byte-identical");
        tx.commit().await.expect("commit");
    }

    /// @verify=NAR.P1.2 — pending → placed → rejected, derived per track; no status column.
    #[tokio::test]
    async fn status_is_derived_per_track() {
        let db = test_db().await;
        let mut tx = conveyor_store::begin_scoped(&db.runtime, db.tenant)
            .await
            .expect("scoped tx");
        let project = Uuid::now_v7();
        let phrase = create_phrase(
            &mut tx,
            db.tenant,
            phrase_input(
                project,
                NarrationKind::Tts,
                NarrationScope::Chapter,
                "chapter-1",
                "Kokoro",
            ),
        )
        .await;
        assert_eq!(
            list_project(&mut tx, db.tenant, project).await[0].status,
            PhraseStatus::Pending
        );

        record_phrase_event_tx(
            &mut tx,
            db.tenant,
            phrase.id,
            NarrationKind::Tts,
            PhraseStatus::Placed,
            SCRIPT_STAGE,
        )
        .await
        .expect("place the phrase");
        assert_eq!(
            list_project(&mut tx, db.tenant, project).await[0].status,
            PhraseStatus::Placed
        );

        record_phrase_event_tx(
            &mut tx,
            db.tenant,
            phrase.id,
            NarrationKind::Tts,
            PhraseStatus::Rejected,
            "audiobook.qa",
        )
        .await
        .expect("reject the phrase");
        assert_eq!(
            list_project(&mut tx, db.tenant, project).await[0].status,
            PhraseStatus::Rejected
        );

        // The other track is independent: a `tts` event cannot move a `slide` phrase.
        let slide = create_phrase(
            &mut tx,
            db.tenant,
            phrase_input(
                project,
                NarrationKind::Slide,
                NarrationScope::Slide,
                "slide-1",
                "Read this",
            ),
        )
        .await;
        record_phrase_event_tx(
            &mut tx,
            db.tenant,
            slide.id,
            NarrationKind::Tts,
            PhraseStatus::Placed,
            SCRIPT_STAGE,
        )
        .await
        .expect("place on the other track");
        let listed = list_project(&mut tx, db.tenant, project).await;
        let slide = listed
            .iter()
            .find(|row| row.id == slide.id)
            .expect("slide row");
        assert_eq!(
            slide.status,
            PhraseStatus::Pending,
            "the slide track is untouched"
        );

        let columns: Vec<String> = sqlx::query_scalar(
            "SELECT column_name FROM information_schema.columns
              WHERE table_schema = 'public' AND table_name = 'narration_phrase'",
        )
        .fetch_all(&mut *tx)
        .await
        .expect("read the phrase columns");
        assert!(
            !columns.iter().any(|column| column == "status"),
            "status is derived, never stored: {columns:?}"
        );
        tx.commit().await.expect("commit");
    }

    /// @verify=NAR.P1.3 — an unknown kind or scope is refused and writes no row.
    #[tokio::test]
    async fn unknown_kind_or_scope_is_refused() {
        let db = test_db().await;
        let mut tx = conveyor_store::begin_scoped(&db.runtime, db.tenant)
            .await
            .expect("scoped tx");
        let project = Uuid::now_v7();
        let ctx = handler_ctx(db.tenant, ACTION_PHRASES_CREATE);

        let bad_kind = narration_phrases_create__handler(
            &mut *tx,
            ctx.clone(),
            json!({"project_id": project, "kind": "music", "scope": "chapter", "scope_key": "c1", "text": "x"}),
        )
        .await;
        let error = bad_kind.expect_err("music is not a kind");
        assert_eq!(error.status, 422);

        let bad_scope = narration_phrases_create__handler(
            &mut *tx,
            ctx,
            json!({"project_id": project, "kind": "tts", "scope": "reel", "scope_key": "r1", "text": "x"}),
        )
        .await;
        let error = bad_scope.expect_err("reel is not a scope");
        assert_eq!(error.status, 422);

        let count: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM narration_phrase WHERE tenant_id = $1 AND project_id = $2",
        )
        .bind(db.tenant.as_uuid())
        .bind(project)
        .fetch_one(&mut *tx)
        .await
        .expect("count the phrases");
        assert_eq!(count, 0, "a refused phrase writes no row");
        tx.commit().await.expect("commit");
    }

    /// @verify=NAR.P3.1 — direction and cast pins round trip and reach the speech input.
    #[tokio::test]
    async fn direction_and_cast_pin_round_trip() {
        assert_eq!(ACTION_DIRECTION, "audiobook.direction");
        let db = test_db().await;
        let mut tx = conveyor_store::begin_scoped(&db.runtime, db.tenant)
            .await
            .expect("scoped tx");
        let project = Uuid::now_v7();
        let ctx = handler_ctx(db.tenant, ACTION_DIRECTION);

        audiobook_direction(
            &mut tx,
            ctx.clone(),
            DirectionIn {
                project_id: project,
                voice_acting: Some("warm, measured".to_owned()),
                acting_granularity: Some("span".to_owned()),
                scope: Some(NarrationScope::Chapter),
                scope_key: Some("chapter-1".to_owned()),
                cast_pins: Some(vec![CastPinIn {
                    scope: NarrationScope::Scene,
                    scope_key: "scene-1".to_owned(),
                    voice: "af_heart".to_owned(),
                }]),
            },
        )
        .await
        .expect("set the direction");

        let read = audiobook_direction(
            &mut tx,
            ctx,
            DirectionIn {
                project_id: project,
                voice_acting: None,
                acting_granularity: None,
                scope: None,
                scope_key: None,
                cast_pins: None,
            },
        )
        .await
        .expect("read the direction");
        assert_eq!(
            read.directions,
            vec![DirectionRowOut {
                scope: NarrationScope::Chapter,
                scope_key: "chapter-1".to_owned(),
                voice_acting: "warm, measured".to_owned(),
                acting_granularity: "span".to_owned(),
            }]
        );
        assert_eq!(
            read.cast_pins,
            vec![CastPinOut {
                scope: NarrationScope::Scene,
                scope_key: "scene-1".to_owned(),
                voice: "af_heart".to_owned(),
            }]
        );

        let span = SpanContext {
            chapter: "chapter-1".to_owned(),
            scene: "scene-1".to_owned(),
        };
        let speech = speech_input_for_scene_tx(
            &mut tx,
            db.tenant,
            project,
            &span,
            "the chapter's first line".to_owned(),
            Some("af_default".to_owned()),
        )
        .await
        .expect("build the speech input");
        assert_eq!(speech.voice_acting.as_deref(), Some("warm, measured"));
        assert_eq!(
            speech.voice.as_deref(),
            Some("af_heart"),
            "the scene pin reaches the speech input"
        );
        tx.commit().await.expect("commit");
    }

    /// @verify=NAR.P3.2 — a scene pin beats the default voice; a coarser granularity is refused.
    #[test]
    fn cast_pin_overrides_default_voice() {
        let pins = vec![CastPinOut {
            scope: NarrationScope::Scene,
            scope_key: "scene-1".to_owned(),
            voice: "af_bella".to_owned(),
        }];
        let span = SpanContext {
            chapter: "chapter-1".to_owned(),
            scene: "scene-1".to_owned(),
        };
        let speech = speech_input_for_scene(
            &[],
            &pins,
            Vec::new(),
            &span,
            "hello".to_owned(),
            Some("af_default".to_owned()),
        );
        assert_eq!(
            speech.voice.as_deref(),
            Some("af_bella"),
            "the scene pin overrides the default voice"
        );

        let error = validate_acting_granularity(Some("chapter")).expect_err("chapter is refused");
        assert_eq!(error.status, 422);
        assert_eq!(
            validate_acting_granularity(Some("span")).expect("span is the only granularity"),
            "span"
        );
    }

    /// @verify=NAR.P4.1 — a proposal is inert until accepted; only the accepted entry applies.
    #[tokio::test]
    async fn proposal_is_inert_until_accepted() {
        assert_eq!(ACTION_ACCEPT, "narration.pronunciation_accept");
        let db = test_db().await;
        let mut tx = conveyor_store::begin_scoped(&db.runtime, db.tenant)
            .await
            .expect("scoped tx");
        let project = Uuid::now_v7();
        let proposals = store_proposals_tx(
            &mut tx,
            db.tenant,
            project,
            "chapter-1",
            &[
                ("Kokoro".to_owned(), "koh-KOH-roh".to_owned()),
                ("Audiobook".to_owned(), "AW-dee-oh-book".to_owned()),
            ],
        )
        .await
        .expect("store the proposals");
        assert_eq!(proposals.len(), 2);
        assert!(
            proposals
                .iter()
                .all(|p| p.status == ProposalStatus::Pending)
        );

        let lexicon = lexicon_tx(&mut tx, db.tenant, project)
            .await
            .expect("read the lexicon");
        assert!(lexicon.is_empty(), "nothing is applied until accepted");
        let span = SpanContext {
            chapter: "chapter-1".to_owned(),
            scene: "scene-1".to_owned(),
        };
        let before = speech_input_for_scene_tx(
            &mut tx,
            db.tenant,
            project,
            &span,
            "Kokoro speaks".to_owned(),
            None,
        )
        .await
        .expect("build the inert speech input");
        assert!(
            before.lexicon.is_none(),
            "an unaccepted proposal is not sent"
        );

        let accepted = accept_proposal_tx(&mut tx, db.tenant, proposals[0].id)
            .await
            .expect("accept the first proposal");
        assert_eq!(accepted.proposal.status, ProposalStatus::Accepted);
        assert_eq!(
            accepted.lexicon,
            vec![Pronunciation {
                term: "Kokoro".to_owned(),
                pronunciation: "koh-KOH-roh".to_owned(),
            }]
        );
        let after = speech_input_for_scene_tx(
            &mut tx,
            db.tenant,
            project,
            &span,
            "Kokoro speaks".to_owned(),
            None,
        )
        .await
        .expect("build the speech input");
        assert_eq!(
            after.lexicon,
            Some(vec![Pronunciation {
                term: "Kokoro".to_owned(),
                pronunciation: "koh-KOH-roh".to_owned(),
            }]),
            "only the accepted entry reaches the synthesis input"
        );
        tx.commit().await.expect("commit");
    }

    /// @verify=NAR.P4.2 — the splice changes only the span; a span outside the audio is refused.
    #[test]
    fn surgical_reroll_changes_only_the_span() {
        let wav = wav_with_data(&[0x11u8; 64]);
        let (offset, length) = wav_data_range(&wav).expect("the fixture is a WAV");
        assert_eq!((offset, length), (44, 64));
        let replacement = vec![0x22u8; 16];
        let spliced = splice_wav_span(&wav, ByteSpan { start: 16, end: 32 }, &replacement)
            .expect("splice the span");
        assert_eq!(spliced.len(), wav.len());
        assert_eq!(
            &spliced[..offset + 16],
            &wav[..offset + 16],
            "the prefix is byte-identical"
        );
        assert_eq!(
            &spliced[offset + 32..],
            &wav[offset + 32..],
            "the suffix is byte-identical"
        );
        assert_eq!(
            &spliced[offset + 16..offset + 32],
            replacement.as_slice(),
            "only the span changed"
        );

        let outside = splice_wav_span(&wav, ByteSpan { start: 60, end: 80 }, &replacement);
        assert_eq!(outside, Err(RerollError::OutOfRange));
        let short = splice_wav_span(&wav, ByteSpan { start: 0, end: 16 }, &[0x22u8; 8]);
        assert_eq!(short, Err(RerollError::LengthMismatch));
    }

    /// A minimal RIFF/WAVE fixture whose `data` chunk carries `samples` bytes.
    fn wav_with_data(samples: &[u8]) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"RIFF");
        bytes.extend_from_slice(&(36 + samples.len() as u32).to_le_bytes());
        bytes.extend_from_slice(b"WAVEfmt ");
        bytes.extend_from_slice(&16u32.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes()); // PCM
        bytes.extend_from_slice(&1u16.to_le_bytes()); // mono
        bytes.extend_from_slice(&24_000u32.to_le_bytes());
        bytes.extend_from_slice(&48_000u32.to_le_bytes());
        bytes.extend_from_slice(&2u16.to_le_bytes()); // block align
        bytes.extend_from_slice(&16u16.to_le_bytes()); // bits
        bytes.extend_from_slice(b"data");
        bytes.extend_from_slice(&(samples.len() as u32).to_le_bytes());
        bytes.extend_from_slice(samples);
        bytes
    }
}
