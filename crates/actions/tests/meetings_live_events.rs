//! S5.1 — meeting live events and seat-holder actor checks.
//!
//! `meetings.schedule`, `meetings.invite`, `meetings.respond`, `meetings.agenda_add` and
//! `meetings.position` each append exactly one `meeting:{id}` outbox event in the same
//! transaction as the mutation. A participant's response and position are recorded only by
//! that participant, a recorded delegate, or the holder of a `job_binding` seat — every other
//! caller is refused `403 not_seat_holder` (#4410, MEETSEAT.1–4).
//!
//! `cargo test -p conveyor-actions --test meetings_live_events`.

use crate::support;

use crate::meetings;

use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

/// Every event on the meeting aggregate, oldest first:
/// `(type, topic, aggregate_type, aggregate_id, payload)`.
async fn meeting_events(
    pg: &support::Pg,
    tenant_id: Uuid,
    meeting_id: Uuid,
) -> Vec<(String, String, String, Uuid, Value)> {
    sqlx::query_as(
        "SELECT type, topic, aggregate_type, aggregate_id, payload
           FROM event
          WHERE tenant_id = $1 AND aggregate_id = $2
          ORDER BY seq",
    )
    .bind(tenant_id)
    .bind(meeting_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("the meeting's events")
}

#[tokio::test(flavor = "multi_thread")]
async fn each_meeting_mutation_appends_its_event() {
    let f = meetings::fixture().await;
    let meeting = meetings::schedule(&f, "board", Some(meetings::policy()), None).await;
    let meeting_id = meetings::id_of(&meeting);
    let meeting_uuid: Uuid = meeting_id.parse().expect("meeting uuid");
    let card_id = meeting["card_id"].as_str().expect("card id").to_owned();
    let convener_id = f.seeded.user_id.to_string();
    let topic = format!("meeting:{meeting_id}");
    let id = meeting_id.as_str();

    // schedule → one `meeting.scheduled`.
    let events = meeting_events(&f.pg, f.seeded.tenant_id, meeting_uuid).await;
    assert_eq!(
        events.len(),
        1,
        "schedule appends exactly one event: {events:?}"
    );
    let (event_type, event_topic, aggregate_type, aggregate_id, payload) = &events[0];
    assert_eq!(event_type, "meeting.scheduled", "{events:?}");
    assert_eq!(event_topic, &topic, "{events:?}");
    assert_eq!(aggregate_type, "meeting", "{events:?}");
    assert_eq!(aggregate_id, &meeting_uuid, "{events:?}");
    assert_eq!(payload["meeting_id"], id, "{payload}");
    assert_eq!(payload["card_id"], card_id.as_str(), "{payload}");
    assert_eq!(payload["meeting_type"], "board", "{payload}");
    assert_eq!(payload["meeting_type_version"], json!(1), "{payload}");
    assert_eq!(payload["convener_kind"], "app_user", "{payload}");
    assert_eq!(payload["convener_id"], convener_id.as_str(), "{payload}");

    // open → one `meeting.opened` on the same topic.
    let opened = meetings::open(&f, &meeting_id).await;
    assert_eq!(opened["status"], "live", "{opened}");
    let events = meeting_events(&f.pg, f.seeded.tenant_id, meeting_uuid).await;
    assert_eq!(
        events.len(),
        2,
        "opening appends exactly one event: {events:?}"
    );
    assert_eq!(events[1].0, "meeting.opened", "{events:?}");
    assert_eq!(events[1].1, topic, "{events:?}");

    // agenda_add → one `meeting_item.added`.
    let item = meetings::register_item(&f.pg, f.seeded.tenant_id, &f.project_id, "risk").await;
    let item_out = meetings::agenda_add(&f, &meeting_id, "register_item", item, json!([])).await;
    let item_id = meetings::id_of(&item_out);
    let item_str = item.to_string();
    let events = meeting_events(&f.pg, f.seeded.tenant_id, meeting_uuid).await;
    assert_eq!(
        events.len(),
        3,
        "agenda_add appends exactly one event: {events:?}"
    );
    let (event_type, event_topic, aggregate_type, aggregate_id, payload) = &events[2];
    assert_eq!(event_type, "meeting_item.added", "{events:?}");
    assert_eq!(event_topic, &topic, "{events:?}");
    assert_eq!(aggregate_type, "meeting", "{events:?}");
    assert_eq!(aggregate_id, &meeting_uuid, "{events:?}");
    assert_eq!(payload["meeting_id"], id, "{payload}");
    assert_eq!(payload["agenda_item_id"], item_id.as_str(), "{payload}");
    assert_eq!(payload["sequence"], item_out["sequence"], "{payload}");
    assert_eq!(payload["resolved_kind"], "register_item", "{payload}");
    assert_eq!(payload["resolved_id"], item_str.as_str(), "{payload}");

    // invite → one `meeting.invited`.
    let attendance = meetings::invite(
        &f,
        &meeting_id,
        "app_user",
        f.seeded.user_id,
        "member",
        None,
    )
    .await;
    let attendance_id = meetings::id_of(&attendance);
    let events = meeting_events(&f.pg, f.seeded.tenant_id, meeting_uuid).await;
    assert_eq!(
        events.len(),
        4,
        "invite appends exactly one event: {events:?}"
    );
    let (event_type, event_topic, aggregate_type, aggregate_id, payload) = &events[3];
    assert_eq!(event_type, "meeting.invited", "{events:?}");
    assert_eq!(event_topic, &topic, "{events:?}");
    assert_eq!(aggregate_type, "meeting", "{events:?}");
    assert_eq!(aggregate_id, &meeting_uuid, "{events:?}");
    assert_eq!(payload["meeting_id"], id, "{payload}");
    assert_eq!(
        payload["attendance_id"],
        attendance_id.as_str(),
        "{payload}"
    );
    assert_eq!(payload["participant_kind"], "app_user", "{payload}");
    assert_eq!(payload["participant_id"], convener_id.as_str(), "{payload}");
    assert_eq!(payload["seat"], "member", "{payload}");

    // respond → one `meeting.responded`.
    let responded =
        meetings::respond(&f, &meeting_id, "app_user", f.seeded.user_id, "accepted").await;
    assert_eq!(responded["response_state"], "accepted", "{responded}");
    let events = meeting_events(&f.pg, f.seeded.tenant_id, meeting_uuid).await;
    assert_eq!(
        events.len(),
        5,
        "respond appends exactly one event: {events:?}"
    );
    let (event_type, event_topic, aggregate_type, aggregate_id, payload) = &events[4];
    assert_eq!(event_type, "meeting.responded", "{events:?}");
    assert_eq!(event_topic, &topic, "{events:?}");
    assert_eq!(aggregate_type, "meeting", "{events:?}");
    assert_eq!(aggregate_id, &meeting_uuid, "{events:?}");
    assert_eq!(payload["meeting_id"], id, "{payload}");
    assert_eq!(
        payload["attendance_id"],
        attendance_id.as_str(),
        "{payload}"
    );
    assert_eq!(payload["participant_kind"], "app_user", "{payload}");
    assert_eq!(payload["participant_id"], convener_id.as_str(), "{payload}");
    assert_eq!(payload["response"], "accepted", "{payload}");

    // position → one `meeting_position.recorded`.
    let position = meetings::position(
        &f,
        &meeting_id,
        &item_id,
        "app_user",
        f.seeded.user_id,
        "approve",
        "web",
    )
    .await;
    let position_id = meetings::id_of(&position);
    let events = meeting_events(&f.pg, f.seeded.tenant_id, meeting_uuid).await;
    assert_eq!(
        events.len(),
        6,
        "position appends exactly one event: {events:?}"
    );
    let (event_type, event_topic, aggregate_type, aggregate_id, payload) = &events[5];
    assert_eq!(event_type, "meeting_position.recorded", "{events:?}");
    assert_eq!(event_topic, &topic, "{events:?}");
    assert_eq!(aggregate_type, "meeting", "{events:?}");
    assert_eq!(aggregate_id, &meeting_uuid, "{events:?}");
    assert_eq!(payload["meeting_id"], id, "{payload}");
    assert_eq!(payload["position_id"], position_id.as_str(), "{payload}");
    assert_eq!(payload["agenda_item_id"], item_id.as_str(), "{payload}");
    assert_eq!(payload["participant_kind"], "app_user", "{payload}");
    assert_eq!(payload["participant_id"], convener_id.as_str(), "{payload}");
    assert_eq!(payload["stance"], "approve", "{payload}");
    assert_eq!(payload["surface"], "web", "{payload}");

    let kinds: Vec<&str> = events.iter().map(|row| row.0.as_str()).collect();
    assert_eq!(
        kinds,
        [
            "meeting.scheduled",
            "meeting.opened",
            "meeting_item.added",
            "meeting.invited",
            "meeting.responded",
            "meeting_position.recorded",
        ],
        "one event per mutation, in call order"
    );
    assert!(
        events.iter().all(|row| row.1 == topic),
        "every meeting event rides the meeting:{{id}} topic"
    );
}

/// An active procedure-executor job binding with a fresh job row and a unique `job_key`.
///
/// `meetings::job_binding` keys its `job_catalogue` row on `&Uuid::now_v7().simple()[..8]` — the
/// top 32 bits of the 48-bit millisecond timestamp, which stays constant for ~65 s — so a second
/// binding in the same test violates `job_catalogue UNIQUE (tenant_id, job_key)`. This helper
/// keeps the whole simple UUID so every binding in one test is distinct.
async fn job_binding(pg: &support::Pg, tenant_id: Uuid) -> Uuid {
    let industry: Uuid = sqlx::query_scalar(
        "INSERT INTO industry (tenant_id, key, name) VALUES ($1, $2, $3)
         ON CONFLICT (tenant_id, key) DO UPDATE SET name = excluded.name RETURNING id",
    )
    .bind(tenant_id)
    .bind(format!("ind-{}", Uuid::now_v7().simple()))
    .bind("Industry")
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert industry");
    let process: Uuid = sqlx::query_scalar(
        "INSERT INTO process (tenant_id, key, title) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(tenant_id)
    .bind(format!("p-{}", Uuid::now_v7().simple()))
    .bind("Procedure")
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert process");
    let job: Uuid = sqlx::query_scalar(
        "INSERT INTO job_catalogue (tenant_id, job_key, industry_id, family, title, status, definition)
         VALUES ($1, $2, $3, 'delivery', 'Reviewer', 'active', '{}'::jsonb) RETURNING id",
    )
    .bind(tenant_id)
    .bind(format!("job_{}", Uuid::now_v7().simple()))
    .bind(industry)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert job");
    let release_hash = "b".repeat(64);
    let release: Uuid = sqlx::query_scalar(
        "INSERT INTO job_release (tenant_id, job_id, release_hash, release_snapshot)
         VALUES ($1, $2, $3, '{}'::jsonb) RETURNING id",
    )
    .bind(tenant_id)
    .bind(job)
    .bind(&release_hash)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert release");
    sqlx::query_scalar(
        "INSERT INTO job_binding (tenant_id, job_id, release_id, release_hash, release_snapshot,
             process_id, executor_kind, status, meta)
         VALUES ($1, $2, $3, $4, '{}'::jsonb, $5, 'procedure', 'active', '{}'::jsonb)
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(job)
    .bind(release)
    .bind(&release_hash)
    .bind(process)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert binding")
}

/// One active agent principal (an `app_user` of kind `agent`) with its capability and
/// capability-agent row. No binding or position is created.
struct AgentPrincipal {
    principal: Uuid,
    capability_agent: Uuid,
}

async fn agent_principal(f: &meetings::Fixture) -> AgentPrincipal {
    let capability: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label) VALUES ($1, $2, 'Definition')
         RETURNING id",
    )
    .bind(f.seeded.tenant_id)
    .bind(format!("seat_{}", Uuid::now_v7().simple()))
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("capability");
    let key = format!("seat_{}", Uuid::now_v7().simple());
    let agent: Uuid = sqlx::query_scalar(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, status, model_ref, prompt_ref, params,
              allowed_actions, max_iterations, timeout_secs)
         VALUES ($1, $2, $3, 'tool_agent', 'active', 'agent-model', 'copilot_system@1',
                 '{}'::jsonb, '{}'::text[], 12, 300)
         RETURNING id",
    )
    .bind(f.seeded.tenant_id)
    .bind(capability)
    .bind(&key)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("capability agent");
    let mut tx = conveyor_store::begin_scoped(&f.pg.runtime, f.seeded.tenant)
        .await
        .expect("scope the agent principal");
    let principal =
        conveyor_store::identity::ensure_agent_principal_tx(&mut tx, f.seeded.tenant, &key)
            .await
            .expect("mint the agent principal");
    tx.commit().await.expect("commit the agent principal");
    sqlx::query(
        "INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'member')
         ON CONFLICT (tenant_id, user_id) DO NOTHING",
    )
    .bind(f.seeded.tenant_id)
    .bind(principal)
    .execute(&f.pg.super_pool)
    .await
    .expect("agent membership");
    AgentPrincipal {
        principal,
        capability_agent: agent,
    }
}

