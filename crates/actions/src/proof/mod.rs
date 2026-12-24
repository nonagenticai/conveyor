#![forbid(unsafe_code)]
//! The delivery-proof actions — SPEC_V2 §5.3/§5.4, issue #744.
//!
//! A certificate is written from what the **engine already recorded**, never from what a caller
//! says the prover said. The two steps are separate on purpose:
//!
//! 1. the caller invokes the declared external `lean4.check` (or `lean4.prove`) with an
//!    `Idempotency-Key`; the engine owns the HTTP call, the timeout, the breaker, the audit row
//!    and the persisted response (`idempotency_key.response`, 24-hour TTL);
//! 2. [`proofs_record`] names that key and the exact input body it sent, re-computes the
//!    request hash the engine stored, and reads the response the engine persisted.
//!
//! An action handler runs inside one transaction and may not speak HTTP
//! (`crates/api/tests/externals_declared.rs`), so `proofs.record` never calls the prover. It
//! cannot be made to: there is no `reqwest` in this crate's action modules, and the registry
//! refuses an external handler with no declaration.
//!
//! [`proofs_reverify`] is the comparison half of a re-check, not a prover call: the caller runs a
//! **fresh** `lean4.check` on the stored source (a new key), then names both the stored
//! certificate and that new invocation, and this action refuses unless the two agree on the
//! source, the verdict and the recomputed certificate digest. The `proof` table is append-only,
//! so a successful re-verification returns the stored row unchanged — it is a replay, not a
//! second claim.

pub mod facts;
pub mod manifest;
pub mod programme;
pub mod render;
pub mod scenario;

use conveyor_domain::TenantId;
use conveyor_domain::compare::content_hash;
use conveyor_store as store;
use conveyor_store::idempotency::{self, Lookup};
use conveyor_store::proof::{self, LinkGrade, NewProof, Proof, ProofStoreError, ProofTrust};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

/// The prover actions a certificate can be built from. The scope of the idempotency row is the
/// action's own name, so these are also the scopes the lookup uses.
const VERIFIABLE: [&str; 2] = ["lean4.check", "lean4.prove"];

/// Derive a certificate's link grade from its facts `kind` (#2335, #2580).
///
/// The canonical vocabulary is `assumed | traced | extracted` (#3002 S5): a `trace` facts
/// document is an observed run checked against `TraceModel.lean`, so its link is `traced`;
/// every other facts kind this plane produces (`slice`, `programme`, `package`, `unit_record`,
/// `unit_ledger`, `scenario_contract`) describes a hand-written model, so its link is
/// `assumed`. The grade is derived here from the producer's own document, never taken from the
/// caller; `extracted` is never produced on this plane.
fn derived_link_grade(kind: &str) -> LinkGrade {
    if kind == "trace" {
        LinkGrade::Traced
    } else {
        LinkGrade::Assumed
    }
}

/// Whether a facts document claims `extracted` linkage in any of its producer metadata fields.
///
/// Until an extraction producer record exists on this plane, a certificate must not masquerade
/// as code-level evidence: the top-level `link_grade`/`grade`/`backend` and the nested `link`
/// metadata are all checked, not only one spelling.
fn facts_claim_extracted(facts: &Value) -> bool {
    let extracted = |value: Option<&Value>| value.and_then(Value::as_str) == Some("extracted");
    extracted(facts.get("link_grade"))
        || extracted(facts.get("grade"))
        || extracted(facts.get("backend"))
        || extracted(facts.pointer("/link/link_grade"))
        || extracted(facts.pointer("/link/grade"))
        || extracted(facts.pointer("/link/backend"))
}

/// `proofs.record`'s input.
///
/// There is deliberately **no** `verdict` field: a caller cannot state an outcome, only name an
/// engine invocation that already has one.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProofRecordIn {
    /// The prover action whose persisted response this certificate records.
    #[serde(default = "default_check")]
    pub action: String,
    /// That action's `Idempotency-Key` — the durable name of the invocation.
    pub idempotency_key: String,
    /// The exact input body sent to that action. Its request hash must match the stored one,
    /// which is what binds the certificate's source to what the prover actually checked.
    pub invocation_input: Value,
    /// `card | run | wbs_node | release | programme | package | unit_ledger | unit`.
    pub subject_type: String,
    /// The subject row this certificate is about.
    pub subject_id: Uuid,
    /// The specification the statement answers.
    pub spec_name: String,
    /// That specification's SHA-256 (64 lower-case hex characters).
    pub spec_sha256: String,
    /// The facts, canonically serialised. Its digest is computed here, never accepted.
    pub facts_canonical: String,
    /// The theorem the source closes; the source must actually declare it.
    pub theorem: String,
    /// `kernel` (`by decide`) or `native` (`native_decide`).
    pub trust: String,
}

fn default_check() -> String {
    "lean4.check".to_owned()
}

