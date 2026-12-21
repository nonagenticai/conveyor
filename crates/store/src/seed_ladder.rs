//! `seed/decision-policies.json` — the platform's default §7.3 decision policies and option
//! sets (SPEC_V2 §7.2–§7.3).
//!
//! Every freshly seeded tenant receives the seven §7.3 mandatory cases (request
//! classification, project type, job/capability routing, coach triage/remedy, severity, gate
//! pre-check and kata candidate selection): one library option set per policy, published, and
//! one `decision_policy` row per kind, plus the tenant's default `laya_inference_config`. The
//! document is an image input (`include_str!`), so changing a seeded default is a repository
//! change, never a runtime edit.
//!
//! **Idempotent, precisely.** Each option set, policy and laya config is looked up by its
//! natural key before it is inserted: a second seed run inserts nothing and rewrites nothing.

use conveyor_domain::TenantId;
use serde::Deserialize;
use serde_json::Value;
use sqlx::{PgConnection, PgPool};

use crate::ladder::{
    LadderStoreError, NewLayaConfig, NewOptionEntry, NewOptionSet, NewPolicy,
    insert_laya_config_tx, insert_option_set_tx, insert_policy_tx, publish_option_set_tx,
};
use crate::scope::begin_scoped;
use crate::seed::SeedError;

/// The checked-in default decision-policy document.
pub const DECISION_POLICIES_EXPORT: &str = include_str!("../../../seed/decision-policies.json");

/// The document's top level.
#[derive(Debug, Deserialize)]
pub struct DecisionPoliciesExport {
    /// The document format; only `1` is accepted.
    pub version: u32,
    /// The tenant's default laya inference config.
    pub laya_config: LayaConfigSeed,
    /// The seven §7.3 cases.
    pub cases: Vec<CaseSeed>,
}

/// The default laya inference config.
#[derive(Debug, Deserialize)]
pub struct LayaConfigSeed {
    /// The model reference (`jev-latest`).
    pub model_ref: String,
    /// The request parameters.
    #[serde(default)]
    pub params: Value,
    /// The request timeout in milliseconds.
    pub timeout_ms: i32,
}

/// One §7.3 case (the coach case carries the triage and remedy policies).
#[derive(Debug, Deserialize)]
pub struct CaseSeed {
    /// The case's readable name.
    #[allow(dead_code)]
    pub case: String,
    /// The policies that make up the case.
    pub policies: Vec<PolicySeed>,
}

/// One policy row plus its authored option set.
#[derive(Debug, Deserialize)]
pub struct PolicySeed {
    /// The case kind.
    pub kind: String,
    /// The gate, when the policy is gate-specific.
    #[serde(default)]
    pub gate: Option<String>,
    /// The acceptance threshold in 0–1.
    pub threshold: f64,
    /// `closed | open`.
    pub fail_policy: String,
    /// `handover | block | annotate`.
    pub action: String,
    /// Free-form metadata.
    #[serde(default)]
    pub meta: Value,
    /// The authored options laya chooses over.
    pub options: Vec<OptionSeed>,
}

/// One authored option.
#[derive(Debug, Deserialize)]
pub struct OptionSeed {
    /// The option key the answer must equal.
    pub key: String,
    /// The human label.
    pub label: String,
    /// The wire description.
    #[serde(default)]
    pub criteria: String,
}

/// Parse the embedded decision-policy document.
pub fn decision_policies_export() -> Result<DecisionPoliciesExport, SeedError> {
    let export: DecisionPoliciesExport = serde_json::from_str(DECISION_POLICIES_EXPORT)
        .map_err(|error| SeedError::DecisionPolicies(error.to_string()))?;
    if export.version != 1 {
        return Err(SeedError::DecisionPolicies(format!(
            "unsupported version {}",
            export.version
        )));
    }
    Ok(export)
}

