//! WP-M6M2 — M6 G1–G3 derived governance reads and M2 free pause/resume/regenerate over the
//! existing run/process tables.
//!
//! Source-complete integration tests; runtime execution is pending preflight
//! (`cargo test -p conveyor-actions --test integration m6_m2_reads`).
//!
//! @verify=M6R.1 `governance.agent_raci`, `governance.capability_matrix` and
//!                 `governance.policy_history` derive over existing rows (no new table), are
//!                 tenant-scoped, refuse unknown/foreign ids and closed inputs, and report
//!                 explicit empty/unmeasured state where no data exists.
//! @verify=M6R.2 `runs.pause`/`runs.resume` free-pause and resume a process run without an
//!                 approval gate (a gated run refuses resume), and `runs.regenerate` starts a
//!                 new root process run from a terminal source without mutating it; the
//!                 existing `runs.checkpoints_get`/`runs.restart_plan` reads are reused.

use crate::support;

use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const BOB: &str = "dev:bob";

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

fn error_code(body: &Value) -> &str {
    body["errors"][0]["code"]
        .as_str()
        .or_else(|| body["type"].as_str())
        .unwrap_or_else(|| panic!("no error code in {body}"))
}

async fn insert_project(pg: &support::Pg, tenant_id: Uuid, key: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name)
         VALUES ($1, $2, 'M6 test project') RETURNING id",
    )
    .bind(tenant_id)
    .bind(key)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert project")
}

async fn insert_agent_user(pg: &support::Pg, tenant_id: Uuid, label: &str) -> Uuid {
    let subject = format!("dev:{}", Uuid::now_v7().simple());
    let user: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, display_name, kind)
         VALUES ($1, $2, 'agent') RETURNING id",
    )
    .bind(&subject)
    .bind(label)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert agent principal");
    sqlx::query(
        "INSERT INTO membership (tenant_id, user_id, role)
         VALUES ($1, $2, 'member')",
    )
    .bind(tenant_id)
    .bind(user)
    .execute(&pg.super_pool)
    .await
    .expect("insert agent membership");
    user
}

