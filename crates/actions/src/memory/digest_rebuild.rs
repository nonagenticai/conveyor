#![forbid(unsafe_code)]
//! `memory.digest_rebuild` — rebuild one card's derived digest from its active rows.
//!
//! The canonical cumulative selector and digest builder are the same ones the consolidation
//! job uses; the `content_hash` recorded on the newest active digest row makes an unchanged
//! rebuild a no-op once that digest records an ingested `source_run`. A confirmed write enqueues
//! a `memory.consolidate` job so the rebuilt body is ingested to strata under a fresh
//! `source_run`; a confirmed retry of an unchanged locally rebuilt (un-ingested) digest re-enqueues
//! that job. When the active set is empty, a confirmed write retires the stale active digest
//! instead. `dry_run` defaults to true; writing requires both `dry_run: false` and `confirm: true`.

use chrono::Utc;
use conveyor_domain::memory::{digest, digest_source_id};
use conveyor_store::memory::{
    MemoryStoreError, active_for_consolidation_tx, ingested_digest_source_run,
    latest_digest_content_hash_tx, latest_digest_id_tx, latest_digest_meta_tx,
    lock_memory_consolidation_tx, write_digest_with_provenance_tx,
};
use conveyor_store::parent::{Parent, ParentError, ensure_parent_tx};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

fn default_dry_run() -> bool {
    true
}

/// `memory.digest_rebuild`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MemoryDigestRebuildIn {
    /// The work package (the card) whose digest is rebuilt.
    pub card_id: Uuid,
    /// When true (the default) only the summary is returned and nothing is written.
    #[serde(default = "default_dry_run")]
    pub dry_run: bool,
    /// Must be explicitly `true` to write when `dry_run` is false.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confirm: Option<bool>,
}

/// `memory.digest_rebuild`'s output summary.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MemoryDigestRebuildOut {
    /// The work package.
    pub card_id: Uuid,
    /// Whether this call was a dry run.
    pub dry_run: bool,
    /// True when the active rows hash differs from the newest active digest's content hash, or
    /// when the active set is empty and an active digest would be retired.
    pub changed: bool,
    /// True when a new digest row was written.
    pub written: bool,
    /// Every active row offered to the digest builder.
    pub rows_offered: usize,
    /// Rows actually rendered into the digest body.
    pub rows_kept: usize,
    /// True when a rendered row was shortened (or dropped) to fit the byte cap.
    pub truncated: bool,
    /// The content hash of the active rows, when there was anything to digest.
    pub content_hash: Option<String>,
    /// The digest row id: the newly written row, or the current newest digest on a no-op.
    pub digest_id: Option<Uuid>,
}

