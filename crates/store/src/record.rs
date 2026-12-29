//! `record_snapshot` — the served standards record's event-driven snapshot (#1212).
//!
//! The record is no longer a GitHub ref behind a cache: a record-changing mutation calls
//! [`bump_tx`] in its own transaction, which advances `record_state.version` and writes one
//! `record_refresh` row (the durable event). The worker writes a [`RecordSnapshotRow`] for a
//! version; the route reads the newest row. The `record-live` ref remains the static/offline
//! export.
//!
//! The mutation and its outbox row share the caller's transaction, so a rolled-back write leaves
//! no refresh. Reads open their own read-only, tenant-scoped transaction.

use std::time::Duration;

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::TenantId;
use crate::scope::{begin_scoped, begin_scoped_read_only};
use crate::tenants;

// The shared integration-test harness (an ephemeral Postgres 18 and per-test databases), used
// by the record-page unit test. Declared at file scope because the `#[path]` base must be a
// directory that exists on disk; an inline module's virtual directory cannot carry `..`.
#[cfg(test)]
#[path = "../../../apps/server/tests/common/mod.rs"]
mod test_common;

/// The one row per tenant that names the current record version and the bookkeeping pointer to
/// the snapshot it was written at. The served snapshot is the newest committed one
/// (`latest_snapshot`); the pointer can lag it.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct RecordStateRow {
    pub tenant_id: Uuid,
    pub version: i64,
    pub current_snapshot_id: Option<Uuid>,
    pub updated_at: DateTime<Utc>,
}

/// One published snapshot of the record at a version.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct RecordSnapshotRow {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub version: i64,
    pub source_sha: Option<String>,
    pub generated_at: DateTime<Utc>,
    pub json: String,
}

/// One pending refresh in the outbox.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct RecordRefreshRow {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub version: i64,
}

/// What the worker's generator produces for one tenant: the record body, the provenance the
/// snapshot row carries, and the rendered standards pages the version serves (#1567). The
/// generator is a closure, not a wired pipeline, so the worker is testable without the shell;
/// the Deployment supplies the real one.
#[derive(Debug, Clone)]
pub struct Generated {
    pub json: String,
    pub source_sha: String,
    pub generated_at: DateTime<Utc>,
    /// Every page the generator rendered for this version, already verified against the
    /// record's `document.sha256` (`apps/server/src/record_worker.rs`).
    pub pages: Vec<record_page::NewPage>,
}

/// What one [`run_once`] pass did. `None` from `run_once` means the tenant had no pending
/// refresh; `snapshot_id: None` with an `error` means the generator failed and nothing was
/// written to `record_snapshot`.
#[derive(Debug, Clone)]
pub struct RefreshOutcome {
    pub refresh_id: Uuid,
    pub version: i64,
    pub snapshot_id: Option<Uuid>,
    pub error: Option<String>,
}

