//! #2423 — `proof::list_for_tenant_tx`: the catalogue's bounded, tenant-scoped read.
//!
//! `cargo test -p conveyor-store --test proof_list`.
//!
//! The superuser writes the fixtures (it bypasses RLS, the positive control); every assertion
//! runs as `conveyor_runtime` in a tenant-scoped transaction, which is the production read path.
//! The point of the query is that it is NOT subject-scoped — it reads the whole tenant newest
//! first — so the cross-tenant assertion is the one that matters.

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::TenantId;
use conveyor_store::{begin_scoped, proof};

/// 64 hex characters, as every digest check on the table requires.
fn digest(seed: char) -> String {
    seed.to_string().repeat(64)
}

/// Insert one certificate for `tenant` as the superuser, bypassing RLS.
async fn seed_proof(
    pool: &sqlx::PgPool,
    tenant: uuid::Uuid,
    subject: uuid::Uuid,
    seed: char,
    grade: &str,
    created_at: &str,
) -> uuid::Uuid {
    sqlx::query_scalar(
        "INSERT INTO proof (tenant_id, subject_type, subject_id, spec_name, spec_sha256,
                            facts_canonical, facts_sha256, lean_source, theorem, trust, verdict,
                            computation_time_ms, idempotency_key, certificate_sha256,
                            link_grade, link, created_at)
         VALUES ($1, 'card', $2, 'spec.md', $3,
                 '{\"cards\":[]}', $3, 'theorem delivery : True := by trivial', 'delivery',
                 'kernel', 'proven', 12.5, $4, $5, $6, $7, $8::timestamptz)
         RETURNING id",
    )
    .bind(tenant)
    .bind(subject)
    .bind(digest('f'))
    .bind(format!("invocation-{seed}"))
    .bind(digest(seed))
    .bind(grade)
    .bind(serde_json::json!({"kind": "lake_build", "ref": format!("sha256:{seed}")}))
    .bind(created_at)
    .fetch_one(pool)
    .await
    .expect("seed proof")
}

#[tokio::test]
async fn proof_list_for_tenant_is_scoped_bounded_and_newest_first() {
    let db = support::TestDb::fresh().await;
    let a = support::seed_tenant(&db.super_pool, "proof-list-a").await;
    let b = support::seed_tenant(&db.super_pool, "proof-list-b").await;
    let tenant_a = TenantId::from_uuid(a.tenant).expect("non-nil");
    let tenant_b = TenantId::from_uuid(b.tenant).expect("non-nil");

    // A has three certificates with all three grades; B has one that A must never see.
    seed_proof(
        &db.super_pool,
        a.tenant,
        a.card,
        'a',
        "assumed",
        "2026-12-13T00:00:01Z",
    )
    .await;
    seed_proof(
        &db.super_pool,
        a.tenant,
        a.card,
        'b',
        "traced",
        "2026-12-13T00:00:02Z",
    )
    .await;
    seed_proof(
        &db.super_pool,
        a.tenant,
        a.card,
        'c',
        "extracted",
        "2026-12-13T00:00:03Z",
    )
    .await;
    let b_proof = seed_proof(
        &db.super_pool,
        b.tenant,
        b.card,
        'd',
        "assumed",
        "2026-12-13T00:00:09Z",
    )
    .await;

    let mut tx = begin_scoped(&db.runtime, tenant_a)
        .await
        .expect("scope a transaction to A");

    // Newest first: the extracted row written at :03 precedes the assumed row at :01.
    let rows = proof::list_for_tenant_tx(&mut tx, tenant_a, 200)
        .await
        .expect("list A's certificates");
    assert_eq!(
        rows.len(),
        3,
        "A must see exactly its own three certificates"
    );
    assert_eq!(
        rows.iter()
            .map(|row| row.link_grade.as_str())
            .collect::<Vec<_>>(),
        ["extracted", "traced", "assumed"],
        "the catalogue is newest first with each row's recorded grade"
    );
    assert!(
        rows.iter().all(|row| row.id != b_proof),
        "B's certificate must never appear in A's catalogue"
    );

    // Bounded: the limit is honoured, and `0` clamps to the newest row rather than an empty set.
    let two = proof::list_for_tenant_tx(&mut tx, tenant_a, 2)
        .await
        .expect("list two");
    assert_eq!(two.len(), 2, "the limit bounds the read");
    let none = proof::list_for_tenant_tx(&mut tx, tenant_a, 0)
        .await
        .expect("list the clamped zero");
    assert_eq!(none.len(), 1, "0 clamps to 1, never an empty catalogue");
    assert_eq!(
        none[0].link_grade, "extracted",
        "the newest row is the one returned"
    );

    // Over the ceiling clamps to 200; with three rows that is all three.
    let all = proof::list_for_tenant_tx(&mut tx, tenant_a, u16::MAX)
        .await
        .expect("list the clamped maximum");
    assert_eq!(
        all.len(),
        3,
        "u16::MAX clamps to 200, so all three rows return"
    );
    tx.rollback().await.expect("roll back the read scope");

    // B's scope is the mirror image: exactly its own certificate.
    let mut tx = begin_scoped(&db.runtime, tenant_b)
        .await
        .expect("scope a transaction to B");
    let b_rows = proof::list_for_tenant_tx(&mut tx, tenant_b, 200)
        .await
        .expect("list B's certificates");
    assert_eq!(b_rows.len(), 1, "B sees exactly its own certificate");
    assert_eq!(b_rows[0].id, b_proof);
    tx.rollback().await.expect("roll back the read scope");
}
