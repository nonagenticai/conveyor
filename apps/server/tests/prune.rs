//! The maintenance kinds and the schedule materialiser, through the worker's own dispatch.
//!
//! `cargo test -p conveyor-server --test prune -- --nocapture`. `event.prune` runs for ONE
//! tenant and must leave every other tenant's rows untouched: that is the RLS property the
//! per-tenant design exists for (S2-D3 — there is no `BYPASSRLS` role to do otherwise).

use crate::common;

use axum::Router;
use axum::http::StatusCode;
use axum::routing::get;
use chrono::Utc;
use conveyor_api::Config;
use conveyor_auth::licence::LicenceSyncClient;
use conveyor_domain::TenantId;
use conveyor_server::worker::{self, JobFailure};
use conveyor_store::begin_scoped;
use conveyor_store::model::{get_model_tx, publish_model_tx, write_head_revision_tx};
use conveyor_store::schedule::{self, DEFAULT_SCHEDULES};
use serde_json::json;
use sqlx::PgPool;
use tokio::net::TcpListener;
use uuid::Uuid;

async fn tenants(db: &common::TestDb) -> (TenantId, TenantId) {
    let mut ids = Vec::new();
    for (slug, name) in [("prune-a", "Prune A"), ("prune-b", "Prune B")] {
        let id: Uuid =
            sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ($1, $2) RETURNING id")
                .bind(slug)
                .bind(name)
                .fetch_one(&db.super_pool)
                .await
                .expect("seed a tenant");
        ids.push(TenantId::from_uuid(id).expect("non-nil"));
    }
    (ids[0], ids[1])
}

fn config() -> Config {
    Config::from_lookup(|_| None).expect("a default config")
}

/// A config with `CONVEYOR_LEAD_RETENTION_APPLY=1`, so the sweep may delete.
fn config_retention_on() -> Config {
    Config::from_lookup(|key| (key == "CONVEYOR_LEAD_RETENTION_APPLY").then(|| "1".to_owned()))
        .expect("a config with the retention switch on")
}

async fn count(pool: &PgPool, sql: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql.to_owned()))
        .fetch_one(pool)
        .await
        .unwrap_or_else(|e| panic!("{sql}: {e}"))
}

async fn seed_event(db: &common::TestDb, tenant: TenantId, age_days: i64) -> Uuid {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO event (tenant_id, topic, type, aggregate_type, aggregate_id, created_at)
         VALUES ($1, 'board:0195f48b-d000-7000-8000-0000000000aa', 'card.moved', 'card', $2, now() - make_interval(days => $3))
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(Uuid::now_v7())
    .bind(age_days as i32)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed an event");
    id
}

async fn seed_model(db: &common::TestDb, tenant: TenantId, title: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO model (tenant_id, language, language_version, title)
         VALUES ($1, 'archimate', '3.2', $2) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(title)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a model")
}

/// Insert `count` revisions (`seq` 1..=count) and return `(seq, id)` sorted by `seq`.
///
/// `RETURNING` has no guaranteed row order, so the pairs are sorted explicitly rather than
/// trusting the insert order.
async fn seed_revisions(
    db: &common::TestDb,
    tenant: TenantId,
    entity_type: &str,
    entity_id: Uuid,
    count: i32,
) -> Vec<(i32, Uuid)> {
    let mut rows: Vec<(i32, Uuid)> = sqlx::query_as(
        "INSERT INTO revision (tenant_id, entity_type, entity_id, seq, label, content,
                               content_hash, status)
         SELECT $1, $2, $3, g, 'seed', jsonb_build_object('v', g), 'h', 'draft'
           FROM generate_series(1, $4) AS g
         RETURNING seq, id",
    )
    .bind(tenant.as_uuid())
    .bind(entity_type)
    .bind(entity_id)
    .bind(count)
    .fetch_all(&db.super_pool)
    .await
    .expect("seed revisions");
    rows.sort_by_key(|(seq, _)| *seq);
    rows
}

async fn seed_validation_run(
    db: &common::TestDb,
    tenant: TenantId,
    model: Uuid,
    revision: Option<Uuid>,
    age: &str,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO model_validation_run (tenant_id, model_id, revision_id, ruleset,
                                           ruleset_version, status, findings, content_hash,
                                           created_at)
         VALUES ($1, $2, $3, 'conveyor-archimate-3.2-v1', '1', 'ok', '[]', 'h',
                 now() - $4::interval)
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(model)
    .bind(revision)
    .bind(age)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a validation run")
}

async fn revision_seqs(db: &common::TestDb, tenant: TenantId, model: Uuid) -> Vec<i32> {
    sqlx::query_scalar(
        "SELECT seq FROM revision
          WHERE tenant_id = $1 AND entity_type = 'model' AND entity_id = $2
          ORDER BY seq",
    )
    .bind(tenant.as_uuid())
    .bind(model)
    .fetch_all(&db.super_pool)
    .await
    .expect("read revision seqs")
}

#[tokio::test]
async fn event_prune_deletes_only_the_callers_tenant() {
    let db = common::TestDb::fresh().await;
    let (a, b) = tenants(&db).await;
    seed_event(&db, a, 91).await;
    seed_event(&db, a, 0).await;
    seed_event(&db, b, 91).await;
    seed_event(&db, b, 0).await;

    worker::run_kind(&db.runtime, &config(), None, a, "event.prune", &json!({}))
        .await
        .expect("event.prune for A");

    let a_old = count(
        &db.super_pool,
        &format!(
            "SELECT count(*) FROM event WHERE tenant_id = '{}' AND created_at < now() - interval '90 days'",
            a.as_uuid()
        ),
    )
    .await;
    let a_fresh = count(
        &db.super_pool,
        &format!(
            "SELECT count(*) FROM event WHERE tenant_id = '{}'",
            a.as_uuid()
        ),
    )
    .await;
    let b_old = count(
        &db.super_pool,
        &format!(
            "SELECT count(*) FROM event WHERE tenant_id = '{}' AND created_at < now() - interval '90 days'",
            b.as_uuid()
        ),
    )
    .await;
    println!("after event.prune(A): A old={a_old} A total={a_fresh} B old={b_old}");
    assert_eq!(a_old, 0, "A's 91-day-old event is pruned");
    assert_eq!(a_fresh, 1, "A's fresh event survives");
    assert_eq!(
        b_old, 1,
        "B's old event is untouched: the prune ran in A's tenant scope"
    );
}

