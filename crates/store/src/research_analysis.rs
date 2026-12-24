//! R5 of the research capability (`docs/plans/research-capability/README.md` §4.3 item 7;
//! tracking issue #3423): the content-addressed analysis specification, the append-only
//! analysis run and its manifest.
//!
//! A `research_analysis_spec` is an immutable definition: the project, the method
//! (`meta_analysis | confidence_interval | trend | formal_translate | formal_verify |
//! lean4_check | lean4_prove`), the estimand, the parameters, the typed input refs and the
//! method tolerance. Its `canonical_hash` covers every content field and excludes ids and
//! timestamps; identical content in one project resolves to the same row, and a changed
//! parameter is a new spec (a new hash, a new row).
//!
//! A `research_analysis_run` is append-only: the executor kind (`in_process | engine_invoke`),
//! the engine name and version, the seed, the copied tolerance, the engine invocation ids, the
//! hash-pinned result document and the canonical manifest with its hash. The manifest
//! ([`build_manifest`]) excludes the run id, timestamps, actor and durations, so a re-run of
//! the same spec over the same inputs yields the same manifest hash and — for a deterministic
//! engine — the same result hash (R5.1).
//!
//! Both tables are tenant-scoped with forced RLS and append-only (grants revoke UPDATE and
//! DELETE; the `refuse_research_analysis_rewrite` trigger refuses them at the database too).

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_domain::compare::content_hash;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

/// The closed analysis-method vocabulary — the migration's CHECK.
pub const ANALYSIS_METHODS: [&str; 22] = [
    "meta_analysis",
    "confidence_interval",
    "trend",
    "formal_translate",
    "formal_verify",
    "lean4_check",
    "lean4_prove",
    "diagnostic_accuracy",
    "decision_tree",
    "markov_cohort",
    "experiment",
    "cost_effectiveness",
    "budget_impact",
    "rate_meta",
    "probabilistic_analysis",
    "meta_regression",
    "raw_arm_meta",
    "survival_fit",
    "partitioned_survival",
    "evpi",
    "ceac",
    "ceaf",
];

/// The closed executor-kind vocabulary — the migration's CHECK.
pub const EXECUTOR_KINDS: [&str; 2] = ["in_process", "engine_invoke"];

/// The closed `use_mode` vocabulary (R20-C, S3): an `exploratory` spec/run is diagnostic and
/// never publishable; a `publication` run is publishable only after an accepted diagnostic
/// decision (migration 0280).
pub const ANALYSIS_USE_MODES: [&str; 2] = ["exploratory", "publication"];

/// The closed diagnostic-decision vocabulary (R20-C, S3): no `research_diagnostic_decision`
/// row means `unreviewed`.
pub const DIAGNOSTIC_DECISIONS: [&str; 3] = ["unreviewed", "accepted", "rejected"];

/// The closed input-ref kind vocabulary.
pub const ANALYSIS_INPUT_KINDS: [&str; 5] = [
    "research_evidence",
    "research_observation",
    "research_claim",
    "research_corpus_version",
    "document",
];

/// The manifest schema token recorded in every manifest.
pub const MANIFEST_SCHEMA: &str = "conveyor.research.analysis_manifest/1";

/// Why an analysis read or write failed.
#[derive(Debug, thiserror::Error)]
pub enum ResearchAnalysisStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// The caller named a value the analysis model refuses (`analysis_invalid`).
    #[error("analysis_invalid: {0}")]
    Invalid(&'static str),
}

/// The method tolerance: relative (scaled by the larger magnitude) and absolute differences.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Tolerance {
    /// Allowed relative difference.
    pub relative: f64,
    /// Allowed absolute difference.
    pub absolute: f64,
}

/// One typed input reference of an analysis spec.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct AnalysisInputRef {
    /// One of [`ANALYSIS_INPUT_KINDS`].
    pub kind: String,
    /// The row id of that kind in this tenant.
    pub id: Uuid,
}

/// One `research_analysis_spec` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchAnalysisSpecRow {
    /// Row id.
    pub id: Uuid,
    /// The owning project.
    pub project_id: Uuid,
    /// The protocol version the analysis belongs to, when named.
    pub protocol_version_id: Option<Uuid>,
    /// One of [`ANALYSIS_METHODS`].
    pub method: String,
    /// `exploratory | publication` (R20-C).
    pub use_mode: String,
    /// The estimand, free text.
    pub estimand: String,
    /// The closed method parameters (a JSON object).
    pub parameters: Value,
    /// The ordered typed input refs (a JSON array).
    pub inputs: Value,
    /// The tolerance object (`relative`, `absolute`).
    pub tolerance: Value,
    /// The canonical content hash of the spec.
    pub canonical_hash: String,
    /// The creating actor.
    pub created_by: Option<Uuid>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

const SPEC_COLUMNS: &str = "id, project_id, protocol_version_id, method, use_mode, estimand, \
                            parameters, inputs, tolerance, canonical_hash, created_by, created_at";

/// One `research_analysis_run` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchAnalysisRunRow {
    /// Row id.
    pub id: Uuid,
    /// The spec executed.
    pub spec_id: Uuid,
    /// `in_process | engine_invoke`.
    pub executor_kind: String,
    /// The engine name.
    pub engine: String,
    /// The engine version.
    pub engine_version: String,
    /// `exploratory | publication`, copied from the spec (R20-C).
    pub use_mode: String,
    /// The seed, when the engine takes one.
    pub seed: Option<i64>,
    /// The tolerance copied from the spec.
    pub tolerances: Value,
    /// The engine `action_invocation` rows of this run.
    pub invocation_ids: Vec<Uuid>,
    /// The hash-pinned result document.
    pub result_document_id: Uuid,
    /// The canonical result hash.
    pub result_hash: String,
    /// The canonical manifest.
    pub manifest: Value,
    /// The canonical manifest hash.
    pub manifest_hash: String,
    /// The creating actor.
    pub created_by: Option<Uuid>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

const RUN_COLUMNS: &str = "id, spec_id, executor_kind, engine, engine_version, use_mode, seed, \
                           tolerances, invocation_ids, result_document_id, result_hash, manifest, \
                           manifest_hash, created_by, created_at";

/// A new specification to create (or resolve to the existing row of the same content hash).
#[derive(Clone, Debug)]
pub struct NewAnalysisSpec {
    /// The owning project.
    pub project_id: Uuid,
    /// The protocol version, when named.
    pub protocol_version_id: Option<Uuid>,
    /// One of [`ANALYSIS_METHODS`].
    pub method: String,
    /// `exploratory | publication`; `None` records `exploratory` (R20-C).
    pub use_mode: Option<String>,
    /// The estimand.
    pub estimand: String,
    /// The method parameters (a JSON object).
    pub parameters: Value,
    /// The typed inputs.
    pub inputs: Vec<AnalysisInputRef>,
    /// The method tolerance.
    pub tolerance: Tolerance,
    /// The creating actor.
    pub created_by: Option<Uuid>,
}

