//! conveyor#4717, first slice — who started the work, and who may decide about it.
//!
//! An agent that started a run on the work a gate judges does not decide that gate, whichever
//! action started the run. Who started a run is not on the record as the maker of the work, so it
//! never makes the record sufficient for an agent role; and a person who started a run decides as
//! before. Runs made by `gtm.run_start` are `gtm.rs`'s subject, and the development gates are
//! `agent_autonomy_development.rs`'s.

use crate::support;

use conveyor_actions::{
    Authority, InvokeRequest, Precondition, UsageContext, invoke, process::step::execute_step,
    registry,
};
use conveyor_auth::Role;
use conveyor_store as store;
use serde_json::{Value, json};
use support::close::*;
use uuid::Uuid;

use crate::agent_autonomy::{
    agent_account, card_on, closing_gate, decide, decide_as_agent, gate_about, judges_a_baseline,
    names_no_maker, published_review, review_author, role_chosen, still_pending, work_of_the_gate,
};

const START_PROCESS: &str = "project_start_request_analysis.READY";
const START_CARD: &str = "project_start_request_analysis";

/// Invoke `action` as this account on the registry itself. What it answered.
pub(crate) async fn act(
    pg: &support::Pg,
    seeded: &support::Seeded,
    actor: Uuid,
    kind: &str,
    action: &str,
    input: Value,
    version: Option<i64>,
) -> Value {
    let call = InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: version.map(Precondition::Version),
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: kind.to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: Some(format!("rid-{action}")),
        trace_id: Some(format!("trace-{action}")),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<UsageContext>,
    };
    invoke(&pg.runtime, registry(), seeded.tenant, call)
        .await
        .unwrap_or_else(|error| panic!("{action}: {} — {}", error.code, error.detail))
        .body["output"]
        .clone()
}

fn id(value: &Value) -> Uuid {
    text(value, "id").parse().expect("an id")
}

/// A project that `actor` creates.
async fn project_by(pg: &support::Pg, seeded: &support::Seeded, actor: Uuid, kind: &str) -> Uuid {
    let input = json!({"title": "The work", "project_type_code": "delivery"});
    id(&act(pg, seeded, actor, kind, "projects.create", input, None).await)
}

/// The lane of this kind on the project's board, and the board.
async fn lane(pg: &support::Pg, project: Uuid, kind: &str) -> (Uuid, Uuid) {
    sqlx::query_as(
        "SELECT l.id, b.id FROM list l JOIN board b ON b.id = l.board_id
          WHERE b.project_id = $1 AND l.kind = $2",
    )
    .bind(project)
    .bind(kind)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the project's lane")
}

/// A card that the tenant's admin files in the project's intake lane.
async fn a_card(
    pg: &support::Pg,
    seeded: &support::Seeded,
    project: Uuid,
    card_type: &str,
) -> Uuid {
    let (list, board) = lane(pg, project, "intake").await;
    let input = json!({
        "board_id": board, "list_id": list, "name": "The work", "card_type_code": card_type,
    });
    let admin = seeded.user_id;
    id(&act(pg, seeded, admin, "user", "cards.create", input, None).await)
}

async fn start_card(pg: &support::Pg, project: Uuid) -> Uuid {
    sqlx::query_scalar(
        "SELECT c.id FROM card c
           JOIN board b ON b.id = c.board_id
           JOIN card_type t ON t.id = c.card_type_id
          WHERE b.project_id = $1 AND t.code = $2",
    )
    .bind(project)
    .bind(START_CARD)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the project's start card")
}

