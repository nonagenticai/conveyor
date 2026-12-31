#![forbid(unsafe_code)]
//! M5V (RQ-08) — the ledger row and the price check behind every studio media purchase.
//!
//! The engine writes the `inference_call` row of an external action it dispatches itself. The
//! studio's transports ([`super::providers`]) dispatch from inside a handler, so they open a
//! [`Meter`] just before the request and close it on the outcome. Three rules follow from what
//! the row is for:
//!
//! * **The row outlives the handler.** The money is spent when the host answers, not when the
//!   studio has stored the result, so the row is committed on its own connection and survives a
//!   handler that rolls back.
//! * **The host's answer decides the charge.** An answer the host delivered is charged, usable or
//!   not; so is a call nobody waited for, because the host may have finished it. An answer the
//!   host refused is recorded with its status and no units.
//! * **A run buys only what its budget can count.** The budget sums prices, so a purchase with no
//!   price or no measured units would never reach the ceiling. Inside a run it is refused before
//!   the request; outside a run it is ledgered as unpriced.

use std::sync::{Mutex, PoisonError};
use std::time::Instant;

use rust_decimal::Decimal;
use sqlx::PgConnection;

use conveyor_domain::TenantId;
use conveyor_domain::inference::{CallerKind, classify_upstream_status};
use conveyor_store as store;

use crate::integrations::{audio, imagegen, video};
use crate::invoke::{ActionError, HandlerCtx, UsageContext};

/// One media purchase: the surface that sells it, its commercial unit and the units bought.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Purchase {
    surface: &'static str,
    unit: &'static str,
    /// `None` when nobody can tell before the call how much is bought.
    units: Option<Decimal>,
}

impl Purchase {
    /// One still.
    pub(crate) fn image() -> Self {
        Self {
            surface: imagegen::SERVICE,
            unit: "image",
            units: Some(Decimal::ONE),
        }
    }

    /// Narration, by the characters synthesised.
    pub(crate) fn speech(text: &str) -> Self {
        Self {
            surface: audio::SPEECH_SERVICE,
            unit: "character",
            units: Some(Decimal::from(text.chars().count())),
        }
    }

    /// A clip, by its seconds. An absent or zero length leaves the choice to the provider.
    pub(crate) fn video(duration_seconds: Option<u32>) -> Self {
        Self {
            surface: video::SERVICE,
            unit: "second",
            units: duration_seconds
                .filter(|seconds| *seconds > 0)
                .map(Decimal::from),
        }
    }

    /// A transcription, by the seconds of media uploaded.
    pub(crate) fn transcription(seconds: Option<Decimal>) -> Self {
        Self {
            surface: audio::TRANSCRIBE_SERVICE,
            unit: "second",
            units: seconds.filter(|seconds| *seconds > Decimal::ZERO),
        }
    }
}

/// What the host has answered so far.
#[derive(Clone, Copy, Debug)]
enum Answer {
    Nothing,
    Delivered,
    Refused(u16),
}

/// The open record of one purchase. Dropping it unclosed charges the purchase as abandoned.
pub(crate) struct Meter {
    pool: Option<sqlx::PgPool>,
    entry: Entry,
    answer: Mutex<Answer>,
    started: Instant,
    closed: bool,
}

/// The identity of the row: who bought what, for which run.
#[derive(Clone)]
struct Entry {
    tenant: TenantId,
    usage: Option<UsageContext>,
    purchase: Purchase,
}

impl Meter {
    /// Open the record, or refuse a run's purchase its budget could not count.
    pub(crate) async fn open(
        tx: &mut PgConnection,
        ctx: &HandlerCtx,
        purchase: Purchase,
    ) -> Result<Self, ActionError> {
        if ctx
            .usage
            .as_ref()
            .is_some_and(|usage| usage.run_id.is_some())
        {
            let Purchase {
                surface,
                unit,
                units,
            } = purchase;
            let priced = store::inference::has_unit_price_tx(tx, surface, unit)
                .await
                .map_err(|error| {
                    tracing::error!(%error, surface, "read the surface's unit price");
                    ActionError::internal()
                })?;
            let missing = if !priced {
                format!("{surface} has no price per {unit}")
            } else if units.is_none() {
                format!("the number of {unit}s bought from {surface} is unknown")
            } else {
                String::new()
            };
            if !missing.is_empty() {
                return Err(ActionError::new(
                    422,
                    "price_unknown",
                    format!(
                        "{missing}, so the run's spend budget cannot count this purchase; \
                         nothing was bought"
                    ),
                ));
            }
        }
        Ok(Self {
            pool: ctx.pool.clone(),
            entry: Entry {
                tenant: ctx.tenant,
                usage: ctx.usage.clone(),
                purchase,
            },
            answer: Mutex::new(Answer::Nothing),
            started: Instant::now(),
            closed: false,
        })
    }

    /// The host accepted the work: the purchase is charged whatever happens next.
    pub(crate) fn delivered(&self) {
        self.set(Answer::Delivered);
    }

    /// The host refused the work, or reported that it failed: the purchase is not charged.
    pub(crate) fn refused(&self, status: u16) {
        self.set(Answer::Refused(status));
    }

    fn set(&self, answer: Answer) {
        *self.answer.lock().unwrap_or_else(PoisonError::into_inner) = answer;
    }