/// `proofs.reverify`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProofReverifyIn {
    /// The stored certificate under re-verification.
    pub proof_id: Uuid,
    /// The prover action of the fresh check.
    #[serde(default = "default_check")]
    pub action: String,
    /// The **fresh** invocation's key. It must differ from the certificate's own, or the
    /// "re-verification" would only replay the original call.
    pub idempotency_key: String,
    /// The exact input body sent for the fresh check.
    pub invocation_input: Value,
}

/// `proofs.get`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProofGetIn {
    /// The certificate's row id.
    pub id: Uuid,
}

/// `proofs.list`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProofListIn {
    /// `card | run | wbs_node | release | programme | package | unit_ledger | unit`.
    pub subject_type: String,
    /// The subject row.
    pub subject_id: Uuid,
}

/// `proofs.catalogue`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProofCatalogueIn {
    /// How many certificates to return. Clamped to `1..=200` by both the handler and the store
    /// query; a caller cannot ask for an unbounded read.
    pub limit: u16,
}

/// `proofs.catalogue`'s output (#2423 P3).
///
/// Three recorded sources, never a computed verdict: the certificates are the tenant's `proof`
/// rows newest-first, and `extractions`/`gaps` are read verbatim from the installed extraction
/// index (each row carries the manifest it was derived from as `source`). An action that
/// synthesised a row it did not read would make the catalogue a claim rather than a record.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProofCatalogueOut {
    /// The tenant's certificates, newest first and bounded by the (clamped) limit.
    pub certificates: Vec<ProofOut>,
    /// The lake-verified extractions from the installed index, each labelled with its manifest.
    pub extractions: Value,
    /// The named gaps from the installed index. A gap is never rendered as a proof.
    pub gaps: Value,
}

/// `proofs.render`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProofRenderIn {
    /// The facts, canonically serialised (the same document `proofs.record` will store).
    pub facts_canonical: String,
    /// The theorem the source must close.
    pub theorem: String,
}

/// `proofs.render`'s output: the exact source `lean4.check` must be given.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProofRenderOut {
    /// The source the renderer emits for these facts.
    pub lean_source: String,
    /// The digest of the canonical facts.
    pub facts_sha256: String,
    /// The model digest the facts name; the binary embeds the same model.
    pub model_sha256: String,
    /// The specification pin the facts carry.
    pub spec_sha256: String,
}

/// `proofs.attest`'s input: the chartered unit whose facts the engine derives.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProofAttestIn {
    /// The `development_project` id. The certificate's subject is this row.
    pub development_project_id: Uuid,
}

/// `proofs.attest`'s output: the facts, the source the prover must check, and the digests.
///
/// It writes nothing. The caller sends `lean_source` to `lean4.check` and then names that
/// invocation and this exact `facts_canonical` in `proofs.record`; the record path re-derives the
/// facts and refuses a caller's substitute.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProofAttestOut {
    /// Always `unit` for this action.
    pub subject_type: String,
    /// The `development_project` id as a string.
    pub subject_id: String,
    /// The theorem the rendered source closes.
    pub theorem: String,
    /// The specification the certificate answers.
    pub spec_name: String,
    /// Its pinned digest.
    pub spec_sha256: String,
    /// The model digest the binary embeds.
    pub model_sha256: String,
    /// The canonical facts, exactly as `proofs.record` will require them.
    pub facts_canonical: String,
    /// Their digest.
    pub facts_sha256: String,
    /// The source `lean4.check` must be given.
    pub lean_source: String,
}

/// One certificate, as an action answer.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProofOut {
    /// The row id.
    pub id: String,
    /// `card | run | wbs_node | release | programme | package | unit_ledger | unit`.
    pub subject_type: String,
    /// The subject row.
    pub subject_id: String,
    /// The specification the statement answers.
    pub spec_name: String,
    /// That specification's digest.
    pub spec_sha256: String,
    /// The canonical facts.
    pub facts_canonical: String,
    /// The digest of the canonical facts.
    pub facts_sha256: String,
    /// The exact Lean source the prover checked.
    pub lean_source: String,
    /// The theorem the source closes.
    pub theorem: String,
    /// `kernel` or `native`.
    pub trust: String,
    /// `proven` or `unproven`.
    pub verdict: String,
    /// The prover's own computation time.
    pub computation_time_ms: Option<f64>,
    /// The prover build identity, as configured by the conveyor.
    pub prover_identity: Value,
    /// The engine invocation this certificate records.
    pub invocation_id: Option<String>,
    /// That invocation's idempotency key.
    pub idempotency_key: String,
    /// How strongly this certificate's statement is linked to what it is about: `extracted`,
    /// `traced` or `assumed` (#2335). Evidence metadata recorded by the producer path.
    pub link_grade: String,
    /// The evidence document the producer recorded for the link (`{}` when there is none).
    pub link: Value,
    /// The digest of the canonical tuple.
    pub certificate_sha256: String,
    /// When it was written.
    pub created_at: chrono::DateTime<chrono::Utc>,
}

