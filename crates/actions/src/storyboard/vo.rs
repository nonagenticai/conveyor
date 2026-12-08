#![forbid(unsafe_code)]
//! `vo_lines.set` — one panel's voice-over lines, verbatim (#1804).
//!
//! The text is stored byte-for-byte: the action layer never trims, joins or rewrites a reviewer's
//! line. The store decides every bound — a line's `seconds` must be positive, its `speed` within
//! `0.5–2.0`, the panel's lines must not run longer than the panel, and every configured verbatim
//! item must appear in the board's voice-over lines. Those refusals arrive here as `422`.
//!
//! There is deliberately no `vo_lines.audition`: the review screen synthesises a saved line by
//! reusing `produce.speech`, so an audition is ephemeral and leaves no row behind.

use conveyor_store as store;
use rust_decimal::Decimal;
use sqlx::PgConnection;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;
use crate::storyboard::{decimal, not_found, storyboard_error, vo_line_out};

/// Replace one panel's whole voice-over line set, atomically.
#[crate::action(
    name = "vo_lines.set",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn vo_lines_set(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: super::VoLinesSetIn,
) -> Result<HandlerOutput<Vec<super::VoLineOut>>, ActionError> {
    let lines = input
        .lines
        .iter()
        .map(|line| {
            let seconds = decimal(line.seconds, "seconds")?;
            let speed = match line.speed {
                Some(speed) => decimal(speed, "speed")?,
                None => Decimal::ONE,
            };
            Ok(store::storyboard::NewVoLine {
                // Byte-for-byte: no trim, no normalisation.
                text: line.text.clone(),
                seconds,
                voice_pack: line.voice_pack.clone().unwrap_or_default(),
                speed,
            })
        })
        .collect::<Result<Vec<_>, ActionError>>()?;

    let rows = store::storyboard::set_vo_lines_tx(&mut *tx, ctx.tenant, input.panel_id, &lines)
        .await
        .map_err(|error| match error {
            store::storyboard::StoryboardStoreError::NotFound => not_found(),
            other => storyboard_error(other, "vo_lines.set"),
        })?;
    Ok(HandlerOutput::ok(rows.iter().map(vo_line_out).collect()))
}
