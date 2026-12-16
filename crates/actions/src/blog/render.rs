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

use conveyor_blog::render::{Beat, Draft, Question, RenderContract, SplicedFigure};
use conveyor_store::document::{NewDocument, create_document_tx};

use crate::documents::actions::fetch_bytes;
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

/// One committed figure the action splices, as stored content rather than a repository path.
///
/// The action never reads the target repository: the committed render snippet's bytes are the
/// `document_id`'s bytes, and the figure's beat is named here. The source/render *paths* and the
/// kind are the typed figure plan's concern (`conveyor_blog::figure`); `blog.publish` owns whether
/// those paths exist in the base tree.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FigureIn {
    /// The stable id the prose refers to with `{{figure:<id>}}`.
    pub id: String,
    /// The beat id the figure is assigned to; its marker must sit in this beat.
    pub beat: String,
    /// The figure's alternative text, escaped on insertion.
    pub alt: String,
    /// The document holding the committed render snippet's UTF-8 bytes.
    pub document_id: Uuid,
}

/// `blog.render` input: the article contract and the authored draft.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RenderIn {
    /// The article contract (the manifest keys the renderer emits).
    pub contract: RenderContract,
    /// The one article draft: the seven beats and the question block. An `ArticleDraft` object, or
    /// the model's JSON text for it (the production `{{nodes.synthesise.output.output}}` string).
    /// [`super::parse_object_or_text`] accepts both.
    pub draft: serde_json::Value,
    /// The figures to splice, each carrying its committed render as stored document bytes.
    #[serde(default)]
    pub figures: Vec<FigureIn>,
}

/// `blog.render` output.
///
/// The HTML and its stored document are the rendered article; `sections`, `questions` and `body`
/// carry the authored draft forward so a parent process can seed the review child's inputs
/// without a second database read (the authoring child's hand-off to `blog.review`).
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct RenderOut {
    /// The rendered article HTML (byte-identical for identical input).
    pub html: String,
    /// The sha256 of the HTML.
    pub sha256: String,
    /// The stored document's id.
    pub document_id: String,
    /// The seven authored beats as the review graph's `ArticleSections` (`order` and `beats`).
    pub sections: conveyor_blog::ArticleSections,
    /// The authored closing Q&A pairs.
    pub questions: Vec<conveyor_workflow::blog::QaPair>,
    /// The authored article body text: the seven beats joined for the review's claim map.
    pub body: String,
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
    let draft_in: conveyor_workflow::blog::ArticleDraft =
        super::parse_object_or_text(&input.draft, "draft")?;
    let sections = conveyor_blog::ArticleSections {
        order: draft_in
            .sections
            .iter()
            .map(|section| section.id.clone())
            .collect(),
        beats: draft_in
            .sections
            .iter()
            .map(|section| (section.id.clone(), section.text.clone()))
            .collect(),
    };
    let body = draft_in
        .sections
        .iter()
        .map(|section| section.text.as_str())
        .collect::<Vec<_>>()
        .join("\n\n");
    let questions = draft_in.questions.clone();
    let draft = Draft {
        beats: draft_in
            .sections
            .into_iter()
            .map(|section| Beat {
                id: section.id,
                prose: section.text,
            })
            .collect(),
        questions: draft_in
            .questions
            .into_iter()
            .map(|pair| Question {
                question: pair.question,
                answer: pair.answer,
            })
            .collect(),
    };
    // Load each figure's committed render snippet from the document store. The action does not
    // read the repository; the snippet reaches the renderer as these stored bytes.
    let mut figures = Vec::with_capacity(input.figures.len());
    for figure in &input.figures {
        let loaded = fetch_bytes(&mut *tx, ctx.tenant, figure.document_id, "blog.render")
            .await
            .map_err(|error| {
                if error.status == 404 {
                    ActionError::new(
                        422,
                        "figure_document_missing",
                        format!(
                            "figure '{}' names document {}, which is not a readable document",
                            figure.id, figure.document_id
                        ),
                    )
                } else {
                    error
                }
            })?;
        let markup = String::from_utf8(loaded.bytes).map_err(|_| {
            ActionError::new(
                422,
                "figure_document_not_text",
                format!(
                    "figure '{}' names document {}, whose bytes are not UTF-8 text",
                    figure.id, figure.document_id
                ),
            )
        })?;
        figures.push(SplicedFigure {
            id: figure.id.clone(),
            beat: figure.beat.clone(),
            alt: figure.alt.clone(),
            markup,
        });
    }
    let html = conveyor_blog::render::render_with_figures(&input.contract, &draft, &figures)
        .map_err(|error| ActionError::new(422, error.code(), error.message()))?;
    let sha256 = conveyor_blog::sha256_hex(html.as_bytes());
    let id = write_article(&mut *tx, &ctx, &input.contract.title, &html, &sha256).await?;
    Ok(HandlerOutput::created(RenderOut {
        html,
        sha256,
        document_id: id.to_string(),
        sections,
        questions,
        body,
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
            // A workflow child's service actor is nil and has no `app_user` row; record no
            // author rather than a foreign id (the documents actions' convention).
            created_by: (!ctx.actor_id.is_nil()).then_some(ctx.actor_id),
            updated_by: (!ctx.actor_id.is_nil()).then_some(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "store the blog article document");
        ActionError::internal()
    })?;
    Ok(id)
}
