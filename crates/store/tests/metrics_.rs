#![forbid(unsafe_code)]
//! T11 store: the `metrics.usage` aggregate separates the synthetic `other` caller from projects
//! and counts one tenant's rows only.

use crate::support;

use chrono::{Duration, Utc};
use conveyor_domain::TenantId;
use conveyor_domain::inference::{CacheStatus, Usage};
use conveyor_store::inference::NewInferenceCall;
use conveyor_store::metrics::{self, MeteringLevel};
use conveyor_store::{begin_scoped, inference};
use uuid::Uuid;

async fn tenant(db: &support::TestDb, slug: &str) -> TenantId {
    let id: Uuid =
        sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ($1, $1) RETURNING id")
            .bind(slug)
            .fetch_one(&db.super_pool)
            .await
            .expect("seed tenant");
    TenantId::from_uuid(id).expect("non-nil")
}

fn call<'a>(model: &'a str, caller_kind: &'a str) -> NewInferenceCall<'a> {
    let usage = Usage {
        prompt_tokens: 10,
        total_tokens: 10,
        ..Usage::default()
    };
    NewInferenceCall {
        action_invocation_id: None,
        trace_id: None,
        correlation_id: None,
        caller_kind,
        run_id: None,
        run_step_id: None,
        conversation_turn_id: None,
        eval_run_id: None,
        prompt_ref: None,
        prompt_version: None,
        prompt_sha256: None,
        call_role: None,
        model,
        served_model: None,
        usage: Some(usage),
        cache_status: CacheStatus::of(Some(&usage)).as_str(),
        usage_unit: None,
        usage_units: None,
        latency_ms: 1,
        outcome: "ok",
    }
}

#[tokio::test]
async fn an_other_caller_is_unattributed_even_with_a_run() {
    let db = support::TestDb::fresh().await;
    let tenant = tenant(&db, "t11-other-unattributed").await;

    // Two projects with a run each: the synthetic caller's run points at a real project, and a
    // real caller's run gives the aggregate a project key to keep separate from it.
    let mut projects = Vec::new();
    for key in ["synthetic", "attributed"] {
        let project: Uuid = sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, $2) RETURNING id",
        )
        .bind(tenant.as_uuid())
        .bind(key)
        .fetch_one(&db.super_pool)
        .await
        .expect("seed project");
        let run: Uuid = sqlx::query_scalar(
            "INSERT INTO run (tenant_id, project_id, status) VALUES ($1, $2, 'queued') RETURNING id",
        )
        .bind(tenant.as_uuid())
        .bind(project)
        .fetch_one(&db.super_pool)
        .await
        .expect("seed run");
        projects.push((project, run));
    }

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let mut synthetic = call("local-llm", "other");
    synthetic.run_id = Some(projects[0].1);
    inference::insert_call_tx(&mut tx, tenant, &synthetic)
        .await
        .expect("insert synthetic call");
    let mut attributed = call("local-llm", "agent_run");
    attributed.run_id = Some(projects[1].1);
    inference::insert_call_tx(&mut tx, tenant, &attributed)
        .await
        .expect("insert attributed call");
    tx.commit().await.expect("commit");

    let now = Utc::now();
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let rows = metrics::usage_by_level_tx(
        &mut tx,
        tenant,
        MeteringLevel::Project,
        now - Duration::hours(1),
        now + Duration::hours(1),
        None,
    )
    .await
    .expect("metrics usage");

    let unattributed = rows
        .iter()
        .find(|row| row.key == "unattributed")
        .expect("the synthetic caller has its own explicit bucket");
    assert_eq!(unattributed.calls, 1);
    let attributed_project = projects[1].0.to_string();
    let attributed_row = rows
        .iter()
        .find(|row| row.key == attributed_project)
        .expect("the real caller's project bucket");
    assert_eq!(attributed_row.calls, 1);
    assert!(
        rows.iter().all(|row| row.key != projects[0].0.to_string()),
        "the synthetic caller's run must not charge its project: {rows:?}"
    );
    tx.commit().await.expect("commit");
}

/// One project with a run, `calls` model calls and `calls` tool calls in it.
async fn metered_run(db: &support::TestDb, tenant: TenantId, calls: usize) -> (Uuid, Uuid) {
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, 'metered', 'Metered') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("seed project");
    let run: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status) VALUES ($1, $2, 'queued') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(project)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed run");
    let tool: Uuid = sqlx::query_scalar(
        "WITH kit AS (
             INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, owner)
             VALUES ($1, 'metered', 1, 'Metered', 'metered', 'test') RETURNING id
         )
         INSERT INTO tool (tenant_id, toolkit_id, key, input_schema, effect, handler_action)
         SELECT $1, id, 'call', '{}'::jsonb, 'read', 'tools.probe' FROM kit RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("seed tool");
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    for _ in 0..calls {
        let mut metered = call("local-llm", "agent_run");
        metered.run_id = Some(run);
        inference::insert_call_tx(&mut tx, tenant, &metered)
            .await
            .expect("insert a model call");
    }
    tx.commit().await.expect("commit");
    for _ in 0..calls {
        sqlx::query(
            "INSERT INTO tool_call
                 (tenant_id, run_id, tool_id, tool_key, toolkit_key, toolkit_version,
                  input_hash, status, latency_ms)
             VALUES ($1, $2, $3, 'metered.call', 'metered', 1, repeat('a', 64), 'ok', 5)",
        )
        .bind(tenant.as_uuid())
        .bind(run)
        .bind(tool)
        .execute(&db.super_pool)
        .await
        .expect("seed tool call");
    }
    (project, run)
}