/// Advance the record version and append the outbox row, in the caller's transaction.
///
/// Returns the new version. The first bump creates the state row at version 1.
pub async fn bump_tx(tx: &mut PgConnection, tenant: TenantId) -> Result<i64, sqlx::Error> {
    let version: i64 = sqlx::query_scalar(
        "INSERT INTO record_state (tenant_id, version) VALUES ($1, 1) \
         ON CONFLICT (tenant_id) DO UPDATE \
         SET version = record_state.version + 1, updated_at = now() \
         RETURNING version",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await?;
    sqlx::query("INSERT INTO record_refresh (tenant_id, version) VALUES ($1, $2)")
        .bind(tenant.as_uuid())
        .bind(version)
        .execute(&mut *tx)
        .await?;
    Ok(version)
}

/// The tenant's current record state, if it has ever been bumped.
pub async fn state(pool: &PgPool, tenant: TenantId) -> Result<Option<RecordStateRow>, sqlx::Error> {
    let mut tx = begin_scoped_read_only(pool, tenant).await?;
    let row = sqlx::query_as::<_, RecordStateRow>(
        "SELECT tenant_id, version, current_snapshot_id, updated_at \
         FROM record_state WHERE tenant_id = $1",
    )
    .bind(tenant.as_uuid())
    .fetch_optional(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(row)
}

/// The newest snapshot for the tenant; the route serves this.
pub async fn latest_snapshot(
    pool: &PgPool,
    tenant: TenantId,
) -> Result<Option<RecordSnapshotRow>, sqlx::Error> {
    let mut tx = begin_scoped_read_only(pool, tenant).await?;
    let row = sqlx::query_as::<_, RecordSnapshotRow>(
        "SELECT id, tenant_id, version, source_sha, generated_at, json \
         FROM record_snapshot WHERE tenant_id = $1 \
         ORDER BY version DESC, id DESC LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .fetch_optional(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(row)
}

/// One snapshot's metadata, without the `json` payload (#4504).
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct RecordSnapshotMetaRow {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub version: i64,
    pub source_sha: Option<String>,
    pub generated_at: DateTime<Utc>,
}

/// The newest snapshot's metadata for the tenant, without selecting the `json` column.
///
/// The record endpoint's cheap version check on TTL expiry (#4504): when this row still matches
/// the cached snapshot, the handler serves the cached body and never transfers the ~21 MB
/// `record_snapshot.json`. Ordered identically to [`latest_snapshot`] so the two agree.
pub async fn latest_snapshot_meta(
    pool: &PgPool,
    tenant: TenantId,
) -> Result<Option<RecordSnapshotMetaRow>, sqlx::Error> {
    let mut tx = begin_scoped_read_only(pool, tenant).await?;
    let row = sqlx::query_as::<_, RecordSnapshotMetaRow>(
        "SELECT id, tenant_id, version, source_sha, generated_at \
         FROM record_snapshot WHERE tenant_id = $1 \
         ORDER BY version DESC, id DESC LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .fetch_optional(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(row)
}

/// Write a snapshot at `version`, in the caller's transaction.
///
/// The snapshot becomes *current* only through [`set_current_snapshot_tx`], and old versions are
/// pruned only through [`prune_snapshots_tx`]; the worker applies both in its short
/// publish-completion transaction (#1616). Neither belongs in this one: the long snapshot +
/// page-insert transaction must not touch the tenant's `record_state` row — not even through the
/// `record_state_snapshot_fk` (`ON DELETE SET NULL`) when retention deletes a pointed snapshot —
/// or every other write on the tenant waits on it.
pub async fn insert_snapshot_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    version: i64,
    source_sha: Option<&str>,
    generated_at: DateTime<Utc>,
    json: &str,
) -> Result<Uuid, sqlx::Error> {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO record_snapshot (tenant_id, version, source_sha, generated_at, json) \
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(version)
    .bind(source_sha)
    .bind(generated_at)
    .bind(json)
    .fetch_one(&mut *tx)
    .await?;
    Ok(id)
}

/// Advance the tenant's current snapshot to `snapshot_id`, in the caller's transaction.
///
/// Called by the worker in its own short transaction *after* the snapshot and its pages have
/// committed (#1616). The pointer never names an uncommitted snapshot: the route serves the
/// newest committed snapshot, and this bookkeeping pointer follows it. The page-insert
/// transaction does not lock `record_state` — the one row every action's [`bump_tx`] upserts.
///
/// Two properties hold under concurrent publishers, both required by the pointer being purely
/// bookkeeping (#1616 review):
///
/// - *Monotonic*: the pointer moves only to a snapshot newer than the one it currently names. A
///   completion transaction that lands after a newer one — its snapshot was inserted earlier but
///   its prune+pointer transaction ran later — must not rewind the pointer to the older version.
///   Serializing completion transactions alone would not order them by version, because
///   completion order is not snapshot order.
/// - *No error after commit*: retention keeps only the newest two snapshots, so a late
///   completion may find its snapshot already pruned. That is a no-op, never a foreign-key
///   refusal: the publish itself is durable, and the caller must not see a committed publish as
///   failed. The `FOR KEY SHARE` lock keeps a concurrent prune from deleting the target between
///   the existence check and the pointer update's foreign-key check; if the target is already
///   gone, the pre-check finds no row and the update is skipped.
pub async fn set_current_snapshot_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    snapshot_id: Uuid,
) -> Result<(), sqlx::Error> {
    let target = sqlx::query_scalar::<_, i32>(
        "SELECT 1 FROM record_snapshot WHERE tenant_id = $1 AND id = $2 FOR KEY SHARE",
    )
    .bind(tenant.as_uuid())
    .bind(snapshot_id)
    .fetch_optional(&mut *tx)
    .await?;
    if target.is_none() {
        return Ok(());
    }
    sqlx::query(
        "UPDATE record_state AS rs \
         SET current_snapshot_id = s.id, updated_at = now() \
         FROM record_snapshot AS s \
         WHERE rs.tenant_id = $1 \
           AND s.tenant_id = $1 \
           AND s.id = $2 \
           AND (rs.current_snapshot_id IS NULL \
                OR NOT EXISTS ( \
                    SELECT 1 FROM record_snapshot AS cur \
                    WHERE cur.id = rs.current_snapshot_id \
                      AND cur.version >= s.version))",
    )
    .bind(tenant.as_uuid())
    .bind(snapshot_id)
    .execute(&mut *tx)
    .await?;
    Ok(())
}

/// Keep only the tenant's newest two snapshots, in the caller's transaction.
///
/// The retention rule (#1212): the route serves the newest, the previous one stays as the
/// rollback and comparison witness. The worker calls this in its short publish-completion
/// transaction, before [`set_current_snapshot_tx`]: if a lagged pointer names a pruned snapshot,
/// the foreign key's `ON DELETE SET NULL` lands on `record_state` here — for the length of one
/// short transaction, never across the page inserts (#1616).
///
/// The rendered pages of a pruned version are pruned with it (#4504): `record_page` carries no
/// foreign key to `record_snapshot`, so the deletion is explicit in the same transaction. Only
/// the versions whose snapshot rows are deleted in this call lose their pages — pages whose
/// snapshots were pruned before this bound (the existing historical rows) are left alone, never
/// bulk-deleted here. The retained newest two versions keep their pages.
pub async fn prune_snapshots_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
) -> Result<u64, sqlx::Error> {
    // Delete the pages of the snapshot versions this prune removes, while the snapshot rows the
    // predicate reads are still present; both deletes commit together.
    sqlx::query(
        "DELETE FROM record_page WHERE tenant_id = $1 AND version IN ( \
             SELECT version FROM record_snapshot \
             WHERE tenant_id = $1 AND id NOT IN ( \
                 SELECT id FROM record_snapshot WHERE tenant_id = $1 \
                 ORDER BY version DESC, id DESC LIMIT 2))",
    )
    .bind(tenant.as_uuid())
    .execute(&mut *tx)
    .await?;
    let pruned = sqlx::query(
        "DELETE FROM record_snapshot WHERE tenant_id = $1 AND id NOT IN ( \
             SELECT id FROM record_snapshot WHERE tenant_id = $1 \
             ORDER BY version DESC, id DESC LIMIT 2)",
    )
    .bind(tenant.as_uuid())
    .execute(&mut *tx)
    .await?;
    Ok(pruned.rows_affected())
}

/// `record_page` — the rendered standards pages of a record version (#1567).
///
/// A record publish renders one HTML page per artefact; the worker stores the exact bytes here,
/// keyed by (tenant, version, path), in the same transaction as the `record_snapshot` row. The
/// route serves a page at the newest snapshot's version and falls back to the baked pack when
/// there is none — so a record publish, not an image deploy, changes a served page body.
pub mod record_page {
    use sha2::{Digest, Sha256};
    use sqlx::{PgConnection, PgPool};

    use crate::TenantId;
    use crate::scope::begin_scoped_read_only;

    /// One rendered page to store at a record version. The path is the record's own document
    /// path (`docs/standards/<id>.html`), which is also the page's URL below `/design/`.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct NewPage {
        pub path: String,
        pub bytes: Vec<u8>,
    }

    /// One stored page row.
    #[derive(Debug, Clone, sqlx::FromRow)]
    pub struct RecordPageRow {
        pub version: i64,
        pub path: String,
        pub content: Vec<u8>,
        pub sha256: String,
    }

    /// The sha256 of exact bytes, as the record's `document.sha256` and the page's ETag use it.
    pub fn sha256_hex(bytes: &[u8]) -> String {
        let digest = Sha256::digest(bytes);
        digest.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    /// Store the rendered pages of `version` in ONE set-based statement, idempotently.
    ///
    /// A row that already exists at (tenant, version, path) is left untouched: re-running the
    /// worker's page write for a version that is already stored changes no row, and the stored
    /// hashes stay exactly what the first write recorded. Returns the number of rows INSERTED
    /// (0 for a re-run of an unchanged version).
    ///
    /// The write is one `INSERT ... SELECT FROM UNNEST(...)` (not a row-per-page loop): the
    /// previous loop issued ~3,400 single-row INSERTs inside the snapshot transaction and held
    /// the connection `idle in transaction` for 104.8 s under the 2026-12-29 publish load
    /// (#4504).
    pub async fn insert_pages_tx(
        tx: &mut PgConnection,
        tenant: TenantId,
        version: i64,
        pages: &[NewPage],
    ) -> Result<u64, sqlx::Error> {
        if pages.is_empty() {
            return Ok(0);
        }
        let paths: Vec<String> = pages.iter().map(|page| page.path.clone()).collect();
        let contents: Vec<Vec<u8>> = pages.iter().map(|page| page.bytes.clone()).collect();
        let hashes: Vec<String> = pages.iter().map(|page| sha256_hex(&page.bytes)).collect();
        let result = sqlx::query(
            "INSERT INTO record_page (tenant_id, version, path, content, sha256) \
             SELECT $1, $2, page.path, page.content, page.sha256 \
             FROM UNNEST($3::text[], $4::bytea[], $5::text[]) \
                  AS page(path, content, sha256) \
             ON CONFLICT (tenant_id, version, path) DO NOTHING",
        )
        .bind(tenant.as_uuid())
        .bind(version)
        .bind(&paths)
        .bind(&contents)
        .bind(&hashes)
        .execute(&mut *tx)
        .await?;
        Ok(result.rows_affected())
    }

    /// The page at the tenant's newest `record_snapshot` version, when that version stored it.
    ///
    /// Pinning the version to the served snapshot is the freshness rule: a page left over from
    /// an older version is not served after the record has moved on (the artefact may have been
    /// dropped), and a deployment with no snapshot yet falls back to the static pack.
    pub async fn page_at_latest_snapshot(
        pool: &PgPool,
        tenant: TenantId,
        path: &str,
    ) -> Result<Option<RecordPageRow>, sqlx::Error> {
        let mut tx = begin_scoped_read_only(pool, tenant).await?;
        let row = sqlx::query_as::<_, RecordPageRow>(
            "SELECT p.version, p.path, p.content, p.sha256 FROM record_page p \
             WHERE p.tenant_id = $1 AND p.path = $2 \
               AND p.version = ( \
                   SELECT s.version FROM record_snapshot s \
                   WHERE s.tenant_id = $1 ORDER BY s.version DESC, s.id DESC LIMIT 1)",
        )
        .bind(tenant.as_uuid())
        .bind(path)
        .fetch_optional(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(row)
    }

    #[cfg(test)]
    mod tests {
        use crate::record::test_common as common;

        use super::{NewPage, insert_pages_tx, page_at_latest_snapshot};
        use crate::TenantId;
        use crate::begin_scoped;
        use uuid::Uuid;

        async fn a_tenant(db: &common::TestDb) -> TenantId {
            let id: Uuid = sqlx::query_scalar(
                "INSERT INTO tenant (slug, name) VALUES ('record-page', 'Record page') RETURNING id",
            )
            .fetch_one(&db.super_pool)
            .await
            .expect("seed a tenant");
            TenantId::from_uuid(id).expect("non-nil")
        }

        /// record-pages-P1.1 (#1567): every rendered page is stored under (tenant, V, path), and the stored
        /// bytes hash equals the artefact's `document.sha256` — the exact bytes the route will
        /// serve next to the record.
        #[tokio::test]
        async fn stores_versioned_pages() {
            let db = common::TestDb::fresh().await;
            let tenant = a_tenant(&db).await;
            let bytes = b"<!doctype html><title>std-msp-benefit-evaluation-b-loop</title>".to_vec();
            let page = NewPage {
                path: "docs/standards/std-msp-benefit-evaluation-b-loop.html".to_owned(),
                bytes,
            };
            // The artefact's `document.sha256`, computed OUTSIDE this module over the exact
            // page bytes (`printf '%s' '<bytes>' | shasum -a 256`): the assertion pins the
            // contract instead of re-deriving it with the same function it checks.
            const DOCUMENT_SHA: &str =
                "62805d00e2ef19678c8d8ccbf820c5ba532e3d34a91a26f8dfe8ea90189dc8e7";
            let record = serde_json::json!({
                "schema": "design-standards/v1",
                "artefacts": [{
                    "id": "std-msp-benefit-evaluation-b-loop",
                    "document": {
                        "path": "docs/standards/std-msp-benefit-evaluation-b-loop.html",
                        "sha256": DOCUMENT_SHA,
                    },
                }],
            });

            let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
            let inserted = insert_pages_tx(&mut tx, tenant, 7, std::slice::from_ref(&page))
                .await
                .expect("store the version's page");
            tx.commit().await.expect("commit");
            assert_eq!(inserted, 1);

            let (version, stored_path, content, stored_sha): (i64, String, Vec<u8>, String) =
                sqlx::query_as(
                    "SELECT version, path, content, sha256 FROM record_page WHERE tenant_id = $1",
                )
                .bind(tenant.as_uuid())
                .fetch_one(&db.super_pool)
                .await
                .expect("the stored page");
            assert_eq!(version, 7, "the row is keyed by the record version");
            assert_eq!(stored_path, page.path);
            assert_eq!(content, page.bytes);
            assert_eq!(
                stored_sha, DOCUMENT_SHA,
                "the stored bytes hash equals the artefact's document.sha256"
            );
            assert_eq!(
                record["artefacts"][0]["document"]["sha256"]
                    .as_str()
                    .expect("the record names a sha256"),
                DOCUMENT_SHA,
                "the fixture names the same hash the store must record"
            );

            // The route's read: the page answers at the newest snapshot's version.
            sqlx::query(
                "INSERT INTO record_snapshot (tenant_id, version, source_sha, json) \
                 VALUES ($1, 7, 'sha-7', $2)",
            )
            .bind(tenant.as_uuid())
            .bind(record.to_string())
            .execute(&db.super_pool)
            .await
            .expect("the snapshot row");
            let served = page_at_latest_snapshot(&db.runtime, tenant, &page.path)
                .await
                .expect("read the page")
                .expect("the page is stored at the newest version");
            assert_eq!(served.version, 7);
            assert_eq!(served.content, page.bytes);
            assert_eq!(served.sha256, DOCUMENT_SHA);
        }
    }
}

/// Claim the tenant's newest uncompleted refresh for five minutes (#3009).
///
/// One generator pass writes a snapshot at the newest version, which subsumes every older
/// pending bump, so a large backlog coalesces into one snapshot instead of one per row; older
/// pending rows are settled only once that snapshot is durable (see [`complete_pass_tx`]). A
/// pending row at or below the newest durable snapshot (for example one left fenced by a
/// crashed pass) is settled here so it is never claimed to write a stale snapshot. The claim
/// takes a per-tenant transaction advisory lock so two workers cannot deadlock over the rows.
pub async fn claim_refresh(
    pool: &PgPool,
    tenant: TenantId,
) -> Result<Option<RecordRefreshRow>, sqlx::Error> {
    let mut tx = begin_scoped(pool, tenant).await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1::text, 0::bigint))")
        .bind(tenant.as_uuid().to_string())
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "UPDATE record_refresh \
         SET completed_at = now(), error = NULL, claimed_at = NULL \
         WHERE tenant_id = $1 AND completed_at IS NULL \
           AND version <= COALESCE((SELECT max(version) FROM record_snapshot WHERE tenant_id = $1), 0) \
           AND (claimed_at IS NULL OR claimed_at < now() - interval '5 minutes')",
    )
    .bind(tenant.as_uuid())
    .execute(&mut *tx)
    .await?;
    let row = sqlx::query_as::<_, RecordRefreshRow>(
        "SELECT id, tenant_id, version FROM record_refresh \
         WHERE tenant_id = $1 AND completed_at IS NULL \
           AND (claimed_at IS NULL OR claimed_at < now() - interval '5 minutes') \
         ORDER BY version DESC, requested_at DESC, id DESC \
         LIMIT 1 FOR UPDATE SKIP LOCKED",
    )
    .bind(tenant.as_uuid())
    .fetch_optional(&mut *tx)
    .await?;
    if let Some(refresh) = row.as_ref() {
        sqlx::query("UPDATE record_refresh SET claimed_at = now() WHERE id = $1")
            .bind(refresh.id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(row)
}

/// Mark the refresh complete (or failed with `error`) in the caller's transaction.
pub async fn complete_refresh_tx(
    tx: &mut PgConnection,
    id: Uuid,
    error: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE record_refresh SET completed_at = now(), error = $2, claimed_at = NULL \
         WHERE id = $1",
    )
    .bind(id)
    .bind(error)
    .execute(&mut *tx)
    .await?;
    Ok(())
}