/// A new analysis run to record.
#[derive(Clone, Debug)]
pub struct NewAnalysisRun {
    /// The spec executed.
    pub spec_id: Uuid,
    /// `in_process | engine_invoke`.
    pub executor_kind: String,
    /// The engine name.
    pub engine: String,
    /// The engine version.
    pub engine_version: String,
    /// The seed, when the engine takes one.
    pub seed: Option<i64>,
    /// The tolerance copied from the spec.
    pub tolerances: Value,
    /// The engine `action_invocation` rows.
    pub invocation_ids: Vec<Uuid>,
    /// The hash-pinned result document.
    pub result_document_id: Uuid,
    /// The canonical result hash.
    pub result_hash: String,
    /// The canonical manifest.
    pub manifest: Value,
    /// The canonical manifest hash.
    pub manifest_hash: String,
    /// The creating actor.
    pub created_by: Option<Uuid>,
}

/// The inputs [`build_manifest`] needs that are resolved from the ledger rows.
#[derive(Clone, Debug, Default)]
pub struct ManifestParts {
    /// `[{kind, id, hash}]`, in spec input order.
    pub input_hashes: Vec<Value>,
    /// `[{kind, id, rights}]` for evidence inputs, with their rights snapshot.
    pub rights: Vec<Value>,
    /// `[{gate, target, approval_id, status}]`, sorted.
    pub approvals: Vec<Value>,
    /// `in_process | engine_invoke`.
    pub executor_kind: String,
    /// The engine name.
    pub engine: String,
    /// The engine version.
    pub engine_version: String,
    /// The seed, when the engine takes one.
    pub seed: Option<i64>,
    /// `[{action, input_hash}]`, in invocation order.
    pub tools: Vec<Value>,
    /// The canonical result hash.
    pub result_hash: String,
    /// The run-time environment block (README §4.6): app commit/image digest, OS, numerical
    /// backend, hardware class, validation suite, packages and convergence settings.
    pub environment: Value,
}

/// The pinned context recorded alongside the inputs in an analysis manifest (README §4.6): the
/// protocol version (id, number and content hash), the project's pinned profile version, the
/// source retrieval metadata of the evidence inputs, the extraction/appraisal proposal versions
/// linked to the inputs and the supersession links of the claim and observation inputs. Every
/// field is derived from the ledger rows, so a rebuild over unchanged rows reproduces it.
#[derive(Clone, Debug)]
pub struct ManifestContext {
    /// `{version_id, version_no, content_hash}` of the spec's protocol version, when named.
    pub protocol: Option<Value>,
    /// `{version_id, version_no, content_hash}` of the project's pinned profile version.
    pub profile: Option<Value>,
    /// `[{version_id, version_no, content_hash}]` of the sealed corpus versions the inputs name.
    pub corpus: Vec<Value>,
    /// `{languages: [..], template_locale: ".."}` — the pinned profile's declared languages
    /// and the profile's default template locale (the bilingual review fields' frame).
    pub translation: Value,
    /// `[{evidence_id, source_id, content_hash, origin}]` for evidence inputs linked to a source.
    pub sources: Vec<Value>,
    /// `[{kind, id, target_kind, target_id, model, prompt_version, ...}]` proposal rows.
    pub prompts: Vec<Value>,
    /// `[{kind, id, supersedes_id, superseded_by}]` for claim/observation inputs.
    pub supersessions: Vec<Value>,
    /// `[{mapping_id, claim_id, from_vocabulary, from_code, to_vocabulary, to_code, relation,
    /// method, confidence, content_hash}]` — the project's accepted terminology mappings,
    /// ordered by mapping id (`R17-C`).
    pub terminology: Vec<Value>,
}

impl Default for ManifestContext {
    fn default() -> Self {
        Self {
            protocol: None,
            profile: None,
            corpus: Vec::new(),
            translation: json!({"languages": [], "template_locale": "en"}),
            sources: Vec::new(),
            prompts: Vec::new(),
            supersessions: Vec::new(),
            terminology: Vec::new(),
        }
    }
}

/// One verification failure of a snapshot.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SnapshotIssue {
    /// The manifest item that failed (`manifest_hash`, `result_document`, `spec_hash`,
    /// `input:<kind>/<id>`, `tool:<action>`, `approval:<id>`).
    pub item: String,
    /// The hash or status the manifest recorded.
    pub expected: String,
    /// The hash or status read now.
    pub actual: String,
}

/// One externally sourced input document `research.snapshot_verify` re-fetches.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ExternalInput {
    /// The input kind (`document`).
    pub kind: String,
    /// The input row id.
    pub id: Uuid,
    /// The recorded external URL (`document.external_ref` when it is http(s)).
    pub url: String,
    /// The recorded content hash (the manifest input hash).
    pub recorded_hash: String,
}

/// The full snapshot-verification result: every hash check plus the external inputs to
/// re-fetch.
#[derive(Clone, Debug)]
pub struct SnapshotCheck {
    /// The run verified.
    pub run: ResearchAnalysisRunRow,
    /// Its spec.
    pub spec: ResearchAnalysisSpecRow,
    /// Every hash or ledger check that failed (empty = the snapshot is intact).
    pub issues: Vec<SnapshotIssue>,
    /// The externally sourced input documents to re-fetch and compare.
    pub external_inputs: Vec<ExternalInput>,
}

/// The default tolerance of a method: a small numerical tolerance for the stats methods, and
/// exact for the formal / Lean 4 methods (which return structured verdicts, not floats).
pub fn default_tolerance(method: &str) -> Tolerance {
    match method {
        "meta_analysis"
        | "confidence_interval"
        | "trend"
        | "diagnostic_accuracy"
        | "decision_tree"
        | "markov_cohort"
        | "experiment"
        | "cost_effectiveness"
        | "budget_impact"
        | "rate_meta"
        | "probabilistic_analysis"
        | "meta_regression"
        | "raw_arm_meta"
        | "survival_fit"
        | "partitioned_survival"
        | "evpi"
        | "ceac"
        | "ceaf" => Tolerance {
            relative: 1e-9,
            absolute: 1e-12,
        },
        _ => Tolerance {
            relative: 0.0,
            absolute: 0.0,
        },
    }
}

/// Refuse a tolerance that is negative or not finite.
pub fn validate_tolerance(tolerance: &Tolerance) -> Result<(), ResearchAnalysisStoreError> {
    if !tolerance.relative.is_finite()
        || !tolerance.absolute.is_finite()
        || tolerance.relative < 0.0
        || tolerance.absolute < 0.0
    {
        return Err(ResearchAnalysisStoreError::Invalid(
            "tolerance values must be finite and non-negative",
        ));
    }
    Ok(())
}

/// The canonical content hash of a specification: the fields that are immutable once written.
pub fn spec_canonical_hash(
    protocol_version_id: Option<Uuid>,
    method: &str,
    use_mode: &str,
    estimand: &str,
    parameters: &Value,
    inputs: &[AnalysisInputRef],
    tolerance: &Tolerance,
) -> String {
    content_hash(&json!({
        "protocol_version_id": protocol_version_id,
        "method": method,
        "use_mode": use_mode,
        "estimand": estimand.trim(),
        "parameters": parameters,
        "inputs": inputs,
        "tolerance": tolerance,
    }))
}

/// The canonical manifest hash.
pub fn manifest_hash(manifest: &Value) -> String {
    content_hash(manifest)
}

/// Assemble the canonical analysis manifest. It excludes the run id, timestamps, actor and
/// durations, so a re-run over the same spec, inputs and result produces the same hash.
pub fn build_manifest(spec: &ResearchAnalysisSpecRow, parts: &ManifestParts) -> Value {
    build_manifest_with_context(spec, parts, &ManifestContext::default())
}

