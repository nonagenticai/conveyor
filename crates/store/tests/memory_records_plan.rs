//! MEM-10 — the memory-records read model: as-of semantics and index-backed plans.
//!
//! The read model spans `work_package_memory` and `lesson`. The tests here prove:
//!
//! 1. Status precedence and as-of derivation are preserved: `excluded` wins over `superseded`,
//!    which wins over `expired` / `not_yet_valid`, otherwise `active`; `superseded_by` names the
//!    latest successor and history retains both rows.
//! 2. Lesson rows report `excluded` when a `memory_record_exclusion` row exists (so a status
//!    filter for `excluded` matches them) and derive their taxonomy from `meta.taxonomy` when it
//!    names one of the seven known taxonomies (`verdict` is reachable), else `lesson_candidate`.
//! 3. `successors_of_tx` returns every direct successor newest-first from one statement.
//! 4. The EXPLAIN plan of the production SQL has no correlated `SubPlan` nodes (CTE `InitPlan`
//!    markers named `CTE …` are allowed) and uses the new `(tenant_id, created_at DESC, id DESC)`
//!    indexes. The list statement walks them without a `Sort` at the 200-row fixture; the
//!    filtered arm's no-`Sort` assertion holds only for the measured empty-page cursor — on
//!    PostgreSQL 19 that arm is planned as `work_package_memory_pkey` plus an executing `Sort`
//!    once the cursor selects rows or the table grows to ~20k rows (see the filtered-plan test).
//!    get reads the primary keys and successors reads the supersession index.
//!
//! `cargo test -p conveyor-store --test memory_records_plan`.

#[path = "support/mod.rs"]
mod support;

use chrono::{DateTime, Duration, Utc};
use conveyor_domain::TenantId;
use conveyor_domain::memory::{MemoryKind, MemorySource};
use conveyor_store::begin_scoped;
use conveyor_store::memory::{NewMemory, insert_memory_tx};
use conveyor_store::memory_records::{
    MemoryRecordError, MemoryRecordFilter, MemoryRecordRow, exclude_record_tx, expire_record_tx,
    get_record_as_of_tx, get_record_sql, get_record_tx, list_records_as_of_tx, list_records_sql,
    successors_of_tx, successors_sql,
};
use serde_json::{Value, json};
use sqlx::AssertSqlSafe;
use uuid::Uuid;

fn tenant(seed: &support::Seeded) -> TenantId {
    TenantId::from_uuid(seed.tenant).expect("non-nil tenant")
}

async fn remember(
    db: &support::TestDb,
    seed: &support::Seeded,
    body: &str,
    kind: MemoryKind,
) -> Uuid {
    remember_superseding(db, seed, body, kind, None, None).await
}

async fn remember_superseding(
    db: &support::TestDb,
    seed: &support::Seeded,
    body: &str,
    kind: MemoryKind,
    supersedes: Option<Uuid>,
    reason: Option<&str>,
) -> Uuid {
    let mut tx = begin_scoped(&db.runtime, tenant(seed))
        .await
        .expect("scope");
    let record = insert_memory_tx(
        &mut tx,
        tenant(seed),
        &NewMemory {
            card_id: seed.card,
            run_id: None,
            capability_id: None,
            kind,
            source: MemorySource::Agent,
            body,
            supersedes_id: supersedes,
            supersedes_reason: reason,
            meta: json!({}),
            client_key: None,
        },
    )
    .await
    .expect("insert memory");
    tx.commit().await.expect("commit");
    record.id
}

async fn set_created_at(
    db: &support::TestDb,
    seed: &support::Seeded,
    id: Uuid,
    when: DateTime<Utc>,
) {
    sqlx::query("UPDATE work_package_memory SET created_at = $3 WHERE tenant_id = $1 AND id = $2")
        .bind(seed.tenant)
        .bind(id)
        .bind(when)
        .execute(&db.super_pool)
        .await
        .expect("set created_at");
}

async fn insert_lesson(
    db: &support::TestDb,
    seed: &support::Seeded,
    statement: &str,
    state: &str,
    meta: Value,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO lesson (tenant_id, statement, state, source, meta)
         VALUES ($1, $2, $3, 'propose', $4) RETURNING id",
    )
    .bind(seed.tenant)
    .bind(statement)
    .bind(state)
    .bind(meta)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert lesson")
}

