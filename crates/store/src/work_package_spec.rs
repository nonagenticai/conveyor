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

use std::collections::{HashMap, HashSet};

use conveyor_domain::work_package_spec::{DodRow, Scenario, WorkPackageSpecIn, validate};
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
/// * **no undo.** A delivery run with `inputs.delivery.undo = true` succeeds by taking the code
///   away, so neither it nor its steps are ever evidence (conveyor#4713).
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
    if run_id.is_none() && step_id.is_none() && proof_id.is_none() {
        return Ok(false);
    }
    let mut cited = CitedIds::default();
    if let Some(proof_id) = proof_id {
        cited.proofs.insert(proof_id);
    } else if let Some(step_id) = step_id {
        cited.steps.insert(step_id);
    } else if let Some(run_id) = run_id {
        cited.runs.insert(run_id);
    }
    let specs = specs_for_cards_tx(&mut *conn, tenant, &[card_id]).await?;
    let rows = load_evidence_rows_tx(&mut *conn, tenant, &cited).await?;
    Ok(evidence_verifies(
        &rows, &specs, card_id, scenario, run_id, step_id, proof_id,
    ))
}

/// The cited ids of one card set, one set per evidence row kind.
#[derive(Default)]
struct CitedIds {
    steps: HashSet<Uuid>,
    runs: HashSet<Uuid>,
    proofs: HashSet<Uuid>,
}

impl CitedIds {
    fn is_empty(&self) -> bool {
        self.steps.is_empty() && self.runs.is_empty() && self.proofs.is_empty()
    }

    fn extend(&mut self, other: CitedIds) {
        self.steps.extend(other.steps);
        self.runs.extend(other.runs);
        self.proofs.extend(other.proofs);
    }
}

/// One cited step row with its run's ownership facts.
#[derive(Debug, sqlx::FromRow)]
struct CitedStepRow {
    id: Uuid,
    scenario_keys: Vec<String>,
    status: String,
    card_id: Option<Uuid>,
    run_status: String,
    work_package_spec_version: Option<i64>,
}

/// One cited run row.
#[derive(Debug, sqlx::FromRow)]
struct CitedRunRow {
    id: Uuid,
    card_id: Option<Uuid>,
    scenario_keys: Vec<String>,
    status: String,
    work_package_spec_version: Option<i64>,
}

/// The rows the evidence rule reads, loaded once per set of cited ids.
struct EvidenceRows {
    steps: HashMap<Uuid, CitedStepRow>,
    runs: HashMap<Uuid, CitedRunRow>,
    proofs: HashMap<Uuid, crate::proof::Proof>,
}

/// Read the specs of several cards inside the caller's scoped transaction (one statement).
async fn specs_for_cards_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_ids: &[Uuid],
) -> Result<HashMap<Uuid, WorkPackageSpecRecord>, sqlx::Error> {
    if card_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let sql = format!(
        "SELECT {COLUMNS} FROM work_package_spec WHERE tenant_id = $1 AND card_id = ANY($2::uuid[])"
    );
    let rows: Vec<WorkPackageSpecRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(card_ids.to_vec())
        .fetch_all(&mut *conn)
        .await?;
    let mut by_card = HashMap::with_capacity(rows.len());
    for row in rows {
        let record = WorkPackageSpecRecord::try_from(row)
            .map_err(|error| sqlx::Error::Protocol(format!("work_package_spec: {error}")))?;
        by_card.insert(record.card_id, record);
    }
    Ok(by_card)
}

