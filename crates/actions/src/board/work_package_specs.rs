#![forbid(unsafe_code)]
//! `cards.spec_get` · `cards.spec_put` — the work-package spec (SPEC_V2 §5.8, decision D69).
//!
//! A work package carries exactly one spec: its BDD user story, the Gherkin `feature` document
//! and the INVEST Definition-of-Ready evidence. The parsed scenarios and the acceptance DoD are
//! derived on every read — the scenarios from the stored feature, the DoD rows from the approved
//! `card_done` gate's evidence, verified against runs and steps of *this* card ([`verified_dod_tx`])
//! — and never stored, because a second copy would be a second home.
//!
//! **Applicability.** Either action serves any card: a spec may be authored before the card is
//! known to be a work package, and a card type may add criteria. Which cards *need* a spec is the
//! run-start gate's decision (`create_bound_run_tx`, shared by `runs.create` and `cards.assign`),
//! never a card-type check here.
//!
//! `cards.spec_get` reads the spec with its parsed scenarios and the computed DoD;
//! `cards.spec_put` validates the story, the feature and the DoR's shape, then upserts the row
//! against the spec's own `ETag`/`If-Match`. A structurally valid spec that is not yet ready is
//! stored: readiness is refused at run start, not at authoring time.

use conveyor_domain::TenantId;
use conveyor_domain::work_package_spec::{
    DodRow, Scenario, SpecError, WorkPackageSpecIn, readiness, validate,
};
use conveyor_store as store;
use conveyor_store::work_package_spec::{
    NewWorkPackageSpec, WorkPackageSpecRecord, WorkPackageSpecStoreError,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use super::CARD_DONE_GATE;
use crate::board::{etag_of, parent_error, require_precondition_with, row_version, store_error};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

/// `cards.spec_get` — the spec of one card.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct WorkPackageSpecGetIn {
    /// The work package's card.
    pub card_id: Uuid,
}

/// `cards.spec_put` — author one card's work-package spec.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct WorkPackageSpecPutIn {
    /// The work package's card.
    pub card_id: Uuid,
    /// The story's `As a <role>` clause.
    pub story_persona: String,
    /// The story's `I want <capability>` clause.
    pub story_action: String,
    /// The story's `so that <value>` clause.
    pub story_benefit: String,
    /// The Gherkin feature document, stored exactly as authored.
    pub feature: String,
    /// The INVEST definition of ready: `{criterion: {met, evidence}}`.
    pub dor: Value,
}

/// The stored spec row, as both actions return it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct WorkPackageSpecView {
    /// The work package's card.
    pub card_id: String,
    /// The story's `As a <role>` clause.
    pub story_persona: String,
    /// The story's `I want <capability>` clause.
    pub story_action: String,
    /// The story's `so that <value>` clause.
    pub story_benefit: String,
    /// The Gherkin feature document.
    pub feature: String,
    /// The INVEST definition of ready.
    pub dor: Value,
    /// The spec row's version — the `ETag` an edit names.
    pub version: i64,
}

/// One parsed step with the structure Gherkin attaches to it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ScenarioStepOut {
    /// The resolved step type: `given`, `when` or `then` (an `And`/`But` keeps its context).
    pub kind: String,
    /// The step text, outline placeholders substituted.
    pub text: String,
    /// The step's docstring, when it carries one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub docstring: Option<String>,
    /// The step's data table rows (first row = header), when it carries one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub table: Option<Vec<Vec<String>>>,
}

/// One parsed acceptance scenario.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ScenarioOut {
    /// The slug of the scenario name; the stable id evidence references.
    pub key: String,
    /// The scenario name, after outline substitution.
    pub name: String,
    /// The `Given` steps.
    pub given: Vec<String>,
    /// The `When` steps.
    pub when: Vec<String>,
    /// The `Then` steps.
    pub then: Vec<String>,
    /// The id named by the scenario's `@verify=<id>` tag.
    pub verify: String,
    /// The scenario's steps in order, each with its docstring and data table.
    pub steps: Vec<ScenarioStepOut>,
}

