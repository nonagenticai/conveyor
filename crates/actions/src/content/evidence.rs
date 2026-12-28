#![forbid(unsafe_code)]
//! CONTENT WP1 (conveyor#2941) — the evidence ledger, pinned ingest and superseding corrections.
//!
//! Two tenant-scoped, versioned conveyor documents ground the content core:
//!
//! * `content.evidence_ledger/1` (stored under `document.meta.evidence_ledger`) records pinned
//!   committed `sources`, `claims`, `decisions`, `benchmarks`, `leaderboards`, typed
//!   `open_questions` and the `audit_trace` of corrections applied to it.
//! * `content.architecture_audit/1` (stored under `document.meta.architecture_audit`) records
//!   `target_commits`, `decisions`, `corrections` and `open_questions`.
//!
//! `content.evidence_ingest` reads pinned repository paths at a full 40-hex commit through the
//! existing [`GitHub`] transport using the tenant's sealed `github.token` secret. A missing path
//! is a typed absence recorded as an open question — never invented data. The write is
//! idempotent by content hash: the ledger document id is content-addressed over the tenant and
//! the ledger content hash (excluding the retrieval timestamp), so a repeated ingest returns the
//! existing document.
//!
//! `content.evidence_revise` applies a grounding audit's corrections to a ledger: an unknown
//! claim or an evidence-free correction is refused with a typed 422 and leaves the ledger
//! untouched; a valid correction writes a new ledger revision that marks the old claim
//! `superseded`, appends the corrected claim with its `supersedes` link and evidence, and
//! records an audit trace. [`claim_is_citable`] and [`assert_claim_citable`] expose the evidence
//! precedence rule so future content checks reuse the same refusal.

use std::collections::BTreeSet;

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_store as store;
use conveyor_store::document::{DocumentPatch, NewDocument};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::integrations::github::{GitHub, GitHubError};
use crate::integrations::research_evidence::{GITHUB_TOKEN_SECRET, is_full_sha, parse_repo};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::{FieldError, sha256_hex};

/// The evidence-ledger document schema marker.
pub const EVIDENCE_LEDGER_SCHEMA: &str = "content.evidence_ledger/1";
/// The grounding-audit document schema marker.
pub const ARCHITECTURE_AUDIT_SCHEMA: &str = "content.architecture_audit/1";
/// The `document.meta` key carrying the structured evidence ledger.
pub const EVIDENCE_LEDGER_KEY: &str = "evidence_ledger";
/// The `document.meta` key carrying the structured architecture audit.
pub const ARCHITECTURE_AUDIT_KEY: &str = "architecture_audit";

// ── the schemas ──────────────────────────────────────────────────────────────────────────

/// The kind of a pinned evidence source.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceSourceKind {
    /// A file read from a pinned repository commit.
    RepoFile,
    /// A committed benchmark record.
    BenchmarkRecord,
    /// A pinned leaderboard CSV document.
    LeaderboardCsv,
    /// A captured web document.
    Web,
}

impl EvidenceSourceKind {
    /// The wire spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::RepoFile => "repo_file",
            Self::BenchmarkRecord => "benchmark_record",
            Self::LeaderboardCsv => "leaderboard_csv",
            Self::Web => "web",
        }
    }
}

/// The lifecycle state of a claim in an evidence ledger.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ClaimStatus {
    /// Verified against pinned evidence.
    #[default]
    Verified,
    /// A corrected restatement of an earlier claim.
    Corrected,
    /// Withdrawn; may not be cited.
    Retracted,
    /// Replaced by a later corrected claim; may not be cited.
    Superseded,
}

impl ClaimStatus {
    /// The wire spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Verified => "verified",
            Self::Corrected => "corrected",
            Self::Retracted => "retracted",
            Self::Superseded => "superseded",
        }
    }
}

/// One pinned source in an evidence ledger.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct EvidenceSource {
    /// Stable source identifier, derived from the repository/commit/path.
    pub id: String,
    /// What kind of source this is.
    pub kind: EvidenceSourceKind,
    /// The repository (`owner/name`), when the source lives in one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repository: Option<String>,
    /// The pinned ref name the commit was read through.
    #[serde(rename = "ref", default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    /// The full 40-hex commit SHA.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
    /// The path inside the repository.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// The lowercase-hex sha256 of the source bytes.
    pub sha256: String,
    /// When the source was retrieved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retrieved_at: Option<DateTime<Utc>>,
}

/// One citation inside a claim.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ClaimEvidence {
    /// The source id in the ledger this citation grounds against.
    pub source_id: String,
    /// Where in the source the claim is grounded.
    #[serde(default)]
    pub locator: String,
    /// The quoted text, when one was recorded.
    #[serde(default)]
    pub quote: String,
}

/// One claim in an evidence ledger.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GuidanceClaim {
    /// Stable claim identifier inside the ledger.
    pub id: String,
    /// The claim's text.
    pub text: String,
    /// `verified | corrected | retracted | superseded`.
    #[serde(default)]
    pub status: ClaimStatus,
    /// Pinned evidence the claim cites.
    #[serde(default)]
    pub evidence: Vec<ClaimEvidence>,
    /// The earlier claim id this claim supersedes, when it is a correction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supersedes: Option<String>,
    /// A free note about the claim's history.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// One decision recorded in an evidence ledger.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct LedgerDecision {
    /// The decision taken.
    #[serde(default)]
    pub decision: String,
    /// The problem the decision addresses.
    #[serde(default)]
    pub problem: String,
    /// Why this decision was chosen.
    #[serde(default)]
    pub why: String,
    /// The evidence trade-off made.
    #[serde(default)]
    pub evidence_tradeoff: String,
    /// Source ids or refs the decision rests on.
    #[serde(default)]
    pub sources: Vec<String>,
}

