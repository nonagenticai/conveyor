//! R01 (#1941) — `blog.render`: the renderer as an action.
//!
//! `conveyor_blog::render::render` is pure: identical contract and draft produce identical bytes.
//! This action maps the workflow's `ArticleDraft` onto the renderer's `Draft`, renders the article,
//! and stores the HTML as a `text/html` / `blog-article` export document. Any renderer refusal is
//! surfaced as a `422` carrying the renderer's own stable code; nothing is written.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use conveyor_blog::render::{Beat, Draft, Question, RenderContract};
use conveyor_store::document::{NewDocument, create_document_tx};

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

/// `blog.render` input: the article contract and the authored draft.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RenderIn {
    /// The article contract (the manifest keys the renderer emits).
    pub contract: RenderContract,
    /// The one article draft: the seven beats and the question block.
    pub draft: conveyor_workflow::blog::ArticleDraft,
}

/// `blog.render` output.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct RenderOut {
    /// The rendered article HTML (byte-identical for identical input).
    pub html: String,
    /// The sha256 of the HTML.
    pub sha256: String,
    /// The stored document's id.
    pub document_id: String,
}

/// Render the contract and draft into the article HTML and store it as a document.
#[crate::action(
    name = "blog.render",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_render(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RenderIn,
) -> Result<HandlerOutput<RenderOut>, ActionError> {
    let draft = Draft {
        beats: input
            .draft
            .sections
            .into_iter()
            .map(|section| Beat {
                id: section.id,
                prose: section.text,
            })
            .collect(),
        questions: input
            .draft
            .questions
            .into_iter()
            .map(|pair| Question {
                question: pair.question,
                answer: pair.answer,
            })
            .collect(),
    };
    let html = conveyor_blog::render::render(&input.contract, &draft)
        .map_err(|error| ActionError::new(422, error.code(), error.message()))?;
    let sha256 = conveyor_blog::sha256_hex(html.as_bytes());
    let id = write_article(&mut *tx, &ctx, &input.contract.title, &html, &sha256).await?;
    Ok(HandlerOutput::created(RenderOut {
        html,
        sha256,
        document_id: id.to_string(),
    }))
}

/// Store the rendered article the way `write_dossier` stores a dossier: an `export` document that
/// is not publishable and carries no clock value.
async fn write_article(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    title: &str,
    html: &str,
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
            body: Some(html.to_owned()),
            external_ref: None,
            meta: json!({"content_type": "text/html", "format": "blog-article"}),
            publishable: false,
            category: None,
            unit: None,
            created_by: Some(ctx.actor_id),
            updated_by: Some(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "store the blog article document");
        ActionError::internal()
    })?;
    Ok(id)
}