/// One agent principal with a seat: its minted `app_user`, a capability agent, an active job
/// binding whose capability agent is that agent, and an open seat holding the binding.
struct AgentSeat {
    agent_principal: Uuid,
    binding: Uuid,
}

async fn agent_seat(f: &meetings::Fixture) -> AgentSeat {
    let agent = agent_principal(f).await;
    let binding = job_binding(&f.pg, f.seeded.tenant_id).await;
    sqlx::query(
        "UPDATE job_binding
            SET capability_agent_id = $1, executor_kind = 'internal_agent'
          WHERE tenant_id = $2 AND id = $3",
    )
    .bind(agent.capability_agent)
    .bind(f.seeded.tenant_id)
    .bind(binding)
    .execute(&f.pg.super_pool)
    .await
    .expect("bind the agent to the binding");
    sqlx::query(
        "INSERT INTO position (tenant_id, chain, scope_kind, holder_user_id, binding_id, title)
         VALUES ($1, 'change', 'tenant', $2, $3, 'Expert seat')",
    )
    .bind(f.seeded.tenant_id)
    .bind(f.seeded.user_id)
    .bind(binding)
    .execute(&f.pg.super_pool)
    .await
    .expect("the agent's seat");
    AgentSeat {
        agent_principal: agent.principal,
        binding,
    }
}