/// A typed absence: a fact that could not be read because it was not present at the pinned
/// commit, recorded honestly instead of being replaced with invented data.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TypedAbsence {
    /// The absence kind (`path_not_found`).
    pub kind: String,
    /// The repository that was read.
    pub repository: String,
    /// The pinned ref that was requested.
    #[serde(rename = "ref")]
    pub reference: String,
    /// The full commit SHA that was pinned.
    pub commit: String,
    /// The path that was absent.
    pub path: String,
    /// Why the path is absent.
    pub reason: String,
}

/// One open question in an evidence ledger.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LedgerOpenQuestion {
    /// Stable identifier inside the ledger.
    pub id: String,
    /// The question or absence statement.
    pub question: String,
    /// The question status (`open`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// The question kind (`typed_absence`, when it records a missing source).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// The structured absence facts, when this open question records one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub absence: Option<TypedAbsence>,
}

/// One applied grounding-audit correction in a ledger's audit trace.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LedgerAuditTrace {
    /// The audit document the correction came from, when one was named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audit_document_id: Option<String>,
    /// The claim id that became `superseded`.
    pub superseded_claim_id: String,
    /// The new corrected claim id.
    pub corrected_claim_id: String,
    /// The audit issue the correction records.
    pub issue: String,
    /// The corrected claim text.
    pub corrected_claim: String,
    /// The evidence refs/sources the correction cited.
    pub evidence_refs: Vec<String>,
    /// The correction severity.
    pub severity: String,
    /// When the correction was applied.
    pub applied_at: DateTime<Utc>,
}

/// `content.evidence_ledger/1`: the structured evidence ledger stored in `document.meta`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct EvidenceLedger {
    /// The schema marker (`content.evidence_ledger/1`).
    #[serde(default)]
    pub schema: String,
    /// The owning tenant slug, written server-side from the caller's tenant.
    #[serde(default)]
    pub tenant: String,
    /// The content hash of the ledger (timestamps excluded), used for idempotency.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub content_hash: String,
    /// Pinned committed sources.
    #[serde(default)]
    pub sources: Vec<EvidenceSource>,
    /// Claims grounded in the sources.
    #[serde(default)]
    pub claims: Vec<GuidanceClaim>,
    /// Recorded decisions and their evidence trade-offs.
    #[serde(default)]
    pub decisions: Vec<LedgerDecision>,
    /// Normalised benchmark entries.
    #[serde(default)]
    pub benchmarks: Vec<Value>,
    /// Pinned leaderboard entries.
    #[serde(default)]
    pub leaderboards: Vec<Value>,
    /// Open questions and typed absences.
    #[serde(default)]
    pub open_questions: Vec<LedgerOpenQuestion>,
    /// Corrections applied through `content.evidence_revise`.
    #[serde(default)]
    pub audit_trace: Vec<LedgerAuditTrace>,
}

fn default_severity() -> String {
    "medium".to_owned()
}

/// One correction in a `content.architecture_audit/1` document.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AuditCorrection {
    /// The ledger claim id the correction targets.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_claim_id: Option<String>,
    /// The target claim's text, when the audit names it by text instead of id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_text: Option<String>,
    /// The audit issue this correction resolves.
    #[serde(default)]
    pub issue: String,
    /// The corrected claim text.
    #[serde(default)]
    pub corrected_claim: String,
    /// At least one evidence ref/source supporting the correction.
    #[serde(default)]
    pub evidence_refs: Vec<String>,
    /// The correction severity.
    #[serde(default = "default_severity")]
    pub severity: String,
}

/// `content.architecture_audit/1`: the structured grounding audit stored in `document.meta`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ArchitectureAudit {
    /// The schema marker (`content.architecture_audit/1`).
    #[serde(default)]
    pub schema: String,
    /// The owning tenant slug, written server-side from the caller's tenant.
    #[serde(default)]
    pub tenant: String,
    /// The commits the audit targets.
    #[serde(default)]
    pub target_commits: Vec<String>,
    /// Decisions recorded by the audit.
    #[serde(default)]
    pub decisions: Vec<Value>,
    /// Claim corrections to apply to the ledger.
    #[serde(default)]
    pub corrections: Vec<AuditCorrection>,
    /// Open questions raised by the audit.
    #[serde(default)]
    pub open_questions: Vec<Value>,
}

// ── inputs and outputs ───────────────────────────────────────────────────────────────────

/// `content.evidence_ingest`'s input: pinned repository paths at a full commit.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EvidenceIngestIn {
    /// The repository (`owner/name` or a github.com URL).
    pub repository: String,
    /// The pinned ref name the commit was read through.
    #[serde(rename = "ref")]
    pub reference: String,
    /// The full 40-hex commit SHA; a branch or short SHA is refused.
    pub commit: String,
    /// The repository paths to pin into the ledger.
    pub paths: Vec<String>,
    /// An optional ledger title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// `content.evidence_ingest`'s structured output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct EvidenceIngestOut {
    /// The ledger document id (content-addressed).
    pub document_id: String,
    /// The document version.
    pub version: i64,
    /// The schema marker written to the document.
    pub schema: String,
    /// The ledger content hash.
    pub content_hash: String,
    /// `true` when this call created the ledger; `false` for an idempotent repeat.
    pub created: bool,
    /// The paths that were absent at the pinned commit.
    pub absent_paths: Vec<String>,
    /// The structured ledger recorded on the document.
    pub ledger: EvidenceLedger,
}

