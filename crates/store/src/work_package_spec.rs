//! The delivery-item standard's one home on the card (SPEC_V2 §5.8, decision D69; conveyor#935).
//!
//! A work package — a card of the `delivery` card type, or a card a
//! `wbs_node(kind='work_package')` links to ([`is_work_package_card_tx`]) — carries exactly one
//! spec row: its BDD user story, the Gherkin `feature` document and the INVEST
//! Definition-of-Ready evidence. `cards.spec_put` upserts it keyed by `(tenant_id, card_id)` and
//! bumps `version`; `cards.spec_get` reads it. The parsed scenarios and the acceptance DoD are
//! derived by the caller (from `feature` and the approved `card_done` gate's evidence), never
//! stored here — a second copy would be a second home.
//!
//! The card is resolved in the caller's tenant before the write (CONTRACT §2): the FK alone is a
//! single-column reference and does not enforce tenancy.

use conveyor_domain::work_package_spec::{DodRow, Scenario};
use conveyor_domain::{IdError, TenantId};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::parent::{Parent, ParentError, ensure_parent_tx};

/// A work package spec as stored.
#[derive(Clone, Debug)]
pub struct WorkPackageSpecRecord {
    /// Row id.
    pub id: Uuid,
    /// The owning tenant, decoded back to its domain type.
    pub tenant_id: TenantId,
    /// The work package's card.
    pub card_id: Uuid,
    /// The story's `As a <role>` clause.
    pub story_persona: String,
    /// The story's `I want <capability>` clause.
    pub story_action: String,
    /// The story's `so that <value>` clause.
    pub story_benefit: String,
    /// The Gherkin feature document; the parsed scenarios are derived from it.
    pub feature: String,
    /// The INVEST Definition-of-Ready evidence, keyed by criterion.
    pub dor: Value,
    /// Bumped on every successful upsert, for the caller's `ETag`.
    pub version: i64,
}

/// A spec to write. The card is the caller's separate argument: it is the row's key.
#[derive(Clone, Debug)]
pub struct NewWorkPackageSpec {
    /// The story's `As a <role>` clause; non-blank (the domain validator refuses first).
    pub story_persona: String,
    /// The story's `I want <capability>` clause; non-blank.
    pub story_action: String,
    /// The story's `so that <value>` clause; non-blank.
    pub story_benefit: String,
    /// The Gherkin feature document.
    pub feature: String,
    /// The INVEST DoR evidence document (a JSON object).
    pub dor: Value,
}

/// Why a work-package-spec operation failed.
#[derive(Debug, thiserror::Error)]
pub enum WorkPackageSpecStoreError {
    /// The named card does not exist in this tenant.
    #[error(transparent)]
    Parent(#[from] ParentError),
    /// A stored `tenant_id` could not be decoded (impossible under the column type).
    #[error(transparent)]
    Id(#[from] IdError),
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

#[derive(Debug, sqlx::FromRow)]
struct WorkPackageSpecRow {
    id: Uuid,
    tenant_id: Uuid,
    card_id: Uuid,
    story_persona: String,
    story_action: String,
    story_benefit: String,
    feature: String,
    dor: Value,
    version: i64,
}

impl TryFrom<WorkPackageSpecRow> for WorkPackageSpecRecord {
    type Error = WorkPackageSpecStoreError;

    fn try_from(row: WorkPackageSpecRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            tenant_id: TenantId::from_uuid(row.tenant_id)?,
            card_id: row.card_id,
            story_persona: row.story_persona,
            story_action: row.story_action,
            story_benefit: row.story_benefit,
            feature: row.feature,
            dor: row.dor,
            version: row.version,
        })
    }
}

const COLUMNS: &str = "id, tenant_id, card_id, story_persona, story_action, story_benefit, \
                       feature, dor, version";

/// Read the spec of one card inside the caller's scoped transaction.
pub async fn get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<Option<WorkPackageSpecRecord>, WorkPackageSpecStoreError> {
    let sql =
        format!("SELECT {COLUMNS} FROM work_package_spec WHERE tenant_id = $1 AND card_id = $2");
    let row: Option<WorkPackageSpecRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(card_id)
        .fetch_optional(&mut *conn)
        .await?;
    row.map(WorkPackageSpecRecord::try_from).transpose()
}

/// Write the spec of one card inside the caller's scoped transaction.
///
/// The card is resolved in this tenant first (CONTRACT §2), so a cross-tenant id is
/// [`WorkPackageSpecStoreError::Parent`], never a silent FK acceptance. The upsert keeps one row
/// per `(tenant, card)` and bumps `version` on every write, so a reader holding the previous
/// representation re-reads (CONTRACT §3). Whether the card is a work package at all is the
/// caller's rule ([`is_work_package_card_tx`]); this writer stores what the domain approved.
pub async fn upsert_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    input: &NewWorkPackageSpec,
) -> Result<WorkPackageSpecRecord, WorkPackageSpecStoreError> {
    ensure_parent_tx(conn, tenant, Parent::Card, card_id).await?;
    let sql = format!(
        "INSERT INTO work_package_spec
             (tenant_id, card_id, story_persona, story_action, story_benefit, feature, dor)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         ON CONFLICT (tenant_id, card_id) DO UPDATE
            SET story_persona = excluded.story_persona,
                story_action = excluded.story_action,
                story_benefit = excluded.story_benefit,
                feature = excluded.feature,
                dor = excluded.dor,
                version = work_package_spec.version + 1,
                updated_at = now()
         RETURNING {COLUMNS}"
    );
    let row: WorkPackageSpecRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(card_id)
        .bind(&input.story_persona)
        .bind(&input.story_action)
        .bind(&input.story_benefit)
        .bind(&input.feature)
        .bind(&input.dor)
        .fetch_one(&mut *conn)
        .await?;
    WorkPackageSpecRecord::try_from(row)
}

