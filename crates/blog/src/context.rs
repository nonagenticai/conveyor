//! Context: what a producing step is allowed to see.
//!
//! A step's result carries a **document id and its sha256**, never the dossier text: a verdict
//! about a byte range that travelled through a model context is not a verdict about the document.
//! The prompt compiler's rule (B08, `crates/actions/src/prompt/mod.rs`) is that an over-budget
//! prompt is refused with `prompt_over_budget`, never truncated; this module applies the same rule
//! to the step input, so the step succeeds only after it has sliced the evidence down to size.

use serde::Serialize;

/// The document a step was given, with the bytes a budget is measured over.
#[derive(Debug, Clone)]
pub struct StepInput {
    /// The document id.
    pub document_id: String,
    /// Its sha256.
    pub sha256: String,
    /// The rendered text whose size is compared with the budget.
    pub text: String,
}

/// What a well-behaved step returns: the identities plus its verdicts, never the evidence.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StepResult {
    /// The document the verdicts are about.
    pub document_id: String,
    /// Its sha256 — the exact bytes judged.
    pub sha256: String,
    /// The step's own verdicts.
    pub verdicts: serde_json::Value,
}

/// Why a step input was refused.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ContextError {
    /// The input exceeds the prompt budget. Slice the dossier; do not truncate.
    #[error(
        "prompt_over_budget: the step input is {bytes} bytes and the budget is {budget}; call \
         blog.dossier_slice and pass the slice"
    )]
    PromptOverBudget {
        /// The measured size.
        bytes: usize,
        /// The budget.
        budget: usize,
    },
}

/// Build the step result, refusing an input over `budget` bytes.
///
/// This is the identity-plus-verdicts shape; the text never leaves this function.
pub fn prepare_step_input(
    input: &StepInput,
    budget: usize,
    verdicts: serde_json::Value,
) -> Result<StepResult, ContextError> {
    let bytes = input.text.len();
    if bytes > budget {
        return Err(ContextError::PromptOverBudget { bytes, budget });
    }
    Ok(StepResult {
        document_id: input.document_id.clone(),
        sha256: input.sha256.clone(),
        verdicts,
    })
}