#[tokio::test]
async fn job_prune_and_idempotency_sweep_are_per_tenant_and_respect_state() {
    let db = common::TestDb::fresh().await;
    let (a, b) = tenants(&db).await;

    // A: one old terminal job, one old pending job, one old terminal job for B.
    let old_terminal: Uuid = sqlx::query_scalar(
        "INSERT INTO job (tenant_id, kind, dedupe_key, status, updated_at)
         VALUES ($1, 'x.old', 'done', 'succeeded', now() - interval '31 days')
         RETURNING id",
    )
    .bind(a.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("old terminal job");
    sqlx::query(
        "INSERT INTO job (tenant_id, kind, dedupe_key, status, updated_at)
         VALUES ($1, 'x.pending', 'queued', 'pending', now() - interval '31 days')",
    )
    .bind(a.as_uuid())
    .execute(&db.super_pool)
    .await
    .expect("old pending job");
    let b_old_terminal: Uuid = sqlx::query_scalar(
        "INSERT INTO job (tenant_id, kind, dedupe_key, status, updated_at)
         VALUES ($1, 'x.old', 'done', 'succeeded', now() - interval '31 days')
         RETURNING id",
    )
    .bind(b.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("B's old terminal job");

    worker::run_kind(&db.runtime, &config(), None, a, "job.prune", &json!({}))
        .await
        .expect("job.prune for A");
    let gone: i64 = sqlx::query_scalar("SELECT count(*) FROM job WHERE id = $1")
        .bind(old_terminal)
        .fetch_one(&db.super_pool)
        .await
        .expect("count");
    let pending: i64 =
        sqlx::query_scalar("SELECT count(*) FROM job WHERE tenant_id = $1 AND status = 'pending'")
            .bind(a.as_uuid())
            .fetch_one(&db.super_pool)
            .await
            .expect("count");
    let b_survives: i64 = sqlx::query_scalar("SELECT count(*) FROM job WHERE id = $1")
        .bind(b_old_terminal)
        .fetch_one(&db.super_pool)
        .await
        .expect("count");
    println!("job.prune(A): old terminal gone={gone} pending kept={pending} B kept={b_survives}");
    assert_eq!(gone, 0, "the 31-day-old terminal job is pruned");
    assert_eq!(pending, 1, "a pending job is the queue, never pruned");
    assert_eq!(b_survives, 1, "B's terminal job is untouched");

    // Idempotency: one expired key for A, one live key for A.
    sqlx::query(
        "INSERT INTO idempotency_key (tenant_id, scope, key, request_hash, status_code, response, expires_at)
         VALUES ($1, 's', 'old', 'h', 200, '{}', now() - interval '1 hour'),
                ($1, 's', 'live', 'h', 200, '{}', now() + interval '1 hour')",
    )
    .bind(a.as_uuid())
    .execute(&db.super_pool)
    .await
    .expect("seed idempotency keys");
    worker::run_kind(
        &db.runtime,
        &config(),
        None,
        a,
        "idempotency.sweep",
        &json!({}),
    )
    .await
    .expect("idempotency.sweep");
    let keys: Vec<String> = sqlx::query_scalar("SELECT key FROM idempotency_key ORDER BY key")
        .fetch_all(&db.super_pool)
        .await
        .expect("read keys");
    println!("idempotency.sweep(A) left {keys:?}");
    assert_eq!(keys, vec!["live".to_owned()]);
}

#[tokio::test]
async fn model_prune_keeps_the_newest_fifty_and_never_deletes_the_published_revision() {
    let db = common::TestDb::fresh().await;
    let (a, b) = tenants(&db).await;

    // A: a model that has never published — the revision past the cut-off is prunable.
    let plain = seed_model(&db, a, "plain").await;
    let plain_revisions = seed_revisions(&db, a, "model", plain, 51).await;
    assert_eq!(plain_revisions.first().map(|(seq, _)| *seq), Some(1));

    // A: the published revision is the OLDEST and the only candidate: 0 deletes.
    let pinned_oldest = seed_model(&db, a, "pinned-oldest").await;
    let oldest = seed_revisions(&db, a, "model", pinned_oldest, 51).await;
    let oldest_published = oldest[0].1;
    sqlx::query("UPDATE model SET published_revision_id = $1 WHERE id = $2")
        .bind(oldest_published)
        .bind(pinned_oldest)
        .execute(&db.super_pool)
        .await
        .expect("pin the oldest revision");

    // A: the published revision is INSIDE the candidate window (seq 2 of 52): exactly one
    // delete (seq 1) and the published row survives. This is the case that proves the
    // exclusion — a fixture whose published revision is the newest passes even when the
    // exclusion is missing.
    let pinned_middle = seed_model(&db, a, "pinned-middle").await;
    let middle = seed_revisions(&db, a, "model", pinned_middle, 52).await;
    let middle_published = middle[1].1;
    sqlx::query("UPDATE model SET published_revision_id = $1 WHERE id = $2")
        .bind(middle_published)
        .bind(pinned_middle)
        .execute(&db.super_pool)
        .await
        .expect("pin the middle revision");

    // A: a governed asset's revisions are the governance record and are NEVER pruned.
    // `governed_asset` is the `revision.entity_type` the governance store writes
    // (`GOVERNED_ASSET_ENTITY_TYPE`); a principle is one of its kinds, not a family.
    let governed_entity = Uuid::now_v7();
    seed_revisions(&db, a, "governed_asset", governed_entity, 200).await;

    // B: a model and an old validation run that A's prunes must not touch.
    let b_model = seed_model(&db, b, "b-model").await;
    seed_revisions(&db, b, "model", b_model, 51).await;
    let b_run = seed_validation_run(&db, b, b_model, None, "91 days").await;

    let a_before: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM revision WHERE tenant_id = $1 AND entity_type = 'model'",
    )
    .bind(a.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("count A revisions");
    assert_eq!(a_before, 51 + 51 + 52, "fixture: three models of 51/51/52");

    worker::run_kind(&db.runtime, &config(), None, a, "model.prune", &json!({}))
        .await
        .expect("model.prune for A");

    // plain: 51 -> 50, and the newest 50 (seq 2..=51) survive.
    let plain_now = revision_seqs(&db, a, plain).await;
    assert_eq!(plain_now.len(), 50, "exactly one revision is pruned");
    assert_eq!(plain_now.first(), Some(&2), "the oldest is the one deleted");
    assert_eq!(plain_now.last(), Some(&51), "the newest 50 survive");

    // pinned-oldest: the only candidate was pinned, so nothing went.
    let oldest_now = revision_seqs(&db, a, pinned_oldest).await;
    assert_eq!(
        oldest_now.len(),
        51,
        "the published revision is never pruned"
    );
    assert!(oldest_now.contains(&1), "seq 1 is still there");
    let oldest_still: i64 = sqlx::query_scalar("SELECT count(*) FROM revision WHERE id = $1")
        .bind(oldest_published)
        .fetch_one(&db.super_pool)
        .await
        .expect("count the pinned revision");
    assert_eq!(
        oldest_still, 1,
        "the row named by published_revision_id survives"
    );

    // pinned-middle: seq 1 is pruned, the published seq 2 survives.
    let middle_now = revision_seqs(&db, a, pinned_middle).await;
    assert_eq!(middle_now.len(), 51, "52 -> 51: exactly one delete");
    assert!(!middle_now.contains(&1), "the unpinned candidate is pruned");
    let middle_still: i64 = sqlx::query_scalar("SELECT count(*) FROM revision WHERE id = $1")
        .bind(middle_published)
        .fetch_one(&db.super_pool)
        .await
        .expect("count the published revision");
    assert_eq!(
        middle_still, 1,
        "the published row inside the window survives"
    );

    // Governed-asset revisions are untouched: 200 rows, every seq.
    let governed: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM revision
          WHERE tenant_id = $1 AND entity_type = 'governed_asset' AND entity_id = $2",
    )
    .bind(a.as_uuid())
    .bind(governed_entity)
    .fetch_one(&db.super_pool)
    .await
    .expect("count governed revisions");
    assert_eq!(governed, 200, "governed-asset revisions are never pruned");

    // B is untouched, and A's second run is a no-op.
    assert_eq!(revision_seqs(&db, b, b_model).await.len(), 51);
    let b_run_still: i64 =
        sqlx::query_scalar("SELECT count(*) FROM model_validation_run WHERE id = $1")
            .bind(b_run)
            .fetch_one(&db.super_pool)
            .await
            .expect("count B's run");
    assert_eq!(b_run_still, 1);

    let deleted = conveyor_store::prune::model_revision_prune(
        &db.runtime,
        a,
        conveyor_store::prune::MODEL_REVISION_KEEP,
        conveyor_store::prune::PRUNE_BATCH,
    )
    .await
    .expect("second model.prune");
    assert_eq!(deleted, 0, "a second run finds nothing past the cut-off");

    let a_after: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM revision WHERE tenant_id = $1 AND entity_type = 'model'",
    )
    .bind(a.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("count A revisions");
    assert_eq!(
        a_after,
        a_before - 2,
        "exactly two model revisions were pruned"
    );
}

#[tokio::test]
async fn document_revision_prune_keeps_the_newest_50_per_document() {
    let db = common::TestDb::fresh().await;
    let (a, b) = tenants(&db).await;
    let first = Uuid::now_v7();
    let second = Uuid::now_v7();
    seed_revisions(&db, a, "document", first, 60).await;
    seed_revisions(&db, a, "document", second, 10).await;
    seed_revisions(&db, b, "document", first, 60).await;

    let deleted = conveyor_store::prune::document_revision_prune(
        &db.runtime,
        a,
        conveyor_store::prune::DOCUMENT_REVISION_KEEP,
        conveyor_store::prune::PRUNE_BATCH,
    )
    .await
    .expect("document.prune");
    assert_eq!(deleted, 10, "only the older ten of the long history");

    let a_seqs: Vec<i32> = sqlx::query_scalar(
        "SELECT seq FROM revision
          WHERE tenant_id = $1 AND entity_type = 'document' AND entity_id = $2
          ORDER BY seq",
    )
    .bind(a.as_uuid())
    .bind(first)
    .fetch_all(&db.super_pool)
    .await
    .expect("read A document revisions");
    assert_eq!(a_seqs.len(), 50);
    assert_eq!(a_seqs.first(), Some(&11));
    let short: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM revision
          WHERE tenant_id = $1 AND entity_type = 'document' AND entity_id = $2",
    )
    .bind(a.as_uuid())
    .bind(second)
    .fetch_one(&db.super_pool)
    .await
    .expect("count the short history");
    assert_eq!(short, 10, "a history under the bound is untouched");
    let other: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM revision WHERE tenant_id = $1 AND entity_type = 'document'",
    )
    .bind(b.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("count B");
    assert_eq!(other, 60, "another tenant is untouched");

    let again = conveyor_store::prune::document_revision_prune(
        &db.runtime,
        a,
        conveyor_store::prune::DOCUMENT_REVISION_KEEP,
        conveyor_store::prune::PRUNE_BATCH,
    )
    .await
    .expect("second document.prune");
    assert_eq!(again, 0, "a second run finds nothing past the cut-off");
}

#[tokio::test]
async fn validation_run_prune_expires_by_age_and_a_pruned_revision_leaves_a_null_link() {
    let db = common::TestDb::fresh().await;
    let (a, b) = tenants(&db).await;

    let model = seed_model(&db, a, "validate-me").await;
    let revisions = seed_revisions(&db, a, "model", model, 51).await;
    let prunable = revisions[0].1;

    let old_run = seed_validation_run(&db, a, model, Some(prunable), "91 days").await;
    let fresh_run = seed_validation_run(&db, a, model, Some(prunable), "1 hour").await;

    let b_model = seed_model(&db, b, "b-model").await;
    let b_run = seed_validation_run(&db, b, b_model, None, "91 days").await;

    worker::run_kind(
        &db.runtime,
        &config(),
        None,
        a,
        "validation.prune",
        &json!({}),
    )
    .await
    .expect("validation.prune for A");

    let old_left: i64 =
        sqlx::query_scalar("SELECT count(*) FROM model_validation_run WHERE id = $1")
            .bind(old_run)
            .fetch_one(&db.super_pool)
            .await
            .expect("count the old run");
    let fresh_left: i64 =
        sqlx::query_scalar("SELECT count(*) FROM model_validation_run WHERE id = $1")
            .bind(fresh_run)
            .fetch_one(&db.super_pool)
            .await
            .expect("count the fresh run");
    let b_left: i64 = sqlx::query_scalar("SELECT count(*) FROM model_validation_run WHERE id = $1")
        .bind(b_run)
        .fetch_one(&db.super_pool)
        .await
        .expect("count B's run");
    println!("validation.prune(A): old={old_left} fresh={fresh_left} b={b_left}");
    assert_eq!(old_left, 0, "a 91-day-old run is pruned");
    assert_eq!(fresh_left, 1, "a one-hour-old run is not");
    assert_eq!(
        b_left, 1,
        "B's old run is untouched: the prune ran in A's scope"
    );

    // Prune the revision the fresh run names. 0010's ON DELETE SET NULL must keep the run
    // readable with a NULL link instead of failing the delete (0009's NO ACTION would have
    // refused it) or taking the run with it.
    worker::run_kind(&db.runtime, &config(), None, a, "model.prune", &json!({}))
        .await
        .expect("model.prune for A");
    assert!(
        !revision_seqs(&db, a, model).await.contains(&1),
        "the referenced revision is gone"
    );
    let fresh: Option<Option<Uuid>> =
        sqlx::query_scalar("SELECT revision_id FROM model_validation_run WHERE id = $1")
            .bind(fresh_run)
            .fetch_optional(&db.super_pool)
            .await
            .expect("read the fresh run");
    assert_eq!(
        fresh,
        Some(None),
        "the run survives with revision_id IS NULL"
    );

    // B's own prune does delete B's run: it survived A's run because of the tenant scope,
    // not because the row was unprunable.
    worker::run_kind(
        &db.runtime,
        &config(),
        None,
        b,
        "validation.prune",
        &json!({}),
    )
    .await
    .expect("validation.prune for B");
    let b_left: i64 = sqlx::query_scalar("SELECT count(*) FROM model_validation_run WHERE id = $1")
        .bind(b_run)
        .fetch_one(&db.super_pool)
        .await
        .expect("count B's run");
    assert_eq!(b_left, 0, "B's own prune removes B's old run");
}