/// `content.evidence_revise`'s input: a ledger and an audit (by document id or inline).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EvidenceReviseIn {
    /// The `content.evidence_ledger/1` document to revise.
    pub ledger_document_id: Uuid,
    /// An existing `content.architecture_audit/1` document carrying the corrections.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audit_document_id: Option<Uuid>,
    /// An inline `content.architecture_audit/1` document carrying the corrections.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audit: Option<Value>,
}

/// `content.evidence_revise`'s structured output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct EvidenceReviseOut {
    /// The revised ledger document id.
    pub ledger_document_id: String,
    /// The new document version.
    pub version: i64,
    /// The version the ledger was at before the revision.
    pub previous_version: i64,
    /// The audit document id, when the audit came from a document.
    #[serde(default)]
    pub audit_document_id: Option<String>,
    /// The claim ids that became `superseded`.
    pub superseded_claim_ids: Vec<String>,
    /// The new corrected claim ids.
    pub revised_claim_ids: Vec<String>,
    /// How many corrections were applied.
    pub corrections_applied: usize,
    /// The new ledger content hash.
    pub content_hash: String,
    /// The revised structured ledger.
    pub ledger: EvidenceLedger,
}

// ── pure helpers ─────────────────────────────────────────────────────────────────────────

fn unprocessable(field: &str, code: &'static str, detail: impl Into<String>) -> ActionError {
    let detail = detail.into();
    ActionError::new(422, code, detail.clone()).with_errors(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail,
    }])
}

/// Whether a claim may be cited by content: only `verified` and `corrected` claims are citable.
///
/// A `superseded` or `retracted` claim is refused by the evidence precedence rule (I4). This is a
/// pure predicate so the content checks can reuse the exact rule without touching the store.
pub fn claim_is_citable(claim: &GuidanceClaim) -> bool {
    matches!(claim.status, ClaimStatus::Verified | ClaimStatus::Corrected)
}

/// Refuse a `superseded` or `retracted` claim with a typed 422 (`claim_not_citable`).
pub fn assert_claim_citable(claim: &GuidanceClaim) -> Result<(), ActionError> {
    if claim_is_citable(claim) {
        Ok(())
    } else {
        Err(unprocessable(
            "claim",
            "claim_not_citable",
            format!(
                "claim {:?} has status {} and may not be cited; a superseded or retracted claim is refused",
                claim.id,
                claim.status.as_str()
            ),
        ))
    }
}

/// The canonical content hash of a ledger: the structured ledger with its own content-hash field
/// cleared and each source's retrieval timestamp normalised away, so the same pinned content hashes
/// identically across repeats.
pub fn ledger_content_hash(ledger: &EvidenceLedger) -> String {
    let mut canonical = ledger.clone();
    canonical.content_hash.clear();
    for source in &mut canonical.sources {
        source.retrieved_at = None;
    }
    serde_json::to_vec(&canonical)
        .map(|bytes| sha256_hex(&bytes))
        .unwrap_or_default()
}

/// The content-addressed id of an ingested ledger: UUIDv5 over the tenant and content hash.
pub fn ingest_document_id(tenant: TenantId, content_hash: &str) -> Uuid {
    let name = format!("conveyor:content.evidence_ingest:{tenant}:{content_hash}");
    Uuid::new_v5(&Uuid::NAMESPACE_URL, name.as_bytes())
}

fn short_hash(prefix: &str, value: &str) -> String {
    let digest = sha256_hex(value.as_bytes());
    format!("{prefix}-{}", digest.chars().take(12).collect::<String>())
}

fn source_id(repository: &str, commit: &str, path: &str) -> String {
    short_hash(
        "src",
        &format!("conveyor:content.evidence_source:{repository}:{commit}:{path}"),
    )
}

fn open_question_id(commit: &str, path: &str) -> String {
    short_hash("oq", &format!("conveyor:content.absence:{commit}:{path}"))
}

fn recorded_actor(actor_id: Uuid) -> Option<Uuid> {
    (!actor_id.is_nil()).then_some(actor_id)
}

fn has_uncommitted_marker(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    lower.contains("worktree") || lower.contains("uncommitted")
}

// ── parsing and rendering ────────────────────────────────────────────────────────────────

fn parse_ledger(value: &Value, tenant_slug: &str) -> Result<EvidenceLedger, ActionError> {
    let mut value = value.clone();
    let Some(map) = value.as_object_mut() else {
        return Err(unprocessable(
            "meta.evidence_ledger",
            "invalid_ledger",
            "the evidence ledger must be a JSON object",
        ));
    };
    if !map.contains_key("schema") {
        map.insert("schema".to_owned(), json!(EVIDENCE_LEDGER_SCHEMA));
    }
    if !map.contains_key("tenant") {
        map.insert("tenant".to_owned(), json!(tenant_slug));
    }
    let mut ledger: EvidenceLedger = serde_json::from_value(value).map_err(|error| {
        unprocessable(
            "meta.evidence_ledger",
            "invalid_ledger",
            format!("the evidence ledger does not match {EVIDENCE_LEDGER_SCHEMA}: {error}"),
        )
    })?;
    if ledger.schema != EVIDENCE_LEDGER_SCHEMA {
        return Err(unprocessable(
            "meta.evidence_ledger.schema",
            "invalid_ledger",
            format!(
                "expected schema {EVIDENCE_LEDGER_SCHEMA}, found {:?}",
                ledger.schema
            ),
        ));
    }
    // Tenant is server-owned: the caller's tenant always wins over anything stored in meta.
    ledger.tenant = tenant_slug.to_owned();
    Ok(ledger)
}