/// Assemble the canonical analysis manifest with the pinned context (README §4.6): the same
/// canonical body as [`build_manifest`] plus the protocol and profile versions, the source
/// retrieval metadata, the proposal versions and the supersession links.
pub fn build_manifest_with_context(
    spec: &ResearchAnalysisSpecRow,
    parts: &ManifestParts,
    context: &ManifestContext,
) -> Value {
    json!({
        "schema": MANIFEST_SCHEMA,
        "hash_profile": crate::research_hash_profile::pin(),
        "spec_hash": spec.canonical_hash,
        "protocol_version_id": spec.protocol_version_id,
        "protocol": context.protocol,
        "corpus": context.corpus,
        "profile": context.profile,
        "translation": context.translation,
        "method": spec.method,
        "estimand": spec.estimand,
        "parameters_hash": content_hash(&spec.parameters),
        "tolerance": spec.tolerance,
        "inputs": parts.input_hashes,
        "sources": context.sources,
        "prompts": context.prompts,
        "supersessions": context.supersessions,
        "terminology": context.terminology,
        "executor": parts.executor_kind,
        "engine": {
            "name": parts.engine,
            "version": parts.engine_version,
            "seed": parts.seed,
        },
        "tools": parts.tools,
        "rights": parts.rights,
        "approvals": parts.approvals,
        "environment": parts.environment,
        "result_hash": parts.result_hash,
    })
}

/// The run-time environment block every reproducibility manifest records (README §4.6): the
/// app build identity (`CONVEYOR_GIT_SHA` / `CONVEYOR_IMAGE_DIGEST`), OS/arch, numerical
/// backend, hardware class (`CONVEYOR_HARDWARE_CLASS`, default `cpu`), validation suite, the
/// packages that executed the method and the convergence settings. Unset build variables are
/// `null`, never a guess — the same rule as the process's `BuildIdentity`.
pub fn manifest_environment(
    engine: &str,
    blas: &str,
    packages: &[&str],
    convergence: Value,
    validation_suite: &str,
) -> Value {
    let env_var = |key: &str| {
        std::env::var(key)
            .ok()
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
    };
    json!({
        "engine": engine,
        "app_commit": env_var("CONVEYOR_GIT_SHA"),
        "image_digest": env_var("CONVEYOR_IMAGE_DIGEST"),
        "os": format!("{}/{}", std::env::consts::OS, std::env::consts::ARCH),
        "blas": blas,
        "hardware_class": env_var("CONVEYOR_HARDWARE_CLASS")
            .unwrap_or_else(|| "cpu".to_owned()),
        "validation_suite": validation_suite,
        "packages": packages,
        "convergence": convergence,
    })
}

/// The environment block of one analysis run: the in-process statistics engine is pure Rust
/// (`statrs`, no BLAS); an engine invocation is remote and reports no numerical backend here.
pub fn analysis_environment(
    executor_kind: &str,
    engine: &str,
    tolerance: &Value,
    seed: Option<i64>,
) -> Value {
    let (blas, packages) = if executor_kind == "in_process" {
        ("none", vec!["conveyor-scientific", "conveyor-actions"])
    } else {
        ("unreported", vec!["conveyor-actions"])
    };
    manifest_environment(
        engine,
        blas,
        &packages,
        json!({"tolerance": tolerance, "seed": seed}),
        "research.analysis_engines",
    )
}

/// Whether two JSON values agree within the method tolerance: numbers compare with the
/// relative+absolute rule, everything else must be equal. Used by the reproducibility checks
/// (`@verify=R5.1`).
pub fn values_within_tolerance(left: &Value, right: &Value, tolerance: &Tolerance) -> bool {
    match (left, right) {
        (Value::Number(a), Value::Number(b)) => {
            let (Some(a), Some(b)) = (a.as_f64(), b.as_f64()) else {
                return false;
            };
            let diff = (a - b).abs();
            let scale = a.abs().max(b.abs());
            diff <= tolerance.absolute + tolerance.relative * scale
        }
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len()
                && a.iter()
                    .zip(b.iter())
                    .all(|(x, y)| values_within_tolerance(x, y, tolerance))
        }
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len()
                && a.iter().all(|(key, x)| {
                    b.get(key)
                        .is_some_and(|y| values_within_tolerance(x, y, tolerance))
                })
        }
        _ => left == right,
    }
}

fn valid_hash(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

fn decode_inputs(value: &Value) -> Result<Vec<AnalysisInputRef>, ResearchAnalysisStoreError> {
    serde_json::from_value(value.clone()).map_err(|_| {
        ResearchAnalysisStoreError::Invalid("inputs is a list of {kind, id} references")
    })
}

/// Create the specification, or resolve to the existing row of the same content in the same
/// project. Returns the row and whether this call created it.
pub async fn spec_create_or_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewAnalysisSpec,
) -> Result<(ResearchAnalysisSpecRow, bool), ResearchAnalysisStoreError> {
    if !ANALYSIS_METHODS.contains(&input.method.as_str()) {
        return Err(ResearchAnalysisStoreError::Invalid(
            "method is not one of the analysis methods",
        ));
    }
    if !input.parameters.is_object() {
        return Err(ResearchAnalysisStoreError::Invalid(
            "parameters must be a JSON object",
        ));
    }
    validate_tolerance(&input.tolerance)?;
    if input.inputs.is_empty() {
        return Err(ResearchAnalysisStoreError::Invalid(
            "at least one typed input is required",
        ));
    }
    if input.inputs.len() > 500 {
        return Err(ResearchAnalysisStoreError::Invalid(
            "at most 500 inputs per spec",
        ));
    }
    let mut seen: Vec<(String, Uuid)> = Vec::with_capacity(input.inputs.len());
    for item in &input.inputs {
        if !ANALYSIS_INPUT_KINDS.contains(&item.kind.as_str()) {
            return Err(ResearchAnalysisStoreError::Invalid(
                "input kind is not one of the analysis input kinds",
            ));
        }
        let key = (item.kind.clone(), item.id);
        if seen.contains(&key) {
            return Err(ResearchAnalysisStoreError::Invalid(
                "an input repeats in the spec",
            ));
        }
        seen.push(key);
    }
    let project_exists: Option<i32> =
        sqlx::query_scalar("SELECT 1 FROM project WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(input.project_id)
            .fetch_optional(&mut *conn)
            .await?;
    if project_exists.is_none() {
        return Err(ResearchAnalysisStoreError::NotFound("project"));
    }
    if let Some(version_id) = input.protocol_version_id {
        // The version must belong to the project's own protocol (the same anchor the protocol
        // and research tooling stores enforce): a spec cannot cite another project's version.
        let version_exists: Option<i32> = sqlx::query_scalar(
            "SELECT 1 FROM research_protocol_version v
               JOIN research_protocol p
                 ON p.tenant_id = v.tenant_id AND p.id = v.protocol_id
              WHERE v.tenant_id = $1 AND v.id = $2 AND p.project_id = $3",
        )
        .bind(tenant.as_uuid())
        .bind(version_id)
        .bind(input.project_id)
        .fetch_optional(&mut *conn)
        .await?;
        if version_exists.is_none() {
            return Err(ResearchAnalysisStoreError::NotFound(
                "research protocol version",
            ));
        }
    }
    for item in &input.inputs {
        // The input must resolve in this tenant; a hashless document or open corpus version
        // cannot be pinned, so the spec refuses it before any run exists.
        input_hash_tx(&mut *conn, tenant, item).await?;
    }
    let use_mode = input
        .use_mode
        .clone()
        .unwrap_or_else(|| "exploratory".to_owned());
    if !ANALYSIS_USE_MODES.contains(&use_mode.as_str()) {
        return Err(ResearchAnalysisStoreError::Invalid(
            "use_mode is exploratory or publication",
        ));
    }
    let estimand = input.estimand.trim().to_owned();
    let inputs_value = serde_json::to_value(&input.inputs)
        .map_err(|_| ResearchAnalysisStoreError::Invalid("inputs could not be serialised"))?;
    let tolerance_value = serde_json::to_value(&input.tolerance)
        .map_err(|_| ResearchAnalysisStoreError::Invalid("tolerance could not be serialised"))?;
    let canonical_hash = spec_canonical_hash(
        input.protocol_version_id,
        &input.method,
        &use_mode,
        &estimand,
        &input.parameters,
        &input.inputs,
        &input.tolerance,
    );
    let sql = format!(
        "INSERT INTO research_analysis_spec
             (tenant_id, project_id, protocol_version_id, method, use_mode, estimand, parameters,
              inputs, tolerance, canonical_hash, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
         ON CONFLICT (tenant_id, project_id, canonical_hash) DO NOTHING
         RETURNING {SPEC_COLUMNS}"
    );
    let inserted: Option<ResearchAnalysisSpecRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.project_id)
        .bind(input.protocol_version_id)
        .bind(&input.method)
        .bind(&use_mode)
        .bind(&estimand)
        .bind(&input.parameters)
        .bind(&inputs_value)
        .bind(&tolerance_value)
        .bind(&canonical_hash)
        .bind(input.created_by)
        .fetch_optional(&mut *conn)
        .await?;
    if let Some(row) = inserted {
        return Ok((row, true));
    }
    let select = format!(
        "SELECT {SPEC_COLUMNS} FROM research_analysis_spec
          WHERE tenant_id = $1 AND project_id = $2 AND canonical_hash = $3"
    );
    let existing: Option<ResearchAnalysisSpecRow> = sqlx::query_as(sqlx::AssertSqlSafe(select))
        .bind(tenant.as_uuid())
        .bind(input.project_id)
        .bind(&canonical_hash)
        .fetch_optional(&mut *conn)
        .await?;
    existing
        .map(|row| (row, false))
        .ok_or(ResearchAnalysisStoreError::NotFound(
            "research analysis spec",
        ))
}

/// Read one specification of this tenant.
pub async fn spec_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    spec_id: Uuid,
) -> Result<Option<ResearchAnalysisSpecRow>, ResearchAnalysisStoreError> {
    let sql = format!(
        "SELECT {SPEC_COLUMNS} FROM research_analysis_spec WHERE tenant_id = $1 AND id = $2"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(spec_id)
        .fetch_optional(&mut *conn)
        .await?)
}

