#![forbid(unsafe_code)]
//! `prompt_budgets.report` — measured prompt sizes and cache behaviour per compiled prompt.
//!
//! One read action over the recorded context manifests (`run_context_call`) and the inference
//! ledger (`inference_call`). Each manifest call joins to the FIRST model call of its run step
//! and compiled prompt hash (`DISTINCT ON … ORDER BY created_at`), plus the turn count of that
//! step.
//!
//! **Characters and tokens are different units** (S21 open question 1): a rendered prompt over
//! its character ceiling is a recipe-budget refusal at compile time, already enforced before any
//! call, so this report never labels a comparison of prompt tokens with a character ceiling a
//! budget breach. The only miscalibration it flags is measured rendered characters against the
//! authored per-section character budgets recorded in the same manifest `budget` document.

use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;

use crate::invoke::{ActionError, HandlerCtx};

/// `prompt_budgets.report`'s input.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct PromptBudgetsReportIn {
    /// Restrict the report to one recipe pin (`<key>@<version>`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt_ref: Option<String>,
}

/// One section whose measured rendered size exceeds its authored character budget.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct MiscalibratedSection {
    /// The section source kind (`system`, `process`, …).
    pub source_kind: String,
    /// The authored per-section ceiling (`budget_chars`).
    pub budget_chars: i64,
    /// The measured rendered characters in the recorded layout.
    pub rendered_chars: i64,
}

/// One compiled prompt identity's measured budget and cache record.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PromptBudgetRow {
    /// `<key>@<version>`.
    pub prompt_ref: String,
    /// The resolved recipe version.
    pub prompt_version: String,
    /// SHA-256 of the compiled prompt text.
    pub prompt_sha256: String,
    /// The recipe's compiled-prompt character ceiling, when one was set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub budget_ceiling_chars: Option<i64>,
    /// The rendered compiled-prompt size in characters, when recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rendered_chars: Option<i64>,
    /// Mean first-turn `prompt_tokens` across the sampled run steps, when a model call matched.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_turn_prompt_tokens: Option<i64>,
    /// Total model turns recorded for the sampled run steps.
    pub turn_count: i64,
    /// `cache_read_input_tokens / prompt_tokens` over the first model calls, when any tokens were
    /// measured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_ratio: Option<f64>,
    /// Number of compiled calls (manifest call rows) grouped into this identity.
    pub calls: i64,
    /// Measured rendered chars over an authored section budget; empty when calibrated.
    pub miscalibrated_sections: Vec<MiscalibratedSection>,
}

/// `prompt_budgets.report`'s output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PromptBudgetsReportOut {
    /// One row per `(prompt_ref, prompt_version, prompt_sha256)`.
    pub rows: Vec<PromptBudgetRow>,
}

/// Report measured prompt budgets and cache behaviour per compiled prompt identity.
#[crate::action(
    name = "prompt_budgets.report",
    version = 1,
    kind = "internal",
    scopes = ["prompts:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn prompt_budgets_report(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PromptBudgetsReportIn,
) -> Result<PromptBudgetsReportOut, ActionError> {
    let rows = store::context_manifest::budget_report_tx(
        &mut *tx,
        ctx.tenant,
        input.prompt_ref.as_deref(),
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "prompt_budgets.report: read the recorded prompt budgets");
        ActionError::internal()
    })?;
    Ok(PromptBudgetsReportOut {
        rows: rows.into_iter().map(prompt_budget_row).collect(),
    })
}

/// Map one store aggregate row, deriving the section-budget miscalibration check from the
/// recorded manifest `budget` document.
fn prompt_budget_row(row: store::context_manifest::PromptBudgetReportRow) -> PromptBudgetRow {
    PromptBudgetRow {
        prompt_ref: row.prompt_ref,
        prompt_version: row.prompt_version,
        prompt_sha256: row.prompt_sha256,
        budget_ceiling_chars: row.budget_ceiling_chars,
        rendered_chars: row.rendered_chars,
        first_turn_prompt_tokens: row.first_turn_prompt_tokens,
        turn_count: row.turn_count,
        cache_ratio: row.cache_ratio,
        calls: row.calls,
        miscalibrated_sections: miscalibrated_sections(&row.budget),
    }
}

/// Sections whose measured rendered size exceeds their authored character budget.
///
/// Only the manifest's own `sections` (authored `budget_chars` per `source_kind`) and `blocks`
/// (measured `chars` per rendered section) are compared; tokens are never compared with
/// characters. When a recipe has several sections of one source kind, the largest authored
/// ceiling is used and the largest rendered block is compared against it.
fn miscalibrated_sections(budget: &Value) -> Vec<MiscalibratedSection> {
    use std::collections::BTreeMap;
    let Some(sections) = budget.get("sections").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut authored: BTreeMap<String, i64> = BTreeMap::new();
    for section in sections {
        let Some(source_kind) = section.get("source_kind").and_then(Value::as_str) else {
            continue;
        };
        let Some(budget_chars) = section.get("budget_chars").and_then(Value::as_i64) else {
            continue;
        };
        authored
            .entry(source_kind.to_owned())
            .and_modify(|current| *current = (*current).max(budget_chars))
            .or_insert(budget_chars);
    }
    if authored.is_empty() {
        return Vec::new();
    }
    let blocks = budget
        .get("blocks")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let mut measured: BTreeMap<String, i64> = BTreeMap::new();
    for block in blocks {
        let Some(source_kind) = block.get("source").and_then(Value::as_str) else {
            continue;
        };
        let Some(chars) = block.get("chars").and_then(Value::as_i64) else {
            continue;
        };
        measured
            .entry(source_kind.to_owned())
            .and_modify(|current| *current = (*current).max(chars))
            .or_insert(chars);
    }
    let mut out = Vec::new();
    for (source_kind, budget_chars) in authored {
        if let Some(&rendered_chars) = measured.get(&source_kind)
            && rendered_chars > budget_chars
        {
            out.push(MiscalibratedSection {
                source_kind,
                budget_chars,
                rendered_chars,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn miscalibration_compares_measured_chars_with_authored_section_budgets_only() {
        let budget = json!({
            "prompt_budget_chars": 10_000,
            "sections": [
                {"position": 1, "source_kind": "system", "required": true, "budget_chars": 100},
                {"position": 2, "source_kind": "knowledge", "required": false, "budget_chars": 400},
                {"position": 3, "source_kind": "memory", "required": false, "budget_chars": null}
            ],
            "blocks": [
                {"source": "system", "chars": 80, "volatile": false},
                {"source": "knowledge", "chars": 450, "volatile": true},
                {"source": "memory", "chars": 9_000, "volatile": true}
            ],
            "rendered_chars": 9_550
        });
        let rows = miscalibrated_sections(&budget);
        assert_eq!(
            rows,
            vec![MiscalibratedSection {
                source_kind: "knowledge".to_owned(),
                budget_chars: 400,
                rendered_chars: 450,
            }],
            "only the knowledge section is over its authored character budget"
        );
    }

    #[test]
    fn an_unbounded_or_absent_layout_never_flags() {
        assert!(miscalibrated_sections(&json!({})).is_empty());
        let unbounded = json!({
            "sections": [{"source_kind": "system", "budget_chars": null}],
            "blocks": [{"source": "system", "chars": 5000}]
        });
        assert!(miscalibrated_sections(&unbounded).is_empty());
    }
}