/// A direct engine invocation acting as an agent principal (`actor_kind = "agent"`,
/// `Authority::Internal`), exactly as a seat turn runs its tools.
fn agent_request(actor: Uuid, action: &str, input: Value) -> conveyor_actions::InvokeRequest {
    conveyor_actions::InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "agent".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Internal,
        request_id: Some(format!("rid-{action}")),
        trace_id: None,
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None,
    }
}

async fn call_as_agent(
    f: &meetings::Fixture,
    actor: Uuid,
    action: &str,
    input: Value,
) -> Result<Value, conveyor_actions::ActionError> {
    let outcome = conveyor_actions::invoke(
        &f.pg.runtime,
        conveyor_actions::registry(),
        f.seeded.tenant,
        agent_request(actor, action, input),
    )
    .await?;
    assert!(
        matches!(outcome.status, 200 | 201),
        "{action}: status {} — {}",
        outcome.status,
        outcome.body
    );
    Ok(outcome.body["output"].clone())
}

/// A direct engine invocation acting as a human principal (`actor_kind = "user"`).
fn human_request(actor: Uuid, action: &str, input: Value) -> conveyor_actions::InvokeRequest {
    conveyor_actions::InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Internal,
        request_id: Some(format!("rid-human-{action}")),
        trace_id: None,
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None,
    }
}

async fn call_as_human(
    f: &meetings::Fixture,
    actor: Uuid,
    action: &str,
    input: Value,
) -> Result<Value, conveyor_actions::ActionError> {
    let outcome = conveyor_actions::invoke(
        &f.pg.runtime,
        conveyor_actions::registry(),
        f.seeded.tenant,
        human_request(actor, action, input),
    )
    .await?;
    assert!(
        matches!(outcome.status, 200 | 201),
        "{action}: status {} — {}",
        outcome.status,
        outcome.body
    );
    Ok(outcome.body["output"].clone())
}