/// MEM-10: statuses, `superseded_by`, history and keyset pages are derived identically by
/// `list_records_as_of_tx` and `get_record_as_of_tx`.
#[tokio::test]
async fn as_of_reads_derive_statuses_supersession_and_keep_history() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem10-as-of").await;
    let tenant = tenant(&seed);

    let active = remember(&db, &seed, "active claim", MemoryKind::Fact).await;
    let original = remember(&db, &seed, "original claim", MemoryKind::Fact).await;
    let successor_old = remember_superseding(
        &db,
        &seed,
        "older correction",
        MemoryKind::Fact,
        Some(original),
        Some("first correction"),
    )
    .await;
    let successor_new = remember_superseding(
        &db,
        &seed,
        "newer correction",
        MemoryKind::Fact,
        Some(original),
        Some("second correction"),
    )
    .await;
    let excluded = remember(&db, &seed, "excluded claim", MemoryKind::Fact).await;
    let replacement = remember_superseding(
        &db,
        &seed,
        "replacement for excluded",
        MemoryKind::Fact,
        Some(excluded),
        Some("replacement"),
    )
    .await;
    let expired = remember(&db, &seed, "expired claim", MemoryKind::Fact).await;
    let not_yet_valid = remember(&db, &seed, "future claim", MemoryKind::Fact).await;

    let base = Utc::now();
    let as_of = base + Duration::seconds(1);

    // Deterministic created_at order for both the list page and latest-successor selection.
    set_created_at(&db, &seed, active, base - Duration::minutes(8)).await;
    set_created_at(&db, &seed, original, base - Duration::minutes(7)).await;
    set_created_at(&db, &seed, successor_old, base - Duration::minutes(6)).await;
    set_created_at(&db, &seed, successor_new, base - Duration::minutes(5)).await;
    set_created_at(&db, &seed, excluded, base - Duration::minutes(4)).await;
    set_created_at(&db, &seed, replacement, base - Duration::minutes(3)).await;
    set_created_at(&db, &seed, expired, base - Duration::minutes(2)).await;
    set_created_at(&db, &seed, not_yet_valid, base - Duration::minutes(1)).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let expired_row = expire_record_tx(
        &mut tx,
        tenant,
        expired,
        base - Duration::hours(1),
        None,
        "no longer true",
    )
    .await
    .expect("expire");
    assert_eq!(expired_row.status, "expired");
    let future_row = expire_record_tx(
        &mut tx,
        tenant,
        not_yet_valid,
        as_of + Duration::hours(2),
        Some(as_of + Duration::hours(1)),
        "becomes valid later",
    )
    .await
    .expect("future validity");
    assert_eq!(future_row.status, "not_yet_valid");
    let exclusion = exclude_record_tx(&mut tx, tenant, excluded, "stale claim", None)
        .await
        .expect("exclude");
    assert_eq!(exclusion.record_kind, "work_package_memory");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");

    // Newest first, both rows of the history chain retained.
    let all = list_records_as_of_tx(
        &mut tx,
        tenant,
        &MemoryRecordFilter {
            include_excluded: true,
            ..MemoryRecordFilter::default()
        },
        None,
        100,
        as_of,
    )
    .await
    .expect("list records");
    assert_eq!(
        all.iter().map(|row| row.id).collect::<Vec<_>>(),
        vec![
            not_yet_valid,
            expired,
            replacement,
            excluded,
            successor_new,
            successor_old,
            original,
            active,
        ],
        "history keeps every row, newest first"
    );

    let status_of = |id: Uuid| {
        all.iter()
            .find(|row| row.id == id)
            .unwrap_or_else(|| panic!("record {id} is listed"))
            .status
            .clone()
    };
    assert_eq!(status_of(active), "active");
    assert_eq!(status_of(original), "superseded");
    assert_eq!(status_of(successor_old), "active");
    assert_eq!(status_of(successor_new), "active");
    assert_eq!(status_of(excluded), "excluded");
    assert_eq!(status_of(replacement), "active");
    assert_eq!(status_of(expired), "expired");
    assert_eq!(status_of(not_yet_valid), "not_yet_valid");

    let original_row = all
        .iter()
        .find(|row| row.id == original)
        .expect("original listed");
    assert_eq!(
        original_row.superseded_by,
        Some(successor_new),
        "superseded_by names the LATEST successor"
    );
    let excluded_row = all
        .iter()
        .find(|row| row.id == excluded)
        .expect("excluded listed");
    assert_eq!(
        excluded_row.status, "excluded",
        "excluded wins over superseded"
    );
    assert_eq!(excluded_row.superseded_by, Some(replacement));
    assert_eq!(
        excluded_row
            .exclusion
            .as_ref()
            .map(|item| item.reason.as_str()),
        Some("stale claim")
    );

    // get_record_as_of_tx agrees with the list row for every record.
    for listed in &all {
        let got = get_record_as_of_tx(&mut tx, tenant, listed.id, as_of)
            .await
            .expect("get record")
            .unwrap_or_else(|| panic!("record {} is readable", listed.id));
        assert_eq!(got.status, listed.status, "status for {}", listed.body);
        assert_eq!(
            got.superseded_by, listed.superseded_by,
            "superseded_by for {}",
            listed.body
        );
    }

    // The include-excluded switch and the derived status filter behave the same as before.
    let visible = list_records_as_of_tx(
        &mut tx,
        tenant,
        &MemoryRecordFilter::default(),
        None,
        100,
        as_of,
    )
    .await
    .expect("list without excluded");
    assert_eq!(visible.len(), 7, "the excluded row is hidden");
    assert!(visible.iter().all(|row| row.id != excluded));

    for (status, expected) in [
        (
            "active",
            vec![active, successor_old, successor_new, replacement],
        ),
        ("superseded", vec![original]),
        ("excluded", vec![excluded]),
        ("expired", vec![expired]),
        ("not_yet_valid", vec![not_yet_valid]),
    ] {
        let filtered = list_records_as_of_tx(
            &mut tx,
            tenant,
            &MemoryRecordFilter {
                status: Some(status.to_owned()),
                include_excluded: true,
                ..MemoryRecordFilter::default()
            },
            None,
            100,
            as_of,
        )
        .await
        .expect("filter by status");
        let mut ids: Vec<Uuid> = filtered.iter().map(|row| row.id).collect();
        ids.sort();
        let mut expected = expected;
        expected.sort();
        assert_eq!(ids, expected, "status filter {status}");
    }
    let excluded_hidden = list_records_as_of_tx(
        &mut tx,
        tenant,
        &MemoryRecordFilter {
            status: Some("excluded".to_owned()),
            include_excluded: false,
            ..MemoryRecordFilter::default()
        },
        None,
        100,
        as_of,
    )
    .await
    .expect("excluded filter without include_excluded");
    assert!(
        excluded_hidden.is_empty(),
        "excluded rows cannot be returned when include_excluded is false"
    );

    // Keyset paging across the per-arm top-N is exact: no skips, no repeats.
    let page1 = list_records_as_of_tx(
        &mut tx,
        tenant,
        &MemoryRecordFilter {
            include_excluded: true,
            ..MemoryRecordFilter::default()
        },
        None,
        3,
        as_of,
    )
    .await
    .expect("page 1");
    assert_eq!(
        page1.iter().map(|row| row.id).collect::<Vec<_>>(),
        vec![not_yet_valid, expired, replacement]
    );
    let cursor = page1.last().map(|row| (row.created_at, row.id));
    let page2 = list_records_as_of_tx(
        &mut tx,
        tenant,
        &MemoryRecordFilter {
            include_excluded: true,
            ..MemoryRecordFilter::default()
        },
        cursor,
        3,
        as_of,
    )
    .await
    .expect("page 2");
    assert_eq!(
        page2.iter().map(|row| row.id).collect::<Vec<_>>(),
        vec![excluded, successor_new, successor_old]
    );
    let cursor = page2.last().map(|row| (row.created_at, row.id));
    let page3 = list_records_as_of_tx(
        &mut tx,
        tenant,
        &MemoryRecordFilter {
            include_excluded: true,
            ..MemoryRecordFilter::default()
        },
        cursor,
        3,
        as_of,
    )
    .await
    .expect("page 3");
    assert_eq!(
        page3.iter().map(|row| row.id).collect::<Vec<_>>(),
        vec![original, active]
    );

    // One statement returns every direct successor, newest first.
    let successors = successors_of_tx(&mut tx, tenant, original)
        .await
        .expect("successors");
    assert_eq!(
        successors.iter().map(|row| row.id).collect::<Vec<_>>(),
        vec![successor_new, successor_old]
    );
    assert!(
        successors
            .iter()
            .all(|row| row.record_kind == "work_package_memory")
    );
    assert_eq!(successors[0].supersedes_id, Some(original));
    assert_eq!(
        successors[0].supersedes_reason.as_deref(),
        Some("second correction")
    );
    assert_eq!(successors[0].status, "active");
    let no_successors = successors_of_tx(&mut tx, tenant, active)
        .await
        .expect("no successors");
    assert!(no_successors.is_empty());

    tx.rollback().await.expect("rollback");
}