#[tokio::test]
async fn publish_still_publishes_and_write_head_revision_writes_a_draft() {
    let db = common::TestDb::fresh().await;
    let (a, _) = tenants(&db).await;
    let model = seed_model(&db, a, "frozen").await;

    let current = {
        let mut tx = begin_scoped(&db.runtime, a).await.expect("scope");
        let record = get_model_tx(&mut tx, a, model)
            .await
            .expect("read model")
            .expect("exists");
        tx.commit().await.expect("commit");
        record
    };
    assert_eq!(
        current.version.get(),
        1,
        "a freshly seeded model is version 1"
    );

    // publish_model_tx keeps its contract: published status, the pointer, and a supersede
    // when a later publish runs.
    let first = {
        let mut tx = begin_scoped(&db.runtime, a).await.expect("scope");
        let outcome = publish_model_tx(&mut tx, a, model, current.version, None)
            .await
            .expect("first publish");
        tx.commit().await.expect("commit");
        outcome
    };
    assert_eq!(first.seq, 1);
    assert_eq!(first.model.head_revision, 1);
    assert_eq!(first.model.published_revision_id, Some(first.revision_id));
    assert_eq!(first.content_hash.len(), 64, "content_hash is sha-256 hex");

    let after_first = {
        let mut tx = begin_scoped(&db.runtime, a).await.expect("scope");
        let record = get_model_tx(&mut tx, a, model)
            .await
            .expect("read model")
            .expect("exists");
        tx.commit().await.expect("commit");
        record
    };
    assert_eq!(after_first.version.get(), 2);

    // write_head_revision_tx writes a DRAFT at the next dense seq and advances
    // `head_revision` without moving `published_revision_id` or superseding anything.
    let draft = {
        let mut tx = begin_scoped(&db.runtime, a).await.expect("scope");
        let outcome = write_head_revision_tx(&mut tx, a, model, after_first.version, None)
            .await
            .expect("write head revision");
        tx.commit().await.expect("commit");
        outcome
    };
    assert_eq!(draft.seq, 2, "the draft takes the next dense seq");
    assert_eq!(draft.model.head_revision, 2, "head_revision advances");
    assert_eq!(
        draft.model.published_revision_id,
        Some(first.revision_id),
        "the published pointer does not move"
    );

    let statuses: Vec<(i32, Uuid, String, String)> = sqlx::query_as(
        "SELECT seq, id, status, label FROM revision
          WHERE tenant_id = $1 AND entity_type = 'model' AND entity_id = $2
          ORDER BY seq",
    )
    .bind(a.as_uuid())
    .bind(model)
    .fetch_all(&db.super_pool)
    .await
    .expect("read the revisions");
    assert_eq!(
        statuses,
        vec![
            (
                1,
                first.revision_id,
                "published".to_owned(),
                "published".to_owned()
            ),
            (2, draft.revision_id, "draft".to_owned(), "draft".to_owned()),
        ],
        "the import draft is not a publication and the published revision is untouched"
    );

    // A later publish supersedes the first published revision and moves the pointer.
    let after_draft = {
        let mut tx = begin_scoped(&db.runtime, a).await.expect("scope");
        let record = get_model_tx(&mut tx, a, model)
            .await
            .expect("read model")
            .expect("exists");
        tx.commit().await.expect("commit");
        record
    };
    assert_eq!(after_draft.version.get(), 3);
    let second = {
        let mut tx = begin_scoped(&db.runtime, a).await.expect("scope");
        let outcome = publish_model_tx(&mut tx, a, model, after_draft.version, None)
            .await
            .expect("second publish");
        tx.commit().await.expect("commit");
        outcome
    };
    assert_eq!(second.seq, 3);
    assert_eq!(second.model.published_revision_id, Some(second.revision_id));

    let statuses: Vec<(i32, String)> = sqlx::query_as(
        "SELECT seq, status FROM revision
          WHERE tenant_id = $1 AND entity_type = 'model' AND entity_id = $2
          ORDER BY seq",
    )
    .bind(a.as_uuid())
    .bind(model)
    .fetch_all(&db.super_pool)
    .await
    .expect("read the revisions");
    assert_eq!(
        statuses,
        vec![
            (1, "superseded".to_owned()),
            (2, "draft".to_owned()),
            (3, "published".to_owned()),
        ],
        "publish supersedes the previous published revision; the draft is left alone"
    );
}

async fn stub(status: StatusCode, body: &'static str) -> String {
    let app = Router::new().route(
        "/licenses/active",
        get(move || async move { (status, body) }),
    );
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("addr");
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("stub");
    });
    format!("http://{addr}")
}

#[tokio::test]
async fn licence_sync_writes_the_local_row_and_maps_absence_to_unknown() {
    let db = common::TestDb::fresh().await;
    let (a, _) = tenants(&db).await;

    let base = stub(
        StatusCode::OK,
        r#"{"active":true,"status":"active","expires_at":"2099-01-01T00:00:00Z"}"#,
    )
    .await;
    let client = LicenceSyncClient::new(&base).expect("client");
    let config = Config::from_lookup(|key| match key {
        "LICENCES_BASE_URL" => Some(base.clone()),
        _ => None,
    })
    .expect("config");
    worker::run_kind(
        &db.runtime,
        &config,
        Some(&client),
        a,
        "licence.sync",
        &json!({}),
    )
    .await
    .expect("licence.sync");
    let row: (String, Option<chrono::DateTime<chrono::Utc>>) =
        sqlx::query_as("SELECT status, expires_at FROM app_licence WHERE tenant_id = $1")
            .bind(a.as_uuid())
            .fetch_one(&db.super_pool)
            .await
            .expect("the synced row");
    println!("licence.sync -> {row:?}");
    assert_eq!(row.0, "active");
    assert!(row.1.is_some());

    // A 404 means "no active licence": the local row becomes unknown, never active.
    let missing = stub(StatusCode::NOT_FOUND, "{}").await;
    let client = LicenceSyncClient::new(&missing).expect("client");
    worker::run_kind(
        &db.runtime,
        &config,
        Some(&client),
        a,
        "licence.sync",
        &json!({}),
    )
    .await
    .expect("licence.sync on 404");
    let status: String = sqlx::query_scalar("SELECT status FROM app_licence WHERE tenant_id = $1")
        .bind(a.as_uuid())
        .fetch_one(&db.super_pool)
        .await
        .expect("row");
    assert_eq!(status, "unknown");
}

#[tokio::test]
async fn licence_sync_without_a_client_and_an_unknown_kind_are_permanent_failures() {
    let db = common::TestDb::fresh().await;
    let (a, _) = tenants(&db).await;

    let failure = worker::run_kind(&db.runtime, &config(), None, a, "licence.sync", &json!({}))
        .await
        .expect_err("unconfigured licence sync");
    assert!(failure.permanent, "{failure}");
    assert!(failure.message.contains("LICENCES_BASE_URL"), "{failure}");

    let failure = worker::run_kind(&db.runtime, &config(), None, a, "no.such.kind", &json!({}))
        .await
        .expect_err("an unknown kind");
    assert!(
        failure.permanent,
        "an unknown kind never retries: {failure}"
    );
    assert!(failure.message.contains("unknown job kind"), "{failure}");
}

#[tokio::test]
async fn the_worker_seeds_and_materialises_schedules_once() {
    let db = common::TestDb::fresh().await;
    let (a, b) = tenants(&db).await;

    let inserted = schedule::seed_defaults(&db.runtime)
        .await
        .expect("seed defaults");
    // The seed covers every ACTIVE tenant, not just the two this fixture creates: the kata
    // tenant is seeded by 0113_kata_tenant.sql and is active like any other.
    let active = conveyor_store::tenants::active_ids(&db.runtime)
        .await
        .expect("the active tenants");
    assert_eq!(
        inserted,
        active.len() * DEFAULT_SCHEDULES.len(),
        "every active tenant is seeded"
    );

    // The seed seats every row on its cron's next occurrence — a clock boundary. A run that
    // straddles one makes the whole every-minute set due (the #637/#639 class, measured here at
    // 00:35:00.36 on a merge queue) and swamps the single job this test is about. Park the set,
    // then make exactly one row due; the subject stays the concurrent claim, not the cron
    // arithmetic.
    sqlx::query("UPDATE schedule SET next_run_at = now() + interval '1 day' WHERE tenant_id = $1")
        .bind(a.as_uuid())
        .execute(&db.super_pool)
        .await
        .expect("park every seeded schedule");

    sqlx::query(
        "UPDATE schedule SET next_run_at = now() - interval '1 second'
          WHERE tenant_id = $1 AND kind = 'event.prune'",
    )
    .bind(a.as_uuid())
    .execute(&db.super_pool)
    .await
    .expect("make it due");

    let now = chrono::Utc::now();
    let (left, right) = tokio::join!(
        schedule::materialise(&db.runtime, a, now),
        schedule::materialise(&db.runtime, a, now)
    );
    let left = left.expect("left");
    let right = right.expect("right");
    println!("concurrent materialise: left={left:?} right={right:?}");
    assert_eq!(left.len() + right.len(), 1, "exactly one job");
    let b_jobs: i64 = sqlx::query_scalar("SELECT count(*) FROM job WHERE tenant_id = $1")
        .bind(b.as_uuid())
        .fetch_one(&db.super_pool)
        .await
        .expect("count B jobs");
    assert_eq!(b_jobs, 0, "B had no due schedule");
}

#[test]
fn the_default_schedule_set_is_the_maintenance_kinds() {
    let kinds: Vec<&str> = DEFAULT_SCHEDULES.iter().map(|(kind, _)| *kind).collect();
    assert_eq!(
        kinds,
        vec![
            "event.prune",
            "job.prune",
            // The three rules §6 stated and nothing produced until 0012.
            "action_invocation.prune",
            "run.prune",
            "delivery.prune",
            // S08's retention producers (data-architecture §2.4 and §5.3).
            "model.prune",
            "validation.prune",
            "idempotency.sweep",
            "licence.sync",
            // #1768: re-mint the sealed upstream tokens before their 60-minute cap.
            "upstream_token.refresh",
            // S06's 60 s sweepers, each a schedule row rather than a timer (CONTRACT §7).
            "card.lease_sweep",
            "run.reap",
            // S19 Part B's eval driver pair (its slice's steps 8–9) and Part C's trace retention.
            "eval.run.tick",
            "eval.reap",
            "eval.prune",
            // S16 W8: the inference ledger and the prompt audit's retention producers.
            "inference_call.prune",
            "prompt_audit.prune",
            "approval.expire",
            "approval.closed.emit",
            // S07: a draft intake unresolved after 24 h is expired in place.
            "project_request.timeout",
            // S06d: multicast the interaction, then close the losing recipients.
            "interaction.dispatch",
            "interaction.close",
            // S10's copilot pair: the streaming-turn reap and the proposal sweep.
            "copilot.turn.reap",
            "copilot.proposal.sweep",
            "benchmark.reap",
            // #144: deletes the objects an abandoned runner attempt left behind. Polling a live
            // one is not a cron — it rides the job's own deferred row.
            "runner.reap",
            // #2377 U2: the book campaign ticks — due is `card.start_at`, not the cron.
            "book.followup.run",
            "book.downloads.expire",
            "book.coaching.reap",
            // C7 — the tranche/programme driver.
            "tranche.advance",
            // #4618: undecided held website enquiries are erased after 90 days.
            "lead.held.sweep"
        ]
    );
}

