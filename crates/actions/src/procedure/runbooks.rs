#![forbid(unsafe_code)]
//! `runbooks.mark` · `runbooks.list` — the runbook marker and its read (SPEC_V2 §9.2, #1388).
//!
//! A runbook is a **published procedure** whose steps are k8s/git actions with gates (SPEC_V2
//! §10): the incident triage selects one by `runbook_procedure_id`. The marker may be set on any
//! version; listing returns published runbooks only, so a marked draft stays invisible until it
//! publishes — the same rule that makes `procedures.publish` the only path to a live judge.

use conveyor_store as store;
use sqlx::PgConnection;

use crate::board::etag_of;
use crate::invoke::{ActionError, HandlerCtx};
use crate::procedure::{
    ProcedureOut, RunbookListIn, RunbookMarkIn, cursor_of, decode_cursor, procedure_error,
    procedure_out,
};
use crate::spec::HandlerOutput;
use crate::views::Page;

/// Set or clear one procedure version's runbook marker.
#[crate::action(
    name = "runbooks.mark",
    version = 1,
    kind = "internal",
    scopes = ["processes:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn runbooks_mark(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RunbookMarkIn,
) -> Result<HandlerOutput<ProcedureOut>, ActionError> {
    let record =
        store::procedure::mark_runbook_tx(&mut *tx, ctx.tenant, input.procedure_id, input.runbook)
            .await
            .map_err(|error| procedure_error(error, "runbooks.mark"))?;
    Ok(HandlerOutput::ok(procedure_out(&record)).with_etag(etag_of(record.lock_version)))
}

/// One page of the tenant's published runbooks, newest first.
#[crate::action(
    name = "runbooks.list",
    version = 1,
    kind = "internal",
    scopes = ["processes:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn runbooks_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RunbookListIn,
) -> Result<Page<ProcedureOut>, ActionError> {
    let cursor = decode_cursor(input.page.cursor.as_deref())?;
    let limit = store::actions::clamp_limit(input.page.limit);
    // One extra row decides whether a next page exists; it is not returned.
    let mut rows = store::procedure::list_runbooks_tx(&mut *tx, ctx.tenant, cursor, limit + 1)
        .await
        .map_err(|error| procedure_error(error, "runbooks.list"))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last().map(cursor_of)
    } else {
        None
    };
    Ok(Page {
        items: rows.iter().map(procedure_out).collect(),
        next_cursor,
    })
}