/// One derived Definition-of-Done row: exactly one per scenario.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DodRowOut {
    /// The scenario key this row judges.
    pub scenario: String,
    /// Whether the `card_done` evidence verifies the scenario.
    pub verified: bool,
    /// The evidence objects that verify it.
    pub evidence: Vec<Value>,
    /// How this row's evidence was obtained: `executed` when the gate derived it from a run,
    /// `asserted` when a person supplied it. Absent on an unverified row — a row with no
    /// evidence states no source — and on a gate that carried no scenario evidence.
    // `executed` means a registered scenario executor's own runner attempt. A gate stored before
    // the owner ruling of 2026-12-30 (conveyor#4591) may say `asserted` for an agent step's
    // recorded key; no new gate can. This `//` note keeps the OpenAPI schema description — and
    // therefore served-spec.lock.json — unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

/// `cards.spec_get|spec_put`'s output: the spec, its parsed scenarios and the derived DoD.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct WorkPackageSpecOut {
    /// The stored spec row.
    pub spec: WorkPackageSpecView,
    /// One row per scenario in the stored feature.
    pub scenarios: Vec<ScenarioOut>,
    /// One DoD row per scenario, from the approved `card_done` gate's evidence.
    pub dod: Vec<DodRowOut>,
    /// The recorded `card_done` waiver reason, when the gate passed with one.
    ///
    /// A waiver excuses the per-scenario evidence, so the DoD rows stay unverified by design:
    /// this field is what tells a reader why the move passed anyway.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evidence_waiver: Option<String>,
    /// How the approved gate's scenario evidence was obtained: `executed` when derived from the
    /// card's succeeded steps, `asserted` when a person supplied it (a hand-typed list or a
    /// waiver). This is the override metric's readable fact — an `asserted` DoD is a counted
    /// override, not an execution — and P4's live probe reads it from the served record. Absent
    /// when there is no approved gate or the gate carried no scenario evidence.
    // `executed` requires a registered scenario executor's own runner attempt for every
    // scenario. A gate stored before the owner ruling of 2026-12-30 (conveyor#4591) may say
    // `asserted` for agent-step keys; no new gate can. This `//` note keeps the OpenAPI schema
    // description — and therefore served-spec.lock.json — unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evidence_source: Option<String>,
}

/// One card's work-package spec, with its parsed scenarios and the computed DoD.
///
/// The `ETag` is the spec row's version, not the card's: the representation this action reads
/// and writes is the spec, and `cards.spec_put` preconditions on the same value.
#[crate::action(
    name = "cards.spec_get",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
pub(crate) async fn cards_spec_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: WorkPackageSpecGetIn,
) -> Result<HandlerOutput<WorkPackageSpecOut>, ActionError> {
    let record = store::work_package_spec::get_tx(&mut *tx, ctx.tenant, input.card_id)
        .await
        .map_err(|error| spec_store_error(error, "cards.spec_get"))?
        .ok_or_else(|| ActionError::resource_not_found("work-package spec"))?;
    let scenarios = parse_stored(&record)?;
    let meta = gate_meta_tx(&mut *tx, ctx.tenant, record.card_id, "cards.spec_get").await?;
    let evidence = gate_evidence(meta.as_ref());
    let waiver = gate_waiver(meta.as_ref());
    let source = gate_source(meta.as_ref());
    let rows = verified_dod_tx(&mut *tx, ctx.tenant, record.card_id, &scenarios, &evidence).await?;
    let out = spec_out(&record, scenarios, rows, waiver, source);
    Ok(HandlerOutput::ok(out).with_etag(etag_of(record.version)))
}