/// A log the test can read back.
#[derive(Clone, Default)]
struct LogBuffer(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);

impl std::io::Write for LogBuffer {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().expect("log buffer").extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// #4618: the job reaches the erasure through the worker's own dispatch, for one tenant only. An
/// enquiry nobody was told about stays, and the log warns because this tenant has no people.
///
/// @verify=LEADRET.16
#[tokio::test]
async fn lead_held_sweep_erases_only_announced_enquiries_of_its_tenant_and_warns() {
    let db = common::TestDb::fresh().await;
    let (a, b) = tenants(&db).await;
    for (tenant, days, announced) in [(a, 92, true), (a, 91, false), (a, 89, true), (b, 91, true)] {
        sqlx::query(
            "INSERT INTO lead_held_enquiry
                 (tenant_id, source, reason, address, content, content_sha256, created_at,
                  expiry_notice_at)
             VALUES ($1, 'site', 'source_limit', 'ada@example.com',
                     '{\"name\": \"n\", \"message\": \"m\", \"meta\": {}}'::jsonb, 'hash',
                     now() - make_interval(days => $2),
                     CASE WHEN $3 THEN now() - interval '8 days' END)",
        )
        .bind(tenant.as_uuid())
        .bind(days)
        .bind(announced)
        .execute(&db.super_pool)
        .await
        .expect("seed a held enquiry");
    }

    let log = LogBuffer::default();
    let writer = log.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || writer.clone())
        .with_ansi(false)
        .finish();
    let guard = tracing::subscriber::set_default(subscriber);
    worker::run_kind(
        &db.runtime,
        &config_retention_on(),
        None,
        a,
        "lead.held.sweep",
        &json!({}),
    )
    .await
    .expect("lead.held.sweep for A");
    drop(guard);

    let rows: Vec<(Uuid, String, Option<String>)> = sqlx::query_as(
        "SELECT tenant_id, status, address FROM lead_held_enquiry ORDER BY tenant_id, created_at",
    )
    .fetch_all(&db.super_pool)
    .await
    .expect("read the enquiries");
    let of = |tenant: TenantId| -> Vec<(&str, bool)> {
        rows.iter()
            .filter(|row| row.0 == tenant.as_uuid())
            .map(|row| (row.1.as_str(), row.2.is_some()))
            .collect()
    };
    assert_eq!(of(a), [("expired", false), ("held", true), ("held", true)]);
    assert_eq!(of(b), [("held", true)], "the other tenant is untouched");

    let log = String::from_utf8(log.0.lock().expect("log buffer").clone()).expect("utf-8");
    assert!(
        log.contains("WARN") && log.contains("nobody who may decide has an open web inbox"),
        "{log}"
    );
    assert!(!log.contains("ada@example.com"), "{log}");
}

/// Seed one held enquiry `days` old with an optional `expiry_notice_at` this many days ago.
async fn seed_held_sweep_row(
    db: &common::TestDb,
    tenant: TenantId,
    days: i32,
    noticed_days_ago: Option<i32>,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO lead_held_enquiry
             (tenant_id, source, reason, address, content, content_sha256, created_at,
              expiry_notice_at)
         VALUES ($1, 'site', 'source_limit', 'ada@example.com',
                 '{\"name\": \"n\", \"message\": \"m\", \"meta\": {}}'::jsonb, 'hash',
                 now() - make_interval(days => $2),
                 CASE WHEN $3::int IS NOT NULL
                      THEN now() - make_interval(days => $3::int) END)
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(days)
    .bind(noticed_days_ago)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a held enquiry")
}

/// #4618: with the switch off the worker sweep deletes nothing, counts what it would delete and
/// logs the count only; every row keeps its address and its notice time.
///
/// @verify=LEADRET.20
#[tokio::test]
async fn lead_held_sweep_off_counts_and_logs_but_deletes_nothing() {
    let db = common::TestDb::fresh().await;
    let (a, _b) = tenants(&db).await;
    let due = seed_held_sweep_row(&db, a, 92, Some(8)).await;
    let unannounced = seed_held_sweep_row(&db, a, 92, None).await;
    let too_young = seed_held_sweep_row(&db, a, 89, Some(8)).await;

    let log = LogBuffer::default();
    let writer = log.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || writer.clone())
        .with_ansi(false)
        .finish();
    let guard = tracing::subscriber::set_default(subscriber);
    worker::run_kind(
        &db.runtime,
        &config(),
        None,
        a,
        "lead.held.sweep",
        &json!({}),
    )
    .await
    .expect("lead.held.sweep with the switch off");
    drop(guard);

    type HeldRow = (Uuid, String, Option<String>, Option<chrono::DateTime<Utc>>);
    let rows: Vec<HeldRow> = sqlx::query_as(
        "SELECT id, status, address, expiry_notice_at
           FROM lead_held_enquiry
          WHERE tenant_id = $1",
    )
    .bind(a.as_uuid())
    .fetch_all(&db.super_pool)
    .await
    .expect("read the enquiries");
    assert_eq!(rows.len(), 3);
    for (id, status, address, notice) in &rows {
        assert_eq!(status, "held", "row {id} stays undecided");
        assert_eq!(
            address.as_deref(),
            Some("ada@example.com"),
            "row {id} keeps its address"
        );
        if *id == unannounced {
            assert!(notice.is_none(), "off mode never sets expiry_notice_at");
        } else {
            assert!(notice.is_some(), "row {id} keeps its old notice time");
        }
    }
    assert!(rows.iter().any(|row| row.0 == due));
    assert!(rows.iter().any(|row| row.0 == too_young));

    let log = String::from_utf8(log.0.lock().expect("log buffer").clone()).expect("utf-8");
    assert!(log.contains("retention off, nothing deleted"), "{log}");
    assert!(log.contains("would_expire=1"), "{log}");
    assert!(!log.contains("erased after 90 days"), "{log}");
    assert!(!log.contains("ada@example.com"), "{log}");
}

/// #4618: off then on deletes nothing that was not announced with a date at least 7 days earlier;
/// once a dated notice is 7 days old, the sweep erases the enquiry.
///
/// @verify=LEADRET.21
#[tokio::test]
async fn lead_held_sweep_off_then_on_deletes_nothing_until_a_dated_notice_is_a_week_old() {
    let db = common::TestDb::fresh().await;
    let (a, _b) = tenants(&db).await;
    let id = seed_held_sweep_row(&db, a, 92, None).await;

    worker::run_kind(
        &db.runtime,
        &config(),
        None,
        a,
        "lead.held.sweep",
        &json!({}),
    )
    .await
    .expect("lead.held.sweep with the switch off");
    let row = |db: &common::TestDb, id: Uuid| {
        let pool = db.super_pool.clone();
        async move {
            sqlx::query_as::<_, (String, Option<String>, Option<chrono::DateTime<Utc>>)>(
                "SELECT status, address, expiry_notice_at FROM lead_held_enquiry WHERE id = $1",
            )
            .bind(id)
            .fetch_one(&pool)
            .await
            .expect("read the enquiry")
        }
    };
    let (status, address, notice) = row(&db, id).await;
    assert_eq!(status, "held");
    assert_eq!(address.as_deref(), Some("ada@example.com"));
    assert_eq!(notice, None, "an off-mode sweep sets no notice time");

    // The switch is turned on: the first on-run still deletes nothing (no dated notice exists;
    // this tenant has no deciders, so its dated notice cannot be delivered yet).
    worker::run_kind(
        &db.runtime,
        &config_retention_on(),
        None,
        a,
        "lead.held.sweep",
        &json!({}),
    )
    .await
    .expect("lead.held.sweep switched on");
    let (status, address, notice) = row(&db, id).await;
    assert_eq!(status, "held", "the first on-run deletes nothing");
    assert_eq!(address.as_deref(), Some("ada@example.com"));
    assert_eq!(notice, None, "nobody could be told, so no notice time");

    // A dated notice is now 7 days old: the enquiry is erased.
    sqlx::query(
        "UPDATE lead_held_enquiry SET expiry_notice_at = now() - interval '7 days' WHERE id = $1",
    )
    .bind(id)
    .execute(&db.super_pool)
    .await
    .expect("age the dated notice");
    worker::run_kind(
        &db.runtime,
        &config_retention_on(),
        None,
        a,
        "lead.held.sweep",
        &json!({}),
    )
    .await
    .expect("lead.held.sweep erases the dated enquiry");
    let (status, address, notice) = row(&db, id).await;
    assert_eq!(status, "expired");
    assert_eq!(address, None);
    assert!(notice.is_some(), "the row keeps its notice time");
}