/// A published process of these steps, which `owner` owns when one is given.
async fn a_process(
    pg: &support::Pg,
    running: &support::Running,
    key: &str,
    mut step: Value,
    owner: Option<Uuid>,
) -> Uuid {
    step["procedure_id"] = json!(support::publish_sop(running, &format!("{key}-sop")).await);
    let input = json!({"key": key, "title": key, "steps": [step]});
    let (status, body) = running
        .invoke("processes.create", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 201, "{body}");
    let process = id(output(&body));
    let input = json!({"process_id": process});
    let (status, body) = running
        .invoke("processes.publish", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    if let Some(owner) = owner {
        sqlx::query("UPDATE process SET owner_user_id = $2 WHERE id = $1")
            .bind(process)
            .bind(owner)
            .execute(&pg.super_pool)
            .await
            .expect("name the process's owner");
    }
    process
}

/// A step that reads the run's card.
fn reads_the_card() -> Value {
    json!({"action": "cards.get", "input_template": {"id": "{{card.id}}"}})
}

/// A published workflow of one node that needs no card to start.
async fn a_workflow(running: &support::Running) -> Uuid {
    let input = json!({
        "key": "autonomy.work",
        "title": "The work",
        "definition": {
            "schema": 1,
            "nodes": [{"id": "read", "kind": "action", "action": "cards.get",
                       "input_template": {"id": "{{card.id}}"}}],
            "edges": []
        }
    });
    let (status, body) = running
        .invoke("workflows.create", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 201, "{body}");
    let workflow = text(output(&body), "workflow_id");
    let input = json!({"workflow_id": workflow});
    let (status, body) = running
        .invoke("workflows.publish", TOKEN, input, Some("1"), None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    workflow.parse().expect("the workflow's id")
}

/// Who the run's record says started it.
pub(crate) async fn starter_of(pg: &support::Pg, run: Uuid) -> Option<Uuid> {
    sqlx::query_scalar("SELECT started_by FROM run WHERE id = $1")
        .bind(run)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the run")
}

/// The project's one run.
pub(crate) async fn run_of(pg: &support::Pg, project: Uuid) -> Uuid {
    sqlx::query_scalar("SELECT id FROM run WHERE project_id = $1")
        .bind(project)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the project's run")
}

/// A project for each action that starts a project's work and that an agent reaches without a grant
/// of its own: `who` started the one run on it by that action.
pub(crate) async fn started_by_the_default_routes(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    who: Uuid,
    kind: &str,
) -> Vec<(&'static str, Uuid)> {
    // Created before the start process is published, these two wait for somebody to start them.
    let of_a_process = project_by(pg, seeded, seeded.user_id, "user").await;
    let executed = project_by(pg, seeded, seeded.user_id, "user").await;
    support::publish_start_process(running, TOKEN).await;
    let input = json!({
        "card_id": start_card(pg, of_a_process).await, "process_key": START_PROCESS,
    });
    act(pg, seeded, who, kind, "process_runs.start", input, None).await;
    let input = json!({"project_id": executed});
    act(pg, seeded, who, kind, "projects.execute", input, None).await;
    let created = project_by(pg, seeded, who, kind).await;
    vec![
        ("process_runs.start", of_a_process),
        ("projects.execute", executed),
        ("projects.create", created),
    ]
}

/// A pending gate that closes this project, asked for by the tenant's admin.
pub(crate) async fn closing_gate_of(
    pg: &support::Pg,
    seeded: &support::Seeded,
    gate: &str,
    project: Uuid,
) -> Uuid {
    let meta = json!({"target": format!("project/{project}/close")});
    gate_about(pg, seeded, gate, Some(project), &meta).await
}

/// The project has a closure review by an account of its own, so that its record names a maker.
pub(crate) async fn reviewed(pg: &support::Pg, seeded: &support::Seeded, project: Uuid) {
    let author = review_author(pg).await;
    published_review(pg, seeded, "closure-review", Some(project), Some(author)).await;
}

/// The agent is refused as a maker of the work, and the gate stays pending.
pub(crate) async fn does_not_decide(
    pg: &support::Pg,
    seeded: &support::Seeded,
    agent: Uuid,
    gate: Uuid,
    what: &str,
) {
    let refused = decide_as_agent(pg, seeded, agent, gate)
        .await
        .err()
        .unwrap_or_else(|| panic!("{what}: the agent decided the gate"));
    assert_eq!(refused.status, 403, "{what}: {}", refused.detail);
    assert_eq!(refused.code, "implementer_cannot_decide", "{what}");
    still_pending(pg, gate, what).await;
}

pub(crate) async fn decides(
    pg: &support::Pg,
    seeded: &support::Seeded,
    agent: Uuid,
    gate: Uuid,
    what: &str,
) {
    decide_as_agent(pg, seeded, agent, gate)
        .await
        .unwrap_or_else(|error| panic!("{what}: {} — {}", error.code, error.detail));
}

/// An agent that started the project's work by `process_runs.start`, `projects.execute` or
/// `projects.create` does not decide its closing, and another agent does.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_agent_that_started_the_projects_work_does_not_decide_its_closing() {
    let (pg, running, seeded) = fixture().await;
    let (starter, _) = agent_account(&pg, &seeded, "starter-agent").await;
    let (judge, _) = agent_account(&pg, &seeded, "judge-agent").await;
    let started = started_by_the_default_routes(&pg, &running, &seeded, starter, "agent").await;
    for (route, project) in started {
        reviewed(&pg, &seeded, project).await;
        for gate_name in ["closure", "projects.close", "pm.close"] {
            role_chosen(&pg, &seeded, gate_name, "quality").await;
            let gate = closing_gate_of(&pg, &seeded, gate_name, project).await;
            let what = format!("{gate_name}, {route}");
            does_not_decide(&pg, &seeded, starter, gate, &what).await;
            decides(&pg, &seeded, judge, gate, &what).await;
        }
        let run = run_of(&pg, project).await;
        assert_eq!(starter_of(&pg, run).await, Some(starter), "{route}");
    }
}

/// The same for an agent that started a run again by `runs.regenerate`, and for one that started a
/// workflow by `workflow_runs.start`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_agent_that_regenerated_a_run_or_started_a_workflow_does_not_decide_the_closing() {
    let (pg, running, seeded) = fixture().await;
    let (starter, _) = agent_account(&pg, &seeded, "starter-agent").await;
    let (judge, _) = agent_account(&pg, &seeded, "judge-agent").await;
    let admin = seeded.user_id;
    role_chosen(&pg, &seeded, "closure", "quality").await;

    let again = project_by(&pg, &seeded, admin, "user").await;
    let card = a_card(&pg, &seeded, again, "feature").await;
    a_process(&pg, &running, "autonomy-work", reads_the_card(), None).await;
    let input = json!({"card_id": card, "process_key": "autonomy-work"});
    let source = act(
        &pg,
        &seeded,
        admin,
        "user",
        "process_runs.start",
        input,
        None,
    )
    .await;
    let source = id(&source);
    let input = json!({"id": source, "reason": "start again"});
    act(&pg, &seeded, admin, "user", "runs.cancel", input, None).await;
    let input = json!({"run_id": source});
    let run = act(
        &pg,
        &seeded,
        starter,
        "agent",
        "runs.regenerate",
        input,
        None,
    )
    .await;
    let regenerated = id(&run["run"]);

    let flow = project_by(&pg, &seeded, admin, "user").await;
    let input = json!({"workflow_id": a_workflow(&running).await, "project_id": flow});
    let run = act(
        &pg,
        &seeded,
        starter,
        "agent",
        "workflow_runs.start",
        input,
        None,
    )
    .await;
    let started = id(&run);

    for (route, project, run) in [
        ("runs.regenerate", again, regenerated),
        ("workflow_runs.start", flow, started),
    ] {
        reviewed(&pg, &seeded, project).await;
        let gate = closing_gate_of(&pg, &seeded, "closure", project).await;
        does_not_decide(&pg, &seeded, starter, gate, route).await;
        decides(&pg, &seeded, judge, gate, route).await;
        assert_eq!(starter_of(&pg, run).await, Some(starter), "{route}");
    }
}

