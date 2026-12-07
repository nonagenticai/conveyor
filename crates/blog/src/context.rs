//! B04 (#1716) — the context contract: a producing step returns ids and verdicts only, and an
//! over-budget prompt is refused rather than truncated.
//!
//! The full evidence is a document; the step's `run_step.output` carries only
//! `{document_id, sha256}` plus verdicts. A downstream step gets evidence by calling
//! [`crate::slice::slice`], never by stuffing the dossier into its prompt. The prompt compiler is
//! the backstop: the rule here mirrors `crates/domain/src/prompt.rs` — budgets are **characters**
//! (`.chars().count()`), and `measured > limit` is a refusal with code `prompt_over_budget`, never
//! a truncation (`crates/actions/src/prompt/mod.rs:74-75`, `:124`). B01 becomes the live step and
//! B08 owns any budget change; this module is the pure model the tests pin.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The refusal code the prompt compiler uses.
pub const PROMPT_OVER_BUDGET: &str = "prompt_over_budget";

/// A refused prompt: the measured size and the budget it exceeded.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PromptRefusal {
    /// Always [`PROMPT_OVER_BUDGET`].
    pub code: String,
    /// The rendered size, in characters.
    pub measured: usize,
    /// The recipe's ceiling, in characters.
    pub limit: usize,
}

/// Check a rendered prompt against a character budget; refuse, never truncate.
pub fn fit_prompt(prompt: &str, budget_chars: usize) -> Result<(), PromptRefusal> {
    let measured = prompt.chars().count();
    if measured > budget_chars {
        return Err(PromptRefusal {
            code: PROMPT_OVER_BUDGET.to_owned(),
            measured,
            limit: budget_chars,
        });
    }
    Ok(())
}

/// What a producing step's `run_step.output` carries: ids and verdicts, and **no evidence body**
/// (the type has no field for one, so a step cannot accidentally return the dossier).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct StepOutput {
    /// The stored document's id.
    pub document_id: Uuid,
    /// The stored document's SHA-256.
    pub sha256: String,
    /// The step's verdicts.
    pub verdicts: Vec<String>,
}

impl StepOutput {
    /// Build the step result from a produced document's identity and verdicts.
    pub fn new(document_id: Uuid, sha256: impl Into<String>, verdicts: Vec<String>) -> Self {
        Self {
            document_id,
            sha256: sha256.into(),
            verdicts,
        }
    }
}