/// #4618: only an explicit exact truthy `CONVEYOR_LEAD_RETENTION_APPLY` deletes. With the
/// variable absent, empty or a misspelled/unknown value the sweep deletes nothing and logs the
/// would-delete count only; `1` and `true` (trimmed, case-insensitive) delete as before.
///
/// @verify=LEADRET.22
#[tokio::test]
async fn lead_held_sweep_deletes_only_for_an_explicitly_truthy_switch() {
    let db = common::TestDb::fresh().await;
    let cases: [(&str, Option<&str>, bool); 13] = [
        ("absent", None, false),
        ("empty", Some(""), false),
        ("blank", Some("   "), false),
        ("ture", Some("ture"), false),
        ("aply", Some("aply"), false),
        ("yes1", Some("yes1"), false),
        ("off", Some("off"), false),
        ("0", Some("0"), false),
        ("false", Some("false"), false),
        ("no", Some("no"), false),
        ("1", Some("1"), true),
        ("true", Some("true"), true),
        (" TRUE ", Some(" TRUE "), true),
    ];
    for (index, (label, value, deletes)) in cases.iter().enumerate() {
        let value = *value;
        let deletes = *deletes;
        let tenant: Uuid =
            sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ($1, $2) RETURNING id")
                .bind(format!("retention-{index}"))
                .bind(format!("Retention {label}"))
                .fetch_one(&db.super_pool)
                .await
                .expect("seed a tenant");
        let tenant = TenantId::from_uuid(tenant).expect("non-nil");
        let id = seed_held_sweep_row(&db, tenant, 92, Some(8)).await;
        let config = Config::from_lookup(|key| {
            if key == "CONVEYOR_LEAD_RETENTION_APPLY" {
                value.map(str::to_owned)
            } else {
                None
            }
        })
        .expect("a config");
        let log = LogBuffer::default();
        let writer = log.clone();
        let subscriber = tracing_subscriber::fmt()
            .with_writer(move || writer.clone())
            .with_ansi(false)
            .finish();
        let guard = tracing::subscriber::set_default(subscriber);
        worker::run_kind(
            &db.runtime,
            &config,
            None,
            tenant,
            "lead.held.sweep",
            &json!({}),
        )
        .await
        .expect("lead.held.sweep");
        drop(guard);
        let (status, address): (String, Option<String>) =
            sqlx::query_as("SELECT status, address FROM lead_held_enquiry WHERE id = $1")
                .bind(id)
                .fetch_one(&db.super_pool)
                .await
                .expect("read the enquiry");
        let log = String::from_utf8(log.0.lock().expect("log buffer").clone()).expect("utf-8");
        if deletes {
            assert_eq!(
                status, "expired",
                "{label}: an explicit truthy value deletes"
            );
            assert_eq!(address, None, "{label}");
            assert!(log.contains("erased after 90 days"), "{label}: {log}");
        } else {
            assert_eq!(status, "held", "{label}: nothing is deleted while off");
            assert_eq!(address.as_deref(), Some("ada@example.com"), "{label}");
            assert!(
                log.contains("lead: retention off, nothing deleted"),
                "{label}: {log}"
            );
            assert!(log.contains("would_expire=1"), "{label}: {log}");
            assert!(!log.contains("erased after 90 days"), "{label}: {log}");
        }
    }
}

/// `JobFailure` must be displayable: the worker logs it into `last_error`.
#[test]
fn job_failure_messages_are_stable() {
    let retryable = JobFailure::retryable("temporary");
    assert!(!retryable.permanent);
    assert_eq!(retryable.message, "temporary");
    assert_eq!(retryable.to_string(), "temporary");
}

// ── the three retention rules `0012` gave a producer ────────────────────────────────────────────────
//
// Each fixture is raw SQL as the SUPERUSER with an explicit age, so the test measures the RULE and not
// the clock. Every prune runs through `worker::run_kind`, i.e. the same dispatch arm production uses.

/// One tenant plus the project a `run` needs. `tenants()` above seeds only tenants.
async fn seed_project(db: &common::TestDb, tenant: TenantId, key: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, project_type_code)
         VALUES ($1, $2, $2, 'delivery') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(key)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a project")
}

