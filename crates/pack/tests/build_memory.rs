//! #4414 — the public design-view build holds one copy of its data.
//!
//! @verify=DVIEW.9 — a held view and a second build beside it, the refresh's swap (#4600), stay
//! under five times that size.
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
use sha2::{Digest, Sha256};
use uuid::Uuid;

fn sha256_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(64);
    for byte in Sha256::digest(bytes) {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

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

/// @verify=DVIEW.9 — the refresh builds the next view while the last one is still served. The
/// held view costs the bytes of its files, and with the peak of the build beside it that stays
/// under five times the snapshot. The build's input is not counted, as in APIMEM.1.
///
/// This fixture is one large section, which is both in `snapshot.js` and in `programme.json`:
/// the held files alone are twice the snapshot. Measured 2026-12-30: 2.10 held, 2.06 build.
#[tokio::test]
async fn a_second_build_beside_a_held_view_stays_bounded() {
    let db = common::TestDb::fresh().await;
    let tenant_uuid: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ('memswap', 'Swap tenant') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("tenant");
    let tenant = TenantId::from_uuid(tenant_uuid).expect("tenant id");
    let build = async |issues: Value| {
        site_view(
            &db.runtime,
            SiteArgs {
                tenant,
                tenant_slug: "memswap",
                issues,
                rework: None,
                feedback_url: "https://example.test/feedback",
                git_sha: "0123456789abcdef0123456789abcdef01234567",
                build_time: "2026-12-29T06:00:00Z",
            },
        )
        .await
        .expect("the live view")
    };
    // Opens the connection and compiles the patterns: neither belongs to a view.
    drop(build(registry(1, 1).0).await);

    // The input is made inside this measurement, because the build frees it: what is left at
    // the end is the held view.
    TRACKING.with(|tracking| tracking.set(true));
    CURRENT.with(|current| current.set(0));
    let held = build(registry(2_000, 3_000).0).await;
    TRACKING.with(|tracking| tracking.set(false));
    let held_bytes = CURRENT.with(|current| current.get());

    // Here it is made outside, as in APIMEM.1.
    let issues = registry(2_000, 3_000).0;
    TRACKING.with(|tracking| tracking.set(true));
    CURRENT.with(|current| current.set(0));
    PEAK.with(|peak| peak.set(0));
    let next = build(issues).await;
    TRACKING.with(|tracking| tracking.set(false));
    let build_peak = PEAK.with(|peak| peak.get());

    let published = held.snapshot_js.len() as isize;
    let files = published
        + (held.programme_json.len() + held.programme_csv.len() + held.outputs_js.len()) as isize;
    assert!(published >= 4 * 1024 * 1024, "several megabytes");
    assert_eq!(held.snapshot_js, next.snapshot_js);
    println!("DVIEW.9 snapshot={published} files={files} held={held_bytes} peak={build_peak}");
    assert!(
        held_bytes < files + files / 10,
        "the held view takes {held_bytes} bytes for {files} bytes of files"
    );
    let swap = held_bytes + build_peak;
    let limit = 5 * published;
    assert!(
        swap < limit,
        "a held view and the build beside it took {swap} bytes (limit {limit})"
    );
}

/// @verify=APIMEM.2 — the published wrapper masks private text and carries the redacted
/// payload's own hash (the public-API counterpart of the unit test's deep-equality check).
#[tokio::test]
async fn the_published_wrapper_masks_private_text_and_hashes_its_redacted_payload() {
    let email = "alice@example.com".to_owned();
    let token = format!("ghp_{}", "C".repeat(30));
    let issues = json!({
        "schema": "issue-registry/v1",
        "provenance": {"tenant": "memred", "source": "github:nonagenticai/conveyor"},
        "issues": [
            {"number": 1, "title": format!("email {email}"), "state": "OPEN", "labels": [], "url": "https://example.test/issues/1"},
            {"number": 2, "title": format!("token {token}"), "state": "CLOSED", "labels": [], "url": "https://example.test/issues/2"}
        ]
    });
    let rework = json!({"schema": "conveyor-rework/v1", "note": format!("owner said {token}")});

    let db = common::TestDb::fresh().await;
    let tenant_uuid: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ('memred', 'Masked tenant') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("tenant");
    let tenant = TenantId::from_uuid(tenant_uuid).expect("tenant id");
    let view = site_view(
        &db.runtime,
        SiteArgs {
            tenant,
            tenant_slug: "memred",
            issues,
            rework: Some(rework),
            feedback_url: "https://example.test/feedback",
            git_sha: "0123456789abcdef0123456789abcdef01234567",
            build_time: "2026-12-29T06:00:00Z",
        },
    )
    .await
    .expect("the live view");

    let js = &view.snapshot_js;
    assert!(!js.contains(&email), "the wrapper leaks the email");
    assert!(!js.contains(&token), "the wrapper leaks the token");
    assert!(js.contains("***@redacted"), "the email is visibly masked");
    assert!(
        js.contains("[redacted-token]"),
        "the token is visibly masked"
    );

    let wrapper = js
        .strip_prefix("window.CONVEYOR_SNAPSHOT = ")
        .and_then(|rest| rest.strip_suffix(";\n"))
        .expect("the wrapper's exact shape");
    let mut payload: Value = serde_json::from_str(wrapper).expect("the wrapper is JSON");
    let recorded = payload["payload_sha256"]
        .as_str()
        .expect("the wrapper carries its payload hash")
        .to_owned();
    payload
        .as_object_mut()
        .expect("the wrapper is an object")
        .remove("payload_sha256");
    let computed = sha256_hex(
        serde_json::to_string(&payload)
            .expect("payload json")
            .as_bytes(),
    );
    assert_eq!(
        recorded, computed,
        "the payload hash is the redacted payload's own hash"
    );
}
