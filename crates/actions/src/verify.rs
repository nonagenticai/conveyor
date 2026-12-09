#![forbid(unsafe_code)]
//! `verify.command` — run one of a card's §5.8 scenarios as an argv command.
//!
//! The second registered scenario executor (conveyor#1693). It resolves the cited scenario from
//! the card's stored spec exactly as `media.run_gherkin` does, then enqueues a runner job of kind
//! [`VERIFY_COMMAND`] whose params carry the selected feature and the scenario's own name — the
//! binding the close gate judges — plus the argv the executor runs.
//!
//! The command is an **argv array in the action input**, never a shell string, and it never enters
//! the work-package spec: the spec is the acceptance text; the workflow node configures the
//! executor. The image is the deployment's (`CONVEYOR_RUNNER_IMAGES`); a kind with no configured
//! image is refused permanently and by name before any Kubernetes object exists.
//!
//! The executor writes `report.json` mapping the scenario keys it ran to passed/failed. Under the
//! runner contract a succeeded attempt that ran exactly this scenario means the report records it
//! passed; the report's bytes are not read at close time (they live in object storage).

use conveyor_domain::work_package_spec::selected_scenario_feature;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::media::MediaJobOut;
use crate::spec::FieldError;

/// The runner kind `verify.command` dispatches. [`crate::scenario_executor`] binds this kind to
/// the action and the report the close gate accepts.
pub const VERIFY_COMMAND: &str = "verify.command";

/// The report artefact the executor writes: each scenario key it ran, with its verdict.
pub const VERIFY_REPORT: &str = "report.json";

/// The shortest and longest command ceiling this action accepts, in milliseconds. The executor's
/// wall clock is the dispatcher's; this bound is the command's own.
const MIN_TIMEOUT_MS: u64 = 1_000;
const MAX_TIMEOUT_MS: u64 = 600_000;

/// `verify.command` input — the card, the scenario it names, the argv to run and its bound.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct VerifyCommandIn {
    /// The card whose stored work-package spec supplies the scenario and the binding.
    pub card_id: Uuid,
    /// The scenario to prove, cited by its scenario key or its `@verify` id.
    pub scenario: String,
    /// The command as an argv array (`["cargo", "test", "-p", "x"]`). Executed directly — never
    /// through a shell — so no entry is expanded, split or interpreted.
    pub command: Vec<String>,
    /// The command's own ceiling in milliseconds (1000–600000).
    pub timeout_ms: u64,
}

impl VerifyCommandIn {
    /// Refuse an argv a shell would have interpreted into something else, and a timeout outside
    /// the accepted bound. The command is never rewritten: every entry reaches the executor
    /// exactly as written.
    fn validate(&self) -> Result<(), ActionError> {
        if self.command.is_empty() {
            return Err(invalid("command", "must name at least one argv entry"));
        }
        for (index, argument) in self.command.iter().enumerate() {
            if argument.is_empty() {
                return Err(invalid(
                    "command",
                    format!("argument {index} is empty; an argv entry is never a blank string"),
                ));
            }
            if argument.contains('\0') {
                return Err(invalid(
                    "command",
                    format!("argument {index} contains a NUL byte"),
                ));
            }
        }
        if !(MIN_TIMEOUT_MS..=MAX_TIMEOUT_MS).contains(&self.timeout_ms) {
            return Err(invalid(
                "timeout_ms",
                format!("must be between {MIN_TIMEOUT_MS} and {MAX_TIMEOUT_MS}"),
            ));
        }
        Ok(())
    }
}

fn invalid(field: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: "invalid_value".into(),
        detail: detail.into(),
    }])
}

/// Run a card's `@verify` scenario as a command in the deployment's executor image.
#[crate::action(
    name = "verify.command",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn verify_command(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: VerifyCommandIn,
) -> Result<MediaJobOut, ActionError> {
    input.validate()?;
    let resolved = crate::board::work_package_specs::resolve_card_scenario(
        tx,
        ctx.tenant,
        input.card_id,
        &input.scenario,
        VERIFY_COMMAND,
    )
    .await?;
    // The same binding the browser executor sends: the selected scenario as its own plain
    // document, the scenario's own name, and the card that asked for it — so two cards citing
    // one command never share a live job, and a foreign card's job cannot prove this card's
    // scenario even when the authored text is byte-identical. The command is the executor's
    // instruction.
    let params = serde_json::json!({
        "feature": selected_scenario_feature(&resolved),
        "scenario": resolved.name,
        "card_id": input.card_id,
        "command": input.command,
        "timeout_ms": input.timeout_ms,
    });
    crate::media::enqueue_job(tx, &ctx, VERIFY_COMMAND, params, None).await
}
