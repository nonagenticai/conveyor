#![forbid(unsafe_code)]
//! The work-package scenario-contract facts (#2679).
//!
//! A card's stored `work_package_spec` (its story, authored Gherkin feature and INVEST DoR) is
//! the single source of these facts. The feature is parsed by
//! `conveyor_domain::work_package_spec` and compiled by the #2649 acceptance-contract compiler
//! with the repository's embedded step bindings; unbound steps become named gaps, never a failed
//! card. The facts pin the story, feature, DoR and compiled-contract digests, and the rendered
//! Lean source checks the compiled `Conveyor.Contract.Scenario` list against the embedded
//! `Conveyor.Contract` kernel.

use std::collections::BTreeMap;

use conveyor_domain::TenantId;
use conveyor_domain::compare::content_hash;
use conveyor_domain::work_package_spec::{self, WorkPackageSpecIn};
use conveyor_spec_ir::{Bindings, WorkPackageInput, compile_work_package_scenarios};
use conveyor_store as store;
use serde::Serialize;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::ActionError;
use crate::proof::render;

/// The renderer's facts kind for a compiled work-package scenario contract.
pub const KIND: &str = render::SCENARIO_CONTRACT_KIND;

/// The specification name recorded on a card scenario-contract certificate.
pub const SPEC_NAME: &str = "work_package_spec";

/// The theorem every scenario-contract certificate closes.
pub const THEOREM: &str = "scenario_contract_ok";

/// One clause rendered from a binding on a Given or Then step.
#[derive(Clone, Debug, Serialize)]
pub struct ScenarioContractClause {
    /// The emission kind (for example `precondition` or `clause`).
    pub kind: String,
    /// The emission name, or `""` when absent.
    pub name: String,
    /// The sorted emission arguments.
    pub args: BTreeMap<String, Value>,
}

/// One compiled scenario in the card's contract facts.
#[derive(Clone, Debug, Serialize)]
pub struct ScenarioContractScenario {
    /// The scenario's stable key from `parse_feature`.
    pub key: String,
    /// The scenario's `@verify` id.
    pub verify: String,
    /// The stable, Lean-safe identifier assigned to this scenario.
    pub lean_ident: String,
    /// The Gherkin scenario name.
    pub scenario: String,
    /// The resolved action id from the single When emission.
    pub action: String,
    /// The Given clauses, in authored order.
    pub given: Vec<ScenarioContractClause>,
    /// The Then clauses, in authored order.
    pub then_clauses: Vec<ScenarioContractClause>,
}

/// One scenario that could not be compiled, and why.
#[derive(Clone, Debug, Serialize)]
pub struct ScenarioContractGap {
    /// The scenario's `@verify` id.
    pub verify: String,
    /// The Gherkin scenario name.
    pub scenario: String,
    /// Why the scenario did not compile.
    pub reason: String,
}

/// The canonical facts document for one card's work-package scenario contract.
#[derive(Clone, Debug, Serialize)]
pub struct ScenarioContractFacts {
    /// Always [`KIND`].
    pub kind: String,
    /// Always [`SPEC_NAME`].
    pub spec_name: String,
    /// The pinned work-package spec digest (story, feature and DoR).
    pub spec_sha256: String,
    /// The story clauses' digest.
    pub story_sha256: String,
    /// The authored feature text's digest.
    pub feature_sha256: String,
    /// The canonical INVEST DoR digest.
    pub dor_sha256: String,
    /// The compiled contract list's digest.
    pub contract_sha256: String,
    /// The embedded `Conveyor.Contract` model digest.
    pub model_sha256: String,
    /// The compiled scenarios, in authored order.
    pub scenarios: Vec<ScenarioContractScenario>,
    /// The unbound scenarios, in authored order.
    pub gaps: Vec<ScenarioContractGap>,
}

/// The derived facts, their canonical text, and the source the prover must check.
#[derive(Clone, Debug)]
pub struct DerivedCardFacts {
    /// Canonical JSON of the derived facts.
    pub facts_canonical: String,
    /// The derived facts as a JSON value (what the renderer reads).
    pub facts: Value,
    /// The specification name the certificate records.
    pub spec_name: String,
    /// The pinned work-package spec digest the certificate records.
    pub spec_sha256: String,
    /// The theorem the rendered source closes.
    pub theorem: &'static str,
    /// The rendered Lean source for these facts.
    pub lean_source: String,
}

