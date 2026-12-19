#![forbid(unsafe_code)]
//! `produce.scene_plan` — turn one scene list into validated scene and action manifests, runnable
//! or specification-only Gherkin features, a readiness matrix and derived status counts (#2746).
//!
//! The pure half lives in `conveyor-produce::scene_plan`: it validates the plan against the
//! runner's closed step and selector grammar, renders every document deterministically and
//! refuses a supplied summary that disagrees with the derived counts. This module owns only the
//! wire input and output, the status-count conversion and the tenant document writes through the
//! documents surface's one writer (`create_from_bytes`).
//!
//! Every generated document is stored as an active tenant `export` with the `evidence` category.
//! The documents carry no clock, no random id and no map-order dependence, so the same input
//! produces byte-identical bytes and content hashes across runs.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use conveyor_produce::scene_plan as pure;

use crate::documents::actions::{NewBytesDocument, create_from_bytes};
use crate::{ActionError, FieldError, HandlerCtx};

/// The action's name, as the registry spells it.
pub const ACTION: &str = "produce.scene_plan";

/// One film's input: persona, role, title, duration budget and scenes.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FilmIn {
    /// The persona this film demonstrates; unique across the plan and used in document names.
    pub persona: String,
    /// The role the persona plays.
    pub role: String,
    /// The film's title (the rendered `Feature:` name).
    pub title: String,
    /// The film's duration budget in seconds; the scenes must sum to exactly this.
    pub target_seconds: u32,
    /// The scenes in film order.
    pub scenes: Vec<SceneIn>,
}

/// One scene of a film.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SceneIn {
    /// The scene's stable id; unique within the film.
    pub id: String,
    /// The scene's target duration in seconds.
    pub target_seconds: u32,
    /// The scene's page URL (`http://`, `https://` or `file://`), with optional `{{variable}}`
    /// placeholders.
    pub url: String,
    /// The capability the scene exercises (the readiness matrix's capability column).
    pub capability: String,
    /// The action lines in order, without a Gherkin keyword; each must be in the runner's closed
    /// step vocabulary. Text may carry `{{variable}}` placeholders.
    pub actions: Vec<String>,
    /// References to entries in the selector corpus.
    #[serde(default)]
    pub selectors: Vec<String>,
    /// The intended state after the actions; rendered as a trailing `I expect to see` assertion.
    #[serde(default)]
    pub expected_state: String,
    /// `gherkin_ready | gherkin_ready_dynamic | system | manual_only | blocked_today`.
    pub status: String,
    /// The shared browser session key; runnable scenes with the same key share one `Scenario`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    /// The earlier scene in the same session this scene continues (a single-scenario continuation).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub depends_on: Option<String>,
    /// The declared blocking gap id; required for every non-ready scene.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocking_gap: Option<String>,
}

/// One entry of the selector corpus.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SelectorIn {
    /// The corpus reference id a scene names.
    pub id: String,
    /// The selector as the runner's one-selector-form grammar accepts it.
    pub selector: String,
    /// `proven | pending`.
    pub status: String,
    /// The capability the selector belongs to, when named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capability: Option<String>,
}

/// One declared blocking gap.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GapIn {
    /// The gap id scenes reference.
    pub id: String,
    /// What blocks the gap today.
    pub description: String,
}

/// A supplied status summary row, checked against the derived counts.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CountsIn {
    #[serde(default)]
    pub gherkin_ready: u32,
    #[serde(default)]
    pub gherkin_ready_dynamic: u32,
    #[serde(default)]
    pub system: u32,
    #[serde(default)]
    pub manual_only: u32,
    #[serde(default)]
    pub blocked_today: u32,
}

/// One film's supplied summary counts.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FilmSummaryIn {
    /// The film persona the counts claim to describe.
    pub persona: String,
    /// The claimed counts; any disagreement with the derived counts is refused by name.
    pub counts: CountsIn,
}

/// What the caller supplies to `produce.scene_plan`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScenePlanIn {
    /// The films, each with its scenes.
    pub films: Vec<FilmIn>,
    /// The selector corpus the scenes reference.
    #[serde(default)]
    pub selectors: Vec<SelectorIn>,
    /// The declared blocking gaps the scenes name.
    #[serde(default)]
    pub gaps: Vec<GapIn>,
    /// Values for `{{name}}` placeholders in scene text; a missing value is refused by name.
    #[serde(default)]
    pub variables: BTreeMap<String, String>,
    /// Optional status counts that must agree with the derived source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<Vec<FilmSummaryIn>>,
    /// The project the emitted documents attach to, when named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<Uuid>,
}

/// One film's timing check.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TimingOut {
    pub persona: String,
    pub target_seconds: u32,
    pub scenes_seconds: u64,
    pub matches: bool,
}

/// Per-status counts as the wire sees them.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StatusCountsOut {
    pub gherkin_ready: u32,
    pub gherkin_ready_dynamic: u32,
    pub system: u32,
    pub manual_only: u32,
    pub blocked_today: u32,
}

/// Selector corpus counts as the wire sees them.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SelectorCountsOut {
    pub proven: u32,
    pub pending: u32,
}

/// One film's derived counts.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FilmCountsOut {
    pub persona: String,
    pub counts: StatusCountsOut,
    pub selectors: SelectorCountsOut,
}

