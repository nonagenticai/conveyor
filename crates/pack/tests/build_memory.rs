//! #4414 — the public design-view build holds one copy of its data.
//!
//! @verify=APIMEM.1 — a view whose issue registry serialises to several megabytes is assembled
//! with extra heap under four times the size of the published snapshot.
//!
//! The measurement is a thread-local tracking allocator: only allocations made on the test's
//! own thread (the current-thread tokio runtime polls the build there) are counted, so tests
//! running in parallel in this binary never pollute the reading.
//!
//! `cargo test -p conveyor-pack --test integration build_memory`.

use crate::common;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use conveyor_domain::TenantId;
use conveyor_pack::live::{SiteArgs, site_view};
use serde_json::{Map, Value, json};
use uuid::Uuid;

thread_local! {
    static TRACKING: Cell<bool> = const { Cell::new(false) };
    static CURRENT: Cell<isize> = const { Cell::new(0) };
    static PEAK: Cell<isize> = const { Cell::new(0) };
}

fn record(delta: isize) {
    // `try_with`: a thread tearing down has no TLS left to read.
    let _ = TRACKING.try_with(|tracking| {
        if tracking.get() {
            let _ = CURRENT.try_with(|current| {
                let next = current.get() + delta;
                current.set(next);
                let _ = PEAK.try_with(|peak| {
                    if next > peak.get() {
                        peak.set(next);
                    }
                });
            });
        }
    });
}

struct Tracking;

// SAFETY: every method delegates to the system allocator unchanged and only adds a
// thread-local counter beside it; pointers and layouts are passed through untouched.
unsafe impl GlobalAlloc for Tracking {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            record(layout.size() as isize);
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        record(-(layout.size() as isize));
        unsafe { System.dealloc(ptr, layout) };
    }
}

#[global_allocator]
static ALLOCATOR: Tracking = Tracking;

/// A registry of `issues` rows whose long titles make the serialised registry several megabytes.
fn registry(issues: usize, title_bytes: usize) -> (Value, usize) {
    let filler = "x".repeat(title_bytes);
    let rows: Vec<Value> = (0..issues)
        .map(|number| {
            json!({
                "number": number,
                "title": format!("issue {number} — bounded design-view build memory {filler}"),
                "state": "OPEN",
                "labels": [{"name": "unit"}],
                "url": format!("https://github.com/nonagenticai/conveyor/issues/{number}"),
            })
        })
        .collect();
    let mut map = Map::new();
    map.insert("schema".to_owned(), json!("issue-registry/v1"));
    map.insert(
        "provenance".to_owned(),
        json!({"tenant": "mem", "source": "github:nonagenticai/conveyor"}),
    );
    map.insert("issues".to_owned(), Value::Array(rows));
    let value = Value::Object(map);
    let bytes = serde_json::to_string(&value)
        .expect("the registry serialises")
        .len();
    (value, bytes)
}

/// @verify=APIMEM.1 — assembling the view with a several-megabyte issue registry needs less
/// than four times the published snapshot size in extra heap.
#[tokio::test]
async fn the_view_build_does_not_copy_its_inputs() {
    let (issues, registry_bytes) = registry(2_000, 3_000);
    assert!(
        registry_bytes >= 4 * 1024 * 1024,
        "the registry is several megabytes: {registry_bytes} bytes"
    );

    let db = common::TestDb::fresh().await;
    let tenant_uuid: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ('mem', 'Memory tenant') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("tenant");
    let tenant = TenantId::from_uuid(tenant_uuid).expect("tenant id");

    TRACKING.with(|tracking| tracking.set(true));
    CURRENT.with(|current| current.set(0));
    PEAK.with(|peak| peak.set(0));
    let view = site_view(
        &db.runtime,
        SiteArgs {
            tenant,
            tenant_slug: "mem",
            issues,
            rework: None,
            feedback_url: "https://example.test/feedback",
            git_sha: "0123456789abcdef0123456789abcdef01234567",
            build_time: "2026-12-29T06:00:00Z",
        },
    )
    .await
    .expect("the live view");
    TRACKING.with(|tracking| tracking.set(false));
    let peak = PEAK.with(|peak| peak.get());

    let published = view.snapshot_js.len();
    assert!(
        published >= registry_bytes,
        "the published snapshot carries the registry: {published} vs {registry_bytes}"
    );
    let limit = 4 * published as isize;
    assert!(
        peak < limit,
        "extra heap {peak} bytes must stay under 4× the published snapshot size \
         ({published} bytes, limit {limit})"
    );
}