fn parse_audit(value: &Value, tenant_slug: &str) -> Result<ArchitectureAudit, ActionError> {
    let mut value = value.clone();
    let Some(map) = value.as_object_mut() else {
        return Err(unprocessable(
            "architecture_audit",
            "invalid_audit",
            "the architecture audit must be a JSON object",
        ));
    };
    if !map.contains_key("schema") {
        map.insert("schema".to_owned(), json!(ARCHITECTURE_AUDIT_SCHEMA));
    }
    if !map.contains_key("tenant") {
        map.insert("tenant".to_owned(), json!(tenant_slug));
    }
    let mut audit: ArchitectureAudit = serde_json::from_value(value).map_err(|error| {
        unprocessable(
            "architecture_audit",
            "invalid_audit",
            format!("the architecture audit does not match {ARCHITECTURE_AUDIT_SCHEMA}: {error}"),
        )
    })?;
    if audit.schema != ARCHITECTURE_AUDIT_SCHEMA {
        return Err(unprocessable(
            "architecture_audit.schema",
            "invalid_audit",
            format!(
                "expected schema {ARCHITECTURE_AUDIT_SCHEMA}, found {:?}",
                audit.schema
            ),
        ));
    }
    audit.tenant = tenant_slug.to_owned();
    Ok(audit)
}

fn render_ledger_summary(ledger: &EvidenceLedger) -> String {
    let mut out = String::new();
    out.push_str("# Evidence ledger\n\n");
    out.push_str(&format!(
        "Schema: {}\nTenant: {}\n\n",
        ledger.schema, ledger.tenant
    ));
    out.push_str("## Sources\n\n");
    if ledger.sources.is_empty() {
        out.push_str("No pinned sources.\n\n");
    } else {
        for source in &ledger.sources {
            let repository = source.repository.as_deref().unwrap_or("-");
            let reference = source.reference.as_deref().unwrap_or("-");
            let commit = source.commit.as_deref().unwrap_or("-");
            let path = source.path.as_deref().unwrap_or("-");
            let retrieved = source
                .retrieved_at
                .as_ref()
                .map(|at| at.to_rfc3339())
                .unwrap_or_else(|| "-".to_owned());
            out.push_str(&format!(
                "- `{}` ({}) {}@{} {} `{}` sha256 `{}` retrieved_at {}\n",
                source.id,
                source.kind.as_str(),
                repository,
                reference,
                commit,
                path,
                source.sha256,
                retrieved
            ));
        }
        out.push('\n');
    }
    out.push_str("## Claims\n\n");
    if ledger.claims.is_empty() {
        out.push_str("No claims recorded.\n\n");
    } else {
        for claim in &ledger.claims {
            out.push_str(&format!(
                "- `{}` [{}] {}",
                claim.id,
                claim.status.as_str(),
                claim.text
            ));
            if let Some(supersedes) = &claim.supersedes {
                out.push_str(&format!(" (supersedes `{supersedes}`)"));
            }
            out.push('\n');
        }
        out.push('\n');
    }
    out.push_str("## Open questions\n\n");
    if ledger.open_questions.is_empty() {
        out.push_str("None.\n");
    } else {
        for question in &ledger.open_questions {
            out.push_str(&format!("- `{}` {}", question.id, question.question));
            if let Some(absence) = &question.absence {
                out.push_str(&format!(
                    " (typed absence: {} {} `{}`)",
                    absence.kind, absence.commit, absence.path
                ));
            }
            out.push('\n');
        }
    }
    if !ledger.audit_trace.is_empty() {
        out.push_str("\n## Audit trace\n\n");
        for trace in &ledger.audit_trace {
            out.push_str(&format!(
                "- `{}` superseded by `{}` ({}) — {}\n",
                trace.superseded_claim_id, trace.corrected_claim_id, trace.severity, trace.issue
            ));
        }
    }
    out
}

fn absent_paths(ledger: &EvidenceLedger) -> Vec<String> {
    ledger
        .open_questions
        .iter()
        .filter_map(|question| {
            question
                .absence
                .as_ref()
                .map(|absence| absence.path.clone())
        })
        .collect()
}

// ── transport and store plumbing ─────────────────────────────────────────────────────────

/// Build the GitHub read client from the tenant's sealed `github.token` secret. There is no
/// platform fallback: a tenant read uses that tenant's own credential. A missing secret, one that
/// cannot be opened and one that is not a usable credential are three different answers.
async fn github_client(
    conn: &mut PgConnection,
    tenant: TenantId,
    action: &'static str,
) -> Result<GitHub, ActionError> {
    let missing = || {
        ActionError::new(
            503,
            "github_unconfigured",
            format!("GitHub is not configured: the tenant has no {GITHUB_TOKEN_SECRET} secret"),
        )
    };
    let bytes = match store::secret::open_named_tx(&mut *conn, tenant, GITHUB_TOKEN_SECRET).await {
        Ok(bytes) => bytes,
        Err(store::secret::SecretError::NotFound) => return Err(missing()),
        Err(error) => {
            tracing::error!(%error, action, "open the tenant's GitHub credential");
            return Err(ActionError::new(
                503,
                "credential_unavailable",
                format!("the {GITHUB_TOKEN_SECRET} secret could not be opened"),
            ));
        }
    };
    let credential = String::from_utf8(bytes).map_err(|_| {
        crate::blog::github_failure(
            action,
            GitHubError::Credential("the sealed credential is not UTF-8".to_owned()),
        )
    })?;
    if credential.trim().is_empty() {
        return Err(missing());
    }
    GitHub::new_credential(credential).map_err(|error| crate::blog::github_failure(action, error))
}

