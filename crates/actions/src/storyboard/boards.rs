#![forbid(unsafe_code)]
//! `storyboards.create` · `.list` · `.get` · `.update` · `.reorder` · `.approve` · `.restore`.
//!
//! The version family is the model (migration `0152`): `create` is the only way a version appears
//! and it always produces a **draft**; `update` edits a draft only and replaces its whole row-set;
//! `approve` stamps one panel, or finalizes a draft whose panels are all approved, superseding the
//! key's previous approved version; `restore` copies an older row-set into a new draft.
//!
//! Preconditions follow `CONTRACT §3`: an edit (`update`) requires `If-Match`, answered with `412`
//! when absent and `409` carrying the current representation when stale. A reorder carries a
//! per-panel `(id, lock_version)` pair and refuses the whole move on one stale lock.

use conveyor_store as store;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::board::require_precondition_with;
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;
use crate::storyboard::{
    asset_inputs, board_view, etag_of, invalid, live_board_out, not_found, scene_inputs,
    storyboard_error, verbatim_value, version_of, view_json,
};
use crate::views::Page;

use store::storyboard::StoryboardStoreError as E;

/// Create `version 1` of a key as a draft, with its scenes, panels and declared assets.
#[crate::action(
    name = "storyboards.create",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn storyboards_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: super::StoryboardCreateIn,
) -> Result<HandlerOutput<super::BoardView>, ActionError> {
    let key = input.key.trim();
    if key.is_empty() {
        return Err(invalid("key", "required", "must not be empty"));
    }
    let title = input.title.trim();
    if title.is_empty() {
        return Err(invalid("title", "required", "must not be empty"));
    }
    let scenes = scene_inputs(&input.scenes)?;
    let assets = asset_inputs(&input.assets)?;
    let record = store::storyboard::create_draft_tx(
        &mut *tx,
        ctx.tenant,
        &store::storyboard::NewStoryboard {
            key: key.to_owned(),
            title: title.to_owned(),
            project_id: input.project_id,
            verbatim_items: verbatim_value(&input.verbatim_items),
            created_by: ctx.actor_id.to_string(),
            scenes,
            assets,
        },
    )
    .await
    .map_err(|error| storyboard_error(error, "storyboards.create"))?;

    let view = store::storyboard::get_version_tx(&mut *tx, ctx.tenant, record.id)
        .await
        .map_err(|error| storyboard_error(error, "storyboards.create"))?
        .ok_or_else(not_found)?;
    store::storyboard::record_view_events_tx(
        &mut *tx,
        ctx.tenant,
        &view,
        "created",
        &ctx.actor_id.to_string(),
        &serde_json::json!({"source": "storyboards.create"}),
    )
    .await
    .map_err(|error| storyboard_error(error, "storyboards.create"))?;
    Ok(HandlerOutput::created(board_view(&view)).with_etag(etag_of(view.storyboard.lock_version)))
}

/// One page of live boards, ordered by key.
#[crate::action(
    name = "storyboards.list",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn storyboards_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: super::StoryboardListIn,
) -> Result<Page<super::LiveBoardOut>, ActionError> {
    let boards = store::storyboard::list_live_tx(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| storyboard_error(error, "storyboards.list"))?;
    let limit = store::actions::clamp_limit(input.page.limit).max(1);
    let offset = match input.page.cursor.as_deref() {
        Some(cursor) => cursor.parse::<usize>().map_err(|_| {
            invalid(
                "cursor",
                "invalid_cursor",
                "a storyboards cursor is the offset the previous page returned",
            )
        })?,
        None => 0,
    };
    let total = boards.len();
    let start = offset.min(total);
    let end = (start + limit as usize).min(total);
    let next_cursor = (end < total).then(|| end.to_string());
    let items = boards[start..end].iter().map(live_board_out).collect();
    Ok(Page { items, next_cursor })
}

/// One version, fully nested, with its key's version history.
#[crate::action(
    name = "storyboards.get",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn storyboards_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: super::StoryboardIdIn,
) -> Result<super::BoardView, ActionError> {
    let view = store::storyboard::get_version_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| storyboard_error(error, "storyboards.get"))?
        .ok_or_else(not_found)?;
    Ok(board_view(&view))
}

