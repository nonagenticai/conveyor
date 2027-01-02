//! T1 — the plan spine's ten acceptance scenarios (issue #72) over real HTTP and real Postgres.
//!
//! Each test builds its own tenant through [`support::seed`]; the fixture is the S05/S08 shape:
//! an ephemeral Postgres 18, the two estate roles, the embedded migrations and a real server.
//! The assertions are the issue's: a baseline does not move, a change without impact is refused,
//! WSJF recomputes, the portfolio lists only the in-flight set, a cycle leaves no row, and the
//! MSP rows refuse a wish.
//!
//! The superuser pool (`pg.super_pool`) is used only to build state the ten scenarios assume
//! (a paused/closed project, an owner job) and to prove a column does not exist; every
//! behaviour under test goes through an action.

use crate::support;

use serde_json::{Value, json};

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::seed(&pg, "dev-b", "bob", "Bob").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn id_of(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn create_project(running: &support::Running, title: &str) -> String {
    let (status, body) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({"title": title, "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    id_of(output(&body), "id")
}

async fn create_programme(running: &support::Running, name: &str) -> String {
    let (status, body) = running
        .invoke(
            "programmes.create",
            "dev:alice",
            json!({"name": name}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    id_of(output(&body), "id")
}

/// A project inside a programme: only such a project's WBS nodes are the programme's outputs.
async fn create_programme_project(
    running: &support::Running,
    programme: &str,
    title: &str,
) -> String {
    let (status, body) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({
                "title": title,
                "project_type_code": "delivery",
                "programme_id": programme
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    id_of(output(&body), "id")
}

/// A complete profile the benefits map can link to (baseline, target, method and owner are all
/// mandatory, so the inline fixture would be forty lines in every test).
async fn create_measured_benefit(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    programme: &str,
    reference: &str,
) -> String {
    let industry: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO industry (tenant_id, key, name) VALUES ($1, 'software', 'Software')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("industry");
    let job: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO job_catalogue (tenant_id, job_key, industry_id, title)
         VALUES ($1, 'bcm', $2, 'Benefit owner') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(industry)
    .fetch_one(&pg.super_pool)
    .await
    .expect("job");
    let (status, profile) = running
        .invoke(
            "benefits.create",
            "dev:alice",
            json!({
                "programme_id": programme,
                "reference": reference,
                "description": format!("{reference} benefit"),
                "category": "delivery",
                "objectives": ["deliver the measured improvement"],
                "observable_outcome": "the measured outcome improves",
                "kpis": ["cycle time"],
                "baseline": {"value": 14, "measured_at": "2026-11-01"},
                "target": {"value": 8},
                "measurement_method": "card and run timestamps, weekly",
                "cost": {"realization": "the existing delivery loop"},
                "capabilities": ["delivery"],
                "preconditions": ["the delivery loop keeps running"],
                "risks": ["the measurement stops"],
                "owner_job_id": job,
                "benefit_owner_job_id": job,
                "operational_area": "delivery"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{profile}");
    id_of(output(&profile), "id")
}

async fn create_wbs(running: &support::Running, project: &str, title: &str) -> String {
    let (status, body) = running
        .invoke(
            "wbs.create",
            "dev:alice",
            json!({
                "project_id": project,
                "kind": "deliverable",
                "title": title,
                "business_value": 3,
                "time_criticality": 2,
                "risk_reduction": 1,
                "job_size": 2
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    id_of(output(&body), "id")
}

/// The project's board and its lane of `kind`, as `projects.create` makes them.
async fn board_and_lane_of_kind(
    running: &support::Running,
    project: &str,
    kind: &str,
) -> (String, String) {
    let (status, view) = running
        .invoke(
            "projects.get",
            "dev:alice",
            json!({"id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let board = id_of(&output(&view)["boards"][0], "id");
    let (status, board_view) = running
        .invoke(
            "boards.get",
            "dev:alice",
            json!({"id": board}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{board_view}");
    let lane = output(&board_view)["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .find(|row| row["list"]["kind"] == kind)
        .unwrap_or_else(|| panic!("no {kind} lane in {board_view}"));
    (board, id_of(&lane["list"], "id"))
}

/// The project's board and its active lane.
async fn board_and_lane(running: &support::Running, project: &str) -> (String, String) {
    board_and_lane_of_kind(running, project, "active").await
}

/// A `feature` card on the project's board — the work package's executor.
async fn create_card(running: &support::Running, board: &str, lane: &str) -> String {
    let (status, card) = running
        .invoke(
            "cards.create",
            "dev:alice",
            json!({
                "board_id": board,
                "list_id": lane,
                "name": format!("Work package {}", uuid::Uuid::now_v7().simple()),
                "card_type_code": "feature",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{card}");
    id_of(output(&card), "id")
}

/// The §5.8 definition of ready every work package's run needs: six INVEST criteria, all met.
fn ready_dor() -> Value {
    json!({
        "independent": {"met": true, "evidence": "no blocked-by link"},
        "negotiable": {"met": true, "evidence": "outcome fixed; approach settled at delivery"},
        "valuable": {"met": true, "evidence": "the story's so-that names the benefit"},
        "estimable": {"met": true, "evidence": "baseline and every file are named"},
        "small": {"met": true, "evidence": "one work package, one run"},
        "testable": {"met": true, "evidence": "every scenario carries @verify"},
    })
}

/// Author the card's work-package spec (`cards.spec_put`).
///
/// A card a `wbs_node(kind='work_package')` links to is a work package (SPEC_V2 §5.8, D69), so
/// `runs.create` refuses it without an INVEST-ready spec.
async fn author_ready_spec(running: &support::Running, card: &str) {
    let (status, body) = running
        .invoke(
            "cards.spec_put",
            "dev:alice",
            json!({
                "card_id": card,
                "story_persona": "a planner",
                "story_action": "the work package's run to start",
                "story_benefit": "the work starts only when it is ready",
                "feature": concat!(
                    "Feature: the work package\n\n",
                    "  @verify=P1\n",
                    "  Scenario: the run starts\n",
                    "    Given a ready work package\n",
                    "    When its run is created\n",
                    "    Then the run carries the card\n",
                ),
                "dor": ready_dor(),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
}

/// A baseline row as `baselines.take` writes it: unapproved until a second principal decides.
async fn create_unapproved_baseline(
    running: &support::Running,
    project: &str,
    kind: &str,
) -> String {
    let (status, body) = running
        .invoke(
            "baselines.take",
            "dev:alice",
            json!({"project_id": project, "kind": kind}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    id_of(output(&body), "id")
}

/// An approved scope baseline: `baselines.take` creates the row and the `baseline` gate's
/// decision is what `approved_by` records, so the fixture writes that decision directly (the
/// same shape `spine_gates.rs` builds).
async fn create_approved_baseline(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    project: &str,
) -> String {
    let baseline = create_unapproved_baseline(running, project, "scope").await;
    sqlx::query("UPDATE project_baseline SET approved_by = $2 WHERE id = $1::uuid")
        .bind(&baseline)
        .bind(seeded.user_id)
        .execute(&pg.super_pool)
        .await
        .expect("approve the baseline");
    baseline
}

/// A `kind='change'` register row citing `baseline`. `approved` writes the `change` gate's
/// decision — the only record that makes a change approved; the row's `status` never is one.
async fn create_change(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    project: &str,
    baseline: &str,
    approved: bool,
) -> String {
    let (status, body) = running
        .invoke(
            "registers.create",
            "dev:alice",
            json!({
                "project_id": project,
                "kind": "change",
                "title": "Move the scope",
                "baseline_ref": baseline,
                "meta": {"impact": {"scope": "a deliverable moves"}}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let change = id_of(output(&body), "id");
    if approved {
        sqlx::query(
            "INSERT INTO approval (tenant_id, project_id, gate, kind, status, requested_by, meta)
             VALUES ($1, $2::uuid, 'change', 'pm', 'approved', $3, $4)",
        )
        .bind(seeded.tenant_id)
        .bind(project)
        .bind(seeded.user_id)
        .bind(json!({"change_id": change}))
        .execute(&pg.super_pool)
        .await
        .expect("insert the approved change gate");
    }
    change
}

/// P1.1 — a taken baseline is frozen; later row changes do not move it.
#[tokio::test(flavor = "multi_thread")]
async fn a_baseline_does_not_move_when_rows_change() {
    let (pg, running, _seeded) = fixture().await;
    let project = create_project(&running, "Baseline project").await;
    let node = create_wbs(&running, &project, "The promised deliverable").await;

    let (status, body) = running
        .invoke(
            "baselines.take",
            "dev:alice",
            json!({"project_id": project, "kind": "scope"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let baseline = id_of(output(&body), "id");
    let snapshot = output(&body)["snapshot"].clone();
    assert_eq!(snapshot["wbs"][0]["title"], "The promised deliverable");

    // The threat model: the rows change afterwards. A direct row edit is the strongest form.
    sqlx::query("UPDATE wbs_node SET title = 'Renamed after the baseline', version = version + 1 WHERE id = $1::uuid")
        .bind(&node)
        .execute(&pg.super_pool)
        .await
        .expect("rename the node");

    let (status, read) = running
        .invoke(
            "baselines.get",
            "dev:alice",
            json!({"id": baseline}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{read}");
    assert_eq!(
        output(&read)["snapshot"]["wbs"][0]["title"],
        "The promised deliverable",
        "the frozen snapshot moved with the rows"
    );
}

/// P1.2 — a change needs an impact block and the baseline it changes.
#[tokio::test(flavor = "multi_thread")]
async fn a_change_request_without_impact_is_refused() {
    let (_pg, running, _seeded) = fixture().await;
    let project = create_project(&running, "Change project").await;
    let (status, body) = running
        .invoke(
            "baselines.take",
            "dev:alice",
            json!({"project_id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let baseline = id_of(output(&body), "id");

    let (status, refused) = running
        .invoke(
            "registers.create",
            "dev:alice",
            json!({
                "project_id": project,
                "kind": "change",
                "title": "Move the gate",
                "baseline_ref": baseline
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");

    let (status, created) = running
        .invoke(
            "registers.create",
            "dev:alice",
            json!({
                "project_id": project,
                "kind": "change",
                "title": "Move the gate",
                "baseline_ref": baseline,
                "meta": {"impact": {"scope": 0, "schedule_days": 3, "cost": 0, "risk": "low"}}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    assert_eq!(output(&created)["kind"], "change");
    assert_eq!(output(&created)["baseline_ref"], baseline);
}

/// v1-p5-4 — after an approved scope baseline a direct `wbs.update` is a re-baseline: it needs
/// the approved change request that cites that baseline, and nothing is written without one.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_wbs_edit_after_a_baseline_requires_an_approved_change() {
    let (pg, running, seeded) = fixture().await;
    let project = create_project(&running, "Guarded baseline").await;
    let node = create_wbs(&running, &project, "The promised deliverable").await;
    let baseline = create_approved_baseline(&pg, &running, &seeded, &project).await;

    let (_, headers, _) = running
        .invoke_full(
            "wbs.get",
            "dev:alice",
            json!({"id": node}),
            None,
            None,
            None,
        )
        .await;
    let etag = headers
        .get("etag")
        .cloned()
        .expect("the node carries an ETag");

    // No change id at all: the edit would move the scope an approved baseline records.
    let (status, body) = running
        .invoke(
            "wbs.update",
            "dev:alice",
            json!({"id": node, "title": "Renamed without a change"}),
            Some(etag.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "rebaseline_requires_change", "{body}");

    // A change row without its gate's decision is pending, not approved.
    let pending = create_change(&pg, &running, &seeded, &project, &baseline, false).await;
    let (status, body) = running
        .invoke(
            "wbs.update",
            "dev:alice",
            json!({"id": node, "title": "Renamed under a pending change", "change_id": pending}),
            Some(etag.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "rebaseline_requires_change", "{body}");

    // An approved change that cites ANOTHER project's baseline does not authorise this one.
    let other = create_project(&running, "Foreign baseline").await;
    let foreign_baseline = create_approved_baseline(&pg, &running, &seeded, &other).await;
    let foreign = create_change(&pg, &running, &seeded, &project, &foreign_baseline, true).await;
    let (status, body) = running
        .invoke(
            "wbs.update",
            "dev:alice",
            json!({"id": node, "title": "Renamed under a foreign change", "change_id": foreign}),
            Some(etag.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "rebaseline_requires_change", "{body}");

    // Every refusal wrote nothing: the row is still the promise the baseline froze.
    let (status, read) = running
        .invoke(
            "wbs.get",
            "dev:alice",
            json!({"id": node}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{read}");
    assert_eq!(output(&read)["title"], "The promised deliverable");
    assert_eq!(output(&read)["version"], 1, "a refusal moved the row");

    // The approved change that cites THIS baseline is the authorisation.
    let change = create_change(&pg, &running, &seeded, &project, &baseline, true).await;
    let (status, updated) = running
        .invoke(
            "wbs.update",
            "dev:alice",
            json!({
                "id": node,
                "title": "Renamed under the approved change",
                "change_id": change
            }),
            Some(etag.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{updated}");
    assert_eq!(
        output(&updated)["title"],
        "Renamed under the approved change"
    );
}

/// v1-p5-4 — the same guard covers create and delete; a project with no approved baseline is
/// untouched (every other WBS test in this file is that half).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_wbs_create_after_a_baseline_requires_an_approved_change() {
    let (pg, running, seeded) = fixture().await;
    let project = create_project(&running, "Guarded create").await;
    let baseline = create_approved_baseline(&pg, &running, &seeded, &project).await;

    let (status, body) = running
        .invoke(
            "wbs.create",
            "dev:alice",
            json!({"project_id": project, "kind": "deliverable", "title": "Unsanctioned"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "rebaseline_requires_change", "{body}");
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM wbs_node WHERE project_id = $1::uuid")
        .bind(&project)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the project's nodes");
    assert_eq!(rows, 0, "the refused create wrote a row");

    let pending = create_change(&pg, &running, &seeded, &project, &baseline, false).await;
    let (status, body) = running
        .invoke(
            "wbs.create",
            "dev:alice",
            json!({
                "project_id": project,
                "kind": "deliverable",
                "title": "Under a pending change",
                "change_id": pending
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "rebaseline_requires_change", "{body}");

    let change = create_change(&pg, &running, &seeded, &project, &baseline, true).await;
    let (status, created) = running
        .invoke(
            "wbs.create",
            "dev:alice",
            json!({
                "project_id": project,
                "kind": "deliverable",
                "title": "Under the approved change",
                "change_id": change
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let node = id_of(output(&created), "id");

    // Delete is the same mutation: refused without the change, allowed with it.
    let (_, headers, _) = running
        .invoke_full(
            "wbs.get",
            "dev:alice",
            json!({"id": node}),
            None,
            None,
            None,
        )
        .await;
    let etag = headers
        .get("etag")
        .cloned()
        .expect("the node carries an ETag");
    let (status, body) = running
        .invoke_gated(
            &pg,
            seeded.tenant,
            "wbs.delete",
            "dev:alice",
            json!({"id": node}),
            Some(etag.as_str()),
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "rebaseline_requires_change", "{body}");

    let (status, deleted) = running
        .invoke_gated(
            &pg,
            seeded.tenant,
            "wbs.delete",
            "dev:alice",
            json!({"id": node, "change_id": change}),
            Some(etag.as_str()),
        )
        .await;
    assert_eq!(status, 204, "{deleted}");
}

/// v1-change-1 — a tenant with no PM process authorises the change by the approved scope
/// baseline itself. The WBS acceptance the guard refused is then accepted end to end: request
/// (direct route), the second principal's decision, then `wbs.update` with the change id.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_direct_change_request_authorises_a_post_baseline_wbs_acceptance() {
    let (pg, running, seeded) = fixture().await;
    let project = create_project(&running, "Direct change route").await;
    let node = create_wbs(&running, &project, "The promised deliverable").await;
    let baseline = create_approved_baseline(&pg, &running, &seeded, &project).await;

    // No `job_binding_id`: the approved scope baseline is the authority.
    let (status, body) = running
        .invoke(
            "changes.request",
            "dev:alice",
            json!({
                "project_id": project,
                "baseline_id": baseline,
                "title": "Accept the delivered scope",
                // §8.4/T18: a change request carries its rationale in `body`.
                "body": "the deliverable is accepted against the scope baseline",
                "impact": {"scope": "the promised deliverable is accepted"}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let change = id_of(output(&body), "change_id");
    let gate = id_of(output(&body), "approval_id");

    // The gate keeps the text its approver decides on: the change row can be edited later.
    let kept: String =
        sqlx::query_scalar("SELECT meta ->> 'change_text' FROM approval WHERE id = $1::uuid")
            .bind(&gate)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the change's gate");
    assert_eq!(
        kept,
        "Accept the delivered scope\n\nthe deliverable is accepted against the scope baseline"
    );

    // The change row cites the baseline the WBS guard resolves.
    let (status, read) = running
        .invoke(
            "registers.get",
            "dev:alice",
            json!({"id": change}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{read}");
    assert_eq!(output(&read)["kind"], "change", "{read}");
    assert_eq!(output(&read)["baseline_ref"], baseline, "{read}");

    // The second principal approves the gate; the gate effect approves the change row.
    let (status, decided) = running
        .invoke(
            "approvals.decide",
            "dev:reviewer",
            json!({
                "approval_id": gate,
                "decision": "approve",
                "note": "the deliverable is accepted against the scope baseline"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{decided}");

    let (_, headers, _) = running
        .invoke_full(
            "wbs.get",
            "dev:alice",
            json!({"id": node}),
            None,
            None,
            None,
        )
        .await;
    let etag = headers
        .get("etag")
        .cloned()
        .expect("the node carries an ETag");

    let (status, accepted) = running
        .invoke(
            "wbs.update",
            "dev:alice",
            json!({
                "id": node,
                "status": "accepted",
                "evidence": [{"manifest": "acceptance/programme/T1.toml", "result": "pass"}],
                "change_id": change
            }),
            Some(etag.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{accepted}");
    assert_eq!(output(&accepted)["status"], "accepted", "{accepted}");
}

/// v1-change-1 — the direct route refuses everything but the project's current approved scope
/// baseline: no authority at all, another project's row, an unapproved row, a non-scope row and
/// a superseded row all stop before a change row or a gate exists.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_direct_change_request_refuses_an_invalid_baseline() {
    let (pg, running, seeded) = fixture().await;
    let project = create_project(&running, "Direct authority").await;
    let _baseline = create_approved_baseline(&pg, &running, &seeded, &project).await;

    // Neither a binding nor a baseline.
    let (status, body) = running
        .invoke(
            "changes.request",
            "dev:alice",
            json!({
                "project_id": project,
                "title": "No authority",
                "body": "no authority names a baseline or a job binding",
                "impact": {"scope": "x"}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "action-invalid-input", "{body}");
    assert_eq!(body["errors"][0]["field"], "job_binding_id", "{body}");
    assert_eq!(
        body["errors"][0]["code"], "change_authority_missing",
        "{body}"
    );

    // Another project's approved baseline.
    let other = create_project(&running, "Foreign authority").await;
    let foreign = create_approved_baseline(&pg, &running, &seeded, &other).await;
    let (status, body) = running
        .invoke(
            "changes.request",
            "dev:alice",
            json!({
                "project_id": project,
                "baseline_id": foreign,
                "title": "Foreign baseline",
                "body": "the baseline under test authorises this change",
                "impact": {"scope": "x"}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["errors"][0]["field"], "baseline_id", "{body}");
    assert_eq!(
        body["errors"][0]["code"], "baseline_project_mismatch",
        "{body}"
    );

    // This project's unapproved scope baseline.
    let unapproved_project = create_project(&running, "Unapproved authority").await;
    let unapproved = create_unapproved_baseline(&running, &unapproved_project, "scope").await;
    let (status, body) = running
        .invoke(
            "changes.request",
            "dev:alice",
            json!({
                "project_id": unapproved_project,
                "baseline_id": unapproved,
                "title": "Unapproved baseline",
                "body": "the baseline under test authorises this change",
                "impact": {"scope": "x"}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["errors"][0]["code"], "baseline_not_approved", "{body}");

    // A schedule baseline is not the scope authority.
    let schedule_project = create_project(&running, "Schedule authority").await;
    let schedule = create_unapproved_baseline(&running, &schedule_project, "schedule").await;
    let (status, body) = running
        .invoke(
            "changes.request",
            "dev:alice",
            json!({
                "project_id": schedule_project,
                "baseline_id": schedule,
                "title": "Schedule baseline",
                "body": "the baseline under test authorises this change",
                "impact": {"scope": "x"}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["errors"][0]["code"], "baseline_not_scope", "{body}");

    // An approved scope baseline that a newer one has superseded: the WBS guard reads the
    // latest, so a change citing the older one authorises nothing.
    let superseded_project = create_project(&running, "Superseded authority").await;
    let superseded = create_unapproved_baseline(&running, &superseded_project, "scope").await;
    let current = create_unapproved_baseline(&running, &superseded_project, "scope").await;
    for baseline in [&superseded, &current] {
        sqlx::query("UPDATE project_baseline SET approved_by = $2 WHERE id = $1::uuid")
            .bind(baseline)
            .bind(seeded.user_id)
            .execute(&pg.super_pool)
            .await
            .expect("approve the baseline");
    }
    let (status, body) = running
        .invoke(
            "changes.request",
            "dev:alice",
            json!({
                "project_id": superseded_project,
                "baseline_id": superseded,
                "title": "Superseded baseline",
                "body": "the baseline under test authorises this change",
                "impact": {"scope": "x"}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["errors"][0]["code"], "baseline_not_current", "{body}");

    // Every refusal wrote nothing: no change row exists in the tenant.
    let written: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM project_register_item WHERE tenant_id = $1 AND kind = 'change'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the tenant's changes");
    assert_eq!(written, 0, "a refused direct request wrote a change row");
}

/// P2.1 — WSJF is computed on read from the four inputs; no score column exists.
#[tokio::test(flavor = "multi_thread")]
async fn wsjf_recomputes_when_an_input_changes() {
    let (pg, running, _seeded) = fixture().await;
    let project = create_project(&running, "WSJF project").await;
    let node = create_wbs(&running, &project, "Scored node").await;

    let (status, read) = running
        .invoke(
            "wbs.get",
            "dev:alice",
            json!({"id": node}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{read}");
    assert_eq!(output(&read)["wsjf"], 3.0, "{read}");

    // The ETag of the read is the If-Match an edit needs.
    let (status, headers, full) = running
        .invoke_full(
            "wbs.get",
            "dev:alice",
            json!({"id": node}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{full}");
    let etag = headers
        .get("etag")
        .cloned()
        .expect("the read carries an ETag");

    let (status, updated) = running
        .invoke(
            "wbs.update",
            "dev:alice",
            json!({
                "id": node,
                "business_value": 6,
                "time_criticality": 2,
                "risk_reduction": 1,
                "job_size": 2
            }),
            Some(etag.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{updated}");
    assert_eq!(output(&updated)["wsjf"], 4.5, "{updated}");

    let (status, read) = running
        .invoke(
            "wbs.get",
            "dev:alice",
            json!({"id": node}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{read}");
    assert_eq!(output(&read)["wsjf"], 4.5);

    // The claim is that the score is never stored: no column may carry it.
    let columns: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM information_schema.columns
          WHERE table_name = 'wbs_node' AND column_name = 'wsjf'",
    )
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the catalogue");
    assert_eq!(columns, 0, "a wsjf column exists; the score is stored");
}

/// P3.1 — the portfolio lists exactly the tenant's in-flight set.
#[tokio::test(flavor = "multi_thread")]
async fn the_portfolio_lists_only_the_in_flight_set() {
    let (pg, running, seeded) = fixture().await;
    let active = create_project(&running, "Active").await;
    let paused = create_project(&running, "Paused").await;
    let closed = create_project(&running, "Closed").await;
    let archived = create_project(&running, "Archived").await;
    for (project, status) in [
        (paused.as_str(), "paused"),
        (closed.as_str(), "closed"),
        (archived.as_str(), "archived"),
    ] {
        sqlx::query("UPDATE project SET status = $1 WHERE id = $2::uuid")
            .bind(status)
            .bind(project)
            .execute(&pg.super_pool)
            .await
            .expect("set the project status");
    }
    // The portfolio is projects AND programmes: the active programme has no projects, and the
    // closed one is history, so exactly the first is in flight on its own status.
    let active_programme = create_programme(&running, "In-flight programme").await;
    let closed_programme = create_programme(&running, "Closed programme").await;
    sqlx::query("UPDATE programme SET status = 'closed' WHERE id = $1::uuid")
        .bind(&closed_programme)
        .execute(&pg.super_pool)
        .await
        .expect("close the programme");

    // The view is computed, never stored: the read appends no domain event.
    let events_before: i64 = sqlx::query_scalar("SELECT count(*) FROM event WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the tenant's events");

    let (status, body) = running
        .invoke(
            "portfolio.in_flight",
            "dev:alice",
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let ids: Vec<&str> = output(&body)["items"]
        .as_array()
        .expect("items")
        .iter()
        .map(|item| item["id"].as_str().unwrap_or_default())
        .collect();
    assert!(ids.contains(&active.as_str()), "active is listed: {ids:?}");
    assert!(ids.contains(&paused.as_str()), "paused is listed: {ids:?}");
    assert!(
        !ids.contains(&closed.as_str()),
        "closed is not listed: {ids:?}"
    );
    assert!(
        !ids.contains(&archived.as_str()),
        "archived is not listed: {ids:?}"
    );

    let programme_ids: Vec<&str> = output(&body)["programmes"]
        .as_array()
        .expect("programmes")
        .iter()
        .map(|row| row["id"].as_str().unwrap_or_default())
        .collect();
    assert!(
        programme_ids.contains(&active_programme.as_str()),
        "the active programme with no projects is in flight: {programme_ids:?}"
    );
    assert!(
        !programme_ids.contains(&closed_programme.as_str()),
        "the closed programme is history: {programme_ids:?}"
    );
    assert_eq!(programme_ids.len(), 1, "{programme_ids:?}");

    let events_after: i64 = sqlx::query_scalar("SELECT count(*) FROM event WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the tenant's events");
    assert_eq!(
        events_after, events_before,
        "portfolio.in_flight writes no row"
    );
}

/// P4.1 — a two-node dependency cycle is refused.
#[tokio::test(flavor = "multi_thread")]
async fn a_two_node_dependency_cycle_is_refused() {
    let (_pg, running, _seeded) = fixture().await;
    let a = create_project(&running, "A").await;
    let b = create_project(&running, "B").await;
    let (status, edge) = running
        .invoke(
            "project_dependencies.create",
            "dev:alice",
            json!({"from_project": a, "to_project": b, "kind": "blocks"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{edge}");
    let (status, refused) = running
        .invoke(
            "project_dependencies.create",
            "dev:alice",
            json!({"from_project": b, "to_project": a, "kind": "blocks"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert!(
        refused.to_string().contains("dependency_cycle"),
        "{refused}"
    );
}

/// P4.2 — a deep cycle is refused and leaves no partial row.
#[tokio::test(flavor = "multi_thread")]
async fn a_deep_dependency_cycle_leaves_no_row() {
    let (_pg, running, _seeded) = fixture().await;
    let a = create_project(&running, "A").await;
    let b = create_project(&running, "B").await;
    let c = create_project(&running, "C").await;
    let d = create_project(&running, "D").await;
    for (from, to) in [
        (a.as_str(), b.as_str()),
        (a.as_str(), c.as_str()),
        (b.as_str(), d.as_str()),
        (c.as_str(), d.as_str()),
    ] {
        let (status, body) = running
            .invoke(
                "project_dependencies.create",
                "dev:alice",
                json!({"from_project": from, "to_project": to, "kind": "blocks"}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "{body}");
    }
    let (status, refused) = running
        .invoke(
            "project_dependencies.create",
            "dev:alice",
            json!({"from_project": d, "to_project": a, "kind": "blocks"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");

    let (status, list) = running
        .invoke(
            "project_dependencies.list",
            "dev:alice",
            json!({"project_id": a}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{list}");
    assert_eq!(
        output(&list)["items"].as_array().map(|items| items.len()),
        Some(2),
        "the refused edge left a row: {list}"
    );
}

/// P5.1 — a benefit without baseline, target, method or owner is refused.
#[tokio::test(flavor = "multi_thread")]
async fn a_benefit_without_baseline_target_method_or_owner_is_refused() {
    let (pg, running, _seeded) = fixture().await;
    let programme = create_programme(&running, "Benefits programme").await;
    let (status, refused) = running
        .invoke(
            "benefits.create",
            "dev:alice",
            json!({
                "programme_id": programme,
                "reference": "BEN-01",
                "capabilities": ["delivery"],
                "operational_area": "delivery"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert!(
        refused.to_string().contains("benefit_profile_incomplete"),
        "{refused}"
    );
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM benefit_profile")
        .fetch_one(&pg.super_pool)
        .await
        .expect("count profiles");
    assert_eq!(rows, 0, "a refused profile left a row");
}

/// P5.2 — a benefits-map edge names all five levels; an incomplete edge is refused.
#[tokio::test(flavor = "multi_thread")]
async fn a_benefit_map_edge_names_its_five_levels() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Map programme").await;
    let project = create_programme_project(&running, &programme, "Map project").await;
    let node = create_wbs(&running, &project, "T1 plan spine").await;
    let benefit = create_measured_benefit(&pg, &running, &seeded, &programme, "BEN-01").await;

    let (status, refused) = running
        .invoke(
            "benefits.link",
            "dev:alice",
            json!({
                "programme_id": programme,
                "benefit_id": benefit,
                "output_ref": node,
                "capability_ref": "WBS and baseline",
                "operational_outcome": "the plan is managed"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert!(
        refused.to_string().contains("benefit_map_incomplete"),
        "{refused}"
    );

    let (status, linked) = running
        .invoke(
            "benefits.link",
            "dev:alice",
            json!({
                "programme_id": programme,
                "benefit_id": benefit,
                "output_ref": node,
                "capability_ref": "WBS and baseline",
                "operational_outcome": "the plan is managed",
                "strategic_objective": "faster IT delivery"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{linked}");
    assert_eq!(output(&linked)["benefit_id"], benefit);
    assert_eq!(output(&linked)["output_ref"], node);
}

/// v1-w2b-5 — an output is a `wbs_node` id; a label is refused and leaves no edge.
#[tokio::test(flavor = "multi_thread")]
async fn a_benefit_link_refuses_a_non_uuid_output_ref() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Label output programme").await;
    create_programme_project(&running, &programme, "Label output project").await;
    let benefit = create_measured_benefit(&pg, &running, &seeded, &programme, "BEN-01").await;

    let (status, refused) = running
        .invoke(
            "benefits.link",
            "dev:alice",
            json!({
                "programme_id": programme,
                "benefit_id": benefit,
                "output_ref": "T1 plan spine",
                "capability_ref": "WBS and baseline",
                "operational_outcome": "the plan is managed",
                "strategic_objective": "faster IT delivery"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["type"], "action-invalid-input", "{refused}");
    assert_eq!(refused["errors"][0]["field"], "output_ref", "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "benefit_output_unresolved",
        "{refused}"
    );
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM benefit_link")
        .fetch_one(&pg.super_pool)
        .await
        .expect("count edges");
    assert_eq!(rows, 0, "a refused edge left a row");
}

/// v1-w2b-5 — a real node of another programme is still not this map's output.
#[tokio::test(flavor = "multi_thread")]
async fn a_benefit_link_refuses_a_node_from_another_programme() {
    let (pg, running, seeded) = fixture().await;
    let home = create_programme(&running, "Home programme").await;
    let other = create_programme(&running, "Other programme").await;
    let other_project = create_programme_project(&running, &other, "Other project").await;
    let foreign = create_wbs(&running, &other_project, "Another programme's output").await;
    let benefit = create_measured_benefit(&pg, &running, &seeded, &home, "BEN-01").await;

    let (status, refused) = running
        .invoke(
            "benefits.link",
            "dev:alice",
            json!({
                "programme_id": home,
                "benefit_id": benefit,
                "output_ref": foreign,
                "capability_ref": "WBS and baseline",
                "operational_outcome": "the plan is managed",
                "strategic_objective": "faster IT delivery"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["errors"][0]["field"], "output_ref", "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "benefit_output_unresolved",
        "{refused}"
    );

    // The node is real and in this tenant: the refusal is the programme, not existence.
    let (status, node) = running
        .invoke(
            "wbs.get",
            "dev:alice",
            json!({"id": foreign}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{node}");
}

/// v1-w2b-5 — a node of this programme is accepted and stored as its id.
#[tokio::test(flavor = "multi_thread")]
async fn a_benefit_link_accepts_a_node_in_its_programme() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Node output programme").await;
    let project = create_programme_project(&running, &programme, "Node output project").await;
    let node = create_wbs(&running, &project, "The measured output").await;
    let benefit = create_measured_benefit(&pg, &running, &seeded, &programme, "BEN-01").await;

    let (status, linked) = running
        .invoke(
            "benefits.link",
            "dev:alice",
            json!({
                "programme_id": programme,
                "benefit_id": benefit,
                "output_ref": node,
                "capability_ref": "WBS and baseline",
                "operational_outcome": "the plan is managed",
                "strategic_objective": "faster IT delivery"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{linked}");
    assert_eq!(output(&linked)["output_ref"], node);

    let (status, listed) = running
        .invoke(
            "benefits.link_list",
            "dev:alice",
            json!({"programme_id": programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(
        output(&listed)["items"].as_array().map(Vec::len),
        Some(1),
        "{listed}"
    );
    assert_eq!(output(&listed)["items"][0]["output_ref"], node);
}

/// P5.3 — a tranche review without evidence is refused; with evidence it records the decision.
#[tokio::test(flavor = "multi_thread")]
async fn a_tranche_review_without_evidence_is_refused() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Tranche programme").await;
    let (status, tranche) = running
        .invoke(
            "tranches.create",
            "dev:alice",
            json!({"programme_id": programme, "number": 0}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{tranche}");
    let id = id_of(output(&tranche), "id");

    let delegation = support::delegation_ref(&running, "dev:alice").await;
    let document = support::tranche_review_document(&running, "dev:alice", &programme).await;
    let input = json!({"id": id, "decision": "continue", "delegation_ref": delegation,
                       "document_id": document, "evidence": {}});
    // An approval names the commit (#4597), so the gate is requested for a review that has one.
    let mut requested = input.clone();
    requested["evidence"] = json!({"snapshot_sha": support::SNAPSHOT_SHA});
    let tranche_id = uuid::Uuid::parse_str(&id).expect("tranche id");
    support::finish_tranche(&pg, &seeded, tranche_id).await;
    let gate = support::review_gate(&running, "dev:alice", &requested).await;
    let (status, refused) = running
        .invoke_approved("tranches.review", "dev:alice", input, None, gate)
        .await;
    assert_eq!(status, 422, "{refused}");
    assert!(
        refused.to_string().contains("tranche_evidence_missing"),
        "{refused}"
    );

    // U4: a `continue` authorises the next tranche, so the plan needs one to authorise.
    let (status, next) = running
        .invoke(
            "tranches.create",
            "dev:alice",
            json!({"programme_id": programme, "number": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{next}");

    let mut evidence = support::tranche_review_evidence(
        &pg,
        &seeded,
        uuid::Uuid::parse_str(&id).expect("tranche id"),
    )
    .await;
    // v1-tr2-2: the review names the snapshot it judged.
    evidence["snapshot_sha"] = json!("0123456789abcdef0123456789abcdef01234567");
    let input = json!({
        "id": id,
        "decision": "continue",
        "delegation_ref": delegation,
        "document_id": document,
        "evidence": evidence
    });
    let gate = support::review_gate(&running, "dev:alice", &input).await;
    let (status, reviewed) = running
        .invoke_approved("tranches.review", "dev:alice", input, None, gate)
        .await;
    assert_eq!(status, 200, "{reviewed}");
    assert_eq!(output(&reviewed)["state"], "closed");
    let next: uuid::Uuid = id_of(output(&next), "id")
        .parse()
        .expect("the next tranche");
    let state: String =
        sqlx::query_scalar("SELECT state FROM programme_tranche WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(next)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the next tranche");
    assert_eq!(
        state, "authorised",
        "the continue authorises the next tranche"
    );
}

/// The cadence row and the stakeholder profile are T1's MSP rows; their actions are ordinary
/// CRUD over the same tenant-scoped envelope. This is a smoke test, not one of the ten
/// acceptance scenarios (which are the parts of #72).
#[tokio::test(flavor = "multi_thread")]
async fn cadences_and_stakeholder_profiles_are_rows() {
    let (_pg, running, _seeded) = fixture().await;
    let programme = create_programme(&running, "Cadence programme").await;

    // P4: a PI is a timeboxed commitment inside a tranche (the ART).
    let (status, tranche) = running
        .invoke(
            "tranches.create",
            "dev:alice",
            json!({"programme_id": programme, "number": 0}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{tranche}");
    let tranche_id = id_of(output(&tranche), "id");

    let (status, cadence) = running
        .invoke(
            "cadences.create",
            "dev:alice",
            json!({"programme_id": programme, "kind": "pi", "period": "PI-2027.1",
                   "tranche_id": tranche_id, "starts_on": "2027-01-05",
                   "ends_on": "2027-03-29"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{cadence}");
    let (status, listed) = running
        .invoke(
            "cadences.list",
            "dev:alice",
            json!({"programme_id": programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(
        output(&listed)["items"].as_array().map(|items| items.len()),
        Some(1)
    );

    let (status, headers, profile) = running
        .invoke_full(
            "stakeholders.profile_create",
            "dev:alice",
            json!({
                "programme_id": programme,
                "name": "Sponsoring group",
                "influence": "high",
                "interest": "high",
                "support_level": "medium"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{profile}");
    let etag = headers
        .get("etag")
        .cloned()
        .expect("the profile carries an ETag");
    let id = id_of(output(&profile), "id");
    let (status, updated) = running
        .invoke(
            "stakeholders.profile_update",
            "dev:alice",
            json!({"id": id, "support_level": "high"}),
            Some(etag.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{updated}");
    assert_eq!(output(&updated)["support_level"], "high");
}

/// v1-p5-2 — acceptance is evidence, not a checkbox.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn accepting_a_wbs_node_without_evidence_is_refused() {
    let (_pg, running, _seeded) = fixture().await;
    let project = create_project(&running, "Evidence gate").await;
    let node = create_wbs(&running, &project, "Unproven deliverable").await;

    let (_, headers, _) = running
        .invoke_full(
            "wbs.get",
            "dev:alice",
            json!({"id": node}),
            None,
            None,
            None,
        )
        .await;
    let etag = headers
        .get("etag")
        .cloned()
        .expect("the node carries an ETag");

    let (status, body) = running
        .invoke(
            "wbs.update",
            "dev:alice",
            json!({"id": node, "status": "accepted", "evidence": []}),
            Some(etag.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "action-invalid-input", "{body}");
    assert_eq!(body["errors"][0]["field"], "evidence", "{body}");
    assert_eq!(body["errors"][0]["code"], "required", "{body}");

    let (status, body) = running
        .invoke(
            "wbs.update",
            "dev:alice",
            json!({
                "id": node,
                "status": "accepted",
                "evidence": [{"manifest": "acceptance/programme/T1.toml", "result": "pass"}]
            }),
            Some(etag.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], "accepted", "{body}");
}

/// v1-p5-5 (SPEC_V2 §5.1) — a work package with no card has no path to the work: the create is
/// refused `422 card_required` at the field that is missing, and nothing is written.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_work_package_without_a_card_is_refused() {
    let (pg, running, _seeded) = fixture().await;
    let project = create_project(&running, "Cardless work package").await;

    let (status, body) = running
        .invoke(
            "wbs.create",
            "dev:alice",
            json!({"project_id": project, "kind": "work_package", "title": "Ship it"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["errors"][0]["code"], "card_required", "{body}");
    assert_eq!(body["errors"][0]["field"], "card_id", "{body}");
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM wbs_node WHERE project_id = $1::uuid")
        .bind(&project)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the project's nodes");
    assert_eq!(rows, 0, "the refusal wrote a row");
}

/// v1-p5-5 (SPEC_V2 §5.1) — the chain is real end to end: the work package's node stores the
/// card that was named, and a run started from that card carries the same card.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_work_package_names_its_card_and_run() {
    let (pg, running, _seeded) = fixture().await;
    let project = create_project(&running, "Carded work package").await;
    let (board, lane) = board_and_lane(&running, &project).await;
    let card = create_card(&running, &board, &lane).await;

    let (status, created) = running
        .invoke(
            "wbs.create",
            "dev:alice",
            json!({
                "project_id": project,
                "kind": "work_package",
                "title": "Ship it",
                "card_id": card
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let node = id_of(output(&created), "id");
    assert_eq!(output(&created)["card_id"], card, "{created}");

    // The node makes the card a work package; its run starts only from a ready spec.
    author_ready_spec(&running, &card).await;

    let (status, run) = running
        .invoke(
            "runs.create",
            "dev:alice",
            json!({"card_id": card}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{run}");
    let run_id = id_of(output(&run), "id");
    assert_eq!(output(&run)["card_id"], card, "{run}");

    let card_id: uuid::Uuid = uuid::Uuid::parse_str(&card).expect("a card id");
    let stored: (Option<uuid::Uuid>, Option<uuid::Uuid>) = sqlx::query_as(
        "SELECT w.card_id, r.card_id FROM wbs_node w, run r
          WHERE w.id = $1::uuid AND r.id = $2::uuid",
    )
    .bind(&node)
    .bind(&run_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the node and its run");
    assert_eq!(stored.0, Some(card_id), "the node persists its card");
    assert_eq!(stored.1, Some(card_id), "the run carries the same card");
}

/// D69's done-state bypass, closed: a card already in a `done` lane cannot become a work
/// package after the fact — the `card_done` gate is the only way into done, so the link is
/// refused. A card still in a live lane links normally, and re-pointing an existing work
/// package's card to a finished one is refused too.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_done_card_cannot_become_a_work_package() {
    let (pg, running, _seeded) = fixture().await;
    let project = create_project(&running, "Done card work package").await;
    let (board, active) = board_and_lane(&running, &project).await;
    let (_, done) = board_and_lane_of_kind(&running, &project, "done").await;

    // A `feature` card may be born in done (a `delivery` card may not); it is the finished
    // state the guard is about.
    let (status, card) = running
        .invoke(
            "cards.create",
            "dev:alice",
            json!({
                "board_id": board,
                "list_id": done,
                "name": "Already finished",
                "card_type_code": "feature",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{card}");
    let done_card = id_of(output(&card), "id");

    let (status, refused) = running
        .invoke(
            "wbs.create",
            "dev:alice",
            json!({
                "project_id": project,
                "kind": "work_package",
                "title": "Too late",
                "card_id": done_card,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["type"], "work_package_link_done", "{refused}");
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("done"),
        "the refusal names the lane kind: {refused}"
    );
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM wbs_node WHERE project_id = $1::uuid")
        .bind(&project)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the project's nodes");
    assert_eq!(rows, 0, "the refusal wrote a node");

    // A live card still links, so the guard does not touch the normal path.
    let active_card = create_card(&running, &board, &active).await;
    let (status, created) = running
        .invoke(
            "wbs.create",
            "dev:alice",
            json!({
                "project_id": project,
                "kind": "work_package",
                "title": "In time",
                "card_id": active_card,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    assert_eq!(output(&created)["card_id"], active_card, "{created}");

    // `wbs.update` cannot set `kind`, but it can re-point the card; the replacement is
    // refused by the same guard.
    let node = id_of(output(&created), "id");
    let (status, refused) = running
        .invoke(
            "wbs.update",
            "dev:alice",
            json!({"id": node, "card_id": done_card}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["type"], "work_package_link_done", "{refused}");
}

/// v1-p55-1 — §5.5's links document is the declared shape, and the document round-trips.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_register_round_trips_the_link_shape() {
    let (_pg, running, _seeded) = fixture().await;
    let project = create_project(&running, "Register link shape").await;

    // An omitted `links` is the empty documented object, never the old bare array.
    let (status, unlinked) = running
        .invoke(
            "registers.create",
            "dev:alice",
            json!({
                "project_id": project,
                "kind": "issue",
                "title": "An issue with no links",
                "meta": {"owner": "the delivery seat"},
                "review_at": "2026-12-15",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{unlinked}");
    assert_eq!(
        output(&unlinked)["links"],
        json!({"cards": [], "requirements": [], "decisions": []}),
        "{unlinked}"
    );

    let links = json!({
        "cards": [{"kind": "card", "id": uuid::Uuid::now_v7().to_string()}],
        "requirements": [{"kind": "requirement", "id": uuid::Uuid::now_v7().to_string()}],
        "decisions": [{"kind": "decision", "id": uuid::Uuid::now_v7().to_string()}],
    });
    let (status, created) = running
        .invoke(
            "registers.create",
            "dev:alice",
            json!({
                "project_id": project,
                "kind": "issue",
                "title": "An issue with every link kind",
                "links": links,
                "meta": {"owner": "the delivery seat"},
                "review_at": "2026-12-15",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    assert_eq!(output(&created)["links"], links, "{created}");

    let id = id_of(output(&created), "id");
    let (status, read) = running
        .invoke(
            "registers.get",
            "dev:alice",
            json!({"id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{read}");
    assert_eq!(
        output(&read)["links"],
        links,
        "one card, one requirement and one decision round-trip: {read}"
    );

    // A bare array is the pre-0098 shape: the action refuses it as a 422 on `links`.
    let (status, refused) = running
        .invoke(
            "registers.create",
            "dev:alice",
            json!({
                "project_id": project,
                "kind": "issue",
                "title": "A bare array",
                "links": [],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["errors"][0]["field"], "links", "{refused}");
    assert_eq!(refused["errors"][0]["code"], "links_invalid", "{refused}");
}

/// §12 (T1) — a project baseline's change request cannot be decided by the person who requested
/// it. The programme-level sibling is `the_taker_cannot_approve_their_own_baseline`; this is the
/// same rule on the project's `change` gate.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_project_baseline_change_cannot_self_approve() {
    let (pg, running, seeded) = fixture().await;
    let project = create_project(&running, "Self-approval project").await;
    let baseline = create_approved_baseline(&pg, &running, &seeded, &project).await;

    let (status, requested) = running
        .invoke(
            "changes.request",
            "dev:alice",
            json!({
                "project_id": project,
                "baseline_id": baseline,
                "title": "Move the scope",
                "body": "one person requests and judges the change",
                "impact": {"scope": "a deliverable moves"}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{requested}");
    let change = id_of(output(&requested), "change_id");
    let gate = id_of(output(&requested), "approval_id");

    // The requester is the gate's `requested_by`, and the store's one decision writer refuses.
    let (status, refused) = running
        .invoke(
            "approvals.decide",
            "dev:alice",
            json!({
                "approval_id": gate,
                "decision": "approve",
                "note": "one person requests and judges the change"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert!(
        refused.to_string().contains("requester cannot decide"),
        "the refusal is the store's RequesterCannotDecide mapping: {refused}"
    );

    // A distinct principal can decide the same gate, and the gate effect approves the change.
    let (status, decided) = running
        .invoke(
            "approvals.decide",
            "dev:reviewer",
            json!({
                "approval_id": gate,
                "decision": "approve",
                "note": "the scope change is justified and approved"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{decided}");

    let (status, read) = running
        .invoke(
            "registers.get",
            "dev:alice",
            json!({"id": change}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{read}");
    assert_eq!(output(&read)["status"], "approved", "{read}");
}

/// PLAN1.2 (server half) — a change decision needs a rationale: an empty decision is the
/// server's `422 change_rationale_required`, and with a rationale both an approval and a return
/// are recorded on the change gate.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_change_decision_requires_a_rationale() {
    let (pg, running, seeded) = fixture().await;
    let project = create_project(&running, "Change rationale project").await;
    let baseline = create_approved_baseline(&pg, &running, &seeded, &project).await;

    let (status, requested) = running
        .invoke(
            "changes.request",
            "dev:alice",
            json!({
                "project_id": project,
                "baseline_id": baseline,
                "title": "Accept the delivered scope",
                "body": "the deliverable is accepted against the scope baseline",
                "impact": {"scope": "the promised deliverable is accepted"}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{requested}");
    let change = id_of(output(&requested), "change_id");
    let gate = id_of(output(&requested), "approval_id");

    // A decision without a rationale is refused before any decision row is written.
    let (status, refused) = running
        .invoke(
            "approvals.decide",
            "dev:reviewer",
            json!({"approval_id": gate, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["type"], "change_rationale_required", "{refused}");

    // With a rationale the decision is recorded and the change row moves to approved.
    let (status, decided) = running
        .invoke(
            "approvals.decide",
            "dev:reviewer",
            json!({
                "approval_id": gate,
                "decision": "approve",
                "note": "the scope change is approved"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{decided}");
    let (status, read) = running
        .invoke(
            "registers.get",
            "dev:alice",
            json!({"id": change}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{read}");
    assert_eq!(output(&read)["status"], "approved", "{read}");

    // Returning for analysis is also a decision with a rationale.
    let second = create_project(&running, "Change return rationale project").await;
    let second_baseline = create_approved_baseline(&pg, &running, &seeded, &second).await;
    let (status, requested) = running
        .invoke(
            "changes.request",
            "dev:alice",
            json!({
                "project_id": second,
                "baseline_id": second_baseline,
                "title": "Return the scope change",
                "body": "the deliverable is not accepted against the scope baseline",
                "impact": {"scope": "the promised deliverable is returned"}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{requested}");
    let second_gate = id_of(output(&requested), "approval_id");
    let (status, refused) = running
        .invoke(
            "approvals.decide",
            "dev:reviewer",
            json!({"approval_id": second_gate, "decision": "reject"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["type"], "change_rationale_required", "{refused}");
    let (status, returned) = running
        .invoke(
            "approvals.decide",
            "dev:reviewer",
            json!({
                "approval_id": second_gate,
                "decision": "reject",
                "note": "the deliverable needs another analysis pass"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{returned}");
    assert_eq!(output(&returned)["status"], "rejected", "{returned}");
}