/// Resolve the pinned content hash an input ref names in this tenant.
///
/// Evidence, observation and claim rows pin their own `content_hash`; a corpus version must be
/// sealed and a document must carry a content hash — an open corpus version or a hashless
/// document is refused (`analysis_invalid`).
pub async fn input_hash_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &AnalysisInputRef,
) -> Result<String, ResearchAnalysisStoreError> {
    let sql = match input.kind.as_str() {
        "research_evidence" => {
            "SELECT content_hash FROM research_evidence WHERE tenant_id = $1 AND id = $2"
        }
        "research_observation" => {
            "SELECT content_hash FROM research_observation WHERE tenant_id = $1 AND id = $2"
        }
        "research_claim" => {
            "SELECT content_hash FROM research_claim WHERE tenant_id = $1 AND id = $2"
        }
        "research_corpus_version" => {
            "SELECT content_hash FROM research_corpus_version WHERE tenant_id = $1 AND id = $2"
        }
        "document" => "SELECT content_hash FROM document WHERE tenant_id = $1 AND id = $2",
        _ => {
            return Err(ResearchAnalysisStoreError::Invalid(
                "input kind is not one of the analysis input kinds",
            ));
        }
    };
    let row: Option<Option<String>> = sqlx::query_scalar(sql)
        .bind(tenant.as_uuid())
        .bind(input.id)
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        None => Err(ResearchAnalysisStoreError::NotFound(
            match input.kind.as_str() {
                "research_evidence" => "research evidence",
                "research_observation" => "research observation",
                "research_claim" => "research claim",
                "research_corpus_version" => "research corpus version",
                _ => "document",
            },
        )),
        Some(None) => Err(ResearchAnalysisStoreError::Invalid(
            "the input has no pinned content hash (a sealed corpus version or a document with a content hash is required)",
        )),
        Some(Some(hash)) => {
            if valid_hash(&hash) {
                Ok(hash)
            } else {
                Err(ResearchAnalysisStoreError::Invalid(
                    "the input content hash is malformed",
                ))
            }
        }
    }
}