impl ProofOut {
    /// Project a stored row for the wire.
    fn of(row: &Proof) -> Self {
        Self {
            id: row.id.to_string(),
            subject_type: row.subject_type.clone(),
            subject_id: row.subject_id.to_string(),
            spec_name: row.spec_name.clone(),
            spec_sha256: row.spec_sha256.clone(),
            facts_canonical: row.facts_canonical.clone(),
            facts_sha256: row.facts_sha256.clone(),
            lean_source: row.lean_source.clone(),
            theorem: row.theorem.clone(),
            trust: row.trust.clone(),
            verdict: row.verdict.clone(),
            computation_time_ms: row.computation_time_ms,
            prover_identity: row.prover_identity.clone(),
            invocation_id: row.invocation_id.map(|id| id.to_string()),
            idempotency_key: row.idempotency_key.clone(),
            link_grade: row.link_grade.clone(),
            link: row.link.clone(),
            certificate_sha256: row.certificate_sha256.clone(),
            created_at: row.created_at,
        }
    }
}

/// What the engine's persisted invocation says.
struct Resolved {
    /// The source the prover read — taken from the stored request body, never from a caller
    /// field that could disagree with it.
    source: String,
    /// Whether the prover answered `valid` (`/api/check`) or `proven` (`/api/prove`).
    proven: bool,
    /// The prover's own computation time, when it reported one.
    computation_time_ms: Option<f64>,
    /// The engine's `action_invocation` row, when the bookkeeping row is still readable.
    invocation_id: Option<Uuid>,
}

/// A typed `422`: the stable slug a client can switch on, and a detail that names the field.
///
/// The slug is what a gate or an operator acts on (`proof_invocation_unknown` means "run the
/// check first", `proof_verdict_differs` means "the prover changed its answer"), so it is never
/// flattened into one generic "invalid input".
fn refuse(field: &str, code: &'static str, detail: impl Into<String>) -> ActionError {
    ActionError::new(422, code, format!("{field}: {}", detail.into()))
}

/// Read the engine invocation a caller names, and refuse anything that is not a completed,
/// successful call of a verifiable prover action.
///
/// The request-hash check is the whole binding: the stored response is returned only when the
/// body the caller shows here is the body the engine hashed when it made the call.
async fn resolve_invocation(
    conn: &mut PgConnection,
    tenant: TenantId,
    action: &str,
    key: &str,
    invocation_input: &Value,
) -> Result<Resolved, ActionError> {
    if !VERIFIABLE.contains(&action) {
        return Err(refuse(
            "action",
            "proof_action_unknown",
            format!("a certificate is built from a Lean prover call; {action:?} is not one"),
        ));
    }
    let key = key.trim();
    if key.is_empty() {
        return Err(refuse(
            "idempotency_key",
            "proof_key_blank",
            "a certificate names the engine invocation it records",
        ));
    }
    let source = invocation_input
        .get("source")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            refuse(
                "invocation_input",
                "proof_input_not_a_check",
                "the invocation input must be the prover's own request body, carrying `source`",
            )
        })?;

    let hash = idempotency::request_hash(invocation_input);
    let found = idempotency::lookup(&mut *conn, tenant, action, key, &hash)
        .await
        .map_err(|error| {
            tracing::error!(%error, action, "proofs: read the engine invocation");
            ActionError::internal()
        })?;

    let response = match found {
        Lookup::Replay {
            status_code: 200,
            response,
        } => response,
        Lookup::Replay { status_code, .. } => {
            return Err(refuse(
                "idempotency_key",
                "proof_invocation_not_ok",
                format!(
                    "{action} answered {status_code}; only a successful check can be certified"
                ),
            ));
        }
        Lookup::ConflictHash => {
            return Err(refuse(
                "invocation_input",
                "proof_invocation_mismatch",
                "the same Idempotency-Key names a different input; this body is not what the \
                 prover checked",
            ));
        }
        Lookup::InFlight { .. } => {
            return Err(refuse(
                "idempotency_key",
                "proof_invocation_in_flight",
                "the engine has not finished this invocation yet, so there is no verdict to record",
            ));
        }
        Lookup::Miss => {
            return Err(refuse(
                "idempotency_key",
                "proof_invocation_unknown",
                format!(
                    "no live {action} invocation with this key in this tenant \
                     (the engine keeps keys for {} hours)",
                    idempotency::TTL_HOURS
                ),
            ));
        }
    };

    // The engine persists its own `InvocationResponse` envelope — `{output, request_id,
    // duration_ms}` — and the prover's document is its `output`. Reading `response` itself would
    // find no verdict and quietly certify nothing.
    let missing = Value::Null;
    let output = response.get("output").unwrap_or(&missing);
    let proven = match action {
        "lean4.check" => output.get("valid").and_then(Value::as_bool),
        "lean4.prove" => output.get("proven").and_then(Value::as_bool),
        _ => None,
    }
    .ok_or_else(|| {
        refuse(
            "idempotency_key",
            "proof_invocation_shape",
            format!("the persisted {action} response carries no verdict field"),
        )
    })?;
    let computation_time_ms = output.get("computation_time_ms").and_then(Value::as_f64);
    let invocation_id = store::actions::find_invocation_by_key(&mut *conn, tenant, action, key)
        .await
        .map_err(|error| {
            tracing::error!(%error, action, "proofs: read the invocation row");
            ActionError::internal()
        })?;

    Ok(Resolved {
        source: source.to_owned(),
        proven,
        computation_time_ms,
        invocation_id,
    })
}