#[tokio::test(flavor = "multi_thread")]
async fn an_agent_seat_records_only_its_own_position_and_response() {
    let f = meetings::fixture().await;
    let seat = agent_seat(&f).await;
    let meeting = meetings::schedule(&f, "board", Some(meetings::policy()), None).await;
    let meeting_id = meetings::id_of(&meeting);
    meetings::open(&f, &meeting_id).await;
    let item = meetings::register_item(&f.pg, f.seeded.tenant_id, &f.project_id, "risk").await;
    let item_out = meetings::agenda_add(&f, &meeting_id, "register_item", item, json!([])).await;
    let item_id = meetings::id_of(&item_out);

    // The meeting invites the agent's seat (its job binding) and, separately, a human attendee.
    meetings::invite(&f, &meeting_id, "job_binding", seat.binding, "member", None).await;
    meetings::invite(
        &f,
        &meeting_id,
        "app_user",
        seat.agent_principal,
        "member",
        None,
    )
    .await;
    let bob = meetings::member(&f.pg, f.seeded.tenant_id, "dev:bob").await;
    meetings::invite(&f, &meeting_id, "app_user", bob, "member", None).await;
    let binding_str = seat.binding.to_string();
    let agent_str = seat.agent_principal.to_string();

    // The agent answers for its own binding and its own principal.
    let own_response = call_as_agent(
        &f,
        seat.agent_principal,
        "meetings.respond",
        json!({
            "meeting_id": meeting_id,
            "participant_kind": "job_binding",
            "participant_id": seat.binding,
            "response": "accepted",
        }),
    )
    .await
    .expect("the agent answers for its own binding");
    assert_eq!(own_response["participant_id"], binding_str.as_str());
    assert_eq!(own_response["response_state"], "accepted");

    let own_principal = call_as_agent(
        &f,
        seat.agent_principal,
        "meetings.respond",
        json!({
            "meeting_id": meeting_id,
            "participant_kind": "app_user",
            "participant_id": seat.agent_principal,
            "response": "accepted",
        }),
    )
    .await
    .expect("the agent answers for its own principal");
    assert_eq!(own_principal["participant_id"], agent_str.as_str());

    // It records its own position.
    let own_position = call_as_agent(
        &f,
        seat.agent_principal,
        "meetings.position",
        json!({
            "meeting_id": meeting_id,
            "agenda_item_id": item_id,
            "participant_kind": "job_binding",
            "participant_id": seat.binding,
            "stance": "approve",
            "surface": "mcp",
        }),
    )
    .await
    .expect("the agent records its own position");
    assert_eq!(own_position["participant_id"], binding_str.as_str());

    // It cannot answer for, or record a position for, another attendee.
    let refused_response = call_as_agent(
        &f,
        seat.agent_principal,
        "meetings.respond",
        json!({
            "meeting_id": meeting_id,
            "participant_kind": "app_user",
            "participant_id": bob,
            "response": "declined",
        }),
    )
    .await
    .expect_err("an agent seat cannot answer for another attendee");
    assert_eq!(refused_response.status, 403, "{refused_response:?}");
    assert_eq!(refused_response.code, "not_seat_holder");

    let refused_position = call_as_agent(
        &f,
        seat.agent_principal,
        "meetings.position",
        json!({
            "meeting_id": meeting_id,
            "agenda_item_id": item_id,
            "participant_kind": "app_user",
            "participant_id": bob,
            "stance": "reject",
            "surface": "mcp",
        }),
    )
    .await
    .expect_err("an agent seat cannot record another attendee's position");
    assert_eq!(refused_position.status, 403, "{refused_position:?}");
    assert_eq!(refused_position.code, "not_seat_holder");

    // Nor for another job binding, even one invited to the same meeting.
    let other_binding = job_binding(&f.pg, f.seeded.tenant_id).await;
    meetings::invite(
        &f,
        &meeting_id,
        "job_binding",
        other_binding,
        "observer",
        None,
    )
    .await;
    let refused_other_binding = call_as_agent(
        &f,
        seat.agent_principal,
        "meetings.position",
        json!({
            "meeting_id": meeting_id,
            "agenda_item_id": item_id,
            "participant_kind": "job_binding",
            "participant_id": other_binding,
            "stance": "approve",
            "surface": "mcp",
        }),
    )
    .await
    .expect_err("an agent seat cannot record a position for another binding");
    assert_eq!(
        refused_other_binding.status, 403,
        "{refused_other_binding:?}"
    );
    assert_eq!(refused_other_binding.code, "not_seat_holder");

    // Only the seat's own position was written, and only one position event exists.
    let meeting_uuid: Uuid = meeting_id.parse().expect("meeting uuid");
    let positions: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM meeting_position
          WHERE tenant_id = $1 AND meeting_id = $2 AND superseded_at IS NULL",
    )
    .bind(f.seeded.tenant_id)
    .bind(meeting_uuid)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("count live positions");
    assert_eq!(positions, 1, "only the seat's own position was recorded");
    let position_events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event
          WHERE tenant_id = $1 AND aggregate_id = $2 AND type = 'meeting_position.recorded'",
    )
    .bind(f.seeded.tenant_id)
    .bind(meeting_uuid)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("count position events");
    assert_eq!(
        position_events,
        1,
        "the refused calls appended no event: {:?}",
        meeting_events(&f.pg, f.seeded.tenant_id, meeting_uuid).await
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn an_agent_position_holder_owns_that_binding_and_no_other_seat() {
    let f = meetings::fixture().await;
    let tenant = f.seeded.tenant_id;
    let agent = agent_principal(&f).await;

    // An active procedure binding (no capability agent), so only the position-holder branch of
    // `holds_participant_tx` can authorize it.
    let held_binding = job_binding(&f.pg, tenant).await;
    sqlx::query(
        "INSERT INTO position
             (tenant_id, chain, scope_kind, holder_user_id, binding_id, title, status)
         VALUES ($1, 'change', 'tenant', $2, $3, 'Held position', 'open')",
    )
    .bind(tenant)
    .bind(agent.principal)
    .bind(held_binding)
    .execute(&f.pg.super_pool)
    .await
    .expect("the agent's held position");

    let meeting = meetings::schedule(&f, "board", Some(meetings::policy()), None).await;
    let meeting_id = meetings::id_of(&meeting);
    meetings::open(&f, &meeting_id).await;
    let item = meetings::register_item(&f.pg, tenant, &f.project_id, "risk").await;
    let item_out = meetings::agenda_add(&f, &meeting_id, "register_item", item, json!([])).await;
    let item_id = meetings::id_of(&item_out);

    meetings::invite(&f, &meeting_id, "job_binding", held_binding, "member", None).await;
    let held_str = held_binding.to_string();

    // Allowed: the agent holds the position the binding is pinned on (open position).
    let response = call_as_agent(
        &f,
        agent.principal,
        "meetings.respond",
        json!({
            "meeting_id": meeting_id,
            "participant_kind": "job_binding",
            "participant_id": held_binding,
            "response": "accepted",
        }),
    )
    .await
    .expect("the agent answers for the binding its held position is pinned on");
    assert_eq!(response["participant_id"], held_str.as_str());
    assert_eq!(response["response_state"], "accepted");

    let position = call_as_agent(
        &f,
        agent.principal,
        "meetings.position",
        json!({
            "meeting_id": meeting_id,
            "agenda_item_id": item_id,
            "participant_kind": "job_binding",
            "participant_id": held_binding,
            "stance": "approve",
            "surface": "mcp",
        }),
    )
    .await
    .expect("the agent records a position for the binding its held position is pinned on");
    assert_eq!(position["participant_id"], held_str.as_str());
    assert_eq!(position["stance"], "approve");

    // Refused: an open position on another binding is held by someone else.
    let other_binding = job_binding(&f.pg, tenant).await;
    sqlx::query(
        "INSERT INTO position
             (tenant_id, chain, scope_kind, holder_user_id, binding_id, title, status)
         VALUES ($1, 'line', 'tenant', $2, $3, 'Someone else position', 'open')",
    )
    .bind(tenant)
    .bind(f.seeded.user_id)
    .bind(other_binding)
    .execute(&f.pg.super_pool)
    .await
    .expect("another holder's position");
    meetings::invite(
        &f,
        &meeting_id,
        "job_binding",
        other_binding,
        "observer",
        None,
    )
    .await;

    let refused_response = call_as_agent(
        &f,
        agent.principal,
        "meetings.respond",
        json!({
            "meeting_id": meeting_id,
            "participant_kind": "job_binding",
            "participant_id": other_binding,
            "response": "declined",
        }),
    )
    .await
    .expect_err("an agent seat cannot answer for a binding held by someone else");
    assert_eq!(refused_response.status, 403, "{refused_response:?}");
    assert_eq!(refused_response.code, "not_seat_holder");

    let refused_position = call_as_agent(
        &f,
        agent.principal,
        "meetings.position",
        json!({
            "meeting_id": meeting_id,
            "agenda_item_id": item_id,
            "participant_kind": "job_binding",
            "participant_id": other_binding,
            "stance": "reject",
            "surface": "mcp",
        }),
    )
    .await
    .expect_err("an agent seat cannot record a position for a binding held by someone else");
    assert_eq!(refused_position.status, 403, "{refused_position:?}");
    assert_eq!(refused_position.code, "not_seat_holder");

    // Refused: a closed position held by the agent is not an owned seat either.
    let department = meetings::department(&f.pg, tenant, "Closed seats").await;
    let closed_binding = job_binding(&f.pg, tenant).await;
    sqlx::query(
        "INSERT INTO position
             (tenant_id, chain, scope_kind, department_id, holder_user_id, binding_id, title,
              status)
         VALUES ($1, 'change', 'department', $2, $3, $4, 'Closed position', 'closed')",
    )
    .bind(tenant)
    .bind(department)
    .bind(agent.principal)
    .bind(closed_binding)
    .execute(&f.pg.super_pool)
    .await
    .expect("the agent's closed position");
    meetings::invite(
        &f,
        &meeting_id,
        "job_binding",
        closed_binding,
        "observer",
        None,
    )
    .await;

    let refused_closed = call_as_agent(
        &f,
        agent.principal,
        "meetings.position",
        json!({
            "meeting_id": meeting_id,
            "agenda_item_id": item_id,
            "participant_kind": "job_binding",
            "participant_id": closed_binding,
            "stance": "approve",
            "surface": "mcp",
        }),
    )
    .await
    .expect_err("a closed position does not make the binding an owned seat");
    assert_eq!(refused_closed.status, 403, "{refused_closed:?}");
    assert_eq!(refused_closed.code, "not_seat_holder");

    // Only the held seat's position was written; no refused call appended an event.
    let meeting_uuid: Uuid = meeting_id.parse().expect("meeting uuid");
    let positions: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM meeting_position
          WHERE tenant_id = $1 AND meeting_id = $2 AND superseded_at IS NULL",
    )
    .bind(tenant)
    .bind(meeting_uuid)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("count live positions");
    assert_eq!(positions, 1, "only the held seat's position was recorded");
    let position_events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event
          WHERE tenant_id = $1 AND aggregate_id = $2 AND type = 'meeting_position.recorded'",
    )
    .bind(tenant)
    .bind(meeting_uuid)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("count position events");
    assert_eq!(
        position_events,
        1,
        "the refused calls appended no event: {:?}",
        meeting_events(&f.pg, tenant, meeting_uuid).await
    );
}