async fn tenant_slug_tx(conn: &mut PgConnection, tenant: TenantId) -> Result<String, ActionError> {
    store::tenants::slug_by_id_tx(&mut *conn, tenant.as_uuid())
        .await
        .map_err(|error| {
            tracing::error!(%error, "content: read the tenant slug");
            ActionError::internal()
        })?
        .ok_or_else(ActionError::internal)
}

fn is_unique_violation(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .and_then(|database| database.code())
        .is_some_and(|code| code.as_ref() == "23505")
}

/// Insert the ledger document, tolerating a same-tenant get→insert race: the INSERT runs in a
/// savepoint so a unique violation is rolled back to it and the winner's row is read instead.
async fn store_ledger_document(
    conn: &mut PgConnection,
    tenant: TenantId,
    document: &NewDocument,
) -> Result<store::document::DocumentRecord, ActionError> {
    sqlx::query("SAVEPOINT content_evidence_ingest")
        .execute(&mut *conn)
        .await
        .map_err(|error| {
            tracing::error!(%error, "content.evidence_ingest: open the insert savepoint");
            ActionError::internal()
        })?;
    match store::document::create_document_tx(&mut *conn, tenant, document).await {
        Ok(created) => {
            sqlx::query("RELEASE SAVEPOINT content_evidence_ingest")
                .execute(&mut *conn)
                .await
                .map_err(|error| {
                    tracing::error!(%error, "content.evidence_ingest: release the insert savepoint");
                    ActionError::internal()
                })?;
            Ok(created)
        }
        Err(store::document::DocumentStoreError::Database(error))
            if is_unique_violation(&error) =>
        {
            sqlx::query("ROLLBACK TO SAVEPOINT content_evidence_ingest")
                .execute(&mut *conn)
                .await
                .map_err(|error| {
                    tracing::error!(%error, "content.evidence_ingest: roll back the raced insert");
                    ActionError::internal()
                })?;
            match store::document::get_document_tx(&mut *conn, tenant, document.id).await {
                Ok(Some(existing)) => Ok(existing),
                Ok(None) => {
                    tracing::error!("content.evidence_ingest: the raced insert left no row");
                    Err(ActionError::internal())
                }
                Err(error) => {
                    tracing::error!(%error, "content.evidence_ingest: re-read the raced row");
                    Err(ActionError::internal())
                }
            }
        }
        Err(error) => {
            tracing::error!(%error, "content.evidence_ingest: store the ledger document");
            Err(crate::documents::document_error(
                error,
                "content.evidence_ingest",
            ))
        }
    }
}

fn version_i64(version: conveyor_domain::Version) -> i64 {
    i64::try_from(version.get()).unwrap_or(i64::MAX)
}

// ── content.evidence_ingest ──────────────────────────────────────────────────────────────

