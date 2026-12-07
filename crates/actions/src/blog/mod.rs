//! The four `blog.dossier_*` builtin actions (B04).
//!
//! The model is `conveyor-blog` (pure: no I/O, no clock, no network). This module is the only
//! I/O: it reads a dossier from a tenant document or inline TOML, and it writes the merged /
//! sliced / exported dossier back as a tenant document with its sha256. Every action runs under
//! the caller's tenancy, so evidence never crosses tenants.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use conveyor_blog::export::{ExportClaim, ExportRows, export};
use conveyor_blog::merge::merge;
use conveyor_blog::model::{Artefact, Dossier, Meta, OpenQuestion, SourceClaim};
use conveyor_blog::slice::slice;
use conveyor_blog::validate::{ArticleCitations, ValidateInput, validate};
use conveyor_store::document::{NewDocument, create_document_tx, get_document_tx};

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

/// A dossier given either as an existing document or as inline TOML.
#[derive(Debug, Clone, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DossierRef {
    /// An existing document whose body is the dossier TOML.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<Uuid>,
    /// Inline dossier TOML, for a caller with no document yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub toml: Option<String>,
}

fn bad(code: &'static str, message: String) -> ActionError {
    ActionError::new(422, code, message)
}

async fn read_dossier(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    reference: &DossierRef,
) -> Result<Dossier, ActionError> {
    let text = match (&reference.toml, reference.document_id) {
        (Some(text), _) => text.clone(),
        (None, Some(id)) => {
            let document = get_document_tx(&mut *tx, ctx.tenant, id)
                .await
                .map_err(|error| {
                    tracing::error!(%error, "read the dossier document");
                    ActionError::internal()
                })?
                .ok_or_else(|| ActionError::resource_not_found("document"))?;
            document.body.ok_or_else(|| {
                bad(
                    "dossier_not_text",
                    format!("document {id} carries no text body, so it is not a dossier"),
                )
            })?
        }
        (None, None) => {
            return Err(bad(
                "dossier_missing",
                "pass document_id or inline toml".to_owned(),
            ));
        }
    };
    Dossier::parse_toml(&text).map_err(|error| bad("dossier_invalid_toml", error.to_string()))
}

async fn write_dossier(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    title: &str,
    toml: &str,
    sha256: &str,
) -> Result<Uuid, ActionError> {
    let id = Uuid::now_v7();
    create_document_tx(
        &mut *tx,
        ctx.tenant,
        &NewDocument {
            id,
            project_id: None,
            card_id: None,
            parent_document_id: None,
            kind: "export".to_owned(),
            title: title.to_owned(),
            status: "active".to_owned(),
            object_key: None,
            content_hash: Some(sha256.to_owned()),
            body: Some(toml.to_owned()),
            external_ref: None,
            meta: json!({"content_type": "text/plain", "format": "blog-dossier"}),
            publishable: false,
            category: None,
            unit: None,
            created_by: Some(ctx.actor_id),
            updated_by: Some(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "store the blog dossier document");
        ActionError::internal()
    })?;
    Ok(id)
}

/// `blog.dossier_merge` input.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DossierMergeIn {
    /// The evidence documents, in the author's order. The first occurrence wins.
    pub documents: Vec<DossierRef>,
    /// The title of the stored merged dossier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// One conflict, as the action returns it.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ConflictOut {
    /// The stable id of the claim the dossier kept.
    pub stable_id: String,
    /// The field that disagrees.
    pub field: String,
    /// The kept value, then the refused value(s).
    pub values: Vec<String>,
}

/// Merge counts.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct StatsOut {
    /// Sources.
    pub sources: usize,
    /// Claims.
    pub claims: usize,
    /// Artefacts.
    pub artefacts: usize,
    /// Open questions.
    pub open_questions: usize,
    /// Rows dropped as duplicates or conflicts.
    pub dropped: usize,
}

/// `blog.dossier_merge` output.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct DossierOut {
    /// The stored document id.
    pub document_id: String,
    /// The sha256 of the canonical bytes.
    pub sha256: String,
    /// The canonical TOML.
    pub toml: String,
}

/// `blog.dossier_merge` output, with what it dropped and what disagrees.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct DossierMergeOut {
    /// The stored document.
    pub dossier: DossierOut,
    /// Same key, different claim text.
    pub conflicts: Vec<ConflictOut>,
    /// Counts.
    pub stats: StatsOut,
}

/// Merge evidence documents into one canonical dossier and store it.
#[crate::action(
    name = "blog.dossier_merge",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_dossier_merge(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DossierMergeIn,
) -> Result<HandlerOutput<DossierMergeOut>, ActionError> {
    let mut dossiers = Vec::with_capacity(input.documents.len());
    for reference in &input.documents {
        dossiers.push(read_dossier(&mut *tx, &ctx, reference).await?);
    }
    let merged = merge(&dossiers);
    let toml = merged
        .dossier
        .to_toml()
        .map_err(|error| bad("dossier_render_failed", error.to_string()))?;
    let sha256 = conveyor_blog::sha256_hex(toml.as_bytes());
    let title = input
        .title
        .unwrap_or_else(|| format!("dossier {}", merged.dossier.meta.slug));
    let id = write_dossier(&mut *tx, &ctx, &title, &toml, &sha256).await?;
    Ok(HandlerOutput::created(DossierMergeOut {
        dossier: DossierOut {
            document_id: id.to_string(),
            sha256,
            toml,
        },
        conflicts: merged
            .conflicts
            .into_iter()
            .map(|conflict| ConflictOut {
                stable_id: conflict.stable_id,
                field: conflict.field,
                values: conflict.values,
            })
            .collect(),
        stats: StatsOut {
            sources: merged.stats.sources,
            claims: merged.stats.claims,
            artefacts: merged.stats.artefacts,
            open_questions: merged.stats.open_questions,
            dropped: merged.stats.dropped,
        },
    }))
}

