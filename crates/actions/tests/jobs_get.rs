//! @verify=B08.5 — `jobs.get` reads one tenant job.
//!
//! Then: the response carries the job's status and recorded outputs (the latest `runner_run`
//! result document), and an id from another tenant is a 404 — never a 403 that confirms it.
//!
//! #1847 (JG.1–JG.3): the same read also returns the latest attempt — its result
//! unchanged, its progress and timestamps — and that attempt's artefacts with their hashes and
//! byte counts, so a dispatched pod job's verdict is inspectable without a pod token.

#[path = "support/mod.rs"]
mod support;

use conveyor_store::jobs;
use conveyor_store::runner::{self, ArtefactRow, Inserted, NewRun};
use serde_json::json;
use uuid::Uuid;

/// Insert a pending job for `tenant_id`; no worker claims it, so it carries no attempt.
async fn pending_job(pg: &support::Pg, tenant_id: Uuid) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO job (tenant_id, kind, dedupe_key, status, attempts)
         VALUES ($1, 'event.prune', $2, 'pending', 0) RETURNING id",
    )
    .bind(tenant_id)
    .bind(Uuid::now_v7().to_string())
    .fetch_one(&pg.super_pool)
    .await
    .expect("a pending job")
}

#[tokio::test]
async fn jobs_get_reads_status_and_recorded_outputs_and_hides_other_tenants() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, submitted) = running
        .invoke(
            "media.render_html",
            "dev:alice",
            json!({"html": "<p>one page</p>"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{submitted}");
    let job_id = submitted["output"]["job_id"]
        .as_str()
        .expect("job id")
        .parse::<Uuid>()
        .expect("uuid");

    // The runner records the attempt's result document; that is the job's recorded output.
    let result = json!({
        "status": "succeeded",
        "artefacts": [{
            "name": "render.pdf",
            "sha256": "a".repeat(64),
            "bytes": 4,
            "content_type": "application/pdf",
        }],
        "outputs": [{"name": "render.pdf"}]
    });
    // A pod writes only on the live attempt: claim the job first, or the fenced UPDATE refuses.
    let claimed = jobs::claim(&pg.runtime, seeded.tenant, 60)
        .await
        .expect("claim")
        .expect("the enqueued job is due");
    assert_eq!(claimed.id, job_id);
    assert_eq!(claimed.attempts, 1);

    let begun = runner::begin(
        &pg.runtime,
        seeded.tenant,
        &NewRun {
            job_id,
            attempt: 1,
            image: "registry.invalid/conveyor-media-browser:test",
            namespace: "conveyor-runners",
            job_name: "jobs-get",
            instruction: json!({"schema": "runner/v1", "job_id": job_id, "attempt": 1}),
        },
    )
    .await
    .expect("begin the attempt")
    .expect("a fresh (job, attempt) inserts");
    assert_eq!(begun.job_id, job_id);
    assert!(
        runner::record_result(&pg.runtime, seeded.tenant, job_id, 1, &result)
            .await
            .expect("record the result")
    );
    // The poll that consumes the result normally finishes the job; the read is what is under test.
    sqlx::query("UPDATE job SET status = 'succeeded', updated_at = now() WHERE id = $1")
        .bind(job_id)
        .execute(&pg.super_pool)
        .await
        .expect("finish the job");

    let (status, body) = running
        .invoke(
            "jobs.get",
            "dev:alice",
            json!({"id": job_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let output = &body["output"];
    assert_eq!(output["status"], json!("succeeded"), "{output}");
    assert_eq!(output["kind"], json!("media.render_html"), "{output}");
    let recorded = output.get("outputs").expect("the recorded outputs");
    assert_eq!(
        recorded, &result,
        "the runner result is the recorded output"
    );

    // Another tenant's job id is the same 404 as an id that never existed.
    let other_tenant: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ('dev-b', 'Other') RETURNING id",
    )
    .fetch_one(&pg.super_pool)
    .await
    .expect("a second tenant");
    let other_job: Uuid = sqlx::query_scalar(
        "INSERT INTO job (tenant_id, kind, dedupe_key, status, attempts)
         VALUES ($1, 'event.prune', $2, 'pending', 0) RETURNING id",
    )
    .bind(other_tenant)
    .bind(Uuid::now_v7().to_string())
    .fetch_one(&pg.super_pool)
    .await
    .expect("another tenant's job");
    let (status, body) = running
        .invoke(
            "jobs.get",
            "dev:alice",
            json!({"id": other_job}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{body}");
}

/// @verify=JG.1 — a succeeded job returns its latest attempt result and artefacts.
#[tokio::test]
async fn a_succeeded_job_returns_its_latest_attempt_and_artefacts() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let job_id = pending_job(&pg, seeded.tenant_id).await;
    // The pod's writes are fenced on the live attempt, so claim the job first.
    let claimed = jobs::claim(&pg.runtime, seeded.tenant, 60)
        .await
        .expect("claim")
        .expect("the enqueued job is due");
    assert_eq!(claimed.id, job_id);

    let run = runner::begin(
        &pg.runtime,
        seeded.tenant,
        &NewRun {
            job_id,
            attempt: 1,
            image: "registry.invalid/conveyor-runner:test",
            namespace: "conveyor-runners",
            job_name: "jobs-get-attempt",
            instruction: json!({"schema": "runner/v1", "job_id": job_id, "attempt": 1}),
        },
    )
    .await
    .expect("begin the attempt")
    .expect("a fresh (job, attempt) inserts");
    assert_eq!(run.attempt, 1);

    // The result document must round-trip unchanged: nested objects and arrays included.
    let result = json!({
        "scenario": "the report renders",
        "outcome": "passed",
        "steps": [{"name": "open", "ok": true}, {"name": "assert", "ok": true}],
        "counts": {"passed": 2, "failed": 0}
    });
    assert!(
        runner::record_result(&pg.runtime, seeded.tenant, job_id, 1, &result)
            .await
            .expect("record the result")
    );

    let report = ArtefactRow {
        name: "report.pdf".to_owned(),
        sha256: "a".repeat(64),
        bytes: 4,
        content_type: "application/pdf".to_owned(),
        object_key: format!("{}/jobs/report.pdf", seeded.tenant_id),
    };
    let evidence = ArtefactRow {
        name: "evidence.json".to_owned(),
        sha256: "b".repeat(64),
        bytes: 12,
        content_type: "application/json".to_owned(),
        object_key: format!("{}/jobs/evidence.json", seeded.tenant_id),
    };
    assert_eq!(
        runner::insert_artefact(&pg.runtime, seeded.tenant, run.id, &report)
            .await
            .expect("insert the report"),
        Inserted::New
    );
    assert_eq!(
        runner::insert_artefact(&pg.runtime, seeded.tenant, run.id, &evidence)
            .await
            .expect("insert the evidence"),
        Inserted::New
    );
    sqlx::query("UPDATE job SET status = 'succeeded', updated_at = now() WHERE id = $1")
        .bind(job_id)
        .execute(&pg.super_pool)
        .await
        .expect("finish the job");

    let (status, body) = running
        .invoke(
            "jobs.get",
            "dev:alice",
            json!({"id": job_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let output = &body["output"];
    assert_eq!(output["status"], json!("succeeded"), "{output}");
    assert_eq!(output["attempt"]["attempt"], json!(1), "{output}");
    assert_eq!(output["attempt"]["status"], json!("reported"), "{output}");
    assert_eq!(
        output["attempt"]["result"], result,
        "the stored result round-trips unchanged: {output}"
    );
    assert!(
        output["attempt"]["progress"].is_object(),
        "the progress document is carried: {output}"
    );

    let artefacts = output["artefacts"]
        .as_array()
        .expect("the artefact list is an array");
    assert_eq!(artefacts.len(), 2, "{output}");
    assert_eq!(artefacts[0]["name"], json!("evidence.json"), "{output}");
    assert_eq!(artefacts[0]["sha256"], json!("b".repeat(64)), "{output}");
    assert_eq!(artefacts[0]["bytes"], json!(12), "{output}");
    assert_eq!(
        artefacts[0]["content_type"],
        json!("application/json"),
        "{output}"
    );
    assert_eq!(artefacts[1]["name"], json!("report.pdf"), "{output}");
    assert_eq!(artefacts[1]["sha256"], json!("a".repeat(64)), "{output}");
    assert_eq!(artefacts[1]["bytes"], json!(4), "{output}");
    assert_eq!(
        artefacts[1]["content_type"],
        json!("application/pdf"),
        "{output}"
    );
}

/// @verify=JG.2 — another tenant's job is not found.
#[tokio::test]
async fn another_tenants_job_is_not_found() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let other = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let running = support::Running::start(&pg).await;

    // The foreign job even has an attempt and an artefact; none of it may leak.
    let other_job = pending_job(&pg, other.tenant_id).await;
    let foreign = runner::begin(
        &pg.runtime,
        other.tenant,
        &NewRun {
            job_id: other_job,
            attempt: 1,
            image: "registry.invalid/conveyor-runner:test",
            namespace: "conveyor-runners",
            job_name: "other-tenant-job",
            instruction: json!({"schema": "runner/v1", "job_id": other_job, "attempt": 1}),
        },
    )
    .await
    .expect("begin the foreign attempt")
    .expect("a fresh (job, attempt) inserts");
    runner::insert_artefact(
        &pg.runtime,
        other.tenant,
        foreign.id,
        &ArtefactRow {
            name: "secret.txt".to_owned(),
            sha256: "c".repeat(64),
            bytes: 3,
            content_type: "text/plain".to_owned(),
            object_key: "foreign/secret.txt".to_owned(),
        },
    )
    .await
    .expect("insert the foreign artefact");

    let (status, foreign_body) = running
        .invoke(
            "jobs.get",
            "dev:alice",
            json!({"id": other_job}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{foreign_body}");
    assert_eq!(foreign_body["type"], json!("not_found"), "{foreign_body}");

    // Identical to an id that never existed: the answer cannot confirm the foreign job exists.
    let (status, missing_body) = running
        .invoke(
            "jobs.get",
            "dev:alice",
            json!({"id": Uuid::nil()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{missing_body}");
    // `request_id` is unique per request; every other member must be indistinguishable, so the
    // refusal cannot confirm that the foreign job exists.
    for member in ["type", "title", "status", "detail", "instance"] {
        assert_eq!(
            foreign_body.get(member),
            missing_body.get(member),
            "`{member}` differs: {foreign_body} vs {missing_body}"
        );
    }
}

/// @verify=JG.3 — a job with no attempt yet returns the job, not an error.
#[tokio::test]
async fn a_job_with_no_attempt_returns_the_job_without_attempt_data() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // No worker claims it, so there is no `runner_run` row to report.
    let job_id = pending_job(&pg, seeded.tenant_id).await;

    let (status, body) = running
        .invoke(
            "jobs.get",
            "dev:alice",
            json!({"id": job_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let output = &body["output"];
    assert_eq!(output["id"], json!(job_id.to_string()), "{output}");
    assert_eq!(output["status"], json!("pending"), "{output}");
    assert_eq!(output["attempt"], serde_json::Value::Null, "{output}");
    assert_eq!(output["artefacts"], json!([]), "{output}");
}
