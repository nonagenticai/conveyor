//! CONTENT WP3 (conveyor#2942) — browser QA enqueue, the `content.qa_report/1` document and the
//! plan-sha delivery gate.
//!
//! `@verify=contentwp3.1` `qa_page_runner_viewport_matrix`: `media.qa_page` accepts a stored dist
//! document or loopback base URL with a page path set, a viewport matrix and click-through
//! expectations, refuses a remote URL without `allow_network`, applies page and viewport caps,
//! and declares `report.json` and `screenshots.zip` under resource caps.
//! `@verify=contentwp3.2` `qa_report_and_gate`: `content.qa_record` stores a `content.qa_report/1`
//! document bound to `page_plan_sha`, `source_commit`, profile, viewports, checks, status and the
//! report.json / screenshots.zip hashes, and refuses a blocking defect with status pass.
//! `@verify=contentwp3.3` `qa_plan_sha_gate`: the QA gate accepts a matching `page_plan_sha` and
//! `source_commit` and refuses a stale or different plan sha or source commit with the
//! `qa_report_not_passing` error and no delivery eligibility.
//!
//! Run with `conveyor-actions --test content_qa`.

use crate::support;

use conveyor_actions::content::delivery::QA_REPORT_SCHEMA as DELIVERY_QA_SCHEMA;
use conveyor_actions::content::qa::{
    QA_GATE_ERROR, QA_REPORT_SCHEMA, QaGateExpectation, qa_gate_tx,
};
use conveyor_media::browser::qa_page as media_qa;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn field_error(body: &Value, field: &str, code: &str) -> bool {
    body["errors"]
        .as_array()
        .map(|errors| {
            errors
                .iter()
                .any(|entry| entry["field"] == json!(field) && entry["code"] == json!(code))
        })
        .unwrap_or(false)
}

async fn latest_job_payload(
    pg: &support::Pg,
    tenant: conveyor_domain::TenantId,
    kind: &str,
) -> Value {
    let mut tx = store::begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scoped job read");
    let (payload,): (Value,) =
        sqlx::query_as("SELECT payload FROM job WHERE kind = $1 ORDER BY created_at DESC LIMIT 1")
            .bind(kind)
            .fetch_one(&mut *tx)
            .await
            .expect("the action enqueued a job");
    tx.commit().await.expect("commit");
    payload
}

async fn job_count(pg: &support::Pg, tenant: conveyor_domain::TenantId, kind: &str) -> i64 {
    let mut tx = store::begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scoped job count");
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM job WHERE kind = $1")
        .bind(kind)
        .fetch_one(&mut *tx)
        .await
        .expect("count the jobs");
    tx.commit().await.expect("commit");
    count
}

fn checks_with_failure(failing: Option<&str>) -> Value {
    let checks: Vec<Value> = media_qa::CHECK_IDS
        .iter()
        .map(|id| {
            json!({
                "id": id,
                "name": id,
                "ok": Some(*id) != failing,
                "blocking": true,
                "detail": if Some(*id) == failing { "blocking defect" } else { "ok" },
            })
        })
        .collect();
    Value::Array(checks)
}

fn clean_result() -> Value {
    json!({
        "schema": "content.qa_page_report/1",
        "kind": "media.qa_page",
        "status": "pass",
        "viewports": [
            {"name": "desktop", "width": 1440, "height": 900},
            {"name": "mobile", "width": 390, "height": 844}
        ],
        "profile": {"name": "content.qa", "runner": "media.qa_page"},
        "checks": checks_with_failure(None),
        "artifacts": [
            {
                "name": "report.json",
                "sha256": "c".repeat(64),
                "bytes": 1024,
                "content_type": "application/json"
            },
            {
                "name": "screenshots.zip",
                "sha256": "d".repeat(64),
                "bytes": 2048,
                "content_type": "application/zip"
            }
        ],
        "summary": {"pages": 1, "viewports": 2, "screenshots": 2, "blocking_failures": 0}
    })
}

fn passing_page_checks() -> Value {
    json!([
        {"name": "copy", "ok": true},
        {"name": "evidence", "ok": true},
        {"name": "figure", "ok": true},
        {"name": "seo", "ok": true},
        {"name": "caveats", "ok": true}
    ])
}

