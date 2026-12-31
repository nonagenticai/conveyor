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
//! card on a board of a shown project. A row that merely changed is not withdrawn: the next
//! rebuild shows the change. That includes one case the view's own rule would leave out, a
//! project outside a programme that lost its last board.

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
    /// Every shown card.
    pub cards: Vec<Uuid>,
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

/// Count the rows of `shown` that are no longer public. The caller's transaction is scoped to
/// `tenant`.
pub async fn check_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    shown: &PublicRows,
) -> Result<PublicCheck, sqlx::Error> {
    let (documents, published): (Vec<Uuid>, Vec<DateTime<Utc>>) =
        shown.documents.iter().copied().unzip();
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
         + (SELECT count(*) FROM unnest($7::uuid[]) AS shown(id)
             WHERE NOT EXISTS (
                   SELECT 1 FROM card c
                     JOIN board b ON b.id = c.board_id AND b.tenant_id = c.tenant_id
                    WHERE c.tenant_id = $1 AND c.id = shown.id
                      AND b.project_id = ANY($5::uuid[]))) AS withdrawn,
           newest.seq AS newest_event,
           (SELECT count(*) FROM event
             WHERE tenant_id = $1 AND seq > newest.seq - $8 AND seq <= newest.seq)
               AS recent_events
      FROM (SELECT COALESCE(max(seq), 0) AS seq FROM event WHERE tenant_id = $1) AS newest",
    )
    .bind(tenant.as_uuid())
    .bind(documents)
    .bind(published)
    .bind(&shown.attachments)
    .bind(&shown.projects)
    .bind(&shown.programme_projects)
    .bind(&shown.cards)
    .bind(EVENT_WINDOW)
    .fetch_one(&mut *conn)
    .await
}
