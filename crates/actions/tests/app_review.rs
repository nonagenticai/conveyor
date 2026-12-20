//! conveyor#1992 — app-review capture and scoring, end to end through the action registry (W2V gap U6).
//!
//! `cargo test -p conveyor-actions --test app_review`
//!
//! - capture_ingest: a PNG screenshot becomes one `app_capture` backed by the stored document; a
//!   PDF is a typed refusal that writes no row; another tenant cannot reach the capture.
//! - assess_from_capture: `app_review.start` runs the app critique and persists a `complete`
//!   review tied to the capture; an unknown capture is a typed not-found naming the id.
//! - review_report: a complete review reports its capture reference, scores and every finding; a
//!   `running` review is a typed conflict naming the review.

#[path = "support/mod.rs"]
mod support;

use base64::Engine as _;
use conveyor_actions::{Authority, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

/// The 1×1 transparent PNG every capture in this file uploads.
const PNG_1X1: &str =
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=";

fn request(action: &str, input: Value, actor_kind: &str, actor_id: Uuid) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id,
        actor_kind: actor_kind.to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: Some(format!("rid-{action}")),
        trace_id: Some(format!("trace-{action}")),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

async fn invoke_action(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
) -> Result<conveyor_actions::InvokeOutcome, conveyor_actions::ActionError> {
    invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(action, input, "user", seeded.user_id),
    )
    .await
}

/// Store one PNG capture as `seeded` and return the action's output document.
///
/// `app_review.capture` answers `201 Created` (`HandlerOutput::created`) — the same success status
/// `documents.create` returns.
async fn capture(pg: &support::Pg, seeded: &support::Seeded, app_identifier: &str) -> Value {
    let captured = invoke_action(
        pg,
        seeded,
        "app_review.capture",
        json!({
            "app_identifier": app_identifier,
            "content_base64": PNG_1X1,
            "content_type": "image/png",
            "title": "app screen",
        }),
    )
    .await
    .expect("the capture is stored");
    assert_eq!(captured.status, 201, "{}", captured.body);
    captured.body["output"].clone()
}

/// Start the review over `capture_id` and return the completed review's output document.
async fn start(pg: &support::Pg, seeded: &support::Seeded, capture_id: Uuid) -> Value {
    let started = invoke_action(
        pg,
        seeded,
        "app_review.start",
        json!({ "capture_id": capture_id }),
    )
    .await
    .expect("the review starts");
    assert_eq!(started.status, 200, "{}", started.body);
    assert_eq!(
        started.body["output"]["status"], "complete",
        "{}",
        started.body
    );
    started.body["output"].clone()
}

/// The stored `app_review` row: `(capture_id, status, scores, findings)`.
async fn review_row(
    pg: &support::Pg,
    seeded: &support::Seeded,
    review_id: Uuid,
) -> (Uuid, String, Value, Value) {
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let row: (Uuid, String, Value, Value) = sqlx::query_as(
        "SELECT capture_id, status, scores, findings FROM app_review \
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(review_id)
    .fetch_one(&mut *tx)
    .await
    .expect("read the review row");
    tx.commit().await.expect("commit");
    row
}

/// The number of `app_capture` rows `seeded`'s tenant holds.
async fn capture_count(pg: &support::Pg, seeded: &support::Seeded) -> i64 {
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM app_capture WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&mut *tx)
        .await
        .expect("count the captures");
    tx.commit().await.expect("commit");
    count
}

fn uuid_of(output: &Value, field: &str) -> Uuid {
    Uuid::parse_str(
        output[field]
            .as_str()
            .unwrap_or_else(|| panic!("{field} is a uuid: {output}")),
    )
    .unwrap_or_else(|error| panic!("{field} is a uuid ({error}): {output}"))
}

/// @verify=APPREVIEW.P1.1 — a screenshot is ingested and returned with its id, media type and app identifier.
/// @verify=APPREVIEW.P1.2 — a PDF is a validation refusal and no capture row is written.
/// @verify=APPREVIEW.P1.3 — another tenant cannot reach the capture.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn capture_ingest() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // P1.2 first, on a tenant with no captures: the refusal writes nothing at all.
    let refused = invoke_action(
        &pg,
        &seeded,
        "app_review.capture",
        json!({
            "app_identifier": "com.example.app",
            "content_base64": PNG_1X1,
            "content_type": "application/pdf",
        }),
    )
    .await
    .expect_err("a PDF is not inspectable media");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "invalid_media_type");
    assert!(
        refused.detail.contains("application/pdf"),
        "the refusal names the media type: {}",
        refused.detail
    );
    assert_eq!(
        capture_count(&pg, &seeded).await,
        0,
        "an unsupported media type writes no capture row"
    );

    // P1.1 — the PNG capture is stored through the document path and returned in full.
    let captured = capture(&pg, &seeded, "com.example.app").await;
    let capture_id = uuid_of(&captured, "id");
    assert_eq!(captured["app_identifier"], "com.example.app");
    assert_eq!(captured["media_type"], "image/png");
    assert!(
        captured["created_at"].is_string(),
        "the capture names when it was recorded: {captured}"
    );
    assert_eq!(
        capture_count(&pg, &seeded).await,
        1,
        "exactly one capture row is written"
    );

    // The capture is backed by the stored document: the uploaded bytes read back unchanged.
    let document_id = uuid_of(&captured, "document_id");
    let downloaded = invoke_action(
        &pg,
        &seeded,
        "documents.download",
        json!({ "id": document_id }),
    )
    .await
    .expect("the captured document reads");
    assert_eq!(downloaded.status, 200, "{}", downloaded.body);
    assert_eq!(downloaded.body["output"]["content_type"], "image/png");
    let engine = base64::engine::general_purpose::STANDARD;
    let stored = engine
        .decode(
            downloaded.body["output"]["content_base64"]
                .as_str()
                .expect("the stored bytes are base64"),
        )
        .expect("the stored bytes decode");
    assert_eq!(
        stored,
        engine.decode(PNG_1X1).expect("the fixture decodes"),
        "the capture stored the uploaded screenshot"
    );

    // P1.3 — tenant B cannot reach tenant A's capture.
    let other = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let crossed = invoke_action(
        &pg,
        &other,
        "app_review.start",
        json!({ "capture_id": capture_id }),
    )
    .await
    .expect_err("another tenant's capture is not reachable");
    assert_eq!(crossed.status, 404, "{crossed:?}");
    assert_eq!(crossed.code, "capture_not_found");
}

