//! C-U5 — the read queries behind `benefits.trace` (conveyor#3160).
//!
//! Every function here is a `SELECT` scoped to the caller's tenant: the action writes
//! nothing, stores no count and never rewrites or backfills a `benefit_link` text column.
//! The reads are:
//!
//! - the benefit profile's programme anchor (`benefit_anchor_tx`), so a foreign-tenant id is
//!   a not-found rather than a row;
//! - the `trace_link` edges from a published `outcome` model element to the benefit profile
//!   (`outcome_element_ids_tx`), read in the `model_element → benefit_profile` `realises`
//!   direction that C-U2 admits;
//! - the benefit's `benefit_link` text references (`benefit_links_for_benefit_tx`);
//! - the tenant `capability` rows that match a `capability_ref` code
//!   (`capabilities_by_code_tx`) and the `model_element` rows a `strategic_objective` or
//!   `operational_outcome` reference can name (`model_elements_for_refs_tx`), resolved at read
//!   time — never stored;
//! - the campaigns whose `campaign → model_element` `realises` edge points at a
//!   course-of-action element on the path (`campaign_ids_realising_tx`); their derived lead
//!   counts and strategy-set joins come from [`crate::campaign::get_campaign_join_tx`].

use conveyor_domain::TenantId;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

/// The programme anchor of a benefit profile visible in the caller's tenant.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct BenefitAnchorRow {
    /// `benefit_profile.id`.
    pub id: Uuid,
    /// `benefit_profile.programme_id`.
    pub programme_id: Uuid,
}

/// Read the programme anchor of one benefit profile in the caller's tenant.
pub async fn benefit_anchor_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    benefit_profile_id: Uuid,
) -> Result<Option<BenefitAnchorRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, programme_id
           FROM benefit_profile
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(benefit_profile_id)
    .fetch_optional(&mut *conn)
    .await
}

/// The outcome elements a benefit profile is traced to: `trace_link` rows from
/// `model_element` to `benefit_profile` of kind `realises` whose start element is a
/// published `outcome` element in the caller's tenant, ordered by element id.
pub async fn outcome_element_ids_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    benefit_profile_id: Uuid,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT tl.from_id
           FROM trace_link tl
           JOIN model_element e
             ON e.tenant_id = tl.tenant_id AND e.id = tl.from_id
          WHERE tl.tenant_id = $1
            AND tl.from_type = 'model_element'
            AND tl.to_type = 'benefit_profile'
            AND tl.to_id = $2
            AND tl.kind = 'realises'
            AND e.kind = 'outcome'
          ORDER BY tl.from_id",
    )
    .bind(tenant.as_uuid())
    .bind(benefit_profile_id)
    .fetch_all(&mut *conn)
    .await
}

/// One `benefit_link` row's three resolved-at-read text references.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct BenefitLinkRefRow {
    /// `benefit_link.id`.
    pub id: Uuid,
    /// The capability text reference (`capability_ref`).
    pub capability_ref: String,
    /// The operational outcome text reference (`operational_outcome`).
    pub operational_outcome: String,
    /// The strategic objective text reference (`strategic_objective`).
    pub strategic_objective: String,
}

/// The benefit's own `benefit_link` rows, in stable creation order.
pub async fn benefit_links_for_benefit_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    benefit_id: Uuid,
) -> Result<Vec<BenefitLinkRefRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, capability_ref, operational_outcome, strategic_objective
           FROM benefit_link
          WHERE tenant_id = $1 AND benefit_id = $2
          ORDER BY created_at, id",
    )
    .bind(tenant.as_uuid())
    .bind(benefit_id)
    .fetch_all(&mut *conn)
    .await
}

/// One tenant `capability` row matched by a `capability_ref` code.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct CapabilityCodeRow {
    /// `capability.id`.
    pub id: Uuid,
    /// `capability.code` (for example `C-21`).
    pub code: String,
    /// `capability.label`.
    pub label: String,
}

/// The tenant capability rows whose `code` equals `code` under trimmed, case-insensitive
/// comparison. More than one row is returned only if the table holds a case-variant code; the
/// caller then treats the reference as unresolved rather than guessing.
pub async fn capabilities_by_code_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    code: &str,
) -> Result<Vec<CapabilityCodeRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, code, label
           FROM capability
          WHERE tenant_id = $1
            AND lower(btrim(code)) = lower(btrim($2))
          ORDER BY id",
    )
    .bind(tenant.as_uuid())
    .bind(code)
    .fetch_all(&mut *conn)
    .await
}

/// One `model_element` row a `strategic_objective` / `operational_outcome` text reference can
/// resolve to.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ElementRefRow {
    /// `model_element.id`.
    pub id: Uuid,
    /// `model_element.model_id`.
    pub model_id: Uuid,
    /// `model_element.kind` (for example `goal` or `outcome`).
    pub kind: String,
    /// `model_element.name`.
    pub name: String,
    /// `model_element.meta` (read whole: `key` and `id` live there).
    pub meta: Value,
}

/// The `model_element` rows a text reference can name. With `model_scope` the read is limited
/// to those models (the models of the benefit's linked outcome elements); without it the read
/// covers every model in the caller's tenant. Ordered by id so two reads agree.
pub async fn model_elements_for_refs_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    model_scope: Option<&[Uuid]>,
) -> Result<Vec<ElementRefRow>, sqlx::Error> {
    match model_scope {
        Some(scope) => {
            sqlx::query_as(
                "SELECT id, model_id, kind, name, meta
                   FROM model_element
                  WHERE tenant_id = $1 AND model_id = ANY($2)
                  ORDER BY id",
            )
            .bind(tenant.as_uuid())
            .bind(scope)
            .fetch_all(&mut *conn)
            .await
        }
        None => {
            sqlx::query_as(
                "SELECT id, model_id, kind, name, meta
                   FROM model_element
                  WHERE tenant_id = $1
                  ORDER BY id",
            )
            .bind(tenant.as_uuid())
            .fetch_all(&mut *conn)
            .await
        }
    }
}

/// The campaigns that realise one of the given model elements: `trace_link` rows from
/// `campaign` to `model_element` of kind `realises` that point at one of `element_ids`, with
/// the campaign row present in the caller's tenant. Ordered by campaign id.
pub async fn campaign_ids_realising_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    element_ids: &[Uuid],
) -> Result<Vec<Uuid>, sqlx::Error> {
    if element_ids.is_empty() {
        return Ok(Vec::new());
    }
    sqlx::query_scalar(
        "SELECT DISTINCT tl.from_id
           FROM trace_link tl
           JOIN campaign c
             ON c.tenant_id = tl.tenant_id AND c.id = tl.from_id
          WHERE tl.tenant_id = $1
            AND tl.from_type = 'campaign'
            AND tl.to_type = 'model_element'
            AND tl.kind = 'realises'
            AND tl.to_id = ANY($2)
          ORDER BY tl.from_id",
    )
    .bind(tenant.as_uuid())
    .bind(element_ids)
    .fetch_all(&mut *conn)
    .await
}