/// Whether an evidence object's named run, step or Lean proof belongs to `card_id`, **carries
/// the scenario key it is cited for**, is a completed attempt or verified certificate, and is
/// pinned to the card's current spec version/digest.
///
/// A `proof_id` is exclusive: naming it alongside a run or step answers `false`. Without a
/// `proof_id`, a cited `step_id` is authoritative (even when the object also names its run) and
/// a run-only citation resolves against the run's plan (`run.scenario_keys`); naming neither
/// answers `false`.
///
/// This is the ownership half of the work-package Definition of Done: `domain::dod` only asks
/// that an object *names* a scenario key and carries a `run_id`/`step_id`/`proof_id`, so without
/// this check a gate could cite another card's run — or a step that never verified the scenario —
/// and the scenario would read as verified. A cited `step_id` must record the scenario in its
/// own `scenario_keys`. A `proof_id` must name a proven `scenario_contract` certificate whose
/// subject is this card, whose `spec_sha256` is the stored spec's pinned digest, whose
/// certificate and facts digests are intact, and whose link grade is the producer's `assumed`.
///
/// Two further §5.8 rules use the existing columns, never a new table:
///
/// * **a completed attempt.** A `run_step` row is the attempt, so both the step and its run must
///   have `status = 'succeeded'`; a queued, running or failed attempt proves nothing.
/// * **the pinned spec.** A run records `work_package_spec_version` at creation. Evidence counts
///   only while that pin equals the card's current `work_package_spec.version`; a later spec edit
///   bumps the version in place, so the old run's evidence is stale rather than silently judged
///   against the edited DoD. A Lean proof pins the full spec digest instead.
pub async fn evidence_on_card_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    scenario: &str,
    run_id: Option<Uuid>,
    step_id: Option<Uuid>,
    proof_id: Option<Uuid>,
) -> Result<bool, sqlx::Error> {
    if proof_id.is_some() && (run_id.is_some() || step_id.is_some()) {
        return Ok(false);
    }
    if let Some(proof_id) = proof_id {
        return proof_verifies_scenario_tx(conn, tenant, card_id, scenario, proof_id).await;
    }
    if run_id.is_none() && step_id.is_none() {
        return Ok(false);
    }
    // A cited STEP is authoritative: when the evidence names a step, that step's own keys must
    // carry the scenario. A step that verifies nothing is not evidence for the scenario it is
    // cited for (SPEC_V2 §5.8). Only a run-only citation resolves against the run's plan.
    if let Some(step_id) = step_id {
        return sqlx::query_scalar(
            "SELECT EXISTS (
                        SELECT 1
                          FROM run_step s
                          JOIN run r ON r.tenant_id = s.tenant_id AND r.id = s.run_id
                         WHERE s.tenant_id = $1 AND s.id = $2 AND r.card_id = $3
                           AND $4 = ANY(s.scenario_keys)
                           AND s.status = 'succeeded' AND r.status = 'succeeded'
                           AND r.work_package_spec_version = (
                               SELECT version FROM work_package_spec
                                WHERE tenant_id = $1 AND card_id = $3
                           )
                    )",
        )
        .bind(tenant.as_uuid())
        .bind(step_id)
        .bind(card_id)
        .bind(scenario)
        .fetch_one(&mut *conn)
        .await;
    }
    let Some(run_id) = run_id else {
        return Ok(false);
    };
    sqlx::query_scalar(
        "SELECT EXISTS (
                    SELECT 1 FROM run
                     WHERE tenant_id = $1 AND id = $2 AND card_id = $3
                       AND $4 = ANY(scenario_keys)
                       AND status = 'succeeded'
                       AND work_package_spec_version = (
                           SELECT version FROM work_package_spec
                            WHERE tenant_id = $1 AND card_id = $3
                       )
                )",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .bind(card_id)
    .bind(scenario)
    .fetch_one(&mut *conn)
    .await
}