/// Ingest pinned committed repository paths into a `content.evidence_ledger/1` document.
///
/// The request must name a full 40-hex commit; a branch, short SHA or any uncommitted/worktree
/// marker is refused with a typed 422 before the transport is called. Each path is read at that
/// exact commit through [`GitHub::file_at`] with the tenant's sealed token; a missing path is
/// recorded as a typed absence open question and never replaced by invented data. The ledger
/// document id is content-addressed over the tenant and the ledger content hash, so a repeat of
/// the same content returns the existing document.
#[crate::action(
    name = "content.evidence_ingest",
    version = 1,
    kind = "internal",
    scopes = ["documents:write", "integrations:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn content_evidence_ingest(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: EvidenceIngestIn,
) -> Result<EvidenceIngestOut, ActionError> {
    let action = "content.evidence_ingest";
    let repository_raw = input.repository.trim().to_owned();
    let reference = input.reference.trim().to_owned();
    let commit = input.commit.trim().to_ascii_lowercase();
    if has_uncommitted_marker(&repository_raw) {
        return Err(unprocessable(
            "repository",
            "uncommitted_worktree",
            "uncommitted or worktree data is refused; pin a committed repository",
        ));
    }
    if reference.is_empty() {
        return Err(unprocessable(
            "ref",
            "required",
            "a pinned ingest needs a ref",
        ));
    }
    if has_uncommitted_marker(&reference) {
        return Err(unprocessable(
            "ref",
            "uncommitted_worktree",
            "uncommitted or worktree data is refused; pin a committed ref",
        ));
    }
    if has_uncommitted_marker(&commit) {
        return Err(unprocessable(
            "commit",
            "uncommitted_worktree",
            "uncommitted or worktree data is refused; pin a full commit sha",
        ));
    }
    if !is_full_sha(&commit) {
        return Err(unprocessable(
            "commit",
            "invalid_commit",
            "commit must be a full 40-hex sha; a branch or short sha is a moving ref and is refused",
        ));
    }
    let Some(repo) = parse_repo(&repository_raw) else {
        return Err(unprocessable(
            "repository",
            "invalid_repository",
            "repository must be owner/name or a github.com URL",
        ));
    };
    let repository = repo.slug();
    if input.paths.is_empty() {
        return Err(unprocessable(
            "paths",
            "required",
            "at least one repository path is required",
        ));
    }
    let mut path_set = BTreeSet::new();
    for (index, raw_path) in input.paths.iter().enumerate() {
        let path = raw_path.trim().to_owned();
        let field = format!("paths[{index}]");
        if path.is_empty() {
            return Err(unprocessable(
                &field,
                "required",
                "a path must not be empty",
            ));
        }
        if path.starts_with('/') || path.split('/').any(|segment| segment == "..") {
            return Err(unprocessable(
                &field,
                "invalid_value",
                "a path must be repository-relative without parent traversal",
            ));
        }
        if has_uncommitted_marker(&path) {
            return Err(unprocessable(
                &field,
                "uncommitted_worktree",
                "uncommitted or worktree data is refused; pin a committed repository path",
            ));
        }
        path_set.insert(path);
    }
    let paths: Vec<String> = path_set.into_iter().collect();
    let tenant_slug = tenant_slug_tx(&mut *tx, ctx.tenant).await?;
    let github = github_client(&mut *tx, ctx.tenant, "content.evidence_ingest").await?;
    let retrieved_at = Utc::now();
    let mut sources = Vec::new();
    let mut open_questions = Vec::new();
    for path in &paths {
        match github
            .file_at(&repo, path.as_str(), Some(commit.as_str()))
            .await
        {
            Ok(file) => {
                let digest = sha256_hex(&file.content);
                let stored_path = if file.path.trim().is_empty() {
                    path.clone()
                } else {
                    file.path.trim().to_owned()
                };
                sources.push(EvidenceSource {
                    id: source_id(&repository, &commit, &stored_path),
                    kind: EvidenceSourceKind::RepoFile,
                    repository: Some(repository.clone()),
                    reference: Some(reference.clone()),
                    commit: Some(commit.clone()),
                    path: Some(stored_path),
                    sha256: digest,
                    retrieved_at: Some(retrieved_at),
                });
            }
            Err(GitHubError::NotFound { .. }) => {
                let question_id = open_question_id(&commit, path);
                open_questions.push(LedgerOpenQuestion {
                    id: question_id,
                    question: format!(
                        "path `{path}` was absent at {repository}@{commit} ({reference}); no data was invented for it"
                    ),
                    status: Some("open".to_owned()),
                    kind: Some("typed_absence".to_owned()),
                    absence: Some(TypedAbsence {
                        kind: "path_not_found".to_owned(),
                        repository: repository.clone(),
                        reference: reference.clone(),
                        commit: commit.clone(),
                        path: path.clone(),
                        reason: "the path does not exist at the pinned commit".to_owned(),
                    }),
                });
            }
            Err(error) => {
                return Err(ActionError::new(
                    502,
                    "github_unavailable",
                    format!("{action}: reading {path:?} at {commit} failed: {error}"),
                ));
            }
        }
    }
    let mut ledger = EvidenceLedger {
        schema: EVIDENCE_LEDGER_SCHEMA.to_owned(),
        tenant: tenant_slug.clone(),
        content_hash: String::new(),
        sources,
        claims: Vec::new(),
        decisions: Vec::new(),
        benchmarks: Vec::new(),
        leaderboards: Vec::new(),
        open_questions,
        audit_trace: Vec::new(),
    };
    let content_hash = ledger_content_hash(&ledger);
    ledger.content_hash = content_hash.clone();
    let document_id = ingest_document_id(ctx.tenant, &content_hash);
    if let Some(existing) = store::document::get_document_tx(&mut *tx, ctx.tenant, document_id)
        .await
        .map_err(|error| crate::documents::document_error(error, action))?
    {
        let raw = existing.meta.get(EVIDENCE_LEDGER_KEY).ok_or_else(|| {
            unprocessable(
                "meta.evidence_ledger",
                "invalid_ledger",
                "the existing ledger document carries no evidence_ledger",
            )
        })?;
        let stored_ledger = parse_ledger(raw, &tenant_slug)?;
        let stored_hash = if stored_ledger.content_hash.is_empty() {
            content_hash.clone()
        } else {
            stored_ledger.content_hash.clone()
        };
        return Ok(EvidenceIngestOut {
            document_id: existing.id.to_string(),
            version: version_i64(existing.version),
            schema: stored_ledger.schema.clone(),
            content_hash: stored_hash,
            created: false,
            absent_paths: absent_paths(&stored_ledger),
            ledger: stored_ledger,
        });
    }
    let title = input
        .title
        .as_deref()
        .map(str::trim)
        .filter(|title| !title.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| format!("Evidence ledger {repository}@{commit}"));
    let body = render_ledger_summary(&ledger);
    let body_sha256 = sha256_hex(body.as_bytes());
    let actor = recorded_actor(ctx.actor_id);
    let mut meta = serde_json::Map::new();
    meta.insert("content_type".to_owned(), json!("text/markdown"));
    meta.insert("size_bytes".to_owned(), json!(body.len() as i64));
    meta.insert("sha256".to_owned(), json!(body_sha256));
    meta.insert("content_hash".to_owned(), json!(content_hash));
    meta.insert("schema".to_owned(), json!(EVIDENCE_LEDGER_SCHEMA));
    meta.insert(
        EVIDENCE_LEDGER_KEY.to_owned(),
        serde_json::to_value(&ledger).map_err(|_| ActionError::internal())?,
    );
    let document = NewDocument {
        id: document_id,
        project_id: None,
        card_id: None,
        parent_document_id: None,
        kind: "document".to_owned(),
        title,
        status: "active".to_owned(),
        object_key: None,
        content_hash: Some(body_sha256),
        body: Some(body),
        external_ref: Some(format!("{repository}@{commit}")),
        meta: Value::Object(meta),
        publishable: false,
        category: Some("evidence".to_owned()),
        unit: None,
        created_by: actor,
        updated_by: actor,
    };
    let created = store_ledger_document(&mut *tx, ctx.tenant, &document).await?;
    store::document::write_document_revision_tx(&mut *tx, ctx.tenant, &created, "created", actor)
        .await
        .map_err(|error| crate::documents::document_error(error, action))?;
    crate::documents::emit_document_event(
        &mut *tx,
        &ctx,
        crate::documents::DOCUMENT_CREATED,
        created.id,
        json!({
            "id": created.id,
            "version": created.version.get(),
            "schema": EVIDENCE_LEDGER_SCHEMA,
        }),
    )
    .await?;
    Ok(EvidenceIngestOut {
        document_id: created.id.to_string(),
        version: version_i64(created.version),
        schema: EVIDENCE_LEDGER_SCHEMA.to_owned(),
        content_hash: ledger.content_hash.clone(),
        created: true,
        absent_paths: absent_paths(&ledger),
        ledger,
    })
}

