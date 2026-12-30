//! Whether the rows a built public view shows are still public (#4600).
//!
//! The public design view is built once and served for minutes. [`check_tx`] is the cheap read
//! that runs between builds: it takes the rows the view shows and answers in one statement
//! whether any of them stopped being public, and the tenant's newest `event.seq`, which tells
//! the caller that something changed.
//!
//! The predicates are the ones the view is built with (`crate::snapshot::snapshot_tx` and the
//! outputs index): a published, active document inside the portfolio; an active attachment of a
//! published parent; a project bound to a programme or in flight, and not marked as a test row; a
//! card of the same type on the same board of a shown project. A row that merely changed is not withdrawn: the next
//! rebuild shows the change.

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
    /// Every card row the snapshot carries.
    pub cards: Vec<ShownCard>,
}

/// A card as the view saw it. Whether a card's text is public depends on its type and its board,
/// so a card whose type or board changed counts as withdrawn, whatever the publication rule is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShownCard {
    /// The card.
    pub id: Uuid,
    /// Its board.
    pub board_id: Uuid,
    /// Its type.
    pub card_type_id: Uuid,
}

/// What [`check_tx`] found.
#[derive(Clone, Copy, Debug, PartialEq, Eq, sqlx::FromRow)]
pub struct PublicCheck {
    /// How many of the given rows are no longer public.
    pub withdrawn: i64,
    /// The tenant's newest `event.seq`, 0 when it has none.
    pub newest_event: i64,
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
    let (mut cards, mut boards, mut types) = (Vec::new(), Vec::new(), Vec::new());
    for card in &shown.cards {
        cards.push(card.id);
        boards.push(card.board_id);
        types.push(card.card_type_id);
    }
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
         + (SELECT count(*) FROM unnest($7::uuid[], $8::uuid[], $9::uuid[])
                                 AS shown(id, board_id, card_type_id)
             WHERE NOT EXISTS (
                   SELECT 1 FROM card c
                     JOIN board b ON b.id = c.board_id AND b.tenant_id = c.tenant_id
                    WHERE c.tenant_id = $1 AND c.id = shown.id
                      AND c.board_id = shown.board_id
                      AND c.card_type_id = shown.card_type_id
                      AND b.project_id = ANY($5::uuid[]))) AS withdrawn,
           COALESCE((SELECT max(seq) FROM event WHERE tenant_id = $1), 0) AS newest_event",
    )
    .bind(tenant.as_uuid())
    .bind(documents)
    .bind(published)
    .bind(&shown.attachments)
    .bind(&shown.projects)
    .bind(&shown.programme_projects)
    .bind(cards)
    .bind(boards)
    .bind(types)
    .fetch_one(&mut *conn)
    .await
}