// -- The worker -------------------------------------------------------------------------------
//
// One pass claims the tenant's newest completed-null refresh (the claim commits, so the row is
// fenced for five minutes) (#3009): one snapshot at the newest version subsumes a whole backlog
// of bumps. The generator runs, and success writes the snapshot, its pages and the completions
// in ONE transaction: a crash between them would otherwise leave a snapshot at a version whose
// refresh is still pending, and the next pass would collide with the snapshot's
// `(tenant_id, version)` uniqueness. A generator error writes no snapshot, completes the claimed
// row carrying the error and leaves the older pending rows pending for a later pass — a
// deterministic failure must not spin the outbox and must never mark an unwritten version as
// completed without an error. A bump that lands while the snapshot is generating (a version
// higher than the claimed one) stays pending for the next pass.
//
// The loop waits a bounded interval between passes, after an empty or a working pass. It is
// driven by `tokio::select!` against the Deployment's shutdown signal (as the bus relay is),
// so cancelling the future ends it at an await point; there is no cron. The generator is
// synchronous by design: the real pipeline is two subprocesses, so the Deployment calls the
// loop on a dedicated thread rather than on a request-serving worker.

/// How long the worker waits between passes (after an empty or a working pass).
pub const IDLE: Duration = Duration::from_secs(2);