/// The rights snapshot of an evidence input: the evidence row's own rights, falling back to
/// the linked research source's rights when the evidence has none (README §4.6). Document-only
/// evidence has no source row and still records its rights snapshot.
pub async fn input_rights_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &AnalysisInputRef,
) -> Result<Option<Value>, ResearchAnalysisStoreError> {
    if input.kind != "research_evidence" {
        return Ok(None);
    }
    let rights: Option<Option<Value>> = sqlx::query_scalar(
        "SELECT COALESCE(e.rights, s.rights)
           FROM research_evidence e
           LEFT JOIN research_source s
             ON s.tenant_id = e.tenant_id AND s.id = e.research_source_id
          WHERE e.tenant_id = $1 AND e.id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(input.id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(rights.flatten())
}

/// The approvals a manifest records and re-verifies: the accepting gate of each claim input
/// and the protocol-lock gate of the spec's protocol version. Sorted so the manifest is
/// canonical.
pub async fn approvals_for_spec_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Option<Uuid>,
    inputs: &[AnalysisInputRef],
) -> Result<Vec<Value>, ResearchAnalysisStoreError> {
    let mut approvals: Vec<(String, String, Uuid, String)> = Vec::new();
    if let Some(version_id) = protocol_version_id {
        let target = format!("research_protocol_version/{version_id}");
        let row: Option<(Uuid, String)> = sqlx::query_as(
            "SELECT id, status FROM approval
              WHERE tenant_id = $1 AND gate = 'research.protocol.lock'
                AND meta->>'target' = $2
              ORDER BY created_at DESC, id DESC
              LIMIT 1",
        )
        .bind(tenant.as_uuid())
        .bind(&target)
        .fetch_optional(&mut *conn)
        .await?;
        if let Some((approval_id, status)) = row {
            approvals.push((
                target,
                "research.protocol.lock".to_owned(),
                approval_id,
                status,
            ));
        }
    }
    for input in inputs {
        if input.kind != "research_claim" {
            continue;
        }
        let row: Option<Option<Uuid>> = sqlx::query_scalar(
            "SELECT approval_id FROM research_claim WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(input.id)
        .fetch_optional(&mut *conn)
        .await?;
        let Some(Some(approval_id)) = row else {
            continue;
        };
        let approval: Option<(String, String)> =
            sqlx::query_as("SELECT gate, status FROM approval WHERE tenant_id = $1 AND id = $2")
                .bind(tenant.as_uuid())
                .bind(approval_id)
                .fetch_optional(&mut *conn)
                .await?;
        if let Some((gate, status)) = approval {
            approvals.push((
                format!("research_claim/{}", input.id),
                gate,
                approval_id,
                status,
            ));
        }
    }
    approvals.sort_by(|a, b| (&a.0, &a.1, a.2).cmp(&(&b.0, &b.1, b.2)));
    approvals.dedup();
    Ok(approvals
        .into_iter()
        .map(|(target, gate, approval_id, status)| {
            json!({
                "gate": gate,
                "target": target,
                "approval_id": approval_id,
                "status": status,
            })
        })
        .collect())
}

/// Record one analysis run (append-only).
pub async fn run_insert_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewAnalysisRun,
) -> Result<ResearchAnalysisRunRow, ResearchAnalysisStoreError> {
    if !EXECUTOR_KINDS.contains(&input.executor_kind.as_str()) {
        return Err(ResearchAnalysisStoreError::Invalid(
            "executor_kind is in_process or engine_invoke",
        ));
    }
    if input.engine.trim().is_empty() {
        return Err(ResearchAnalysisStoreError::Invalid(
            "engine must not be empty",
        ));
    }
    if !valid_hash(&input.result_hash) || !valid_hash(&input.manifest_hash) {
        return Err(ResearchAnalysisStoreError::Invalid(
            "result_hash and manifest_hash must be 64 lowercase hex characters",
        ));
    }
    if !input.manifest.is_object() {
        return Err(ResearchAnalysisStoreError::Invalid(
            "manifest must be a JSON object",
        ));
    }
    if !input.tolerances.is_object() {
        return Err(ResearchAnalysisStoreError::Invalid(
            "tolerances must be a JSON object",
        ));
    }
    let spec_use_mode: Option<String> = sqlx::query_scalar(
        "SELECT use_mode FROM research_analysis_spec WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(input.spec_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(use_mode) = spec_use_mode else {
        return Err(ResearchAnalysisStoreError::NotFound(
            "research analysis spec",
        ));
    };
    let document_exists: Option<i32> =
        sqlx::query_scalar("SELECT 1 FROM document WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(input.result_document_id)
            .fetch_optional(&mut *conn)
            .await?;
    if document_exists.is_none() {
        return Err(ResearchAnalysisStoreError::NotFound("document"));
    }
    let sql = format!(
        "INSERT INTO research_analysis_run
             (tenant_id, spec_id, executor_kind, engine, engine_version, use_mode, seed,
              tolerances, invocation_ids, result_document_id, result_hash, manifest, manifest_hash,
              created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
         RETURNING {RUN_COLUMNS}"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.spec_id)
        .bind(&input.executor_kind)
        .bind(input.engine.trim())
        .bind(&input.engine_version)
        .bind(&use_mode)
        .bind(input.seed)
        .bind(&input.tolerances)
        .bind(&input.invocation_ids)
        .bind(input.result_document_id)
        .bind(&input.result_hash)
        .bind(&input.manifest)
        .bind(&input.manifest_hash)
        .bind(input.created_by)
        .fetch_one(&mut *conn)
        .await?)
}

/// Read one run of this tenant.
pub async fn run_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<Option<ResearchAnalysisRunRow>, ResearchAnalysisStoreError> {
    let sql =
        format!("SELECT {RUN_COLUMNS} FROM research_analysis_run WHERE tenant_id = $1 AND id = $2");
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(run_id)
        .fetch_optional(&mut *conn)
        .await?)
}

/// List runs of this tenant, optionally filtered by project and/or spec, newest first.
pub async fn run_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Option<Uuid>,
    spec_id: Option<Uuid>,
    limit: i64,
) -> Result<Vec<ResearchAnalysisRunRow>, ResearchAnalysisStoreError> {
    let limit = limit.clamp(1, 200);
    let sql = "SELECT r.id, r.spec_id, r.executor_kind, r.engine, r.engine_version, r.use_mode, \
                      r.seed, r.tolerances, r.invocation_ids, r.result_document_id, \
                      r.result_hash, r.manifest, r.manifest_hash, r.created_by, r.created_at
                 FROM research_analysis_run r
                 JOIN research_analysis_spec s
                   ON s.tenant_id = r.tenant_id AND s.id = r.spec_id
                WHERE r.tenant_id = $1
                  AND ($2::uuid IS NULL OR s.project_id = $2)
                  AND ($3::uuid IS NULL OR r.spec_id = $3)
                ORDER BY r.created_at DESC, r.id DESC
                LIMIT $4";
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(spec_id)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?)
}

/// Input hashes, rights and approvals of one spec, in the manifest's canonical shape.
pub async fn manifest_inputs_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    spec: &ResearchAnalysisSpecRow,
) -> Result<(Vec<Value>, Vec<Value>, Vec<Value>), ResearchAnalysisStoreError> {
    let inputs = decode_inputs(&spec.inputs)?;
    let mut input_hashes = Vec::with_capacity(inputs.len());
    let mut rights = Vec::new();
    for item in &inputs {
        let hash = input_hash_tx(&mut *conn, tenant, item).await?;
        input_hashes.push(json!({
            "kind": item.kind,
            "id": item.id,
            "hash": hash,
        }));
        if let Some(snapshot) = input_rights_tx(&mut *conn, tenant, item).await? {
            rights.push(json!({
                "kind": item.kind,
                "id": item.id,
                "rights": snapshot,
            }));
        }
    }
    let approvals =
        approvals_for_spec_tx(&mut *conn, tenant, spec.protocol_version_id, &inputs).await?;
    Ok((input_hashes, rights, approvals))
}