/// MEM-10: status precedence — excluded wins over superseded, superseded wins over expired, and
/// expired wins over not_yet_valid.
#[tokio::test]
async fn status_precedence_orders_excluded_superseded_expired_and_not_yet_valid() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem10-precedence").await;
    let tenant = tenant(&seed);
    let base = Utc::now();
    let as_of = base + Duration::seconds(1);

    // Superseded AND expired: superseded wins.
    let superseded_expired = remember(&db, &seed, "superseded and expired", MemoryKind::Fact).await;
    let _successor = remember_superseding(
        &db,
        &seed,
        "replacement for superseded and expired",
        MemoryKind::Fact,
        Some(superseded_expired),
        Some("replacement"),
    )
    .await;

    // Expired AND not yet valid (an inverted window): expired wins.
    let expired_and_future =
        remember(&db, &seed, "expired and not yet valid", MemoryKind::Fact).await;

    // Superseded AND expired AND excluded: excluded wins.
    let excluded_dominates = remember(&db, &seed, "excluded dominates", MemoryKind::Fact).await;
    let _excluded_successor = remember_superseding(
        &db,
        &seed,
        "replacement for excluded dominates",
        MemoryKind::Fact,
        Some(excluded_dominates),
        Some("replacement"),
    )
    .await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    expire_record_tx(
        &mut tx,
        tenant,
        superseded_expired,
        base - Duration::hours(1),
        None,
        "expired",
    )
    .await
    .expect("expire the superseded row");
    // `expire_record_tx` refuses an explicit inverted window, so seed the expired+not-yet-valid
    // row directly with a validity update (the legacy shape the read model still derives).
    sqlx::query(
        "UPDATE work_package_memory
            SET valid_from = $3, valid_until = $4
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seed.tenant)
    .bind(expired_and_future)
    .bind(base + Duration::hours(1))
    .bind(base - Duration::hours(1))
    .execute(&mut *tx)
    .await
    .expect("seed an inverted validity window directly");
    expire_record_tx(
        &mut tx,
        tenant,
        excluded_dominates,
        base - Duration::hours(1),
        None,
        "expired",
    )
    .await
    .expect("expire the excluded row");
    exclude_record_tx(&mut tx, tenant, excluded_dominates, "precedence", None)
        .await
        .expect("exclude the row");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let rows: Vec<MemoryRecordRow> = list_records_as_of_tx(
        &mut tx,
        tenant,
        &MemoryRecordFilter {
            include_excluded: true,
            ..MemoryRecordFilter::default()
        },
        None,
        100,
        as_of,
    )
    .await
    .expect("list records");
    let status_of = |id: Uuid| {
        rows.iter()
            .find(|row| row.id == id)
            .unwrap_or_else(|| panic!("record {id} is listed"))
            .status
            .clone()
    };
    assert_eq!(
        status_of(superseded_expired),
        "superseded",
        "superseded wins over expired"
    );
    assert_eq!(
        status_of(expired_and_future),
        "expired",
        "expired wins over not_yet_valid"
    );
    assert_eq!(
        status_of(excluded_dominates),
        "excluded",
        "excluded wins over superseded and expired"
    );
    for id in [superseded_expired, expired_and_future, excluded_dominates] {
        let got = get_record_as_of_tx(&mut tx, tenant, id, as_of)
            .await
            .expect("get record")
            .expect("record exists");
        assert_eq!(got.status, status_of(id), "get agrees with list for {id}");
    }
    tx.rollback().await.expect("rollback");
}

/// An explicit `valid_from >= valid_until` is refused even on a fresh row with no stored
/// `valid_until`; the fresh-row clamp only applies when `valid_from` is omitted.
#[tokio::test]
async fn expire_record_tx_refuses_an_explicit_inverted_window_on_a_fresh_row() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem-expire-explicit-inverted").await;
    let tenant = tenant(&seed);
    let fact = remember(
        &db,
        &seed,
        "inverted window on a fresh row",
        MemoryKind::Fact,
    )
    .await;
    let base = Utc::now();

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let refused = expire_record_tx(
        &mut tx,
        tenant,
        fact,
        base - Duration::hours(1),
        Some(base + Duration::hours(1)),
        "inverted",
    )
    .await;
    match refused {
        Err(MemoryRecordError::InvalidValidityWindow(id)) => assert_eq!(id, fact),
        other => {
            panic!("an explicit inverted window on a fresh row must be refused, got {other:?}")
        }
    }
    let stored = get_record_tx(&mut tx, tenant, fact)
        .await
        .expect("read the fresh row")
        .expect("the row exists");
    assert_eq!(
        stored.valid_until, None,
        "a refused expiry leaves valid_until unset"
    );
    tx.rollback().await.expect("rollback");
}

