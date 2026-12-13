#![forbid(unsafe_code)]
//! Per-panel authoring: one panel rewritten under its lock, one generated image (#2433 P2).
//!
//! **Rewrite.** `storyboards.panel_rewrite` replaces one panel's authored direction under a
//! compare-and-swap on that panel's `lock_version`; a stale lock refuses the call and changes
//! nothing, and only the addressed panel moves.
//!
//! **Image.** `storyboards.panel_image` composes the estate's one image provider transport
//! (`studio::providers::generate_image`, the same client `media.generate_image` declares) —
//! there is no second provider client — stores the PNG through the one byte writer, and records
//! the panel image with the producing job id. The stale-lock comparison happens **before** the
//! render, so a client working from a stale board is told so before anything is spent.

use conveyor_store as store;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::documents::actions::{NewBytesDocument, create_from_bytes};
use crate::integrations::imagegen::{GenerateImageIn, ImageSize};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;
use crate::storyboard::{board_view, etag_of, invalid, storyboard_error, view_json};

/// `storyboards.panel_rewrite` input.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PanelRewriteIn {
    /// The draft board.
    pub id: Uuid,
    /// The panel to rewrite.
    pub panel_id: Uuid,
    /// The direction the panel is rewritten to.
    pub instruction: String,
    /// The panel lock version the caller read.
    pub lock_version: i64,
}

/// `storyboards.panel_image` input.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PanelImageIn {
    /// The draft board.
    pub id: Uuid,
    /// The panel the image belongs to.
    pub panel_id: Uuid,
    /// The prompt; absent composes one from the panel's shot description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    /// The canvas, one of `512x512`, `768x768` or `1024x1024`.
    ///
    /// A plain string rather than the enum: a derived `Option<ImageSize>` schema renders an
    /// anyOf `$ref` that the input validator does not constrain, so an unusable size would reach
    /// the render. The three served sizes are checked here, before the render is spent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<String>,
    /// A fixed seed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    /// Denoising steps.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steps: Option<u32>,
    /// The panel lock version the caller read: compared before the render is spent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lock_version: Option<i64>,
}

/// Rewrite one panel under its lock version.
#[crate::action(
    name = "storyboards.panel_rewrite",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn storyboards_panel_rewrite(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PanelRewriteIn,
) -> Result<HandlerOutput<super::BoardView>, ActionError> {
    let instruction = input.instruction.trim();
    if instruction.is_empty() {
        return Err(invalid("instruction", "required", "must not be empty"));
    }
    if instruction.chars().count() > 2000 {
        return Err(invalid(
            "instruction",
            "too_long",
            "must be at most 2000 characters",
        ));
    }
    match store::storyboard::rewrite_panel_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        input.panel_id,
        instruction,
        input.lock_version,
    )
    .await
    {
        Ok(_) => {}
        Err(store::storyboard::StoryboardStoreError::VersionMismatch { current }) => {
            let view = store::storyboard::get_version_tx(&mut *tx, ctx.tenant, input.id)
                .await
                .map_err(|error| storyboard_error(error, "storyboards.panel_rewrite"))?
                .ok_or_else(super::not_found)?;
            return Err(ActionError::precondition_slug_with(
                "storyboard.version_mismatch",
                view_json(&board_view(&view)),
                format!("the panel moved to lock version {current} before this call"),
            ));
        }
        Err(other) => return Err(storyboard_error(other, "storyboards.panel_rewrite")),
    }
    let view = store::storyboard::get_version_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| storyboard_error(error, "storyboards.panel_rewrite"))?
        .ok_or_else(super::not_found)?;
    store::storyboard::record_event_tx(
        &mut *tx,
        ctx.tenant,
        &view.storyboard,
        "panel",
        input.panel_id,
        "rewritten",
        &ctx.actor_id.to_string(),
        &serde_json::json!({"instruction": instruction}),
    )
    .await
    .map_err(|error| storyboard_error(error, "storyboards.panel_rewrite"))?;
    Ok(HandlerOutput::ok(board_view(&view)).with_etag(etag_of(view.storyboard.lock_version)))
}

