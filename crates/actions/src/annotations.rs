#![forbid(unsafe_code)]
//! `annotations.*` — timecoded annotations on run stages (#1822 U4).
//!
//! An annotation binds to one `run_step` (a run stage). A timecode is valid only on a video
//! stage and only inside the duration the run's own successful `media.probe_video` result
//! recorded; with no probe result the action refuses rather than inventing a length. The
//! lifecycle is `open -> applied | dismissed`; a terminal annotation never changes again.
//!
//! `annotations.list` takes exactly one of `run_step_id` (one stage) or `run_id` (the run's
//! stages, which is what the studio's video pane shows). Tenant scoping is the store's predicate
//! on every query: another tenant's id is a 404, never an empty success for a direct read.

use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use conveyor_store::annotations::{
    AnnotationRecord, AnnotationStoreError, NewAnnotation, create_annotation_tx, get_annotation_tx,
    list_run_annotations_tx, list_stage_annotations_tx, probe_duration_seconds_tx, run_stage_tx,
    transition_annotation_tx, update_annotation_body_tx,
};

use crate::control::invalid;
use crate::invoke::{ActionError, HandlerCtx};
use crate::media::{ANALYZE_VIDEO, COMPILE_VIDEO, PROBE_VIDEO, PRODUCE_VIDEO, THUMBNAIL};
use crate::portfolio::version_i64;
use crate::spec::HandlerOutput;

/// The media actions whose stages accept a timecode.
fn is_video_action(action: &str) -> bool {
    [
        PRODUCE_VIDEO,
        COMPILE_VIDEO,
        THUMBNAIL,
        PROBE_VIDEO,
        ANALYZE_VIDEO,
    ]
    .contains(&action)
}

/// One annotation as this family returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AnnotationOut {
    /// The row id.
    pub id: String,
    /// The run the annotated stage belongs to; `null` once the run is pruned.
    pub run_id: Option<String>,
    /// The annotated run stage; `null` once the run is pruned.
    pub run_step_id: Option<String>,
    /// The author.
    pub author_id: String,
    /// The annotation text.
    pub body: String,
    /// The moment in the video, in milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timecode_ms: Option<i64>,
    /// `open | applied | dismissed`.
    pub state: String,
    /// The resolution reference an applied annotation carries.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolution_ref: Option<String>,
    /// The reason a dismissed annotation carries.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dismiss_reason: Option<String>,
    /// The If-Match version.
    pub version: i64,
    /// When the row was created.
    pub created_at: DateTime<Utc>,
    /// When the row last changed.
    pub updated_at: DateTime<Utc>,
}

fn annotation_out(record: &AnnotationRecord) -> AnnotationOut {
    AnnotationOut {
        id: record.id.to_string(),
        run_id: record.run_id.map(|id| id.to_string()),
        run_step_id: record.run_step_id.map(|id| id.to_string()),
        author_id: record.author_id.to_string(),
        body: record.body.clone(),
        timecode_ms: record.timecode_ms,
        state: record.state.clone(),
        resolution_ref: record.resolution_ref.clone(),
        dismiss_reason: record.dismiss_reason.clone(),
        version: version_i64(record.version),
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

fn store_error(error: AnnotationStoreError, action: &'static str) -> ActionError {
    match error {
        AnnotationStoreError::NotFound(what) => ActionError::resource_not_found(what),
        AnnotationStoreError::NotOpen { state, transition } => ActionError::new(
            409,
            "annotation_not_open",
            format!("the annotation is {state}; only an open annotation can be {transition}"),
        ),
        AnnotationStoreError::NotAuthor => ActionError::new(
            409,
            "annotation_not_author",
            "only the annotation's author may edit it",
        ),
        AnnotationStoreError::VersionMismatch { current } => ActionError::new(
            412,
            "precondition_failed",
            format!("the annotation is at version {}", current.get()),
        ),
        AnnotationStoreError::Database(error) => {
            tracing::error!(%error, action, "annotations");
            ActionError::internal()
        }
    }
}

/// The input `annotations.create` takes.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AnnotationCreateIn {
    /// The run stage the annotation binds to.
    pub run_step_id: Uuid,
    /// The annotation text.
    pub body: String,
    /// The moment in the video, in milliseconds; requires a video stage with a probe duration.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timecode_ms: Option<i64>,
}

/// The input `annotations.list` takes: exactly one of the two scopes.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("oneOf" = [
    {
        "required": ["run_step_id"],
        "properties": {"run_step_id": {"type": "string", "format": "uuid"}}
    },
    {
        "required": ["run_id"],
        "properties": {"run_id": {"type": "string", "format": "uuid"}}
    }
]))]
pub struct AnnotationListIn {
    /// One stage's annotations.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_step_id: Option<Uuid>,
    /// Every stage's annotations on one run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_id: Option<Uuid>,
}

/// A stage's or a run's annotations.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AnnotationListOut {
    /// The rows, oldest first.
    pub items: Vec<AnnotationOut>,
}

/// The input `annotations.update` takes.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AnnotationUpdateIn {
    /// The annotation.
    pub id: Uuid,
    /// The new text.
    pub body: String,
}