async fn seed_agent_binding(pg: &support::Pg, tenant_id: Uuid, agent_id: Uuid) -> Uuid {
    let industry: Uuid = sqlx::query_scalar(
        "INSERT INTO industry (tenant_id, key, name)
         VALUES ($1, 'software', 'Software') RETURNING id",
    )
    .bind(tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert industry");
    let job: Uuid = sqlx::query_scalar(
        "INSERT INTO job_catalogue (tenant_id, job_key, industry_id, title)
         VALUES ($1, 'm6_agent_job', $2, 'M6 agent job') RETURNING id",
    )
    .bind(tenant_id)
    .bind(industry)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert job");
    let hash = "b".repeat(64);
    let release: Uuid = sqlx::query_scalar(
        "INSERT INTO job_release (tenant_id, job_id, release_hash, release_snapshot)
         VALUES ($1, $2, $3, '{}'::jsonb) RETURNING id",
    )
    .bind(tenant_id)
    .bind(job)
    .bind(&hash)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert release");
    sqlx::query_scalar(
        "INSERT INTO job_binding
             (tenant_id, job_id, release_id, release_hash, release_snapshot,
              capability_agent_id, executor_kind, status)
         VALUES ($1, $2, $3, $4, '{}'::jsonb, $5, 'internal_agent', 'active')
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(job)
    .bind(release)
    .bind(&hash)
    .bind(agent_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert binding")
}

// ── M6 G1–G3 derived reads ───────────────────────────────────────────────────────────────

/// @verify=M6R.1 G1: agent RACI is derived through holder/binding seats and raci_assignment.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m6_agent_raci_derives_from_seat_and_binding() {
    let (pg, running, seeded) = fixture().await;
    let project = insert_project(&pg, seeded.tenant_id, "M6RACI").await;
    let agent = insert_agent_user(&pg, seeded.tenant_id, "Agent One").await;

    let (status, created) = running
        .invoke(
            "positions.create",
            TOKEN,
            json!({
                "chain": "line",
                "scope_kind": "tenant",
                "holder_user_id": agent,
                "title": "Agent seat",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "positions.create: {created}");
    let seat = text(output(&created), "id");

    let (status, assigned) = running
        .invoke(
            "raci.assign",
            TOKEN,
            json!({
                "subject_kind": "project",
                "subject_id": project,
                "letter": "A",
                "position_id": seat,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "raci.assign: {assigned}");

    let (status, body) = running
        .invoke(
            "governance.agent_raci",
            TOKEN,
            json!({"agent_user_id": agent}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "governance.agent_raci: {body}");
    let out = output(&body);
    assert_eq!(out["agent"]["kind"], "user", "{body}");
    assert_eq!(out["empty"], false, "{body}");
    let seats = out["seats"].as_array().expect("seats");
    assert_eq!(seats.len(), 1, "{body}");
    assert_eq!(seats[0]["via"], "holder", "{body}");
    let assignments = out["assignments"].as_array().expect("assignments");
    assert_eq!(assignments.len(), 1, "{body}");
    assert_eq!(assignments[0]["letter"], "A", "{body}");
    assert_eq!(assignments[0]["subject_id"], project.to_string(), "{body}");

    // The binding path reaches the capability agent's seats and their letters.
    let (status, capability) = running
        .invoke(
            "capabilities.create",
            TOKEN,
            json!({"code": "m6.cov", "label": "M6 coverage"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "capabilities.create: {capability}");
    let capability_id = text(output(&capability), "id");
    let (status, capability_agent) = running
        .invoke(
            "capability_agents.create",
            TOKEN,
            json!({
                "capability_id": capability_id,
                "key": "m6-agent",
                "model_ref": "local-llm",
                "prompt_ref": "agent@1",
                "status": "active",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "capability_agents.create: {capability_agent}");
    let agent_id = Uuid::parse_str(&text(output(&capability_agent), "id")).expect("agent id");
    let binding = seed_agent_binding(&pg, seeded.tenant_id, agent_id).await;
    let (status, bound_seat) = running
        .invoke(
            "positions.create",
            TOKEN,
            json!({
                "chain": "line",
                // uq_position is one seat per (tenant, chain, scope ...): a second tenant-scope
                // line seat collides with the holder seat above, so the bound seat is scoped to
                // the capability it serves.
                "scope_kind": "capability",
                "scope_id": capability_id,
                "binding_id": binding,
                "title": "Bound agent seat",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "positions.create binding: {bound_seat}");
    let bound_seat_id = text(output(&bound_seat), "id");
    let (status, assigned) = running
        .invoke(
            "raci.assign",
            TOKEN,
            json!({
                "subject_kind": "project",
                "subject_id": project,
                "letter": "I",
                "position_id": bound_seat_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "raci.assign I: {assigned}");
    let (status, bound_out) = running
        .invoke(
            "governance.agent_raci",
            TOKEN,
            json!({"capability_agent_id": agent_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "governance.agent_raci binding: {bound_out}");
    let out = output(&bound_out);
    assert_eq!(out["agent"]["kind"], "capability_agent", "{bound_out}");
    let seats = out["seats"].as_array().expect("seats");
    assert_eq!(seats.len(), 1, "{bound_out}");
    assert_eq!(seats[0]["via"], "binding", "{bound_out}");
    assert_eq!(out["assignments"][0]["letter"], "I", "{bound_out}");

    // An agent with no seat yields an explicit empty result, never an invented letter.
    let lonely = insert_agent_user(&pg, seeded.tenant_id, "Lonely Agent").await;
    let (status, empty) = running
        .invoke(
            "governance.agent_raci",
            TOKEN,
            json!({"agent_user_id": lonely}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{empty}");
    assert_eq!(output(&empty)["empty"], true, "{empty}");
    assert!(
        output(&empty)["notes"]
            .as_array()
            .is_some_and(|notes| !notes.is_empty()),
        "{empty}"
    );

    // Closed input, exactly one selector, and cross-tenant isolation.
    let (status, both) = running
        .invoke(
            "governance.agent_raci",
            TOKEN,
            json!({"agent_user_id": agent, "capability_agent_id": agent_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{both}");
    assert_eq!(error_code(&both), "invalid_value", "{both}");
    let (status, unknown) = running
        .invoke(
            "governance.agent_raci",
            TOKEN,
            json!({"agent_user_id": agent, "score": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{unknown}");
    assert_eq!(error_code(&unknown), "unknown_field", "{unknown}");

    support::seed(&pg, "dev-b", "bob", "Bob").await;
    let (status, foreign) = running
        .invoke(
            "governance.agent_raci",
            BOB,
            json!({"agent_user_id": agent}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{foreign}");
    assert_eq!(error_code(&foreign), "not_found", "{foreign}");
}

/// @verify=M6R.1 G2: the tenant-editable capability matrix derives over the four layers.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m6_capability_matrix_derives_from_existing_layers() {
    let (pg, running, seeded) = fixture().await;
    let (status, capability) = running
        .invoke(
            "capabilities.create",
            TOKEN,
            json!({"code": "m6.matrix", "label": "M6 matrix"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{capability}");
    let capability_id = Uuid::parse_str(&text(output(&capability), "id")).expect("cap id");
    let (status, agent) = running
        .invoke(
            "capability_agents.create",
            TOKEN,
            json!({
                "capability_id": capability_id,
                "key": "matrix-agent",
                "model_ref": "local-llm",
                "prompt_ref": "agent@1",
                "allowed_actions": ["cards.get"],
                "status": "active",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{agent}");
    let (status, authority) = running
        .invoke(
            "job_authorities.set",
            TOKEN,
            json!({"meta_role": "delivery", "action": "cards.create", "allowed": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{authority}");
    let (status, seat) = running
        .invoke(
            "positions.create",
            TOKEN,
            json!({
                "chain": "change",
                "scope_kind": "capability",
                "scope_id": capability_id,
                "title": "Capability seat",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{seat}");
    let seat_id = Uuid::parse_str(&text(output(&seat), "id")).expect("seat id");
    let (status, grant) = running
        .invoke(
            "authority.grant",
            TOKEN,
            json!({
                "position_id": seat_id,
                "action": "projects.close",
                "decision_class": "write",
                "allowed": false,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{grant}");
    {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scoped autonomy write");
        conveyor_store::autonomy::set_ceiling_tx(
            &mut tx,
            seeded.tenant,
            capability_id,
            None,
            "assist",
            None,
        )
        .await
        .expect("set capability autonomy");
        tx.commit().await.expect("commit autonomy");
    }

    let (status, body) = running
        .invoke(
            "governance.capability_matrix",
            TOKEN,
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let out = output(&body);
    assert_eq!(out["mode"], "read_time", "{body}");
    assert_eq!(out["layers"].as_array().expect("layers").len(), 4, "{body}");
    assert_eq!(out["empty"], false, "{body}");
    let capabilities = out["capabilities"].as_array().expect("capabilities");
    let row = capabilities
        .iter()
        .find(|row| row["capability_id"] == capability_id.to_string())
        .unwrap_or_else(|| panic!("capability row absent: {body}"));
    assert_eq!(row["agents"].as_array().expect("agents").len(), 1, "{body}");
    assert_eq!(row["seats"].as_array().expect("seats").len(), 1, "{body}");
    assert_eq!(
        row["seats"][0]["authority"]
            .as_array()
            .expect("seat authority")
            .len(),
        1,
        "{body}"
    );
    assert_eq!(row["autonomy"][0]["ceiling"], "assist", "{body}");
    let job_authorities = out["job_authorities"].as_array().expect("job authorities");
    assert!(
        job_authorities
            .iter()
            .any(|row| row["meta_role"] == "delivery" && row["action"] == "cards.create"),
        "{body}"
    );

    let (status, filtered) = running
        .invoke(
            "governance.capability_matrix",
            TOKEN,
            json!({"capability_id": capability_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{filtered}");
    assert_eq!(output(&filtered)["capability_count"], 1, "{filtered}");

    let (status, missing) = running
        .invoke(
            "governance.capability_matrix",
            TOKEN,
            json!({"capability_id": Uuid::now_v7()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{missing}");
    let (status, closed) = running
        .invoke(
            "governance.capability_matrix",
            TOKEN,
            json!({"capability_id": capability_id, "extra": "nope"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{closed}");
    assert_eq!(error_code(&closed), "unknown_field", "{closed}");

    // The schema is closed and the action is a read.
    let spec = conveyor_actions::registry()
        .get("governance.capability_matrix")
        .expect("governance.capability_matrix is registered");
    assert_eq!(spec.effect, conveyor_actions::Effect::Read);
    assert_eq!(spec.input.json()["additionalProperties"], json!(false));

    // A second tenant sees an empty matrix, not dev-a's rows.
    support::seed(&pg, "dev-b", "bob", "Bob").await;
    let (status, empty) = running
        .invoke(
            "governance.capability_matrix",
            BOB,
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{empty}");
    assert_eq!(output(&empty)["empty"], true, "{empty}");
    assert!(
        output(&empty)["capabilities"]
            .as_array()
            .is_some_and(|rows| rows.is_empty()),
        "{empty}"
    );
    let (status, foreign) = running
        .invoke(
            "governance.capability_matrix",
            BOB,
            json!({"capability_id": capability_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{foreign}");
}

/// @verify=M6R.1 G3: policy history derives from audit rows, ladder events and version columns.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m6_policy_history_derives_from_audit_events_and_versions() {
    let (pg, running, _seeded) = fixture().await;
    let (status, headers, created) = running
        .invoke_full(
            "decision_policies.create",
            TOKEN,
            json!({
                "kind": "gate.precheck",
                "gate": "m6-gate",
                "threshold": 0.5,
                "fail_policy": "closed",
                "action": "handover",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let policy_id = text(output(&created), "id");
    let etag = headers.get("etag").cloned().expect("create ETag");
    let (status, updated) = running
        .invoke(
            "decision_policies.update",
            TOKEN,
            json!({"id": policy_id, "threshold": 0.7}),
            Some(&etag),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{updated}");
    let (status, policy) = running
        .invoke(
            "approval_policies.set",
            TOKEN,
            json!({
                "action": "ops.k8s_scale",
                "approval": "required",
                "self_approval": "forbidden",
                "approver_kind": "human",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{policy}");

    let (status, body) = running
        .invoke(
            "governance.policy_history",
            TOKEN,
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let out = output(&body);
    assert_eq!(out["mode"], "derived", "{body}");
    assert_eq!(out["empty"], false, "{body}");
    let entries = out["entries"].as_array().expect("entries");
    assert!(
        entries.iter().any(
            |entry| entry["source"] == "audit" && entry["action"] == "decision_policies.update"
        ),
        "{body}"
    );
    assert!(
        entries
            .iter()
            .any(|entry| entry["source"] == "audit" && entry["action"] == "approval_policies.set"),
        "{body}"
    );
    assert!(
        entries
            .iter()
            .any(|entry| entry["source"] == "event" && entry["action"] == "decision.changed"),
        "{body}"
    );
    let policies = out["decision_policies"].as_array().expect("policies");
    let policy_row = policies
        .iter()
        .find(|row| row["id"] == policy_id)
        .unwrap_or_else(|| panic!("decision policy absent: {body}"));
    assert_eq!(policy_row["version"], 2, "{body}");
    let approval_rows = out["approval_policies"]
        .as_array()
        .expect("approval policies");
    let approval = approval_rows
        .iter()
        .find(|row| row["action"] == "ops.k8s_scale")
        .unwrap_or_else(|| panic!("approval policy absent: {body}"));
    assert_eq!(approval["versioned"], true, "{body}");
    assert_eq!(out["version_support"]["approval_policy"], true, "{body}");
    assert_eq!(out["version_support"]["decision_policy"], true, "{body}");

    let (status, filtered) = running
        .invoke(
            "governance.policy_history",
            TOKEN,
            json!({"action": "decision_policies.update", "limit": 10}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{filtered}");
    let filtered_out = output(&filtered);
    let filtered_entries = filtered_out["entries"].as_array().expect("entries");
    assert!(!filtered_entries.is_empty(), "{filtered}");
    assert!(
        filtered_entries
            .iter()
            .all(|entry| entry["action"] == "decision_policies.update"),
        "{filtered}"
    );
    assert_eq!(filtered_out["counts"]["event_entries"], 0, "{filtered}");

    let (status, bad_filter) = running
        .invoke(
            "governance.policy_history",
            TOKEN,
            json!({"action": "not.a.policy"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{bad_filter}");
    assert_eq!(error_code(&bad_filter), "invalid_value", "{bad_filter}");
    let (status, bad_limit) = running
        .invoke(
            "governance.policy_history",
            TOKEN,
            json!({"limit": 0}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{bad_limit}");
    let (status, unknown) = running
        .invoke(
            "governance.policy_history",
            TOKEN,
            json!({"invented": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{unknown}");
    assert_eq!(error_code(&unknown), "unknown_field", "{unknown}");

    support::seed(&pg, "dev-b", "bob", "Bob").await;
    let (status, empty) = running
        .invoke(
            "governance.policy_history",
            BOB,
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{empty}");
    assert_eq!(output(&empty)["empty"], true, "{empty}");
    assert!(
        output(&empty)["entries"]
            .as_array()
            .is_some_and(|rows| rows.is_empty()),
        "{empty}"
    );
}

// ── M2 free pause/resume/regenerate ──────────────────────────────────────────────────────

async fn board_and_lane(running: &support::Running, token: &str) -> (String, String, String) {
    let (status, created) = running
        .invoke(
            "projects.create",
            token,
            json!({
                "title": format!("M2 test {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery",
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
            token,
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
            token,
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

async fn create_card(running: &support::Running, token: &str, board: &str, lane: &str) -> String {
    let (status, created) = running
        .invoke(
            "cards.create",
            token,
            json!({
                "board_id": board,
                "list_id": lane,
                "name": format!("M2 card {}", Uuid::now_v7().simple()),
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

async fn create_two_step_process(
    running: &support::Running,
    token: &str,
    sop: &str,
    key: &str,
) -> String {
    let (status, body) = running
        .invoke(
            "processes.create",
            token,
            json!({
                "key": key,
                "title": format!("Process {key}"),
                "steps": [
                    {
                        "action": "cards.get",
                        "input_template": {"id": "{{card.id}}"},
                        "procedure_id": sop,
                    },
                    {
                        "action": "cards.get",
                        "input_template": {"id": "{{card.id}}"},
                        "procedure_id": sop,
                    }
                ],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let process = text(output(&body), "id");
    let (status, published) = running
        .invoke(
            "processes.publish",
            token,
            json!({"process_id": process}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{published}");
    process
}

async fn start_process(
    running: &support::Running,
    token: &str,
    card: &str,
    key: &str,
    inputs: Value,
) -> String {
    let (status, body) = running
        .invoke(
            "process_runs.start",
            token,
            json!({"card_id": card, "process_key": key, "inputs": inputs}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

/// @verify=M6R.2 free pause parks a running process run without a gate; resume re-queues it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m2_free_pause_parks_without_gate_and_resume_requeues() {
    let (pg, running, seeded) = fixture().await;
    let (_project, board, lane) = board_and_lane(&running, TOKEN).await;
    let card = create_card(&running, TOKEN, &board, &lane).await;
    let sop = support::publish_sop(&running, &format!("m2sop{}", Uuid::now_v7().simple())).await;
    let key = format!("m2proc{}", Uuid::now_v7().simple());
    create_two_step_process(&running, TOKEN, &sop, &key).await;
    let run = start_process(&running, TOKEN, &card, &key, json!({"source": "unit"})).await;
    let run_uuid = Uuid::parse_str(&run).expect("run id");

    let (status, paused) = running
        .invoke(
            "runs.pause",
            TOKEN,
            json!({"id": run, "reason": "operator pause"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "runs.pause: {paused}");
    let pause_out = output(&paused);
    assert_eq!(pause_out["status"], "waiting_approval", "{paused}");
    assert_eq!(pause_out["mode"], "free_pause", "{paused}");
    assert_eq!(pause_out["approval_required"], false, "{paused}");
    assert_eq!(pause_out["reason"], "operator pause", "{paused}");

    let (status, detail) = running
        .invoke("runs.get", TOKEN, json!({"id": run}), None, None, None)
        .await;
    assert_eq!(status, 200, "{detail}");
    assert_eq!(
        output(&detail)["run"]["status"],
        "waiting_approval",
        "{detail}"
    );
    assert!(
        output(&detail)["approvals"]
            .as_array()
            .is_some_and(|rows| rows.is_empty()),
        "a free pause opens no approval: {detail}"
    );

    // The parked run stops the step executor from claiming or advancing a step.
    conveyor_actions::process::step::execute_step(
        &pg.runtime,
        seeded.tenant,
        "conveyor",
        run_uuid,
        1,
        1,
    )
    .await
    .unwrap_or_else(|failure| panic!("paused execute_step: {}", failure.message));
    let (status, checkpoints) = running
        .invoke(
            "runs.checkpoints_get",
            TOKEN,
            json!({"run_id": run}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{checkpoints}");
    assert_eq!(
        output(&checkpoints)["checkpoints"][0]["status"],
        "queued",
        "the paused step stays queued: {checkpoints}"
    );

    // A second pause is a status conflict, not a silent no-op.
    let (status, conflict) = running
        .invoke("runs.pause", TOKEN, json!({"id": run}), None, None, None)
        .await;
    assert_eq!(status, 409, "{conflict}");

    let (status, resumed) = running
        .invoke(
            "runs.resume",
            TOKEN,
            json!({"id": run, "reason": "operator resume"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "runs.resume: {resumed}");
    let resume_out = output(&resumed);
    assert_eq!(resume_out["status"], "running", "{resumed}");
    assert_eq!(resume_out["requeued"], "process_step", "{resumed}");
    assert_eq!(resume_out["next_position"], 1, "{resumed}");
    assert_eq!(resume_out["next_attempt"], 1, "{resumed}");
    let (status, detail) = running
        .invoke("runs.get", TOKEN, json!({"id": run}), None, None, None)
        .await;
    assert_eq!(status, 200, "{detail}");
    assert_eq!(output(&detail)["run"]["status"], "running", "{detail}");

    // A run waiting on a real approval gate refuses free resume.
    let (status, _paused_again) = running
        .invoke("runs.pause", TOKEN, json!({"id": run}), None, None, None)
        .await;
    assert_eq!(status, 200);
    sqlx::query(
        "INSERT INTO approval (tenant_id, run_id, gate, kind, status)
         VALUES ($1, $2, 'm2.gate', 'gate', 'pending')",
    )
    .bind(seeded.tenant_id)
    .bind(run_uuid)
    .execute(&pg.super_pool)
    .await
    .expect("insert pending approval");
    let (status, gated) = running
        .invoke("runs.resume", TOKEN, json!({"id": run}), None, None, None)
        .await;
    assert_eq!(status, 409, "{gated}");
    assert_eq!(error_code(&gated), "run.resume_gated", "{gated}");

    // Closed input and tenant isolation.
    let (status, closed) = running
        .invoke(
            "runs.pause",
            TOKEN,
            json!({"id": run, "forge": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{closed}");
    assert_eq!(error_code(&closed), "unknown_field", "{closed}");
    support::seed(&pg, "dev-b", "bob", "Bob").await;
    let (status, foreign) = running
        .invoke("runs.resume", BOB, json!({"id": run}), None, None, None)
        .await;
    assert_eq!(status, 404, "{foreign}");
}

/// @verify=M6R.2 regenerate starts a new root process run and never mutates the source run.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m2_regenerate_starts_new_run_and_reuses_checkpoint_reads() {
    let (_pg, running, seeded) = fixture().await;
    let (_project, board, lane) = board_and_lane(&running, TOKEN).await;
    let card = create_card(&running, TOKEN, &board, &lane).await;
    let sop = support::publish_sop(&running, &format!("m2sop{}", Uuid::now_v7().simple())).await;
    let key = format!("m2proc{}", Uuid::now_v7().simple());
    create_two_step_process(&running, TOKEN, &sop, &key).await;
    let run = start_process(&running, TOKEN, &card, &key, json!({"source": "original"})).await;

    // A live source cannot be regenerated; the new run starts only from a terminal source.
    let (status, live_refusal) = running
        .invoke(
            "runs.regenerate",
            TOKEN,
            json!({"run_id": run}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{live_refusal}");
    assert_eq!(
        error_code(&live_refusal),
        "run_not_terminal",
        "{live_refusal}"
    );

    let (status, cancelled) = running
        .invoke(
            "runs.cancel",
            TOKEN,
            json!({"id": run, "reason": "source done"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{cancelled}");
    let (status, before) = running
        .invoke("runs.get", TOKEN, json!({"id": run}), None, None, None)
        .await;
    assert_eq!(status, 200, "{before}");
    let before_status = text(&output(&before)["run"], "status");
    let before_version = output(&before)["run"]["version"].as_i64().expect("version");

    let (status, regenerated) = running
        .invoke(
            "runs.regenerate",
            TOKEN,
            json!({"run_id": run, "inputs": {"source": "stage-2"}}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "runs.regenerate: {regenerated}");
    let out = output(&regenerated);
    assert_eq!(out["source_run_id"], run, "{regenerated}");
    assert_eq!(out["source_status"], "cancelled", "{regenerated}");
    assert_eq!(out["inputs_overridden"], true, "{regenerated}");
    assert_eq!(out["inputs"]["source"], "stage-2", "{regenerated}");
    let new_run = text(&out["run"], "id");
    assert_ne!(new_run, run, "{regenerated}");
    assert_eq!(out["run"]["card_id"], card, "{regenerated}");
    assert_eq!(out["run"]["status"], "running", "{regenerated}");
    assert!(
        out["notes"]
            .as_array()
            .is_some_and(|notes| !notes.is_empty()),
        "{regenerated}"
    );

    // Source run is unchanged: same status and version.
    let (status, after) = running
        .invoke("runs.get", TOKEN, json!({"id": run}), None, None, None)
        .await;
    assert_eq!(status, 200, "{after}");
    assert_eq!(
        text(&output(&after)["run"], "status"),
        before_status,
        "{after}"
    );
    assert_eq!(
        output(&after)["run"]["version"].as_i64().expect("version"),
        before_version,
        "{after}"
    );

    // The existing checkpoint and restart-plan reads are the M2 checkpoint surface.
    let (status, checkpoints) = running
        .invoke(
            "runs.checkpoints_get",
            TOKEN,
            json!({"run_id": run}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{checkpoints}");
    assert_eq!(
        output(&checkpoints)["checkpoints"]
            .as_array()
            .expect("checkpoints")
            .len(),
        2,
        "{checkpoints}"
    );
    let (status, plan) = running
        .invoke(
            "runs.restart_plan",
            TOKEN,
            json!({"id": run}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{plan}");
    assert_eq!(
        output(&plan)["steps"].as_array().expect("steps").len(),
        2,
        "{plan}"
    );

    // A live run (the regenerated one) is refused as a source.
    let (status, live_new) = running
        .invoke(
            "runs.regenerate",
            TOKEN,
            json!({"run_id": new_run}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{live_new}");
    assert_eq!(error_code(&live_new), "run_not_terminal", "{live_new}");

    // A non-process run has no stage to regenerate.
    let (status, new_cancel) = running
        .invoke(
            "runs.cancel",
            TOKEN,
            json!({"id": new_run, "reason": "cleanup"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{new_cancel}");
    let (status, plain) = running
        .invoke(
            "runs.create",
            TOKEN,
            json!({"card_id": card}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{plain}");
    let plain_id = text(output(&plain), "id");
    let (status, plain_cancel) = running
        .invoke(
            "runs.cancel",
            TOKEN,
            json!({"id": plain_id, "reason": "non-process fixture"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{plain_cancel}");
    let (status, not_process) = running
        .invoke(
            "runs.regenerate",
            TOKEN,
            json!({"run_id": plain_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{not_process}");
    assert_eq!(
        error_code(&not_process),
        "run.regenerate_not_process",
        "{not_process}"
    );

    // Closed input.
    let (status, closed) = running
        .invoke(
            "runs.regenerate",
            TOKEN,
            json!({"run_id": run, "extra": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{closed}");
    assert_eq!(error_code(&closed), "unknown_field", "{closed}");
    let _ = seeded;
}