    /// Write the row of a finished call. Like the engine's own capture, a row that cannot be
    /// written is logged and never fails the call.
    pub(crate) async fn close(mut self, tx: &mut PgConnection, error: Option<&ActionError>) {
        let answer = *self.answer.lock().unwrap_or_else(PoisonError::into_inner);
        let outcome = error.map_or("ok", ActionError::outcome);
        let charge = match answer {
            Answer::Refused(status) => Charge::None(Some(status)),
            Answer::Nothing if !matches!(outcome, "ok" | "timeout") => Charge::None(None),
            Answer::Nothing | Answer::Delivered => Charge::Units,
        };
        let latency_ms = self.latency_ms();
        let recorded = match &self.pool {
            Some(pool) => self.entry.commit(pool, charge, outcome, latency_ms).await,
            None => false,
        };
        // Only now: a caller that goes away during the write above still leaves the row to `Drop`.
        self.closed = true;
        // The handler's own transaction is the fallback when no second connection is to be had.
        if !recorded && !self.entry.write(tx, charge, outcome, latency_ms).await {
            tracing::error!(
                surface = self.entry.purchase.surface,
                outcome,
                "a studio media purchase could not be ledgered"
            );
        }
    }

    fn latency_ms(&self) -> i32 {
        i32::try_from(self.started.elapsed().as_millis()).unwrap_or(i32::MAX)
    }
}

impl Drop for Meter {
    fn drop(&mut self) {
        if self.closed {
            return;
        }
        let (Some(pool), Ok(runtime)) = (self.pool.take(), tokio::runtime::Handle::try_current())
        else {
            return;
        };
        let charge = match *self.answer.lock().unwrap_or_else(PoisonError::into_inner) {
            Answer::Refused(status) => Charge::None(Some(status)),
            Answer::Nothing | Answer::Delivered => Charge::Units,
        };
        let (entry, latency_ms) = (self.entry.clone(), self.latency_ms());
        runtime.spawn(async move {
            if !entry.commit(&pool, charge, "timeout", latency_ms).await {
                tracing::error!(
                    surface = entry.purchase.surface,
                    "an abandoned studio media purchase could not be ledgered"
                );
            }
        });
    }
}

/// Whether the row carries the purchased units or the host's refusal.
#[derive(Clone, Copy, Debug)]
enum Charge {
    Units,
    None(Option<u16>),
}

impl Entry {
    /// Write the row in a transaction of its own; `false` when it could not be committed.
    async fn commit(
        &self,
        pool: &sqlx::PgPool,
        charge: Charge,
        outcome: &str,
        latency_ms: i32,
    ) -> bool {
        let mut tx = match store::begin_scoped(pool, self.tenant).await {
            Ok(tx) => tx,
            Err(error) => {
                tracing::warn!(%error, "open the media ledger's transaction");
                return false;
            }
        };
        if !self.write(&mut tx, charge, outcome, latency_ms).await {
            return false;
        }
        match tx.commit().await {
            Ok(()) => true,
            Err(error) => {
                tracing::warn!(%error, "commit the media ledger row");
                false
            }
        }
    }

    async fn write(
        &self,
        conn: &mut PgConnection,
        charge: Charge,
        outcome: &str,
        latency_ms: i32,
    ) -> bool {
        let usage = self.usage.as_ref();
        let caller_kind = usage.map_or(CallerKind::Other, |usage| usage.caller_kind);
        let text = |field: fn(&UsageContext) -> &Option<String>| {
            usage.and_then(|usage| field(usage).as_deref())
        };
        let id = |field: fn(&UsageContext) -> Option<uuid::Uuid>| usage.and_then(field);
        match charge {
            Charge::Units => {
                let call = store::inference::NewInferenceCall {
                    action_invocation_id: None,
                    trace_id: None,
                    correlation_id: text(|usage| &usage.correlation_id),
                    caller_kind: caller_kind.as_str(),
                    run_id: id(|usage| usage.run_id),
                    run_step_id: id(|usage| usage.run_step_id),
                    conversation_turn_id: id(|usage| usage.conversation_turn_id),
                    eval_run_id: id(|usage| usage.eval_run_id),
                    prompt_ref: text(|usage| &usage.prompt_ref),
                    prompt_version: text(|usage| &usage.prompt_version),
                    prompt_sha256: text(|usage| &usage.prompt_sha256),
                    call_role: text(|usage| &usage.call_role),
                    model: self.purchase.surface,
                    served_model: None,
                    usage: None,
                    cache_status: "unknown",
                    usage_unit: Some(self.purchase.unit),
                    usage_units: self.purchase.units,
                    latency_ms,
                    outcome,
                };
                store::inference::capture_and_maybe_audit_tx(conn, self.tenant, &call)
                    .await
                    .recorded
            }
            Charge::None(status) => {
                let call = store::inference::NewRefusalCall {
                    action_invocation_id: None,
                    trace_id: None,
                    correlation_id: text(|usage| &usage.correlation_id),
                    caller_kind: caller_kind.as_str(),
                    run_id: id(|usage| usage.run_id),
                    run_step_id: id(|usage| usage.run_step_id),
                    conversation_turn_id: id(|usage| usage.conversation_turn_id),
                    eval_run_id: id(|usage| usage.eval_run_id),
                    prompt_ref: text(|usage| &usage.prompt_ref),
                    prompt_version: text(|usage| &usage.prompt_version),
                    prompt_sha256: text(|usage| &usage.prompt_sha256),
                    call_role: text(|usage| &usage.call_role),
                    model: self.purchase.surface,
                    latency_ms,
                    outcome,
                    status_code: status.map(i32::from),
                    cause: classify_upstream_status(status).as_str(),
                };
                match store::inference::insert_refusal_tx(conn, self.tenant, &call).await {
                    Ok(_) => true,
                    Err(error) => {
                        tracing::warn!(%error, "write the refused media call's ledger row");
                        false
                    }
                }
            }
        }
    }
}
