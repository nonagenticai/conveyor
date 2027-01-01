#![forbid(unsafe_code)]
//! Conversation surface transport: the `surfaces.show` action and the live hydration seam
//! (plan §1 "Pointer, not snapshot", S2 2.2).
//!
//! `surfaces.show` lets the agent choose *which surface kind and which subject row* the canvas
//! should display — never markup. Its output is the deterministic pointer
//! [`SurfaceRef`](conveyor_domain::copilot::SurfaceRef) `{surface_id, kind, subject_kind,
//! subject_id}` derived by [`conveyor_store::surface::surface_id`]
//! (`"{kind}:{subject_kind}:{subject_id}"`). The turn runner records the last successful
//! `surfaces.show` of a turn as `TurnMeta.surface`; the document is **never stored on the turn**.
//!
//! [`hydrate_surface_tx`] is the one hydration entry point: it reads the live rows through
//! `conveyor_store::surface` readers (which also check the subject row still exists), maps them
//! to the pure emitters in [`crate::surface::emit`] and returns the validated `createSurface`
//! document (or `None` when the subject row is missing or the emitter drops an invalid
//! document). It lives here rather than in `conveyor_store` because the crate edge is one-way
//! (`conveyor-actions` depends on `conveyor-store`).

use conveyor_domain::TenantId;
use conveyor_domain::copilot::SurfaceRef;
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::{invalid, store_error};
use crate::invoke::{ActionError, HandlerCtx};
use crate::surface::SURFACE_KINDS;
use crate::surface::emit::{
    agent_roster, approval, definition, intake, meeting, outputs, progress, question,
};

/// `surfaces.show` input: the surface kind and the subject row it renders.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SurfaceShowIn {
    /// One of the eight surface kinds (`intake`, `question`, `definition`, `meeting`,
    /// `approval`, `outputs`, `progress`, `agent_roster`).
    pub kind: String,
    /// One of the seven subject kinds (`project`, `programme`, `portfolio`, `card`, `approval`,
    /// `meeting`, `project_request`).
    pub subject_kind: String,
    /// The subject row id; it must exist in the caller's tenant.
    pub subject_id: Uuid,
}

/// `surfaces.show` output: the pointer only. The document is hydrated by
/// `GET /api/copilot/conversations/{id}/surface`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SurfaceShowOut {
    /// `"{kind}:{subject_kind}:{subject_id}"`.
    pub surface_id: String,
    /// The surface kind.
    pub kind: String,
    /// The subject kind.
    pub subject_kind: String,
    /// The subject row id.
    pub subject_id: Uuid,
}

fn surface_error(error: store::surface::SurfaceStoreError, action: &str) -> ActionError {
    use store::surface::SurfaceStoreError as E;
    match error {
        E::Database(error) => store_error(error, action),
        other => {
            tracing::error!(%other, action, "surface store failure");
            ActionError::internal()
        }
    }
}

/// Show a conversation surface: validate the surface kind and subject vocabulary, check that the
/// subject row exists in the caller's tenant, and return the deterministic pointer.
#[crate::action(
    name = "surfaces.show",
    version = 1,
    kind = "internal",
    scopes = ["conversations:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn surfaces_show(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SurfaceShowIn,
) -> Result<SurfaceShowOut, ActionError> {
    let action = "surfaces.show";
    let kind = input.kind.trim();
    if !SURFACE_KINDS.contains(&kind) {
        return Err(invalid(
            "kind",
            "invalid_value",
            format!("kind must be one of {}", SURFACE_KINDS.join(", ")),
        ));
    }
    let subject_kind = input.subject_kind.trim();
    if !store::copilot::is_valid_subject_kind(subject_kind) {
        return Err(invalid(
            "subject_kind",
            "invalid_value",
            format!(
                "subject_kind must be one of {}",
                store::copilot::SUBJECT_KINDS.join(", ")
            ),
        ));
    }
    let exists =
        store::surface::subject_exists_tx(&mut *tx, ctx.tenant, subject_kind, input.subject_id)
            .await
            .map_err(|error| surface_error(error, action))?;
    if !exists {
        return Err(ActionError::new(
            404,
            "subject_not_found",
            format!(
                "no {subject_kind} {} exists in this tenant",
                input.subject_id
            ),
        ));
    }
    let pointer = store::surface::surface_ref(kind, subject_kind, input.subject_id)
        .ok_or_else(ActionError::internal)?;
    Ok(SurfaceShowOut {
        surface_id: pointer.surface_id,
        kind: pointer.kind,
        subject_kind: pointer.subject_kind,
        subject_id: pointer.subject_id,
    })
}