/// The same for an agent whose `cards.move` into the active lane started the development process of
/// the card's type.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_agent_that_moved_a_card_into_work_does_not_decide_the_closing() {
    let (pg, _running, seeded) = fixture().await;
    store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the catalogue vocabulary");
    let card_type = "development_feature_new";
    let mut meta = json!({"matrix": {}});
    meta["matrix"][card_type] = json!({"intake": ["active"], "active": ["done"]});
    sqlx::query(
        "INSERT INTO catalogue_entry (tenant_id, kind, code, label, meta, sort)
         VALUES ($1, 'project_type', 'autonomy_work', 'Autonomy work', $2, 0)",
    )
    .bind(seeded.tenant_id)
    .bind(meta)
    .execute(&pg.super_pool)
    .await
    .expect("insert the project type");
    conveyor_actions::board::matrix::clear_cache_for(seeded.tenant);
    store::process_seed::apply_type(&pg.runtime, seeded.tenant, card_type)
        .await
        .expect("publish the card type's processes");

    let (starter, _) = agent_account(&pg, &seeded, "starter-agent").await;
    let (judge, _) = agent_account(&pg, &seeded, "judge-agent").await;
    let input = json!({"title": "The work", "project_type_code": "autonomy_work"});
    let admin = seeded.user_id;
    let project = id(&act(&pg, &seeded, admin, "user", "projects.create", input, None).await);
    let card = a_card(&pg, &seeded, project, card_type).await;
    let version: i64 = sqlx::query_scalar("SELECT version FROM card WHERE id = $1")
        .bind(card)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the card's version");
    let (active, _) = lane(&pg, project, "active").await;
    let input = json!({"id": card, "list_id": active});
    act(
        &pg,
        &seeded,
        starter,
        "agent",
        "cards.move",
        input,
        Some(version),
    )
    .await;
    let run: Uuid = sqlx::query_scalar("SELECT id FROM run WHERE card_id = $1")
        .bind(card)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the run that the move started");

    role_chosen(&pg, &seeded, "closure", "quality").await;
    reviewed(&pg, &seeded, project).await;
    let gate = closing_gate_of(&pg, &seeded, "closure", project).await;
    does_not_decide(&pg, &seeded, starter, gate, "cards.move").await;
    decides(&pg, &seeded, judge, gate, "cards.move").await;
    assert_eq!(starter_of(&pg, run).await, Some(starter));
}

