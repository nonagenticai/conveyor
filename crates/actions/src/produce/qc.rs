//! `produce.qc` — judge produced media's measurements and stored deck documents against the
//! caller's requirements (#1725 P7; GTM G3 deck-output QC and direct-invocation persistence).
//!
//! For media the action collects what the media jobs actually reported; `conveyor-produce::qc`
//! does the judging, so the same evidence and requirements always produce the same verdict.
//! Evidence comes from the latest runner attempt of each named job. An attempt that never
//! reported a result is a finding (`evidence_unavailable`) and a job of a non-media kind is
//! `unsupported_evidence`; both are 200 responses that fail the verdict, because a retryable 5xx
//! would re-run a read that can only answer the same way. Only a database error is a 5xx.
//!
//! For deck outputs the action reads the stored `document_id` returned by `decks.render` /
//! `produce.deck` (`as: "document"`) or `media.generate_deck` and derives the document's format,
//! byte length, SHA-256 and slide/page count from the stored bytes. The supported deck output
//! content types are PPTX, POTX, PDF, the PNG ZIP and the THMX theme package. A missing document,
//! missing bytes or a non-deck content type is an `evidence_unavailable` /
//! `unsupported_evidence` finding; `min_slides`/`max_slides` requirements fail the verdict with
//! `slides_below_min`/`slides_above_max` or `not_measured` when the slide count cannot be read.
//!
//! Inside a procedure run the engine stores the returned `QcOut` on `run_step.output`. A direct
//! invocation outside a procedure step additionally persists the verdict, findings and judged
//! evidence as one append-only `produce_qc_result` row (`migrations/0282_produce_qc_result.sql`),
//! optionally anchored to a tenant project (`project_id`), so the read model sees direct results
//! with the same honest shape as run-step findings.
//!
//! The wire schemas are mirrored here rather than derived on the pure types: `conveyor-produce`
//! stays free of `schemars`, and every action in this family keeps its shape in this crate.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use conveyor_produce::qc as pure;
use conveyor_store as store;

use crate::documents::actions::fetch_bytes;
use crate::spec::sha256_hex;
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

/// The OOXML presentation content type (`decks.render` / `produce.deck` / `media.generate_deck`).
const PPTX_MEDIA_TYPE: &str =
    "application/vnd.openxmlformats-officedocument.presentationml.presentation";
/// The PowerPoint template content type (`produce.deck` / `decks.render` format `potx`).
const POTX_MEDIA_TYPE: &str =
    "application/vnd.openxmlformats-officedocument.presentationml.template";
/// A PDF deck output.
const PDF_MEDIA_TYPE: &str = "application/pdf";
/// The PNG-per-slide ZIP deck output.
const ZIP_MEDIA_TYPE: &str = "application/zip";
/// The Office theme package (`thmx`) deck output.
const THMX_MEDIA_TYPE: &str = "application/vnd.ms-officetheme";

/// The content types a deck output document can carry.
const DECK_CONTENT_TYPES: [&str; 5] = [
    PPTX_MEDIA_TYPE,
    POTX_MEDIA_TYPE,
    PDF_MEDIA_TYPE,
    ZIP_MEDIA_TYPE,
    THMX_MEDIA_TYPE,
];

/// What the caller asks for.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct QcIn {
    /// The media jobs whose latest attempt reported the measurements.
    #[serde(default)]
    pub jobs: Vec<Uuid>,
    /// The stored deck output documents to judge: the `document_id` returned by `decks.render` /
    /// `produce.deck` with `as: "document"`, or by `media.generate_deck`.
    #[serde(default)]
    pub deck_documents: Vec<Uuid>,
    /// Optional project anchor for a direct invocation; the persisted result is readable under
    /// this project. Validated in the caller's tenant; absent leaves the result tenant-scoped
    /// only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<Uuid>,
    /// What the caller requires of the produced media; absent requirements accept any
    /// measurements.
    #[serde(default)]
    pub requirements: QcRequirements,
    /// What the caller requires of the deck outputs; absent requirements accept any slide count.
    #[serde(default)]
    pub deck_requirements: QcDeckRequirements,
}

/// The caller's requirements on the produced media, mapped to `conveyor_produce::qc::Requirements`.
///
/// Every field is optional: absent means "no requirement on this measure".
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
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

