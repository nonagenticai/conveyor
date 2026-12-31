//! Whether the rows a built public view shows are still public (#4600).
//!
//! The public design view is built once and served for minutes. [`withdrawn_tx`] is the cheap
//! read before every answer: it takes the rows the view shows and says how many of them stopped
//! being public. [`marker_tx`] tells the caller that something changed at all.
//!
//! The predicates follow the ones the view is built with (`crate::snapshot::snapshot_tx` and the
//! outputs index): a published, active document inside the portfolio; an active attachment of a
//! published parent; a project bound to a programme or in flight, and not marked as a test row; a
//! card on a board of a shown project. A row that merely changed is not withdrawn: the next
//! rebuild shows the change. That includes one case the view's own rule would leave out, a
//! project outside a programme that lost its last board.
//!
//! **A rule for card text** goes in [`CARD_TEXT_RULE`], and nowhere else for this check.

use std::collections::HashSet;
use std::future::Future;
use std::pin::Pin;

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
    /// The shown cards that carry their text. A card without a name is a structural row.
    pub described_cards: Vec<Uuid>,
}

/// The cards of a tenant whose text may be public now.
pub type DescribedCards<'a> =
    Pin<Box<dyn Future<Output = Result<HashSet<Uuid>, sqlx::Error>> + Send + 'a>>;

/// A rule that names them.
pub type CardTextRule = for<'a> fn(&'a mut PgConnection, TenantId) -> DescribedCards<'a>;

/// The rule [`withdrawn_tx`] applies to card text; `None` lets every shown card keep its text.
///
/// The snapshot must apply the same rule when it is built. A snapshot that does not shows text the
/// rule forbids, so its view counts as withdrawn and is never served.
pub const CARD_TEXT_RULE: Option<CardTextRule> = None;

/// `event.seq` is taken when the event is written and visible when its transaction commits, so a
/// slow transaction can add an event below the newest one. It changes the count over this many
/// numbers. An event that commits later than that is missed.
const EVENT_WINDOW: i64 = 10_000;

/// The tenant's newest `event.seq`, 0 when it has none, and how many of its events have one of the
/// last [`EVENT_WINDOW`] numbers up to it. Two equal markers mean that no event became visible in
/// between, within the window. The caller's transaction is scoped to `tenant`.
pub async fn marker_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<(i64, i64), sqlx::Error> {
    sqlx::query_as(
        "SELECT newest.seq,
                (SELECT count(*) FROM event
                  WHERE tenant_id = $1 AND seq > newest.seq - $2 AND seq <= newest.seq)
           FROM (SELECT COALESCE(max(seq), 0) AS seq FROM event WHERE tenant_id = $1) AS newest",
    )
    .bind(tenant.as_uuid())
    .bind(EVENT_WINDOW)
    .fetch_one(&mut *conn)
    .await
}

/// Count the rows of `shown` that are no longer public, and the shown card texts that `rule`
/// withholds. The caller's transaction is scoped to `tenant`.
pub async fn withdrawn_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    shown: &PublicRows,
    rule: Option<CardTextRule>,
) -> Result<i64, sqlx::Error> {
    let (documents, published): (Vec<Uuid>, Vec<DateTime<Utc>>) =
        shown.documents.iter().copied().unzip();
    let withdrawn: i64 = sqlx::query_scalar(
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
                      AND b.project_id = ANY($5::uuid[])))",
    )
    .bind(tenant.as_uuid())
    .bind(documents)
    .bind(published)
    .bind(&shown.attachments)
    .bind(&shown.projects)
    .bind(&shown.programme_projects)
    .bind(&shown.cards)
    .fetch_one(&mut *conn)
    .await?;
    let withheld = match rule {
        Some(rule) => {
            let allowed = rule(&mut *conn, tenant).await?;
            let texts = shown.described_cards.iter();
            texts.filter(|card| !allowed.contains(card)).count()
        }
        None => 0,
    };
    Ok(withdrawn + i64::try_from(withheld).unwrap_or(i64::MAX - withdrawn))
}