/// The input `annotations.apply` takes.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AnnotationApplyIn {
    /// The open annotation.
    pub id: Uuid,
    /// The change or edit the annotation was applied to.
    pub resolution_ref: String,
}

/// The input `annotations.dismiss` takes.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AnnotationDismissIn {
    /// The open annotation.
    pub id: Uuid,
    /// Why the annotation does not apply.
    pub reason: String,
}

/// Create a timecoded annotation on a run stage.
#[crate::action(
    name = "annotations.create",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn annotations_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AnnotationCreateIn,
) -> Result<HandlerOutput<AnnotationOut>, ActionError> {
    let action = ctx.action;
    let body = input.body.trim();
    if body.is_empty() {
        return Err(invalid("body", "required", "must not be empty"));
    }
    let stage = run_stage_tx(&mut *tx, ctx.tenant, input.run_step_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such run stage"))?;
    if let Some(timecode) = input.timecode_ms {
        if timecode < 0 {
            return Err(invalid("timecode_ms", "range", "must not be negative"));
        }
        if !is_video_action(&stage.action) {
            return Err(invalid(
                "timecode_ms",
                "requires_video_stage",
                format!(
                    "the stage runs {}; a timecode is valid only on a video stage",
                    stage.action
                ),
            ));
        }
        let duration = probe_duration_seconds_tx(&mut *tx, ctx.tenant, stage.run_id)
            .await
            .map_err(|error| store_error(error, action))?;
        let Some(duration) = duration else {
            return Err(invalid(
                "timecode_ms",
                "requires_probe",
                "the run carries no successful media.probe_video result; the timecode cannot \
                 be validated against a duration",
            ));
        };
        let seconds = timecode as f64 / 1000.0;
        if seconds > duration {
            return Err(invalid(
                "timecode_ms",
                "out_of_range",
                format!("the timecode is {seconds:.3}s but the probed duration is {duration:.3}s"),
            ));
        }
    }
    let record = create_annotation_tx(
        &mut *tx,
        ctx.tenant,
        &NewAnnotation {
            run_id: stage.run_id,
            run_step_id: input.run_step_id,
            author_id: ctx.actor_id,
            body: body.to_owned(),
            timecode_ms: input.timecode_ms,
        },
    )
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(HandlerOutput::created(annotation_out(&record)))
}

/// List one stage's or one run's annotations.
#[crate::action(
    name = "annotations.list",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn annotations_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AnnotationListIn,
) -> Result<HandlerOutput<AnnotationListOut>, ActionError> {
    let action = ctx.action;
    let records = match (input.run_step_id, input.run_id) {
        (Some(run_step_id), None) => list_stage_annotations_tx(&mut *tx, ctx.tenant, run_step_id)
            .await
            .map_err(|error| store_error(error, action))?,
        (None, Some(run_id)) => list_run_annotations_tx(&mut *tx, ctx.tenant, run_id)
            .await
            .map_err(|error| store_error(error, action))?,
        _ => {
            return Err(invalid(
                "run_step_id",
                "one_of",
                "name exactly one of run_step_id or run_id",
            ));
        }
    };
    Ok(HandlerOutput::ok(AnnotationListOut {
        items: records.iter().map(annotation_out).collect(),
    }))
}

/// Edit an open annotation's body; only its author may.
#[crate::action(
    name = "annotations.update",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn annotations_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AnnotationUpdateIn,
) -> Result<HandlerOutput<AnnotationOut>, ActionError> {
    let action = ctx.action;
    let body = input.body.trim();
    if body.is_empty() {
        return Err(invalid("body", "required", "must not be empty"));
    }
    let record = get_annotation_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such annotation"))?;
    if record.author_id != ctx.actor_id {
        return Err(ActionError::new(
            409,
            "annotation_not_author",
            "only the annotation's author may edit it",
        ));
    }
    let record = update_annotation_body_tx(&mut *tx, ctx.tenant, input.id, ctx.actor_id, body)
        .await
        .map_err(|error| store_error(error, action))?;
    Ok(HandlerOutput::ok(annotation_out(&record)))
}

/// Apply an open annotation, recording what it was applied to.
#[crate::action(
    name = "annotations.apply",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn annotations_apply(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AnnotationApplyIn,
) -> Result<HandlerOutput<AnnotationOut>, ActionError> {
    let action = ctx.action;
    let resolution = input.resolution_ref.trim();
    if resolution.is_empty() {
        return Err(invalid("resolution_ref", "required", "must not be empty"));
    }
    let record = transition_annotation_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        "applied",
        Some(resolution),
        None,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(HandlerOutput::ok(annotation_out(&record)))
}

/// Dismiss an open annotation, recording why; a terminal annotation cannot be re-opened.
#[crate::action(
    name = "annotations.dismiss",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn annotations_dismiss(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AnnotationDismissIn,
) -> Result<HandlerOutput<AnnotationOut>, ActionError> {
    let action = ctx.action;
    let reason = input.reason.trim();
    if reason.is_empty() {
        return Err(invalid("reason", "required", "must not be empty"));
    }
    let record = transition_annotation_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        "dismissed",
        None,
        Some(reason),
    )
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(HandlerOutput::ok(annotation_out(&record)))
}