/// The caller's requirements on a deck output's slide/page count.
#[derive(Debug, Clone, Default, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct QcDeckRequirements {
    /// The fewest acceptable slides/pages.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_slides: Option<u32>,
    /// The most acceptable slides/pages.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_slides: Option<u32>,
}

/// The single answer for one evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum QcVerdict {
    Pass,
    Fail,
}

impl QcVerdict {
    /// The wire name, echoing the enum's lowercase serialisation.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Fail => "fail",
        }
    }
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
    /// A stable machine code (`duration_below_min`, `evidence_unavailable`, …).
    pub code: String,
    pub severity: QcSeverity,
    pub message: String,
    /// The job the finding came from; absent when it is about the evidence set as a whole.
    pub job_id: Option<String>,
    /// The deck document the finding came from; absent for media-job findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_id: Option<String>,
}

impl From<pure::Finding> for QcFindingOut {
    fn from(finding: pure::Finding) -> Self {
        Self {
            code: finding.code,
            severity: finding.severity.into(),
            message: finding.message,
            job_id: finding.job_id,
            document_id: None,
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

/// One stored deck output's evidence, as judged.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct QcDeckEvidenceOut {
    /// The stored deck output document id.
    pub document_id: String,
    /// The document's stored content type (PPTX, POTX, PDF, PNG ZIP or THMX).
    pub content_type: String,
    /// The stored byte length.
    pub bytes: u64,
    /// The slide/page count derived from the bytes; absent when the format cannot be counted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slides: Option<u32>,
    /// SHA-256 of the stored bytes, lowercase hex.
    pub sha256: String,
}

/// The evaluation outcome: one verdict, its findings, and the evidence judged.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct QcOut {
    pub verdict: QcVerdict,
    pub findings: Vec<QcFindingOut>,
    pub evidence: Vec<QcEvidenceOut>,
    /// The judged deck output evidence; absent for a media-only evaluation.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub decks: Vec<QcDeckEvidenceOut>,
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
    let total = input.jobs.len() + input.deck_documents.len();
    if total < MIN_JOBS {
        return Err(invalid(
            "jobs",
            "too_few",
            format!("an evaluation needs at least {MIN_JOBS} job or deck document"),
        ));
    }
    if total > MAX_JOBS {
        return Err(invalid(
            "jobs",
            "too_many",
            format!("an evaluation carries at most {MAX_JOBS} jobs and deck documents"),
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
    let mut seen_decks = HashSet::with_capacity(input.deck_documents.len());
    for document_id in &input.deck_documents {
        if !seen_decks.insert(*document_id) {
            return Err(invalid(
                "deck_documents",
                "duplicate",
                format!("deck document {document_id} is listed more than once"),
            ));
        }
    }
    if let Some(project_id) = input.project_id {
        let exists = store::campaign::project_exists_tx(&mut *tx, ctx.tenant, project_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, %project_id, "produce.qc: read the project anchor");
                ActionError::internal()
            })?;
        if !exists {
            return Err(ActionError::resource_not_found("such project"));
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
                document_id: None,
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
                document_id: None,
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
                document_id: None,
            }),
        }
    }