/// Complete the claimed refresh in the caller's transaction; on success also settle every older
/// pending refresh for the tenant as superseded (#3009).
///
/// Only a durable snapshot at the claimed (newest) version subsumes the older rows: on `error`
/// the older rows stay pending for a later pass and only `claimed` carries the error. A row
/// another worker holds inside its five-minute fence is never settled here, and rows newer than
/// the claimed version stay pending for the next pass.
async fn complete_pass_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    claimed: &RecordRefreshRow,
    error: Option<&str>,
) -> Result<(), sqlx::Error> {
    if error.is_none() {
        sqlx::query(
            "UPDATE record_refresh \
             SET completed_at = now(), error = NULL, claimed_at = NULL \
             WHERE tenant_id = $1 AND completed_at IS NULL AND version < $2 \
               AND (claimed_at IS NULL OR claimed_at < now() - interval '5 minutes')",
        )
        .bind(tenant.as_uuid())
        .bind(claimed.version)
        .execute(&mut *tx)
        .await?;
    }
    complete_refresh_tx(tx, claimed.id, error).await
}

/// Process at most one pending refresh for `tenant`; `None` when the outbox is empty.
///
/// The generator receives the tenant it is generating for. Its body is the record JSON; on
/// `Err` the outbox row is completed with the error and `record_snapshot` is untouched.
pub async fn run_once<F>(
    pool: &PgPool,
    tenant: TenantId,
    generate: &F,
) -> Result<Option<RefreshOutcome>, sqlx::Error>
where
    F: Fn(TenantId) -> Result<Generated, String> + ?Sized,
{
    let Some(refresh) = claim_refresh(pool, tenant).await? else {
        return Ok(None);
    };
    match generate(tenant) {
        Ok(generated) => {
            let mut tx = begin_scoped(pool, tenant).await?;
            let snapshot_id = insert_snapshot_tx(
                &mut tx,
                tenant,
                refresh.version,
                Some(generated.source_sha.as_str()),
                generated.generated_at,
                &generated.json,
            )
            .await?;
            // #1567: the version's rendered pages land with its snapshot, in one transaction.
            // A reader therefore never sees a record whose pages are absent, and a rolled-back
            // snapshot leaves no orphan page.
            record_page::insert_pages_tx(&mut tx, tenant, refresh.version, &generated.pages)
                .await?;
            complete_pass_tx(&mut tx, tenant, &refresh, None).await?;
            tx.commit().await?;
            // #1616: retention and the pointer are applied in one short transaction, after the
            // snapshot and its pages are durable. Holding `record_state` across the page inserts
            // above would block every action's `bump_tx` on that one row for the whole publish
            // (measured: 1,780 pages per burst, 30 s action timeouts, 2026-12-05). Prune first:
            // a lagged pointer on a pruned snapshot hits the FK's SET NULL here, then the
            // monotonic pointer update below advances it. A completion that lands after a newer
            // one cannot rewind the pointer, and a snapshot retention already pruned is a no-op,
            // not a foreign-key error: this publish is durable, so its outcome never reports the
            // pointer race as a failure.
            let mut pointer = begin_scoped(pool, tenant).await?;
            prune_snapshots_tx(&mut pointer, tenant).await?;
            set_current_snapshot_tx(&mut pointer, tenant, snapshot_id).await?;
            pointer.commit().await?;
            Ok(Some(RefreshOutcome {
                refresh_id: refresh.id,
                version: refresh.version,
                snapshot_id: Some(snapshot_id),
                error: None,
            }))
        }
        Err(error) => {
            let mut tx = begin_scoped(pool, tenant).await?;
            complete_pass_tx(&mut tx, tenant, &refresh, Some(error.as_str())).await?;
            tx.commit().await?;
            Ok(Some(RefreshOutcome {
                refresh_id: refresh.id,
                version: refresh.version,
                snapshot_id: None,
                error: Some(error),
            }))
        }
    }
}