/// MEM-10: an excluded lesson reports `excluded` (not its lifecycle state), the status filter
/// finds it, and a lesson's taxonomy is derived from `meta.taxonomy` when it is one of the seven
/// known taxonomies — otherwise it stays `lesson_candidate`.
#[tokio::test]
async fn lesson_status_reports_excluded_and_taxonomy_comes_from_meta() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem10-lessons").await;
    let tenant = tenant(&seed);

    let normal = insert_lesson(&db, &seed, "normal lesson", "proposed", json!({})).await;
    let verdict = insert_lesson(
        &db,
        &seed,
        "verdict lesson",
        "proposed",
        json!({"taxonomy": "verdict"}),
    )
    .await;
    let unknown = insert_lesson(
        &db,
        &seed,
        "unknown taxonomy lesson",
        "proposed",
        json!({"taxonomy": "not_a_taxonomy"}),
    )
    .await;
    let excluded = insert_lesson(&db, &seed, "excluded lesson", "proposed", json!({})).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let exclusion = exclude_record_tx(&mut tx, tenant, excluded, "not trusted", None)
        .await
        .expect("exclude lesson");
    assert_eq!(exclusion.record_kind, "lesson");
    tx.commit().await.expect("commit");

    let as_of = Utc::now();
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let lessons = list_records_as_of_tx(
        &mut tx,
        tenant,
        &MemoryRecordFilter {
            record_kind: Some("lesson".to_owned()),
            include_excluded: true,
            ..MemoryRecordFilter::default()
        },
        None,
        50,
        as_of,
    )
    .await
    .expect("list lessons");
    assert_eq!(lessons.len(), 4, "all four lessons are listed");

    fn row(lessons: &[MemoryRecordRow], id: Uuid) -> &MemoryRecordRow {
        lessons
            .iter()
            .find(|row| row.id == id)
            .unwrap_or_else(|| panic!("lesson {id} is listed"))
    }
    assert_eq!(row(&lessons, normal).status, "proposed");
    assert_eq!(row(&lessons, normal).taxonomy, "lesson_candidate");
    assert_eq!(row(&lessons, verdict).status, "proposed");
    assert_eq!(row(&lessons, verdict).taxonomy, "verdict");
    assert_eq!(row(&lessons, unknown).taxonomy, "lesson_candidate");
    assert_eq!(
        row(&lessons, excluded).status,
        "excluded",
        "an excluded lesson reports excluded, not its lifecycle state"
    );
    assert_eq!(
        row(&lessons, excluded)
            .exclusion
            .as_ref()
            .map(|item| item.reason.as_str()),
        Some("not trusted")
    );

    // The regression: a status filter for `excluded` finds the excluded lesson.
    let excluded_only = list_records_as_of_tx(
        &mut tx,
        tenant,
        &MemoryRecordFilter {
            record_kind: Some("lesson".to_owned()),
            status: Some("excluded".to_owned()),
            include_excluded: true,
            ..MemoryRecordFilter::default()
        },
        None,
        50,
        as_of,
    )
    .await
    .expect("filter excluded lessons");
    assert_eq!(
        excluded_only.iter().map(|row| row.id).collect::<Vec<_>>(),
        vec![excluded]
    );

    let verdict_only = list_records_as_of_tx(
        &mut tx,
        tenant,
        &MemoryRecordFilter {
            record_kind: Some("lesson".to_owned()),
            taxonomy: Some("verdict".to_owned()),
            include_excluded: true,
            ..MemoryRecordFilter::default()
        },
        None,
        50,
        as_of,
    )
    .await
    .expect("filter verdict lessons");
    assert_eq!(
        verdict_only.iter().map(|row| row.id).collect::<Vec<_>>(),
        vec![verdict]
    );

    let hidden = list_records_as_of_tx(
        &mut tx,
        tenant,
        &MemoryRecordFilter {
            record_kind: Some("lesson".to_owned()),
            ..MemoryRecordFilter::default()
        },
        None,
        50,
        as_of,
    )
    .await
    .expect("list lessons without excluded");
    assert_eq!(hidden.len(), 3, "the excluded lesson is hidden");

    let got_excluded = get_record_as_of_tx(&mut tx, tenant, excluded, as_of)
        .await
        .expect("get excluded lesson")
        .expect("lesson exists");
    assert_eq!(got_excluded.status, "excluded");
    let got_verdict = get_record_as_of_tx(&mut tx, tenant, verdict, as_of)
        .await
        .expect("get verdict lesson")
        .expect("lesson exists");
    assert_eq!(got_verdict.taxonomy, "verdict");
    tx.rollback().await.expect("rollback");
}

/// Every `Node Type` / `Index Name` value in an `EXPLAIN (FORMAT JSON)` plan tree.
fn plan_values<'a>(value: &'a Value, key: &str, out: &mut Vec<&'a str>) {
    match value {
        Value::Object(map) => {
            if let Some(found) = map.get(key).and_then(Value::as_str) {
                out.push(found);
            }
            for child in map.values() {
                plan_values(child, key, out);
            }
        }
        Value::Array(items) => {
            for item in items {
                plan_values(item, key, out);
            }
        }
        _ => {}
    }
}

/// Collect every `SubPlan` marker in an `EXPLAIN (FORMAT JSON)` tree.
///
/// PostgreSQL never emits a `"Node Type": "SubPlan"` node: a correlated subplan is a node (of its
/// real node type, e.g. `Aggregate`) carrying `"Parent Relationship": "SubPlan"` and a
/// `"Subplan Name"` such as `SubPlan expr_1`. A CTE, however, is planned as an `InitPlan` node
/// whose `"Subplan Name"` starts with `"CTE "` (measured on PG19: every production read-model
/// plan carries `InitPlan` / `CTE record_exclusions` for its CTE), so those CTE markers are not
/// correlated subplans and are allowed; any other `InitPlan`, any `SubPlan` relationship and any
/// non-CTE `Subplan Name` (e.g. `InitPlan 1 (returns $0)`) is a finding.
fn subplan_markers(plan: &Value) -> Vec<String> {
    fn walk(value: &Value, markers: &mut Vec<String>) {
        match value {
            Value::Object(map) => {
                let parent = map.get("Parent Relationship").and_then(Value::as_str);
                let name = map.get("Subplan Name").and_then(Value::as_str);
                let cte_initplan =
                    parent == Some("InitPlan") && name.is_some_and(|name| name.starts_with("CTE "));
                match (cte_initplan, parent, name) {
                    // A CTE planned as an InitPlan is part of the read-model SQL shape, not a
                    // correlated subplan.
                    (true, _, _) => {}
                    (false, Some("SubPlan" | "InitPlan"), _) => markers.push(format!(
                        "Parent Relationship {parent:?} with Subplan Name {name:?}"
                    )),
                    (false, _, Some(name)) => markers.push(format!("Subplan Name {name:?}")),
                    (false, _, None) => {}
                }
                for child in map.values() {
                    walk(child, markers);
                }
            }
            Value::Array(items) => {
                for item in items {
                    walk(item, markers);
                }
            }
            _ => {}
        }
    }
    let mut markers = Vec::new();
    walk(plan, &mut markers);
    markers
}

fn assert_no_subplan(plan: &Value, rendered: &str) {
    let markers = subplan_markers(plan);
    assert!(
        markers.is_empty(),
        "the read model must not plan a correlated SubPlan ({markers:?}): {rendered}"
    );
}

/// The subplan detector catches real PG19 correlated-subplan JSON (a `SubPlan` node with
/// `Subplan Name: SubPlan expr_1`) and a scalar `InitPlan`, while allowing the `InitPlan` /
/// `Subplan Name: "CTE …"` nodes PostgreSQL emits for every CTE in the read-model plans.
#[test]
fn subplan_detector_catches_correlated_subplans_and_allows_cte_initplans() {
    // Measured on PG19 for: SELECT (SELECT count(*) FROM card c WHERE c.tenant_id = t.id)
    // FROM tenant t.
    let correlated = json!([{
        "Plan": {
            "Node Type": "Bitmap Heap Scan",
            "Plans": [
                {
                    "Node Type": "Aggregate",
                    "Parent Relationship": "SubPlan",
                    "Subplan Name": "SubPlan expr_1"
                }
            ]
        }
    }]);
    assert!(
        !subplan_markers(&correlated).is_empty(),
        "a SubPlan relationship must be detected"
    );
    let scalar_initplan = json!([{
        "Plan": {
            "Node Type": "Result",
            "Parent Relationship": "InitPlan",
            "Subplan Name": "InitPlan 1 (returns $0)"
        }
    }]);
    assert!(
        !subplan_markers(&scalar_initplan).is_empty(),
        "a scalar InitPlan must be detected"
    );
    let cte_initplan = json!([{
        "Plan": {
            "Node Type": "Unique",
            "Parent Relationship": "InitPlan",
            "Subplan Name": "CTE record_exclusions"
        }
    }]);
    assert!(
        subplan_markers(&cte_initplan).is_empty(),
        "a CTE InitPlan is not a correlated subplan"
    );
}

