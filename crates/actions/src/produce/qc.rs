//! `produce.qc` — judge produced media's measurements against the caller's requirements (#1725 P7).
//!
//! The action collects what the media jobs actually reported; `conveyor-produce::qc` does the
//! judging, so the same evidence and requirements always produce the same verdict. Evidence comes
//! from the latest runner attempt of each named job. An attempt that never reported a result is a
//! finding (`evidence_unavailable`) and a job of a non-media kind is `unsupported_evidence`; both
//! are 200 responses that fail the verdict, because a retryable 5xx would re-run a read that can
//! only answer the same way. Only a database error is a 5xx.
//!
//! The wire schemas are mirrored here rather than derived on the pure types: `conveyor-produce`
//! stays free of `schemars`, and every action in this family keeps its shape in this crate.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use conveyor_produce::qc as pure;
use conveyor_store as store;

use crate::{ActionError, FieldError, HandlerCtx};

/// A verdict over nothing is not an evaluation, and an unbounded list is a scan.
const MIN_JOBS: usize = 1;
const MAX_JOBS: usize = 32;

/// The job kinds that measure media; any other kind carries no QC evidence.
const EVIDENCE_KINDS: [&str; 3] = [
    "media.probe_video",
    "media.analyze_video",
    "media.analyze_audio",
];

/// The attempt statuses whose `result` is a completed measurement.
const COMPLETED: [&str; 2] = ["reported", "succeeded"];

/// What the caller asks for.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct QcIn {
    /// The media jobs whose latest attempt reported the measurements.
    pub jobs: Vec<Uuid>,
    /// What the caller requires; absent requirements accept any measurements.
    #[serde(default)]
    pub requirements: QcRequirements,
}

/// The caller's requirements on the produced media, mapped to `conveyor_produce::qc::Requirements`.
///
/// Every field is optional: absent means "no requirement on this measure".
#[derive(Debug, Clone, Default, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct QcRequirements {
    /// The shortest acceptable duration, in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_duration_s: Option<f64>,
    /// The longest acceptable duration, in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_duration_s: Option<f64>,
    /// The required pixel width.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    /// The required pixel height.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    /// Whether the media must carry audio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_audio: Option<bool>,
}

impl From<QcRequirements> for pure::Requirements {
    fn from(requirements: QcRequirements) -> Self {
        Self {
            min_duration_s: requirements.min_duration_s,
            max_duration_s: requirements.max_duration_s,
            width: requirements.width,
            height: requirements.height,
            require_audio: requirements.require_audio,
        }
    }
}

/// The single answer for one evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum QcVerdict {
    Pass,
    Fail,
}

impl From<pure::Verdict> for QcVerdict {
    fn from(verdict: pure::Verdict) -> Self {
        match verdict {
            pure::Verdict::Pass => Self::Pass,
            pure::Verdict::Fail => Self::Fail,
        }
    }
}

/// How strongly a finding bears on the verdict: only `error` findings fail.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum QcSeverity {
    Error,
    Warning,
}

impl From<pure::Severity> for QcSeverity {
    fn from(severity: pure::Severity) -> Self {
        match severity {
            pure::Severity::Error => Self::Error,
            pure::Severity::Warning => Self::Warning,
        }
    }
}

/// One thing the evaluation observed.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct QcFindingOut {
    /// A stable machine code (`duration_below_min`, `evidence_unavailable`, ...).
    pub code: String,
    pub severity: QcSeverity,
    pub message: String,
    /// The job the finding came from; absent when it is about the evidence set as a whole.
    pub job_id: Option<String>,
}

impl From<pure::Finding> for QcFindingOut {
    fn from(finding: pure::Finding) -> Self {
        Self {
            code: finding.code,
            severity: finding.severity.into(),
            message: finding.message,
            job_id: finding.job_id,
        }
    }
}

/// One job's measured evidence, as judged.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct QcEvidenceOut {
    pub job_id: String,
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_s: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_audio: Option<bool>,
}