/// Sweep every active tenant's outbox forever, sleeping [`IDLE`] between passes.
///
/// The generator receives the tenant and its slug: the live pipeline shells out to
/// `conveyor snapshot --tenant <slug>`, and the outbox alone carries only the id. Every pass
/// is followed by the same [`IDLE`] pause, including a pass that settled work (#3009), so a
/// coalesced backlog or a steady stream of bumps cannot drive the generator back-to-back. The
/// caller interrupts by cancelling this future at its shutdown signal; every wait is an await
/// point.
pub async fn run_forever<F>(pool: &PgPool, generate: F)
where
    F: Fn(TenantId, &str) -> Result<Generated, String>,
{
    tracing::info!("record worker polling");
    loop {
        if sweep(pool, &generate).await {
            tracing::debug!("a record refresh was settled; pacing before the next pass");
        }
        tokio::time::sleep(IDLE).await;
    }
}

/// One pass over every active tenant. Returns `true` when at least one refresh was settled.
async fn sweep<F>(pool: &PgPool, generate: &F) -> bool
where
    F: Fn(TenantId, &str) -> Result<Generated, String> + ?Sized,
{
    let tenants = match tenants::active_ids(pool).await {
        Ok(tenants) => tenants,
        Err(error) => {
            tracing::warn!(%error, "the record worker cannot list tenants; retrying");
            return false;
        }
    };
    let mut worked = false;
    for tenant in tenants {
        let slug = match tenants::slug_by_id(pool, tenant.as_uuid()).await {
            Ok(Some(slug)) => slug,
            Ok(None) => {
                tracing::warn!(%tenant, "an active tenant has no slug; skipped");
                continue;
            }
            Err(error) => {
                tracing::warn!(%tenant, %error, "the record worker cannot read the tenant slug");
                continue;
            }
        };
        match run_once(pool, tenant, &|t: TenantId| generate(t, &slug)).await {
            Ok(Some(outcome)) => {
                worked = true;
                match outcome.error.as_deref() {
                    Some(error) => tracing::warn!(
                        %tenant,
                        version = outcome.version,
                        %error,
                        "the record refresh failed; the outbox row completed with the error"
                    ),
                    None => tracing::info!(
                        %tenant,
                        version = outcome.version,
                        "record snapshot written"
                    ),
                }
            }
            Ok(None) => {}
            Err(error) => {
                tracing::warn!(%tenant, %error, "the record refresh pass failed; retrying");
            }
        }
    }
    worked
}