/// The store's two refusals, as action errors.
///
/// `NotFound` from `insert_tx` is not "no such row": the insert hit a unique constraint and the
/// digest it then looked up is absent, which means this invocation already backs a *different*
/// certificate. One prover call, one certificate — the second claim is refused, never written.
/// The read helpers return `Option`, so they cannot reach this arm.
fn store_failure(error: ProofStoreError, action: &str) -> ActionError {
    match error {
        ProofStoreError::Database(error) => {
            tracing::error!(%error, action, "proofs: store failure");
            ActionError::internal()
        }
        ProofStoreError::NotFound(_) => refuse(
            "idempotency_key",
            "proof_invocation_already_recorded",
            format!(
                "{action}: this invocation already backs a different certificate; one prover \
                 call, one certificate"
            ),
        ),
    }
}

/// The renderer's refusals, as action errors.
fn render_failure(error: render::RenderError) -> ActionError {
    use render::RenderError as Refused;
    match error {
        Refused::UnknownKind(kind) => refuse(
            "facts_canonical",
            "proof_facts_unknown_kind",
            format!(
                "a certificate is about a slice, a programme, a package, a unit ledger, a \
                 unit record, a trace or a scenario contract; {kind:?} is none"
            ),
        ),
        Refused::NotAnObject => refuse(
            "facts_canonical",
            "proof_facts_not_json",
            "the canonical facts must be a JSON object",
        ),
        Refused::Missing(field) => refuse(
            "facts_canonical",
            "proof_facts_incomplete",
            format!("the facts name no {field:?}"),
        ),
        Refused::NotA(detail) => refuse("facts_canonical", "proof_facts_invalid", detail),
        Refused::Forbidden(detail) => refuse("facts_canonical", "proof_facts_invalid", detail),
        Refused::ModelMismatch { named, embedded } => refuse(
            "facts_canonical",
            "proof_model_mismatch",
            format!("the facts name model {named}; this binary embeds {embedded}"),
        ),
        Refused::Incomplete(item) => refuse(
            "facts_canonical",
            "proof_facts_incomplete",
            format!("the facts do not satisfy the model: {item}"),
        ),
        Refused::TheoremName(name) => refuse(
            "theorem",
            "proof_theorem_invalid",
            format!("{name:?} is not a Lean identifier"),
        ),
    }
}

