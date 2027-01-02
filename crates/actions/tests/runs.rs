//! T18-3c (#630) — the run inspector's executor kind and binding pin.
//!
//! P1.1: a run created from a card with a job binding carries `executor_kind`,
//! `job_binding_id` and `release_hash` in both `runs.get` and `runs.list`. The kind is copied
//! onto the run at creation (0074), so a later binding edit cannot rewrite history.
//!
//! conveyor#2417 — run operability surfaces: `runs.ancestors` (lineage), `runs.checkpoints_get`
//! / `runs.checkpoints_edit` (the run trace's checkpoints under optimistic concurrency) and
//! `runs.restart_plan` (a read-only restart preview).
//!
//! The deployment-gated live scenarios (recorded against the deployed conveyor after merge, per
//! the issue's `acceptance-blocked-by #2415`) are:
//! @verify=RUN.P1.2 — runs.ancestors then runs.get against the deployed conveyor.
//! @verify=RUN.P2.3 — runs.checkpoints_get then runs.checkpoints_edit, read back.
//! @verify=RUN.P3.2 — runs.restart_plan then runs.get against the deployed conveyor.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn board_and_lane(running: &support::Running) -> (String, String, String) {
    let (status, created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({
                "title": format!("Run pin {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = text(output(&created), "id");
    let (_, view) = running
        .invoke(
            "projects.get",
            "dev:alice",
            json!({"id": project_id}),
            None,
            None,
            None,
        )
        .await;
    let board_id = text(&output(&view)["boards"][0], "id");
    let (_, board) = running
        .invoke(
            "boards.get",
            "dev:alice",
            json!({"id": board_id}),
            None,
            None,
            None,
        )
        .await;
    let lane = output(&board)["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .unwrap_or_else(|| panic!("no active lane in {board}"));
    (project_id, board_id, text(&lane["list"], "id"))
}

async fn create_card(running: &support::Running, board: &str, lane: &str) -> String {
    let (status, created) = running
        .invoke(
            "cards.create",
            "dev:alice",
            json!({
                "board_id": board,
                "list_id": lane,
                "name": format!("Run pin card {}", Uuid::now_v7().simple()),
                "card_type_code": "feature",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    text(output(&created), "id")
}

/// @verify=svc-11.1 — a run records its executor and binding pin at creation.
#[tokio::test]
async fn the_run_carries_its_executor_and_binding_pin() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::anchor(&pg).await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    let (project_id, board_id, lane_id) = board_and_lane(&running).await;
    let card_id = create_card(&running, &board_id, &lane_id).await;

    let (status, body) = running
        .invoke(
            "runs.create",
            "dev:alice",
            json!({
                "card_id": card_id,
                "job_binding_id": anchor.binding_id,
                "release_hash": anchor.release_hash,
                // A model-calling run needs its declared spend ceiling (§7.5, D45).
                "inputs": {"limits": {"cost_budget_usd": 5.0}},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let run = output(&body);
    assert_eq!(run["executor_kind"], "internal_agent", "{body}");
    assert_eq!(
        run["job_binding_id"],
        anchor.binding_id.to_string(),
        "{body}"
    );
    assert_eq!(run["release_hash"], anchor.release_hash, "{body}");
    let run_id = text(run, "id");

    // The detail read carries the same pin.
    let (status, body) = running
        .invoke(
            "runs.get",
            "dev:alice",
            json!({"id": run_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let detail = &output(&body)["run"];
    assert_eq!(detail["executor_kind"], "internal_agent", "{body}");
    assert_eq!(
        detail["job_binding_id"],
        anchor.binding_id.to_string(),
        "{body}"
    );
    assert_eq!(detail["release_hash"], anchor.release_hash, "{body}");
    assert_eq!(detail["project_id"], project_id, "{body}");

    // The list projection carries it too, so the history table can render the pin.
    let (status, body) = running
        .invoke(
            "runs.list",
            "dev:alice",
            json!({"card_id": card_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let rows = output(&body)["items"].as_array().expect("items");
    let row = rows
        .iter()
        .find(|row| row["id"] == run_id)
        .unwrap_or_else(|| panic!("the run is not listed: {body}"));
    assert_eq!(row["executor_kind"], "internal_agent", "{body}");
    assert_eq!(
        row["job_binding_id"],
        anchor.binding_id.to_string(),
        "{body}"
    );
    assert_eq!(row["release_hash"], anchor.release_hash, "{body}");
}

/// A project for the runs to hang on (`run.project_id` is NOT NULL).
async fn project(pg: &support::Pg, tenant: TenantId) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scoped tx");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, 'Runs test') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(format!("runs-{}", Uuid::now_v7().simple()))
    .fetch_one(&mut *tx)
    .await
    .expect("a project");
    tx.commit().await.expect("commit the project");
    id
}

/// A bare run row in the given status.
async fn seed_run(pg: &support::Pg, tenant: TenantId, project: Uuid, status: &str) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scoped tx");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(project)
    .bind(status)
    .fetch_one(&mut *tx)
    .await
    .expect("a run");
    tx.commit().await.expect("commit the run");
    id
}

/// A `process_step` row a child run can name as its tree edge (`run.step_id`).
async fn seed_process_step(pg: &support::Pg, tenant: TenantId) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scoped tx");
    let process_id: Uuid = sqlx::query_scalar(
        "INSERT INTO process (tenant_id, key, title, status, version)
         VALUES ($1, $2, 'Run lineage', 'published', 1) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(format!("lineage-{}", Uuid::now_v7().simple()))
    .fetch_one(&mut *tx)
    .await
    .expect("a process");
    let step_id: Uuid = sqlx::query_scalar(
        "INSERT INTO process_step (tenant_id, process_id, position, action)
         VALUES ($1, $2, 1, 'runs.create') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(process_id)
    .fetch_one(&mut *tx)
    .await
    .expect("a process step");
    tx.commit().await.expect("commit the process");
    step_id
}

/// One run in a lineage chain, with a pinned executor binding and release.
struct LineageRun<'a> {
    project: Uuid,
    status: &'a str,
    parent: Option<(Uuid, Uuid)>,
    depth: i32,
    binding: Uuid,
    release_hash: &'a str,
}

async fn seed_lineage_run(pg: &support::Pg, tenant: TenantId, spec: LineageRun<'_>) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scoped tx");
    let (parent_run_id, step_id) = match spec.parent {
        Some((parent, step)) => (Some(parent), Some(step)),
        None => (None, None),
    };
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO run
             (tenant_id, project_id, status, parent_run_id, step_id, depth,
              job_binding_id, release_hash, executor_kind)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'internal_agent')
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(spec.project)
    .bind(spec.status)
    .bind(parent_run_id)
    .bind(step_id)
    .bind(spec.depth)
    .bind(spec.binding)
    .bind(spec.release_hash)
    .fetch_one(&mut *tx)
    .await
    .expect("a run in the lineage");
    tx.commit().await.expect("commit the lineage run");
    id
}

/// One `run_step` row — a checkpoint the procedure wrote.
struct NewCheckpoint<'a> {
    run: Uuid,
    position: i32,
    attempt: i32,
    action: &'a str,
    status: &'a str,
    output: Value,
    version: i64,
}

async fn seed_checkpoint(
    pg: &support::Pg,
    tenant: TenantId,
    checkpoint: NewCheckpoint<'_>,
) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scoped tx");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO run_step
             (tenant_id, run_id, position, attempt, action, status, output, version)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(checkpoint.run)
    .bind(checkpoint.position)
    .bind(checkpoint.attempt)
    .bind(checkpoint.action)
    .bind(checkpoint.status)
    .bind(checkpoint.output)
    .bind(checkpoint.version)
    .fetch_one(&mut *tx)
    .await
    .expect("a checkpoint");
    tx.commit().await.expect("commit the checkpoint");
    id
}

/// The exact stored run row and its `run_step` rows, for a no-mutation assertion.
async fn snapshot(pg: &support::Pg, tenant: TenantId, run: Uuid) -> (Value, Vec<Value>) {
    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scoped tx");
    let run_row: Value =
        sqlx::query_scalar("SELECT to_jsonb(run) FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(run)
            .fetch_one(&mut *tx)
            .await
            .expect("the run row");
    let step_rows: Vec<Value> = sqlx::query_scalar(
        "SELECT to_jsonb(run_step) FROM run_step
          WHERE tenant_id = $1 AND run_id = $2
          ORDER BY position, attempt, id",
    )
    .bind(tenant.as_uuid())
    .bind(run)
    .fetch_all(&mut *tx)
    .await
    .expect("the run's steps");
    tx.commit().await.expect("commit the snapshot");
    (run_row, step_rows)
}

/// @verify=RUN.P1.1 — a run's ancestors are returned nearest-first and tenant-scoped.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ancestors_are_ordered_and_tenant_scoped() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let _other = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let spine = support::kata::spine(&pg, &seeded).await;
    let running = support::Running::start(&pg).await;

    let project = project(&pg, seeded.tenant).await;
    let step = seed_process_step(&pg, seeded.tenant).await;
    let root = seed_lineage_run(
        &pg,
        seeded.tenant,
        LineageRun {
            project,
            status: "succeeded",
            parent: None,
            depth: 0,
            binding: spine.binding_id,
            release_hash: &spine.release_hash,
        },
    )
    .await;
    let middle = seed_lineage_run(
        &pg,
        seeded.tenant,
        LineageRun {
            project,
            status: "succeeded",
            parent: Some((root, step)),
            depth: 1,
            binding: spine.binding_id,
            release_hash: &spine.release_hash,
        },
    )
    .await;
    let leaf = seed_lineage_run(
        &pg,
        seeded.tenant,
        LineageRun {
            project,
            status: "failed",
            parent: Some((middle, step)),
            depth: 2,
            binding: spine.binding_id,
            release_hash: &spine.release_hash,
        },
    )
    .await;

    let (status, body) = running
        .invoke(
            "runs.ancestors",
            "dev:alice",
            json!({"id": leaf}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let ancestors = output(&body)["ancestors"].as_array().expect("ancestors[]");
    assert_eq!(ancestors.len(), 2, "two ancestors: {body}");
    assert_eq!(ancestors[0]["id"], middle.to_string(), "{body}");
    assert_eq!(ancestors[1]["id"], root.to_string(), "{body}");
    for ancestor in ancestors {
        assert_eq!(ancestor["status"], "succeeded", "{body}");
        assert_eq!(ancestor["executor_kind"], "internal_agent", "{body}");
        assert_eq!(
            ancestor["job_binding_id"],
            spine.binding_id.to_string(),
            "{body}"
        );
        assert_eq!(ancestor["release_hash"], spine.release_hash, "{body}");
    }

    // Another tenant cannot read this run's lineage.
    let (status, body) = running
        .invoke(
            "runs.ancestors",
            "dev:bob",
            json!({"id": leaf}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{body}");
    assert_eq!(body["type"], "not_found", "{body}");
}

/// @verify=RUN.P2.1 — checkpoints come back in procedure order and are tenant-scoped.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn checkpoints_are_ordered_and_tenant_scoped() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let _other = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let running = support::Running::start(&pg).await;

    let project = project(&pg, seeded.tenant).await;
    let run = seed_run(&pg, seeded.tenant, project, "running").await;
    let _second = seed_checkpoint(
        &pg,
        seeded.tenant,
        NewCheckpoint {
            run,
            position: 2,
            attempt: 1,
            action: "produce.speech",
            status: "succeeded",
            output: json!({"audio": "second"}),
            version: 1,
        },
    )
    .await;
    let first = seed_checkpoint(
        &pg,
        seeded.tenant,
        NewCheckpoint {
            run,
            position: 1,
            attempt: 1,
            action: "produce.script",
            status: "succeeded",
            output: json!({"text": "first"}),
            version: 1,
        },
    )
    .await;

    let (status, body) = running
        .invoke(
            "runs.checkpoints_get",
            "dev:alice",
            json!({"run_id": run}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let out = output(&body);
    assert_eq!(out["run_id"], run.to_string(), "{body}");
    let checkpoints = out["checkpoints"].as_array().expect("checkpoints[]");
    assert_eq!(checkpoints.len(), 2, "{body}");
    assert_eq!(checkpoints[0]["id"], first.to_string(), "{body}");
    assert_eq!(checkpoints[0]["position"], 1, "{body}");
    assert_eq!(checkpoints[0]["action"], "produce.script", "{body}");
    assert_eq!(checkpoints[0]["output"], json!({"text": "first"}), "{body}");
    assert_eq!(checkpoints[1]["position"], 2, "{body}");
    assert_eq!(checkpoints[1]["action"], "produce.speech", "{body}");
    assert_eq!(
        checkpoints[1]["output"],
        json!({"audio": "second"}),
        "{body}"
    );

    let (status, body) = running
        .invoke(
            "runs.checkpoints_get",
            "dev:bob",
            json!({"run_id": run}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{body}");
    assert_eq!(body["type"], "not_found", "{body}");
}

/// @verify=RUN.P2.2 — a checkpoint edit lands once at its version and a stale edit is refused.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn checkpoint_edit_is_versioned_and_refuses_stale() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let project = project(&pg, seeded.tenant).await;
    let run = seed_run(&pg, seeded.tenant, project, "running").await;
    let checkpoint = seed_checkpoint(
        &pg,
        seeded.tenant,
        NewCheckpoint {
            run,
            position: 1,
            attempt: 1,
            action: "produce.script",
            status: "succeeded",
            output: json!({"text": "draft"}),
            version: 3,
        },
    )
    .await;

    // The allowed field at the supplied version lands and bumps the checkpoint to version 4.
    let (status, body) = running
        .invoke(
            "runs.checkpoints_edit",
            "dev:alice",
            json!({
                "run_id": run,
                "checkpoint_id": checkpoint,
                "fields": {"output": {"text": "corrected"}},
            }),
            Some("3"),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let edited = output(&body);
    assert_eq!(edited["output"], json!({"text": "corrected"}), "{body}");
    assert_eq!(edited["version"], 4, "{body}");

    // The same version 3 is stale now and writes nothing.
    let (status, body) = running
        .invoke(
            "runs.checkpoints_edit",
            "dev:alice",
            json!({
                "run_id": run,
                "checkpoint_id": checkpoint,
                "fields": {"output": {"text": "stale"}},
            }),
            Some("3"),
            None,
            None,
        )
        .await;
    assert_eq!(status, 412, "{body}");
    assert_eq!(body["type"], "precondition-failed", "{body}");

    // A field the mapping does not mark editable is refused as invalid input.
    let (status, body) = running
        .invoke(
            "runs.checkpoints_edit",
            "dev:alice",
            json!({
                "run_id": run,
                "checkpoint_id": checkpoint,
                "fields": {"status": "failed"},
            }),
            Some("4"),
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");

    // Read-back shows the first edit kept and nothing else changed.
    let (status, body) = running
        .invoke(
            "runs.checkpoints_get",
            "dev:alice",
            json!({"run_id": run}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let checkpoints = output(&body)["checkpoints"]
        .as_array()
        .expect("checkpoints[]");
    assert_eq!(
        checkpoints[0]["output"],
        json!({"text": "corrected"}),
        "{body}"
    );
    assert_eq!(checkpoints[0]["status"], "succeeded", "{body}");
    assert_eq!(checkpoints[0]["version"], 4, "{body}");
}

/// @verify=RUN.P3.1 — the preview splits reused from rerun steps and mutates nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn restart_plan_previews_without_mutating() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let project = project(&pg, seeded.tenant).await;
    let run = seed_run(&pg, seeded.tenant, project, "failed").await;
    for (position, status, output) in [
        (1, "succeeded", json!({"text": "one"})),
        (2, "succeeded", json!({"audio": "two"})),
        (3, "failed", json!({})),
    ] {
        seed_checkpoint(
            &pg,
            seeded.tenant,
            NewCheckpoint {
                run,
                position,
                attempt: 1,
                action: "produce.step",
                status,
                output,
                version: 1,
            },
        )
        .await;
    }
    // The selected checkpoint is position 2's row: the checkpoint at that position.
    let selected = {
        let mut tx = begin_scoped(&pg.owner, seeded.tenant)
            .await
            .expect("scoped tx");
        let id: Uuid = sqlx::query_scalar(
            "SELECT id FROM run_step WHERE tenant_id = $1 AND run_id = $2 AND position = 2",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(run)
        .fetch_one(&mut *tx)
        .await
        .expect("the selected checkpoint");
        tx.commit().await.expect("commit the selected id");
        id
    };

    let before = snapshot(&pg, seeded.tenant, run).await;

    let (status, body) = running
        .invoke(
            "runs.restart_plan",
            "dev:alice",
            json!({"id": run}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let out = output(&body);
    assert_eq!(out["run_id"], run.to_string(), "{body}");
    assert_eq!(out["mode"], "partial", "{body}");
    let steps = out["steps"].as_array().expect("steps[]");
    assert_eq!(steps.len(), 3, "{body}");
    assert_eq!(steps[0]["position"], 1, "{body}");
    assert_eq!(steps[0]["plan"], "reuse", "{body}");
    assert_eq!(steps[0]["reason"], "unchanged", "{body}");
    assert_eq!(steps[1]["position"], 2, "{body}");
    assert_eq!(steps[1]["plan"], "reuse", "{body}");
    assert_eq!(steps[2]["position"], 3, "{body}");
    assert_eq!(steps[2]["plan"], "rerun", "{body}");
    assert_eq!(steps[2]["reason"], "failed", "{body}");
    assert_eq!(steps[2]["status"], "failed", "{body}");

    // A selected checkpoint re-runs from that position onward.
    let (status, body) = running
        .invoke(
            "runs.restart_plan",
            "dev:alice",
            json!({"id": run, "checkpoint_id": selected}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let steps = output(&body)["steps"].as_array().expect("steps[]");
    assert_eq!(steps[0]["plan"], "reuse", "{body}");
    assert_eq!(steps[1]["plan"], "rerun", "{body}");
    assert_eq!(steps[1]["reason"], "from_checkpoint", "{body}");
    assert_eq!(steps[2]["plan"], "rerun", "{body}");
    assert_eq!(steps[2]["reason"], "upstream_rerun", "{body}");

    // The run, its steps and its checkpoints are unchanged afterwards.
    let after = snapshot(&pg, seeded.tenant, run).await;
    assert_eq!(before, after, "the restart preview must mutate nothing");
    let (status, body) = running
        .invoke(
            "runs.checkpoints_get",
            "dev:alice",
            json!({"run_id": run}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output(&body)["checkpoints"]
            .as_array()
            .expect("checkpoints[]")
            .len(),
        3,
        "{body}"
    );
}
