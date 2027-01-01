#![forbid(unsafe_code)]
//! The delivery-proof certificate — SPEC_V2 §5.3/§5.4, issue #744.
//!
//! A `proof` row is the re-checkable form of gate evidence: the canonical facts, the specification
//! they answer, the exact Lean source the prover checked, the verdict, and the identity of the
//! checker. It is **append-only**: a re-verification reads the same row, it never rewrites one, so
//! the row is the record and `scripts/grants-runtime.sql` withholds UPDATE and DELETE.
//!
//! The Rust↔Lean binding is checkable without hashing inside Lean, and the three parts of it live
//! here rather than in the action layer so `proofs.record` and `resolve_evidence` cannot drift:
//!
//! * [`Proof::certificate_value`] is the canonical tuple the digest is taken over;
//! * [`Proof::recomputed_digest`] recomputes it from the stored columns;
//! * [`Proof::digest_matches`] is the refusal `resolve_evidence` makes.
//!
//! The facts digest follows from `facts_canonical` alone: `content_hash` is the sha256 of the
//! canonical JSON, so a verifier re-renders the Lean source from the stored text and compares
//! bytes.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_domain::compare::content_hash;
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

/// The subject kinds a certificate can be about (`proof.subject_type`).
///
/// `unit` is the engine's own recorded delivery unit (#837): its facts are derived from the
/// development rows, unlike `unit_ledger`, whose facts are GitHub observations collected outside
/// the engine (#836).
pub const SUBJECT_TYPES: [&str; 8] = [
    "card",
    "run",
    "wbs_node",
    "release",
    "programme",
    "package",
    "unit_ledger",
    "unit",
];

/// The reduction a proof closed under. `kernel` is `by decide`; `native` is `native_decide`,
/// which trusts the compiler and is a different claim, so it is recorded and never flattened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProofTrust {
    /// `by decide` — the kernel reduced the proposition.
    Kernel,
    /// `native_decide` — compiled code reduced it; a stronger trust assumption.
    Native,
}

impl ProofTrust {
    /// The column value.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Kernel => "kernel",
            Self::Native => "native",
        }
    }

    /// Parse a stored value.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "kernel" => Some(Self::Kernel),
            "native" => Some(Self::Native),
            _ => None,
        }
    }
}

/// How strongly a certificate's statement is linked to the thing it is about (#2335).
///
/// This is **evidence metadata recorded by the producer path**, never a caller's verdict about
/// what a certificate proves. The order is the policy's: `assumed < traced < extracted`.
///
/// * [`Self::Extracted`] — the statement is about code extracted from the implementation; the
///   evidence is the `lake build` of that extraction (a cross-repo producer, not this plane).
/// * [`Self::Traced`] — the statement is about a hand-written model with an argued translation to
///   the implementation.
/// * [`Self::Assumed`] — the model is hand-written and its fidelity is assumed. The weakest honest
///   grade, and the default for every row written before this column existed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LinkGrade {
    /// A hand-written model, assumed to describe the implementation.
    Assumed,
    /// A hand-written model with an argued trace to the implementation.
    Traced,
    /// A statement about extracted implementation code.
    Extracted,
}

impl LinkGrade {
    /// The column value.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Assumed => "assumed",
            Self::Traced => "traced",
            Self::Extracted => "extracted",
        }
    }

    /// Parse a stored value.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "assumed" => Some(Self::Assumed),
            "traced" => Some(Self::Traced),
            "extracted" => Some(Self::Extracted),
            _ => None,
        }
    }

    /// Whether this grade is at least the grade a policy requires.
    pub fn satisfies(self, required: Self) -> bool {
        self >= required
    }
}

/// What the store can refuse.
#[derive(Debug)]
pub enum ProofStoreError {
    /// The database refused the statement.
    Database(sqlx::Error),
    /// No such proof in this tenant.
    NotFound(Uuid),
}

impl std::fmt::Display for ProofStoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Database(error) => write!(f, "proof store: {error}"),
            Self::NotFound(id) => write!(f, "proof store: no proof {id} in this tenant"),
        }
    }
}

impl std::error::Error for ProofStoreError {}

impl From<sqlx::Error> for ProofStoreError {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(error)
    }
}