/// Rebuild a card's derived digest (dry run by default).
#[crate::action(
    name = "memory.digest_rebuild",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn memory_digest_rebuild(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: MemoryDigestRebuildIn,
) -> Result<HandlerOutput<MemoryDigestRebuildOut>, ActionError> {
    const ACTION: &str = "memory.digest_rebuild";
    ensure_parent_tx(&mut *tx, ctx.tenant, Parent::Card, input.card_id)
        .await
        .map_err(|error| match error {
            ParentError::NotFound { .. } => ActionError::resource_not_found("such card"),
            _ => ActionError::internal(),
        })?;
    lock_memory_consolidation_tx(&mut *tx, ctx.tenant, input.card_id)
        .await
        .map_err(memory_error)?;

    let as_of = Utc::now();
    let rows = active_for_consolidation_tx(&mut *tx, ctx.tenant, input.card_id, as_of)
        .await
        .map_err(memory_error)?;
    let current_id = latest_digest_id_tx(&mut *tx, ctx.tenant, input.card_id, as_of)
        .await
        .map_err(memory_error)?;
    if rows.is_empty() {
        // An empty active set still has to retire a stale active digest (the last row was
        // excluded/expired/superseded), otherwise prompt selection keeps injecting it.
        let changed = current_id.is_some();
        let write_requested = !input.dry_run;
        if write_requested && input.confirm != Some(true) {
            return Err(ActionError::new(
                422,
                "invalid_input",
                format!(
                    "{ACTION}: set dry_run: false and confirm: true to write the rebuilt digest"
                ),
            ));
        }
        let mut written = false;
        let mut digest_id = current_id;
        if write_requested && changed {
            if let Some(id) = conveyor_store::memory::retire_active_digest_tx(
                &mut *tx,
                ctx.tenant,
                input.card_id,
                as_of,
            )
            .await
            .map_err(memory_error)?
            {
                digest_id = Some(id);
                written = true;
            }
        }
        return Ok(HandlerOutput::ok(MemoryDigestRebuildOut {
            card_id: input.card_id,
            dry_run: input.dry_run,
            changed,
            written,
            rows_offered: 0,
            rows_kept: 0,
            truncated: false,
            content_hash: None,
            digest_id,
        }));
    }
    let built = digest(input.card_id, &rows)
        .map_err(|error| ActionError::new(422, "invalid_input", format!("{ACTION}: {error}")))?;
    let previous_hash = latest_digest_content_hash_tx(&mut *tx, ctx.tenant, input.card_id, as_of)
        .await
        .map_err(memory_error)?;
    let changed = previous_hash.as_deref() != Some(built.content_hash.as_str());
    let write_requested = !input.dry_run;
    if write_requested && input.confirm != Some(true) {
        return Err(ActionError::new(
            422,
            "invalid_input",
            format!("{ACTION}: set dry_run: false and confirm: true to write the rebuilt digest"),
        ));
    }
    let mut written = false;
    let mut digest_id = current_id;
    if write_requested && changed {
        let source_id = digest_source_id(input.card_id);
        // No `source_run`: the rebuild has not ingested a strata document. Consolidation's no-op
        // check requires the recorded `source_run`, so the enqueued `memory.consolidate` job
        // ingests this body under a fresh run next; until then cold recall reports hits stale.
        let id = write_digest_with_provenance_tx(
            &mut *tx,
            ctx.tenant,
            input.card_id,
            &built,
            Some(&source_id),
            None,
        )
        .await
        .map_err(memory_error)?;
        conveyor_store::memory::enqueue_consolidation_tx(
            &mut *tx,
            ctx.tenant,
            input.card_id,
            id,
            None,
        )
        .await
        .map_err(|error| {
            tracing::error!(%error, ACTION, "memory digest rebuild enqueue failed");
            ActionError::internal()
        })?;
        digest_id = Some(id);
        written = true;
    } else if write_requested {
        // Unchanged active rows: no new digest row is written. A locally rebuilt digest has no
        // `source_run` (it was never ingested to strata), so re-enqueue consolidation keyed by
        // that digest row to heal it; a digest already ingested is a true no-op.
        let current_meta = latest_digest_meta_tx(&mut *tx, ctx.tenant, input.card_id, as_of)
            .await
            .map_err(memory_error)?;
        let ingested = current_meta
            .as_ref()
            .and_then(|meta| ingested_digest_source_run(meta, input.card_id, &built.content_hash))
            .is_some();
        if !ingested && let Some(trigger_id) = current_id {
            conveyor_store::memory::enqueue_consolidation_tx(
                &mut *tx,
                ctx.tenant,
                input.card_id,
                trigger_id,
                None,
            )
            .await
            .map_err(|error| {
                tracing::error!(%error, ACTION, "memory digest rebuild enqueue failed");
                ActionError::internal()
            })?;
        }
    }
    Ok(HandlerOutput::ok(MemoryDigestRebuildOut {
        card_id: input.card_id,
        dry_run: input.dry_run,
        changed,
        written,
        rows_offered: built.rows_offered,
        rows_kept: built.rows_kept,
        truncated: built.truncated,
        content_hash: Some(built.content_hash),
        digest_id,
    }))
}

fn memory_error(error: MemoryStoreError) -> ActionError {
    match error {
        error @ MemoryStoreError::SupersedesDigest => ActionError::new(
            422,
            "invalid_input",
            format!("memory.digest_rebuild: {error}"),
        ),
        MemoryStoreError::Database(error) => {
            tracing::error!(%error, "memory.digest_rebuild: database read/write failed");
            ActionError::internal()
        }
        other => ActionError::new(500, "internal", format!("memory.digest_rebuild: {other}")),
    }
}