impl From<pure::Evidence> for QcEvidenceOut {
    fn from(evidence: pure::Evidence) -> Self {
        Self {
            job_id: evidence.job_id,
            kind: evidence.kind,
            duration_s: evidence.duration_s,
            width: evidence.width,
            height: evidence.height,
            has_audio: evidence.has_audio,
        }
    }
}

/// The evaluation outcome: one verdict, its findings, and the evidence judged.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct QcOut {
    pub verdict: QcVerdict,
    pub findings: Vec<QcFindingOut>,
    pub evidence: Vec<QcEvidenceOut>,
}

#[crate::action(
    name = "produce.qc",
    version = 1,
    kind = "internal",
    scopes = ["jobs:read"],
    idempotent = true,
    timeout_ms = 30_000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn produce_qc(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: QcIn,
) -> Result<QcOut, ActionError> {
    if input.jobs.is_empty() {
        return Err(invalid(
            "jobs",
            "too_few",
            format!("an evaluation needs at least {MIN_JOBS} job"),
        ));
    }
    if input.jobs.len() > MAX_JOBS {
        return Err(invalid(
            "jobs",
            "too_many",
            format!("an evaluation carries at most {MAX_JOBS} jobs"),
        ));
    }
    let mut seen = HashSet::with_capacity(input.jobs.len());
    for job_id in &input.jobs {
        if !seen.insert(*job_id) {
            return Err(invalid(
                "jobs",
                "duplicate",
                format!("job {job_id} is listed more than once"),
            ));
        }
    }

    let mut evidence = Vec::with_capacity(input.jobs.len());
    let mut findings = Vec::new();
    for job_id in &input.jobs {
        let job = store::jobs::get_tx(&mut *tx, ctx.tenant, *job_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, %job_id, "produce.qc: read the job");
                ActionError::internal()
            })?;
        let Some(job) = job else {
            findings.push(QcFindingOut {
                code: "evidence_unavailable".to_owned(),
                severity: QcSeverity::Error,
                message: format!("{job_id}: no job in this tenant"),
                job_id: Some(job_id.to_string()),
            });
            continue;
        };
        if !EVIDENCE_KINDS.contains(&job.kind.as_str()) {
            findings.push(QcFindingOut {
                code: "unsupported_evidence".to_owned(),
                severity: QcSeverity::Error,
                message: format!(
                    "{job_id} {}: not a media evidence job (expected one of {})",
                    job.kind,
                    EVIDENCE_KINDS.join(", ")
                ),
                job_id: Some(job_id.to_string()),
            });
        }
        let run = store::runner::latest_tx(&mut *tx, ctx.tenant, *job_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, %job_id, "produce.qc: read the job's latest run");
                ActionError::internal()
            })?;
        let result = run.and_then(|run| {
            if COMPLETED.contains(&run.status.as_str()) {
                run.result
            } else {
                None
            }
        });
        match result {
            Some(result) => evidence.push(pure::evidence_from_result(
                &job_id.to_string(),
                &job.kind,
                &result,
            )),
            None => findings.push(QcFindingOut {
                code: "evidence_unavailable".to_owned(),
                severity: QcSeverity::Error,
                message: format!(
                    "{job_id} {}: the latest attempt reported no result",
                    job.kind
                ),
                job_id: Some(job_id.to_string()),
            }),
        }
    }

    let report = pure::evaluate(&evidence, &input.requirements.into());
    let mut out_findings: Vec<QcFindingOut> = report
        .findings
        .into_iter()
        .map(QcFindingOut::from)
        .collect();
    out_findings.extend(findings);
    // The pure verdict only sees the pure findings; the action-side findings (a missing job, an
    // unreadable result, an unsupported kind) are errors too and must fail the verdict.
    let verdict = if out_findings
        .iter()
        .any(|finding| finding.severity == QcSeverity::Error)
    {
        QcVerdict::Fail
    } else {
        QcVerdict::Pass
    };

    Ok(QcOut {
        verdict,
        findings: out_findings,
        evidence: report
            .evidence
            .into_iter()
            .map(QcEvidenceOut::from)
            .collect(),
    })
}

/// A 422 with one field error, matching the family's other surfaces.
fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}