/// Read the cited steps, runs and certificates in at most three set-based statements.
///
/// An undo run and its steps are not read, so citing one verifies nothing.
async fn load_evidence_rows_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    cited: &CitedIds,
) -> Result<EvidenceRows, sqlx::Error> {
    let steps = if cited.steps.is_empty() {
        HashMap::new()
    } else {
        let ids: Vec<Uuid> = cited.steps.iter().copied().collect();
        sqlx::query_as::<_, CitedStepRow>(
            "SELECT s.id, s.scenario_keys, s.status, r.card_id,
                    r.status AS run_status, r.work_package_spec_version
               FROM run_step s
               JOIN run r ON r.tenant_id = s.tenant_id AND r.id = s.run_id
              WHERE s.tenant_id = $1 AND s.id = ANY($2::uuid[])
                AND (r.inputs #> '{delivery,undo}') IS DISTINCT FROM 'true'::jsonb",
        )
        .bind(tenant.as_uuid())
        .bind(ids)
        .fetch_all(&mut *conn)
        .await?
        .into_iter()
        .map(|row| (row.id, row))
        .collect()
    };
    let runs = if cited.runs.is_empty() {
        HashMap::new()
    } else {
        let ids: Vec<Uuid> = cited.runs.iter().copied().collect();
        sqlx::query_as::<_, CitedRunRow>(
            "SELECT id, card_id, scenario_keys, status, work_package_spec_version
               FROM run
              WHERE tenant_id = $1 AND id = ANY($2::uuid[])
                AND (inputs #> '{delivery,undo}') IS DISTINCT FROM 'true'::jsonb",
        )
        .bind(tenant.as_uuid())
        .bind(ids)
        .fetch_all(&mut *conn)
        .await?
        .into_iter()
        .map(|row| (row.id, row))
        .collect()
    };
    let proofs = if cited.proofs.is_empty() {
        HashMap::new()
    } else {
        let ids: Vec<Uuid> = cited.proofs.iter().copied().collect();
        crate::proof::get_many_tx(&mut *conn, tenant, &ids)
            .await
            .map_err(|error| match error {
                crate::proof::ProofStoreError::Database(error) => error,
                other => sqlx::Error::Protocol(format!("proof: {other}")),
            })?
    };
    Ok(EvidenceRows {
        steps,
        runs,
        proofs,
    })
}

/// Whether a cited step and its run satisfy the §5.8 rule for `card_id` and `scenario`.
fn step_verifies(
    rows: &EvidenceRows,
    specs: &HashMap<Uuid, WorkPackageSpecRecord>,
    card_id: Uuid,
    scenario: &str,
    step_id: Uuid,
) -> bool {
    let Some(step) = rows.steps.get(&step_id) else {
        return false;
    };
    let Some(version) = specs.get(&card_id).map(|spec| spec.version) else {
        return false;
    };
    step.card_id == Some(card_id)
        && step.status == "succeeded"
        && step.run_status == "succeeded"
        && step.scenario_keys.iter().any(|key| key == scenario)
        && step.work_package_spec_version == Some(version)
}

/// Whether a cited run satisfies the §5.8 rule for `card_id` and `scenario`.
fn run_verifies(
    rows: &EvidenceRows,
    specs: &HashMap<Uuid, WorkPackageSpecRecord>,
    card_id: Uuid,
    scenario: &str,
    run_id: Uuid,
) -> bool {
    let Some(run) = rows.runs.get(&run_id) else {
        return false;
    };
    let Some(version) = specs.get(&card_id).map(|spec| spec.version) else {
        return false;
    };
    run.card_id == Some(card_id)
        && run.status == "succeeded"
        && run.scenario_keys.iter().any(|key| key == scenario)
        && run.work_package_spec_version == Some(version)
}

/// Whether `proof_id` is a proven scenario-contract certificate for this card and scenario.
fn proof_verifies(
    rows: &EvidenceRows,
    specs: &HashMap<Uuid, WorkPackageSpecRecord>,
    card_id: Uuid,
    scenario: &str,
    proof_id: Uuid,
) -> bool {
    let Some(proof) = rows.proofs.get(&proof_id) else {
        return false;
    };
    if proof.subject_type != "card" || proof.subject_id != card_id {
        return false;
    }
    if !proof.is_proven() || !proof.digest_matches() || !proof.facts_match() {
        return false;
    }
    if crate::proof::LinkGrade::parse(&proof.link_grade) != Some(crate::proof::LinkGrade::Assumed) {
        return false;
    }
    let Ok(facts) = serde_json::from_str::<Value>(&proof.facts_canonical) else {
        return false;
    };
    if facts.get("kind").and_then(Value::as_str) != Some("scenario_contract") {
        return false;
    }
    let covered = facts
        .get("scenarios")
        .and_then(Value::as_array)
        .is_some_and(|scenario_rows| {
            scenario_rows
                .iter()
                .any(|row| row.get("key").and_then(Value::as_str) == Some(scenario))
        });
    if !covered {
        return false;
    }
    let Some(spec) = specs.get(&card_id) else {
        return false;
    };
    let pinned = conveyor_domain::work_package_spec::spec_sha256(
        &spec.story_persona,
        &spec.story_action,
        &spec.story_benefit,
        &spec.feature,
        &spec.dor,
    );
    if proof.spec_sha256 != pinned {
        return false;
    }
    if facts.get("spec_sha256").and_then(Value::as_str) != Some(pinned.as_str()) {
        return false;
    }
    true
}

/// Whether one evidence citation verifies `scenario` for `card_id`.
fn evidence_verifies(
    rows: &EvidenceRows,
    specs: &HashMap<Uuid, WorkPackageSpecRecord>,
    card_id: Uuid,
    scenario: &str,
    run_id: Option<Uuid>,
    step_id: Option<Uuid>,
    proof_id: Option<Uuid>,
) -> bool {
    if proof_id.is_some() && (run_id.is_some() || step_id.is_some()) {
        return false;
    }
    if let Some(proof_id) = proof_id {
        return proof_verifies(rows, specs, card_id, scenario, proof_id);
    }
    if run_id.is_none() && step_id.is_none() {
        return false;
    }
    if let Some(step_id) = step_id {
        return step_verifies(rows, specs, card_id, scenario, step_id);
    }
    let Some(run_id) = run_id else {
        return false;
    };
    run_verifies(rows, specs, card_id, scenario, run_id)
}

fn cited_evidence_ids(scenarios: &[Scenario], evidence: &[Value]) -> CitedIds {
    let mut cited = CitedIds::default();
    for item in evidence {
        let Some(cited_scenario) = evidence_scenario(item) else {
            continue;
        };
        if !scenarios
            .iter()
            .any(|scenario| cited_scenario == scenario.key || cited_scenario == scenario.verify)
        {
            continue;
        }
        let (run_id, step_id, proof_id) = evidence_verification(item);
        if proof_id.is_some() && (run_id.is_some() || step_id.is_some()) {
            continue;
        }
        if let Some(proof_id) = proof_id {
            cited.proofs.insert(proof_id);
        } else if let Some(step_id) = step_id {
            cited.steps.insert(step_id);
        } else if let Some(run_id) = run_id {
            cited.runs.insert(run_id);
        }
    }
    cited
}

fn dod_rows_for_card(
    specs: &HashMap<Uuid, WorkPackageSpecRecord>,
    rows: &EvidenceRows,
    card_id: Uuid,
    scenarios: &[Scenario],
    evidence: &[Value],
) -> Vec<DodRow> {
    let mut out = Vec::with_capacity(scenarios.len());
    for scenario in scenarios {
        let mut matched = Vec::new();
        for item in evidence {
            let Some(cited_scenario) = evidence_scenario(item) else {
                continue;
            };
            if cited_scenario != scenario.key && cited_scenario != scenario.verify {
                continue;
            }
            let (run_id, step_id, proof_id) = evidence_verification(item);
            if run_id.is_none() && step_id.is_none() && proof_id.is_none() {
                continue;
            }
            if evidence_verifies(
                rows,
                specs,
                card_id,
                &scenario.key,
                run_id,
                step_id,
                proof_id,
            ) {
                matched.push(item.clone());
            }
        }
        out.push(DodRow {
            scenario: scenario.key.clone(),
            verified: !matched.is_empty(),
            evidence: matched,
        });
    }
    out
}

/// One succeeded step of a card's current-spec runs, with what it declared and recorded.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct SucceededStep {
    /// The step row (`run_step.id`).
    pub step_id: Uuid,
    /// The action the step executed (`run_step.action`).
    pub action: String,
    /// The step's recorded output, when it has one.
    pub output: Option<Value>,
    /// The scenario keys the step declared it verifies.
    pub scenario_keys: Vec<String>,
    /// The executor kind pinned on the step's run, when the run executed under a binding.
    pub run_executor_kind: Option<String>,
    /// The job binding the step's run executed under, when bound.
    pub run_job_binding_id: Option<Uuid>,
}

/// The succeeded steps of the card's runs at the card's **current** spec version.
///
/// The predicates mirror [`evidence_on_card_tx`]: the step and its run succeeded, and the run's
/// pinned spec version equals the card's current one. A queued, running, failed or stale run
/// proves nothing, and neither does an undo; the caller decides how a step's declaration becomes evidence (a registered
/// scenario executor's runner attempt is `executed`; a bound `internal_agent` step's recorded
/// keys are `asserted`, SPEC_V2 §5.8 owner amendment 2026-12-15).
pub async fn succeeded_steps_for_card_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<Vec<SucceededStep>, sqlx::Error> {
    sqlx::query_as(
        "SELECT s.id AS step_id, s.action, s.output, s.scenario_keys,
                r.executor_kind AS run_executor_kind,
                r.job_binding_id AS run_job_binding_id
           FROM run_step s
           JOIN run r ON r.tenant_id = s.tenant_id AND r.id = s.run_id
          WHERE s.tenant_id = $1 AND r.card_id = $2
            AND s.status = 'succeeded' AND r.status = 'succeeded'
            AND (r.inputs #> '{delivery,undo}') IS DISTINCT FROM 'true'::jsonb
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
    if scenarios.is_empty() {
        return Ok(Vec::new());
    }
    let cited = cited_evidence_ids(scenarios, evidence);
    if cited.is_empty() {
        return Ok(scenarios
            .iter()
            .map(|scenario| DodRow {
                scenario: scenario.key.clone(),
                verified: false,
                evidence: Vec::new(),
            })
            .collect());
    }
    let specs = specs_for_cards_tx(&mut *conn, tenant, &[card_id]).await?;
    let rows = load_evidence_rows_tx(&mut *conn, tenant, &cited).await?;
    Ok(dod_rows_for_card(
        &specs, &rows, card_id, scenarios, evidence,
    ))
}

/// Derive each work package's `(authored, scenarios, evidenced)` for the progress read model.
///
/// Reads the specs, the latest approved `card_done` gates and the cited evidence rows in at most
/// five set-based statements, whatever the number of cards, and validates each stored spec in
/// Rust exactly as [`verified_dod_tx`] does. A card with no spec or a spec that does not
/// validate is `(false, 0, 0)` and its gate and evidence are not read.
pub(crate) async fn work_package_progress_batch_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_ids: &[Uuid],
) -> Result<HashMap<Uuid, (bool, u64, u64)>, sqlx::Error> {
    let mut out: HashMap<Uuid, (bool, u64, u64)> = card_ids
        .iter()
        .map(|card_id| (*card_id, (false, 0, 0)))
        .collect();
    if card_ids.is_empty() {
        return Ok(out);
    }
    let specs = specs_for_cards_tx(&mut *conn, tenant, card_ids).await?;
    let mut scenarios_by_card: HashMap<Uuid, Vec<Scenario>> = HashMap::new();
    for (card_id, spec) in &specs {
        let input = WorkPackageSpecIn {
            story_persona: spec.story_persona.clone(),
            story_action: spec.story_action.clone(),
            story_benefit: spec.story_benefit.clone(),
            feature: spec.feature.clone(),
            dor: spec.dor.clone(),
        };
        if let Ok(scenarios) = validate(&input) {
            scenarios_by_card.insert(*card_id, scenarios);
        }
    }
    if scenarios_by_card.is_empty() {
        return Ok(out);
    }
    let valid_ids: Vec<Uuid> = scenarios_by_card.keys().copied().collect();
    let metas = crate::approval::approved_card_gate_metas_tx(
        &mut *conn,
        tenant,
        crate::approval::CARD_DONE_GATE,
        &valid_ids,
    )
    .await?;
    let mut evidence_by_card: HashMap<Uuid, Vec<Value>> = HashMap::new();
    let mut cited = CitedIds::default();
    for (card_id, scenarios) in &scenarios_by_card {
        let evidence: Vec<Value> = metas
            .get(card_id)
            .and_then(|meta| meta.get("evidence"))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        cited.extend(cited_evidence_ids(scenarios, &evidence));
        evidence_by_card.insert(*card_id, evidence);
    }
    let rows = load_evidence_rows_tx(&mut *conn, tenant, &cited).await?;
    for (card_id, scenarios) in &scenarios_by_card {
        let evidence = evidence_by_card
            .get(card_id)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let dod = dod_rows_for_card(&specs, &rows, *card_id, scenarios, evidence);
        let evidenced = dod.iter().filter(|row| row.verified).count() as u64;
        out.insert(*card_id, (true, scenarios.len() as u64, evidenced));
    }
    Ok(out)
}

/// The scenario key an evidence object names, in `scenario` or `scenario_id`; a non-string names
/// nothing.
fn evidence_scenario(item: &Value) -> Option<&str> {
    let object = item.as_object()?;
    ["scenario", "scenario_id"]
        .iter()
        .find_map(|field| object.get(*field).and_then(Value::as_str))
}

/// The `run_id`, `step_id` and `proof_id` an evidence object carries, parsed as row ids. A
/// numeric or malformed id cannot own anything and so is never evidence.
fn evidence_verification(item: &Value) -> (Option<Uuid>, Option<Uuid>, Option<Uuid>) {
    let object = item.as_object();
    let id = |field: &str| {
        object
            .and_then(|object| object.get(field))
            .and_then(Value::as_str)
            .and_then(|text| Uuid::parse_str(text).ok())
    };
    (id("run_id"), id("step_id"), id("proof_id"))
}
