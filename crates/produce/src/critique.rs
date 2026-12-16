//! Critique and QA gates (M5T U5, conveyor#2481).
//!
//! A critique stage row carries its authored criteria, lens, thresholds, findings shape and a
//! typed gate code. This module is the pure decision half: it reads the authored threshold and
//! gate code from the row's `params`, judges a critique outcome against them, and returns a
//! [`GateRefusal`] naming the row's typed code and every finding — a failing critique is never a
//! silent pass. The actions and the process engine own collection and persistence.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::qc;

/// The authored thresholds a critique row carries.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Thresholds {
    /// The minimum score a critique must reach.
    pub min_score: f64,
    /// The finding severity that blocks a critique when present (default: `error`).
    #[serde(default)]
    pub fail_on: Option<String>,
}

/// One finding a critique reports.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CritiqueFinding {
    /// The stable machine code of the finding.
    pub code: String,
    /// The finding's severity (`error`, `warning`, ...).
    #[serde(default)]
    pub severity: String,
    /// The human-readable finding message.
    #[serde(default)]
    pub message: String,
}

/// What one critique evaluation produced.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Critique {
    /// The critique's verdict (`pass` or `fail`).
    pub verdict: String,
    /// The critique's score in `[0, 1]`.
    pub score: f64,
    /// The findings the critique recorded.
    #[serde(default)]
    pub findings: Vec<CritiqueFinding>,
}

impl Critique {
    /// Read a `produce.qc` report into the shared critique shape.
    ///
    /// A passing report scores `1.0`; a failing report scores `0.0`, below every positive row
    /// threshold, and carries every QC finding with its error/warning severity.
    pub fn from_qc(report: &qc::Report) -> Self {
        let verdict = match report.verdict {
            qc::Verdict::Pass => "pass",
            qc::Verdict::Fail => "fail",
        };
        let score = match report.verdict {
            qc::Verdict::Pass => 1.0,
            qc::Verdict::Fail => 0.0,
        };
        let findings = report
            .findings
            .iter()
            .map(|finding| CritiqueFinding {
                code: finding.code.clone(),
                severity: match finding.severity {
                    qc::Severity::Error => "error",
                    qc::Severity::Warning => "warning",
                }
                .to_owned(),
                message: finding.message.clone(),
            })
            .collect();
        Self {
            verdict: verdict.to_owned(),
            score,
            findings,
        }
    }

    /// Whether the critique itself recorded a failing verdict.
    pub fn failed(&self) -> bool {
        !matches!(
            self.verdict.trim().to_ascii_lowercase().as_str(),
            "pass" | "passed" | "ok"
        )
    }
}

/// A typed refusal from a critique gate.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{code}: {detail}")]
pub struct GateRefusal {
    /// The row's or procedure's typed gate code.
    pub code: String,
    /// The finding codes the refusal names.
    pub finding_codes: Vec<String>,
    /// A human-readable summary naming the threshold and every finding.
    pub detail: String,
}

/// The gate's verdict.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateOutcome {
    /// The critique cleared its threshold and recorded no blocking finding.
    Pass,
    /// The critique failed; delivery stops with this typed refusal.
    Refused(GateRefusal),
}

impl GateOutcome {
    /// The run status a gate records: a refusal never leaves a run succeeded.
    pub fn run_status(&self) -> &'static str {
        match self {
            Self::Pass => "succeeded",
            Self::Refused(_) => "failed",
        }
    }

    /// The refusal when the gate failed.
    pub fn refusal(&self) -> Option<&GateRefusal> {
        match self {
            Self::Pass => None,
            Self::Refused(refusal) => Some(refusal),
        }
    }
}

/// Read the authored thresholds from a stage row's `params`.
pub fn thresholds_from_params(params: &Value) -> Option<Thresholds> {
    params
        .get("thresholds")
        .cloned()
        .and_then(|thresholds| serde_json::from_value(thresholds).ok())
}

/// Read the authored typed gate code from a stage row's or procedure's `params`.
pub fn gate_code_from_params(params: &Value) -> Option<String> {
    params
        .get("gate_code")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|code| !code.is_empty())
        .map(str::to_owned)
}

/// Evaluate `critique` against the row's authored thresholds and typed gate code.
///
/// The gate refuses when the critique's verdict is not `pass`, when its score is below the
/// row's `thresholds.min_score`, or when any finding carries a blocking severity (an `error`,
/// or the row's declared `fail_on`). The refusal carries the row's typed `gate_code` and names
/// every finding code — the detail lists them so the failure is never silent.
pub fn evaluate_gate(params: &Value, critique: &Critique) -> GateOutcome {
    let Some(thresholds) = thresholds_from_params(params) else {
        let code =
            gate_code_from_params(params).unwrap_or_else(|| "critique_gate_invalid".to_owned());
        return GateOutcome::Refused(GateRefusal {
            code,
            finding_codes: Vec::new(),
            detail: "the row carries no readable thresholds".to_owned(),
        });
    };
    let code = gate_code_from_params(params).unwrap_or_else(|| "critique_gate_failed".to_owned());
    let fail_on = thresholds.fail_on.as_deref().unwrap_or("error");
    let blocking = critique.findings.iter().any(|finding| {
        let severity = finding.severity.trim();
        matches!(
            severity.to_ascii_lowercase().as_str(),
            "error" | "high" | "critical" | "blocking"
        ) || (!fail_on.is_empty() && severity.eq_ignore_ascii_case(fail_on))
    });
    let below_floor = critique.score + f64::EPSILON < thresholds.min_score;

    if !critique.failed() && !below_floor && !blocking {
        return GateOutcome::Pass;
    }

    let finding_codes: Vec<String> = critique
        .findings
        .iter()
        .map(|finding| finding.code.clone())
        .collect();
    let detail = if critique.findings.is_empty() {
        format!(
            "score {:.2} is below the threshold {:.2}",
            critique.score, thresholds.min_score
        )
    } else {
        let findings: Vec<String> = critique
            .findings
            .iter()
            .map(|finding| {
                if finding.message.trim().is_empty() {
                    format!("{} ({})", finding.code, finding.severity)
                } else {
                    format!(
                        "{} ({}): {}",
                        finding.code, finding.severity, finding.message
                    )
                }
            })
            .collect();
        format!(
            "score {:.2}, threshold {:.2}; findings: {}",
            critique.score,
            thresholds.min_score,
            findings.join("; ")
        )
    };

    GateOutcome::Refused(GateRefusal {
        code,
        finding_codes,
        detail,
    })
}