/// @verify=MEETSEAT.1 — a human cannot record another person's attendance response.
#[tokio::test(flavor = "multi_thread")]
async fn a_human_cannot_record_another_participants_attendance_response() {
    let f = meetings::fixture().await;
    let bob = meetings::member(&f.pg, f.seeded.tenant_id, "dev:bob").await;
    let meeting = meetings::schedule(&f, "board", Some(meetings::policy()), None).await;
    let meeting_id = meetings::id_of(&meeting);
    meetings::open(&f, &meeting_id).await;
    meetings::invite(&f, &meeting_id, "app_user", bob, "member", None).await;

    let refused = call_as_human(
        &f,
        f.seeded.user_id,
        "meetings.respond",
        json!({
            "meeting_id": meeting_id,
            "participant_kind": "app_user",
            "participant_id": bob,
            "response": "declined",
        }),
    )
    .await
    .expect_err("a human cannot answer for another participant");
    assert_eq!(refused.status, 403, "{refused:?}");
    assert_eq!(refused.code, "not_seat_holder");

    let state: String = sqlx::query_scalar(
        "SELECT response_state FROM meeting_attendance
          WHERE tenant_id = $1 AND meeting_id = $2 AND participant_kind = 'app_user'
            AND participant_id = $3",
    )
    .bind(f.seeded.tenant_id)
    .bind(Uuid::parse_str(&meeting_id).expect("meeting uuid"))
    .bind(bob)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("B's attendance row");
    assert_eq!(state, "none", "B's attendance response is unchanged");
}