/// `proofs.record` — turn a completed prover invocation into a durable certificate.
#[crate::action(
    name = "proofs.record",
    version = 1,
    kind = "internal",
    scopes = ["approvals:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn proofs_record(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProofRecordIn,
) -> Result<HandlerOutput<ProofOut>, ActionError> {
    let subject_type = input.subject_type.trim();
    if !proof::SUBJECT_TYPES.contains(&subject_type) {
        return Err(refuse(
            "subject_type",
            "proof_subject_unknown",
            format!(
                "a certificate is about one of {}; {subject_type:?} is not one",
                proof::SUBJECT_TYPES.join(", ")
            ),
        ));
    }
    let spec_name = input.spec_name.trim();
    if spec_name.is_empty() {
        return Err(refuse(
            "spec_name",
            "proof_spec_blank",
            "a certificate names the specification its statement answers",
        ));
    }
    let spec_sha256 = input.spec_sha256.trim();
    if !is_sha256(spec_sha256) {
        return Err(refuse(
            "spec_sha256",
            "proof_spec_not_a_digest",
            "the spec pin is a SHA-256: 64 lower-case hex characters",
        ));
    }
    let theorem = input.theorem.trim();
    if theorem.is_empty() {
        return Err(refuse(
            "theorem",
            "proof_theorem_blank",
            "a certificate names the theorem the source closes",
        ));
    }
    let trust = ProofTrust::parse(input.trust.trim()).ok_or_else(|| {
        refuse(
            "trust",
            "proof_trust_unknown",
            "`trust` is `kernel` (`by decide`) or `native` (`native_decide`); the difference is \
             a different claim, so it is named rather than guessed",
        )
    })?;
    // The facts are stored verbatim, so they must be a JSON document rather than free text;
    // their digest follows from the text, and the source is re-rendered from it.
    let facts_value: Value = serde_json::from_str(&input.facts_canonical).map_err(|_| {
        refuse(
            "facts_canonical",
            "proof_facts_not_json",
            "the canonical facts must be a JSON document",
        )
    })?;

    // A facts document cannot claim `extracted`: no producer on this plane extracts code. The
    // extracted evidence is the cross-repo `lake build` result recorded against a verifier
    // record (`proof/verifier/<theorem>.json`, checked by `scripts/proof/certificate.py
    // --check`); until an extraction producer path exists here, a hand-written model's
    // certificate must not masquerade as code-level evidence. Refuse the claim (`422
    // proof_link_grade_not_produced`) rather than silently downgrading it.
    if facts_claim_extracted(&facts_value) {
        return Err(refuse(
            "facts_canonical",
            "proof_link_grade_not_produced",
            "no producer on this plane emits `extracted` evidence; extraction is the cross-repo \
             `lake build` result recorded against a verifier record, not a facts claim",
        ));
    }

    // A unit's facts are the engine's, not the caller's: derive them again from the rows and
    // accept only the canonical text the engine derives. This is what makes "a caller cannot
    // author the facts" a property of the path rather than a comment.
    let facts_kind = facts_value
        .get("kind")
        .and_then(Value::as_str)
        .unwrap_or("");
    let facts_canonical = if subject_type == facts::UNIT_SUBJECT {
        let derived = facts::derive_unit_record(&mut *tx, ctx.tenant, input.subject_id).await?;
        let canonical = derived.canonical()?;
        if input.facts_canonical != canonical {
            return Err(refuse(
                "facts_canonical",
                "proof_facts_not_derived",
                format!(
                    "a unit certificate's facts are derived by the engine from development \
                     project {}; the supplied facts differ from that derivation",
                    input.subject_id
                ),
            ));
        }
        if spec_name != derived.spec_name || spec_sha256 != derived.spec_sha256 {
            return Err(refuse(
                "spec_sha256",
                "proof_spec_mismatch",
                "the certificate's specification differs from the unit's proof_policy pin; the \
                 charter froze the specification the unit answers",
            ));
        }
        canonical
    } else if facts_kind == render::SCENARIO_CONTRACT_KIND {
        if subject_type != "card" {
            return Err(refuse(
                "subject_type",
                "proof_subject_mismatch",
                "a scenario-contract certificate is about the work-package card; name \
                 subject_type `card` and the card's id",
            ));
        }
        let derived = scenario::derive_card_facts(&mut *tx, ctx.tenant, input.subject_id).await?;
        if input.facts_canonical != derived.facts_canonical {
            return Err(refuse(
                "facts_canonical",
                "proof_facts_not_derived",
                format!(
                    "a scenario-contract certificate's facts are derived by the engine from the \
                     stored spec of card {}; the supplied facts differ from that derivation",
                    input.subject_id
                ),
            ));
        }
        if spec_name != derived.spec_name || spec_sha256 != derived.spec_sha256 {
            return Err(refuse(
                "spec_sha256",
                "proof_spec_mismatch",
                "the certificate's specification differs from the work-package spec digest the \
                 stored story, feature and DoR derive",
            ));
        }
        derived.facts_canonical
    } else {
        input.facts_canonical.clone()
    };

    let resolved = resolve_invocation(
        &mut *tx,
        ctx.tenant,
        input.action.trim(),
        &input.idempotency_key,
        &input.invocation_input,
    )
    .await?;

    // The certificate pins one specification and the facts were taken against one; when they
    // disagree, the certificate would claim a statement about a spec its facts never described.
    let facts_spec = facts_value.get("spec_sha256").and_then(Value::as_str);
    if facts_spec != Some(spec_sha256) {
        return Err(refuse(
            "spec_sha256",
            "proof_spec_mismatch",
            "the facts name a different specification than the certificate pins",
        ));
    }

    // The source must be this renderer's output for these facts. Without this, "re-render and
    // compare" is advisory and a caller can certify a theorem their facts do not state.
    let rendered = render::render(&facts_value, theorem).map_err(render_failure)?;
    if resolved.source != rendered {
        return Err(refuse(
            "invocation_input",
            "proof_source_not_rendered",
            "the checked source is not this rendering of these facts; a certificate records what \
             its facts state, not what a caller wrote",
        ));
    }

    // The source is the one the prover read. A caller cannot substitute it, and the theorem it
    // claims must be in it, or the certificate would name a theorem nothing proved.
    if !resolved.source.contains(&format!("theorem {theorem}")) {
        return Err(refuse(
            "theorem",
            "proof_theorem_absent",
            format!("the checked source declares no `theorem {theorem}`"),
        ));
    }
    // `native_decide` trusts the compiler. A certificate that calls that `kernel` would overstate
    // what was checked, so the mismatch is refused rather than recorded.
    if trust == ProofTrust::Kernel && resolved.source.contains("native_decide") {
        return Err(refuse(
            "trust",
            "proof_trust_mismatch",
            "the source reduces with `native_decide`; record `trust: native` for what it is",
        ));
    }

    let facts_sha256 = content_hash(&Value::String(facts_canonical.clone()));
    let new = NewProof {
        subject_type: subject_type.to_owned(),
        subject_id: input.subject_id,
        spec_name: spec_name.to_owned(),
        spec_sha256: spec_sha256.to_owned(),
        facts_canonical,
        facts_sha256,
        lean_source: resolved.source,
        theorem: theorem.to_owned(),
        trust,
        proven: resolved.proven,
        computation_time_ms: resolved.computation_time_ms,
        prover_identity: json!({
            "service": "lean4",
            "prover": "apps/lean4-prover",
            "attested": false,
        }),
        invocation_id: resolved.invocation_id,
        idempotency_key: input.idempotency_key.trim().to_owned(),
        link_grade: derived_link_grade(
            facts_value
                .get("kind")
                .and_then(Value::as_str)
                .unwrap_or(""),
        ),
        link: json!({}),
    };

    let row = proof::insert_tx(&mut *tx, ctx.tenant, &new)
        .await
        .map_err(|error| store_failure(error, "proofs.record"))?;
    Ok(HandlerOutput::created(ProofOut::of(&row)))
}

