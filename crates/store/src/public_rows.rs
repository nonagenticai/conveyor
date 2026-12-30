//! What a public surface may describe (#4599), and whether the rows a built public view shows are
//! still public (#4600).
//!
//! [`scope_tx`] is the one rule for the text of cards and of customer work. The snapshot asks it
//! directly; every public reader in [`crate::document`] asks it through
//! [`withheld_documents_tx`], and so does [`check_tx`]. A new public surface reads through one of
//! these, never the tables.
//!
//! The public design view is built once and served for minutes. [`check_tx`] is the cheap read
//! that runs between builds: it takes the rows the view shows and answers whether any of them
//! stopped being public, and the tenant's newest `event.seq`, which tells the caller that
//! something changed.
//!
//! Its predicates follow the ones the view is built with (`crate::snapshot::snapshot_tx` and the
//! outputs index): a published, active document inside the portfolio; an active attachment of a
//! published parent; a project bound to a programme or in flight, and not marked as a test row; a
//! card of a shown project whose publication facts are unchanged. A row that merely changed is
//! not withdrawn: the next rebuild shows the change. That includes one case the view's own rule
//! would leave out, a project outside a programme that lost its last board.

use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Utc};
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

/// The rows one built view shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PublicRows {
    /// Published documents with the publication instant the view saw. An unpublish followed by a
    /// publish stamps a new instant, so a republished document counts as withdrawn from the view
    /// that showed its earlier content.
    pub documents: Vec<(Uuid, DateTime<Utc>)>,
    /// Attachments of published documents.
    pub attachments: Vec<Uuid>,
    /// Every project the snapshot shows.
    pub projects: Vec<Uuid>,
    /// Those of `projects` whose work the snapshot describes: all but the customer projects.
    pub described_projects: Vec<Uuid>,
    /// Every programme-bound project the outputs index draws from. It is not a subset of
    /// `projects`: the snapshot leaves test rows out and the index does not.
    pub programme_projects: Vec<Uuid>,
    /// Every card whose text the snapshot carries.
    pub cards: Vec<ShownCard>,
}

/// The facts that decide whether a card's text is public, as they were before the view was read:
/// its type, whether its board's project is in a programme, and the two cards whose text it may
/// repeat (#4599). A change in one of them withdraws the card, whatever the rule makes of it.
#[derive(Clone, Debug, PartialEq, Eq, sqlx::FromRow)]
pub struct ShownCard {
    /// The card.
    pub id: Uuid,
    /// The code of its type.
    pub type_code: String,
    /// Whether its board's project is in a programme.
    pub in_programme: bool,
    /// Its parent card.
    pub parent_id: Option<Uuid>,
    /// The card a coach card is named after, as `meta` names it.
    pub interrupted_id: Option<String>,
}

/// What [`check_tx`] found.
#[derive(Clone, Copy, Debug, PartialEq, Eq, sqlx::FromRow)]
pub struct PublicCheck {
    /// How many of the given rows are no longer public.
    pub withdrawn: i64,
    /// The tenant's newest `event.seq`, 0 when it has none.
    pub newest_event: i64,
    /// How many of the tenant's events have one of the last [`EVENT_WINDOW`] numbers up to it.
    pub recent_events: i64,
}

/// `event.seq` is taken when the event is written and visible when its transaction commits, so a
/// slow transaction can add an event below the newest one. It changes the count over this many
/// numbers. An event that commits later than that is missed.
const EVENT_WINDOW: i64 = 10_000;

impl PublicCheck {
    /// Two equal markers mean that no event became visible in between, within the window.
    pub fn marker(&self) -> (i64, i64) {
        (self.newest_event, self.recent_events)
    }
}