/// @verify=MEETSEAT.2 — a human cannot cast another participant's position, and the close does
/// not count the refused attempt.
#[tokio::test(flavor = "multi_thread")]
async fn a_human_cannot_cast_another_participants_position() {
    let f = meetings::fixture().await;
    let bob = meetings::member(&f.pg, f.seeded.tenant_id, "dev:bob").await;
    let meeting = meetings::schedule(&f, "board", Some(meetings::policy()), None).await;
    let meeting_id = meetings::id_of(&meeting);
    meetings::open(&f, &meeting_id).await;
    let approval = meetings::approval(&f.pg, f.seeded.tenant_id, json!([])).await;
    let item = meetings::agenda_add(&f, &meeting_id, "approval", approval, json!([])).await;
    let item_id = meetings::id_of(&item);
    meetings::invite(&f, &meeting_id, "app_user", bob, "member", None).await;
    meetings::respond(&f, &meeting_id, "app_user", bob, "accepted").await;

    let refused = call_as_human(
        &f,
        f.seeded.user_id,
        "meetings.position",
        json!({
            "meeting_id": meeting_id,
            "agenda_item_id": item_id,
            "participant_kind": "app_user",
            "participant_id": bob,
            "stance": "approve",
            "surface": "web",
        }),
    )
    .await
    .expect_err("a human cannot cast another participant's position");
    assert_eq!(refused.status, 403, "{refused:?}");
    assert_eq!(refused.code, "not_seat_holder");

    let positions: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM meeting_position
          WHERE tenant_id = $1 AND agenda_item_id = $2 AND participant_id = $3",
    )
    .bind(f.seeded.tenant_id)
    .bind(Uuid::parse_str(&item_id).expect("item uuid"))
    .bind(bob)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("count positions for B");
    assert_eq!(positions, 0, "no position is recorded for B");

    let closed = call_as_human(
        &f,
        f.seeded.user_id,
        "meetings.close_item",
        json!({"meeting_id": meeting_id, "agenda_item_id": item_id}),
    )
    .await
    .expect("closing an item with no positions defers it");
    assert_eq!(closed["item"]["outcome"], "deferred", "{closed}");
    assert_eq!(closed["item"]["defer_reason"], "no_positions", "{closed}");
    assert_eq!(closed["counted_positions"], 0, "{closed}");
    let decisions: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval_decision WHERE tenant_id = $1 AND approval_id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(approval)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("count approval decisions");
    assert_eq!(decisions, 0, "the close counts no refused attempt");
    let status: String =
        sqlx::query_scalar("SELECT status FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(f.seeded.tenant_id)
            .bind(approval)
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("approval status");
    assert_eq!(status, "pending", "the linked approval is untouched");
}