/// `proofs.reverify` — compare a stored certificate against a fresh prover check.
///
/// The re-check itself is the caller's `lean4.*` invocation (a handler cannot speak HTTP). This
/// action is the judgement: the fresh source, verdict and recomputed digest must all equal the
/// stored ones, or the certificate is refused. Nothing is written — the table is append-only, so
/// a certificate that re-verifies is the same certificate.
#[crate::action(
    name = "proofs.reverify",
    version = 1,
    kind = "internal",
    scopes = ["approvals:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn proofs_reverify(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProofReverifyIn,
) -> Result<HandlerOutput<ProofOut>, ActionError> {
    let stored = proof::get_tx(&mut *tx, ctx.tenant, input.proof_id)
        .await
        .map_err(|error| store_failure(error, "proofs.reverify"))?
        .ok_or_else(|| {
            refuse(
                "proof_id",
                "proof_not_found",
                "no certificate with this id in this tenant",
            )
        })?;

    // A row whose digests do not describe its own columns is tampered, not re-verifiable. Refuse
    // before comparing, so "re-verification" can never launder a rewritten row into a pass.
    if !stored.digest_matches() {
        return Err(refuse(
            "proof_id",
            "proof_digest_mismatch",
            "the stored certificate_sha256 does not describe the stored columns",
        ));
    }
    if !stored.facts_match() {
        return Err(refuse(
            "proof_id",
            "proof_facts_mismatch",
            "the stored facts_sha256 does not describe the stored facts",
        ));
    }

    // A row whose facts name the model this binary embeds must carry the source this binary
    // renders from those facts. The digest checks above already catch a rewritten row; this is
    // what catches a row rewritten *consistently*, because it needs the model, not just the row.
    // Rows proven against an older model are skipped: their source belongs to that model.
    let stored_facts: Value = serde_json::from_str(&stored.facts_canonical).map_err(|_| {
        refuse(
            "proof_id",
            "proof_facts_not_json",
            "the stored facts are not a JSON document",
        )
    })?;
    let stored_kind = stored_facts
        .get("kind")
        .and_then(Value::as_str)
        .unwrap_or("");
    let current_model = render::model_sha256_for_kind(stored_kind);
    if stored_facts.get("model_sha256").and_then(Value::as_str) == Some(current_model.as_str()) {
        let rendered = render::render(&stored_facts, &stored.theorem).map_err(render_failure)?;
        if rendered != stored.lean_source {
            return Err(refuse(
                "proof_id",
                "proof_source_not_rendered",
                "the stored source is not this rendering of the stored facts",
            ));
        }
    }

    if input.idempotency_key.trim() == stored.idempotency_key {
        return Err(refuse(
            "idempotency_key",
            "proof_reverify_same_invocation",
            "a re-verification runs a fresh check; naming the certificate's own invocation only \
             replays the original call",
        ));
    }

    let resolved = resolve_invocation(
        &mut *tx,
        ctx.tenant,
        input.action.trim(),
        &input.idempotency_key,
        &input.invocation_input,
    )
    .await?;

    if resolved.source != stored.lean_source {
        return Err(refuse(
            "invocation_input",
            "proof_source_differs",
            "the fresh check read a different source than the certificate records",
        ));
    }
    let verdict = if resolved.proven {
        "proven"
    } else {
        "unproven"
    };
    if verdict != stored.verdict {
        return Err(refuse(
            "idempotency_key",
            "proof_verdict_differs",
            format!(
                "the fresh check answered {verdict}; the certificate records {}",
                stored.verdict
            ),
        ));
    }
    // Recompute the tuple from the stored columns and the fresh verdict. The digest covers
    // subject, spec, facts digest, source, theorem, trust and verdict — so agreement here is the
    // whole comparison in one value.
    let fresh = NewProof {
        subject_type: stored.subject_type.clone(),
        subject_id: stored.subject_id,
        spec_name: stored.spec_name.clone(),
        spec_sha256: stored.spec_sha256.clone(),
        facts_canonical: stored.facts_canonical.clone(),
        facts_sha256: stored.facts_sha256.clone(),
        lean_source: stored.lean_source.clone(),
        theorem: stored.theorem.clone(),
        trust: ProofTrust::parse(&stored.trust).unwrap_or(ProofTrust::Kernel),
        proven: resolved.proven,
        computation_time_ms: resolved.computation_time_ms,
        prover_identity: stored.prover_identity.clone(),
        invocation_id: resolved.invocation_id,
        idempotency_key: stored.idempotency_key.clone(),
        // Re-verification re-states the stored metadata: it judged the source, not the link.
        link_grade: LinkGrade::parse(&stored.link_grade).unwrap_or(LinkGrade::Assumed),
        link: stored.link.clone(),
    };
    if proof::certificate_digest(&fresh) != stored.certificate_sha256 {
        return Err(refuse(
            "proof_id",
            "proof_certificate_differs",
            "the recomputed certificate digest differs from the stored one",
        ));
    }
    Ok(HandlerOutput::ok(ProofOut::of(&stored)))
}