/// The publication facts of every card of the tenant. Read them BEFORE the view's own rows: a
/// card that changes in between then differs from its facts and counts as withdrawn.
pub async fn card_facts_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<ShownCard>, sqlx::Error> {
    sqlx::query_as(
        "SELECT c.id, t.code AS type_code, p.programme_id IS NOT NULL AS in_programme,
                c.parent_card_id AS parent_id, c.meta ->> 'interrupted_card_id' AS interrupted_id
           FROM card c
           JOIN card_type t ON t.id = c.card_type_id AND t.tenant_id = c.tenant_id
           JOIN board b ON b.id = c.board_id AND b.tenant_id = c.tenant_id
           JOIN project p ON p.id = b.project_id AND p.tenant_id = b.tenant_id
          WHERE c.tenant_id = $1",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await
}

/// Count the rows of `shown` that are no longer public; a row can count twice. The caller's
/// transaction is scoped to `tenant`.
pub async fn check_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    shown: &PublicRows,
) -> Result<PublicCheck, sqlx::Error> {
    let (documents, published): (Vec<Uuid>, Vec<DateTime<Utc>>) =
        shown.documents.iter().copied().unzip();
    let cards = &shown.cards;
    let mut check: PublicCheck = sqlx::query_as(
        "SELECT
           (SELECT count(*) FROM unnest($2::uuid[], $3::timestamptz[]) AS shown(id, published_at)
             WHERE NOT EXISTS (
                   SELECT 1 FROM document d
                    WHERE d.tenant_id = $1 AND d.id = shown.id AND d.status = 'active'
                      AND d.published_at = shown.published_at
                      AND (d.project_id IS NULL OR d.project_id = ANY($5::uuid[] || $6::uuid[]))))
         + (SELECT count(*) FROM unnest($4::uuid[]) AS shown(id)
             WHERE NOT EXISTS (
                   SELECT 1 FROM document a
                     JOIN document p ON p.id = a.parent_document_id AND p.tenant_id = a.tenant_id
                    WHERE a.tenant_id = $1 AND a.id = shown.id AND a.status = 'active'
                      AND p.status = 'active' AND p.published_at IS NOT NULL
                      AND (a.project_id IS NULL OR a.project_id = ANY($5::uuid[] || $6::uuid[]))))
         + (SELECT count(*) FROM unnest($5::uuid[]) AS shown(id)
             WHERE NOT EXISTS (
                   SELECT 1 FROM project p
                    WHERE p.tenant_id = $1 AND p.id = shown.id
                      AND (p.programme_id IS NOT NULL OR p.status IN ('active', 'paused'))
                      AND (p.meta -> 'test_row') IS DISTINCT FROM 'true'::jsonb))
         + (SELECT count(*) FROM unnest($6::uuid[]) AS shown(id)
             WHERE NOT EXISTS (
                   SELECT 1 FROM project p
                    WHERE p.tenant_id = $1 AND p.id = shown.id AND p.programme_id IS NOT NULL))
         + (SELECT count(*)
              FROM unnest($7::uuid[], $8::text[], $9::boolean[], $10::uuid[], $11::text[])
                   AS shown(id, type_code, in_programme, parent_id, interrupted_id)
             WHERE NOT EXISTS (
                   SELECT 1 FROM card c
                     JOIN card_type t ON t.id = c.card_type_id AND t.tenant_id = c.tenant_id
                     JOIN board b ON b.id = c.board_id AND b.tenant_id = c.tenant_id
                     JOIN project p ON p.id = b.project_id AND p.tenant_id = b.tenant_id
                    WHERE c.tenant_id = $1 AND c.id = shown.id
                      AND p.id = ANY($5::uuid[])
                      AND t.code = shown.type_code
                      AND (p.programme_id IS NOT NULL) = shown.in_programme
                      AND c.parent_card_id IS NOT DISTINCT FROM shown.parent_id
                      AND c.meta ->> 'interrupted_card_id'
                          IS NOT DISTINCT FROM shown.interrupted_id)) AS withdrawn,
           newest.seq AS newest_event,
           (SELECT count(*) FROM event
             WHERE tenant_id = $1 AND seq > newest.seq - $12 AND seq <= newest.seq)
               AS recent_events
      FROM (SELECT COALESCE(max(seq), 0) AS seq FROM event WHERE tenant_id = $1) AS newest",
    )
    .bind(tenant.as_uuid())
    .bind(documents)
    .bind(published)
    .bind(&shown.attachments)
    .bind(&shown.projects)
    .bind(&shown.programme_projects)
    .bind(cards.iter().map(|card| card.id).collect::<Vec<_>>())
    .bind(
        cards
            .iter()
            .map(|card| card.type_code.as_str())
            .collect::<Vec<_>>(),
    )
    .bind(
        cards
            .iter()
            .map(|card| card.in_programme)
            .collect::<Vec<_>>(),
    )
    .bind(cards.iter().map(|card| card.parent_id).collect::<Vec<_>>())
    .bind(
        cards
            .iter()
            .map(|card| card.interrupted_id.as_deref())
            .collect::<Vec<_>>(),
    )
    .bind(EVENT_WINDOW)
    .fetch_one(&mut *conn)
    .await?;
    if *shown == PublicRows::default() {
        return Ok(check);
    }
    // What the view describes and the rule withholds now: a project that became customer work, a
    // card whose text stopped being public, a document of either.
    let scope = scope_tx(&mut *conn, tenant).await?;
    let documents: Vec<Uuid> = shown
        .documents
        .iter()
        .map(|(id, _)| *id)
        .chain(shown.attachments.iter().copied())
        .collect();
    let withheld = shown
        .described_projects
        .iter()
        .filter(|id| scope.is_customer_project(**id))
        .count()
        + cards
            .iter()
            .filter(|card| !scope.describes_card(card.id))
            .count()
        + withheld_documents_tx(&mut *conn, tenant, &documents)
            .await?
            .len();
    check.withdrawn += i64::try_from(withheld).unwrap_or(i64::MAX);
    Ok(check)
}
