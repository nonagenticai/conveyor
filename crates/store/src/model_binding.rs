//! C-U6 — the read queries behind the programme model binding-completeness report
//! (`models.traceability`, conveyor#3164).
//!
//! Every function here is a `SELECT` scoped to the caller's tenant and writes nothing. The
//! report compares the active business-catalogue `capability` rows, the active `value_stream`
//! rows, and the programme's campaigns, benefit profiles and strategy sets with the `trace_link`
//! rows that bind them to the published model's elements. Missing bindings are returned as rows;
//! nothing is invented or backfilled.

use conveyor_domain::TenantId;
use sqlx::PgConnection;
use uuid::Uuid;

/// One catalogue row the binding check expects to be bound to a model element.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct BindingRow {
    /// The row id.
    pub id: Uuid,
    /// The row's stable key or code (`C-01`, `vs-01`, `B1`, …).
    pub key: String,
    /// The display label or name.
    pub label: String,
}

/// One `trace_link` row touching a model element of the model under check.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct BindingLinkRow {
    /// Start end type.
    pub from_type: String,
    /// Start end id.
    pub from_id: Uuid,
    /// End type.
    pub to_type: String,
    /// End id.
    pub to_id: Uuid,
    /// Edge kind.
    pub kind: String,
}

/// Every active capability row of the business catalogue (`meta.catalogue_id = 'business'`, the
/// C-01..C-24 rows) in the caller's tenant, ordered by code then id. The `capability` table also
/// holds agent capabilities such as `ops.triage`; the programme model does not describe those, so
/// they are not expected to have a model element. `capability_portfolio` applies the same filter.
pub async fn active_capabilities_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<BindingRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, code AS key, label
           FROM capability
          WHERE tenant_id = $1 AND status = 'active'
            AND meta->>'catalogue_id' = 'business'
          ORDER BY code, id",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await
}

/// Every active SAFe value-stream row in the caller's tenant (in `portfolio_id` when given),
/// excluding the auto-created `default` placeholder stream. Ordered by key then id.
pub async fn active_value_streams_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    portfolio_id: Option<Uuid>,
) -> Result<Vec<BindingRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, key, name AS label
           FROM value_stream
          WHERE tenant_id = $1 AND status = 'active'
            AND NOT (key = 'default' AND name = 'Default value stream')
            AND ($2::uuid IS NULL OR portfolio_id = $2)
          ORDER BY key, id",
    )
    .bind(tenant.as_uuid())
    .bind(portfolio_id)
    .fetch_all(&mut *conn)
    .await
}

/// The model's own programme anchor (`model.programme_id`, C-U4 migration 0281), when set.
pub async fn model_programme_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    model_id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    let row: Option<Option<Uuid>> =
        sqlx::query_scalar("SELECT programme_id FROM model WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(model_id)
            .fetch_optional(&mut *conn)
            .await?;
    Ok(row.flatten())
}

/// Whether the programme exists in the caller's tenant.
pub async fn programme_exists_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    programme_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM programme WHERE tenant_id = $1 AND id = $2)")
        .bind(tenant.as_uuid())
        .bind(programme_id)
        .fetch_one(&mut *conn)
        .await
}

/// The programme's portfolio anchor in the caller's tenant, when the programme exists.
pub async fn programme_portfolio_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    programme_id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar("SELECT portfolio_id FROM programme WHERE tenant_id = $1 AND id = $2")
        .bind(tenant.as_uuid())
        .bind(programme_id)
        .fetch_optional(&mut *conn)
        .await
}

/// Every campaign anchored to the programme, ordered by id.
pub async fn programme_campaigns_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    programme_id: Uuid,
) -> Result<Vec<BindingRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, id::text AS key, name AS label
           FROM campaign
          WHERE tenant_id = $1 AND programme_id = $2
          ORDER BY id",
    )
    .bind(tenant.as_uuid())
    .bind(programme_id)
    .fetch_all(&mut *conn)
    .await
}

/// Every benefit profile in the programme, ordered by reference then id.
pub async fn programme_benefits_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    programme_id: Uuid,
) -> Result<Vec<BindingRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, reference AS key, description AS label
           FROM benefit_profile
          WHERE tenant_id = $1 AND programme_id = $2
          ORDER BY reference, id",
    )
    .bind(tenant.as_uuid())
    .bind(programme_id)
    .fetch_all(&mut *conn)
    .await
}

/// Every strategy set anchored to the programme, ordered by id.
pub async fn programme_strategy_sets_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    programme_id: Uuid,
) -> Result<Vec<BindingRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, subject AS key, title AS label
           FROM strategy_set
          WHERE tenant_id = $1 AND programme_id = $2
          ORDER BY id",
    )
    .bind(tenant.as_uuid())
    .bind(programme_id)
    .fetch_all(&mut *conn)
    .await
}

/// Every `trace_link` row touching a model element of this model, for the three binding kinds
/// (`traces`, `realises`, `derives`). A link whose model end is `to` covers capability/stream
/// rows and campaigns/strategy sets pointing into the model; a link whose model end is `from`
/// covers outcome elements pointing at a benefit profile and the reverse `traces` direction.
pub async fn links_for_model_elements_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    element_ids: &[Uuid],
) -> Result<Vec<BindingLinkRow>, sqlx::Error> {
    if element_ids.is_empty() {
        return Ok(Vec::new());
    }
    sqlx::query_as(
        "SELECT from_type, from_id, to_type, to_id, kind
           FROM trace_link
          WHERE tenant_id = $1
            AND kind IN ('traces', 'realises', 'derives')
            AND ((to_type = 'model_element' AND to_id = ANY($2))
              OR (from_type = 'model_element' AND from_id = ANY($2)))
          ORDER BY id",
    )
    .bind(tenant.as_uuid())
    .bind(element_ids)
    .fetch_all(&mut *conn)
    .await
}