/// A step that starts a run records who started the run it belongs to, and the system when nobody
/// did; the owner of the process it starts is not its starter. An account that starts a run under
/// another one is its starter, and whoever started the run above it does not decide either.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_run_under_another_keeps_both_starters_from_deciding() {
    let (pg, running, seeded) = fixture().await;
    let (starter, _) = agent_account(&pg, &seeded, "starter-agent").await;
    let (below, _) = agent_account(&pg, &seeded, "child-agent").await;
    let (owner, _) = agent_account(&pg, &seeded, "owner-agent").await;
    let admin = seeded.user_id;
    role_chosen(&pg, &seeded, "closure", "quality").await;
    a_process(
        &pg,
        &running,
        "autonomy-child",
        reads_the_card(),
        Some(owner),
    )
    .await;
    let call = json!({
        "kind": "call", "child_process_key": "autonomy-child",
        "input_template": {"id": "{{card.id}}"},
    });
    let parent_process = a_process(&pg, &running, "autonomy-parent", call, None).await;

    for (what, who, kind, expected) in [
        ("an agent's run", starter, "agent", starter),
        (
            "the system's run",
            owner,
            "service",
            store::run::SYSTEM_STARTER,
        ),
    ] {
        let project = project_by(&pg, &seeded, admin, "user").await;
        let card = a_card(&pg, &seeded, project, "feature").await;
        let input = json!({"card_id": card, "process_key": "autonomy-parent"});
        let run = id(&act(&pg, &seeded, who, kind, "process_runs.start", input, None).await);
        execute_step(&pg.runtime, seeded.tenant, "conveyor", run, 1, 1)
            .await
            .unwrap_or_else(|failure| panic!("the call step: {}", failure.message));
        let child: Uuid = sqlx::query_scalar("SELECT id FROM run WHERE parent_run_id = $1")
            .bind(run)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the run that the step started");
        reviewed(&pg, &seeded, project).await;
        let gate = closing_gate_of(&pg, &seeded, "closure", project).await;
        if kind == "agent" {
            does_not_decide(&pg, &seeded, starter, gate, what).await;
        }
        decides(&pg, &seeded, owner, gate, what).await;
        for run in [run, child] {
            assert_eq!(starter_of(&pg, run).await, Some(expected), "{what}");
        }
    }

    let project = project_by(&pg, &seeded, admin, "user").await;
    let elsewhere = project_by(&pg, &seeded, admin, "user").await;
    let card = a_card(&pg, &seeded, project, "feature").await;
    let input = json!({"card_id": card, "process_key": "autonomy-parent"});
    let parent = id(&act(
        &pg,
        &seeded,
        starter,
        "agent",
        "process_runs.start",
        input,
        None,
    )
    .await);
    let step: Uuid = sqlx::query_scalar("SELECT id FROM process_step WHERE process_id = $1")
        .bind(parent_process)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the calling step");
    let input = json!({
        "card_id": card, "process_key": "autonomy-child", "parent_run_id": parent, "step_id": step,
    });
    let child = id(&act(
        &pg,
        &seeded,
        below,
        "agent",
        "process_runs.start",
        input,
        None,
    )
    .await);
    // Only the run below it is on the project that the gate closes.
    sqlx::query("UPDATE run SET project_id = $2 WHERE id = $1")
        .bind(parent)
        .bind(elsewhere)
        .execute(&pg.super_pool)
        .await
        .expect("the run above it is on another project");
    reviewed(&pg, &seeded, project).await;
    let gate = closing_gate_of(&pg, &seeded, "closure", project).await;
    does_not_decide(&pg, &seeded, below, gate, "who started the run").await;
    does_not_decide(&pg, &seeded, starter, gate, "who started the run above it").await;
    decides(&pg, &seeded, owner, gate, "an agent that started neither").await;
    assert_eq!(starter_of(&pg, child).await, Some(below));
}