/// A certificate about to be written.
#[derive(Clone, Debug)]
pub struct NewProof {
    /// The subject kind (`card`, `run`, `wbs_node`, `release`, `programme`, `package`).
    pub subject_type: String,
    /// The subject row.
    pub subject_id: Uuid,
    /// The specification the statement answers.
    pub spec_name: String,
    /// That specification's digest.
    pub spec_sha256: String,
    /// The facts, canonically serialised (`conveyor_domain::compare::canonical_json`).
    pub facts_canonical: String,
    /// The digest of `facts_canonical`.
    pub facts_sha256: String,
    /// The exact Lean source the prover checked.
    pub lean_source: String,
    /// The theorem name the source closes.
    pub theorem: String,
    /// Whether reduction was kernel or native.
    pub trust: ProofTrust,
    /// `true` when the prover answered `valid`.
    pub proven: bool,
    /// The prover's own computation time, when it reported one.
    pub computation_time_ms: Option<f64>,
    /// The prover build the check ran on: toolchain, Mathlib revision, service version.
    pub prover_identity: Value,
    /// The engine's `action_invocation` row for the `lean4.check` call, when known.
    pub invocation_id: Option<Uuid>,
    /// That call's idempotency key — the durable name of the invocation.
    pub idempotency_key: String,
    /// The link grade the producer derived for this certificate. Evidence metadata recorded by
    /// the producer path — never a caller's verdict about what was proven.
    pub link_grade: LinkGrade,
    /// The evidence document the producer recorded for the link (`{}` when there is none).
    pub link: Value,
}

/// One stored certificate.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct Proof {
    /// The row id.
    pub id: Uuid,
    /// The tenant.
    pub tenant_id: Uuid,
    /// The subject kind.
    pub subject_type: String,
    /// The subject row.
    pub subject_id: Uuid,
    /// The specification the statement answers.
    pub spec_name: String,
    /// That specification's digest.
    pub spec_sha256: String,
    /// The canonical facts.
    pub facts_canonical: String,
    /// The digest of the canonical facts.
    pub facts_sha256: String,
    /// The exact Lean source.
    pub lean_source: String,
    /// The theorem name.
    pub theorem: String,
    /// `kernel` or `native`.
    pub trust: String,
    /// `proven` or `unproven`.
    pub verdict: String,
    /// The prover's computation time, when reported.
    pub computation_time_ms: Option<f64>,
    /// The prover build identity.
    pub prover_identity: Value,
    /// The engine invocation this certificate records.
    pub invocation_id: Option<Uuid>,
    /// That call's idempotency key.
    pub idempotency_key: String,
    /// The stored link grade (`extracted`, `traced` or `assumed`).
    pub link_grade: String,
    /// The stored link evidence document.
    pub link: Value,
    /// The digest of the canonical tuple.
    pub certificate_sha256: String,
    /// When it was written.
    pub created_at: DateTime<Utc>,
}

const COLUMNS: &str = "id, tenant_id, subject_type, subject_id, spec_name, spec_sha256, \
                       facts_canonical, facts_sha256, lean_source, theorem, trust, verdict, \
                       computation_time_ms, prover_identity, invocation_id, idempotency_key, \
                       link_grade, link, certificate_sha256, created_at";

impl Proof {
    /// Whether the prover answered `proven`.
    pub fn is_proven(&self) -> bool {
        self.verdict == "proven"
    }

    /// The canonical tuple the certificate digest is taken over.
    ///
    /// Deliberately excludes the row identity (`id`, `created_at`), the invocation
    /// (`invocation_id`, `idempotency_key`) and the digest itself, so the same proof of the same
    /// facts under the same specification reproduces the same certificate — which is what makes a
    /// replay a replay rather than a second claim.
    pub fn certificate_value(&self) -> Value {
        json!({
            "subject_type": self.subject_type,
            "subject_id": self.subject_id,
            "spec_name": self.spec_name,
            "spec_sha256": self.spec_sha256,
            "facts_sha256": self.facts_sha256,
            "lean_source": self.lean_source,
            "theorem": self.theorem,
            "trust": self.trust,
            "verdict": self.verdict,
            "prover_identity": self.prover_identity,
        })
    }

    /// Recompute the digest from the stored columns.
    pub fn recomputed_digest(&self) -> String {
        content_hash(&self.certificate_value())
    }

    /// Whether the stored digest still describes the stored columns.
    pub fn digest_matches(&self) -> bool {
        self.recomputed_digest() == self.certificate_sha256
    }