/// Seed the minimal board/list/type/card chain a `work_package_memory` or a
/// `coach_interruption` fixture needs.
async fn seed_card(db: &common::TestDb, tenant: TenantId, project: Uuid, slug: &str) -> Uuid {
    let board: Uuid = sqlx::query_scalar(
        "INSERT INTO board (tenant_id, project_id, name, position)
         VALUES ($1, $2, $3, 0) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(project)
    .bind(format!("Prune board {slug}"))
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a board");
    let list: Uuid = sqlx::query_scalar(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         VALUES ($1, $2, 'Active', 1024, 'active') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(board)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a list");
    let card_type: Uuid = sqlx::query_scalar(
        "INSERT INTO card_type (tenant_id, code, label)
         VALUES ($1, $2, 'Feature') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(format!("feature-{slug}"))
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a card type");
    sqlx::query_scalar(
        "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, position)
         VALUES ($1, $2, $3, $4, $5, 1024) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(board)
    .bind(list)
    .bind(card_type)
    .bind(format!("Prune card {slug}"))
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a card")
}

#[tokio::test]
async fn action_invocation_prune_keeps_the_window_and_the_other_tenant() {
    let db = common::TestDb::fresh().await;
    let (a, b) = tenants(&db).await;

    let old = sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO action_invocation (tenant_id, action, input_hash, outcome, created_at)
         VALUES ($1, 'cards.get', 'x', 'ok', now() - interval '31 days') RETURNING id",
    )
    .bind(a.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("seed an old invocation");
    let fresh = sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO action_invocation (tenant_id, action, input_hash, outcome)
         VALUES ($1, 'cards.get', 'x', 'ok') RETURNING id",
    )
    .bind(a.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a fresh invocation");
    let foreign = sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO action_invocation (tenant_id, action, input_hash, outcome, created_at)
         VALUES ($1, 'cards.get', 'x', 'ok', now() - interval '31 days') RETURNING id",
    )
    .bind(b.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("seed B's old invocation");

    worker::run_kind(
        &db.runtime,
        &config(),
        None,
        a,
        "action_invocation.prune",
        &json!({}),
    )
    .await
    .expect("action_invocation.prune for A");

    let left = |id: Uuid| {
        let pool = db.super_pool.clone();
        async move {
            sqlx::query_scalar::<_, i64>("SELECT count(*) FROM action_invocation WHERE id = $1")
                .bind(id)
                .fetch_one(&pool)
                .await
                .expect("count")
        }
    };
    assert_eq!(left(old).await, 0, "a 31-day-old invocation is pruned");
    assert_eq!(left(fresh).await, 1, "a fresh invocation stays");
    assert_eq!(
        left(foreign).await,
        1,
        "B's old invocation is untouched: the prune ran in A's scope"
    );
}

#[tokio::test]
async fn action_invocation_prune_keeps_a_cited_laya_invocation() {
    let db = common::TestDb::fresh().await;
    let (a, _b) = tenants(&db).await;

    let policy = sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO decision_policy (tenant_id, kind, threshold, fail_policy, action)
         VALUES ($1, 'prune.laya', 0.5, 'closed', 'block') RETURNING id",
    )
    .bind(a.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a decision policy");
    let laya_config = sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO laya_inference_config (tenant_id, model_ref)
         VALUES ($1, 'jev-latest') RETURNING id",
    )
    .bind(a.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a laya config");
    let cited = sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO action_invocation (tenant_id, action, input_hash, outcome, created_at)
         VALUES ($1, 'laya.classify', 'fnv1a64:0000000000000000:1', 'ok',
                 now() - interval '31 days') RETURNING id",
    )
    .bind(a.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("seed the cited invocation");
    let uncited = sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO action_invocation (tenant_id, action, input_hash, outcome, created_at)
         VALUES ($1, 'laya.classify', 'fnv1a64:0000000000000001:1', 'ok',
                 now() - interval '31 days') RETURNING id",
    )
    .bind(a.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("seed an uncited invocation");
    // The L1 decision cites `cited`: its provenance must outlive the trace window.
    sqlx::query(
        "INSERT INTO decision
             (tenant_id, kind, rung, answer, input_hash, confidence, policy_id, policy_version,
              laya_config_id, laya_config_version, actor_kind, laya_invocation_id,
              laya_request_hash, laya_response_hash)
         VALUES ($1, 'prune.laya', 'laya', 'accepted', repeat('a', 64), 0.9, $2, 1, $3, 1,
                 'system', $4, 'fnv1a64:0000000000000000:1', repeat('b', 64))",
    )
    .bind(a.as_uuid())
    .bind(policy)
    .bind(laya_config)
    .bind(cited)
    .execute(&db.super_pool)
    .await
    .expect("seed the laya decision");

    worker::run_kind(
        &db.runtime,
        &config(),
        None,
        a,
        "action_invocation.prune",
        &json!({}),
    )
    .await
    .expect("action_invocation.prune for A");

    let left = |id: Uuid| {
        let pool = db.super_pool.clone();
        async move {
            sqlx::query_scalar::<_, i64>("SELECT count(*) FROM action_invocation WHERE id = $1")
                .bind(id)
                .fetch_one(&pool)
                .await
                .expect("count")
        }
    };
    assert_eq!(
        left(cited).await,
        1,
        "an invocation a laya decision cites is its provenance, not a prunable trace"
    );
    assert_eq!(
        left(uncited).await,
        0,
        "an uncited 31-day-old invocation is pruned"
    );
}

#[tokio::test]
async fn run_prune_detaches_the_approval_and_skips_a_pending_gate() {
    let db = common::TestDb::fresh().await;
    let (a, b) = tenants(&db).await;
    let project = seed_project(&db, a, "run-prune").await;
    let b_project = seed_project(&db, b, "run-prune-b").await;

    let seed_run = |tenant: TenantId, project: Uuid, status: &'static str, age: &'static str| {
        let pool = db.super_pool.clone();
        async move {
            sqlx::query_scalar::<_, Uuid>(
                "INSERT INTO run (tenant_id, project_id, status, started_at, finished_at, \
                                  created_at, updated_at)
                 VALUES ($1, $2, $3, now() - $4::interval, now() - $4::interval,
                         now() - $4::interval, now() - $4::interval) RETURNING id",
            )
            .bind(tenant.as_uuid())
            .bind(project)
            .bind(status)
            .bind(age)
            .fetch_one(&pool)
            .await
            .expect("seed a run")
        }
    };

    let old = seed_run(a, project, "succeeded", "181 days").await;
    let fresh = seed_run(a, project, "succeeded", "1 hour").await;
    let live = seed_run(a, project, "running", "181 days").await;
    let foreign = seed_run(b, b_project, "succeeded", "181 days").await;

    // An answered gate on the old run, and a pending gate on the live one.
    let approval = sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO approval (tenant_id, run_id, gate, kind, status)
         VALUES ($1, $2, 'review', 'single', 'approved') RETURNING id",
    )
    .bind(a.as_uuid())
    .bind(old)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed an answered approval");
    // A pending gate on a TERMINAL run is the anomaly the prune must refuse to resolve for us.
    let terminal_pending = seed_run(a, project, "failed", "181 days").await;
    sqlx::query(
        "INSERT INTO approval (tenant_id, run_id, gate, kind, status)
         VALUES ($1, $2, 'review', 'single', 'pending')",
    )
    .bind(a.as_uuid())
    .bind(terminal_pending)
    .execute(&db.super_pool)
    .await
    .expect("seed a pending approval on an old run");

    worker::run_kind(&db.runtime, &config(), None, a, "run.prune", &json!({}))
        .await
        .expect("run.prune for A");

    let count_run = |id: Uuid| {
        let pool = db.super_pool.clone();
        async move {
            sqlx::query_scalar::<_, i64>("SELECT count(*) FROM run WHERE id = $1")
                .bind(id)
                .fetch_one(&pool)
                .await
                .expect("count")
        }
    };
    assert_eq!(
        count_run(old).await,
        0,
        "a terminal 181-day-old run is pruned"
    );
    assert_eq!(count_run(fresh).await, 1, "a one-hour-old run stays");
    assert_eq!(count_run(live).await, 1, "a running run is never pruned");
    assert_eq!(count_run(foreign).await, 1, "B's old run is untouched");
    assert_eq!(
        count_run(terminal_pending).await,
        1,
        "a terminal run with an unanswered gate is skipped, not pruned"
    );

    // The human decision survives the run it belonged to: 0012 is ON DELETE SET NULL.
    let (linked, status): (Option<Uuid>, String) =
        sqlx::query_as("SELECT run_id, status FROM approval WHERE id = $1")
            .bind(approval)
            .fetch_one(&db.super_pool)
            .await
            .expect("read the approval");
    assert!(linked.is_none(), "the approval is detached, not deleted");
    assert_eq!(status, "approved", "the decision itself is unchanged");
}

#[tokio::test]
async fn run_prune_detaches_children_and_evidence_instead_of_failing_the_fk() {
    let db = common::TestDb::fresh().await;
    let (a, _b) = tenants(&db).await;
    let project = seed_project(&db, a, "run-prune-children").await;
    let card = seed_card(&db, a, project, "interrupted").await;
    let coach_card = seed_card(&db, a, project, "coach").await;

    let old: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, card_id, status, started_at, finished_at,
                          created_at, updated_at)
         VALUES ($1, $2, $3, 'succeeded',
                 now() - interval '181 days', now() - interval '181 days',
                 now() - interval '181 days', now() - interval '181 days')
         RETURNING id",
    )
    .bind(a.as_uuid())
    .bind(project)
    .bind(card)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed an old terminal run");
    let step: Uuid = sqlx::query_scalar(
        "INSERT INTO run_step (tenant_id, run_id, position, action, status)
         VALUES ($1, $2, 1, 'agent.run', 'succeeded') RETURNING id",
    )
    .bind(a.as_uuid())
    .bind(old)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a run step");
    let memory: Uuid = sqlx::query_scalar(
        "INSERT INTO work_package_memory
             (tenant_id, project_id, card_id, run_id, kind, source, body)
         VALUES ($1, $2, $3, $4, 'fact', 'agent', 'a fact from the pruned run')
         RETURNING id",
    )
    .bind(a.as_uuid())
    .bind(project)
    .bind(card)
    .bind(old)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed work_package_memory");
    let decision: Uuid = sqlx::query_scalar(
        "INSERT INTO decision (tenant_id, kind, rung, actor_kind, run_id, run_step_id)
         VALUES ($1, 'run.prune.test', 'rule', 'system', $2, $3) RETURNING id",
    )
    .bind(a.as_uuid())
    .bind(old)
    .bind(step)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a decision");
    let annotation: Uuid = sqlx::query_scalar(
        "INSERT INTO run_annotation (tenant_id, run_id, run_step_id, author_id, body)
         VALUES ($1, $2, $3, $4, 'keep this annotation') RETURNING id",
    )
    .bind(a.as_uuid())
    .bind(old)
    .bind(step)
    .bind(Uuid::now_v7())
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a run annotation");
    let interruption: Uuid = sqlx::query_scalar(
        "INSERT INTO coach_interruption
             (tenant_id, coach_card_id, interrupted_card_id, failed_run_id, signature,
              window_ends_at)
         VALUES ($1, $2, $3, $4, 'sig-run-prune', now() + interval '1 day') RETURNING id",
    )
    .bind(a.as_uuid())
    .bind(coach_card)
    .bind(card)
    .bind(old)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a coach interruption");
    // A fresh child run started from one of the old run's workflow steps. It survives the
    // prune and must be detached with BOTH columns cleared (`run_parent_step_check`).
    let child: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, card_id, parent_run_id, workflow_step_id,
                          status, started_at, finished_at, created_at, updated_at)
         VALUES ($1, $2, $3, $4, $5, 'succeeded',
                 now() - interval '30 minutes', now() - interval '29 minutes',
                 now() - interval '30 minutes', now() - interval '29 minutes')
         RETURNING id",
    )
    .bind(a.as_uuid())
    .bind(project)
    .bind(card)
    .bind(old)
    .bind(step)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a child run");

    worker::run_kind(&db.runtime, &config(), None, a, "run.prune", &json!({}))
        .await
        .expect("run.prune must not fail on the NO ACTION FKs");

    let count = |sql: &'static str, id: Uuid| {
        let pool = db.super_pool.clone();
        async move {
            sqlx::query_scalar::<_, i64>(sql)
                .bind(id)
                .fetch_one(&pool)
                .await
                .expect("count")
        }
    };
    assert_eq!(
        count("SELECT count(*) FROM run WHERE id = $1", old).await,
        0,
        "the old terminal run is pruned"
    );
    assert_eq!(
        count("SELECT count(*) FROM run_step WHERE id = $1", step).await,
        0,
        "run_step is owned by the run and cascades"
    );

    let memory_run: Option<Uuid> =
        sqlx::query_scalar("SELECT run_id FROM work_package_memory WHERE id = $1")
            .bind(memory)
            .fetch_one(&db.super_pool)
            .await
            .expect("read work_package_memory");
    assert!(
        memory_run.is_none(),
        "the card's memory survives with its run link detached"
    );

    let (dec_run, dec_step): (Option<Uuid>, Option<Uuid>) =
        sqlx::query_as("SELECT run_id, run_step_id FROM decision WHERE id = $1")
            .bind(decision)
            .fetch_one(&db.super_pool)
            .await
            .expect("read decision");
    assert!(
        dec_run.is_none() && dec_step.is_none(),
        "the decision survives with both run links detached"
    );

    let (ann_run, ann_step): (Option<Uuid>, Option<Uuid>) =
        sqlx::query_as("SELECT run_id, run_step_id FROM run_annotation WHERE id = $1")
            .bind(annotation)
            .fetch_one(&db.super_pool)
            .await
            .expect("read run_annotation");
    assert!(
        ann_run.is_none() && ann_step.is_none(),
        "the annotation survives with both run links detached"
    );

    let (failed_run, trigger_kind): (Option<Uuid>, String) =
        sqlx::query_as("SELECT failed_run_id, trigger_kind FROM coach_interruption WHERE id = $1")
            .bind(interruption)
            .fetch_one(&db.super_pool)
            .await
            .expect("read coach_interruption");
    assert!(failed_run.is_none(), "the interruption survives detached");
    assert_eq!(
        trigger_kind, "failed_run",
        "the cause is history and stays on the detached interruption"
    );

    let (child_parent, child_step, child_status): (Option<Uuid>, Option<Uuid>, String) =
        sqlx::query_as("SELECT parent_run_id, workflow_step_id, status FROM run WHERE id = $1")
            .bind(child)
            .fetch_one(&db.super_pool)
            .await
            .expect("read the surviving child run");
    assert!(
        child_parent.is_none(),
        "the child run is detached from its parent"
    );
    assert!(
        child_step.is_none(),
        "workflow_step_id is cleared with parent_run_id so the check holds"
    );
    assert_eq!(
        child_status, "succeeded",
        "the child run itself is untouched"
    );
}