/// Edit a draft: replace its header members and its whole scene/panel row-set.
#[crate::action(
    name = "storyboards.update",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant",
    precondition = "version"
)]
async fn storyboards_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: super::StoryboardUpdateIn,
) -> Result<HandlerOutput<super::BoardView>, ActionError> {
    let view = store::storyboard::get_version_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| storyboard_error(error, "storyboards.update"))?
        .ok_or_else(not_found)?;
    // Status before precondition: a write to an approved version can never become legal whatever
    // `If-Match` says, so `409 not_draft` tells the caller to restore a new draft instead.
    if view.storyboard.status != "draft" {
        return Err(ActionError::new(
            409,
            "storyboard.not_draft",
            format!(
                "the storyboard is {}; only a draft is editable — restore it to a new draft first",
                view.storyboard.status
            ),
        ));
    }
    let title = match input.title.as_deref() {
        Some(title) if title.trim().is_empty() => {
            return Err(invalid("title", "required", "must not be empty"));
        }
        Some(title) => Some(title.trim().to_owned()),
        None => None,
    };
    let before = view_json(&board_view(&view));
    let expected = require_precondition_with(&ctx, "storyboards.update", before.clone())?;

    let scenes = scene_inputs(&input.scenes)?;
    let assets = asset_inputs(&input.assets)?;
    let verbatim = input
        .verbatim_items
        .as_ref()
        .map(|items| verbatim_value(items));
    let patch = store::storyboard::StoryboardDraftPatch {
        expected: Some(expected),
        title: title.as_deref(),
        verbatim_items: verbatim.as_ref(),
        scenes: Some(&scenes),
        assets: Some(&assets),
    };
    let record = store::storyboard::update_draft_tx(&mut *tx, ctx.tenant, input.id, &patch)
        .await
        .map_err(|error| match error {
            E::VersionMismatch { current } => ActionError::precondition_slug_with(
                "storyboard.version_mismatch",
                before.clone(),
                format!("the storyboard moved to lock version {current} before this call"),
            ),
            other => storyboard_error(other, "storyboards.update"),
        })?;

    let updated = store::storyboard::get_version_tx(&mut *tx, ctx.tenant, record.id)
        .await
        .map_err(|error| storyboard_error(error, "storyboards.update"))?
        .ok_or_else(not_found)?;
    store::storyboard::record_view_events_tx(
        &mut *tx,
        ctx.tenant,
        &updated,
        "updated",
        &ctx.actor_id.to_string(),
        &serde_json::json!({"source": "storyboards.update"}),
    )
    .await
    .map_err(|error| storyboard_error(error, "storyboards.update"))?;
    Ok(HandlerOutput::ok(board_view(&updated)).with_etag(etag_of(updated.storyboard.lock_version)))
}

/// Reorder a draft's panels with a per-panel compare-and-swap.
#[crate::action(
    name = "storyboards.reorder",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn storyboards_reorder(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: super::StoryboardReorderIn,
) -> Result<HandlerOutput<super::BoardView>, ActionError> {
    let moves: Vec<(Uuid, i64)> = input
        .panels
        .iter()
        .map(|panel| (panel.id, panel.lock_version))
        .collect();
    match store::storyboard::reorder_panels_tx(&mut *tx, ctx.tenant, input.id, &moves).await {
        Ok(_) => {}
        Err(E::VersionMismatch { current }) => {
            let view = store::storyboard::get_version_tx(&mut *tx, ctx.tenant, input.id)
                .await
                .map_err(|error| storyboard_error(error, "storyboards.reorder"))?
                .ok_or_else(not_found)?;
            // The per-panel lock versions travel in the BODY, so a stale one is a domain
            // conflict — 409, as issue #1804's P1.2 requires — carrying the board the caller
            // should re-read. This action consults only the body locks; it takes no `If-Match`.
            let mut error = ActionError::new(
                409,
                "storyboard.version_mismatch",
                format!("a panel moved to lock version {current} before this call"),
            );
            error.current = Some(view_json(&board_view(&view)));
            return Err(error);
        }
        Err(other) => return Err(storyboard_error(other, "storyboards.reorder")),
    }
    let view = store::storyboard::get_version_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| storyboard_error(error, "storyboards.reorder"))?
        .ok_or_else(not_found)?;
    Ok(HandlerOutput::ok(board_view(&view)).with_etag(etag_of(view.storyboard.lock_version)))
}

