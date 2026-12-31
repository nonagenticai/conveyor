//! Closure-gate honesty (anchor #4725): a programme project's track must select an output class.
//!
//! `cargo test -p conveyor-actions --test integration required_outputs::`

use crate::support;

use serde_json::json;
use support::close::*;

/// @verify=CLOSEGATE.9 — a project whose track has no output class is refused, naming the
/// track; a class-covered track closes.
///
/// H8 — `class_for` returns None for a non-exempt programme project: the close is refused
/// `closure_output_class_missing` naming the track.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_track_without_a_class_is_reported() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    set_programme_meta(&running, &project, json!({"track": "agent"})).await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_output_class_missing", "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("agent"),
        "the refusal names the track: {body}"
    );
    assert_eq!(project_status(&running, &project).await, "active");

    // The standard's v2-built class covers track "v2": the same project closes.
    set_programme_meta(&running, &project, json!({"track": "v2"})).await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "a class-covered track closes: {body}");
    assert_eq!(output(&body)["project"]["status"], "closed", "{body}");
}
