//! What a public surface may describe (#4599).
//!
//! [`scope_tx`] is the one rule for the text of cards and of customer work. The snapshot asks it
//! directly; every public reader in [`crate::document`] asks it through
//! [`withheld_documents_tx`]. A new public surface reads through one of these, never the tables.

use std::collections::{HashMap, HashSet};

use conveyor_domain::TenantId;
use sqlx::PgConnection;
use uuid::Uuid;

/// The card types whose text a public surface may carry (#4599).
///
/// The list is a file because the stored-pack check reads the same one; there is no second copy.
/// It is an allow-list: a type that is not named here is private, including one a tenant or a
/// later seed adds. Add a type only after reviewing what people write in its title. Types whose
/// title names a person, a customer or a conversation do not belong here.
pub(crate) const PUBLIC_CARD_TYPES: &str = include_str!("public_card_types.txt");

/// Whether `name` is a line of an allow-list file; `#` starts a comment line.
pub(crate) fn listed(list: &str, name: &str) -> bool {
    !name.starts_with('#') && !name.is_empty() && list.lines().any(|line| line == name)
}

/// The cards a public surface may describe, and the projects whose work it may not.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PublicScope {
    cards: HashSet<Uuid>,
    customer_projects: HashSet<Uuid>,
}

impl PublicScope {
    /// Whether the card's text, and the text of what hangs from it, is public.
    pub fn describes_card(&self, id: Uuid) -> bool {
        self.cards.contains(&id)
    }

    /// Whether the project is a standalone one the record ties to a customer. Its row is public;
    /// the work on it is not.
    pub fn is_customer_project(&self, id: Uuid) -> bool {
        self.customer_projects.contains(&id)
    }
}

/// What [`scope_tx`] reads of a card.
#[derive(sqlx::FromRow)]
struct ScopeCard {
    id: Uuid,
    type_code: String,
    parent_id: Option<Uuid>,
    interrupted_id: Option<String>,
    project_id: Uuid,
    project_key: String,
    project_status: String,
    in_programme: bool,
    is_test: bool,
}

