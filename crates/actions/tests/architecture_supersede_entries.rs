//! conveyor#1628 — the action supersede keeps a catalogue complete.
//!
//! `architecture.artifacts_supersede` calls the store function, so the entries copy lands on the
//! new draft and `architecture.artifacts_approve` succeeds with no compensating caller.
//!
//! `cargo test -p conveyor-actions --test architecture_supersede_entries`.

mod support;

#[path = "../../api/tests/architecture_support/mod.rs"]
mod arch;

use serde_json::json;

/// @verify=arch-supersede-entries.2
#[tokio::test]
async fn the_action_supersede_keeps_the_catalogue_complete() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let project = arch::project(&f.running, "architecture").await;
    let artifact_type_id = arch::type_id(&f.running, "compliance_review").await;
    let created = arch::artifact(
        &f.running,
        "g",
        "hld",
        "catalog",
        "compliance_review",
        arch::artifact_extra(
            &f,
            &project,
            "compliance_review",
            "catalog",
            artifact_type_id,
        )
        .await,
    )
    .await;
    let source_id = arch::id_of(&created);
    let approved = arch::approve_artifact(&f.running, &source_id).await;
    assert_eq!(approved["status"], "approved", "{approved}");

    // The approved source is version 2; the supersede requires that precondition.
    let (status, draft) = arch::call(
        &f.running,
        "architecture.artifacts_supersede",
        json!({ "id": source_id }),
        Some("\"2\""),
    )
    .await;
    assert_eq!(status, 201, "{draft}");
    let draft_id = arch::id_of(&draft);

    // No caller re-supplies the body: the draft already carries the source entries.
    let entries = arch::ok(
        &f.running,
        "architecture.artifacts_entries",
        json!({ "id": draft_id }),
        None,
    )
    .await;
    let items = entries["items"]
        .as_array()
        .unwrap_or_else(|| panic!("no entries page: {entries}"));
    assert_eq!(
        items.len(),
        1,
        "the draft carries the source entry: {entries}"
    );
    assert_eq!(items[0]["axis_a"], "compliance_review", "{entries}");
    assert_eq!(items[0]["value"], "present", "{entries}");

    let reapproved = arch::approve_artifact(&f.running, &draft_id).await;
    assert_eq!(reapproved["status"], "approved", "{reapproved}");
    assert_eq!(
        reapproved["id"], draft_id,
        "the approved row is the draft: {reapproved}"
    );
}