/// Whether `proof_id` is a proven scenario-contract certificate for this card and scenario.
async fn proof_verifies_scenario_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    scenario: &str,
    proof_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let proof = match crate::proof::get_tx(&mut *conn, tenant, proof_id).await {
        Ok(Some(proof)) => proof,
        Ok(None) => return Ok(false),
        Err(crate::proof::ProofStoreError::Database(error)) => return Err(error),
        Err(crate::proof::ProofStoreError::NotFound(_)) => return Ok(false),
    };
    if proof.subject_type != "card" || proof.subject_id != card_id {
        return Ok(false);
    }
    if !proof.is_proven() || !proof.digest_matches() || !proof.facts_match() {
        return Ok(false);
    }
    if crate::proof::LinkGrade::parse(&proof.link_grade) != Some(crate::proof::LinkGrade::Assumed) {
        return Ok(false);
    }
    let Ok(facts) = serde_json::from_str::<Value>(&proof.facts_canonical) else {
        return Ok(false);
    };
    if facts.get("kind").and_then(Value::as_str) != Some("scenario_contract") {
        return Ok(false);
    }
    let covered = facts
        .get("scenarios")
        .and_then(Value::as_array)
        .is_some_and(|rows| {
            rows.iter()
                .any(|row| row.get("key").and_then(Value::as_str) == Some(scenario))
        });
    if !covered {
        return Ok(false);
    }
    let spec = match get_tx(&mut *conn, tenant, card_id).await {
        Ok(Some(spec)) => spec,
        Ok(None) => return Ok(false),
        Err(WorkPackageSpecStoreError::Database(error)) => return Err(error),
        Err(other) => return Err(sqlx::Error::Protocol(format!("work_package_spec: {other}"))),
    };
    let pinned = conveyor_domain::work_package_spec::spec_sha256(
        &spec.story_persona,
        &spec.story_action,
        &spec.story_benefit,
        &spec.feature,
        &spec.dor,
    );
    if proof.spec_sha256 != pinned {
        return Ok(false);
    }
    if facts.get("spec_sha256").and_then(Value::as_str) != Some(pinned.as_str()) {
        return Ok(false);
    }
    Ok(true)
}

/// One succeeded step of a card's current-spec runs, with what it declared and recorded.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct SucceededStep {
    /// The step row (`run_step.id`).
    pub step_id: Uuid,
    /// The run the step belongs to (`run_step.run_id`).
    pub run_id: Uuid,
    /// The action the step executed (`run_step.action`).
    pub action: String,
    /// The step's recorded output, when it has one.
    pub output: Option<Value>,
    /// The scenario keys the step declared it verifies.
    pub scenario_keys: Vec<String>,
    /// The step row's version (`run_step.version`): 1 until `runs.checkpoints_edit` replaces the
    /// recorded output, so any other value means the output is not what the step wrote.
    pub version: i64,
    /// The hash of the output the step wrote (`run_step.output_hash`). An edit does not move it.
    pub output_hash: Option<String>,
    /// The executor kind pinned on the step's run, when the run executed under a binding.
    pub run_executor_kind: Option<String>,
    /// The job binding the step's run executed under, when bound.
    pub run_job_binding_id: Option<Uuid>,
}