/// Re-emit the A2UI document for `surface_ref` from the live rows in the caller's tenant.
///
/// Returns `Ok(None)` when the subject row no longer exists or the emitter drops an invalid
/// document; callers map that to a `404`-shaped absence (the pointer is stale). No stored copy is
/// read: every call re-reads the subject's rows.
pub async fn hydrate_surface_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    surface_ref: &SurfaceRef,
) -> Result<Option<Value>, store::surface::SurfaceStoreError> {
    if !store::surface::subject_exists_tx(
        &mut *conn,
        tenant,
        &surface_ref.subject_kind,
        surface_ref.subject_id,
    )
    .await?
    {
        return Ok(None);
    }
    let id = surface_ref.surface_id.as_str();
    let document = match surface_ref.kind.as_str() {
        "intake" => {
            match store::surface::read_intake_tx(&mut *conn, tenant, surface_ref.subject_id).await?
            {
                Some(row) => intake::emit(
                    id,
                    &intake::IntakeInput {
                        objective: row.objective,
                        size_estimate: row.size_estimate,
                        complexity: row.complexity,
                        autonomy: row.autonomy,
                        outputs: row.outputs,
                        stage: row.stage,
                    },
                ),
                None => None,
            }
        }
        "question" => {
            match store::surface::read_question_tx(
                &mut *conn,
                tenant,
                &surface_ref.subject_kind,
                surface_ref.subject_id,
            )
            .await?
            {
                Some(row) => question::emit(
                    id,
                    &question::QuestionInput {
                        prompt: row.prompt,
                        context: row.context,
                        fields: row
                            .fields
                            .into_iter()
                            .map(|field| question::QuestionField {
                                key: field.key,
                                label: field.label,
                                placeholder: field.placeholder,
                                multiline: field.multiline,
                            })
                            .collect(),
                        approval_id: row.approval_id,
                    },
                ),
                None => None,
            }
        }
        "definition" => {
            match store::surface::read_definition_tx(
                &mut *conn,
                tenant,
                &surface_ref.subject_kind,
                surface_ref.subject_id,
            )
            .await?
            {
                Some(row) => definition::emit(
                    id,
                    &definition::DefinitionInput {
                        title: row.title,
                        summary: row.summary,
                        sections: row
                            .sections
                            .into_iter()
                            .map(|section| definition::DefinitionSection {
                                title: section.title,
                                body: section.body,
                            })
                            .collect(),
                        assets: row
                            .assets
                            .into_iter()
                            .map(|asset| definition::DefinitionAsset {
                                title: asset.title,
                                kind: asset.kind,
                                status: asset.status,
                                url: asset.url,
                            })
                            .collect(),
                        wbs_summary: row.wbs_summary,
                        outputs: row
                            .outputs
                            .into_iter()
                            .map(|output| definition::DefinitionOutput {
                                title: output.title,
                                note: output.note,
                            })
                            .collect(),
                        approval_id: row.approval_id,
                    },
                ),
                None => None,
            }
        }
        "meeting" => {
            match store::surface::read_meeting_tx(&mut *conn, tenant, surface_ref.subject_id)
                .await?
            {
                Some(row) => meeting::emit(
                    id,
                    &meeting::MeetingInput {
                        title: row.title,
                        status: row.status,
                        meeting_id: row.meeting_id,
                        agenda: row
                            .agenda
                            .into_iter()
                            .map(|item| meeting::AgendaItem {
                                title: item.title,
                                status: item.status,
                                resolution: item.resolution,
                            })
                            .collect(),
                        positions: row
                            .positions
                            .into_iter()
                            .map(|position| meeting::MeetingPosition {
                                attendee: position.attendee,
                                stance: position.stance,
                                note: position.note,
                            })
                            .collect(),
                    },
                ),
                None => None,
            }
        }
        "approval" => {
            match store::surface::read_approval_tx(&mut *conn, tenant, surface_ref.subject_id)
                .await?
            {
                Some(row) => approval::emit(
                    id,
                    &approval::ApprovalInput {
                        subject: row.subject,
                        kind: row.kind,
                        required_decision: row.required_decision,
                        detail: row.detail,
                        approval_id: row.approval_id,
                        refusal: row.refusal,
                    },
                ),
                None => None,
            }
        }
        "outputs" => {
            match store::surface::read_outputs_tx(
                &mut *conn,
                tenant,
                &surface_ref.subject_kind,
                surface_ref.subject_id,
            )
            .await?
            {
                Some(row) => outputs::emit(
                    id,
                    &outputs::OutputsInput {
                        title: row.title,
                        deliverables: row
                            .deliverables
                            .into_iter()
                            .map(|deliverable| outputs::Deliverable {
                                title: deliverable.title,
                                kind: deliverable.kind,
                                status: deliverable.status,
                                note: deliverable.note,
                                url: deliverable.url,
                            })
                            .collect(),
                    },
                ),
                None => None,
            }
        }
        "progress" => {
            match store::surface::read_progress_tx(
                &mut *conn,
                tenant,
                &surface_ref.subject_kind,
                surface_ref.subject_id,
            )
            .await?
            {
                Some(row) => progress::emit(
                    id,
                    &progress::ProgressInput {
                        title: row.title,
                        items: row
                            .items
                            .into_iter()
                            .map(|item| progress::ProgressItem {
                                title: item.title,
                                status: item.status,
                                detail: item.detail,
                            })
                            .collect(),
                        open_url: row.open_url,
                    },
                ),
                None => None,
            }
        }
        "agent_roster" => {
            let row = store::surface::read_agent_roster_tx(&mut *conn, tenant).await?;
            agent_roster::emit(
                id,
                &agent_roster::AgentRosterInput {
                    title: row.title,
                    positions: row
                        .positions
                        .into_iter()
                        .map(|position| agent_roster::RosterPosition {
                            position_id: position.position_id,
                            title: position.title,
                            job_key: position.job_key,
                            scope: position.scope,
                        })
                        .collect(),
                },
            )
        }
        _ => None,
    };
    Ok(document)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surface_input_schema_names_the_three_fields() {
        let schema = serde_json::to_value(schemars::schema_for!(SurfaceShowIn)).expect("schema");
        let properties = schema["properties"].as_object().expect("properties");
        for field in ["kind", "subject_kind", "subject_id"] {
            assert!(properties.contains_key(field), "missing {field}: {schema}");
        }
    }
}
