//! The published-document list is body-free (#4715 P2), and the body readers return the same
//! bytes the full projection held.
//!
//! `cargo test -p conveyor-store --test integration document_published`.

use crate::common;

use chrono::{DateTime, TimeZone, Utc};
use conveyor_domain::TenantId;
use conveyor_store as store;
use conveyor_store::begin_scoped_read_only;
use conveyor_store::document::DocumentRecord;
use serde_json::{Value, json};
use uuid::Uuid;

/// One published-output fixture: two text bodies (one large), one byte-backed output, one
/// unpublished draft, one inactive row, one unhashed byte row, and another tenant's output.
struct Fixture {
    a: Uuid,
    b: Uuid,
    c: Uuid,
    draft: Uuid,
    inactive: Uuid,
    other_doc: Uuid,
    body_a: String,
    body_b: String,
    body_other: String,
}

async fn tenants(db: &common::TestDb) -> (TenantId, TenantId) {
    let mut ids = Vec::new();
    for slug in ["published-list", "published-other"] {
        let id: Uuid =
            sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ($1, $2) RETURNING id")
                .bind(slug)
                .bind(format!("Published {slug}"))
                .fetch_one(&db.super_pool)
                .await
                .expect("seed a tenant");
        ids.push(TenantId::from_uuid(id).expect("non-nil tenant"));
    }
    (ids[0], ids[1])
}

#[allow(clippy::too_many_arguments)]
async fn insert_document(
    db: &common::TestDb,
    id: Uuid,
    tenant: TenantId,
    title: &str,
    status: &str,
    body: Option<&str>,
    object_key: Option<&str>,
    content_hash: Option<&str>,
    published_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    meta: &Value,
) {
    sqlx::query(
        "INSERT INTO document (id, tenant_id, project_id, kind, title, status, object_key, \
                               content_hash, body, meta, publishable, category, unit, created_by, \
                               published_at, version, created_at, updated_at) \
         VALUES ($1, $2, NULL, 'document', $3, $4, $5, $6, $7, $8, true, 'evidence', 'T1', NULL, \
                 $9, 1, $10, $10)",
    )
    .bind(id)
    .bind(tenant.as_uuid())
    .bind(title)
    .bind(status)
    .bind(object_key)
    .bind(content_hash)
    .bind(body)
    .bind(meta)
    .bind(published_at)
    .bind(created_at)
    .execute(&db.super_pool)
    .await
    .expect("insert the document fixture");
}

async fn seed(db: &common::TestDb, tenant: TenantId, other: TenantId) -> Fixture {
    let at = |second: u32| -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, second)
            .single()
            .expect("timestamp")
    };
    let body_a = "# Alpha\n\nMünchen — exact bytes for the first published output.\n".to_owned();
    let body_b = format!("# Big\n\n{}\n", "x".repeat(16 * 1024));
    let body_other = "# Other tenant\n\nNot this tenant's output.\n".to_owned();
    let hash = "a".repeat(64);
    let meta = json!({"content_type": "image/png", "size_bytes": 8});

    let a = Uuid::now_v7();
    let b = Uuid::now_v7();
    let c = Uuid::now_v7();
    let draft = Uuid::now_v7();
    let inactive = Uuid::now_v7();
    let unhashed = Uuid::now_v7();
    let other_doc = Uuid::now_v7();

    insert_document(
        db,
        a,
        tenant,
        "Alpha",
        "active",
        Some(&body_a),
        None,
        None,
        Some(at(10)),
        at(1),
        &meta,
    )
    .await;
    insert_document(
        db,
        b,
        tenant,
        "Big body",
        "active",
        Some(&body_b),
        None,
        None,
        Some(at(11)),
        at(2),
        &meta,
    )
    .await;
    insert_document(
        db,
        c,
        tenant,
        "Rendered diagram",
        "active",
        None,
        Some("documents/c"),
        Some(&hash),
        Some(at(12)),
        at(3),
        &meta,
    )
    .await;
    // A draft (never published), an inactive row, and a byte row without a hash: not public.
    insert_document(
        db,
        draft,
        tenant,
        "Draft",
        "active",
        Some("# Draft\n\nUnpublished.\n"),
        None,
        None,
        None,
        at(4),
        &meta,
    )
    .await;
    insert_document(
        db,
        inactive,
        tenant,
        "Rejected",
        "rejected",
        Some("# Rejected\n"),
        None,
        None,
        Some(at(13)),
        at(5),
        &meta,
    )
    .await;
    insert_document(
        db,
        unhashed,
        tenant,
        "Unhashed",
        "active",
        None,
        Some("documents/unhashed"),
        None,
        Some(at(14)),
        at(6),
        &meta,
    )
    .await;
    insert_document(
        db,
        other_doc,
        other,
        "Other",
        "active",
        Some(&body_other),
        None,
        None,
        Some(at(15)),
        at(7),
        &meta,
    )
    .await;

    Fixture {
        a,
        b,
        c,
        draft,
        inactive,
        other_doc,
        body_a,
        body_b,
        body_other,
    }
}