/// @verify=MEETSEAT.3 — a human who does not hold a job_binding seat cannot act for it; its
/// holder can.
#[tokio::test(flavor = "multi_thread")]
async fn a_human_cannot_claim_an_unheld_job_binding_seat() {
    let f = meetings::fixture().await;
    let meeting = meetings::schedule(&f, "board", Some(meetings::policy()), None).await;
    let meeting_id = meetings::id_of(&meeting);
    meetings::open(&f, &meeting_id).await;
    let approval = meetings::approval(&f.pg, f.seeded.tenant_id, json!([])).await;
    let item = meetings::agenda_add(&f, &meeting_id, "approval", approval, json!([])).await;
    let item_id = meetings::id_of(&item);
    let binding = job_binding(&f.pg, f.seeded.tenant_id).await;
    meetings::invite(&f, &meeting_id, "job_binding", binding, "member", None).await;

    let refused = call_as_human(
        &f,
        f.seeded.user_id,
        "meetings.position",
        json!({
            "meeting_id": meeting_id,
            "agenda_item_id": item_id,
            "participant_kind": "job_binding",
            "participant_id": binding,
            "stance": "approve",
            "surface": "web",
        }),
    )
    .await
    .expect_err("a human cannot vote for a job binding they do not hold");
    assert_eq!(refused.status, 403, "{refused:?}");
    assert_eq!(refused.code, "not_seat_holder");

    let refused_response = call_as_human(
        &f,
        f.seeded.user_id,
        "meetings.respond",
        json!({
            "meeting_id": meeting_id,
            "participant_kind": "job_binding",
            "participant_id": binding,
            "response": "accepted",
        }),
    )
    .await
    .expect_err("a human cannot answer for a job binding they do not hold");
    assert_eq!(refused_response.status, 403, "{refused_response:?}");
    assert_eq!(refused_response.code, "not_seat_holder");

    // The holder of the seat pinned on the binding may act for it.
    sqlx::query(
        "INSERT INTO position (tenant_id, chain, scope_kind, holder_user_id, binding_id, title)
         VALUES ($1, 'change', 'tenant', $2, $3, 'Job seat holder')",
    )
    .bind(f.seeded.tenant_id)
    .bind(f.seeded.user_id)
    .bind(binding)
    .execute(&f.pg.super_pool)
    .await
    .expect("the binding's holder position");
    let allowed = call_as_human(
        &f,
        f.seeded.user_id,
        "meetings.respond",
        json!({
            "meeting_id": meeting_id,
            "participant_kind": "job_binding",
            "participant_id": binding,
            "response": "accepted",
        }),
    )
    .await
    .expect("the holder answers for the binding");
    assert_eq!(allowed["participant_id"], binding.to_string(), "{allowed}");
    assert_eq!(allowed["response_state"], "accepted", "{allowed}");
}

/// @verify=MEETSEAT.4 — a participant records their own response and position, and the close
/// counts their position.
#[tokio::test(flavor = "multi_thread")]
async fn a_participant_records_their_own_response_and_position() {
    let f = meetings::fixture().await;
    let bob = meetings::member(&f.pg, f.seeded.tenant_id, "dev:bob").await;
    let meeting = meetings::schedule(&f, "board", Some(meetings::policy()), None).await;
    let meeting_id = meetings::id_of(&meeting);
    meetings::open(&f, &meeting_id).await;
    let approval = meetings::approval(&f.pg, f.seeded.tenant_id, json!([])).await;
    let item = meetings::agenda_add(&f, &meeting_id, "approval", approval, json!([])).await;
    let item_id = meetings::id_of(&item);
    meetings::invite(&f, &meeting_id, "app_user", bob, "member", None).await;

    let response = call_as_human(
        &f,
        bob,
        "meetings.respond",
        json!({
            "meeting_id": meeting_id,
            "participant_kind": "app_user",
            "participant_id": bob,
            "response": "accepted",
        }),
    )
    .await
    .expect("a participant answers for their own seat");
    assert_eq!(response["response_state"], "accepted", "{response}");

    let position = call_as_human(
        &f,
        bob,
        "meetings.position",
        json!({
            "meeting_id": meeting_id,
            "agenda_item_id": item_id,
            "participant_kind": "app_user",
            "participant_id": bob,
            "stance": "approve",
            "surface": "web",
        }),
    )
    .await
    .expect("a participant records their own position");
    assert_eq!(position["stance"], "approve", "{position}");

    let closed = call_as_human(
        &f,
        bob,
        "meetings.close_item",
        json!({"meeting_id": meeting_id, "agenda_item_id": item_id}),
    )
    .await
    .expect("the item closes on the participant's own position");
    assert_eq!(closed["item"]["outcome"], "decision", "{closed}");
    assert_eq!(closed["counted_positions"], 1, "{closed}");
    assert_eq!(closed["decisions_written"], 1, "{closed}");
    assert_eq!(closed["approval_status"], "approved", "{closed}");
}