    /// Whether `facts_sha256` still describes `facts_canonical`.
    ///
    /// `content_hash` canonicalises, so a row written by a pre-canonicalisation writer would fail
    /// here rather than pass on a text comparison.
    pub fn facts_match(&self) -> bool {
        content_hash(&Value::String(self.facts_canonical.clone())) == self.facts_sha256
    }
}

/// The digest a [`NewProof`] will carry once written.
pub fn certificate_digest(proof: &NewProof) -> String {
    content_hash(&json!({
        "subject_type": proof.subject_type,
        "subject_id": proof.subject_id,
        "spec_name": proof.spec_name,
        "spec_sha256": proof.spec_sha256,
        "facts_sha256": proof.facts_sha256,
        "lean_source": proof.lean_source,
        "theorem": proof.theorem,
        "trust": proof.trust.as_str(),
        "verdict": if proof.proven { "proven" } else { "unproven" },
        "prover_identity": proof.prover_identity,
    }))
}

/// Write a certificate, or return the one already stored for this tuple.
///
/// `ON CONFLICT DO NOTHING` with no target covers both unique constraints: a replay of the same
/// certificate and a second record of the same invocation both land on the existing row. The
/// caller gets the stored certificate either way, so a replayed `proofs.record` is idempotent.
pub async fn insert_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    proof: &NewProof,
) -> Result<Proof, ProofStoreError> {
    let digest = certificate_digest(proof);
    let sql = format!(
        "INSERT INTO proof (tenant_id, subject_type, subject_id, spec_name, spec_sha256, \
                            facts_canonical, facts_sha256, lean_source, theorem, trust, verdict, \
                            computation_time_ms, prover_identity, invocation_id, idempotency_key, \
                            link_grade, link, certificate_sha256) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, \
                 $18) \
         ON CONFLICT DO NOTHING \
         RETURNING {COLUMNS}"
    );
    let row: Option<Proof> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(&proof.subject_type)
        .bind(proof.subject_id)
        .bind(&proof.spec_name)
        .bind(&proof.spec_sha256)
        .bind(&proof.facts_canonical)
        .bind(&proof.facts_sha256)
        .bind(&proof.lean_source)
        .bind(&proof.theorem)
        .bind(proof.trust.as_str())
        .bind(if proof.proven { "proven" } else { "unproven" })
        .bind(proof.computation_time_ms)
        .bind(&proof.prover_identity)
        .bind(proof.invocation_id)
        .bind(&proof.idempotency_key)
        .bind(proof.link_grade.as_str())
        .bind(&proof.link)
        .bind(&digest)
        .fetch_optional(&mut *conn)
        .await?;
    if let Some(row) = row {
        return Ok(row);
    }
    // The insert hit a unique constraint, so the certificate (or the invocation) is already
    // recorded. Return that row: the replay's answer is the first write, never a second one.
    find_by_certificate_tx(conn, tenant, &digest)
        .await?
        .ok_or(ProofStoreError::NotFound(proof.subject_id))
}

/// Read one certificate by id.
pub async fn get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<Proof>, ProofStoreError> {
    let sql = format!("SELECT {COLUMNS} FROM proof WHERE tenant_id = $1 AND id = $2");
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?)
}

/// Read several certificates by id inside one tenant (one statement).
pub async fn get_many_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    ids: &[Uuid],
) -> Result<HashMap<Uuid, Proof>, ProofStoreError> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let sql = format!("SELECT {COLUMNS} FROM proof WHERE tenant_id = $1 AND id = ANY($2::uuid[])");
    let rows: Vec<Proof> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(ids.to_vec())
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows.into_iter().map(|proof| (proof.id, proof)).collect())
}

/// Read the certificate already stored for a canonical tuple.
pub async fn find_by_certificate_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    certificate_sha256: &str,
) -> Result<Option<Proof>, ProofStoreError> {
    let sql =
        format!("SELECT {COLUMNS} FROM proof WHERE tenant_id = $1 AND certificate_sha256 = $2");
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(certificate_sha256)
        .fetch_optional(&mut *conn)
        .await?)
}

/// Read the certificate recorded for an engine invocation.
pub async fn find_by_invocation_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    idempotency_key: &str,
) -> Result<Option<Proof>, ProofStoreError> {
    let sql = format!("SELECT {COLUMNS} FROM proof WHERE tenant_id = $1 AND idempotency_key = $2");
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(idempotency_key)
        .fetch_optional(&mut *conn)
        .await?)
}