/// A run that records no starter is read beside the audit record: the agent whose own successful
/// call made it does not decide. A service's call, a refused one, one at another time and one in
/// another tenant say nothing about it. An agent that set a run going which somebody else created
/// does not decide either.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_agent_whose_recorded_call_started_the_run_does_not_decide_the_closing() {
    let (pg, running, seeded) = fixture().await;
    let other_tenant = support::seed(&pg, "dev-b", "bob", "Bob").await.tenant_id;
    let (starter, _) = agent_account(&pg, &seeded, "starter-agent").await;
    let admin = seeded.user_id;
    role_chosen(&pg, &seeded, "closure", "quality").await;

    let project = project_by(&pg, &seeded, admin, "user").await;
    let card = a_card(&pg, &seeded, project, "feature").await;
    a_process(&pg, &running, "autonomy-work", reads_the_card(), None).await;
    let input = json!({"card_id": card, "process_key": "autonomy-work"});
    let run = id(&act(
        &pg,
        &seeded,
        starter,
        "agent",
        "process_runs.start",
        input,
        None,
    )
    .await);
    sqlx::query("UPDATE run SET started_by = NULL WHERE id = $1")
        .bind(run)
        .execute(&pg.super_pool)
        .await
        .expect("the run records no starter");
    reviewed(&pg, &seeded, project).await;
    let gate = closing_gate_of(&pg, &seeded, "closure", project).await;
    does_not_decide(&pg, &seeded, starter, gate, "who made the call").await;

    for (name, tenant, kind, status, later) in [
        ("service", seeded.tenant_id, "service", "ok", 0.0),
        ("refused", seeded.tenant_id, "agent", "refused", 0.0),
        ("another-time", seeded.tenant_id, "agent", "ok", 1.0),
        ("another-tenant", other_tenant, "agent", "ok", 0.0),
    ] {
        let (agent, _) = agent_account(&pg, &seeded, &format!("{name}-agent")).await;
        sqlx::query(
            "INSERT INTO audit_event (tenant_id, actor_id, actor_kind, action, status, created_at)
             SELECT $2, $3, $4, 'process_runs.start', $5,
                    created_at + make_interval(secs => $6)
               FROM run WHERE id = $1",
        )
        .bind(run)
        .bind(tenant)
        .bind(agent)
        .bind(kind)
        .bind(status)
        .bind(later)
        .execute(&pg.super_pool)
        .await
        .expect("insert the audit row");
        let gate = closing_gate_of(&pg, &seeded, "projects.close", project).await;
        role_chosen(&pg, &seeded, "projects.close", "quality").await;
        decides(&pg, &seeded, agent, gate, name).await;
    }

    let project = project_by(&pg, &seeded, admin, "user").await;
    let card = a_card(&pg, &seeded, project, "feature").await;
    let input = json!({"card_id": card});
    let run = id(&act(&pg, &seeded, admin, "user", "runs.create", input, None).await);
    act(
        &pg,
        &seeded,
        starter,
        "agent",
        "runs.start",
        json!({"id": run}),
        None,
    )
    .await;
    reviewed(&pg, &seeded, project).await;
    let gate = closing_gate_of(&pg, &seeded, "closure", project).await;
    does_not_decide(&pg, &seeded, starter, gate, "runs.start").await;
    let (judge, _) = agent_account(&pg, &seeded, "judge-agent").await;
    decides(&pg, &seeded, judge, gate, "runs.start").await;
}