/// `proofs.get` — read one certificate.
#[crate::action(
    name = "proofs.get",
    version = 1,
    kind = "internal",
    scopes = ["approvals:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn proofs_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProofGetIn,
) -> Result<HandlerOutput<ProofOut>, ActionError> {
    let row = proof::get_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| store_failure(error, "proofs.get"))?
        .ok_or_else(|| {
            refuse(
                "id",
                "proof_not_found",
                "no certificate with this id in this tenant",
            )
        })?;
    Ok(HandlerOutput::ok(ProofOut::of(&row)))
}

/// `proofs.list` — every certificate about one subject.
#[crate::action(
    name = "proofs.list",
    version = 1,
    kind = "internal",
    scopes = ["approvals:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn proofs_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProofListIn,
) -> Result<Vec<ProofOut>, ActionError> {
    let subject_type = input.subject_type.trim();
    if !proof::SUBJECT_TYPES.contains(&subject_type) {
        return Err(refuse(
            "subject_type",
            "proof_subject_unknown",
            format!(
                "a certificate is about one of {}; {subject_type:?} is not one",
                proof::SUBJECT_TYPES.join(", ")
            ),
        ));
    }
    let rows = proof::list_for_subject_tx(&mut *tx, ctx.tenant, subject_type, input.subject_id)
        .await
        .map_err(|error| store_failure(error, "proofs.list"))?;
    Ok(rows.iter().map(ProofOut::of).collect())
}

/// `proofs.catalogue` — every recorded certificate, the lake-verified extractions and the named
/// gaps, in one bounded, tenant-scoped read (#2423 P3, #3002 REM.3).
///
/// The certificates are the tenant's own rows, newest first. The extractions and the index's
/// gaps are read verbatim from the extraction index the design pack's build produces; nothing
/// here re-derives them, and no certificate row is synthesised from a manifest or a caller's
/// claim. A missing or unreadable index is an empty extraction list plus one named gap — the
/// absence is published honestly rather than hidden behind an error. Beside the index gaps,
/// the catalogue publishes one `policy_gap` entry for each required `proof_policy` whose unit
/// has no valid certificate, evaluated through the same `lean_proof` arm the close gate uses.
#[crate::action(
    name = "proofs.catalogue",
    version = 1,
    kind = "internal",
    scopes = ["approvals:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn proofs_catalogue(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProofCatalogueIn,
) -> Result<HandlerOutput<ProofCatalogueOut>, ActionError> {
    let rows = proof::list_for_tenant_tx(&mut *tx, ctx.tenant, input.limit)
        .await
        .map_err(|error| store_failure(error, "proofs.catalogue"))?;
    let (extractions, gaps) = extraction_index_sections();
    let mut merged_gaps = gaps.as_array().cloned().unwrap_or_default();
    merged_gaps.extend(policy_gap_entries(&mut *tx, ctx.tenant, input.limit).await?);
    Ok(HandlerOutput::ok(ProofCatalogueOut {
        certificates: rows.iter().map(ProofOut::of).collect(),
        extractions,
        gaps: Value::Array(merged_gaps),
    }))
}

/// One named `policy_gap` entry per required `proof_policy` in the tenant whose unit has no
/// valid certificate (#3002 REM.3).
///
/// The classification reuses [`crate::proof::facts::evaluate_unit_policy`], the same
/// derivation, facts match and `lean_proof` evidence arm `development_projects.close` resolves,
/// so a gap the catalogue reports is the gap the close refuses with. The bounded `limit` is
/// the catalogue's own (clamped to `1..=200`).
async fn policy_gap_entries(
    conn: &mut PgConnection,
    tenant: TenantId,
    limit: u16,
) -> Result<Vec<Value>, ActionError> {
    let policies =
        store::development::list_required_proof_policies_tx(&mut *conn, tenant, i64::from(limit))
            .await
            .map_err(|error| {
                tracing::error!(%error, "proofs.catalogue: list required proof policies");
                ActionError::internal()
            })?;
    let mut gaps = Vec::new();
    for policy in policies {
        let status = facts::evaluate_unit_policy(
            &mut *conn,
            tenant,
            policy.development_project_id,
            &policy.spec_sha256,
            &policy.required_link_grade,
        )
        .await?;
        if let facts::UnitPolicyStatus::Gap { code, reason } = status {
            gaps.push(json!({
                "verify": "PROOF-POLICY",
                "source": "proof_policy",
                "classification": "policy_gap",
                "code": code,
                "development_project_id": policy.development_project_id.to_string(),
                "spec_name": policy.spec_name,
                "spec_sha256": policy.spec_sha256,
                "required_link_grade": policy.required_link_grade,
                "reason": reason,
            }));
        }
    }
    Ok(gaps)
}