// ── content.evidence_revise ──────────────────────────────────────────────────────────────

struct PlannedCorrection {
    old_index: usize,
    old_id: String,
    new_id: String,
    corrected_claim: String,
    issue: String,
    severity: String,
    evidence_refs: Vec<String>,
}

/// Apply a `content.architecture_audit/1`'s corrections to a `content.evidence_ledger/1`.
///
/// Every correction must target an existing citable claim and cite at least one evidence
/// ref/source; an unknown claim or an evidence-free correction is refused with a typed 422
/// before any write, leaving the ledger unchanged. On success a new revision of the ledger
/// marks the old claim `superseded`, appends the corrected claim (status `corrected`, carrying
/// the `supersedes` link and the correction's evidence) and records an audit trace.
#[crate::action(
    name = "content.evidence_revise",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn content_evidence_revise(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: EvidenceReviseIn,
) -> Result<EvidenceReviseOut, ActionError> {
    let action = "content.evidence_revise";
    let tenant_slug = tenant_slug_tx(&mut *tx, ctx.tenant).await?;
    let current = store::document::get_document_tx(&mut *tx, ctx.tenant, input.ledger_document_id)
        .await
        .map_err(|error| crate::documents::document_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such document"))?;
    if current.status != "active" {
        return Err(unprocessable(
            "ledger_document_id",
            "not_active",
            format!(
                "document {} is not an active document in this tenant",
                current.id
            ),
        ));
    }
    let raw_ledger = current.meta.get(EVIDENCE_LEDGER_KEY).ok_or_else(|| {
        unprocessable(
            "meta.evidence_ledger",
            "invalid_ledger",
            "the ledger document carries no evidence_ledger",
        )
    })?;
    let mut ledger = parse_ledger(raw_ledger, &tenant_slug)?;
    let (audit, audit_document_id) = if let Some(audit_document_id) = input.audit_document_id {
        let audit_doc = store::document::get_document_tx(&mut *tx, ctx.tenant, audit_document_id)
            .await
            .map_err(|error| crate::documents::document_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("such document"))?;
        if audit_doc.status != "active" {
            return Err(unprocessable(
                "audit_document_id",
                "not_active",
                format!("document {audit_document_id} is not an active document in this tenant"),
            ));
        }
        let raw_audit = audit_doc.meta.get(ARCHITECTURE_AUDIT_KEY).ok_or_else(|| {
            unprocessable(
                "meta.architecture_audit",
                "invalid_audit",
                "the audit document carries no architecture_audit",
            )
        })?;
        let audit = parse_audit(raw_audit, &tenant_slug)?;
        (audit, Some(audit_doc.id.to_string()))
    } else if let Some(raw_audit) = input.audit.as_ref() {
        let audit = parse_audit(raw_audit, &tenant_slug)?;
        (audit, None)
    } else {
        return Err(unprocessable(
            "audit_document_id",
            "audit_required",
            "content.evidence_revise needs an audit_document_id or an inline audit",
        ));
    };
    if audit.corrections.is_empty() {
        return Err(unprocessable(
            "audit.corrections",
            "no_corrections",
            "the audit carries no corrections to apply",
        ));
    }

    // Validate every correction before mutating anything: a single refusal leaves the ledger
    // exactly as it was.
    let mut plans: Vec<PlannedCorrection> = Vec::new();
    let mut targeted = BTreeSet::new();
    for (index, correction) in audit.corrections.iter().enumerate() {
        let corrected_claim = correction.corrected_claim.trim().to_owned();
        if corrected_claim.is_empty() {
            return Err(unprocessable(
                &format!("corrections[{index}].corrected_claim"),
                "required",
                "a correction needs a corrected_claim",
            ));
        }
        let evidence_refs: Vec<String> = correction
            .evidence_refs
            .iter()
            .map(|reference| reference.trim())
            .filter(|reference| !reference.is_empty())
            .map(str::to_owned)
            .collect();
        if evidence_refs.is_empty() {
            return Err(unprocessable(
                &format!("corrections[{index}].evidence_refs"),
                "evidence_required",
                "a correction must cite at least one evidence ref/source",
            ));
        }
        let old_index = if let Some(claim_id) = correction
            .target_claim_id
            .as_deref()
            .map(str::trim)
            .filter(|claim_id| !claim_id.is_empty())
        {
            ledger
                .claims
                .iter()
                .position(|claim| claim.id == claim_id)
                .ok_or_else(|| {
                    unprocessable(
                        &format!("corrections[{index}].target_claim_id"),
                        "unknown_claim",
                        format!("correction targets unknown claim id {claim_id:?}"),
                    )
                })?
        } else if let Some(claim_text) = correction
            .claim_text
            .as_deref()
            .map(str::trim)
            .filter(|claim_text| !claim_text.is_empty())
        {
            ledger
                .claims
                .iter()
                .position(|claim| claim.text.trim() == claim_text)
                .ok_or_else(|| {
                    unprocessable(
                        &format!("corrections[{index}].claim_text"),
                        "unknown_claim",
                        format!("correction targets unknown claim text {claim_text:?}"),
                    )
                })?
        } else {
            return Err(unprocessable(
                &format!("corrections[{index}].target_claim_id"),
                "required",
                "a correction needs a target_claim_id or claim_text",
            ));
        };
        if !targeted.insert(old_index) {
            return Err(unprocessable(
                &format!("corrections[{index}].target_claim_id"),
                "duplicate_target",
                "two corrections target the same claim",
            ));
        }
        let old_claim = &ledger.claims[old_index];
        if !claim_is_citable(old_claim) {
            return Err(unprocessable(
                &format!("corrections[{index}].target_claim_id"),
                "claim_not_citable",
                format!(
                    "claim {:?} has status {} and may not be corrected again or cited",
                    old_claim.id,
                    old_claim.status.as_str()
                ),
            ));
        }
        let old_id = old_claim.id.clone();
        let mut new_id = format!("{old_id}-corrected-{}", index + 1);
        let mut attempt = 1_usize;
        while ledger.claims.iter().any(|claim| claim.id == new_id)
            || plans.iter().any(|plan| plan.new_id == new_id)
        {
            attempt += 1;
            new_id = format!("{old_id}-corrected-{}-{attempt}", index + 1);
        }
        let severity = if correction.severity.trim().is_empty() {
            default_severity()
        } else {
            correction.severity.trim().to_owned()
        };
        plans.push(PlannedCorrection {
            old_index,
            old_id,
            new_id,
            corrected_claim,
            issue: correction.issue.trim().to_owned(),
            severity,
            evidence_refs,
        });
    }

    // Apply the corrections.
    let applied_at = Utc::now();
    let mut superseded_claim_ids = Vec::with_capacity(plans.len());
    let mut revised_claim_ids = Vec::with_capacity(plans.len());
    for plan in &plans {
        {
            let old = &mut ledger.claims[plan.old_index];
            old.status = ClaimStatus::Superseded;
            let prior = old.note.take().unwrap_or_default();
            old.note = if prior.trim().is_empty() {
                Some(format!("superseded by {}", plan.new_id))
            } else {
                Some(format!("{prior}; superseded by {}", plan.new_id))
            };
        }
        let evidence = plan
            .evidence_refs
            .iter()
            .map(|reference| ClaimEvidence {
                source_id: reference.clone(),
                locator: format!("correction:{}", plan.issue),
                quote: plan.corrected_claim.clone(),
            })
            .collect();
        let note = if plan.issue.is_empty() {
            "grounding audit correction".to_owned()
        } else {
            format!("grounding audit correction: {}", plan.issue)
        };
        ledger.claims.push(GuidanceClaim {
            id: plan.new_id.clone(),
            text: plan.corrected_claim.clone(),
            status: ClaimStatus::Corrected,
            evidence,
            supersedes: Some(plan.old_id.clone()),
            note: Some(note),
        });
        ledger.audit_trace.push(LedgerAuditTrace {
            audit_document_id: audit_document_id.clone(),
            superseded_claim_id: plan.old_id.clone(),
            corrected_claim_id: plan.new_id.clone(),
            issue: plan.issue.clone(),
            corrected_claim: plan.corrected_claim.clone(),
            evidence_refs: plan.evidence_refs.clone(),
            severity: plan.severity.clone(),
            applied_at,
        });
        superseded_claim_ids.push(plan.old_id.clone());
        revised_claim_ids.push(plan.new_id.clone());
    }
    ledger.tenant = tenant_slug.clone();
    let content_hash = ledger_content_hash(&ledger);
    ledger.content_hash = content_hash.clone();
    let body = render_ledger_summary(&ledger);
    let body_sha256 = sha256_hex(body.as_bytes());
    let mut meta = match current.meta.clone() {
        Value::Object(map) => map,
        _ => serde_json::Map::new(),
    };
    meta.insert(
        EVIDENCE_LEDGER_KEY.to_owned(),
        serde_json::to_value(&ledger).map_err(|_| ActionError::internal())?,
    );
    meta.insert("content_hash".to_owned(), json!(content_hash));
    meta.insert("sha256".to_owned(), json!(body_sha256));
    meta.insert("size_bytes".to_owned(), json!(body.len() as i64));
    meta.insert("content_type".to_owned(), json!("text/markdown"));
    meta.insert("schema".to_owned(), json!(EVIDENCE_LEDGER_SCHEMA));
    let actor = recorded_actor(ctx.actor_id);
    let patch = DocumentPatch {
        meta: Some(Value::Object(meta)),
        body: Some(body),
        content_hash: Some(body_sha256),
        updated_by: actor,
        ..DocumentPatch::default()
    };
    let updated = store::document::update_document_revisioned_tx(
        &mut *tx,
        ctx.tenant,
        current.id,
        current.version,
        &patch,
        "evidence_revised",
        actor,
    )
    .await
    .map_err(|error| crate::documents::document_error(error, action))?;
    crate::documents::emit_document_event(
        &mut *tx,
        &ctx,
        crate::documents::DOCUMENT_UPDATED,
        updated.id,
        json!({
            "id": updated.id,
            "version": updated.version.get(),
            "schema": EVIDENCE_LEDGER_SCHEMA,
            "corrected_claims": revised_claim_ids.len(),
        }),
    )
    .await?;
    Ok(EvidenceReviseOut {
        ledger_document_id: updated.id.to_string(),
        version: version_i64(updated.version),
        previous_version: version_i64(current.version),
        audit_document_id,
        superseded_claim_ids,
        revised_claim_ids,
        corrections_applied: plans.len(),
        content_hash: ledger.content_hash.clone(),
        ledger,
    })
}