/// Generate one panel's image and attach it.
#[crate::action(
    name = "storyboards.panel_image",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = true,
    timeout_ms = 1_200_000,
    effect = "spend",
    confirm = "none",
    tenancy = "tenant"
)]
async fn storyboards_panel_image(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PanelImageIn,
) -> Result<HandlerOutput<super::BoardView>, ActionError> {
    let action = "storyboards.panel_image";
    // Read the board first: status and the panel's lock are checked BEFORE a render is spent,
    // and the panel's own direction seeds the prompt when the caller supplied none.
    let view = store::storyboard::get_version_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| storyboard_error(error, action))?
        .ok_or_else(super::not_found)?;
    if view.storyboard.status != "draft" {
        return Err(storyboard_error(
            store::storyboard::StoryboardStoreError::NotDraft(view.storyboard.status.clone()),
            action,
        ));
    }
    let panel = view
        .scenes
        .iter()
        .flat_map(|scene| &scene.panels)
        .find(|panel| panel.panel.id == input.panel_id)
        .ok_or_else(|| {
            ActionError::new(
                404,
                "storyboard.panel_not_found",
                "the panel does not exist on this storyboard",
            )
        })?;
    if let Some(expected) = input.lock_version
        && expected != panel.panel.lock_version
    {
        return Err(ActionError::precondition_slug_with(
            "storyboard.version_mismatch",
            view_json(&board_view(&view)),
            format!(
                "the panel moved to lock version {} before this call",
                panel.panel.lock_version
            ),
        ));
    }
    let prompt = match input.prompt.as_deref() {
        Some(prompt) if !prompt.trim().is_empty() => prompt.trim().to_owned(),
        Some(_) => return Err(invalid("prompt", "required", "must not be empty")),
        None if !panel.panel.action_description.trim().is_empty() => {
            panel.panel.action_description.trim().to_owned()
        }
        None => {
            return Err(invalid(
                "prompt",
                "required",
                "the panel carries no shot description; supply a prompt",
            ));
        }
    };
    let size = match input.size.as_deref() {
        None => None,
        Some("512x512") => Some(ImageSize::S512),
        Some("768x768") => Some(ImageSize::S768),
        Some("1024x1024") => Some(ImageSize::S1024),
        Some(_) => {
            return Err(invalid(
                "size",
                "invalid_value",
                "must be one of 512x512, 768x768, 1024x1024",
            ));
        }
    };
    let generated = crate::studio::providers::generate_image(
        &mut *tx,
        &ctx,
        action,
        GenerateImageIn {
            prompt: prompt.clone(),
            size,
            seed: input.seed,
            steps: input.steps,
        },
    )
    .await?;
    let title = if panel.panel.shot_number.trim().is_empty() {
        format!("Storyboard panel {}", panel.panel.id)
    } else {
        format!("Storyboard shot {}", panel.panel.shot_number.trim())
    };
    let (document, _version) = create_from_bytes(
        &mut *tx,
        &ctx.call(),
        NewBytesDocument {
            action,
            title: &title,
            content_type: generated.content_type,
            kind: "document",
            project_id: view.storyboard.project_id,
            parent_document_id: None,
            category: Some("storyboard".to_owned()),
            unit: None,
            meta: Some(serde_json::json!({"storyboard_panel": input.panel_id})),
        },
        generated.bytes,
    )
    .await?;
    let document_id = Uuid::parse_str(&document.id).map_err(|_| ActionError::internal())?;
    let job_id = Uuid::now_v7();
    store::storyboard::attach_panel_image_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        input.panel_id,
        job_id,
        Some(document_id),
        &prompt,
        generated.content_type,
        &ctx.actor_id.to_string(),
    )
    .await
    .map_err(|error| storyboard_error(error, action))?;
    let updated = store::storyboard::get_version_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| storyboard_error(error, action))?
        .ok_or_else(super::not_found)?;
    store::storyboard::record_event_tx(
        &mut *tx,
        ctx.tenant,
        &updated.storyboard,
        "panel",
        input.panel_id,
        "image_attached",
        &ctx.actor_id.to_string(),
        &serde_json::json!({"job_id": job_id.to_string(), "document_id": document.id.to_string()}),
    )
    .await
    .map_err(|error| storyboard_error(error, action))?;
    Ok(HandlerOutput::ok(board_view(&updated)).with_etag(etag_of(updated.storyboard.lock_version)))
}