/// QRY.LAT.4: the published-document list projects no body column; the same documents come back
/// in the same order with the same metadata, and the batched body read restores the full rows.
#[tokio::test]
async fn the_published_output_list_projects_no_body_and_keeps_the_same_rows_and_order() {
    let db = common::TestDb::fresh().await;
    let (tenant, other) = tenants(&db).await;
    let fixture = seed(&db, tenant, other).await;

    let mut tx = begin_scoped_read_only(&db.runtime, tenant)
        .await
        .expect("read-only tx");
    let listed = store::document::list_published_outputs_tx(&mut tx, tenant)
        .await
        .expect("list the published outputs");
    let mut hydrated = listed.clone();
    store::document::hydrate_published_output_bodies_tx(&mut tx, tenant, &mut hydrated)
        .await
        .expect("hydrate the bodies in one batch");
    let mut full = Vec::new();
    for record in &listed {
        let row = store::document::get_document_tx(&mut tx, tenant, record.id)
            .await
            .expect("read the full document row")
            .expect("the listed row exists");
        full.push(row);
    }
    tx.rollback().await.expect("rollback");

    let ids: Vec<Uuid> = listed.iter().map(|record| record.id).collect();
    assert_eq!(
        ids,
        vec![fixture.a, fixture.b, fixture.c],
        "only published active outputs with content, oldest first"
    );
    assert!(
        listed.iter().all(|record| record.body.is_none()),
        "the published list selects no body column"
    );
    for (listed_row, full_row) in listed.iter().zip(&full) {
        let mut expected = full_row.clone();
        expected.body = None;
        assert_eq!(
            listed_row, &expected,
            "the list carries the full metadata row with no body"
        );
    }
    assert_eq!(
        hydrated, full,
        "the batched body read restores the exact full published rows"
    );
    assert_eq!(hydrated[0].body.as_deref(), Some(fixture.body_a.as_str()));
    assert_eq!(hydrated[1].body.as_deref(), Some(fixture.body_b.as_str()));
    assert_eq!(
        hydrated[2].body, None,
        "a byte-backed output has no body to hydrate"
    );
}

/// QRY.LAT.5: the single-document body read returns the exact stored bytes for that document and
/// nothing for a draft, an inactive row, a byte-backed row or another tenant's document.
#[tokio::test]
async fn a_single_document_body_read_returns_exactly_the_stored_body() {
    let db = common::TestDb::fresh().await;
    let (tenant, other) = tenants(&db).await;
    let fixture = seed(&db, tenant, other).await;

    let mut tx = begin_scoped_read_only(&db.runtime, tenant)
        .await
        .expect("read-only tx");
    let body_a = store::document::get_published_output_body_tx(&mut tx, tenant, fixture.a)
        .await
        .expect("read the first body");
    assert_eq!(
        body_a.as_deref(),
        Some(fixture.body_a.as_str()),
        "the single-document body read returns the exact stored bytes"
    );
    let body_b = store::document::get_published_output_body_tx(&mut tx, tenant, fixture.b)
        .await
        .expect("read the big body")
        .expect("the big body exists");
    assert_eq!(body_b.len(), fixture.body_b.len());
    assert_eq!(body_b, fixture.body_b);
    assert_eq!(
        store::document::get_published_output_body_tx(&mut tx, tenant, fixture.c)
            .await
            .expect("read the byte-backed row"),
        None
    );
    assert_eq!(
        store::document::get_published_output_body_tx(&mut tx, tenant, fixture.draft)
            .await
            .expect("read the draft"),
        None,
        "an unpublished document has no published body"
    );
    assert_eq!(
        store::document::get_published_output_body_tx(&mut tx, tenant, fixture.inactive)
            .await
            .expect("read the inactive row"),
        None,
        "an inactive document has no published body"
    );
    assert_eq!(
        store::document::get_published_output_body_tx(&mut tx, tenant, fixture.other_doc)
            .await
            .expect("read the foreign id"),
        None,
        "another tenant's document is invisible"
    );

    // Hydrating an empty list is a no-op, and a stray unpublished id receives no body.
    let mut empty: Vec<DocumentRecord> = Vec::new();
    store::document::hydrate_published_output_bodies_tx(&mut tx, tenant, &mut empty)
        .await
        .expect("hydrate nothing");
    assert!(empty.is_empty());
    let mut stray = vec![
        store::document::get_document_tx(&mut tx, tenant, fixture.draft)
            .await
            .expect("read the draft row")
            .expect("the draft exists"),
    ];
    stray[0].body = None;
    store::document::hydrate_published_output_bodies_tx(&mut tx, tenant, &mut stray)
        .await
        .expect("hydrate the stray row");
    assert!(
        stray[0].body.is_none(),
        "hydration reads only published active bodies"
    );
    tx.rollback().await.expect("rollback");

    let mut other_tx = begin_scoped_read_only(&db.runtime, other)
        .await
        .expect("other tenant read-only tx");
    assert_eq!(
        store::document::get_published_output_body_tx(&mut other_tx, other, fixture.other_doc)
            .await
            .expect("read the other tenant's body")
            .as_deref(),
        Some(fixture.body_other.as_str())
    );
    other_tx.rollback().await.expect("rollback");
}