/// One stored document, with its content hash.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScenePlanDocumentOut {
    /// `scenes | action | feature | readiness`.
    pub role: String,
    /// The film persona for action and feature documents; null for the shared documents.
    pub persona: Option<String>,
    /// `scenes_json | action_manifest | runnable_feature | pending_specification | readiness_json`.
    pub format: String,
    /// The stored document title.
    pub title: String,
    /// The declared MIME type.
    pub content_type: String,
    /// The stored document id.
    pub document_id: Uuid,
    /// The sha256 of the stored bytes, lowercase hex.
    pub content_hash: String,
    /// The byte length of the stored document.
    pub size_bytes: u64,
}

/// What `produce.scene_plan` returns.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScenePlanOut {
    pub timing: Vec<TimingOut>,
    pub counts: Vec<FilmCountsOut>,
    pub documents: Vec<ScenePlanDocumentOut>,
}

impl From<ScenePlanIn> for pure::Plan {
    fn from(input: ScenePlanIn) -> Self {
        Self {
            films: input
                .films
                .into_iter()
                .map(|film| pure::Film {
                    persona: film.persona,
                    role: film.role,
                    title: film.title,
                    target_seconds: film.target_seconds,
                    scenes: film
                        .scenes
                        .into_iter()
                        .map(|scene| pure::Scene {
                            id: scene.id,
                            target_seconds: scene.target_seconds,
                            url: scene.url,
                            capability: scene.capability,
                            actions: scene.actions,
                            selectors: scene.selectors,
                            expected_state: scene.expected_state,
                            status: scene.status,
                            session: scene.session,
                            depends_on: scene.depends_on,
                            blocking_gap: scene.blocking_gap,
                        })
                        .collect(),
                })
                .collect(),
            selectors: input
                .selectors
                .into_iter()
                .map(|selector| pure::SelectorDef {
                    id: selector.id,
                    selector: selector.selector,
                    status: selector.status,
                    capability: selector.capability,
                })
                .collect(),
            gaps: input
                .gaps
                .into_iter()
                .map(|gap| pure::Gap {
                    id: gap.id,
                    description: gap.description,
                })
                .collect(),
            variables: input.variables,
            summary: input.summary.map(|rows| {
                rows.into_iter()
                    .map(|row| pure::FilmSummary {
                        persona: row.persona,
                        counts: pure::Counts {
                            gherkin_ready: row.counts.gherkin_ready,
                            gherkin_ready_dynamic: row.counts.gherkin_ready_dynamic,
                            system: row.counts.system,
                            manual_only: row.counts.manual_only,
                            blocked_today: row.counts.blocked_today,
                        },
                    })
                    .collect()
            }),
        }
    }
}

fn counts_out(counts: pure::Counts) -> StatusCountsOut {
    StatusCountsOut {
        gherkin_ready: counts.gherkin_ready,
        gherkin_ready_dynamic: counts.gherkin_ready_dynamic,
        system: counts.system,
        manual_only: counts.manual_only,
        blocked_today: counts.blocked_today,
    }
}

#[crate::action(
    name = "produce.scene_plan",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = true,
    timeout_ms = 30_000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn produce_scene_plan(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ScenePlanIn,
) -> Result<ScenePlanOut, ActionError> {
    let project_id = input.project_id;
    let plan: pure::Plan = input.into();
    let generated = pure::generate(&plan).map_err(|errors| {
        ActionError::invalid_input(
            errors
                .into_iter()
                .map(|error| FieldError {
                    field: error.field,
                    code: error.code.to_owned(),
                    detail: error.detail,
                })
                .collect(),
        )
    })?;

    let mut documents = Vec::with_capacity(generated.documents.len());
    for document in &generated.documents {
        let content_hash = crate::spec::sha256_hex(&document.bytes);
        let size_bytes = document.bytes.len() as u64;
        let (created, _version) = create_from_bytes(
            &mut *tx,
            &ctx.call(),
            NewBytesDocument {
                action: ACTION,
                title: &document.title,
                content_type: document.content_type,
                kind: "export",
                project_id,
                card_id: None,
                parent_document_id: None,
                category: Some("evidence".to_owned()),
                unit: None,
                meta: Some(serde_json::json!({
                    "role": document.role,
                    "format": document.format,
                    "persona": document.persona,
                })),
            },
            document.bytes.clone(),
        )
        .await?;
        let document_id = Uuid::parse_str(&created.id).map_err(|_| ActionError::internal())?;
        documents.push(ScenePlanDocumentOut {
            role: document.role.to_owned(),
            persona: document.persona.clone(),
            format: document.format.to_owned(),
            title: document.title.clone(),
            content_type: document.content_type.to_owned(),
            document_id,
            content_hash,
            size_bytes,
        });
    }

    Ok(ScenePlanOut {
        timing: generated
            .timing
            .into_iter()
            .map(|entry| TimingOut {
                persona: entry.persona,
                target_seconds: entry.target_seconds,
                scenes_seconds: entry.scenes_seconds,
                matches: entry.matches,
            })
            .collect(),
        counts: generated
            .counts
            .into_iter()
            .map(|entry| FilmCountsOut {
                persona: entry.persona,
                counts: counts_out(entry.counts),
                selectors: SelectorCountsOut {
                    proven: entry.proven_selectors,
                    pending: entry.pending_selectors,
                },
            })
            .collect(),
        documents,
    })
}