/// Every certificate about one subject, newest first.
pub async fn list_for_subject_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    subject_type: &str,
    subject_id: Uuid,
) -> Result<Vec<Proof>, ProofStoreError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM proof \
          WHERE tenant_id = $1 AND subject_type = $2 AND subject_id = $3 \
          ORDER BY created_at DESC, id DESC"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(subject_type)
        .bind(subject_id)
        .fetch_all(&mut *conn)
        .await?)
}

/// Every certificate in one tenant, newest first, at most `limit` rows (#2423).
///
/// The catalogue reads the whole tenant, so this is deliberately not subject-scoped. `limit` is
/// clamped to `1..=200`: a caller cannot ask for an unbounded read, and `0` still returns the
/// newest row rather than an empty answer that would read as "nothing was proved". The order is
/// the API's (`created_at DESC, id DESC`), with the id breaking a same-instant tie so the answer
/// is deterministic.
pub async fn list_for_tenant_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    limit: u16,
) -> Result<Vec<Proof>, ProofStoreError> {
    let limit = i64::from(limit.clamp(1, 200));
    let sql = format!(
        "SELECT {COLUMNS} FROM proof \
          WHERE tenant_id = $1 \
          ORDER BY created_at DESC, id DESC \
          LIMIT $2"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?)
}

#[cfg(test)]
mod tests {
    use super::{LinkGrade, Proof};
    use serde_json::json;
    use uuid::Uuid;

    /// A stored row with the new metadata set, its digest recomputed from the canonical tuple.
    fn stored(grade: LinkGrade, link: serde_json::Value) -> Proof {
        let mut proof = Proof {
            id: Uuid::nil(),
            tenant_id: Uuid::nil(),
            subject_type: "card".to_owned(),
            subject_id: Uuid::nil(),
            spec_name: "delivery".to_owned(),
            spec_sha256: "a".repeat(64),
            facts_canonical: "{}".to_owned(),
            facts_sha256: "b".repeat(64),
            lean_source: "theorem delivery_ok : True := by trivial\n".to_owned(),
            theorem: "delivery_ok".to_owned(),
            trust: "kernel".to_owned(),
            verdict: "proven".to_owned(),
            computation_time_ms: None,
            prover_identity: json!({"service": "lean4"}),
            invocation_id: None,
            idempotency_key: "key".to_owned(),
            link_grade: grade.as_str().to_owned(),
            link,
            certificate_sha256: String::new(),
            created_at: chrono::Utc::now(),
        };
        let digest = conveyor_domain::compare::content_hash(&proof.certificate_value());
        proof.certificate_sha256 = digest;
        proof
    }

    /// (a) The policy ordering is `assumed < traced < extracted`: an `assumed` row satisfies an
    /// `assumed` floor and fails an `extracted` one.
    #[test]
    fn assumed_satisfies_assumed_but_not_extracted() {
        assert!(LinkGrade::Assumed.satisfies(LinkGrade::Assumed));
        assert!(!LinkGrade::Assumed.satisfies(LinkGrade::Extracted));
        assert!(!LinkGrade::Traced.satisfies(LinkGrade::Extracted));
        assert!(LinkGrade::Traced.satisfies(LinkGrade::Assumed));
        assert!(LinkGrade::Extracted.satisfies(LinkGrade::Extracted));
        assert_eq!(LinkGrade::parse("assumed"), Some(LinkGrade::Assumed));
        assert_eq!(LinkGrade::parse("traced"), Some(LinkGrade::Traced));
        assert_eq!(LinkGrade::parse("extracted"), Some(LinkGrade::Extracted));
        assert_eq!(LinkGrade::parse("strong"), None);
    }

    /// (b) The link grade and link evidence are outside `certificate_value`, so a row written
    /// before the columns existed — which reads as the `assumed`/`{}` defaults — still passes its
    /// digest check, and recording a grade never invalidates a certificate.
    #[test]
    fn link_metadata_is_outside_the_certificate_digest() {
        let assumed = stored(LinkGrade::Assumed, json!({}));
        assert!(assumed.certificate_value().get("link_grade").is_none());
        assert!(assumed.certificate_value().get("link").is_none());
        assert!(assumed.digest_matches());

        let mut extracted = assumed.clone();
        extracted.link_grade = "extracted".to_owned();
        extracted.link = json!({"kind": "lake_build", "ref": "sha256:deadbeef"});
        assert_eq!(extracted.recomputed_digest(), assumed.certificate_sha256);
        assert!(extracted.digest_matches());
    }
}