/// An agent that made a project's start card does not decide the project's closing. That card does
/// not make the maker of the work known, and a person who made one decides as before.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_agent_that_made_the_start_card_does_not_decide_the_closing() {
    let (pg, running, seeded) = fixture().await;
    let (creator, _) = agent_account(&pg, &seeded, "creator-agent").await;
    let (judge, judge_login) = agent_account(&pg, &seeded, "judge-agent").await;
    let person = support::reviewer_id(&pg).await;
    let author = review_author(&pg).await;
    for gate_name in store::approval::CLOSURE_GATES {
        role_chosen(&pg, &seeded, gate_name, "quality").await;
        for (made_by, review) in [(person, None), (creator, Some(author))] {
            let gate = closing_gate(&pg, &seeded, gate_name, review).await;
            let project = work_of_the_gate(&pg, gate).await;
            let card = card_on(&pg, &seeded, project, None, Some(made_by)).await;
            sqlx::query(
                "UPDATE card SET card_type_id =
                        (SELECT id FROM card_type WHERE tenant_id = $2 AND code = $3)
                  WHERE id = $1",
            )
            .bind(card)
            .bind(seeded.tenant_id)
            .bind(START_CARD)
            .execute(&pg.super_pool)
            .await
            .expect("the card is the project's start card");
            if made_by == person {
                let what = format!("{gate_name}, the record has only who made the start card");
                names_no_maker(&running, &pg, &judge_login, gate, &what).await;
                let (status, body) = decide(&running, REVIEWER, gate, None).await;
                assert_eq!(status, 200, "{gate_name}, a person: {body}");
            } else {
                does_not_decide(&pg, &seeded, creator, gate, gate_name).await;
                decides(&pg, &seeded, judge, gate, gate_name).await;
            }
        }
    }
}