/// `blog.dossier_validate` input.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DossierValidateIn {
    /// The dossier.
    pub dossier: DossierRef,
    /// The ids `sources.toml` declares, when the caller has them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sources_registry: Option<Vec<String>>,
    /// Source ids the article cites.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub citations: Option<Vec<String>>,
    /// Source ids the article's front matter declares.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declared_sources: Option<Vec<String>>,
}

/// `blog.dossier_validate` output.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct DossierValidateOut {
    /// True only when there are no errors.
    pub ok: bool,
    /// One entry per violation.
    pub errors: Value,
    /// Non-fatal observations.
    pub warnings: Vec<String>,
    /// The declared/cited/claimed relation.
    pub coverage: Value,
}

/// Validate a dossier; returns a verdict and never writes.
#[crate::action(
    name = "blog.dossier_validate",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_dossier_validate(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DossierValidateIn,
) -> Result<HandlerOutput<DossierValidateOut>, ActionError> {
    let dossier = read_dossier(&mut *tx, &ctx, &input.dossier).await?;
    let article = if input.citations.is_some() || input.declared_sources.is_some() {
        Some(ArticleCitations {
            citations: input.citations.unwrap_or_default(),
            declared_sources: input.declared_sources.unwrap_or_default(),
        })
    } else {
        None
    };
    let out = validate(&ValidateInput {
        dossier: &dossier,
        sources_registry: input.sources_registry.as_deref(),
        article,
    });
    Ok(HandlerOutput::ok(DossierValidateOut {
        ok: out.ok,
        errors: serde_json::to_value(&out.errors).unwrap_or(Value::Null),
        warnings: out.warnings,
        coverage: serde_json::to_value(&out.coverage).unwrap_or(Value::Null),
    }))
}

/// `blog.dossier_slice` input.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DossierSliceIn {
    /// The merged dossier (it must carry stable ids).
    pub dossier: DossierRef,
    /// The stable ids this step needs.
    pub claim_ids: Vec<String>,
    /// The beat the slice is for; `frontier` carries the open questions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub beat: Option<String>,
    /// The title of the stored slice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// `blog.dossier_slice` output.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct DossierSliceOut {
    /// The stored slice document.
    pub dossier: DossierOut,
    /// The stable ids it carries.
    pub claim_ids: Vec<String>,
}

/// Return the minimal evidence a step needs, and store it as its own document.
#[crate::action(
    name = "blog.dossier_slice",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_dossier_slice(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DossierSliceIn,
) -> Result<HandlerOutput<DossierSliceOut>, ActionError> {
    let dossier = read_dossier(&mut *tx, &ctx, &input.dossier).await?;
    let out =
        slice(&dossier, &input.claim_ids, input.beat.as_deref()).map_err(|error| match error {
            conveyor_blog::slice::SliceError::CoversWholeDossier => {
                bad("slice_covers_whole_dossier", error.to_string())
            }
            conveyor_blog::slice::SliceError::Unknown(id) => bad("slice_unknown_claim", id),
        })?;
    let toml = out
        .dossier
        .to_toml()
        .map_err(|error| bad("dossier_render_failed", error.to_string()))?;
    let sha256 = conveyor_blog::sha256_hex(toml.as_bytes());
    let title = input
        .title
        .unwrap_or_else(|| format!("dossier slice {}", out.dossier.meta.slug));
    let id = write_dossier(&mut *tx, &ctx, &title, &toml, &sha256).await?;
    Ok(HandlerOutput::created(DossierSliceOut {
        dossier: DossierOut {
            document_id: id.to_string(),
            sha256,
            toml,
        },
        claim_ids: out.claim_ids,
    }))
}

/// `blog.dossier_export` input.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DossierExportIn {
    /// The article's identity.
    pub meta: Meta,
    /// The claim rows, each with its source id.
    pub claims: Vec<ExportClaimIn>,
    /// The artefact rows.
    #[serde(default)]
    pub artefacts: Vec<Artefact>,
    /// The open-question rows.
    #[serde(default)]
    pub open_questions: Vec<OpenQuestion>,
    /// The title of the stored export.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// One claim row with its source id.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExportClaimIn {
    /// The source the claim belongs to.
    pub source_id: String,
    /// The claim.
    pub claim: SourceClaim,
}

/// Export typed rows as the site's dossier TOML and store it.
#[crate::action(
    name = "blog.dossier_export",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_dossier_export(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DossierExportIn,
) -> Result<HandlerOutput<DossierOut>, ActionError> {
    let rows = ExportRows {
        meta: input.meta,
        claims: input
            .claims
            .into_iter()
            .map(|row| ExportClaim {
                source_id: row.source_id,
                claim: row.claim,
            })
            .collect(),
        artefacts: input.artefacts,
        open_questions: input.open_questions,
    };
    let toml = export(&rows).map_err(|error| bad("dossier_render_failed", error.to_string()))?;
    let sha256 = conveyor_blog::sha256_hex(toml.as_bytes());
    let title = input
        .title
        .unwrap_or_else(|| format!("dossier export {}", rows.meta.slug));
    let id = write_dossier(&mut *tx, &ctx, &title, &toml, &sha256).await?;
    Ok(HandlerOutput::created(DossierOut {
        document_id: id.to_string(),
        sha256,
        toml,
    }))
}