/// Decide what the tenant's public surfaces may describe.
///
/// A standalone project is public (owner decision 2026-11-21), except for the work on one that
/// the record ties to a customer: a CRM project, a sales pipeline, a customer contract (one with
/// no party on file counts), a CRM or lead card, or a child of such a project. `lead.capture` makes
/// a standalone project of its own, so one lead makes that whole project private.
///
/// A card is described only when its type is in [`PUBLIC_CARD_TYPES`] and its project is in the
/// public portfolio and is not customer work. Two references carry a title across cards, so they
/// are followed too: a coach card is named after the card it interrupted, and a child card is
/// authored under its parent. A coach card that names no described card is withheld: nothing here
/// can tell what its title repeats.
pub async fn scope_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<PublicScope, sqlx::Error> {
    let customer_projects: Vec<Uuid> = sqlx::query_scalar(
        "WITH RECURSIVE customer AS (
             SELECT p.id FROM project p
              WHERE p.tenant_id = $1
                AND (p.project_type_code = 'crm'
                     OR EXISTS (SELECT 1 FROM sales_pipeline s
                                  JOIN board b ON b.id = s.board_id
                                 WHERE s.tenant_id = p.tenant_id
                                   AND p.id IN (s.project_id, b.project_id))
                     OR EXISTS (SELECT 1 FROM erp_contract k
                                  LEFT JOIN erp_party y ON y.id = k.party_id
                                 WHERE k.tenant_id = p.tenant_id AND k.project_id = p.id
                                   AND COALESCE(y.kind, 'customer') = 'customer')
                     OR EXISTS (SELECT 1 FROM board b
                                  JOIN card c ON c.board_id = b.id
                                  JOIN card_type ct ON ct.id = c.card_type_id
                                 WHERE b.tenant_id = p.tenant_id AND b.project_id = p.id
                                   AND (starts_with(ct.code, 'crm_') OR ct.code = ANY($2))))
             UNION
             SELECT p.id FROM project p JOIN customer ON p.parent_project_id = customer.id
              WHERE p.tenant_id = $1
         )
         SELECT p.id FROM project p JOIN customer ON customer.id = p.id
          WHERE p.programme_id IS NULL",
    )
    .bind(tenant.as_uuid())
    .bind(crate::lead_handover::LEAD_CARD_TYPES)
    .fetch_all(&mut *conn)
    .await?;
    let customer_projects: HashSet<Uuid> = customer_projects.into_iter().collect();
    let cards: Vec<ScopeCard> = sqlx::query_as(
        "SELECT c.id, t.code AS type_code, c.parent_card_id AS parent_id,
                c.meta ->> 'interrupted_card_id' AS interrupted_id,
                p.id AS project_id, p.key AS project_key, p.status AS project_status,
                p.programme_id IS NOT NULL AS in_programme,
                (p.meta -> 'test_row') IS NOT DISTINCT FROM 'true'::jsonb AS is_test
           FROM card c
           JOIN card_type t ON t.id = c.card_type_id AND t.tenant_id = c.tenant_id
           JOIN board b ON b.id = c.board_id AND b.tenant_id = c.tenant_id
           JOIN project p ON p.id = b.project_id AND p.tenant_id = b.tenant_id
          WHERE c.tenant_id = $1",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;

    let mut described: HashMap<Uuid, &ScopeCard> = cards
        .iter()
        .filter(|card| {
            listed(PUBLIC_CARD_TYPES, &card.type_code)
                && crate::snapshot::in_portfolio(card.in_programme, &card.project_status)
                && crate::snapshot::test_project_reason(&card.project_key, card.is_test).is_none()
                && !customer_projects.contains(&card.project_id)
        })
        .map(|card| (card.id, card))
        .collect();
    // Each pass removes at least one card, so the loop ends.
    loop {
        let hidden: Vec<Uuid> = described
            .values()
            .filter(|card| {
                let source_public = match &card.interrupted_id {
                    Some(id) => Uuid::parse_str(id).is_ok_and(|id| described.contains_key(&id)),
                    None => card.type_code != "coach",
                };
                let parent_public = card.parent_id.is_none_or(|id| described.contains_key(&id));
                !(source_public && parent_public)
            })
            .map(|card| card.id)
            .collect();
        if hidden.is_empty() {
            break;
        }
        for id in hidden {
            described.remove(&id);
        }
    }
    Ok(PublicScope {
        cards: described.into_keys().collect(),
        customer_projects,
    })
}

/// The projects and cards a document hangs from: its own and those of the one it is attached to.
#[derive(sqlx::FromRow)]
struct DocumentOwners {
    id: Uuid,
    project_id: Option<Uuid>,
    parent_project_id: Option<Uuid>,
    card_id: Option<Uuid>,
    parent_card_id: Option<Uuid>,
}

/// Which of the given documents hang from work [`scope_tx`] withholds, directly or through the
/// document they are attached to.
pub async fn withheld_documents_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    ids: &[Uuid],
) -> Result<HashSet<Uuid>, sqlx::Error> {
    let owned: Vec<DocumentOwners> = sqlx::query_as(
        "SELECT d.id, d.project_id, p.project_id AS parent_project_id,
                d.card_id, p.card_id AS parent_card_id
           FROM document d
           LEFT JOIN document p ON p.id = d.parent_document_id AND p.tenant_id = d.tenant_id
          WHERE d.tenant_id = $1 AND d.id = ANY($2)
            AND num_nonnulls(d.project_id, p.project_id, d.card_id, p.card_id) > 0",
    )
    .bind(tenant.as_uuid())
    .bind(ids)
    .fetch_all(&mut *conn)
    .await?;
    if owned.is_empty() {
        return Ok(HashSet::new());
    }
    let scope = scope_tx(&mut *conn, tenant).await?;
    let customer = |id: Option<Uuid>| id.is_some_and(|id| scope.is_customer_project(id));
    let private = |id: Option<Uuid>| id.is_some_and(|id| !scope.describes_card(id));
    Ok(owned
        .iter()
        .filter(|row| {
            customer(row.project_id)
                || customer(row.parent_project_id)
                || private(row.card_id)
                || private(row.parent_card_id)
        })
        .map(|row| row.id)
        .collect())
}