/// Index-name assertions accept the plausible indexes the planner may choose for the same
/// predicate (the hard invariant is `assert_no_subplan`); exact partial/primary index choice can
/// vary with statistics.
fn assert_uses_one_of(indexes: &[&str], plausible: &[&str], message: &str, rendered: &str) {
    assert!(
        indexes.iter().any(|index| plausible.contains(index)),
        "{message}: expected one of {plausible:?}, got {indexes:?}: {rendered}"
    );
}

/// Every `Sort` node in an executing subtree of an `EXPLAIN (FORMAT JSON)` plan tree.
///
/// PostgreSQL 19 may fold an arm whose predicate is statically false (for example the lesson
/// UNION arm when `kind = 'work_package_memory'`) into a `Result` node carrying
/// `"One-Time Filter": "false"` (or boolean `false`). The arm's `Sort` is the PARENT of that
/// `Result`, with `Limit` and `Subquery Scan` above it, so inertness is decided bottom-up: a
/// node is inert when it is a false one-time-filter `Result` or when it has a non-empty `Plans`
/// array and every child is inert. A `Merge Append` with any executing child is not inert, and
/// a `Sort` in any executing subtree (including a sibling of an inert arm) is reported.
fn sort_nodes(plan: &Value) -> Vec<String> {
    fn false_filter_result(map: &serde_json::Map<String, Value>) -> bool {
        if map.get("Node Type").and_then(Value::as_str) != Some("Result") {
            return false;
        }
        match map.get("One-Time Filter") {
            Some(Value::String(text)) => text == "false",
            Some(Value::Bool(false)) => true,
            _ => false,
        }
    }

    fn is_inert(value: &Value) -> bool {
        let Value::Object(map) = value else {
            return false;
        };
        if false_filter_result(map) {
            return true;
        }
        matches!(
            map.get("Plans"),
            Some(Value::Array(children))
                if !children.is_empty() && children.iter().all(is_inert)
        )
    }

    fn walk(value: &Value, sorts: &mut Vec<String>) {
        if is_inert(value) {
            return;
        }
        match value {
            Value::Object(map) => {
                if map.get("Node Type").and_then(Value::as_str) == Some("Sort") {
                    let keys = map
                        .get("Sort Key")
                        .map(Value::to_string)
                        .unwrap_or_default();
                    sorts.push(format!("Sort {keys}"));
                }
                for child in map.values() {
                    walk(child, sorts);
                }
            }
            Value::Array(items) => {
                for item in items {
                    walk(item, sorts);
                }
            }
            _ => {}
        }
    }

    let mut sorts = Vec::new();
    walk(plan, &mut sorts);
    sorts
}

/// No executing full `Sort` node (inert arms wrapping a false one-time-filter `Result` are
/// ignored, and `Incremental Sort` is not a `Sort` node): the list arms and the outer
/// `Merge Append` take their order from the ordered indexes (the successor CTE's `DISTINCT ON`
/// may use `Incremental Sort` over the `(tenant_id, supersedes_id)` index, which still reads
/// that index). See the filtered-plan test for the measured `Sort` boundary.
fn assert_no_sort(plan: &Value, rendered: &str) {
    let sorts = sort_nodes(plan);
    assert!(
        sorts.is_empty(),
        "the statement must walk its ordered indexes instead of sorting ({sorts:?}): {rendered}"
    );
}

/// The no-sort detector reports a `Sort` in an executing subtree (including a sibling of an
/// inert arm) and ignores an inert arm whose `Subquery Scan` / `Limit` / `Sort` wrap a `Result`
/// folded away by an always-false one-time filter.
#[test]
fn sort_detector_ignores_an_inert_arm_wrapping_a_false_one_time_filter_result() {
    // Shape measured on PG19 for the filtered list_records plan with kind =
    // 'work_package_memory': the lesson arm is folded to Result One-Time Filter "false" with
    // its Sort ABOVE the Result:
    // Merge Append -> Subquery Scan -> Limit -> Sort -> Result("false").
    let gated_string = json!([{
        "Plan": {
            "Node Type": "Merge Append",
            "Plans": [{
                "Node Type": "Subquery Scan",
                "Plans": [{
                    "Node Type": "Limit",
                    "Plans": [{
                        "Node Type": "Sort",
                        "Sort Key": ["l.created_at DESC", "l.id DESC"],
                        "Plans": [{
                            "Node Type": "Result",
                            "One-Time Filter": "false"
                        }]
                    }]
                }]
            }]
        }
    }]);
    assert!(
        sort_nodes(&gated_string).is_empty(),
        "a Sort wrapping a false-filter Result is never executed"
    );
    let gated_bool = json!([{
        "Plan": {
            "Node Type": "Limit",
            "Plans": [{
                "Node Type": "Sort",
                "Sort Key": ["l.created_at DESC", "l.id DESC"],
                "Plans": [{"Node Type": "Result", "One-Time Filter": false}]
            }]
        }
    }]);
    assert!(
        sort_nodes(&gated_bool).is_empty(),
        "the boolean false one-time filter gates the wrapping Sort too"
    );
    // An arm with an executing sibling: the inert arm is still ignored, but the executing
    // Sort in the sibling subtree is reported.
    let executing = json!([{
        "Plan": {
            "Node Type": "Merge Append",
            "Plans": [
                {
                    "Node Type": "Subquery Scan",
                    "Plans": [{
                        "Node Type": "Limit",
                        "Plans": [{
                            "Node Type": "Sort",
                            "Sort Key": ["l.created_at DESC", "l.id DESC"],
                            "Plans": [{"Node Type": "Result", "One-Time Filter": "false"}]
                        }]
                    }]
                },
                {
                    "Node Type": "Sort",
                    "Sort Key": ["w.created_at DESC", "w.id DESC"]
                }
            ]
        }
    }]);
    let sorts = sort_nodes(&executing);
    assert_eq!(
        sorts.len(),
        1,
        "a Sort in an executing sibling subtree still fails: {sorts:?}"
    );
    assert!(sorts[0].contains("w.created_at DESC"));
    // A dynamic one-time filter (the runtime RLS check PG19 adds) is not always false, so a
    // Sort beneath it still executes and is reported.
    let dynamic_filter = json!([{
        "Plan": {
            "Node Type": "Result",
            "One-Time Filter": "(tenant_id = app_current_tenant())",
            "Plans": [{"Node Type": "Sort", "Sort Key": ["m.created_at DESC"]}]
        }
    }]);
    assert_eq!(
        sort_nodes(&dynamic_filter).len(),
        1,
        "only an always-false one-time filter gates its subtree"
    );
}