/// The succeeded steps of the card's runs at the card's **current** spec version.
///
/// The predicates mirror [`evidence_on_card_tx`]: the step and its run succeeded, and the run's
/// pinned spec version equals the card's current one. A queued, running, failed or stale run
/// proves nothing; the caller decides how a step's declaration becomes evidence (a registered
/// scenario executor's runner attempt is `executed`; a bound `internal_agent` step's recorded
/// keys are `asserted`, SPEC_V2 §5.8 owner amendment 2026-12-15).
pub async fn succeeded_steps_for_card_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<Vec<SucceededStep>, sqlx::Error> {
    sqlx::query_as(
        "SELECT s.id AS step_id, s.run_id, s.action, s.output, s.scenario_keys, s.version,
                s.output_hash,
                r.executor_kind AS run_executor_kind,
                r.job_binding_id AS run_job_binding_id
           FROM run_step s
           JOIN run r ON r.tenant_id = s.tenant_id AND r.id = s.run_id
          WHERE s.tenant_id = $1 AND r.card_id = $2
            AND s.status = 'succeeded' AND r.status = 'succeeded'
            AND cardinality(s.scenario_keys) > 0
            AND r.work_package_spec_version = (
                SELECT version FROM work_package_spec
                 WHERE tenant_id = $1 AND card_id = $2
            )
          ORDER BY s.finished_at DESC NULLS LAST, s.position DESC",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .fetch_all(&mut *conn)
    .await
}

/// Whether the card is a work package under SPEC_V2 §5.8.
///
/// True for a card of the `delivery` card type, and for a card a
/// `wbs_node(kind='work_package')` links to. A meeting (D66), coach or system card answers
/// `false`: the standard does not apply to it. This is the one scope predicate; the caller
/// decides what a non-work-package card may do and never re-spells the test.
pub async fn is_work_package_card_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (
                    SELECT 1
                      FROM card c
                      JOIN card_type t ON t.tenant_id = c.tenant_id AND t.id = c.card_type_id
                     WHERE c.tenant_id = $1 AND c.id = $2 AND t.code = 'delivery'
                )
                OR EXISTS (
                    SELECT 1 FROM wbs_node w
                     WHERE w.tenant_id = $1 AND w.card_id = $2 AND w.kind = 'work_package'
                )",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .fetch_one(&mut *conn)
    .await
}

/// Derive one verified Definition-of-Done row per scenario from the `card_done` gate's evidence.
///
/// This is the one DoD projection (SPEC_V2 §5.8; conveyor#1112): `cards.spec_get`,
/// `cards.spec_put`, the `done` move and the delivery progress all read it, so what an author
/// sees is exactly what the gate judges. An evidence object verifies a scenario only when it
/// names the scenario — by its key in `scenario`/`scenario_id`, or by the `@verify` id the
/// scenario is tagged with — **and** carries exactly one of a `run_id`, `step_id` or `proof_id`
/// that is a string UUID belonging to `card_id` in this tenant ([`evidence_on_card_tx`]); the
/// domain's `dod` accepts any id and assumes the caller checked ownership, so this is that
/// caller. Rows are one per scenario, in scenario order.
pub async fn verified_dod_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    scenarios: &[Scenario],
    evidence: &[Value],
) -> Result<Vec<DodRow>, sqlx::Error> {
    let mut rows = Vec::with_capacity(scenarios.len());
    for scenario in scenarios {
        let mut matched = Vec::new();
        for item in evidence {
            let Some(cited) = evidence_scenario(item) else {
                continue;
            };
            // The `@verify` id is a citation alias, never the stored key: run and step plans
            // record the scenario-name slug, so the ownership check below still asks for it.
            if cited != scenario.key && cited != scenario.verify {
                continue;
            }
            let (run_id, step_id, proof_id) = evidence_verification(item);
            if run_id.is_none() && step_id.is_none() && proof_id.is_none() {
                continue;
            }
            if evidence_on_card_tx(
                &mut *conn,
                tenant,
                card_id,
                &scenario.key,
                run_id,
                step_id,
                proof_id,
            )
            .await?
            {
                matched.push(item.clone());
            }
        }
        rows.push(DodRow {
            scenario: scenario.key.clone(),
            verified: !matched.is_empty(),
            evidence: matched,
        });
    }
    Ok(rows)
}

/// The scenario key an evidence object names, in `scenario` or `scenario_id`; a non-string names
/// nothing.
pub fn evidence_scenario(item: &Value) -> Option<&str> {
    let object = item.as_object()?;
    ["scenario", "scenario_id"]
        .iter()
        .find_map(|field| object.get(*field).and_then(Value::as_str))
}

/// The `run_id`, `step_id` and `proof_id` an evidence object carries, parsed as row ids. A
/// numeric or malformed id cannot own anything and so is never evidence.
pub fn evidence_verification(item: &Value) -> (Option<Uuid>, Option<Uuid>, Option<Uuid>) {
    let object = item.as_object();
    let id = |field: &str| {
        object
            .and_then(|object| object.get(field))
            .and_then(Value::as_str)
            .and_then(|text| Uuid::parse_str(text).ok())
    };
    (id("run_id"), id("step_id"), id("proof_id"))
}