async fn record_report(
    running: &support::Running,
    plan_sha: &str,
    source_commit: &str,
    result: Value,
    status: Option<&str>,
) -> (u16, Value) {
    let mut input = json!({
        "page_plan_sha": plan_sha,
        "source_commit": source_commit,
        "profile": "content.qa",
        "result": result,
        "checks": passing_page_checks(),
    });
    if let Some(status) = status {
        input["status"] = json!(status);
    }
    running
        .invoke("content.qa_record", TOKEN, input, None, None, None)
        .await
}

// @verify=contentwp3.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn qa_page_runner_viewport_matrix() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let registry = conveyor_actions::registry::registry();
    let spec = registry
        .get("media.qa_page")
        .expect("media.qa_page is registered");
    assert_eq!(spec.effect.as_str(), "write");
    assert_eq!(spec.scope_names(), vec!["capabilities:write"]);
    assert_eq!(media_qa::KIND, "media.qa_page");
    assert_eq!(media_qa::DEFAULT_MIN_BODY_FONT_PX, 16.0);
    const {
        assert!(media_qa::MAX_PAGES >= 1);
        assert!(media_qa::MAX_VIEWPORTS >= 1);
        assert!(media_qa::MAX_SCREENSHOTS_ZIP_BYTES > 0);
    }

    // A loopback base URL with a page set, viewport matrix and click-through expectations
    // enqueues one media.qa_page job declaring report.json and screenshots.zip under caps.
    let (status, enqueued) = running
        .invoke(
            "media.qa_page",
            TOKEN,
            json!({
                "base_url": "http://127.0.0.1:45999",
                "pages": ["/", "/docs"],
                "viewports": [
                    {"name": "desktop", "width": 1440, "height": 900},
                    {"name": "mobile", "width": 390, "height": 844}
                ],
                "click_through": [
                    {
                        "page": "/",
                        "selector": "#docs-link",
                        "viewport": "desktop",
                        "expect_url": "/docs"
                    }
                ],
                "allow_network": false,
                "min_body_font_px": 16.0
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "media.qa_page: {enqueued}");
    let out = output(&enqueued);
    assert_eq!(out["kind"], json!("media.qa_page"));
    assert!(out["job_id"].is_string(), "{out}");

    let payload = latest_job_payload(&pg, seeded.tenant, "media.qa_page").await;
    let params = &payload["params"];
    assert_eq!(
        params["base_url"],
        json!("http://127.0.0.1:45999/"),
        "the parsed URL is recorded canonically (origin with a trailing slash): {payload}"
    );
    assert_eq!(params["pages"], json!(["/", "/docs"]));
    assert_eq!(params["viewports"].as_array().map(Vec::len), Some(2));
    assert_eq!(
        params["viewports"][0]["name"],
        json!("desktop"),
        "viewports sorted canonically: {payload}"
    );
    assert_eq!(params["click_through"].as_array().map(Vec::len), Some(1));
    assert_eq!(params["allow_network"], json!(false));
    assert_eq!(params["min_body_font_px"], json!(16.0));
    let outputs = payload["outputs"].as_array().expect("declared outputs");
    assert_eq!(outputs.len(), 2, "{payload}");
    assert!(
        outputs
            .iter()
            .any(|entry| entry["name"] == json!("report.json"))
    );
    assert!(
        outputs
            .iter()
            .any(|entry| entry["name"] == json!("screenshots.zip"))
    );
    let limits = &payload["limits"];
    assert!(
        limits["cpu_millis"].as_u64().is_some_and(|v| v > 0),
        "{payload}"
    );
    assert!(
        limits["memory_bytes"]
            .as_i64()
            .is_some_and(|v| v >= 2 * 1024 * 1024 * 1024),
        "{payload}"
    );
    assert!(
        limits["wall_secs"].as_i64().is_some_and(|v| v > 0),
        "{payload}"
    );
    let declared_total: i64 = outputs
        .iter()
        .map(|entry| entry["max_bytes"].as_i64().unwrap_or(0))
        .sum();
    assert!(
        limits["max_output_bytes"].as_i64().unwrap_or(0) >= declared_total,
        "the declared output total fits the byte cap: {payload}"
    );
    let envelope: conveyor_domain::runner::JobEnvelope =
        serde_json::from_value(payload.clone()).expect("the dispatcher reads this payload");
    assert_eq!(envelope.outputs.len(), 2);

    // A remote URL without allow_network is refused before any job exists.
    let (status, refused) = running
        .invoke(
            "media.qa_page",
            TOKEN,
            json!({"base_url": "https://example.com/", "pages": ["/"]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "remote URL refused: {refused}");
    assert_eq!(refused["type"], json!("remote_url_not_allowed"));
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("allow_network"),
        "{refused}"
    );
    assert!(
        field_error(&refused, "base_url", "remote_url_not_allowed"),
        "{refused}"
    );
    assert_eq!(job_count(&pg, seeded.tenant, "media.qa_page").await, 1);

    // Per-job page, viewport and byte caps apply before enqueue.
    let too_many_pages: Vec<String> = (0..=media_qa::MAX_PAGES)
        .map(|index| format!("/p{index}"))
        .collect();
    let (status, refused) = running
        .invoke(
            "media.qa_page",
            TOKEN,
            json!({"html": "<p>ok</p>", "pages": too_many_pages}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "page cap refused: {refused}");
    assert!(
        field_error(&refused, "pages", "page_cap_exceeded"),
        "{refused}"
    );
    let too_many_viewports: Vec<Value> = (0..=media_qa::MAX_VIEWPORTS)
        .map(|index| json!({"name": format!("v{index}"), "width": 800, "height": 600}))
        .collect();
    let (status, refused) = running
        .invoke(
            "media.qa_page",
            TOKEN,
            json!({"html": "<p>ok</p>", "viewports": too_many_viewports}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "viewport cap refused: {refused}");
    assert!(
        field_error(&refused, "viewports", "viewport_cap_exceeded"),
        "{refused}"
    );
    assert_eq!(job_count(&pg, seeded.tenant, "media.qa_page").await, 1);

    // A stored dist document is served through the same runner.
    let html = "<!doctype html><html><body><p>stored dist</p></body></html>";
    let (status, composed) = running
        .invoke(
            "documents.compose",
            TOKEN,
            json!({"title": "Dist document", "body": html, "meta": {}}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "documents.compose: {composed}");
    let dist_id = output(&composed)["id"]
        .as_str()
        .expect("dist document id")
        .to_owned();
    let (status, dist_job) = running
        .invoke(
            "media.qa_page",
            TOKEN,
            json!({"dist_document_id": dist_id, "pages": ["/"]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "media.qa_page dist document: {dist_job}");
    let payload = latest_job_payload(&pg, seeded.tenant, "media.qa_page").await;
    assert_eq!(payload["params"]["dist_html"], json!(html));
    assert_eq!(payload["params"]["source_kind"], json!("dist_document"));
    assert_eq!(
        payload["params"]["source_document_id"],
        json!(dist_id),
        "{payload}"
    );
    assert_eq!(job_count(&pg, seeded.tenant, "media.qa_page").await, 2);
    running.shutdown().await;
}

// @verify=contentwp3.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn qa_report_and_gate() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // The QA runner action is reachable and enqueues before the report is recorded.
    let (status, enqueued) = running
        .invoke(
            "media.qa_page",
            TOKEN,
            json!({"base_url": "http://127.0.0.1:45999", "pages": ["/"]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "media.qa_page: {enqueued}");

    let plan_sha = "a".repeat(64);
    let source_commit = "b".repeat(40);
    let (status, recorded) = record_report(
        &running,
        &plan_sha,
        &source_commit,
        clean_result(),
        Some("pass"),
    )
    .await;
    assert_eq!(status, 200, "content.qa_record clean: {recorded}");
    let out = output(&recorded);
    assert_eq!(out["schema"], json!("content.qa_report/1"));
    assert_eq!(out["status"], json!("pass"));
    assert_eq!(out["delivery_eligible"], json!(true));
    assert_eq!(out["page_plan_sha"], json!(plan_sha));
    assert_eq!(out["source_commit"], json!(source_commit));
    assert_eq!(out["profile"], json!("content.qa"));
    assert_eq!(out["viewports"].as_array().map(Vec::len), Some(2));
    let checks = out["checks"].as_array().expect("checks");
    assert_eq!(checks.len(), 15, "10 browser QA + 5 page checks: {out}");
    assert!(
        checks
            .iter()
            .any(|check| check["name"] == json!("console_errors") && check["ok"] == json!(true))
    );
    assert!(
        checks
            .iter()
            .any(|check| check["name"] == json!("copy") && check["ok"] == json!(true))
    );
    assert_eq!(out["report_json_sha256"], json!("c".repeat(64)));
    assert_eq!(out["screenshots_zip_sha256"], json!("d".repeat(64)));
    assert_eq!(out["artifacts"].as_array().map(Vec::len), Some(2));
    assert_eq!(out["created"], json!(true));
    assert_eq!(out["failed_checks"], json!([]));
    let clean_document_id = out["document_id"].as_str().expect("document id").to_owned();

    // The stored document carries meta.qa_report bound to the plan sha, source commit and hashes.
    let (status, got) = running
        .invoke(
            "documents.get",
            TOKEN,
            json!({"id": clean_document_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "documents.get QA report: {got}");
    let got = output(&got);
    assert_eq!(got["meta"]["schema"], json!("content.qa_report/1"));
    let qa = &got["meta"]["qa_report"];
    assert_eq!(qa["schema"], json!("content.qa_report/1"));
    assert_eq!(qa["page_plan_sha"], json!(plan_sha));
    assert_eq!(qa["source_commit"], json!(source_commit));
    assert_eq!(qa["status"], json!("pass"));
    assert_eq!(qa["profile"]["name"], json!("content.qa"));
    assert_eq!(qa["profile"]["runner"], json!("media.qa_page"));
    assert_eq!(qa["viewports"].as_array().map(Vec::len), Some(2));
    assert_eq!(qa["checks"].as_array().map(Vec::len), Some(15));
    let artifacts = qa["artifacts"].as_array().expect("artifacts");
    assert!(artifacts.iter().any(|artifact| {
        artifact["name"] == json!("report.json") && artifact["sha256"] == json!("c".repeat(64))
    }));
    assert!(artifacts.iter().any(|artifact| {
        artifact["name"] == json!("screenshots.zip") && artifact["sha256"] == json!("d".repeat(64))
    }));
    assert!(
        qa["build_outputs_sha256"]
            .as_str()
            .is_some_and(|value| value.len() == 64),
        "{qa}"
    );

    // A repeat is idempotent: the same document id, created false.
    let (status, repeat) = record_report(
        &running,
        &plan_sha,
        &source_commit,
        clean_result(),
        Some("pass"),
    )
    .await;
    assert_eq!(status, 200, "repeat content.qa_record: {repeat}");
    assert_eq!(output(&repeat)["document_id"], json!(clean_document_id));
    assert_eq!(output(&repeat)["created"], json!(false));

    // Any blocking defect cannot be stored with status pass.
    for defect in [
        "horizontal_overflow",
        "console_errors",
        "failed_assets",
        "anchors",
        "click_through",
        "legibility",
    ] {
        let mut result = clean_result();
        result["status"] = json!("fail");
        result["checks"] = checks_with_failure(Some(defect));
        let (status, refused) =
            record_report(&running, &plan_sha, &source_commit, result, Some("pass")).await;
        assert_eq!(status, 422, "{defect} with status pass refused: {refused}");
        assert_eq!(
            refused["type"],
            json!("qa_blocking_check_failed"),
            "{defect}: {refused}"
        );
        assert!(
            refused["detail"]
                .as_str()
                .unwrap_or_default()
                .contains(defect),
            "{defect}: {refused}"
        );
    }

    // The same blocking defect is recorded as a failed report with no delivery eligibility.
    let mut failing = clean_result();
    failing["status"] = json!("fail");
    failing["checks"] = checks_with_failure(Some("console_errors"));
    let (status, failed) =
        record_report(&running, &plan_sha, &source_commit, failing, Some("fail")).await;
    assert_eq!(status, 200, "failing report stored: {failed}");
    let failed = output(&failed);
    assert_eq!(failed["status"], json!("fail"));
    assert_eq!(failed["delivery_eligible"], json!(false));
    assert_eq!(failed["failed_checks"], json!(["console_errors"]));
    assert_eq!(failed["created"], json!(true));
    assert_ne!(failed["document_id"], json!(clean_document_id));
    running.shutdown().await;
}

// @verify=contentwp3.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn qa_plan_sha_gate() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    assert_eq!(QA_REPORT_SCHEMA, DELIVERY_QA_SCHEMA);
    assert_eq!(QA_GATE_ERROR, "qa_report_not_passing");

    let plan_sha = "a".repeat(64);
    let source_commit = "b".repeat(40);
    let (status, clean) = record_report(
        &running,
        &plan_sha,
        &source_commit,
        clean_result(),
        Some("pass"),
    )
    .await;
    assert_eq!(status, 200, "clean report: {clean}");
    let clean_id = output(&clean)["document_id"]
        .as_str()
        .expect("clean report id")
        .to_owned();

    let mut failing = clean_result();
    failing["status"] = json!("fail");
    failing["checks"] = checks_with_failure(Some("console_errors"));
    let (status, failed) =
        record_report(&running, &plan_sha, &source_commit, failing, Some("fail")).await;
    assert_eq!(status, 200, "failed report: {failed}");
    let failed_id = output(&failed)["document_id"]
        .as_str()
        .expect("failed report id")
        .to_owned();

    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped gate transaction");
    let clean_uuid = Uuid::parse_str(&clean_id).expect("clean uuid");
    let failed_uuid = Uuid::parse_str(&failed_id).expect("failed uuid");

    // A matching page_plan_sha and source_commit is accepted with delivery eligibility.
    let verdict = qa_gate_tx(
        &mut tx,
        seeded.tenant,
        clean_uuid,
        &QaGateExpectation {
            page_plan_sha: &plan_sha,
            source_commit: &source_commit,
            build_outputs_sha256: None,
        },
        "content.page_open_pr",
    )
    .await
    .expect("matching QA report accepted");
    assert_eq!(verdict.status, "pass");
    assert!(verdict.delivery_eligible);
    assert_eq!(verdict.page_plan_sha, plan_sha);
    assert_eq!(verdict.source_commit, source_commit);
    assert_eq!(verdict.gate, "content.page_open_pr");
    assert!(verdict.checks.iter().all(|check| check.ok));
    assert!(!verdict.artifacts.is_empty());

    // A stale or different page_plan_sha is refused with the QA-gate error and no eligibility.
    let other_plan_sha = "e".repeat(64);
    let error = qa_gate_tx(
        &mut tx,
        seeded.tenant,
        clean_uuid,
        &QaGateExpectation {
            page_plan_sha: &other_plan_sha,
            source_commit: &source_commit,
            build_outputs_sha256: None,
        },
        "content.page_open_pr",
    )
    .await
    .expect_err("stale page_plan_sha refused");
    assert_eq!(error.status, 422);
    assert_eq!(error.code, "qa_report_not_passing");
    assert!(
        error.detail.contains("page_plan_sha"),
        "gate refusal names page_plan_sha: {}",
        error.detail
    );
    assert!(
        error.detail.contains("delivery eligibility: false"),
        "stale page_plan_sha has no delivery eligibility: {}",
        error.detail
    );

    // A stale or different source_commit is refused with the QA-gate error and no eligibility.
    let other_commit = "f".repeat(40);
    let error = qa_gate_tx(
        &mut tx,
        seeded.tenant,
        clean_uuid,
        &QaGateExpectation {
            page_plan_sha: &plan_sha,
            source_commit: &other_commit,
            build_outputs_sha256: None,
        },
        "content.page_open_pr",
    )
    .await
    .expect_err("stale source_commit refused");
    assert_eq!(error.status, 422);
    assert_eq!(error.code, "qa_report_not_passing");
    assert!(
        error.detail.contains("source_commit"),
        "gate refusal names source_commit: {}",
        error.detail
    );
    assert!(
        error.detail.contains("delivery eligibility: false"),
        "stale source_commit has no delivery eligibility: {}",
        error.detail
    );

    // A non-passing report bound to the same plan sha and commit is refused too.
    let error = qa_gate_tx(
        &mut tx,
        seeded.tenant,
        failed_uuid,
        &QaGateExpectation {
            page_plan_sha: &plan_sha,
            source_commit: &source_commit,
            build_outputs_sha256: None,
        },
        "content.page_open_pr",
    )
    .await
    .expect_err("failed report refused");
    assert_eq!(error.code, "qa_report_not_passing");
    assert!(error.detail.contains("fail"), "{}", error.detail);
    tx.commit().await.expect("commit gate transaction");
    running.shutdown().await;
}