/// Write one card's work-package spec.
///
/// The story, the feature and the DoR's shape are validated first, so a refusal writes nothing.
/// The `If-Match` is the spec's own version (the value `cards.spec_get` returns): an edit of an
/// existing spec requires it, a first write for a card that has none is a create and takes none.
#[crate::action(
    name = "cards.spec_put",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant",
    precondition = "version_on_replace"
)]
pub(crate) async fn cards_spec_put(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: WorkPackageSpecPutIn,
) -> Result<HandlerOutput<WorkPackageSpecOut>, ActionError> {
    let spec_in = WorkPackageSpecIn {
        story_persona: input.story_persona,
        story_action: input.story_action,
        story_benefit: input.story_benefit,
        feature: input.feature,
        dor: input.dor,
    };
    let scenarios = validate(&spec_in).map_err(spec_error)?;
    // The DoR's shape is this action's business; whether every `met` flag is true is the
    // run-start gate's. A malformed DoR is a typed 422 here, never the database CHECK's 500.
    if let Err(error) = readiness(&spec_in.dor) {
        return Err(spec_error(error));
    }

    let current = store::work_package_spec::get_tx(&mut *tx, ctx.tenant, input.card_id)
        .await
        .map_err(|error| spec_store_error(error, "cards.spec_put"))?;
    match current {
        Some(record) => {
            let expected = require_precondition_with(&ctx, "cards.spec_put", spec_json(&record))?;
            if expected != row_version(record.version) {
                return Err(ActionError::precondition_with(
                    spec_json(&record),
                    format!(
                        "the work-package spec moved to version {}",
                        row_version(record.version).etag()
                    ),
                ));
            }
        }
        None if ctx.version.is_some() => {
            return Err(ActionError::precondition_with(
                Value::Null,
                "no work-package spec exists for this card yet; omit If-Match to create it",
            ));
        }
        None => {}
    }

    let saved = store::work_package_spec::upsert_tx(
        &mut *tx,
        ctx.tenant,
        input.card_id,
        &NewWorkPackageSpec {
            story_persona: spec_in.story_persona,
            story_action: spec_in.story_action,
            story_benefit: spec_in.story_benefit,
            feature: spec_in.feature,
            dor: spec_in.dor,
        },
    )
    .await
    .map_err(|error| spec_store_error(error, "cards.spec_put"))?;

    let meta = gate_meta_tx(&mut *tx, ctx.tenant, saved.card_id, "cards.spec_put").await?;
    let evidence = gate_evidence(meta.as_ref());
    let waiver = gate_waiver(meta.as_ref());
    let source = gate_source(meta.as_ref());
    let rows = verified_dod_tx(&mut *tx, ctx.tenant, saved.card_id, &scenarios, &evidence).await?;
    let out = spec_out(&saved, scenarios, rows, waiver, source);
    Ok(HandlerOutput::ok(out).with_etag(etag_of(saved.version)))
}

/// One card's work-package document for `cards.get`, or `None` when it has no spec.
///
/// This is the same `WorkPackageSpecOut` `cards.spec_get` returns — the stored spec, its parsed
/// scenarios and the DoD derived from the approved `card_done` evidence — so the card read model
/// carries exactly what the spec read does rather than a second projection.
pub(crate) async fn card_spec_out_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<Option<WorkPackageSpecOut>, ActionError> {
    let Some(record) = store::work_package_spec::get_tx(&mut *conn, tenant, card_id)
        .await
        .map_err(|error| spec_store_error(error, "cards.get"))?
    else {
        return Ok(None);
    };
    let scenarios = parse_stored(&record)?;
    let meta = gate_meta_tx(&mut *conn, tenant, record.card_id, "cards.get").await?;
    let evidence = gate_evidence(meta.as_ref());
    let waiver = gate_waiver(meta.as_ref());
    let source = gate_source(meta.as_ref());
    let rows = verified_dod_tx(&mut *conn, tenant, record.card_id, &scenarios, &evidence).await?;
    Ok(Some(spec_out(&record, scenarios, rows, waiver, source)))
}

/// The stored spec as the wire document returns it.
fn spec_view(record: &WorkPackageSpecRecord) -> WorkPackageSpecView {
    WorkPackageSpecView {
        card_id: record.card_id.to_string(),
        story_persona: record.story_persona.clone(),
        story_action: record.story_action.clone(),
        story_benefit: record.story_benefit.clone(),
        feature: record.feature.clone(),
        dor: record.dor.clone(),
        version: record.version,
    }
}

fn spec_json(record: &WorkPackageSpecRecord) -> Value {
    serde_json::to_value(spec_view(record)).unwrap_or(Value::Null)
}