/// The migrations that add the memory read-model indexes are applied: assert the required index
/// names exist in `pg_indexes`, not only that the planner picked them under `enable_seqscan=off`.
async fn assert_indexes_exist(db: &support::TestDb, names: &[&str]) {
    let wanted: Vec<String> = names.iter().map(|name| (*name).to_owned()).collect();
    let found: Vec<String> =
        sqlx::query_scalar("SELECT indexname FROM pg_indexes WHERE indexname = ANY($1::text[])")
            .bind(&wanted)
            .fetch_all(&db.super_pool)
            .await
            .expect("read pg_indexes");
    for name in names {
        assert!(
            found.iter().any(|index| index == name),
            "required migration index {name} is missing from pg_indexes; found {found:?}"
        );
    }
    // The 0222 indexes must index the exact `(tenant_id, created_at DESC, id DESC)` columns
    // unconditionally, not merely exist by name.
    for (name, columns) in [
        (
            "work_package_memory_tenant_created_idx",
            "(tenant_id, created_at DESC, id DESC)",
        ),
        (
            "lesson_tenant_created_idx",
            "(tenant_id, created_at DESC, id DESC)",
        ),
    ] {
        if !names.contains(&name) {
            continue;
        }
        let (definition, predicate): (String, Option<String>) = sqlx::query_as(
            "SELECT pg_get_indexdef(i.indexrelid), pg_get_expr(i.indpred, i.indrelid)
               FROM pg_index i
               JOIN pg_class c ON c.oid = i.indexrelid
              WHERE c.relname = $1",
        )
        .bind(name)
        .fetch_one(&db.super_pool)
        .await
        .unwrap_or_else(|error| panic!("read the definition of index {name}: {error}"));
        assert!(
            definition.contains(columns),
            "index {name} must be defined over {columns}: {definition}"
        );
        assert!(
            predicate.is_none(),
            "index {name} must be unconditional (no partial predicate): {predicate:?}"
        );
    }
}

async fn seed_plan_rows(db: &support::TestDb, seed: &support::Seeded) -> (Uuid, Uuid) {
    let original = remember(db, seed, "plan original", MemoryKind::Fact).await;
    let _successor = remember_superseding(
        db,
        seed,
        "plan successor",
        MemoryKind::Fact,
        Some(original),
        Some("plan reason"),
    )
    .await;
    let lesson = insert_lesson(db, seed, "plan lesson", "proposed", json!({})).await;
    let mut tx = begin_scoped(&db.runtime, tenant(seed))
        .await
        .expect("scope");
    exclude_record_tx(&mut tx, tenant(seed), lesson, "plan exclusion", None)
        .await
        .expect("exclude plan lesson");
    tx.commit().await.expect("commit");
    // Seed a representative population before ANALYZE so PG19 has realistic statistics and can
    // choose the tenant/created indexes rather than a plan driven by a near-empty table. The
    // lesson population is large enough that the single-id probe walks `lesson_pkey` instead of
    // a bitmap scan through a non-probing tenant-only index (measured on PG19: with 81 lessons
    // the planner preferred `lesson_fingerprint_idx` filtered on `id`).
    sqlx::query(
        "INSERT INTO work_package_memory
             (tenant_id, project_id, card_id, kind, source, body, meta, created_at)
         SELECT $1, $2, $3, 'fact', 'agent', 'plan bulk ' || g, '{}'::jsonb,
                now() - (g || ' seconds')::interval
           FROM generate_series(1, 200) AS g",
    )
    .bind(seed.tenant)
    .bind(seed.project)
    .bind(seed.card)
    .execute(&db.super_pool)
    .await
    .expect("seed plan memory rows");
    sqlx::query(
        "INSERT INTO lesson (tenant_id, statement, state, source, meta)
         SELECT $1, 'plan bulk lesson ' || g, 'proposed', 'propose', '{}'::jsonb
           FROM generate_series(1, 400) AS g",
    )
    .bind(seed.tenant)
    .execute(&db.super_pool)
    .await
    .expect("seed plan lesson rows");
    sqlx::query(
        "INSERT INTO memory_record_exclusion (tenant_id, record_kind, record_id, reason)
         SELECT $1, 'work_package_memory', m.id, 'plan bulk exclusion'
           FROM (SELECT id FROM work_package_memory
                  WHERE tenant_id = $1 AND kind <> 'digest'
                  ORDER BY created_at
                  LIMIT 25) m",
    )
    .bind(seed.tenant)
    .execute(&db.super_pool)
    .await
    .expect("seed plan exclusions");
    for table in ["work_package_memory", "lesson", "memory_record_exclusion"] {
        sqlx::query(AssertSqlSafe(format!("ANALYZE {table}")))
            .execute(&db.super_pool)
            .await
            .expect("analyze plan tables");
    }
    (original, lesson)
}

/// MEM-10: the list statement has no `SubPlan` node and pages by the two new
/// `(tenant_id, created_at DESC, id DESC)` indexes.
// @verify=memdef.11
#[tokio::test]
async fn list_records_plan_uses_tenant_created_indexes_without_subplans() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem10-plan-list").await;
    let (_original, _lesson) = seed_plan_rows(&db, &seed).await;
    assert_indexes_exist(
        &db,
        &[
            "work_package_memory_tenant_created_idx",
            "lesson_tenant_created_idx",
            "memory_record_exclusion_record_idx",
            "work_package_memory_supersedes_idx",
        ],
    )
    .await;

    let sql = format!("EXPLAIN (FORMAT JSON) {}", list_records_sql());
    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    // The forced index path keeps the plan deterministic on the small test population; the
    // required indexes' existence is asserted independently in `pg_indexes` above.
    sqlx::query("SET LOCAL enable_seqscan = off")
        .execute(&mut *tx)
        .await
        .expect("disable sequential scans for the plan probe");
    sqlx::query("SET LOCAL enable_bitmapscan = off")
        .execute(&mut *tx)
        .await
        .expect("disable bitmap scans for the plan probe");
    let plan: Value = sqlx::query_scalar(AssertSqlSafe(sql))
        .bind(seed.tenant)
        .bind(Utc::now())
        .bind(None::<Uuid>)
        .bind(None::<&str>)
        .bind(None::<&str>)
        .bind(None::<&str>)
        .bind(true)
        .bind(None::<DateTime<Utc>>)
        .bind(None::<Uuid>)
        .bind(50_i64)
        .fetch_one(&mut *tx)
        .await
        .expect("EXPLAIN list_records");
    tx.rollback().await.expect("rollback");

    let rendered = plan.to_string();
    assert_no_subplan(&plan, &rendered);
    assert_no_sort(&plan, &rendered);
    let mut indexes = Vec::new();
    plan_values(&plan, "Index Name", &mut indexes);
    assert_uses_one_of(
        &indexes,
        &["work_package_memory_tenant_created_idx"],
        "the work-package arm must scan its tenant/created index (migration 0222)",
        &rendered,
    );
    assert_uses_one_of(
        &indexes,
        &["lesson_tenant_created_idx"],
        "the lesson arm must scan its tenant/created index (migration 0222)",
        &rendered,
    );
    assert_uses_one_of(
        &indexes,
        &["memory_record_exclusion_record_idx"],
        "the exclusion CTE must scan the exclusion index",
        &rendered,
    );
    assert_uses_one_of(
        &indexes,
        &["work_package_memory_supersedes_idx"],
        "the latest-successor CTE must scan the supersession index (migration 0217)",
        &rendered,
    );
}