/// The pinned context of an analysis manifest (README §4.6), resolved from the ledger rows:
/// the protocol version, the project's pinned profile version, the evidence inputs' source
/// retrieval metadata, the extraction/appraisal proposal versions and the supersession links
/// of the claim and observation inputs.
pub async fn manifest_context_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    spec: &ResearchAnalysisSpecRow,
) -> Result<ManifestContext, ResearchAnalysisStoreError> {
    let protocol = match spec.protocol_version_id {
        Some(version_id) => {
            let found: Option<(i32, String)> = sqlx::query_as(
                "SELECT version_no, content_hash FROM research_protocol_version
                  WHERE tenant_id = $1 AND id = $2",
            )
            .bind(tenant.as_uuid())
            .bind(version_id)
            .fetch_optional(&mut *conn)
            .await?;
            found.map(|(version_no, content_hash)| {
                json!({
                    "version_id": version_id,
                    "version_no": version_no,
                    "content_hash": content_hash,
                })
            })
        }
        None => None,
    };
    let mut languages: Vec<String> = Vec::new();
    let mut profile_locale = "en".to_owned();
    let profile = match crate::research_profile::profile_pin_get_tx(
        &mut *conn,
        tenant,
        spec.project_id,
    )
    .await
    {
        Ok(Some(pin)) => {
            let version = match crate::research_profile::profile_version_get_tx(
                &mut *conn,
                tenant,
                pin.profile_version_id,
            )
            .await
            {
                Ok(version) => version,
                Err(crate::research_profile::ResearchProfileStoreError::Database(error)) => {
                    return Err(ResearchAnalysisStoreError::Database(error));
                }
                Err(_) => {
                    return Err(ResearchAnalysisStoreError::Invalid(
                        "the pinned research profile version cannot be read",
                    ));
                }
            };
            if let Some(items) = version
                .definition
                .get("languages")
                .and_then(Value::as_array)
            {
                for item in items {
                    if let Some(language) = item
                        .as_str()
                        .map(str::trim)
                        .filter(|value| !value.is_empty())
                        && !languages.iter().any(|existing| existing == language)
                    {
                        languages.push(language.to_owned());
                    }
                }
            }
            if let Some(template) = version
                .definition
                .get("templates")
                .and_then(|templates| templates.get("default"))
            {
                profile_locale = crate::research_output::template_locale(template).to_owned();
            }
            Some(json!({
                "version_id": pin.profile_version_id,
                "version_no": pin.version_no,
                "content_hash": pin.content_hash,
            }))
        }
        Ok(None) => None,
        Err(crate::research_profile::ResearchProfileStoreError::Database(error)) => {
            return Err(ResearchAnalysisStoreError::Database(error));
        }
        Err(crate::research_profile::ResearchProfileStoreError::NotFound(_)) => None,
        Err(_) => {
            return Err(ResearchAnalysisStoreError::Invalid(
                "the pinned research profile version cannot be read",
            ));
        }
    };
    let translation = json!({
        "languages": languages,
        "template_locale": profile_locale,
    });
    let inputs = decode_inputs(&spec.inputs)?;
    let mut corpus: Vec<Value> = Vec::new();
    for item in &inputs {
        if item.kind != "research_corpus_version"
            || corpus
                .iter()
                .any(|entry| entry.get("version_id") == Some(&json!(item.id)))
        {
            continue;
        }
        let found: Option<(i32, Option<String>)> = sqlx::query_as(
            "SELECT version_no, content_hash FROM research_corpus_version
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(item.id)
        .fetch_optional(&mut *conn)
        .await?;
        if let Some((version_no, content_hash)) = found {
            corpus.push(json!({
                "version_id": item.id,
                "version_no": version_no,
                "content_hash": content_hash,
            }));
        }
    }
    let mut sources = Vec::new();
    let mut prompts = Vec::new();
    let mut supersessions = Vec::new();
    for item in &inputs {
        if item.kind == "research_evidence" {
            let row: Option<(Option<Uuid>, Option<String>, Option<Value>)> = sqlx::query_as(
                "SELECT e.research_source_id, s.content_hash, s.origin
                   FROM research_evidence e
                   LEFT JOIN research_source s
                     ON s.tenant_id = e.tenant_id AND s.id = e.research_source_id
                  WHERE e.tenant_id = $1 AND e.id = $2",
            )
            .bind(tenant.as_uuid())
            .bind(item.id)
            .fetch_optional(&mut *conn)
            .await?;
            if let Some((Some(source_id), Some(content_hash), Some(origin))) = row {
                sources.push(json!({
                    "evidence_id": item.id,
                    "source_id": source_id,
                    "content_hash": content_hash,
                    "origin": origin,
                }));
            }
            let rows: Vec<(Uuid, String, String, String)> = sqlx::query_as(
                "SELECT id, method, model, prompt_version
                   FROM research_extraction_proposal
                  WHERE tenant_id = $1 AND evidence_id = $2
                  ORDER BY created_at, id",
            )
            .bind(tenant.as_uuid())
            .bind(item.id)
            .fetch_all(&mut *conn)
            .await?;
            for (id, method, model, prompt_version) in rows {
                prompts.push(json!({
                    "kind": "extraction_proposal",
                    "id": id,
                    "target_kind": "evidence",
                    "target_id": item.id,
                    "method": method,
                    "model": model,
                    "prompt_version": prompt_version,
                }));
            }
        }
        if item.kind == "research_claim" || item.kind == "research_observation" {
            let table = if item.kind == "research_claim" {
                "research_claim"
            } else {
                "research_observation"
            };
            let sql = format!(
                "SELECT supersedes_id, superseded_by FROM {table}
                  WHERE tenant_id = $1 AND id = $2"
            );
            let row: Option<(Option<Uuid>, Option<Uuid>)> =
                sqlx::query_as(sqlx::AssertSqlSafe(sql))
                    .bind(tenant.as_uuid())
                    .bind(item.id)
                    .fetch_optional(&mut *conn)
                    .await?;
            if let Some((supersedes_id, superseded_by)) = row
                && (supersedes_id.is_some() || superseded_by.is_some())
            {
                supersessions.push(json!({
                    "kind": item.kind,
                    "id": item.id,
                    "supersedes_id": supersedes_id,
                    "superseded_by": superseded_by,
                }));
            }
        }
        let target_kind = match item.kind.as_str() {
            "research_evidence" => Some("evidence"),
            "research_claim" => Some("claim"),
            "research_observation" => Some("observation"),
            "document" => Some("document"),
            _ => None,
        };
        if let Some(target_kind) = target_kind {
            let rows: Vec<(Uuid, String, String, String, String)> = sqlx::query_as(
                "SELECT id, framework, method, model, prompt_version
                   FROM research_appraisal_draft
                  WHERE tenant_id = $1 AND target_kind = $2 AND target_id = $3
                  ORDER BY created_at, id",
            )
            .bind(tenant.as_uuid())
            .bind(target_kind)
            .bind(item.id)
            .fetch_all(&mut *conn)
            .await?;
            for (id, framework, method, model, prompt_version) in rows {
                prompts.push(json!({
                    "kind": "appraisal_draft",
                    "id": id,
                    "target_kind": target_kind,
                    "target_id": item.id,
                    "framework": framework,
                    "method": method,
                    "model": model,
                    "prompt_version": prompt_version,
                }));
            }
        }
    }
    prompts.sort_by(|left, right| {
        let key = |value: &Value| {
            (
                value
                    .get("kind")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned(),
                value
                    .get("target_id")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned(),
                value
                    .get("id")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned(),
            )
        };
        key(left).cmp(&key(right))
    });
    let terminology = crate::research_terminology_mapping::accepted_mapping_manifest_tx(
        &mut *conn,
        tenant,
        spec.project_id,
    )
    .await?;
    Ok(ManifestContext {
        protocol,
        profile,
        corpus,
        translation,
        sources,
        prompts,
        supersessions,
        terminology,
    })
}

/// The action name of each recorded engine invocation, in the given order (`None` when the
/// `action_invocation` row is missing).
pub async fn invocation_actions_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    invocation_ids: &[Uuid],
) -> Result<Vec<Option<String>>, ResearchAnalysisStoreError> {
    let mut actions = Vec::with_capacity(invocation_ids.len());
    for invocation_id in invocation_ids {
        let action: Option<String> = sqlx::query_scalar(
            "SELECT action FROM action_invocation WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(invocation_id)
        .fetch_optional(&mut *conn)
        .await?;
        actions.push(action);
    }
    Ok(actions)
}

/// Verify every hash and ledger fact a run's manifest names (R5.3 and the full-snapshot check).
///
/// Checks: the result document (content hash column and the sha256 of its body; a NULL body is
/// an issue) against `run.result_hash`; the spec's canonical hash recomputed from its fields;
/// the manifest hash
/// recomputed from the manifest; every input hash currently resolvable; every recorded engine
/// invocation id; every recorded approval's current status. Also returns the externally
/// sourced input documents for the caller to re-fetch.
pub async fn snapshot_verify_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<SnapshotCheck, ResearchAnalysisStoreError> {
    let run = run_get_tx(&mut *conn, tenant, run_id).await?.ok_or(
        ResearchAnalysisStoreError::NotFound("research analysis run"),
    )?;
    let spec = spec_get_tx(&mut *conn, tenant, run.spec_id).await?.ok_or(
        ResearchAnalysisStoreError::NotFound("research analysis spec"),
    )?;
    let mut issues = Vec::new();

    // 1. The result document: its recorded hash column and the sha256 of its body.
    let document: Option<(Option<String>, Option<String>)> =
        sqlx::query_as("SELECT content_hash, body FROM document WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(run.result_document_id)
            .fetch_optional(&mut *conn)
            .await?;
    match document {
        None => issues.push(SnapshotIssue {
            item: "result_document".to_owned(),
            expected: run.result_hash.clone(),
            actual: "missing".to_owned(),
        }),
        Some((content_hash, body)) => {
            if content_hash.as_deref() != Some(run.result_hash.as_str()) {
                issues.push(SnapshotIssue {
                    item: "result_document.content_hash".to_owned(),
                    expected: run.result_hash.clone(),
                    actual: content_hash.unwrap_or_else(|| "null".to_owned()),
                });
            }
            match body {
                // A result document without bytes cannot be verified: the hash column alone is
                // not evidence the recorded result exists.
                None => issues.push(SnapshotIssue {
                    item: "result_document".to_owned(),
                    expected: run.result_hash.clone(),
                    actual: "null body".to_owned(),
                }),
                Some(body) => {
                    let body_hash = crate::record::record_page::sha256_hex(body.as_bytes());
                    if body_hash != run.result_hash {
                        issues.push(SnapshotIssue {
                            item: "result_document.body".to_owned(),
                            expected: run.result_hash.clone(),
                            actual: body_hash,
                        });
                    }
                }
            }
        }
    }

    // 2. The spec hash recomputed from its immutable fields.
    let inputs = decode_inputs(&spec.inputs)?;
    let tolerance: Tolerance = serde_json::from_value(spec.tolerance.clone()).map_err(|_| {
        ResearchAnalysisStoreError::Invalid("the spec tolerance is not a {relative, absolute}")
    })?;
    let recomputed_spec = spec_canonical_hash(
        spec.protocol_version_id,
        &spec.method,
        &spec.use_mode,
        &spec.estimand,
        &spec.parameters,
        &inputs,
        &tolerance,
    );
    if recomputed_spec != spec.canonical_hash {
        issues.push(SnapshotIssue {
            item: "spec_hash".to_owned(),
            expected: spec.canonical_hash.clone(),
            actual: recomputed_spec,
        });
    }

    // 3. The manifest hash recomputed from the manifest.
    let recomputed_manifest = manifest_hash(&run.manifest);
    if recomputed_manifest != run.manifest_hash {
        issues.push(SnapshotIssue {
            item: "manifest_hash".to_owned(),
            expected: run.manifest_hash.clone(),
            actual: recomputed_manifest,
        });
    }

    // 4. Every input hash the manifest names, resolved now.
    let manifest_inputs = run
        .manifest
        .get("inputs")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut external_inputs = Vec::new();
    for entry in &manifest_inputs {
        let kind = entry.get("kind").and_then(Value::as_str).unwrap_or("");
        let id = entry
            .get("id")
            .and_then(Value::as_str)
            .and_then(|text| Uuid::parse_str(text).ok());
        let recorded = entry.get("hash").and_then(Value::as_str).unwrap_or("");
        let Some(id) = id else {
            issues.push(SnapshotIssue {
                item: format!("input:{kind}/?"),
                expected: recorded.to_owned(),
                actual: "unparseable id".to_owned(),
            });
            continue;
        };
        let item = AnalysisInputRef {
            kind: kind.to_owned(),
            id,
        };
        match input_hash_tx(&mut *conn, tenant, &item).await {
            Ok(current) => {
                if current != recorded {
                    issues.push(SnapshotIssue {
                        item: format!("input:{kind}/{id}"),
                        expected: recorded.to_owned(),
                        actual: current,
                    });
                }
            }
            Err(ResearchAnalysisStoreError::NotFound(_)) => issues.push(SnapshotIssue {
                item: format!("input:{kind}/{id}"),
                expected: recorded.to_owned(),
                actual: "missing".to_owned(),
            }),
            Err(ResearchAnalysisStoreError::Invalid(_)) => issues.push(SnapshotIssue {
                item: format!("input:{kind}/{id}"),
                expected: recorded.to_owned(),
                actual: "no pinned hash".to_owned(),
            }),
            Err(error) => return Err(error),
        }
        if kind == "document" {
            let external_ref: Option<Option<String>> = sqlx::query_scalar(
                "SELECT external_ref FROM document WHERE tenant_id = $1 AND id = $2",
            )
            .bind(tenant.as_uuid())
            .bind(id)
            .fetch_optional(&mut *conn)
            .await?;
            if let Some(Some(url)) = external_ref
                && (url.starts_with("https://") || url.starts_with("http://"))
            {
                external_inputs.push(ExternalInput {
                    kind: kind.to_owned(),
                    id,
                    url,
                    recorded_hash: recorded.to_owned(),
                });
            }
        }
    }

    // 5. The engine invocations the run recorded.
    let manifest_tools = run
        .manifest
        .get("tools")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if run.invocation_ids.len() != manifest_tools.len() {
        issues.push(SnapshotIssue {
            item: "tools".to_owned(),
            expected: manifest_tools.len().to_string(),
            actual: run.invocation_ids.len().to_string(),
        });
    }
    for (index, invocation_id) in run.invocation_ids.iter().enumerate() {
        let action: Option<String> = sqlx::query_scalar(
            "SELECT action FROM action_invocation WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(invocation_id)
        .fetch_optional(&mut *conn)
        .await?;
        let expected_action = manifest_tools
            .get(index)
            .and_then(|tool| tool.get("action"))
            .and_then(Value::as_str)
            .unwrap_or("");
        match action {
            Some(action) if action == expected_action => {}
            Some(action) => issues.push(SnapshotIssue {
                item: format!("tool:{expected_action}"),
                expected: expected_action.to_owned(),
                actual: action,
            }),
            None => issues.push(SnapshotIssue {
                item: format!("tool:{expected_action}"),
                expected: expected_action.to_owned(),
                actual: "missing".to_owned(),
            }),
        }
    }

    // 6. The approvals the manifest records.
    let manifest_approvals = run
        .manifest
        .get("approvals")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for entry in &manifest_approvals {
        let approval_id = entry
            .get("approval_id")
            .and_then(Value::as_str)
            .and_then(|text| Uuid::parse_str(text).ok());
        let recorded = entry.get("status").and_then(Value::as_str).unwrap_or("");
        let Some(approval_id) = approval_id else {
            continue;
        };
        let status: Option<String> =
            sqlx::query_scalar("SELECT status FROM approval WHERE tenant_id = $1 AND id = $2")
                .bind(tenant.as_uuid())
                .bind(approval_id)
                .fetch_optional(&mut *conn)
                .await?;
        let current = status.unwrap_or_else(|| "missing".to_owned());
        if current != recorded {
            issues.push(SnapshotIssue {
                item: format!("approval:{approval_id}"),
                expected: recorded.to_owned(),
                actual: current,
            });
        }
    }

    // 7. The project's accepted terminology mappings the manifest pins (R17-C).
    let current_terminology = Value::Array(
        crate::research_terminology_mapping::accepted_mapping_manifest_tx(
            &mut *conn,
            tenant,
            spec.project_id,
        )
        .await?,
    );
    let recorded_terminology = run
        .manifest
        .get("terminology")
        .cloned()
        .unwrap_or_else(|| Value::Array(Vec::new()));
    if recorded_terminology != current_terminology {
        issues.push(SnapshotIssue {
            item: "terminology".to_owned(),
            expected: content_hash(&recorded_terminology),
            actual: content_hash(&current_terminology),
        });
    }

    // 8. The corpus versions, the profile's translation frame and the evidence rights the
    // manifest pins (R18-A, README §4.6): they must still agree with the rows.
    let fresh_context = manifest_context_tx(&mut *conn, tenant, &spec).await?;
    // A manifest recorded before the R18-A schema carries no corpus/translation/rights key;
    // that absence is the old schema, not drift. A present key must agree with the rows.
    if let Some(recorded_corpus) = run.manifest.get("corpus")
        && *recorded_corpus != json!(fresh_context.corpus)
    {
        issues.push(SnapshotIssue {
            item: "corpus".to_owned(),
            expected: content_hash(recorded_corpus),
            actual: content_hash(&json!(fresh_context.corpus)),
        });
    }
    if let Some(recorded_translation) = run.manifest.get("translation")
        && *recorded_translation != fresh_context.translation
    {
        issues.push(SnapshotIssue {
            item: "translation".to_owned(),
            expected: content_hash(recorded_translation),
            actual: content_hash(&fresh_context.translation),
        });
    }
    let (_, fresh_rights, _) = manifest_inputs_tx(&mut *conn, tenant, &spec).await?;
    if let Some(recorded_rights) = run.manifest.get("rights")
        && *recorded_rights != json!(fresh_rights)
    {
        issues.push(SnapshotIssue {
            item: "rights".to_owned(),
            expected: content_hash(recorded_rights),
            actual: content_hash(&json!(fresh_rights)),
        });
    }

    Ok(SnapshotCheck {
        run,
        spec,
        issues,
        external_inputs,
    })
}

// ── R20-C — diagnostic decision and publishability (S3) ──────────────────────────────────

/// One `research_diagnostic_decision` row (R20-C, S3; append-only): the human diagnostic
/// verdict on one analysis run. The latest row per run wins; absence means `unreviewed`.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchDiagnosticDecisionRow {
    /// Row id.
    pub id: Uuid,
    /// Owning tenant.
    pub tenant_id: Uuid,
    /// The analysis run diagnosed.
    pub run_id: Uuid,
    /// `unreviewed | accepted | rejected`.
    pub decision: String,
    /// Free-text note.
    pub note: String,
    /// The person who recorded the decision.
    pub decided_by: Option<Uuid>,
    /// When it was recorded.
    pub created_at: DateTime<Utc>,
}

const DIAGNOSTIC_DECISION_COLUMNS: &str =
    "id, tenant_id, run_id, decision, note, decided_by, created_at";

/// Whether an analysis run may be compiled/published: the run's `use_mode` must be
/// `publication` and its current diagnostic decision must be `accepted`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunPublishability {
    /// `exploratory | publication`.
    pub use_mode: String,
    /// The current diagnostic decision (`unreviewed` when no row exists).
    pub decision: String,
    /// Whether the run may be published.
    pub publishable: bool,
    /// Why the run is refused: `exploratory`, `unreviewed` or `rejected`.
    pub refusal: Option<&'static str>,
}

/// Record a diagnostic decision for one analysis run (append-only; latest row wins). A
/// `rejected` decision is terminal for its run: a corrected analysis is a new run.
pub async fn diagnostic_decision_record_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    decision: &str,
    note: &str,
    decided_by: Option<Uuid>,
) -> Result<ResearchDiagnosticDecisionRow, ResearchAnalysisStoreError> {
    if !DIAGNOSTIC_DECISIONS.contains(&decision) {
        return Err(ResearchAnalysisStoreError::Invalid(
            "decision is unreviewed, accepted or rejected",
        ));
    }
    let run_exists: Option<i32> =
        sqlx::query_scalar("SELECT 1 FROM research_analysis_run WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(run_id)
            .fetch_optional(&mut *conn)
            .await?;
    if run_exists.is_none() {
        return Err(ResearchAnalysisStoreError::NotFound(
            "research analysis run",
        ));
    }
    // Serialise decisions for one run on an advisory lock (same pattern as the R20-AUDIT
    // serialisation): a concurrent reject cannot race an accept.
    let key = format!("research.diagnostic_decision:{}:{run_id}", tenant.as_uuid());
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(&key)
        .fetch_one(&mut *conn)
        .await?;
    if let Some(current) = diagnostic_decision_current_tx(&mut *conn, tenant, run_id).await?
        && current.decision == "rejected"
        && decision != "rejected"
    {
        return Err(ResearchAnalysisStoreError::Invalid(
            "a rejected diagnostic decision is terminal for its run; a corrected analysis is a new run",
        ));
    }
    let sql = format!(
        "INSERT INTO research_diagnostic_decision
             (tenant_id, run_id, decision, note, decided_by)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING {DIAGNOSTIC_DECISION_COLUMNS}"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(run_id)
        .bind(decision)
        .bind(note.trim())
        .bind(decided_by)
        .fetch_one(&mut *conn)
        .await?)
}

/// The current diagnostic decision of one analysis run (latest row), `None` when unreviewed.
pub async fn diagnostic_decision_current_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<Option<ResearchDiagnosticDecisionRow>, ResearchAnalysisStoreError> {
    let sql = format!(
        "SELECT {DIAGNOSTIC_DECISION_COLUMNS} FROM research_diagnostic_decision
          WHERE tenant_id = $1 AND run_id = $2
          ORDER BY created_at DESC, id DESC
          LIMIT 1"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(run_id)
        .fetch_optional(&mut *conn)
        .await?)
}

/// The diagnostic decisions recorded for one analysis run, newest first.
pub async fn diagnostic_decision_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<Vec<ResearchDiagnosticDecisionRow>, ResearchAnalysisStoreError> {
    let sql = format!(
        "SELECT {DIAGNOSTIC_DECISION_COLUMNS} FROM research_diagnostic_decision
          WHERE tenant_id = $1 AND run_id = $2
          ORDER BY created_at DESC, id DESC"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(run_id)
        .fetch_all(&mut *conn)
        .await
        .map_err(ResearchAnalysisStoreError::from)
}

/// Whether one analysis run may be compiled or published: its `use_mode` must be `publication`
/// and its current diagnostic decision `accepted` (R20-C, S3).
pub async fn run_publishability_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<RunPublishability, ResearchAnalysisStoreError> {
    let use_mode: Option<String> = sqlx::query_scalar(
        "SELECT use_mode FROM research_analysis_run WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(use_mode) = use_mode else {
        return Err(ResearchAnalysisStoreError::NotFound(
            "research analysis run",
        ));
    };
    let decision = diagnostic_decision_current_tx(&mut *conn, tenant, run_id)
        .await?
        .map(|row| row.decision)
        .unwrap_or_else(|| "unreviewed".to_owned());
    let refusal = if use_mode != "publication" {
        Some("exploratory")
    } else if decision != "accepted" {
        if decision == "rejected" {
            Some("rejected")
        } else {
            Some("unreviewed")
        }
    } else {
        None
    };
    Ok(RunPublishability {
        use_mode,
        decision,
        publishable: refusal.is_none(),
        refusal,
    })
}