/// Seed the default §7.3 decision policies and option sets for one tenant, inside the caller's
/// tenant-scoped transaction. Returns the number of policy rows created (zero on a re-run).
pub async fn seed_decision_policies_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<usize, SeedError> {
    let export = decision_policies_export()?;
    let mut created = 0usize;

    let has_laya: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM laya_inference_config WHERE tenant_id = $1)",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *conn)
    .await?;
    if !has_laya {
        insert_laya_config_tx(
            &mut *conn,
            tenant,
            &NewLayaConfig {
                model_ref: export.laya_config.model_ref.clone(),
                params: export.laya_config.params.clone(),
                timeout_ms: export.laya_config.timeout_ms,
            },
        )
        .await
        .map_err(ladder_seed_error)?;
    }

    for case in &export.cases {
        for policy in &case.policies {
            let kind = policy.kind.trim();
            let gate = policy
                .gate
                .as_deref()
                .map(str::trim)
                .filter(|gate| !gate.is_empty());
            let set_exists: bool = sqlx::query_scalar(
                "SELECT EXISTS (
                    SELECT 1 FROM decision_option_set
                     WHERE tenant_id = $1 AND kind = $2
                       AND gate IS NOT DISTINCT FROM $3::text
                       AND origin = 'library'
                 )",
            )
            .bind(tenant.as_uuid())
            .bind(kind)
            .bind(gate)
            .fetch_one(&mut *conn)
            .await?;
            if !set_exists {
                let entries: Vec<NewOptionEntry> = policy
                    .options
                    .iter()
                    .enumerate()
                    .map(|(index, option)| NewOptionEntry {
                        key: option.key.trim().to_owned(),
                        label: option.label.trim().to_owned(),
                        criteria: if option.criteria.trim().is_empty() {
                            option.label.trim().to_owned()
                        } else {
                            option.criteria.trim().to_owned()
                        },
                        position: i32::try_from(index + 1).unwrap_or(1),
                    })
                    .collect();
                let (set, _entries) = insert_option_set_tx(
                    &mut *conn,
                    tenant,
                    &NewOptionSet {
                        kind: kind.to_owned(),
                        gate: gate.map(str::to_owned),
                        origin: "library".to_owned(),
                        entries,
                    },
                )
                .await
                .map_err(ladder_seed_error)?;
                publish_option_set_tx(&mut *conn, tenant, set.id, None)
                    .await
                    .map_err(ladder_seed_error)?;
            }

            let policy_exists: bool = sqlx::query_scalar(
                "SELECT EXISTS (
                    SELECT 1 FROM decision_policy
                     WHERE tenant_id = $1 AND kind = $2
                       AND gate IS NOT DISTINCT FROM $3::text
                 )",
            )
            .bind(tenant.as_uuid())
            .bind(kind)
            .bind(gate)
            .fetch_one(&mut *conn)
            .await?;
            if !policy_exists {
                let meta = if policy.meta.is_null() {
                    serde_json::json!({})
                } else {
                    policy.meta.clone()
                };
                insert_policy_tx(
                    &mut *conn,
                    tenant,
                    &NewPolicy {
                        kind: kind.to_owned(),
                        gate: gate.map(str::to_owned),
                        threshold: Some(policy.threshold),
                        fail_policy: policy.fail_policy.trim().to_owned(),
                        action: policy.action.trim().to_owned(),
                        meta,
                        fire_when: None,
                    },
                )
                .await
                .map_err(ladder_seed_error)?;
                created += 1;
            }
        }
    }
    Ok(created)
}

fn ladder_seed_error(error: LadderStoreError) -> SeedError {
    SeedError::DecisionPolicies(error.to_string())
}

/// Apply the default decision policies to one tenant or every active tenant.
pub async fn seed_decision_policies(
    pool: &PgPool,
    tenant_slug: Option<&str>,
) -> Result<Vec<(String, usize)>, SeedError> {
    let targets = crate::seed_programme::targets(pool, tenant_slug).await?;
    let mut results = Vec::with_capacity(targets.len());
    for (tenant_id, slug) in targets {
        let tenant = TenantId::from_uuid(tenant_id)?;
        let mut tx = begin_scoped(pool, tenant).await?;
        let created = seed_decision_policies_tx(&mut tx, tenant).await?;
        tx.commit().await?;
        results.push((slug, created));
    }
    Ok(results)
}