fn scenario_out(scenario: &Scenario) -> ScenarioOut {
    ScenarioOut {
        key: scenario.key.clone(),
        name: scenario.name.clone(),
        given: scenario.given.clone(),
        when: scenario.when.clone(),
        then: scenario.then.clone(),
        verify: scenario.verify.clone(),
        steps: scenario
            .steps
            .iter()
            .map(|step| ScenarioStepOut {
                kind: step.kind.clone(),
                text: step.text.clone(),
                docstring: step.docstring.clone(),
                table: step.table.clone(),
            })
            .collect(),
    }
}

fn dod_out(row: &DodRow, source: Option<&str>) -> DodRowOut {
    DodRowOut {
        scenario: row.scenario.clone(),
        verified: row.verified,
        evidence: row.evidence.clone(),
        // Only a verified row has evidence to source; an unverified row states nothing.
        source: if row.verified {
            source.map(ToOwned::to_owned)
        } else {
            None
        },
    }
}

fn spec_out(
    record: &WorkPackageSpecRecord,
    scenarios: Vec<Scenario>,
    rows: Vec<DodRow>,
    evidence_waiver: Option<String>,
    evidence_source: Option<String>,
) -> WorkPackageSpecOut {
    WorkPackageSpecOut {
        spec: spec_view(record),
        scenarios: scenarios.iter().map(scenario_out).collect(),
        dod: rows
            .iter()
            .map(|row| dod_out(row, evidence_source.as_deref()))
            .collect(),
        evidence_waiver,
        evidence_source,
    }
}

/// The typed refusal for a stored spec that no longer validates (conveyor#1694).
///
/// A row written before the validator refused a construct (a `Background:` step, say) is not a
/// caller error and not a `500`: every re-parse of a stored spec answers this one `409`, naming
/// the card and carrying the validator's own message, so a reader can tell a legacy row from a
/// corrupt read.
pub(crate) fn unsupported_stored_spec(card_id: Uuid, error: &SpecError) -> ActionError {
    tracing::error!(
        card_id = %card_id,
        %error,
        "a stored work-package spec no longer validates"
    );
    ActionError::new(
        409,
        "work_package_spec_unsupported",
        format!("the stored work-package spec of card {card_id} no longer validates: {error}"),
    )
}

/// Re-parse a stored feature. A row that no longer validates is the typed `409`
/// [`unsupported_stored_spec`] — the row was validated when written, but a later validator may
/// refuse it, and that is a refusal about the stored data, never a `500`.
fn parse_stored(record: &WorkPackageSpecRecord) -> Result<Vec<Scenario>, ActionError> {
    let input = WorkPackageSpecIn {
        story_persona: record.story_persona.clone(),
        story_action: record.story_action.clone(),
        story_benefit: record.story_benefit.clone(),
        feature: record.feature.clone(),
        dor: record.dor.clone(),
    };
    validate(&input).map_err(|error| unsupported_stored_spec(record.card_id, &error))
}

/// Resolve one of a card's stored scenarios by its scenario key or its `@verify` id.
///
/// Shared by every action that runs a card's §5.8 scenario (`media.run_gherkin`,
/// `verify.command`), so two producers cannot disagree about what the card declares. A card with
/// no spec and a citation that is neither a key nor a `@verify` id are both
/// `422 work_package_scenario_unknown`, naming the action; a stored spec the validator now
/// refuses is the typed `409` [`unsupported_stored_spec`] (conveyor#1694).
pub(crate) async fn resolve_card_scenario(
    tx: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    cited: &str,
    action: &str,
) -> Result<Scenario, ActionError> {
    let spec = store::work_package_spec::get_tx(&mut *tx, tenant, card_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, %card_id, %action, "read the card's work-package spec");
            ActionError::internal()
        })?
        .ok_or_else(|| {
            ActionError::new(
                422,
                "work_package_scenario_unknown",
                format!("{action} names a card with no work-package spec"),
            )
        })?;
    let scenarios = parse_stored(&spec)?;
    scenarios
        .iter()
        .find(|candidate| candidate.key == cited || candidate.verify == cited)
        .cloned()
        .ok_or_else(|| {
            ActionError::new(
                422,
                "work_package_scenario_unknown",
                format!(
                    "scenario {cited:?} is neither a scenario key nor an @verify id \
                     of the card's spec"
                ),
            )
        })
}