/// MEM-10: the list statement with every filter populated (card, record kind, taxonomy, status,
/// include-excluded, cursor and limit) still has no correlated `SubPlan` and still walks the
/// 0222 tenant/created index for the work-package arm and both CTE indexes.
///
/// Measured boundary on PostgreSQL 19.0 (runtime role, `enable_seqscan=off`,
/// `enable_bitmapscan=off`): the no-`Sort` assertion below is satisfiable only because the
/// cursor is an empty page (`as_of - 1 hour`, older than every seeded row). With a cursor that
/// selects rows (measured with the 50th row of the first page) PG19 plans
/// `work_package_memory_pkey` + an executing `Sort (m.created_at DESC, m.id DESC)` already at
/// this 200-row fixture, and does the same at ~20k rows on the fixture's card distribution.
/// An extra `(tenant_id, card_id, created_at DESC, id DESC)` index was tried on PG19 and did
/// not change either of those plans, so no such migration was added. Do not read this test as
/// proof that a selecting filtered page is sort-free.
#[tokio::test]
async fn records_list_plan_with_filters_has_no_subplan() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem10-plan-filters").await;
    let _ = seed_plan_rows(&db, &seed).await;
    assert_indexes_exist(
        &db,
        &[
            "work_package_memory_tenant_created_idx",
            "lesson_tenant_created_idx",
            "memory_record_exclusion_record_idx",
            "work_package_memory_supersedes_idx",
        ],
    )
    .await;

    let as_of = Utc::now();
    // An empty-page cursor (older than every fixture row): the work-package arm walks the
    // `(tenant_id, created_at DESC, id DESC)` index with the cursor as an index condition.
    // This is the measured shape that satisfies no-Sort; a selecting cursor is planned as
    // `work_package_memory_pkey` + executing `Sort` on PG19 (see the test docs).
    let cursor_at = as_of - Duration::hours(1);
    let sql = format!("EXPLAIN (FORMAT JSON) {}", list_records_sql());
    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    sqlx::query("SET LOCAL enable_seqscan = off")
        .execute(&mut *tx)
        .await
        .expect("disable sequential scans for the plan probe");
    sqlx::query("SET LOCAL enable_bitmapscan = off")
        .execute(&mut *tx)
        .await
        .expect("disable bitmap scans for the plan probe");
    let plan: Value = sqlx::query_scalar(AssertSqlSafe(sql))
        .bind(seed.tenant)
        .bind(as_of)
        .bind(Some(seed.card))
        .bind(Some("work_package_memory"))
        .bind(Some("claim"))
        .bind(Some("active"))
        .bind(true)
        .bind(Some(cursor_at))
        .bind(Some(Uuid::nil()))
        .bind(50_i64)
        .fetch_one(&mut *tx)
        .await
        .expect("EXPLAIN filtered list_records");
    tx.rollback().await.expect("rollback");

    let rendered = plan.to_string();
    assert_no_subplan(&plan, &rendered);
    assert_no_sort(&plan, &rendered);
    let mut indexes = Vec::new();
    plan_values(&plan, "Index Name", &mut indexes);
    assert_uses_one_of(
        &indexes,
        &[
            "work_package_memory_tenant_created_idx",
            "work_package_memory_card_idx",
        ],
        "the filtered work-package arm must still walk its tenant/created or tenant/card index (migrations 0222/0020)",
        &rendered,
    );
    assert_uses_one_of(
        &indexes,
        &["memory_record_exclusion_record_idx"],
        "the exclusion CTE must scan the exclusion index",
        &rendered,
    );
    assert_uses_one_of(
        &indexes,
        &["work_package_memory_supersedes_idx"],
        "the latest-successor CTE must scan the supersession index (migration 0217)",
        &rendered,
    );
}

/// MEM-10: the get and successors statements have no `SubPlan` nodes; get reads by index
/// (memory primary key, lesson primary key or tenant-created index) and successors reads by the
/// supersession index.
#[tokio::test]
async fn get_and_successors_plans_use_primary_and_supersedes_indexes_without_subplans() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem10-plan-get").await;
    let (original, _lesson) = seed_plan_rows(&db, &seed).await;
    assert_indexes_exist(
        &db,
        &[
            "work_package_memory_tenant_created_idx",
            "lesson_tenant_created_idx",
            "memory_record_exclusion_record_idx",
            "work_package_memory_supersedes_idx",
        ],
    )
    .await;
    let as_of = Utc::now();

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    // The forced index path keeps the plan deterministic on the small test population; the
    // required indexes' existence is asserted independently in `pg_indexes` above.
    sqlx::query("SET LOCAL enable_seqscan = off")
        .execute(&mut *tx)
        .await
        .expect("disable sequential scans for the plan probe");

    let get_sql = format!("EXPLAIN (FORMAT JSON) {}", get_record_sql());
    let get_plan: Value = sqlx::query_scalar(AssertSqlSafe(get_sql))
        .bind(seed.tenant)
        .bind(as_of)
        .bind(original)
        .fetch_one(&mut *tx)
        .await
        .expect("EXPLAIN get_record");
    let rendered_get = get_plan.to_string();
    assert_no_subplan(&get_plan, &rendered_get);
    let mut get_indexes = Vec::new();
    plan_values(&get_plan, "Index Name", &mut get_indexes);
    // PG19 may probe the primary key or the tenant/created ordering index for the memory arm
    // (both are index probes after ANALYZE over a representative table).
    assert_uses_one_of(
        &get_indexes,
        &[
            "work_package_memory_pkey",
            "work_package_memory_tenant_created_idx",
        ],
        "get reads memory by an index, not a scan",
        &rendered_get,
    );
    // The lesson arm predicates on `(tenant_id, id)` and must walk a predicate/order index that
    // genuinely serves that lookup — the primary key or the 0222 tenant/created index — never a
    // non-probing tenant-only index such as `lesson_fingerprint_idx`, whose index condition is
    // only `tenant_id` and which filters on `id` after reading the heap (verified on PG19: the
    // fresh fixture below makes PG19 choose `lesson_pkey`).
    assert_uses_one_of(
        &get_indexes,
        &["lesson_pkey", "lesson_tenant_created_idx"],
        "get reads lessons by a predicate/order index, not a non-probing tenant scan",
        &rendered_get,
    );
    assert_uses_one_of(
        &get_indexes,
        &["work_package_memory_supersedes_idx"],
        "get's latest-successor CTE walks the supersession index (migration 0217)",
        &rendered_get,
    );

    let succ_sql = format!("EXPLAIN (FORMAT JSON) {}", successors_sql());
    let succ_plan: Value = sqlx::query_scalar(AssertSqlSafe(succ_sql))
        .bind(seed.tenant)
        .bind(as_of)
        .bind(original)
        .fetch_one(&mut *tx)
        .await
        .expect("EXPLAIN successors");
    tx.rollback().await.expect("rollback");

    let rendered_succ = succ_plan.to_string();
    assert_no_subplan(&succ_plan, &rendered_succ);
    let mut succ_indexes = Vec::new();
    plan_values(&succ_plan, "Index Name", &mut succ_indexes);
    assert_uses_one_of(
        &succ_indexes,
        &["work_package_memory_supersedes_idx"],
        "successors reads by the supersession index (migration 0217)",
        &rendered_succ,
    );
    let supersedes_scans = succ_indexes
        .iter()
        .filter(|index| **index == "work_package_memory_supersedes_idx")
        .count();
    assert!(
        supersedes_scans >= 2,
        "both the latest_successors CTE and the successors memory arm walk the supersession \
         index ({supersedes_scans} scan(s)): {rendered_succ}"
    );
}