/// Approve one panel, or finalize a draft whose panels are all approved.
#[crate::action(
    name = "storyboards.approve",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant",
    precondition = "version_optional"
)]
async fn storyboards_approve(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: super::StoryboardApproveIn,
) -> Result<HandlerOutput<super::BoardView>, ActionError> {
    let approved_by = ctx.actor_id.to_string();
    let id = if let Some(panel_id) = input.panel_id {
        let panel =
            store::storyboard::approve_panel_tx(&mut *tx, ctx.tenant, panel_id, &approved_by)
                .await
                .map_err(|error| storyboard_error(error, "storyboards.approve"))?;
        // The panel and the board must agree; a mismatch aborts the transaction (the stamp
        // above rolls back), so a caller cannot approve another board's panel by id.
        if panel.storyboard_id != input.id {
            return Err(invalid(
                "id",
                "storyboard_mismatch",
                "the panel does not belong to this storyboard",
            ));
        }
        panel.storyboard_id
    } else if input.finalize.unwrap_or(false) {
        let expected = ctx.version.map(version_of);
        match store::storyboard::approve_version_tx(
            &mut *tx,
            ctx.tenant,
            input.id,
            &approved_by,
            expected,
        )
        .await
        {
            Ok(record) => {
                let view = store::storyboard::get_version_tx(&mut *tx, ctx.tenant, record.id)
                    .await
                    .map_err(|error| storyboard_error(error, "storyboards.approve"))?
                    .ok_or_else(not_found)?;
                return Ok(HandlerOutput::ok(board_view(&view))
                    .with_etag(etag_of(view.storyboard.lock_version)));
            }
            Err(E::VersionMismatch { current }) => {
                let view = store::storyboard::get_version_tx(&mut *tx, ctx.tenant, input.id)
                    .await
                    .map_err(|error| storyboard_error(error, "storyboards.approve"))?
                    .ok_or_else(not_found)?;
                return Err(ActionError::precondition_slug_with(
                    "storyboard.version_mismatch",
                    view_json(&board_view(&view)),
                    format!("the storyboard moved to lock version {current} before this call"),
                ));
            }
            Err(other) => return Err(storyboard_error(other, "storyboards.approve")),
        }
    } else {
        return Err(invalid(
            "panel_id",
            "required",
            "name a panel to approve, or set finalize=true to approve the version",
        ));
    };

    let view = store::storyboard::get_version_tx(&mut *tx, ctx.tenant, id)
        .await
        .map_err(|error| storyboard_error(error, "storyboards.approve"))?
        .ok_or_else(not_found)?;
    Ok(HandlerOutput::ok(board_view(&view)).with_etag(etag_of(view.storyboard.lock_version)))
}

/// Copy a source version's row-set into a new draft at `max(version) + 1`.
#[crate::action(
    name = "storyboards.restore",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn storyboards_restore(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: super::StoryboardRestoreIn,
) -> Result<HandlerOutput<super::BoardView>, ActionError> {
    let record = store::storyboard::restore_tx(
        &mut *tx,
        ctx.tenant,
        input.source_version_id,
        &ctx.actor_id.to_string(),
    )
    .await
    .map_err(|error| storyboard_error(error, "storyboards.restore"))?;
    let view = store::storyboard::get_version_tx(&mut *tx, ctx.tenant, record.id)
        .await
        .map_err(|error| storyboard_error(error, "storyboards.restore"))?
        .ok_or_else(not_found)?;
    store::storyboard::record_view_events_tx(
        &mut *tx,
        ctx.tenant,
        &view,
        "restored",
        &ctx.actor_id.to_string(),
        &serde_json::json!({"source_version_id": input.source_version_id.to_string()}),
    )
    .await
    .map_err(|error| storyboard_error(error, "storyboards.restore"))?;
    Ok(HandlerOutput::created(board_view(&view)).with_etag(etag_of(view.storyboard.lock_version)))
}