/// A live child under an old terminal parent makes the parent ineligible: `run.prune` skips it
/// instead of detaching a live child into a second live root (which would violate `uq_run_live`,
/// since the card already has a live root), and the surviving evidence of another tenant is
/// never detached by this tenant's prune.
#[tokio::test]
async fn run_prune_skips_a_parent_with_a_running_child_and_leaves_other_tenants_evidence() {
    let db = common::TestDb::fresh().await;
    let (a, b) = tenants(&db).await;
    let project = seed_project(&db, a, "run-prune-live-child").await;
    let card = seed_card(&db, a, project, "live-child").await;
    let b_project = seed_project(&db, b, "run-prune-live-child-b").await;
    let b_card = seed_card(&db, b, b_project, "live-child-b").await;

    let seed_old_run = |tenant: TenantId, project: Uuid, card: Uuid| {
        let pool = db.super_pool.clone();
        async move {
            sqlx::query_scalar::<_, Uuid>(
                "INSERT INTO run (tenant_id, project_id, card_id, status, started_at, finished_at,
                                  created_at, updated_at)
                 VALUES ($1, $2, $3, 'succeeded',
                         now() - interval '181 days', now() - interval '181 days',
                         now() - interval '181 days', now() - interval '181 days')
                 RETURNING id",
            )
            .bind(tenant.as_uuid())
            .bind(project)
            .bind(card)
            .fetch_one(&pool)
            .await
            .expect("seed an old terminal run")
        }
    };

    let old_parent = seed_old_run(a, project, card).await;
    let old_evidence = seed_old_run(a, project, card).await;
    let b_old = seed_old_run(b, b_project, b_card).await;

    let process: Uuid = sqlx::query_scalar(
        "INSERT INTO process (tenant_id, key, title)
         VALUES ($1, 'prune-live-child', 'Prune live child') RETURNING id",
    )
    .bind(a.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("seed process");
    let process_step: Uuid = sqlx::query_scalar(
        "INSERT INTO process_step (tenant_id, process_id, position, kind)
         VALUES ($1, $2, 1, 'call') RETURNING id",
    )
    .bind(a.as_uuid())
    .bind(process)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed process step");
    let live_child: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, card_id, parent_run_id, step_id, status, depth)
         VALUES ($1, $2, $3, $4, $5, 'running', 1) RETURNING id",
    )
    .bind(a.as_uuid())
    .bind(project)
    .bind(card)
    .bind(old_parent)
    .bind(process_step)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a running child under the old parent");
    // The card already has a live root: detaching the running child from its old parent would
    // turn it into a second live root and violate `uq_run_live`.
    let live_root: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, card_id, status, depth)
         VALUES ($1, $2, $3, 'running', 0) RETURNING id",
    )
    .bind(a.as_uuid())
    .bind(project)
    .bind(card)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed the card's existing live root");

    let a_memory: Uuid = sqlx::query_scalar(
        "INSERT INTO work_package_memory
             (tenant_id, project_id, card_id, run_id, kind, source, body)
         VALUES ($1, $2, $3, $4, 'fact', 'agent', 'memory of the pruned run')
         RETURNING id",
    )
    .bind(a.as_uuid())
    .bind(project)
    .bind(card)
    .bind(old_evidence)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed A's evidence memory");
    let b_memory: Uuid = sqlx::query_scalar(
        "INSERT INTO work_package_memory
             (tenant_id, project_id, card_id, run_id, kind, source, body)
         VALUES ($1, $2, $3, $4, 'fact', 'agent', 'memory of the other tenant run')
         RETURNING id",
    )
    .bind(b.as_uuid())
    .bind(b_project)
    .bind(b_card)
    .bind(b_old)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed B's evidence memory");

    worker::run_kind(&db.runtime, &config(), None, a, "run.prune", &json!({}))
        .await
        .expect("run.prune for A");

    let count_run = |id: Uuid| {
        let pool = db.super_pool.clone();
        async move {
            sqlx::query_scalar::<_, i64>("SELECT count(*) FROM run WHERE id = $1")
                .bind(id)
                .fetch_one(&pool)
                .await
                .expect("count run")
        }
    };
    assert_eq!(
        count_run(old_parent).await,
        1,
        "the old parent with a running child is skipped"
    );
    let (child_status, child_parent): (String, Option<Uuid>) =
        sqlx::query_as("SELECT status, parent_run_id FROM run WHERE id = $1")
            .bind(live_child)
            .fetch_one(&db.super_pool)
            .await
            .expect("read the running child");
    assert_eq!(child_status, "running");
    assert_eq!(
        child_parent,
        Some(old_parent),
        "the running child keeps its parent link"
    );
    assert_eq!(
        count_run(live_root).await,
        1,
        "the card's existing live root is untouched"
    );
    assert_eq!(
        count_run(old_evidence).await,
        0,
        "the eligible old run is pruned"
    );
    let a_memory_run: Option<Uuid> =
        sqlx::query_scalar("SELECT run_id FROM work_package_memory WHERE id = $1")
            .bind(a_memory)
            .fetch_one(&db.super_pool)
            .await
            .expect("read A's evidence memory");
    assert!(
        a_memory_run.is_none(),
        "A's surviving evidence is detached from its pruned run"
    );
    assert_eq!(
        count_run(b_old).await,
        1,
        "the other tenant's old run is untouched"
    );
    let b_memory_run: Option<Uuid> =
        sqlx::query_scalar("SELECT run_id FROM work_package_memory WHERE id = $1")
            .bind(b_memory)
            .fetch_one(&db.super_pool)
            .await
            .expect("read B's evidence memory");
    assert_eq!(
        b_memory_run,
        Some(b_old),
        "the other tenant's evidence keeps its run link"
    );
}

/// The worker's `run.prune` dispatch deletes every eligible old run and skips an old terminal
/// run with a pending gate together with its evidence. Batching itself is covered by the store
/// test with a batch of one (`crates/store/tests/s16_prune.rs`).
#[tokio::test]
async fn run_prune_worker_dispatch_deletes_old_runs_and_skips_a_pending_gate_with_its_evidence() {
    let db = common::TestDb::fresh().await;
    let (a, _b) = tenants(&db).await;
    let project = seed_project(&db, a, "run-prune-dispatch").await;
    let card = seed_card(&db, a, project, "dispatch").await;

    let mut old_ids = Vec::new();
    for _ in 0..5 {
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO run (tenant_id, project_id, card_id, status, started_at, finished_at,
                              created_at, updated_at)
             VALUES ($1, $2, $3, 'succeeded',
                     now() - interval '181 days', now() - interval '181 days',
                     now() - interval '181 days', now() - interval '181 days')
             RETURNING id",
        )
        .bind(a.as_uuid())
        .bind(project)
        .bind(card)
        .fetch_one(&db.super_pool)
        .await
        .expect("seed an old terminal run");
        sqlx::query(
            "INSERT INTO run_step (tenant_id, run_id, position, action, status)
             VALUES ($1, $2, 1, 'agent.run', 'succeeded')",
        )
        .bind(a.as_uuid())
        .bind(id)
        .execute(&db.super_pool)
        .await
        .expect("seed a run step");
        sqlx::query(
            "INSERT INTO work_package_memory
                 (tenant_id, project_id, card_id, run_id, kind, source, body)
             VALUES ($1, $2, $3, $4, 'fact', 'agent', 'memory from a pruned run')",
        )
        .bind(a.as_uuid())
        .bind(project)
        .bind(card)
        .bind(id)
        .execute(&db.super_pool)
        .await
        .expect("seed work_package_memory");
        old_ids.push(id);
    }

    // An old terminal run with a pending gate is skipped, and none of its evidence is
    // detached or deleted.
    let pending_run: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, card_id, status, started_at, finished_at,
                          created_at, updated_at)
         VALUES ($1, $2, $3, 'failed',
                 now() - interval '181 days', now() - interval '181 days',
                 now() - interval '181 days', now() - interval '181 days')
         RETURNING id",
    )
    .bind(a.as_uuid())
    .bind(project)
    .bind(card)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a pending-gated old run");
    sqlx::query(
        "INSERT INTO approval (tenant_id, run_id, gate, kind, status)
         VALUES ($1, $2, 'review', 'single', 'pending')",
    )
    .bind(a.as_uuid())
    .bind(pending_run)
    .execute(&db.super_pool)
    .await
    .expect("seed a pending approval");
    let pending_step: Uuid = sqlx::query_scalar(
        "INSERT INTO run_step (tenant_id, run_id, position, action, status)
         VALUES ($1, $2, 1, 'agent.run', 'failed') RETURNING id",
    )
    .bind(a.as_uuid())
    .bind(pending_run)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed the pending run's step");
    let pending_memory: Uuid = sqlx::query_scalar(
        "INSERT INTO work_package_memory
             (tenant_id, project_id, card_id, run_id, kind, source, body)
         VALUES ($1, $2, $3, $4, 'fact', 'agent', 'memory of the gated run')
         RETURNING id",
    )
    .bind(a.as_uuid())
    .bind(project)
    .bind(card)
    .bind(pending_run)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed the pending run's memory");
    let pending_decision: Uuid = sqlx::query_scalar(
        "INSERT INTO decision (tenant_id, kind, rung, actor_kind, run_id, run_step_id)
         VALUES ($1, 'run.prune.pending', 'rule', 'system', $2, $3) RETURNING id",
    )
    .bind(a.as_uuid())
    .bind(pending_run)
    .bind(pending_step)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed the pending run's decision");
    let pending_annotation: Uuid = sqlx::query_scalar(
        "INSERT INTO run_annotation (tenant_id, run_id, run_step_id, author_id, body)
         VALUES ($1, $2, $3, $4, 'annotation on the gated run') RETURNING id",
    )
    .bind(a.as_uuid())
    .bind(pending_run)
    .bind(pending_step)
    .bind(Uuid::now_v7())
    .fetch_one(&db.super_pool)
    .await
    .expect("seed the pending run's annotation");
    let pending_interruption: Uuid = sqlx::query_scalar(
        "INSERT INTO coach_interruption
             (tenant_id, coach_card_id, interrupted_card_id, failed_run_id, signature,
              window_ends_at)
         VALUES ($1, $2, $3, $4, 'sig-run-prune-pending', now() + interval '1 day')
         RETURNING id",
    )
    .bind(a.as_uuid())
    .bind(card)
    .bind(card)
    .bind(pending_run)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed the pending run's interruption");

    worker::run_kind(&db.runtime, &config(), None, a, "run.prune", &json!({}))
        .await
        .expect("run.prune through the worker dispatch");

    let survives = |sql: &'static str, id: Uuid| {
        let pool = db.super_pool.clone();
        async move {
            sqlx::query_scalar::<_, i64>(sql)
                .bind(id)
                .fetch_one(&pool)
                .await
                .expect("count")
        }
    };
    for id in &old_ids {
        assert_eq!(
            survives("SELECT count(*) FROM run WHERE id = $1", *id).await,
            0,
            "every eligible old run is deleted by the worker-dispatched prune"
        );
    }
    assert_eq!(
        survives("SELECT count(*) FROM run WHERE id = $1", pending_run).await,
        1,
        "the terminal run with a pending gate is skipped"
    );
    assert_eq!(
        survives("SELECT count(*) FROM run_step WHERE id = $1", pending_step).await,
        1,
        "the skipped run's step is untouched"
    );
    let memory_run: Option<Uuid> =
        sqlx::query_scalar("SELECT run_id FROM work_package_memory WHERE id = $1")
            .bind(pending_memory)
            .fetch_one(&db.super_pool)
            .await
            .expect("read gated memory");
    assert_eq!(
        memory_run,
        Some(pending_run),
        "the skipped run's memory keeps its link"
    );
    let (dec_run, dec_step): (Option<Uuid>, Option<Uuid>) =
        sqlx::query_as("SELECT run_id, run_step_id FROM decision WHERE id = $1")
            .bind(pending_decision)
            .fetch_one(&db.super_pool)
            .await
            .expect("read gated decision");
    assert_eq!((dec_run, dec_step), (Some(pending_run), Some(pending_step)));
    let (ann_run, ann_step): (Option<Uuid>, Option<Uuid>) =
        sqlx::query_as("SELECT run_id, run_step_id FROM run_annotation WHERE id = $1")
            .bind(pending_annotation)
            .fetch_one(&db.super_pool)
            .await
            .expect("read gated annotation");
    assert_eq!((ann_run, ann_step), (Some(pending_run), Some(pending_step)));
    let failed_run: Option<Uuid> =
        sqlx::query_scalar("SELECT failed_run_id FROM coach_interruption WHERE id = $1")
            .bind(pending_interruption)
            .fetch_one(&db.super_pool)
            .await
            .expect("read gated interruption");
    assert_eq!(failed_run, Some(pending_run));
}