    let mut deck_evidence = Vec::with_capacity(input.deck_documents.len());
    for document_id in &input.deck_documents {
        let record = store::document::get_document_tx(&mut *tx, ctx.tenant, *document_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, %document_id, "produce.qc: read the deck document");
                ActionError::internal()
            })?;
        let Some(record) = record else {
            findings.push(QcFindingOut {
                code: "evidence_unavailable".to_owned(),
                severity: QcSeverity::Error,
                message: format!("{document_id}: no document in this tenant"),
                job_id: None,
                document_id: Some(document_id.to_string()),
            });
            continue;
        };
        let content_type = record
            .meta
            .get("content_type")
            .and_then(Value::as_str)
            .unwrap_or("application/octet-stream")
            .to_owned();
        if record.status != "active" || record.object_key.is_none() || record.content_hash.is_none()
        {
            findings.push(QcFindingOut {
                code: "evidence_unavailable".to_owned(),
                severity: QcSeverity::Error,
                message: format!("{document_id}: the document has no active stored bytes"),
                job_id: None,
                document_id: Some(document_id.to_string()),
            });
            continue;
        }
        if !DECK_CONTENT_TYPES.contains(&content_type.as_str()) {
            findings.push(QcFindingOut {
                code: "unsupported_evidence".to_owned(),
                severity: QcSeverity::Error,
                message: format!(
                    "{document_id} {content_type}: not a deck output document (expected one of {})",
                    DECK_CONTENT_TYPES.join(", ")
                ),
                job_id: None,
                document_id: Some(document_id.to_string()),
            });
            continue;
        }
        let loaded = match fetch_bytes(&mut *tx, ctx.tenant, *document_id, "produce.qc").await {
            Ok(loaded) => loaded,
            Err(error) if error.status == 404 => {
                findings.push(QcFindingOut {
                    code: "evidence_unavailable".to_owned(),
                    severity: QcSeverity::Error,
                    message: format!("{document_id}: the document's stored bytes are unavailable"),
                    job_id: None,
                    document_id: Some(document_id.to_string()),
                });
                continue;
            }
            Err(error) => return Err(error),
        };
        let slides = deck_slides(&content_type, &loaded.bytes);
        deck_evidence.push(QcDeckEvidenceOut {
            document_id: document_id.to_string(),
            content_type,
            bytes: loaded.bytes.len() as u64,
            slides,
            sha256: sha256_hex(&loaded.bytes),
        });
    }

    let has_media_requirements = input.requirements != QcRequirements::default();
    let report = if input.jobs.is_empty() && !has_media_requirements {
        pure::Report {
            verdict: pure::Verdict::Pass,
            findings: Vec::new(),
            evidence: Vec::new(),
        }
    } else {
        pure::evaluate(&evidence, &input.requirements.into())
    };
    let mut out_findings: Vec<QcFindingOut> = report
        .findings
        .into_iter()
        .map(QcFindingOut::from)
        .collect();
    out_findings.extend(findings);
    for deck in &deck_evidence {
        judge_deck(&mut out_findings, deck, &input.deck_requirements);
    }
    // The pure verdict only sees the pure findings; the action-side findings (a missing job, an
    // unreadable result, an unsupported kind, a deck requirement failure) are errors too and
    // must fail the verdict.
    let verdict = if out_findings
        .iter()
        .any(|finding| finding.severity == QcSeverity::Error)
    {
        QcVerdict::Fail
    } else {
        QcVerdict::Pass
    };

    let out = QcOut {
        verdict,
        findings: out_findings,
        evidence: report
            .evidence
            .into_iter()
            .map(QcEvidenceOut::from)
            .collect(),
        decks: deck_evidence,
    };

    // A procedure step already keeps the QcOut on run_step.output; a direct invocation outside
    // a procedure step persists the same shape in the append-only read model.
    if ctx
        .usage
        .as_ref()
        .and_then(|usage| usage.run_step_id)
        .is_none()
    {
        let findings = serde_json::to_value(&out.findings).map_err(|error| {
            tracing::error!(%error, "produce.qc: serialize findings");
            ActionError::internal()
        })?;
        let evidence = serde_json::to_value(&out.evidence).map_err(|error| {
            tracing::error!(%error, "produce.qc: serialize evidence");
            ActionError::internal()
        })?;
        let decks = serde_json::to_value(&out.decks).map_err(|error| {
            tracing::error!(%error, "produce.qc: serialize deck evidence");
            ActionError::internal()
        })?;
        store::qc_read::insert_direct_qc_result_tx(
            &mut *tx,
            store::qc_read::NewDirectQcResult {
                tenant: ctx.tenant,
                project_id: input.project_id,
                request_id: ctx.request_id.as_deref(),
                actor_id: (!ctx.actor_id.is_nil()).then_some(ctx.actor_id),
                verdict: out.verdict.as_str(),
                findings: &findings,
                evidence: &evidence,
                decks: &decks,
            },
        )
        .await
        .map_err(|error| {
            tracing::error!(%error, "produce.qc: persist the direct invocation result");
            ActionError::internal()
        })?;
    }

    Ok(out)
}

