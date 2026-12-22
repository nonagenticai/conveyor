//! #3327 — a development role resolves to its active binding or refuses by name (ARMP1.2).
//!
//! `cargo test -p conveyor-actions --test integration role_resolution::`.
//!
//! A role is a `job_catalogue.job_key`. `job_bindings.resolve` returns the newest active
//! `job_binding` for the role and its metadata; an unstaffed or unknown role is refused
//! `422 role_binding_missing` naming the role, with no card, run, binding, position or
//! assignment row written. Retired bindings are never returned.

use crate::support;

use chrono::{DateTime, Duration, Utc};
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

struct Fixture {
    pg: support::Pg,
    running: support::Running,
    seeded: support::Seeded,
    reviewer_job: Uuid,
    retired_binding: Uuid,
    active_binding: Uuid,
}

struct BindingSeed<'a> {
    job_id: Uuid,
    release_id: Uuid,
    release_hash: &'a str,
    agent_id: Uuid,
    status: &'a str,
    meta: Value,
    created_at: DateTime<Utc>,
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

/// A catalogue role and its published release.
async fn role_job(
    pg: &support::Pg,
    tenant_id: Uuid,
    industry_id: Uuid,
    key: &str,
) -> (Uuid, Uuid, String) {
    let job_id: Uuid = sqlx::query_scalar(
        "INSERT INTO job_catalogue
             (tenant_id, job_key, industry_id, family, title, status, definition)
         VALUES ($1, $2, $3, 'verification', $4, 'active', '{}'::jsonb)
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(key)
    .bind(industry_id)
    .bind(format!("{key} role"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed role job");
    let release_hash = "a".repeat(64);
    let release_id: Uuid = sqlx::query_scalar(
        "INSERT INTO job_release (tenant_id, job_id, release_hash, release_snapshot)
         VALUES ($1, $2, $3, '{}'::jsonb)
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(job_id)
    .bind(&release_hash)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed role release");
    (job_id, release_id, release_hash)
}

/// One job binding row for a role.
async fn seed_binding(pg: &support::Pg, tenant_id: Uuid, seed: BindingSeed<'_>) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO job_binding
             (tenant_id, job_id, release_id, release_hash, release_snapshot,
              capability_agent_id, executor_kind, status, meta, created_at)
         VALUES ($1, $2, $3, $4, '{}'::jsonb, $5, 'internal_agent', $6, $7, $8)
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(seed.job_id)
    .bind(seed.release_id)
    .bind(seed.release_hash)
    .bind(seed.agent_id)
    .bind(seed.status)
    .bind(&seed.meta)
    .bind(seed.created_at)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed job binding")
}

/// Card, run, binding, position and assignment row counts for the tenant.
async fn side_effect_counts(pg: &support::Pg, tenant_id: Uuid) -> Vec<(&'static str, i64)> {
    const TABLES: [(&'static str, &'static str); 5] = [
        ("card", "SELECT count(*) FROM card WHERE tenant_id = $1"),
        ("run", "SELECT count(*) FROM run WHERE tenant_id = $1"),
        (
            "job_binding",
            "SELECT count(*) FROM job_binding WHERE tenant_id = $1",
        ),
        (
            "position",
            "SELECT count(*) FROM position WHERE tenant_id = $1",
        ),
        (
            "raci_assignment",
            "SELECT count(*) FROM raci_assignment WHERE tenant_id = $1",
        ),
    ];
    let mut counts = Vec::with_capacity(TABLES.len());
    for (table, sql) in TABLES {
        let count: i64 = sqlx::query_scalar(sql)
            .bind(tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .unwrap_or_else(|error| panic!("count {table}: {error}"));
        counts.push((table, count));
    }
    counts
}

/// A tenant with the reviewer and release_manager roles in its catalogue, a retired and a
/// newer active binding for `reviewer`, and no binding for `release_manager`.
async fn fixture() -> Fixture {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let industry: Uuid = sqlx::query_scalar(
        "INSERT INTO industry (tenant_id, key, name)
         VALUES ($1, 'software', 'Software')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed industry");
    let capability: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, 'cap.role_resolution', 'Role resolution', 'active')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed capability");
    let allowed: Vec<String> = Vec::new();
    let agent: Uuid = sqlx::query_scalar(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, status, model_ref, prompt_ref,
              allowed_actions, max_iterations, timeout_secs)
         VALUES ($1, $2, 'role_resolution', 'tool_agent', 'active', 'router/medium',
                 'agent@1', $3, 3, 60)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(capability)
    .bind(&allowed)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed capability agent");
    let (reviewer_job, reviewer_release, reviewer_hash) =
        role_job(&pg, seeded.tenant_id, industry, "reviewer").await;
    let (_release_manager_job, _release_manager_release, _release_manager_hash) =
        role_job(&pg, seeded.tenant_id, industry, "release_manager").await;
    let retired_binding = seed_binding(
        &pg,
        seeded.tenant_id,
        BindingSeed {
            job_id: reviewer_job,
            release_id: reviewer_release,
            release_hash: &reviewer_hash,
            agent_id: agent,
            status: "retired",
            meta: json!({"meta_role": "reviewer", "note": "retired"}),
            created_at: Utc::now() - Duration::hours(2),
        },
    )
    .await;
    let active_binding = seed_binding(
        &pg,
        seeded.tenant_id,
        BindingSeed {
            job_id: reviewer_job,
            release_id: reviewer_release,
            release_hash: &reviewer_hash,
            agent_id: agent,
            status: "active",
            meta: json!({"meta_role": "reviewer", "department_scope": "verification"}),
            created_at: Utc::now(),
        },
    )
    .await;
    Fixture {
        pg,
        running,
        seeded,
        reviewer_job,
        retired_binding,
        active_binding,
    }
}

/// @verify=ROLERES.1 — an active role binding resolves and retired bindings are ignored.
#[tokio::test]
async fn the_role_resolver_returns_the_active_binding_and_ignores_retired_ones() {
    let fixture = fixture().await;
    let (status, body) = fixture
        .running
        .invoke(
            "job_bindings.resolve",
            TOKEN,
            json!({"role": "reviewer"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let resolved = output(&body);
    assert_eq!(
        resolved["id"],
        json!(fixture.active_binding.to_string()),
        "{resolved}"
    );
    assert_ne!(
        resolved["id"],
        json!(fixture.retired_binding.to_string()),
        "the retired binding must never be returned: {resolved}"
    );
    assert_eq!(resolved["role"], json!("reviewer"), "{resolved}");
    assert_eq!(resolved["status"], json!("active"), "{resolved}");
    assert_eq!(
        resolved["job_id"],
        json!(fixture.reviewer_job.to_string()),
        "{resolved}"
    );
    assert_eq!(
        resolved["meta"],
        json!({"meta_role": "reviewer", "department_scope": "verification"}),
        "{resolved}"
    );
}

/// @verify=ROLERES.2 — an unstaffed role is refused with the role named and no side effect.
#[tokio::test]
async fn an_unstaffed_role_is_refused_with_the_role_named_and_no_side_effect() {
    let fixture = fixture().await;
    let before = side_effect_counts(&fixture.pg, fixture.seeded.tenant_id).await;
    let (status, body) = fixture
        .running
        .invoke(
            "job_bindings.resolve",
            TOKEN,
            json!({"role": "release_manager"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], json!("role_binding_missing"), "{body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("release_manager")),
        "the refusal must name the unstaffed role: {body}"
    );
    let after = side_effect_counts(&fixture.pg, fixture.seeded.tenant_id).await;
    assert_eq!(
        after, before,
        "a refused resolution writes no card, run, binding, position or assignment row"
    );
}

/// @verify=ROLERES.3 — an unknown role name is refused by name.
#[tokio::test]
async fn an_unknown_role_name_is_refused_by_name() {
    let fixture = fixture().await;
    let before = side_effect_counts(&fixture.pg, fixture.seeded.tenant_id).await;
    let (status, body) = fixture
        .running
        .invoke(
            "job_bindings.resolve",
            TOKEN,
            json!({"role": "ghost_role"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("ghost_role")),
        "the refusal must name the unknown role: {body}"
    );
    let after = side_effect_counts(&fixture.pg, fixture.seeded.tenant_id).await;
    assert_eq!(after, before, "an unknown role writes no row");
}