/// Derive the scenario-contract facts for one card from its stored work-package spec.
///
/// The facts are the engine's, never the caller's: the story, feature and DoR are read from
/// `work_package_spec`, the feature is parsed by the domain parser and compiled by the #2649
/// compiler, and every digest is computed here.
pub async fn derive_card_facts(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<DerivedCardFacts, ActionError> {
    let record = store::work_package_spec::get_tx(&mut *conn, tenant, card_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, %card_id, "proof: read the work-package spec");
            ActionError::internal()
        })?
        .ok_or_else(|| {
            ActionError::new(
                422,
                "work_package_spec_missing",
                format!("card {card_id} has no work-package spec to certify"),
            )
        })?;
    let input = WorkPackageSpecIn {
        story_persona: record.story_persona.clone(),
        story_action: record.story_action.clone(),
        story_benefit: record.story_benefit.clone(),
        feature: record.feature.clone(),
        dor: record.dor.clone(),
    };
    let scenarios = work_package_spec::validate(&input).map_err(|error| {
        ActionError::new(
            422,
            "work_package_scenarios_missing",
            format!("card {card_id}'s stored spec does not validate: {error}"),
        )
    })?;

    let story_digest = work_package_spec::story_sha256(
        &record.story_persona,
        &record.story_action,
        &record.story_benefit,
    );
    let feature_digest = work_package_spec::feature_sha256(&record.feature);
    let dor_digest = work_package_spec::dor_sha256(&record.dor);
    let pinned = work_package_spec::spec_sha256(
        &record.story_persona,
        &record.story_action,
        &record.story_benefit,
        &record.feature,
        &record.dor,
    );

    let bindings = Bindings::from_embedded().map_err(|error| {
        tracing::error!(%error, "proof: load the embedded scenario bindings");
        ActionError::internal()
    })?;
    let title = feature_title(&record.feature);
    let compilation = compile_work_package_scenarios(
        &WorkPackageInput {
            service: Some("work-package"),
            feature: title.as_str(),
            scenarios: &scenarios,
            source: None,
            verification: None,
        },
        &bindings,
    )
    .map_err(|error| {
        tracing::error!(%error, %card_id, "proof: compile the work-package scenario contract");
        ActionError::internal()
    })?;
    let contract_value = serde_json::to_value(&compilation.contracts).map_err(|error| {
        tracing::error!(%error, "proof: serialise the compiled contracts");
        ActionError::internal()
    })?;
    let contract_digest = content_hash(&contract_value);

    let facts = ScenarioContractFacts {
        kind: KIND.to_owned(),
        spec_name: SPEC_NAME.to_owned(),
        spec_sha256: pinned.clone(),
        story_sha256: story_digest,
        feature_sha256: feature_digest,
        dor_sha256: dor_digest,
        contract_sha256: contract_digest,
        model_sha256: render::model_sha256_for_kind(KIND),
        scenarios: compilation.contracts.iter().map(scenario_facts).collect(),
        gaps: compilation
            .gaps
            .iter()
            .map(|gap| ScenarioContractGap {
                verify: gap.verify.clone(),
                scenario: gap.scenario.clone(),
                reason: gap.reason.clone(),
            })
            .collect(),
    };
    let facts_canonical = serde_json::to_string(&facts).map_err(|error| {
        tracing::error!(%error, "proof: serialise the scenario-contract facts");
        ActionError::internal()
    })?;
    let facts_value = serde_json::to_value(&facts).map_err(|error| {
        tracing::error!(%error, "proof: project the scenario-contract facts");
        ActionError::internal()
    })?;
    let lean_source = render::render(&facts_value, THEOREM).map_err(super::render_failure)?;
    Ok(DerivedCardFacts {
        facts_canonical,
        facts: facts_value,
        spec_name: SPEC_NAME.to_owned(),
        spec_sha256: pinned,
        theorem: THEOREM,
        lean_source,
    })
}

fn scenario_facts(contract: &conveyor_spec_ir::WorkPackageContract) -> ScenarioContractScenario {
    let clause = |clause: &conveyor_spec_ir::Clause| ScenarioContractClause {
        kind: clause.kind.clone(),
        name: clause.name.clone(),
        args: clause.args.clone(),
    };
    ScenarioContractScenario {
        key: contract.key.clone(),
        verify: contract.verify.clone(),
        lean_ident: contract.lean_ident.clone(),
        scenario: contract.contract.scenario.clone(),
        action: contract.contract.action.clone(),
        given: contract.contract.given.iter().map(clause).collect(),
        then_clauses: contract.contract.then.iter().map(clause).collect(),
    }
}

/// The authored `Feature:` title. Title extraction only; the Gherkin itself is parsed by the
/// domain crate's `parse_feature`.
fn feature_title(feature: &str) -> String {
    feature
        .lines()
        .find_map(|line| line.trim().strip_prefix("Feature:"))
        .map(str::trim)
        .filter(|title| !title.is_empty())
        .unwrap_or("the work package's feature")
        .to_owned()
}