/// The approved `card_done` gate's whole `meta`, or `None` when no gate has been approved.
///
/// Both the evidence and the recorded waiver come from this one snapshot, so the read model
/// cannot show a waiver from a different gate than the evidence it judges. This is the same meta
/// `assert_card_done_tx` reads at the `done` list.
async fn gate_meta_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    action: &str,
) -> Result<Option<Value>, ActionError> {
    store::approval::approved_card_gate_meta_tx(&mut *tx, tenant, card_id, CARD_DONE_GATE)
        .await
        .map_err(|error| store_error(error, action))
}

/// The gate's `meta.evidence[]`, or an empty list when there is no gate or the gate carries none.
fn gate_evidence(meta: Option<&Value>) -> Vec<Value> {
    meta.and_then(|meta| meta.get("evidence").and_then(Value::as_array).cloned())
        .unwrap_or_default()
}

/// The gate's recorded `meta.evidence_waiver` reason, when it is a non-blank string.
///
/// The `done` gate treats a trimmed reason as the waiver, so a blank string is not one; the read
/// model filters it the same way and never reports a waiver the move would not honour.
fn gate_waiver(meta: Option<&Value>) -> Option<String> {
    meta.and_then(|meta| meta.get("evidence_waiver"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|reason| !reason.is_empty())
        .map(ToOwned::to_owned)
}

/// How the gate's scenario evidence was obtained (`meta.evidence_source`): `executed` when every
/// scenario was derived from a registered scenario executor's own runner attempt; `asserted`
/// when a person supplied it. A gate stored before the owner ruling of 2026-12-30 (conveyor#4591)
/// may also say `asserted` for a bound agent step's recorded keys.
///
/// The writer sets exactly those two values, so this reads the stored string as-is; a gate with
/// no scenario evidence carries none and reports `None` rather than a default.
fn gate_source(meta: Option<&Value>) -> Option<String> {
    meta.and_then(|meta| meta.get("evidence_source"))
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
}

/// Derive one verified Definition-of-Done row per scenario from the gate's evidence.
///
/// Delegates to [`store::work_package_spec::verified_dod_tx`], the one DoD projection: the spec
/// reads, the `done` move and the delivery progress all read it, so what an author sees is
/// exactly what the gate judges. The scenario matcher and the run/step ownership check live in
/// the store.
pub(crate) async fn verified_dod_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    scenarios: &[Scenario],
    evidence: &[Value],
) -> Result<Vec<DodRow>, ActionError> {
    store::work_package_spec::verified_dod_tx(&mut *conn, tenant, card_id, scenarios, evidence)
        .await
        .map_err(|error| store_error(error, "work_package_spec"))
}

/// A spec-store failure: a missing card is a `404`, an undecodable stored id is a `500`.
fn spec_store_error(error: WorkPackageSpecStoreError, action: &str) -> ActionError {
    match error {
        WorkPackageSpecStoreError::Parent(parent) => parent_error(parent, action),
        WorkPackageSpecStoreError::Id(error) => {
            tracing::error!(%error, action, "a stored work-package spec carries an undecodable id");
            ActionError::internal()
        }
        WorkPackageSpecStoreError::Database(error) => store_error(error, action),
    }
}

/// The domain validator's refusals, as SPEC_V2 §5.8's typed codes.
fn spec_error(error: SpecError) -> ActionError {
    match &error {
        SpecError::StoryIncomplete => {
            ActionError::new(422, "work_package_story_incomplete", error.to_string())
        }
        SpecError::ScenariosMissing | SpecError::ScenarioInvalid(_) => {
            ActionError::new(422, "work_package_scenarios_missing", error.to_string())
        }
        SpecError::DorUnmet(_) => {
            ActionError::new(422, "work_package_dor_unmet", error.to_string())
        }
    }
}