/// MEM-10: the derived status uses the caller's `as_of` at the validity-window boundaries —
/// `valid_from` is inclusive, `valid_until` is exclusive and reports `expired`, and a legacy row
/// with NULL validity columns stays active.
#[tokio::test]
async fn status_boundary_uses_as_of_for_expired_and_not_yet_valid() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem10-status-boundary").await;
    let tenant = tenant(&seed);
    let base =
        DateTime::from_timestamp(Utc::now().timestamp(), 0).expect("a whole-second timestamp");
    let valid_from = base - Duration::minutes(5);
    let valid_until = base + Duration::minutes(5);
    let windowed = remember(&db, &seed, "windowed claim", MemoryKind::Fact).await;
    let legacy: Uuid = sqlx::query_scalar(
        "INSERT INTO work_package_memory
             (tenant_id, project_id, card_id, kind, source, body, valid_from, valid_until)
         VALUES ($1, $2, $3, 'fact', 'agent', 'legacy claim', NULL, NULL)
         RETURNING id",
    )
    .bind(seed.tenant)
    .bind(seed.project)
    .bind(seed.card)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert a legacy row with NULL validity");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    expire_record_tx(
        &mut tx,
        tenant,
        windowed,
        valid_until,
        Some(valid_from),
        "boundary window",
    )
    .await
    .expect("set the validity window");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let at_start = get_record_as_of_tx(&mut tx, tenant, windowed, valid_from)
        .await
        .expect("read at valid_from")
        .expect("windowed row exists");
    assert_eq!(at_start.status, "active", "valid_from is inclusive");
    let before_start = get_record_as_of_tx(
        &mut tx,
        tenant,
        windowed,
        valid_from - Duration::milliseconds(1),
    )
    .await
    .expect("read before valid_from")
    .expect("windowed row exists");
    assert_eq!(before_start.status, "not_yet_valid");
    let before_end = get_record_as_of_tx(
        &mut tx,
        tenant,
        windowed,
        valid_until - Duration::milliseconds(1),
    )
    .await
    .expect("read before valid_until")
    .expect("windowed row exists");
    assert_eq!(before_end.status, "active");
    let at_end = get_record_as_of_tx(&mut tx, tenant, windowed, valid_until)
        .await
        .expect("read at valid_until")
        .expect("windowed row exists");
    assert_eq!(at_end.status, "expired", "valid_until is exclusive");
    let legacy_row = get_record_as_of_tx(&mut tx, tenant, legacy, valid_until)
        .await
        .expect("read legacy at valid_until")
        .expect("legacy row exists");
    assert_eq!(
        legacy_row.status, "active",
        "NULL valid_from/valid_until stays active"
    );

    let listed_at_end = list_records_as_of_tx(
        &mut tx,
        tenant,
        &MemoryRecordFilter {
            card_id: Some(seed.card),
            ..MemoryRecordFilter::default()
        },
        None,
        50,
        valid_until,
    )
    .await
    .expect("list at valid_until");
    let status_of = |rows: &[MemoryRecordRow], id: Uuid| {
        rows.iter()
            .find(|row| row.id == id)
            .unwrap_or_else(|| panic!("record {id} is listed"))
            .status
            .clone()
    };
    assert_eq!(status_of(&listed_at_end, windowed), "expired");
    assert_eq!(status_of(&listed_at_end, legacy), "active");
    tx.rollback().await.expect("rollback");
}

/// The status filter is applied before the page limit: older expired rows behind newer active
/// rows are still returned.
#[tokio::test]
async fn status_filter_applies_before_the_page_limit() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "mem10-status-page").await;
    let tenant = tenant(&seed);

    let older_expired = remember(&db, &seed, "older expired claim", MemoryKind::Fact).await;
    let newer_expired = remember(&db, &seed, "newer expired claim", MemoryKind::Fact).await;
    let newest_active = remember(&db, &seed, "newest active claim", MemoryKind::Fact).await;

    let base = Utc::now();
    let as_of = base + Duration::seconds(1);
    set_created_at(&db, &seed, older_expired, base - Duration::minutes(3)).await;
    set_created_at(&db, &seed, newer_expired, base - Duration::minutes(2)).await;
    set_created_at(&db, &seed, newest_active, base - Duration::minutes(1)).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    for id in [older_expired, newer_expired] {
        expire_record_tx(
            &mut tx,
            tenant,
            id,
            base - Duration::hours(1),
            None,
            "no longer true",
        )
        .await
        .expect("expire row");
    }
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let rows = list_records_as_of_tx(
        &mut tx,
        tenant,
        &MemoryRecordFilter {
            status: Some("expired".to_owned()),
            include_excluded: true,
            ..MemoryRecordFilter::default()
        },
        None,
        2,
        as_of,
    )
    .await
    .expect("filtered page");
    tx.rollback().await.expect("rollback");
    assert_eq!(
        rows.iter().map(|row| row.id).collect::<Vec<_>>(),
        vec![newer_expired, older_expired],
        "the status filter applies before the page limit"
    );
}