#[tokio::test]
async fn delivery_prune_keeps_live_states_and_the_other_tenant() {
    let db = common::TestDb::fresh().await;
    let (a, b) = tenants(&db).await;

    let seed = |tenant: TenantId, state: &'static str, age: &'static str| {
        let pool = db.super_pool.clone();
        async move {
            let tenant = tenant.as_uuid();
            let message: Uuid = sqlx::query_scalar(
                "INSERT INTO message (tenant_id, channel_kind, body) VALUES ($1, 'web', 'x') \
                 RETURNING id",
            )
            .bind(tenant)
            .fetch_one(&pool)
            .await
            .expect("seed a message");
            sqlx::query_scalar::<_, Uuid>(
                "INSERT INTO delivery (tenant_id, message_id, channel_kind, recipient_ref, state, \
                                       created_at, updated_at)
                 VALUES ($1, $2, 'web', $3, $4, now() - $5::interval, now() - $5::interval) \
                 RETURNING id",
            )
            .bind(tenant)
            .bind(message)
            .bind(format!("user-{state}-{age}-{tenant}"))
            .bind(state)
            .bind(age)
            .fetch_one(&pool)
            .await
            .expect("seed a delivery")
        }
    };

    let old_delivered = seed(a, "delivered", "31 days").await;
    let old_failed = seed(a, "failed", "31 days").await;
    let fresh = seed(a, "delivered", "1 hour").await;
    let pending = seed(a, "pending", "31 days").await;
    let sent = seed(a, "sent", "31 days").await;
    let foreign = seed(b, "delivered", "31 days").await;

    worker::run_kind(
        &db.runtime,
        &config(),
        None,
        a,
        "delivery.prune",
        &json!({}),
    )
    .await
    .expect("delivery.prune for A");

    let count = |id: Uuid| {
        let pool = db.super_pool.clone();
        async move {
            sqlx::query_scalar::<_, i64>("SELECT count(*) FROM delivery WHERE id = $1")
                .bind(id)
                .fetch_one(&pool)
                .await
                .expect("count")
        }
    };
    assert_eq!(
        count(old_delivered).await,
        0,
        "a terminal delivery past 30 days is pruned"
    );
    assert_eq!(count(old_failed).await, 0, "failed is terminal too");
    assert_eq!(count(fresh).await, 1, "a one-hour-old delivery stays");
    assert_eq!(
        count(pending).await,
        1,
        "pending is the drainer's queue, never pruned"
    );
    assert_eq!(count(sent).await, 1, "sent is still live, never pruned");
    assert_eq!(count(foreign).await, 1, "B's old delivery is untouched");
}

/// One eval → eval_version → eval_run chain for a tenant, returning the run id a trace names.
async fn seed_eval_run(pool: &PgPool, tenant: TenantId) -> Uuid {
    let eval_id: Uuid = sqlx::query_scalar(
        "INSERT INTO eval (tenant_id, name, subject_kind, entry_action)
         VALUES ($1, 'prune fixture', 'completions', 'eval.runs.start') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(pool)
    .await
    .expect("seed an eval");
    let version_id: Uuid = sqlx::query_scalar(
        "INSERT INTO eval_version (tenant_id, eval_id, version, digest)
         VALUES ($1, $2, 1, 'sha256:prune-fixture') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(eval_id)
    .fetch_one(pool)
    .await
    .expect("seed an eval version");
    sqlx::query_scalar(
        "INSERT INTO eval_run (tenant_id, eval_id, version_id, variant)
         VALUES ($1, $2, $3, 'baseline') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(eval_id)
    .bind(version_id)
    .fetch_one(pool)
    .await
    .expect("seed an eval run")
}

#[tokio::test]
async fn eval_prune_removes_old_traces_and_keeps_fresh_ones_in_its_tenant_only() {
    let db = common::TestDb::fresh().await;
    let (a, b) = tenants(&db).await;
    // Migration 0251 closed eval_trace.eval_run_id with a tenant-composite FK to eval_run:
    // every trace now names a real run row.
    let a_run = seed_eval_run(&db.super_pool, a).await;
    let b_run = seed_eval_run(&db.super_pool, b).await;

    let seed = |tenant: TenantId, run_id: Uuid, age_days: i64, rep: i32| {
        let pool = db.super_pool.clone();
        async move {
            let id: Uuid = sqlx::query_scalar(
                "INSERT INTO eval_trace (tenant_id, eval_run_id, case_id, rep, turns, sha256, bytes, created_at)
                 VALUES ($1, $2, $3, $4, '[{\"role\":\"user\",\"content\":\"hi\"}]', 'h', 4,
                         now() - make_interval(days => $5))
                 RETURNING id",
            )
            .bind(tenant.as_uuid())
            .bind(run_id)
            .bind(Uuid::now_v7())
            .bind(rep)
            .bind(age_days as i32)
            .fetch_one(&pool)
            .await
            .expect("seed an eval trace");
            id
        }
    };
    let a_old = seed(a, a_run, 91, 0).await;
    let a_fresh = seed(a, a_run, 1, 1).await;
    let b_old = seed(b, b_run, 91, 0).await;

    worker::run_kind(&db.runtime, &config(), None, a, "eval.prune", &json!({}))
        .await
        .expect("eval.prune for A");

    let count = |id: Uuid| {
        let pool = db.super_pool.clone();
        async move {
            sqlx::query_scalar::<_, i64>("SELECT count(*) FROM eval_trace WHERE id = $1")
                .bind(id)
                .fetch_one(&pool)
                .await
                .expect("count")
        }
    };
    assert_eq!(count(a_old).await, 0, "a 91-day-old transcript is pruned");
    assert_eq!(count(a_fresh).await, 1, "a one-day-old transcript stays");
    assert_eq!(
        count(b_old).await,
        1,
        "B's old transcript is untouched: the prune is tenant-scoped"
    );
}

#[tokio::test]
async fn s16_prunes_are_scheduled_and_delete_only_the_callers_tenant() {
    use conveyor_store::prune::{INFERENCE_CALL_RETENTION_DAYS, PROMPT_AUDIT_RETENTION_DAYS};

    let db = common::TestDb::fresh().await;
    let (a, b) = tenants(&db).await;
    schedule::seed_defaults(&db.runtime)
        .await
        .expect("seed the default schedules");
    // Same boundary hazard as `the_worker_seeds_and_materialises_schedules_once`: seat the set in
    // the future so only the two kinds this test makes due can materialise.
    sqlx::query("UPDATE schedule SET next_run_at = now() + interval '1 day' WHERE tenant_id = $1")
        .bind(a.as_uuid())
        .execute(&db.super_pool)
        .await
        .expect("park every seeded schedule");

    let seed_inference = |tenant: TenantId, age: i64| {
        let pool = db.super_pool.clone();
        async move {
            sqlx::query_scalar::<_, Uuid>(
                "INSERT INTO inference_call (tenant_id, caller_kind, model, created_at)
                 VALUES ($1, 'other', 'stub-model', now() - make_interval(days => $2))
                 RETURNING id",
            )
            .bind(tenant.as_uuid())
            .bind(age as i32)
            .fetch_one(&pool)
            .await
            .expect("seed an inference call")
        }
    };
    let seed_audit = |tenant: TenantId, age: i64| {
        let pool = db.super_pool.clone();
        async move {
            sqlx::query_scalar::<_, Uuid>(
                "INSERT INTO prompt_audit
                     (tenant_id, scope, target_model, prompt_ref, status, created_at, updated_at)
                 VALUES ($1, '{\"surfaces\":[\"copilot\"]}', 'audit-model',
                         'prompt_audit@1', 'succeeded',
                         now() - make_interval(days => $2), now() - make_interval(days => $2))
                 RETURNING id",
            )
            .bind(tenant.as_uuid())
            .bind(age as i32)
            .fetch_one(&pool)
            .await
            .expect("seed a prompt audit")
        }
    };

    let a_old_call = seed_inference(a, INFERENCE_CALL_RETENTION_DAYS + 1).await;
    let a_fresh_call = seed_inference(a, 1).await;
    let b_old_call = seed_inference(b, INFERENCE_CALL_RETENTION_DAYS + 1).await;
    let a_old_audit = seed_audit(a, PROMPT_AUDIT_RETENTION_DAYS + 1).await;
    let a_fresh_audit = seed_audit(a, 1).await;
    let b_old_audit = seed_audit(b, PROMPT_AUDIT_RETENTION_DAYS + 1).await;

    // The scheduler half: both rows are now due for A and materialise exactly one job each.
    sqlx::query(
        "UPDATE schedule SET next_run_at = now() - interval '1 second'
          WHERE tenant_id = $1 AND kind IN ('inference_call.prune', 'prompt_audit.prune')",
    )
    .bind(a.as_uuid())
    .execute(&db.super_pool)
    .await
    .expect("make both S16 schedules due");
    let created = schedule::materialise(&db.runtime, a, Utc::now())
        .await
        .expect("materialise the due schedules");
    assert_eq!(
        created.len(),
        2,
        "inference_call.prune and prompt_audit.prune are both installed and due"
    );

    // The dispatch half: the worker's own arms apply retention in A's tenant scope only.
    worker::run_kind(
        &db.runtime,
        &config(),
        None,
        a,
        "inference_call.prune",
        &json!({}),
    )
    .await
    .expect("inference_call.prune for A");
    worker::run_kind(
        &db.runtime,
        &config(),
        None,
        a,
        "prompt_audit.prune",
        &json!({}),
    )
    .await
    .expect("prompt_audit.prune for A");

    let exists = |table: &'static str, id: Uuid| {
        let pool = db.super_pool.clone();
        async move {
            let sql = format!("SELECT count(*) FROM {table} WHERE id = $1");
            sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(sql))
                .bind(id)
                .fetch_one(&pool)
                .await
                .expect("count")
        }
    };
    assert_eq!(
        exists("inference_call", a_old_call).await,
        0,
        "A's old call is pruned"
    );
    assert_eq!(
        exists("inference_call", a_fresh_call).await,
        1,
        "A's fresh call stays"
    );
    assert_eq!(
        exists("inference_call", b_old_call).await,
        1,
        "B's old call is untouched: the prune ran in A's tenant scope"
    );
    assert_eq!(
        exists("prompt_audit", a_old_audit).await,
        0,
        "A's old audit is pruned"
    );
    assert_eq!(
        exists("prompt_audit", a_fresh_audit).await,
        1,
        "A's fresh audit stays"
    );
    assert_eq!(
        exists("prompt_audit", b_old_audit).await,
        1,
        "B's old audit is untouched"
    );
}
