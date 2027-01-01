#![forbid(unsafe_code)]
//! `tools.contract_check` — the contract-test instrument class (v1-p119-1 kata half, #976).
//!
//! A published tool records its destination action's declared output schema (`tool.output_schema`,
//! copied at publish). That schema is the recorded **contract**: what the destination answered
//! when the tool was published. A contract test feeds the destination's answer back through this
//! action; a document that no longer matches the contract is a drift, refused
//! `422 contract_drift` with a signature.
//!
//! The signature is what the kata loop consumes: `kata.open` accepts
//! `instrument_kind = "contract"` with this tool's id as the instrument and
//! [`CONTRACT_THRESHOLD`] as the textual threshold, so a drift becomes a tracked improvement whose
//! success is "drift detected and refused with a typed error; contract test green".
//!
//! The check never calls a destination and never writes a row: it validates one document a caller
//! already observed, which is why it can be a `read`.

use conveyor_store as store;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::{FieldError, validate_request};

/// The success threshold a contract kata records. The measurement is the refusal itself: a drift
/// is detected and refused with this action's typed error, and the contract test is green when the
/// destination matches its recorded contract again.
pub const CONTRACT_THRESHOLD: &str =
    "drift detected and refused with a typed error; contract test green";

/// `tools.contract_check`'s input.
#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct ContractCheckIn {
    /// The canonical tool name, `<toolkit>.<operation>` (for example `coding.jobs.create`).
    pub tool: String,
    /// The document the destination answered now — the observed side of the contract.
    pub observed: serde_json::Value,
}

/// `tools.contract_check`'s answer when the observed document holds.
#[derive(Clone, Debug, Serialize, schemars::JsonSchema)]
pub struct ContractCheckOut {
    /// The tool the contract belongs to, canonically named.
    pub tool: String,
    /// Always `true` on a 2xx; a drift is a refusal, never a `false` answer.
    pub ok: bool,
}

fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

/// `tools.contract_check` — compare one observed document against the tool's recorded contract.
#[crate::action(
    name = "tools.contract_check",
    version = 1,
    kind = "internal",
    scopes = ["tools:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn tools_contract_check(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ContractCheckIn,
) -> Result<ContractCheckOut, ActionError> {
    let name = input.tool.trim();
    let Some((toolkit_key, tool_key)) = name.split_once('.') else {
        return Err(invalid(
            "tool",
            "invalid_value",
            "a canonical tool name is `<toolkit>.<operation>`",
        ));
    };
    let tool = store::tool::contract_tool_by_name_tx(&mut *tx, ctx.tenant, toolkit_key, tool_key)
        .await
        .map_err(|error| {
            tracing::error!(%error, "tools.contract_check: read the tool row");
            ActionError::internal()
        })?
        .ok_or_else(|| ActionError::resource_not_found("such published tool"))?;
    let Some(schema) = tool.output_schema.as_ref() else {
        return Err(ActionError::new(
            409,
            "contract_missing",
            format!(
                "tools.contract_check: {name} records no output contract, so there is nothing to \
                 check it against"
            ),
        ));
    };

    let errors = validate_request(ctx.tenant, schema, &input.observed)?;
    if errors.is_empty() {
        return Ok(ContractCheckOut {
            tool: name.to_owned(),
            ok: true,
        });
    }
    // The signature names the contract and the first drifted field; it is what opens the kata.
    let field = errors
        .first()
        .map(|error| error.field.as_str())
        .filter(|field| !field.is_empty())
        .unwrap_or("(document)");
    let signature = format!("contract:{name}:{field}");
    let mut refusal = ActionError::new(
        422,
        "contract_drift",
        format!(
            "tools.contract_check: the destination's answer drifts from the recorded contract of \
             {name} in {} field(s); signature {signature}",
            errors.len()
        ),
    )
    .with_errors(errors);
    refusal.current = Some(serde_json::json!({
        "signature": signature,
        "contract": name,
        "threshold": CONTRACT_THRESHOLD,
        "target_surface": "tool",
        "tool_id": tool.tool_id.to_string(),
    }));
    Err(refusal)
}
