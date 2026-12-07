//! QC over produced media (#1725, S9): the pure half of `produce.qc`.
//!
//! The render model produces evidence — a duration, a resolution, whether there is audio — and a
//! caller holds requirements. This module turns the two into a [`Report`] of findings and one
//! verdict, with no IO: the action handler collects the evidence, this module judges it.
//!
//! The evaluation is deterministic: findings follow the input evidence order, and each piece of
//! evidence is checked in the same fixed order (duration, width, height, audio). A requirement
//! that is present but was not measured is itself a finding (`not_measured`), because silence is
//! not a pass.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What a caller requires of the produced media.
///
/// Every field is optional: absent means "no requirement on this measure". [`Default`] therefore
/// accepts any evidence.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Requirements {
    pub min_duration_s: Option<f64>,
    pub max_duration_s: Option<f64>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub require_audio: Option<bool>,
}

/// What one job actually measured.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Evidence {
    pub job_id: String,
    pub kind: String,
    pub duration_s: Option<f64>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub has_audio: Option<bool>,
}

/// Read one evidence record from a job result document.
///
/// Duration comes from `duration_seconds` or `duration_s`. Resolution comes from the top level,
/// falling back to the first `video` stream in `streams`. Audio comes from an explicit
/// `has_audio`, otherwise from whether `streams` contains an `audio` stream; when neither is
/// present the measure stays `None`, which the evaluation reports rather than assuming.
pub fn evidence_from_result(job_id: &str, kind: &str, result: &Value) -> Evidence {
    let streams = result.get("streams").and_then(Value::as_array);
    let first_video = streams.and_then(|streams| {
        streams
            .iter()
            .find(|stream| stream.get("codec_type").and_then(Value::as_str) == Some("video"))
    });

    let duration_s = result
        .get("duration_seconds")
        .or_else(|| result.get("duration_s"))
        .and_then(Value::as_f64);
    let width = result.get("width").and_then(field_u32).or_else(|| {
        first_video
            .and_then(|stream| stream.get("width"))
            .and_then(field_u32)
    });
    let height = result.get("height").and_then(field_u32).or_else(|| {
        first_video
            .and_then(|stream| stream.get("height"))
            .and_then(field_u32)
    });

    let has_audio = match result.get("has_audio").and_then(Value::as_bool) {
        Some(explicit) => Some(explicit),
        None => streams.map(|streams| {
            streams
                .iter()
                .any(|stream| stream.get("codec_type").and_then(Value::as_str) == Some("audio"))
        }),
    };

    Evidence {
        job_id: job_id.to_owned(),
        kind: kind.to_owned(),
        duration_s,
        width,
        height,
        has_audio,
    }
}

fn field_u32(value: &Value) -> Option<u32> {
    if let Some(number) = value.as_u64() {
        return u32::try_from(number).ok();
    }
    value.as_f64().and_then(|number| {
        if number.is_finite() && (0.0..=f64::from(u32::MAX)).contains(&number) {
            Some(number as u32)
        } else {
            None
        }
    })
}

/// The single answer for one evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Verdict {
    Pass,
    Fail,
}

/// How strongly a finding bears on the verdict: only [`Severity::Error`] findings fail.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
}

/// One thing the evaluation observed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Finding {
    /// A stable machine code (`duration_below_min`, `resolution_mismatch`, ...).
    pub code: String,
    pub severity: Severity,
    pub message: String,
    /// The evidence record the finding came from; `None` when the finding is about the evidence
    /// set as a whole.
    pub job_id: Option<String>,
}

/// The evaluation outcome: one verdict, its findings, and the evidence judged.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Report {
    pub verdict: Verdict,
    pub findings: Vec<Finding>,
    pub evidence: Vec<Evidence>,
}

/// Judge `evidence` against `requirements`.
///
/// Empty evidence always fails with `evidence_unavailable`: a pass over nothing would claim more
/// than was measured. Otherwise every required measure that is absent is `not_measured`, and
/// every measured value outside its requirement is its own finding. The verdict is
/// [`Verdict::Fail`] iff at least one finding has [`Severity::Error`].
pub fn evaluate(evidence: &[Evidence], requirements: &Requirements) -> Report {
    if evidence.is_empty() {
        return Report {
            verdict: Verdict::Fail,
            findings: vec![Finding {
                code: "evidence_unavailable".to_owned(),
                severity: Severity::Error,
                message: "no evidence was supplied".to_owned(),
                job_id: None,
            }],
            evidence: Vec::new(),
        };
    }

    let duration_required =
        requirements.min_duration_s.is_some() || requirements.max_duration_s.is_some();
    let mut findings = Vec::new();

    for item in evidence {
        let job_id = Some(item.job_id.clone());
        let subject = format!("{} {}", item.job_id, item.kind);

        if duration_required {
            match item.duration_s {
                None => findings.push(not_measured(&subject, "duration", job_id.clone())),
                Some(duration) => {
                    if let Some(min) = requirements.min_duration_s {
                        if duration < min {
                            findings.push(Finding {
                                code: "duration_below_min".to_owned(),
                                severity: Severity::Error,
                                message: format!(
                                    "{subject}: duration {duration}s is below the minimum {min}s"
                                ),
                                job_id: job_id.clone(),
                            });
                        }
                    }
                    if let Some(max) = requirements.max_duration_s {
                        if duration > max {
                            findings.push(Finding {
                                code: "duration_above_max".to_owned(),
                                severity: Severity::Error,
                                message: format!(
                                    "{subject}: duration {duration}s is above the maximum {max}s"
                                ),
                                job_id: job_id.clone(),
                            });
                        }
                    }
                }
            }
        }

        if let Some(required) = requirements.width {
            match item.width {
                None => findings.push(not_measured(&subject, "width", job_id.clone())),
                Some(actual) if actual != required => findings.push(resolution_mismatch(
                    &subject,
                    "width",
                    required,
                    actual,
                    job_id.clone(),
                )),
                Some(_) => {}
            }
        }

        if let Some(required) = requirements.height {
            match item.height {
                None => findings.push(not_measured(&subject, "height", job_id.clone())),
                Some(actual) if actual != required => findings.push(resolution_mismatch(
                    &subject,
                    "height",
                    required,
                    actual,
                    job_id.clone(),
                )),
                Some(_) => {}
            }
        }

        if requirements.require_audio == Some(true) {
            match item.has_audio {
                None => findings.push(not_measured(&subject, "audio", job_id.clone())),
                Some(false) => findings.push(Finding {
                    code: "audio_missing".to_owned(),
                    severity: Severity::Error,
                    message: format!("{subject}: audio is required but the media has none"),
                    job_id: job_id.clone(),
                }),
                Some(true) => {}
            }
        }
    }

    let verdict = if findings
        .iter()
        .any(|finding| finding.severity == Severity::Error)
    {
        Verdict::Fail
    } else {
        Verdict::Pass
    };

    Report {
        verdict,
        findings,
        evidence: evidence.to_vec(),
    }
}

fn not_measured(subject: &str, measure: &str, job_id: Option<String>) -> Finding {
    Finding {
        code: "not_measured".to_owned(),
        severity: Severity::Error,
        message: format!("{subject}: {measure} was not measured"),
        job_id,
    }
}

fn resolution_mismatch(
    subject: &str,
    axis: &str,
    required: u32,
    actual: u32,
    job_id: Option<String>,
) -> Finding {
    Finding {
        code: "resolution_mismatch".to_owned(),
        severity: Severity::Error,
        message: format!("{subject}: {axis} {actual} does not match the required {required}"),
        job_id,
    }
}
