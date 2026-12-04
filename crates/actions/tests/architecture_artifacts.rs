//! #1463 — an artefact create/update response proves the entries it stored.
//!
//! `architecture.artifacts_create` and `architecture.artifacts_update` accept `entries`, but the
//! response was an `ArtifactOut` with no entries field: a caller could not verify its own write
//! without the second, undocumented `architecture.artifacts_entries` action. The write response
//! now carries the rows the database actually stored (read back in the same transaction), so the
//! proof is part of the write.
//!
//! `cargo test -p conveyor-actions --test architecture_artifacts`.

mod support;

#[path = "../../api/tests/architecture_support/mod.rs"]
mod arch;

use serde_json::{Value, json};

/// One artefact with two catalog rows, created through the served action.
///
/// The axis values are sent **padded**: `insert_entries_tx` stores `axis_a.trim()` /
/// `axis_b.trim()` (`crates/store/src/architecture.rs`), so the assertions below (which expect
/// the trimmed values) can only pass on the rows read back from the database. An implementation
/// that merely echoed its input would carry the padding and fail.
async fn create_two_entries(f: &arch::Fixture) -> Value {
    let project = arch::project(&f.running, "architecture").await;
    let artifact_type_id = arch::type_id(&f.running, "principles_catalog").await;
    arch::created(
        &f.running,
        "architecture.artifacts_create",
        json!({
            "project_id": project,
            "artifact_type_id": artifact_type_id,
            "phase_code": "preliminary",
            "plateau": "psa",
            "artifact_kind": "catalog",
            "title": "Principle catalog",
            "entries": [
                { "axis_a": "  PR-1  ", "value": "first", "position": 0 },
                { "axis_a": "  PR-2  ", "value": "second", "position": 1 },
            ],
        }),
        None,
    )
    .await
}

/// `@verify=AE.1` — create and update return the stored entries.
#[tokio::test]
async fn create_and_update_return_the_stored_entries() {
    let f = arch::fixture().await;
    arch::tailor(&f, json!({}), json!({})).await;
    let created = create_two_entries(&f).await;

    // The create response carries the rows the write stored.
    let entries = created["entries"]
        .as_array()
        .unwrap_or_else(|| panic!("the create response carries its stored entries: {created}"));
    assert_eq!(entries.len(), 2, "{created}");
    assert_eq!(entries[0]["axis_a"], "PR-1", "{created}");
    assert_eq!(entries[1]["value"], "second", "{created}");

    let id = arch::id_of(&created);
    let version = created["version"]
        .as_i64()
        .unwrap_or_else(|| panic!("the created version: {created}"));
    // An update upserts by `(axis_a, axis_b)`; the response carries the stored set, with the
    // rewritten value, so the caller proves the write without a second action.
    let etag = format!("\"{version}\"");
    let updated = arch::ok(
        &f.running,
        "architecture.artifacts_update",
        json!({
            "id": id,
            "entries": [
                { "axis_a": "  PR-1  ", "value": "revised", "position": 0 },
                { "axis_a": "  PR-2  ", "value": "second", "position": 1 },
            ],
        }),
        Some(&etag),
    )
    .await;
    let entries = updated["entries"]
        .as_array()
        .unwrap_or_else(|| panic!("the update response carries its stored entries: {updated}"));
    assert_eq!(entries.len(), 2, "{updated}");
    assert_eq!(entries[0]["axis_a"], "PR-1", "{updated}");
    assert_eq!(entries[0]["value"], "revised", "{updated}");
    assert_eq!(entries[1]["axis_a"], "PR-2", "{updated}");
    assert_eq!(entries[1]["value"], "second", "{updated}");
}

/// `@verify=AE.2` — the entries read back after create and update.
#[tokio::test]
async fn entries_read_back_after_write() {
    let f = arch::fixture().await;
    arch::tailor(&f, json!({}), json!({})).await;
    let created = create_two_entries(&f).await;
    let id = arch::id_of(&created);
    let version = created["version"]
        .as_i64()
        .unwrap_or_else(|| panic!("the created version: {created}"));

    // After the update, the documented child read returns exactly the written set.
    let etag = format!("\"{version}\"");
    arch::ok(
        &f.running,
        "architecture.artifacts_update",
        json!({
            "id": id,
            "entries": [
                { "axis_a": "  PR-1  ", "value": "revised", "position": 0 },
                { "axis_a": "  PR-2  ", "value": "second", "position": 1 },
            ],
        }),
        Some(&etag),
    )
    .await;
    let read = arch::ok(
        &f.running,
        "architecture.artifacts_entries",
        json!({ "id": id }),
        None,
    )
    .await;
    let rows = read["items"]
        .as_array()
        .unwrap_or_else(|| panic!("the entries read: {read}"));
    assert_eq!(rows.len(), 2, "{read}");
    assert_eq!(rows[0]["artifact_id"], id, "{read}");
    assert_eq!(rows[0]["axis_a"], "PR-1", "{read}");
    assert_eq!(rows[0]["value"], "revised", "{read}");
    assert_eq!(rows[0]["position"], 0, "{read}");
    assert_eq!(rows[1]["axis_a"], "PR-2", "{read}");
    assert_eq!(rows[1]["value"], "second", "{read}");
}
