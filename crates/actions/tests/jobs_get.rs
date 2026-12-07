//! @verify=B08.5 — `jobs.get` reads one tenant job.
//!
//! Then: the response carries the job's status and recorded outputs (the latest `runner_run`
//! result document), and an id from another tenant is a 404 — never a 403 that confirms it.

mod support;

use conveyor_store::jobs;
use conveyor_store::runner::{self, NewRun};
use serde_json::json;
use uuid::Uuid;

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