/// A person who started a process run or a workflow run decides a development gate on that run and
/// the project's closing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_person_who_started_a_process_or_a_workflow_run_decides_as_before() {
    let (pg, running, seeded) = fixture().await;
    let person = support::reviewer_id(&pg).await;
    let of_a_process = project_by(&pg, &seeded, seeded.user_id, "user").await;
    let card = a_card(&pg, &seeded, of_a_process, "feature").await;
    a_process(&pg, &running, "autonomy-work", reads_the_card(), None).await;
    let input = json!({"card_id": card, "process_key": "autonomy-work"});
    let run = act(
        &pg,
        &seeded,
        person,
        "user",
        "process_runs.start",
        input,
        None,
    )
    .await;
    let of_a_workflow = project_by(&pg, &seeded, seeded.user_id, "user").await;
    let input = json!({"workflow_id": a_workflow(&running).await, "project_id": of_a_workflow});
    let flow = act(
        &pg,
        &seeded,
        person,
        "user",
        "workflow_runs.start",
        input,
        None,
    )
    .await;

    for (what, project, run) in [
        ("a process run", of_a_process, id(&run)),
        ("a workflow run", of_a_workflow, id(&flow)),
    ] {
        let input = json!({"gate": "work_accepted", "kind": "development", "run_id": run});
        let (status, body) = running
            .invoke("approvals.request", TOKEN, input, None, None, None)
            .await;
        assert_eq!(status, 200, "{what}: {body}");
        for gate in [
            id(output(&body)),
            closing_gate_of(&pg, &seeded, "closure", project).await,
        ] {
            let (status, body) = decide(&running, REVIEWER, gate, None).await;
            assert_eq!(status, 200, "{what}: {body}");
        }
    }
}

/// A gate on a workflow run: the agent that started the run does not decide it. Neither who started
/// the run nor who asked for the gate tells who made what it judges, so a gate whose record names
/// nobody else stays with a person.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn who_started_a_workflow_run_does_not_make_the_maker_known() {
    let (pg, running, seeded) = fixture().await;
    let (starter, _) = agent_account(&pg, &seeded, "starter-agent").await;
    let (judge, judge_login) = agent_account(&pg, &seeded, "judge-agent").await;
    let gate_name = "baseline";
    role_chosen(&pg, &seeded, gate_name, "release").await;
    let workflow = a_workflow(&running).await;
    let person = Some(seeded.user_id);
    for (requested_by, maker_is_named) in [(None, false), (person, false), (person, true)] {
        let project = project_by(&pg, &seeded, seeded.user_id, "user").await;
        let input = json!({"workflow_id": workflow, "project_id": project});
        let run = act(
            &pg,
            &seeded,
            starter,
            "agent",
            "workflow_runs.start",
            input,
            None,
        )
        .await;
        let mut tx = store::begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope the gate");
        let gate = store::approval::open_gate_with_meta_tx(
            &mut tx,
            seeded.tenant,
            id(&run),
            gate_name,
            "gate",
            1,
            None,
            requested_by,
            json!({}),
        )
        .await
        .expect("open the gate on the run")
        .id;
        tx.commit().await.expect("commit the gate");
        if maker_is_named {
            judges_a_baseline(&pg, &seeded, gate).await;
            let refused = decide_as_agent(&pg, &seeded, starter, gate)
                .await
                .expect_err("who started the run does not decide its gate");
            assert_eq!(refused.code, "gate_decider_is_starter");
            still_pending(&pg, gate, "who started the run").await;
            decides(&pg, &seeded, judge, gate, "another agent").await;
        } else {
            let what = "the record has only who started the run and who asked";
            names_no_maker(&running, &pg, &judge_login, gate, what).await;
            let (status, body) = decide(&running, REVIEWER, gate, None).await;
            assert_eq!(status, 200, "a person: {body}");
        }
    }
}