/// A recorded delegate (`delegated_from` on the delegate's attendance row) may act for the
/// participant who delegated to them, and for no other seat. On an approval a person votes for
/// themselves (conveyor#4616), so this item is a risk.
#[tokio::test(flavor = "multi_thread")]
async fn a_recorded_delegate_can_answer_for_the_delegator() {
    let f = meetings::fixture().await;
    let bob = meetings::member(&f.pg, f.seeded.tenant_id, "dev:bob").await;
    let carol = meetings::member(&f.pg, f.seeded.tenant_id, "dev:carol").await;
    let meeting = meetings::schedule(&f, "board", Some(meetings::policy()), None).await;
    let meeting_id = meetings::id_of(&meeting);
    meetings::open(&f, &meeting_id).await;
    let risk = meetings::register_item(&f.pg, f.seeded.tenant_id, &f.project_id, "risk").await;
    let item = meetings::agenda_add(&f, &meeting_id, "register_item", risk, json!([])).await;
    let item_id = meetings::id_of(&item);

    // Alice (the chair) invites bob as her recorded delegate, and carol as an ordinary seat.
    let alice_attendance =
        meetings::invite(&f, &meeting_id, "app_user", f.seeded.user_id, "chair", None).await;
    let from = Uuid::parse_str(&meetings::id_of(&alice_attendance)).expect("attendance uuid");
    let (status, out) = meetings::call(
        &f.running,
        "meetings.invite",
        json!({
            "meeting_id": meeting_id,
            "participant_kind": "app_user",
            "participant_id": bob,
            "seat": "delegate",
            "delegated_from": from,
        }),
        None,
    )
    .await;
    assert_eq!(status, 201, "invite the delegate: {out}");
    meetings::invite(&f, &meeting_id, "app_user", carol, "member", None).await;

    // Bob records the chair's response and position as her recorded delegate.
    let response = call_as_human(
        &f,
        bob,
        "meetings.respond",
        json!({
            "meeting_id": meeting_id,
            "participant_kind": "app_user",
            "participant_id": f.seeded.user_id,
            "response": "accepted",
        }),
    )
    .await
    .expect("a recorded delegate answers for the delegator");
    assert_eq!(
        response["participant_id"],
        f.seeded.user_id.to_string(),
        "{response}"
    );
    let position = call_as_human(
        &f,
        bob,
        "meetings.position",
        json!({
            "meeting_id": meeting_id,
            "agenda_item_id": item_id,
            "participant_kind": "app_user",
            "participant_id": f.seeded.user_id,
            "stance": "approve",
            "surface": "web",
        }),
    )
    .await
    .expect("a recorded delegate records the delegator's position");
    assert_eq!(
        position["participant_id"],
        f.seeded.user_id.to_string(),
        "{position}"
    );

    // The delegate link is to the chair alone: carol's seat is not bob's to answer for.
    let refused = call_as_human(
        &f,
        bob,
        "meetings.respond",
        json!({
            "meeting_id": meeting_id,
            "participant_kind": "app_user",
            "participant_id": carol,
            "response": "declined",
        }),
    )
    .await
    .expect_err("a delegate cannot answer for another seat");
    assert_eq!(refused.status, 403, "{refused:?}");
    assert_eq!(refused.code, "not_seat_holder");
}

/// The old impersonation path is closed: a human caller records only their own seat.
#[tokio::test(flavor = "multi_thread")]
async fn a_human_caller_records_only_their_own_seat() {
    let f = meetings::fixture().await;
    let bob = meetings::member(&f.pg, f.seeded.tenant_id, "dev:bob").await;
    let meeting = meetings::schedule(&f, "board", Some(meetings::policy()), None).await;
    let meeting_id = meetings::id_of(&meeting);
    meetings::open(&f, &meeting_id).await;
    let item = meetings::register_item(&f.pg, f.seeded.tenant_id, &f.project_id, "risk").await;
    let item_out = meetings::agenda_add(&f, &meeting_id, "register_item", item, json!([])).await;
    let item_id = meetings::id_of(&item_out);
    meetings::invite(&f, &meeting_id, "app_user", bob, "member", None).await;

    // Alice cannot answer or vote for bob.
    let refused_response = call_as_human(
        &f,
        f.seeded.user_id,
        "meetings.respond",
        json!({
            "meeting_id": meeting_id,
            "participant_kind": "app_user",
            "participant_id": bob,
            "response": "accepted",
        }),
    )
    .await
    .expect_err("a human cannot answer for another attendee");
    assert_eq!(refused_response.status, 403, "{refused_response:?}");
    assert_eq!(refused_response.code, "not_seat_holder");
    let refused_position = call_as_human(
        &f,
        f.seeded.user_id,
        "meetings.position",
        json!({
            "meeting_id": meeting_id,
            "agenda_item_id": item_id,
            "participant_kind": "app_user",
            "participant_id": bob,
            "stance": "approve",
            "surface": "web",
        }),
    )
    .await
    .expect_err("a human cannot vote for another attendee");
    assert_eq!(refused_position.status, 403, "{refused_position:?}");
    assert_eq!(refused_position.code, "not_seat_holder");

    // Alice still answers and votes for her own seat.
    meetings::invite(
        &f,
        &meeting_id,
        "app_user",
        f.seeded.user_id,
        "member",
        None,
    )
    .await;
    let response =
        meetings::respond(&f, &meeting_id, "app_user", f.seeded.user_id, "accepted").await;
    assert_eq!(response["response_state"], "accepted", "{response}");
    let position = meetings::position(
        &f,
        &meeting_id,
        &item_id,
        "app_user",
        f.seeded.user_id,
        "approve",
        "web",
    )
    .await;
    assert_eq!(position["participant_id"], f.seeded.user_id.to_string());
}

#[test]
fn meeting_event_kinds_and_topics_satisfy_the_outbox_and_topic_scope_grammar() {
    for kind in [
        "meeting.scheduled",
        "meeting.opened",
        "meeting.invited",
        "meeting.responded",
        "meeting_item.added",
        "meeting_position.recorded",
    ] {
        assert!(conveyor_store::outbox::valid_event_type(kind), "{kind}");
    }
    let meeting_id = Uuid::now_v7();
    let topic = format!("meeting:{meeting_id}");
    assert!(conveyor_store::outbox::valid_topic(&topic), "{topic}");
    // `crates/api/src/routes/events.rs::topic_scope` maps the `meeting` aggregate to
    // `Scope::ProjectsRead`, so every meeting event topic is gated on projects:read.
    assert_eq!(topic.split(':').next(), Some("meeting"));
}