/// The installed extraction index's path, resolved exactly as the server reads the pack's
/// `design/data/issues.json` (`crates/api/src/web.rs::web_root`): `CONVEYOR_WEB_ROOT` when set,
/// else `/srv/site` when the image carries it. `None` means no index is installed.
fn extraction_index_path() -> Option<std::path::PathBuf> {
    let root = std::env::var("CONVEYOR_WEB_ROOT")
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
        .map(std::path::PathBuf::from)
        .or_else(|| {
            let default = std::path::PathBuf::from("/srv/site");
            default.is_dir().then_some(default)
        });
    root.map(|root| root.join("design/data/extraction.json"))
        .filter(|path| path.is_file())
}

/// The `(extractions, gaps)` arrays from the installed index. A missing or malformed index is an
/// empty extraction list and one named gap, never an error that would hide the absence.
fn extraction_index_sections() -> (Value, Value) {
    let Some(path) = extraction_index_path() else {
        return (
            json!([]),
            json!([extraction_index_gap(
                "the installed extraction index is absent at design/data/extraction.json"
            )]),
        );
    };
    let parsed = std::fs::read_to_string(&path)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok());
    let Some(index) = parsed else {
        return (
            json!([]),
            json!([extraction_index_gap(
                "the installed extraction index does not parse"
            )]),
        );
    };
    let extractions = index
        .get("extractions")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let gaps = index
        .get("gaps")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    (Value::Array(extractions), Value::Array(gaps))
}

/// The one named gap a missing or unreadable extraction index publishes.
fn extraction_index_gap(reason: &str) -> Value {
    json!({
        "verify": "EXTRACTION-INDEX",
        "reason": reason,
        "source": "docs/design/data/extraction.json",
    })
}

/// `proofs.render` — the renderer's public face.
///
/// A certificate is only recordable when the checked source is exactly the renderer's output for
/// the facts (`proof_source_not_rendered`), so a caller that is not this Rust process needs a way
/// to obtain those bytes. This action is that way: it derives nothing and writes nothing; it
/// renders and returns the digest, so a collector can send the source to `lean4.check` and then
/// record it. Without it every non-Rust caller would re-implement the renderer — a second,
/// divergent path.
#[crate::action(
    name = "proofs.render",
    version = 1,
    kind = "internal",
    scopes = ["approvals:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn proofs_render(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: ProofRenderIn,
) -> Result<HandlerOutput<ProofRenderOut>, ActionError> {
    let facts_value: Value = serde_json::from_str(&input.facts_canonical).map_err(|_| {
        refuse(
            "facts_canonical",
            "proof_facts_not_json",
            "the canonical facts must be a JSON document",
        )
    })?;
    let lean_source = render::render(&facts_value, input.theorem.trim()).map_err(render_failure)?;
    let spec_sha256 = facts_value
        .get("spec_sha256")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let facts_sha256 = content_hash(&Value::String(input.facts_canonical));
    let model_sha256 = render::model_sha256_for_kind(
        facts_value
            .get("kind")
            .and_then(Value::as_str)
            .unwrap_or(""),
    );
    Ok(HandlerOutput::ok(ProofRenderOut {
        lean_source,
        facts_sha256,
        model_sha256,
        spec_sha256,
    }))
}

/// `proofs.attest` — derive a unit's facts from the engine's rows and render its source.
///
/// The caller cannot author the facts: this action reads the `development_project`, its
/// `development_step` evidence, the three development gates and the `proof_policy`, and returns
/// the canonical JSON plus the exact source to check. It writes nothing, so attesting is safe to
/// retry and safe to run at any point in the unit's life — an incomplete record renders a source
/// the kernel refuses, never a pass.
#[crate::action(
    name = "proofs.attest",
    version = 1,
    kind = "internal",
    scopes = ["approvals:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn proofs_attest(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProofAttestIn,
) -> Result<HandlerOutput<ProofAttestOut>, ActionError> {
    let facts =
        facts::derive_unit_record(&mut *tx, ctx.tenant, input.development_project_id).await?;
    let facts_canonical = facts.canonical()?;
    let facts_value = facts.as_value()?;
    let lean_source = render::render(&facts_value, facts::UNIT_THEOREM).map_err(render_failure)?;
    let facts_sha256 = content_hash(&Value::String(facts_canonical.clone()));
    Ok(HandlerOutput::ok(ProofAttestOut {
        subject_type: facts::UNIT_SUBJECT.to_owned(),
        subject_id: input.development_project_id.to_string(),
        theorem: facts::UNIT_THEOREM.to_owned(),
        spec_name: facts.spec_name.clone(),
        spec_sha256: facts.spec_sha256.clone(),
        model_sha256: render::model_sha256(),
        facts_canonical,
        facts_sha256,
        lean_source,
    }))
}

/// A SHA-256 as the table's CHECK spells it: 64 lower-case hex characters.
fn is_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}