/// Each tenant reads its own model and tool calls. The read is repeated on a connection that
/// row-level security does not bind, so the query's own tenant filter is proven beside the policy.
// @verify=T11-SVC20.4
#[tokio::test]
async fn usage_counts_only_the_reading_tenants_rows() {
    let db = support::TestDb::fresh().await;
    let one = tenant(&db, "t11-usage-one").await;
    let two = tenant(&db, "t11-usage-two").await;
    let (one_project, one_run) = metered_run(&db, one, 1).await;
    let (two_project, two_run) = metered_run(&db, two, 3).await;

    let now = Utc::now();
    let (since, until) = (now - Duration::hours(1), now + Duration::hours(1));
    let mut unbound = begin_scoped(&db.super_pool, one).await.expect("scope");
    let visible: i64 = sqlx::query_scalar("SELECT count(*) FROM inference_call")
        .fetch_one(&mut *unbound)
        .await
        .expect("count every call");
    assert_eq!(visible, 4, "row-level security does not bind this pool");
    unbound.rollback().await.expect("roll back");

    for (pool, binding) in [(&db.runtime, "runtime"), (&db.super_pool, "unbound")] {
        for (tenant, calls, project, run) in [
            (one, 1, one_project, one_run),
            (two, 3, two_project, two_run),
        ] {
            let mut tx = begin_scoped(pool, tenant).await.expect("scope");
            for (level, key) in [
                (MeteringLevel::Tenant, "tenant".to_owned()),
                (MeteringLevel::Project, project.to_string()),
                (MeteringLevel::Run, run.to_string()),
            ] {
                let rows = metrics::usage_by_level_tx(&mut tx, tenant, level, since, until, None)
                    .await
                    .expect("metrics usage");
                let context = format!("{binding} {level:?}: {rows:?}");
                assert_eq!(rows.len(), 1, "only this tenant's key: {context}");
                assert_eq!(rows[0].key, key, "{context}");
                assert_eq!(rows[0].calls, calls, "{context}");
                assert_eq!(rows[0].tokens, 10 * calls, "{context}");
                assert_eq!(rows[0].tool_calls, calls, "{context}");
                assert_eq!(rows[0].runs, 1, "{context}");
            }
            tx.rollback().await.expect("roll back");
        }
    }
}

/// A half-hour meeting on the tenant's card that closed just now, with `seats` accepted seats,
/// one observer and one declined invitation. Returns the meeting.
async fn closed_meeting(db: &support::TestDb, seeded: &support::Seeded, seats: usize) -> Uuid {
    let meeting: Uuid = sqlx::query_scalar(
        "WITH kind AS (
             INSERT INTO meeting_type (tenant_id, key, name) VALUES ($1, 'metered', 'Metered')
             RETURNING id
         )
         INSERT INTO meeting
             (tenant_id, card_id, convener_kind, convener_id, meeting_type_id,
              meeting_type_version, status, opens_at, closed_at)
         SELECT $1, $2, 'app_user', $3, id, 1, 'closed', now() - interval '30 minutes', now()
           FROM kind
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.card)
    .bind(seeded.user)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed meeting");
    for _ in 0..seats {
        seat(db, seeded.tenant, meeting, "member", "accepted").await;
    }
    seat(db, seeded.tenant, meeting, "observer", "accepted").await;
    seat(db, seeded.tenant, meeting, "member", "declined").await;
    meeting
}

async fn seat(db: &support::TestDb, tenant: Uuid, meeting: Uuid, seat: &str, response: &str) {
    sqlx::query(
        "INSERT INTO meeting_attendance
             (tenant_id, meeting_id, participant_kind, participant_id, seat, response_state)
         VALUES ($1, $2, 'app_user', uuidv7(), $3, $4)",
    )
    .bind(tenant)
    .bind(meeting)
    .bind(seat)
    .bind(response)
    .execute(&db.super_pool)
    .await
    .expect("seed attendance");
}

/// Meeting hours are metering rows too: each tenant reads its own seats only, with and without
/// row-level security, even when another tenant's attendance row points at its meeting.
// @verify=T11-SVC20.4.2
#[tokio::test]
async fn meeting_hours_count_only_the_reading_tenants_seats() {
    let db = support::TestDb::fresh().await;
    let one = support::seed_tenant(&db.super_pool, "t11-hours-one").await;
    let two = support::seed_tenant(&db.super_pool, "t11-hours-two").await;
    let one_meeting = closed_meeting(&db, &one, 1).await;
    closed_meeting(&db, &two, 3).await;
    seat(&db, two.tenant, one_meeting, "member", "accepted").await;

    let now = Utc::now();
    let (since, until) = (now - Duration::hours(1), now + Duration::hours(1));
    for (pool, binding) in [(&db.runtime, "runtime"), (&db.super_pool, "unbound")] {
        for (seeded, hours) in [(&one, 0.5), (&two, 1.5)] {
            let tenant = TenantId::from_uuid(seeded.tenant).expect("non-nil");
            let mut tx = begin_scoped(pool, tenant).await.expect("scope");
            for (level, key) in [
                (MeteringLevel::Tenant, "tenant".to_owned()),
                (MeteringLevel::Programme, seeded.programme.to_string()),
                (MeteringLevel::Project, seeded.project.to_string()),
            ] {
                let rows = metrics::usage_by_level_tx(&mut tx, tenant, level, since, until, None)
                    .await
                    .expect("metrics usage");
                let context = format!("{binding} {level:?}: {rows:?}");
                let metered: Vec<_> = rows
                    .iter()
                    .filter(|row| row.participant_hours > 0.0)
                    .collect();
                assert_eq!(metered.len(), 1, "only this tenant's key: {context}");
                assert_eq!(metered[0].key, key, "{context}");
                assert!(
                    (metered[0].participant_hours - hours).abs() < 1e-6,
                    "{context}"
                );
            }
            tx.rollback().await.expect("roll back");
        }
    }
}
