//! Whether the rows a built public view shows are still public (#4600).
//!
//! The public design view is built once and served for minutes. [`check_tx`] is the cheap read
//! that runs between builds: it takes the rows the view shows and answers in one statement
//! whether any of them stopped being public, and the tenant's newest `event.seq`, which tells
//! the caller that something changed.
//!
//! The predicates follow the ones the view is built with (`crate::snapshot::snapshot_tx` and the
//! outputs index): a published, active document inside the portfolio; an active attachment of a
//! published parent; a project bound to a programme or in flight, and not marked as a test row; a
//! card of a shown project whose publication facts are unchanged. A row that merely changed is
//! not withdrawn: the next rebuild shows the change. That includes one case the view's own rule
//! would leave out, a project outside a programme that lost its last board.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use sqlx::PgConnection;
use uuid::Uuid;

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

/// Count the rows of `shown` that are no longer public. The caller's transaction is scoped to
/// `tenant`.
pub async fn check_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    shown: &PublicRows,
) -> Result<PublicCheck, sqlx::Error> {
    let (documents, published): (Vec<Uuid>, Vec<DateTime<Utc>>) =
        shown.documents.iter().copied().unzip();
    let cards = &shown.cards;
    sqlx::query_as(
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
    .await
}