/// @verify=APPREVIEW.P2.1 — starting a review persists the scores and findings against the capture id.
/// @verify=APPREVIEW.P2.2 — an unknown capture is refused and the refusal names the id.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn assess_from_capture() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let captured = capture(&pg, &seeded, "com.example.app").await;
    let capture_id = uuid_of(&captured, "id");

    let review = start(&pg, &seeded, capture_id).await;
    let review_id = uuid_of(&review, "id");
    assert_eq!(review["capture_id"], capture_id.to_string());
    assert!(
        review["scores"].is_object(),
        "the review carries a scorecard: {review}"
    );
    assert!(
        review["scores"]["overall_score"].is_number(),
        "the scorecard is scored, not empty: {review}"
    );
    assert!(
        review["findings"].is_array(),
        "the review carries a findings list: {review}"
    );

    let (stored_capture, status, scores, findings) = review_row(&pg, &seeded, review_id).await;
    assert_eq!(
        stored_capture, capture_id,
        "the review's scores are tied to the capture id"
    );
    assert_eq!(status, "complete");
    assert_eq!(
        scores, review["scores"],
        "the stored scores are the returned scores"
    );
    assert_eq!(
        findings, review["findings"],
        "the stored findings are the returned findings"
    );

    // P2.2 — no capture with that id: the refusal names it.
    let missing = Uuid::now_v7();
    let refused = invoke_action(
        &pg,
        &seeded,
        "app_review.start",
        json!({ "capture_id": missing }),
    )
    .await
    .expect_err("an unknown capture is refused");
    assert_eq!(refused.status, 404, "{refused:?}");
    assert_eq!(refused.code, "capture_not_found");
    assert!(
        refused.detail.contains(&missing.to_string()),
        "the refusal names the missing capture: {}",
        refused.detail
    );
}

/// @verify=APPREVIEW.P3.1 — the completed review's report carries the capture, scores and every finding.
/// @verify=APPREVIEW.P3.2 — a running review renders no report and the refusal names the review.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_report() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let captured = capture(&pg, &seeded, "com.example.app").await;
    let capture_id = uuid_of(&captured, "id");
    let review = start(&pg, &seeded, capture_id).await;
    let review_id = uuid_of(&review, "id");

    let reported = invoke_action(
        &pg,
        &seeded,
        "app_review.report",
        json!({ "review_id": review_id }),
    )
    .await
    .expect("the report reads");
    assert_eq!(reported.status, 200, "{}", reported.body);
    let report = &reported.body["output"];
    assert_eq!(
        report["capture_id"],
        capture_id.to_string(),
        "the report carries the capture reference"
    );
    assert_eq!(
        report["scores"], review["scores"],
        "the report carries the scores"
    );
    let expected = review["findings"]
        .as_array()
        .expect("the review's findings list");
    let rendered = report["findings"]
        .as_array()
        .expect("the report's findings list");
    assert_eq!(
        rendered.len(),
        expected.len(),
        "the report carries every finding: {report}"
    );
    for finding in expected {
        assert!(
            rendered.contains(finding),
            "the report carries the finding: {finding}"
        );
    }
    let (_, status, scores, findings) = review_row(&pg, &seeded, review_id).await;
    assert_eq!(status, "complete");
    assert_eq!(
        report["scores"], scores,
        "the report is the persisted scorecard"
    );
    assert_eq!(
        report["findings"], findings,
        "the report is the persisted findings list"
    );

    // P3.2 — a review still `running`, inserted directly, renders no report.
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let running_capture: Uuid = sqlx::query_scalar(
        "INSERT INTO app_capture (tenant_id, app_identifier, document_id, media_type) \
         VALUES ($1, 'com.example.running', $2, 'image/png') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::now_v7())
    .fetch_one(&mut *tx)
    .await
    .expect("insert a capture");
    let running_review: Uuid = sqlx::query_scalar(
        "INSERT INTO app_review (tenant_id, capture_id) VALUES ($1, $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(running_capture)
    .fetch_one(&mut *tx)
    .await
    .expect("insert a running review");
    tx.commit().await.expect("commit");

    let refused = invoke_action(
        &pg,
        &seeded,
        "app_review.report",
        json!({ "review_id": running_review }),
    )
    .await
    .expect_err("a running review renders no report");
    assert_eq!(refused.status, 409, "{refused:?}");
    assert_eq!(refused.code, "review_incomplete");
    assert!(
        refused.detail.contains(&running_review.to_string()),
        "the refusal names the incomplete review: {}",
        refused.detail
    );
    let (_, status, scores, findings) = review_row(&pg, &seeded, running_review).await;
    assert_eq!(status, "running", "the refused review is left untouched");
    assert_eq!(
        scores,
        json!({}),
        "no scores are invented for a running review"
    );
    assert_eq!(
        findings,
        json!([]),
        "no findings are invented for a running review"
    );
}