/// Judge one deck evidence record against the caller's slide requirements.
fn judge_deck(
    findings: &mut Vec<QcFindingOut>,
    evidence: &QcDeckEvidenceOut,
    requirements: &QcDeckRequirements,
) {
    if requirements.min_slides.is_none() && requirements.max_slides.is_none() {
        return;
    }
    let subject = format!("{} {}", evidence.document_id, evidence.content_type);
    let document_id = Some(evidence.document_id.clone());
    match evidence.slides {
        None => findings.push(QcFindingOut {
            code: "not_measured".to_owned(),
            severity: QcSeverity::Error,
            message: format!("{subject}: slides was not measured"),
            job_id: None,
            document_id,
        }),
        Some(slides) => {
            if let Some(min) = requirements.min_slides.filter(|min| slides < *min) {
                findings.push(QcFindingOut {
                    code: "slides_below_min".to_owned(),
                    severity: QcSeverity::Error,
                    message: format!("{subject}: {slides} slide(s) is below the minimum {min}"),
                    job_id: None,
                    document_id: document_id.clone(),
                });
            }
            if let Some(max) = requirements.max_slides.filter(|max| slides > *max) {
                findings.push(QcFindingOut {
                    code: "slides_above_max".to_owned(),
                    severity: QcSeverity::Error,
                    message: format!("{subject}: {slides} slide(s) is above the maximum {max}"),
                    job_id: None,
                    document_id,
                });
            }
        }
    }
}

/// Derive the slide/page count from a deck output's stored bytes.
///
/// PPTX/POTX are stored ZIP packages: slide parts are `ppt/slides/slideN.xml`. The `png` deck
/// format is a stored ZIP of `slide-N.png` entries. A PDF counts its page objects. A theme
/// package (`thmx`) carries no slides.
fn deck_slides(content_type: &str, bytes: &[u8]) -> Option<u32> {
    match content_type {
        PPTX_MEDIA_TYPE | POTX_MEDIA_TYPE => zip_entry_names(bytes).map(|names| {
            names
                .iter()
                .filter(|name| is_slide_xml(name))
                .count()
                .min(u32::MAX as usize) as u32
        }),
        ZIP_MEDIA_TYPE => zip_entry_names(bytes).map(|names| {
            names
                .iter()
                .filter(|name| is_slide_png(name))
                .count()
                .min(u32::MAX as usize) as u32
        }),
        PDF_MEDIA_TYPE => Some(pdf_pages(bytes)),
        THMX_MEDIA_TYPE => Some(0),
        _ => None,
    }
}

fn is_slide_xml(name: &str) -> bool {
    let Some(rest) = name.strip_prefix("ppt/slides/slide") else {
        return false;
    };
    let Some(number) = rest.strip_suffix(".xml") else {
        return false;
    };
    !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit())
}

fn is_slide_png(name: &str) -> bool {
    let Some(rest) = name.strip_prefix("slide-") else {
        return false;
    };
    let Some(number) = rest.strip_suffix(".png") else {
        return false;
    };
    !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit())
}

fn pdf_pages(bytes: &[u8]) -> u32 {
    let text = String::from_utf8_lossy(bytes);
    let pages = text
        .matches("/Type /Page")
        .count()
        .saturating_sub(text.matches("/Type /Pages").count());
    u32::try_from(pages).unwrap_or(u32::MAX)
}

/// The entry names of a stored ZIP archive written by `conveyor-deck` (local headers, in order).
fn zip_entry_names(bytes: &[u8]) -> Option<Vec<String>> {
    const LOCAL_FILE_HEADER_SIGNATURE: [u8; 4] = [0x50, 0x4b, 0x03, 0x04];
    let mut names = Vec::new();
    let mut at = 0usize;
    while at + 30 <= bytes.len() {
        if bytes[at..at + 4] != LOCAL_FILE_HEADER_SIGNATURE {
            break;
        }
        let size = u32::from_le_bytes([
            bytes[at + 18],
            bytes[at + 19],
            bytes[at + 20],
            bytes[at + 21],
        ]) as usize;
        let name_len = u16::from_le_bytes([bytes[at + 26], bytes[at + 27]]) as usize;
        let extra = u16::from_le_bytes([bytes[at + 28], bytes[at + 29]]) as usize;
        let name_at = at + 30;
        let data_at = name_at.checked_add(name_len)?.checked_add(extra)?;
        let end = data_at.checked_add(size)?;
        if end > bytes.len() {
            return None;
        }
        let name = std::str::from_utf8(&bytes[name_at..name_at + name_len]).ok()?;
        names.push(name.to_owned());
        at = end;
    }
    if names.is_empty() { None } else { Some(names) }
}

/// A 422 with one field error, matching the family's other surfaces.
fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}
