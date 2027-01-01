//! `migrate --dev-seed`: the two development tenants, `dev-a` with two members and `dev-b`
//! with one, their memberships and active dev licences.
//!
//! CONTRACT §10 and S02 §6 step 9: `dev-a`/`alice` and `dev-b`/`bob`, so `Bearer dev:alice`
//! IS the dev-a principal and every later gate that reads
//! `select id from tenant where slug='dev-a'` finds it.
//!
//! This lives in `store` because `store` is the only crate that speaks SQL (CONTRACT §1).
//! `apps/server` keeps a thin `seed` facade so the binary and its tests spell the call the
//! same way they always did.
//!
//! Identity is stored in `app_user.oidc_subject` as the literal `dev:<login>` — there is no
//! login column, and the partial unique index is on `oidc_subject`.
//!
//! Idempotent, precisely: tenants, users and memberships are inserted with `DO NOTHING`, so a
//! second run leaves them byte-identical. Two deliberate exceptions. The licence row is
//! upserted to `status='active'` with a fresh `checked_at` and a bumped `version`, because a
//! stale entitlement would make the dev principals' authenticated invocations a 403. The S16
//! measurement fixture (twelve `inference_call` rows for `dev-a`) keeps its fixed ids but
//! refreshes `created_at`, so the 7-day usage window still contains it on a later day. A
//! second run changes no other row.

use std::sync::OnceLock;

use conveyor_domain::{IdError, TenantId};
use serde::Deserialize;
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::capability::{
    CapabilityImport, CapabilityStoreError, RelationImport, import_capabilities_tx,
    import_relations_tx,
};
use crate::catalogue::{
    CardTypeImport, CatalogueStoreError, ImportCounts, ImportEntry, import_card_types_tx,
    import_entries_tx,
};
use crate::parent::{Parent, ParentError, ensure_parent_tx};
use crate::scope::begin_scoped;
use crate::tenants;

/// The tenants, as `(slug, display name)`.
///
/// `kata` is the improvement tenant and `execution` the real-project-run tenant (George
/// 2026-11-09); both belong to the seeded platform admin `fr-test`, so a fresh dev database can
/// exercise the Platform screen without provisioning.
pub const DEV_TENANTS: [(&str, &str); 4] = [
    ("dev-a", "Dev A"),
    ("dev-b", "Dev B"),
    ("kata", "Kata"),
    ("execution", "Execution"),
];

/// `(oidc_subject, email, display_name, tenant slug)` for the dev principals: the one member of
/// each tenant, plus a second admin per tenant whose owner cannot decide their own gate
/// (SPEC_V2 §5.4's requester exclusion): `dev:reviewer` in `dev-a` and `dev:kata-reviewer` in
/// `kata`. `dev:reviewer` holds `dev-a` alone — a principal with two memberships must name one
/// in `x-active-tenant`, and the shared `invoke` helper sends none.
pub const DEV_USERS: [(&str, &str, &str, &str); 4] = [
    ("dev:alice", "alice@dev.invalid", "Alice", "dev-a"),
    ("dev:reviewer", "reviewer@dev.invalid", "Reviewer", "dev-a"),
    (
        "dev:kata-reviewer",
        "kata-reviewer@dev.invalid",
        "Kata Reviewer",
        "kata",
    ),
    ("dev:bob", "bob@dev.invalid", "Bob", "dev-b"),
];

/// The seeded platform admin: `fr-test`, admin of `kata` and `execution`, holder of
/// `platform_admin`. One dev principal stands in for the owner's Keycloak test login.
pub const DEV_PLATFORM_ADMIN: (&str, &str, &str) =
    ("dev:fr-test", "fr-test@dev.invalid", "fr-test");

/// The tenants the platform admin owns.
pub const DEV_PLATFORM_TENANTS: [&str; 2] = ["kata", "execution"];

/// `(oidc_subject, tenant slug)` for a second principal in a tenant one person owns.
///
/// `kata` belongs to [`DEV_PLATFORM_ADMIN`] alone, so every job and binding activation gate in
/// it is undecidable — the requester cannot decide their own gate (SPEC_V2 §5.4) — and the
/// improvement domain cannot run on a fresh database. `dev:kata-reviewer` already holds `kata`
/// as its primary tenant ([`DEV_USERS`]); this adds the coached `execution` tenant, so the kata
/// domain's reviewer is a genuine two-membership principal and the spec that names its tenant
/// exercises the `x-active-tenant` path. `dev:reviewer` stays a single-tenant `dev-a` admin: it
/// decides `dev-a` gates through the shared `invoke`, which sends no `x-active-tenant`.
pub const DEV_SECOND_MEMBERSHIPS: [(&str, &str); 1] = [("dev:kata-reviewer", "execution")];

/// Failures while seeding.
#[derive(Debug, thiserror::Error)]
pub enum SeedError {
    #[error("database: {0}")]
    Database(#[from] sqlx::Error),
    #[error("seeded row has an unusable id: {0}")]
    Id(#[from] IdError),
    #[error("the seed did not find its own {0} row for {1:?}")]
    Missing(&'static str, &'static str),
    /// A built-in prompt seed declares no sections; every recipe must carry at least one.
    #[error("built-in prompt {0}@{1} has no sections")]
    EmptyPrompt(&'static str, i32),
    /// A row the seed just inserted did not resolve in its tenant scope.
    #[error(transparent)]
    Parent(#[from] ParentError),
    /// The embedded catalogue document is not valid JSON (a build-time constant, so this is
    /// a programming error, never a data error).
    #[error("the embedded catalogue seed is not valid JSON: {0}")]
    Catalogue(String),
    /// The embedded default proposal/contract template seed (`seed/sales-templates.json`)
    /// could not be parsed or installed.
    #[error("sales template seed: {0}")]
    SalesTemplates(String),
    /// The embedded capability document is not valid JSON (also a build-time constant).
    #[error("the embedded capability seed is not valid JSON: {0}")]
    CapabilityDocument(String),
    /// The capability importer refused a seed row.
    #[error(transparent)]
    Capability(#[from] CapabilityStoreError),
    /// The eval fixture could not compute its instrument digest or split.
    #[error("eval fixture: {0}")]
    Eval(String),
    /// The embedded benchmark document is not valid JSON (also a build-time constant).
    #[error("the embedded benchmark seed is not valid JSON: {0}")]
    BenchmarkDocument(String),
    /// The embedded programme document is not valid JSON (also a build-time constant).
    #[error("the embedded programme seed is not valid JSON: {0}")]
    ProgrammeDocument(String),
    /// The board ensure refused a seeded project's board.
    #[error(transparent)]
    Board(#[from] crate::board::BoardStoreError),
    /// The embedded organisation document is not valid JSON (also a build-time constant).
    #[error("the embedded organisation seed is not valid JSON: {0}")]
    OrganisationDocument(String),
    /// The organisation spine refused a seed row.
    #[error(transparent)]
    Organisation(#[from] crate::organisation::OrganisationStoreError),
    /// The position graph refused a seeded seat or authority row.
    #[error(transparent)]
    Position(#[from] crate::positions::PositionStoreError),
    /// The research profile store refused a seeded profile row (R7, conveyor#3423).
    #[error(transparent)]
    ResearchProfile(#[from] crate::research_profile::ResearchProfileStoreError),
    /// The research protocol store refused a seeded starter protocol row (R12, conveyor#3423).
    #[error(transparent)]
    ResearchProtocol(#[from] crate::research_protocol::ResearchProtocolStoreError),
    /// The research pack store refused an installed capability-pack row (R13-A, conveyor#3423).
    #[error(transparent)]
    ResearchPack(#[from] crate::research_pack::ResearchPackStoreError),
    /// The project store refused a seeded starter research project (R12, conveyor#3423).
    #[error(transparent)]
    Project(#[from] crate::project::ProjectStoreError),
    /// The research consumer activation refused the consumer or its profile (R12, conveyor#3423).
    #[error("research activation: {0}")]
    ResearchConsumer(String),
    /// A seeded department's industry or parent did not resolve.
    #[error(transparent)]
    ActionParent(#[from] crate::actions::ActionParentError),
    /// The benchmark importer refused the artifact (a seed conflict, a bad row).
    #[error(transparent)]
    Benchmark(#[from] crate::benchmark::BenchmarkStoreError),
    /// The catalogue importer refused a row: an unknown kind, an invalid code, or a
    /// database rejection.
    #[error(transparent)]
    Import(#[from] CatalogueStoreError),
    /// A slug that names no tenant. Naming the slug is the point: `--tenant` is typed by
    /// hand, and a typo must not be mistaken for "every tenant".
    #[error("no tenant with slug {0:?}")]
    UnknownTenant(String),
    /// The DB-registered test-tenant fixture failed validation or a write.
    #[error(transparent)]
    TestTenant(#[from] crate::test_tenant::TestTenantError),
    /// The explicit agent-model reconciliation failed.
    #[error("agent model reconciliation: {0}")]
    Reconcile(String),
    /// The explicit process-catalogue reconciliation failed.
    #[error("process catalogue reconciliation: {0}")]
    ProcessReconcile(String),
    /// The embedded decision-policy seed document or an inserted policy was refused.
    #[error("decision policy seed: {0}")]
    DecisionPolicies(String),
    /// The embedded default thresholds (`seed/metric-thresholds.json`) are not usable.
    #[error("the embedded metric threshold seed is not usable: {0}")]
    MetricThresholds(String),
}

/// Insert the development tenants, users, memberships and licence rows. Refused by the
/// caller unless `APP_ENV` is an explicit development/test value (the seed itself does not
/// read the environment).
pub async fn dev(pool: &PgPool) -> Result<(), SeedError> {
    for (slug, name) in DEV_TENANTS {
        sqlx::query(
            "INSERT INTO tenant (slug, name) VALUES ($1, $2) ON CONFLICT (slug) DO NOTHING",
        )
        .bind(slug)
        .bind(name)
        .execute(pool)
        .await?;
    }

    for (subject, email, display_name, _) in DEV_USERS {
        sqlx::query(
            "INSERT INTO app_user (oidc_subject, email, display_name)
             VALUES ($1, $2, $3)
             ON CONFLICT (oidc_subject) WHERE oidc_subject IS NOT NULL DO NOTHING",
        )
        .bind(subject)
        .bind(email)
        .bind(display_name)
        .execute(pool)
        .await?;
    }

    for (subject, _, _, tenant_slug) in DEV_USERS {
        let tenant_id: Uuid = sqlx::query_scalar("SELECT id FROM tenant WHERE slug = $1")
            .bind(tenant_slug)
            .fetch_optional(pool)
            .await?
            .ok_or(SeedError::Missing("tenant", tenant_slug))?;
        let user_id: Uuid = sqlx::query_scalar("SELECT id FROM app_user WHERE oidc_subject = $1")
            .bind(subject)
            .fetch_optional(pool)
            .await?
            .ok_or(SeedError::Missing("app_user", subject))?;

        // membership is FORCE-RLS'd: the insert must run in a tenant-scoped transaction,
        // even as the migration owner (that is exactly what FORCE means).
        let tenant = TenantId::from_uuid(tenant_id)?;
        let mut tx = begin_scoped(pool, tenant).await?;
        // D78: a tenant starts with its default portfolio. Idempotent, and scoped for the
        // same FORCE-RLS reason as the membership below.
        sqlx::query(
            "INSERT INTO portfolio (tenant_id, key, name)
             VALUES ($1, 'default', 'Default portfolio')
             ON CONFLICT (tenant_id, key) DO NOTHING",
        )
        .bind(tenant_id)
        .execute(&mut *tx)
        .await?;
        // The membership names a global app_user id. The FK alone accepts any existing user,
        // so the seed resolves it in this transaction like every other parent (CONTRACT §2).
        ensure_parent_tx(&mut tx, tenant, Parent::AppUser, user_id).await?;
        sqlx::query(
            "INSERT INTO membership (tenant_id, user_id, role)
             VALUES ($1, $2, 'admin')
             ON CONFLICT (tenant_id, user_id) DO NOTHING",
        )
        .bind(tenant_id)
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
        // S04 decision 9: an invocation is licence-gated, so the dev principals must hold
        // an ACTIVE, freshly-checked entitlement or the gate's authenticated call would be
        // a 403 `licence_required` instead of reaching validation. Status is the
        // vocabulary's `active`; `checked_at = now()` is inside the extractor's staleness
        // window. This is the one row a second seed run rewrites (module doc).
        sqlx::query(
            "INSERT INTO app_licence (tenant_id, app_key, status, checked_at)
             VALUES ($1, $2, 'active', now())
             ON CONFLICT (tenant_id, app_key) DO UPDATE
                 SET status = 'active', checked_at = now(), version = app_licence.version + 1,
                     updated_at = now()",
        )
        .bind(tenant_id)
        .bind(crate::licence::DEFAULT_APP_KEY)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
    }

    // The platform-admin fixture (George 2026-11-09): one dev principal that is admin of
    // `kata` and `execution` and holds the global `platform_admin` grant. It is what the
    // Platform screen acts as, and what makes the tenant switcher exercisable locally.
    {
        let (subject, email, display_name) = DEV_PLATFORM_ADMIN;
        sqlx::query(
            "INSERT INTO app_user (oidc_subject, email, display_name)
             VALUES ($1, $2, $3)
             ON CONFLICT (oidc_subject) WHERE oidc_subject IS NOT NULL DO NOTHING",
        )
        .bind(subject)
        .bind(email)
        .bind(display_name)
        .execute(pool)
        .await?;
        let user_id: Uuid = sqlx::query_scalar("SELECT id FROM app_user WHERE oidc_subject = $1")
            .bind(subject)
            .fetch_optional(pool)
            .await?
            .ok_or(SeedError::Missing("app_user", subject))?;
        for slug in DEV_PLATFORM_TENANTS {
            let tenant_id: Uuid = sqlx::query_scalar("SELECT id FROM tenant WHERE slug = $1")
                .bind(slug)
                .fetch_optional(pool)
                .await?
                .ok_or(SeedError::Missing("tenant", slug))?;
            let tenant = TenantId::from_uuid(tenant_id)?;
            let mut tx = begin_scoped(pool, tenant).await?;
            ensure_parent_tx(&mut tx, tenant, Parent::AppUser, user_id).await?;
            sqlx::query(
                "INSERT INTO membership (tenant_id, user_id, role)
                 VALUES ($1, $2, 'admin')
                 ON CONFLICT (tenant_id, user_id) DO NOTHING",
            )
            .bind(tenant_id)
            .bind(user_id)
            .execute(&mut *tx)
            .await?;
            sqlx::query(
                "INSERT INTO app_licence (tenant_id, app_key, status, checked_at)
                 VALUES ($1, $2, 'active', now())
                 ON CONFLICT (tenant_id, app_key) DO UPDATE
                     SET status = 'active', checked_at = now(),
                         version = app_licence.version + 1, updated_at = now()",
            )
            .bind(tenant_id)
            .bind(crate::licence::DEFAULT_APP_KEY)
            .execute(&mut *tx)
            .await?;
            tx.commit().await?;
        }
        crate::rbac::grant_platform_admin(pool, user_id, None).await?;
    }

    // A second principal in a tenant its owner cannot decide alone: the membership insert is
    // the same one above (tenant-scoped, FORCE-RLS), and so is the licence row the invocation
    // gate reads. Idempotent, like every fixture here.
    for (subject, tenant_slug) in DEV_SECOND_MEMBERSHIPS {
        let tenant_id: Uuid = sqlx::query_scalar("SELECT id FROM tenant WHERE slug = $1")
            .bind(tenant_slug)
            .fetch_optional(pool)
            .await?
            .ok_or(SeedError::Missing("tenant", tenant_slug))?;
        let user_id: Uuid = sqlx::query_scalar("SELECT id FROM app_user WHERE oidc_subject = $1")
            .bind(subject)
            .fetch_optional(pool)
            .await?
            .ok_or(SeedError::Missing("app_user", subject))?;
        let tenant = TenantId::from_uuid(tenant_id)?;
        let mut tx = begin_scoped(pool, tenant).await?;
        ensure_parent_tx(&mut tx, tenant, Parent::AppUser, user_id).await?;
        sqlx::query(
            "INSERT INTO membership (tenant_id, user_id, role)
             VALUES ($1, $2, 'admin')
             ON CONFLICT (tenant_id, user_id) DO NOTHING",
        )
        .bind(tenant_id)
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
        sqlx::query(
            "INSERT INTO app_licence (tenant_id, app_key, status, checked_at)
             VALUES ($1, $2, 'active', now())
             ON CONFLICT (tenant_id, app_key) DO UPDATE
                 SET status = 'active', checked_at = now(),
                     version = app_licence.version + 1, updated_at = now()",
        )
        .bind(tenant_id)
        .bind(crate::licence::DEFAULT_APP_KEY)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
    }

    // The S16 usage fixture: dev-a gets a ledger, dev-b stays empty so the empty state is a
    // real tenant, not a mocked response.
    measure(pool).await?;

    // The improvement-screen fixtures (S16 audit, S17 controls, S19 eval) follow the same rule:
    // dev-a carries them, dev-b stays empty.
    measure_improve(pool).await?;

    // The kata tenant owns the improvement loop's rows (D45), and its end-to-end proof opens a
    // kata against the shipped benchmark suite and the production vocabulary. CI runs
    // `migrate --seed --tenant kata` for that; seeding it here makes a plain `--dev-seed`
    // self-sufficient (both calls are idempotent), so a local harness and CI start from the same
    // rows. dev-b stays empty, as for every other fixture.
    seed_catalogue(pool, Some("kata")).await?;
    crate::seed_benchmark::seed_benchmark(pool, Some("kata")).await?;

    // The catalogue gap S05 closes for development: without a `project_type` row every
    // `may_move` denies, and without a `board_template` row `projects.create` has no lanes to
    // create. S07 owns the FULL catalogue seed; this is the worked row plus one template.
    catalogue(pool).await?;

    // The GEMBA-WALK game fixtures (#1970): the building's agents hold real seats and one
    // meeting type exists, so the game world can join a figure to a position and a board
    // lane can convene a meeting. dev-b stays empty like every other fixture.
    seed_game_world(pool).await?;

    // SPEC_V2 §7.3: every seeded tenant carries the default decision policies and option sets
    // its mandatory decisions resolve against.
    crate::seed_ladder::seed_decision_policies(pool, None).await?;

    Ok(())
}

/// The S16 usage fixture: twelve real ledger rows for `dev-a`, none for `dev-b`.
///
/// `caller_kind = 'other'` is deliberate. Every other kind must carry a run/turn join key
/// (`inference_call_join_key`), and the seed does not create a run just to label a fixture;
/// `other` is the schema's own "no join" value, not a fabricated reference.
///
/// Fixed ids make it idempotent; a second run refreshes `created_at` so the fixture stays
/// inside the 7-day window. That is the second deliberate rewrite in this module (the licence
/// row is the first), and it changes no other column.
async fn measure(pool: &PgPool) -> Result<(), SeedError> {
    struct Row {
        id: &'static str,
        prompt_ref: &'static str,
        prompt_version: &'static str,
        sha: &'static str,
        model: &'static str,
        prompt_tokens: i32,
        completion_tokens: i32,
        creation: i32,
        read: i32,
        status: &'static str,
        latency_ms: i32,
        hours_ago: i32,
    }

    // Three days x four calls. The classes are the point: `a` is read repeatedly, `b` is
    // written and never read (the cache-hostile prompt), `c` misses, and one call is
    // `unknown`. Token counts are plausible, not special.
    const A: &str = "7c2a5f0d9b1e4a638c2f7d0b6e9a1c3f5d8b2e4a7c0f9d1b3e6a8c2f4d7b9e1a";
    const B: &str = "91be3a6c0d2f5b8e1a4c7d0b3e6f9a2c5d8b1e4a7c0f2d5b8e3a6c9f1d4b7e2a";
    const C: &str = "3fd04b7e1a5c8d2f6b9e3a0c7d4f1b8e5a2c9d6f3b0e7a4c1d8f5b2e9a6c3d0f";
    const SONNET: &str = "local-llm";
    const HAIKU: &str = "tier-medium";
    const ROWS: [Row; 12] = [
        Row {
            id: "0195f4a0-0000-7000-8000-000000000001",
            prompt_ref: "copilot_system@1",
            prompt_version: "1",
            sha: A,
            model: SONNET,
            prompt_tokens: 3200,
            completion_tokens: 640,
            creation: 0,
            read: 2800,
            status: "hit",
            latency_ms: 920,
            hours_ago: 49,
        },
        Row {
            id: "0195f4a0-0000-7000-8000-000000000002",
            prompt_ref: "copilot_system@1",
            prompt_version: "1",
            sha: B,
            model: SONNET,
            prompt_tokens: 3000,
            completion_tokens: 500,
            creation: 2600,
            read: 0,
            status: "write",
            latency_ms: 1680,
            hours_ago: 46,
        },
        Row {
            id: "0195f4a0-0000-7000-8000-000000000003",
            prompt_ref: "process_review@2",
            prompt_version: "2",
            sha: C,
            model: HAIKU,
            prompt_tokens: 900,
            completion_tokens: 200,
            creation: 0,
            read: 0,
            status: "miss",
            latency_ms: 410,
            hours_ago: 43,
        },
        Row {
            id: "0195f4a0-0000-7000-8000-000000000004",
            prompt_ref: "process_review@2",
            prompt_version: "2",
            sha: C,
            model: HAIKU,
            prompt_tokens: 950,
            completion_tokens: 220,
            creation: 0,
            read: 0,
            status: "unknown",
            latency_ms: 430,
            hours_ago: 40,
        },
        Row {
            id: "0195f4a0-0000-7000-8000-000000000005",
            prompt_ref: "copilot_system@1",
            prompt_version: "1",
            sha: A,
            model: SONNET,
            prompt_tokens: 3300,
            completion_tokens: 700,
            creation: 0,
            read: 2900,
            status: "hit",
            latency_ms: 870,
            hours_ago: 31,
        },
        Row {
            id: "0195f4a0-0000-7000-8000-000000000006",
            prompt_ref: "copilot_system@1",
            prompt_version: "1",
            sha: B,
            model: SONNET,
            prompt_tokens: 3100,
            completion_tokens: 520,
            creation: 2700,
            read: 0,
            status: "write",
            latency_ms: 1740,
            hours_ago: 28,
        },
        Row {
            id: "0195f4a0-0000-7000-8000-000000000007",
            prompt_ref: "workflow_step@1",
            prompt_version: "1",
            sha: A,
            model: HAIKU,
            prompt_tokens: 1200,
            completion_tokens: 300,
            creation: 0,
            read: 1000,
            status: "hit",
            latency_ms: 520,
            hours_ago: 25,
        },
        Row {
            id: "0195f4a0-0000-7000-8000-000000000008",
            prompt_ref: "process_review@2",
            prompt_version: "2",
            sha: C,
            model: SONNET,
            prompt_tokens: 3400,
            completion_tokens: 650,
            creation: 0,
            read: 0,
            status: "miss",
            latency_ms: 1100,
            hours_ago: 22,
        },
        Row {
            id: "0195f4a0-0000-7000-8000-000000000009",
            prompt_ref: "copilot_system@1",
            prompt_version: "1",
            sha: A,
            model: SONNET,
            prompt_tokens: 3350,
            completion_tokens: 710,
            creation: 0,
            read: 2950,
            status: "hit",
            latency_ms: 840,
            hours_ago: 7,
        },
        Row {
            id: "0195f4a0-0000-7000-8000-000000000010",
            prompt_ref: "copilot_system@1",
            prompt_version: "1",
            sha: B,
            model: HAIKU,
            prompt_tokens: 1100,
            completion_tokens: 280,
            creation: 900,
            read: 0,
            status: "write",
            latency_ms: 610,
            hours_ago: 5,
        },
        Row {
            id: "0195f4a0-0000-7000-8000-000000000011",
            prompt_ref: "copilot_system@1",
            prompt_version: "1",
            sha: A,
            model: SONNET,
            prompt_tokens: 3250,
            completion_tokens: 690,
            creation: 0,
            read: 2850,
            status: "hit",
            latency_ms: 860,
            hours_ago: 3,
        },
        Row {
            id: "0195f4a0-0000-7000-8000-000000000012",
            prompt_ref: "process_review@2",
            prompt_version: "2",
            sha: C,
            model: SONNET,
            prompt_tokens: 3450,
            completion_tokens: 660,
            creation: 0,
            read: 0,
            status: "miss",
            latency_ms: 1180,
            hours_ago: 1,
        },
    ];

    let tenant_id: Uuid = sqlx::query_scalar("SELECT id FROM tenant WHERE slug = 'dev-a'")
        .fetch_optional(pool)
        .await?
        .ok_or(SeedError::Missing("tenant", "dev-a"))?;
    let tenant = TenantId::from_uuid(tenant_id)?;
    let mut tx = begin_scoped(pool, tenant).await?;
    for row in ROWS {
        sqlx::query(
            "INSERT INTO inference_call
                 (id, tenant_id, caller_kind, prompt_ref, prompt_version, prompt_sha256,
                  model, served_model, prompt_tokens, completion_tokens, total_tokens,
                  cache_creation_input_tokens, cache_read_input_tokens, cache_status,
                  latency_ms, outcome, created_at)
             VALUES ($1::uuid, $2, 'other', $3, $4, $5, $6, $6, $7, $8, $7 + $8,
                     $9, $10, $11, $12, 'ok',
                     now() - ($13::int * interval '1 hour'))
             ON CONFLICT (id) DO UPDATE SET created_at = EXCLUDED.created_at",
        )
        .bind(row.id)
        .bind(tenant_id)
        .bind(row.prompt_ref)
        .bind(row.prompt_version)
        .bind(row.sha)
        .bind(row.model)
        .bind(row.prompt_tokens)
        .bind(row.completion_tokens)
        .bind(row.creation)
        .bind(row.read)
        .bind(row.status)
        .bind(row.latency_ms)
        .bind(row.hours_ago)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(())
}

/// The improvement-screen fixtures for `dev-a`: a finished prompt audit with four findings and
/// one queued audit, the seeded benchmark suite with two finished control runs, and one eval
/// with a version, cases, metrics, a drawn split, one approved and one pending sign-off, one
/// completed run with results, and a planned climb.
///
/// `dev-b` stays empty on purpose — the empty states are exercised on a real tenant.
///
/// Idempotence: every row carries a fixed id and `ON CONFLICT DO NOTHING`. Three deliberate
/// rewrites, each because the fixture would otherwise lie: the eval version's `digest` and the
/// approved sign-off's `artifact_sha256` are recomputed from the seeded rows on every run (an
/// edited fixture must not present a sign-off for an instrument nobody signed), and the usage
/// fixture's `created_at` (see [`measure`]).
async fn measure_improve(pool: &PgPool) -> Result<(), SeedError> {
    let tenant_id: Uuid = sqlx::query_scalar("SELECT id FROM tenant WHERE slug = 'dev-a'")
        .fetch_optional(pool)
        .await?
        .ok_or(SeedError::Missing("tenant", "dev-a"))?;
    let tenant = TenantId::from_uuid(tenant_id)?;
    let alice: Uuid =
        sqlx::query_scalar("SELECT id FROM app_user WHERE oidc_subject = 'dev:alice'")
            .fetch_optional(pool)
            .await?
            .ok_or(SeedError::Missing("app_user", "dev:alice"))?;

    // The suite is the embedded artifact; idempotent by `seed_sha256`, so a second call is a
    // no-op. It is normally reached only through `--seed-catalogue`; the screens need it on a
    // plain `--dev-seed` too.
    crate::seed_benchmark::seed_benchmark(pool, Some("dev-a")).await?;

    let mut tx = begin_scoped(pool, tenant).await?;
    seed_prompt_audit(&mut tx, tenant_id, alice).await?;
    seed_benchmark_controls(&mut tx, tenant_id).await?;
    seed_eval(&mut tx, tenant, tenant_id, alice).await?;
    tx.commit().await?;
    Ok(())
}

/// One finished audit and one queued audit for `dev-a`.
async fn seed_prompt_audit(
    conn: &mut sqlx::PgConnection,
    tenant_id: Uuid,
    alice: Uuid,
) -> Result<(), SeedError> {
    struct Finding {
        id: &'static str,
        location: &'static str,
        evidence: &'static str,
        pattern: &'static str,
        why_obsolete: &'static str,
        confidence: &'static str,
        action: &'static str,
        replacement: Option<&'static str>,
        status: &'static str,
        decided: bool,
    }

    const FINDINGS: [Finding; 4] = [
        Finding {
            id: "0195f4b1-0000-7000-8000-000000000001",
            location: "process bug-fix · step 2",
            evidence: "Apply the patch to the repository using the tools available.",
            pattern: "1a",
            why_obsolete: "The template restates what completions.create already says, so the model receives the same instruction twice in different words and trusts the second copy.",
            confidence: "high",
            action: "rewrite",
            replacement: Some("Apply the patch. Return the diff and the test log."),
            status: "open",
            decided: false,
        },
        Finding {
            id: "0195f4b1-0000-7000-8000-000000000002",
            location: "copilot system prompt",
            evidence: "Use the cards.create action when you need a new card.",
            pattern: "3",
            why_obsolete: "The description names a field that was removed from the schema two migrations ago; the model still tries to send it in about 4% of calls.",
            confidence: "medium",
            action: "flag",
            replacement: None,
            status: "open",
            decided: false,
        },
        Finding {
            id: "0195f4b1-0000-7000-8000-000000000003",
            location: "process review · description",
            evidence: "You are an AI assistant that is very helpful and always careful.",
            pattern: "2",
            why_obsolete: "Twenty-two tokens of framing precede the first instruction, which sits after the point where the model has usually already chosen a tool.",
            confidence: "low",
            action: "remove",
            replacement: None,
            status: "accepted",
            decided: true,
        },
        Finding {
            id: "0195f4b1-0000-7000-8000-000000000004",
            location: "process bug-fix · step 5",
            evidence: "Ask the user for permission before running the test suite.",
            pattern: "4",
            why_obsolete: "The gate already asks once; a second prompt inside the step stalls runs that could finish.",
            confidence: "medium",
            action: "remove",
            replacement: None,
            status: "rejected",
            decided: true,
        },
    ];

    sqlx::query(
        "INSERT INTO prompt_audit
             (id, tenant_id, scope, target_model, prompt_ref, status, finding_count,
              requested_by, created_at, updated_at)
         VALUES ($1::uuid, $2, $3, 'tier-medium', 'prompt_audit@1', 'succeeded', 4,
                 $4, now() - interval '2 hours', now() - interval '2 hours')
         ON CONFLICT (id) DO NOTHING",
    )
    .bind("0195f4b0-0000-7000-8000-000000000001")
    .bind(tenant_id)
    .bind(serde_json::json!({"surfaces": ["processes", "copilot"], "process_ids": []}))
    .bind(alice)
    .execute(&mut *conn)
    .await?;

    for finding in FINDINGS {
        sqlx::query(
            "INSERT INTO prompt_audit_finding
                 (id, tenant_id, audit_id, location, evidence, pattern, why_obsolete, confidence,
                  action, replacement, status, decided_by, decided_at, created_at, updated_at)
             VALUES ($1::uuid, $2, $3::uuid, $4, $5, $6, $7, $8, $9, $10, $11,
                     CASE WHEN $12 THEN $13::uuid END,
                     CASE WHEN $12 THEN now() - interval '1 hour' END,
                     now() - interval '2 hours', now() - interval '1 hour')
             ON CONFLICT (id) DO UPDATE
                 SET status = EXCLUDED.status,
                     decided_by = EXCLUDED.decided_by,
                     decided_at = EXCLUDED.decided_at,
                     updated_at = now()",
        )
        .bind(finding.id)
        .bind(tenant_id)
        .bind("0195f4b0-0000-7000-8000-000000000001")
        .bind(finding.location)
        .bind(finding.evidence)
        .bind(finding.pattern)
        .bind(finding.why_obsolete)
        .bind(finding.confidence)
        .bind(finding.action)
        .bind(finding.replacement)
        .bind(finding.status)
        .bind(finding.decided)
        .bind(alice)
        .execute(&mut *conn)
        .await?;
    }

    // One queued audit so the running state is visible without waiting on a model call.
    sqlx::query(
        "INSERT INTO prompt_audit
             (id, tenant_id, scope, target_model, prompt_ref, status, finding_count,
              requested_by, created_at, updated_at)
         VALUES ('0195f4b0-0000-7000-8000-000000000002'::uuid, $1, $2, 'tier-medium',
                 'prompt_audit@1', 'queued', 0, $3, now() - interval '3 minutes',
                 now() - interval '3 minutes')
         ON CONFLICT (id) DO NOTHING",
    )
    .bind(tenant_id)
    .bind(serde_json::json!({"surfaces": ["processes"], "process_ids": []}))
    .bind(alice)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// The seeded suite: two finished controls (gold resolves all, empty none), a promoted conveyor
/// baseline and two judged candidates (one significant revert, one inconclusive), eight case rows
/// each. The conveyor rows are seed data for screen 14's verdict column and significance-gated
/// regression tile — the screen still reads them through the real trend action, never a fixture.
async fn seed_benchmark_controls(
    conn: &mut sqlx::PgConnection,
    tenant_id: Uuid,
) -> Result<(), SeedError> {
    let suite_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM benchmark_suite WHERE tenant_id = $1 AND slug = 'verified50-v1'",
    )
    .bind(tenant_id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or(SeedError::Missing("benchmark_suite", "verified50-v1"))?;

    let instances: Vec<(String,)> = sqlx::query_as(
        "SELECT instance_id FROM benchmark_instance
          WHERE tenant_id = $1 AND suite_id = $2
          ORDER BY instance_id
          LIMIT 8",
    )
    .bind(tenant_id)
    .bind(suite_id)
    .fetch_all(&mut *conn)
    .await?;
    if instances.len() < 8 {
        return Err(SeedError::Missing(
            "benchmark_instance",
            "eight suite instances",
        ));
    }

    // A second suite carries the all-cases metric. A single promoted baseline cannot serve both
    // the existing revert (baseline 7/8) and a coverage keep (the baseline must resolve few
    // cases), so this one is seeded separately. Its eight instances are copied from the same
    // seed document, and its `created_at` is fixed in the past so the suite picker still defaults
    // to `verified50-v1`; the screen test selects this suite explicitly.
    let coverage_suite_id: Uuid = sqlx::query_scalar(
        "INSERT INTO benchmark_suite
             (tenant_id, slug, dataset, dataset_revision, seed_sha256, image_lock_sha256,
              swebench_version, parser_version, created_at)
         SELECT tenant_id, 'verified8-coverage', dataset, dataset_revision, seed_sha256,
                image_lock_sha256, swebench_version, parser_version,
                '2020-01-01T00:00:00Z'::timestamptz
           FROM benchmark_suite
          WHERE tenant_id = $1 AND slug = 'verified50-v1'
         ON CONFLICT (tenant_id, slug) DO UPDATE SET updated_at = now()
         RETURNING id",
    )
    .bind(tenant_id)
    .fetch_one(&mut *conn)
    .await?;
    for (instance,) in &instances {
        sqlx::query(
            "INSERT INTO benchmark_instance
                 (tenant_id, suite_id, instance_id, repo, base_commit, image, problem_statement,
                  oracle_files, gold_patch, test_patch, fail_to_pass, pass_to_pass, eval_script,
                  parser)
             SELECT tenant_id, $2, instance_id, repo, base_commit, image, problem_statement,
                    oracle_files, gold_patch, test_patch, fail_to_pass, pass_to_pass, eval_script,
                    parser
               FROM benchmark_instance
              WHERE tenant_id = $1 AND suite_id = $3 AND instance_id = $4
             ON CONFLICT (suite_id, instance_id) DO NOTHING",
        )
        .bind(tenant_id)
        .bind(coverage_suite_id)
        .bind(suite_id)
        .bind(instance)
        .execute(&mut *conn)
        .await?;
    }

    // A conveyor run pins a real capability agent (the schema refuses `arm='conveyor'` on a
    // `suite` subject), so the fixture owns one. It is also what the screen's candidate picker
    // lists, so the dev screen is not empty.
    let capability_id: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, 'improvement', 'Kata improvement', 'active')
         ON CONFLICT (tenant_id, code) DO UPDATE SET updated_at = now()
         RETURNING id",
    )
    .bind(tenant_id)
    .fetch_one(&mut *conn)
    .await?;
    let agent_id: Uuid = sqlx::query_scalar(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, status, model_ref, prompt_ref, max_iterations,
              timeout_secs)
         VALUES ($1, $2, 'improvement-agent', 'tool_agent', 'active', 'local-llm',
                 'agent@1', 20, 300)
         ON CONFLICT (tenant_id, key) DO UPDATE SET updated_at = now()
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(capability_id)
    .fetch_one(&mut *conn)
    .await?;

    struct SeededRun<'a> {
        id: &'a str,
        suite_id: Uuid,
        case_prefix: &'a str,
        arm: &'a str,
        label: &'a str,
        agent: Option<Uuid>,
        resolved: i32,
        /// Cases the producer never attempted: withheld from the graded denominator, counted as
        /// unresolved by the all-cases metric.
        withheld: i32,
        control_ok: Option<bool>,
        verdict: Option<&'a str>,
        of_run: Option<Uuid>,
        note: Option<&'a str>,
        /// The run options; `verdict_metric` selects the metric the improvement job recorded.
        options: serde_json::Value,
    }

    const BASELINE: &str = "0195f4c0-0000-7000-8000-000000000003";
    let baseline = Uuid::parse_str(BASELINE).expect("the seeded baseline id is a uuid");
    const COVERAGE_BASELINE: &str = "0195f4c0-0000-7000-8000-000000000006";
    let coverage_baseline =
        Uuid::parse_str(COVERAGE_BASELINE).expect("the coverage baseline id is a uuid");
    // Baseline 7/8; the revert candidate 0/8 (7 baseline-only, p = 0.015625); the inconclusive
    // candidate 6/8 (1 baseline-only, p = 1.0).
    //
    // The coverage suite is the all-cases fixture: its baseline grades 2 (2 resolved, 6
    // `no_attempt` withheld) and its candidate grades and resolves 8, so the graded view is
    // unchanged while the all-cases view is a significant keep (6 a-only, p = 0.03125).
    let runs = [
        SeededRun {
            id: "0195f4c0-0000-7000-8000-000000000001",
            suite_id,
            case_prefix: "0195f4c1-0000-7000-8000-",
            arm: "gold",
            label: "gold",
            agent: None,
            resolved: 8,
            withheld: 0,
            control_ok: Some(true),
            verdict: None,
            of_run: None,
            note: None,
            options: serde_json::json!({}),
        },
        SeededRun {
            id: "0195f4c0-0000-7000-8000-000000000002",
            suite_id,
            case_prefix: "0195f4c2-0000-7000-8000-",
            arm: "empty",
            label: "empty",
            agent: None,
            resolved: 0,
            withheld: 0,
            control_ok: Some(true),
            verdict: None,
            of_run: None,
            note: None,
            options: serde_json::json!({}),
        },
        SeededRun {
            id: BASELINE,
            suite_id,
            case_prefix: "0195f4c3-0000-7000-8000-",
            arm: "conveyor",
            label: "conveyor-oracle-files",
            agent: Some(agent_id),
            resolved: 7,
            withheld: 0,
            control_ok: None,
            verdict: None,
            of_run: None,
            note: None,
            options: serde_json::json!({}),
        },
        SeededRun {
            id: "0195f4c0-0000-7000-8000-000000000004",
            suite_id,
            case_prefix: "0195f4c4-0000-7000-8000-",
            arm: "conveyor",
            label: "conveyor-oracle-files",
            agent: Some(agent_id),
            resolved: 0,
            withheld: 0,
            control_ok: None,
            verdict: Some("revert"),
            of_run: Some(baseline),
            note: Some("p = 0.0156 with a negative delta (7 baseline-only vs 0)"),
            options: serde_json::json!({}),
        },
        SeededRun {
            id: "0195f4c0-0000-7000-8000-000000000005",
            suite_id,
            case_prefix: "0195f4c5-0000-7000-8000-",
            arm: "conveyor",
            label: "conveyor-oracle-files",
            agent: Some(agent_id),
            resolved: 6,
            withheld: 0,
            control_ok: None,
            verdict: Some("inconclusive"),
            of_run: Some(baseline),
            note: Some("p = 1.0000 is not below 0.05: the candidate has not moved the result"),
            options: serde_json::json!({}),
        },
        SeededRun {
            id: COVERAGE_BASELINE,
            suite_id: coverage_suite_id,
            case_prefix: "0195f4c6-0000-7000-8000-",
            arm: "conveyor",
            label: "conveyor-oracle-files",
            agent: Some(agent_id),
            resolved: 2,
            withheld: 6,
            control_ok: None,
            verdict: None,
            of_run: None,
            note: None,
            options: serde_json::json!({}),
        },
        SeededRun {
            id: "0195f4c0-0000-7000-8000-000000000007",
            suite_id: coverage_suite_id,
            case_prefix: "0195f4c7-0000-7000-8000-",
            arm: "conveyor",
            label: "conveyor-oracle-files",
            agent: Some(agent_id),
            resolved: 8,
            withheld: 0,
            control_ok: None,
            verdict: Some("keep"),
            of_run: Some(coverage_baseline),
            note: Some("all-cases p = 0.0313 (a-only 6, b-only 0); the graded view is unchanged"),
            options: serde_json::json!({"verdict_metric": "all_cases"}),
        },
    ];
    for run in runs {
        let mut counts = serde_json::json!({
            "resolved": run.resolved,
            "unresolved": 8 - run.resolved - run.withheld,
        });
        if run.withheld > 0 {
            counts["withheld"] = serde_json::json!(run.withheld);
        }
        let subject_kind = if run.agent.is_some() {
            "capability_agent"
        } else {
            "suite"
        };
        sqlx::query(
            "INSERT INTO benchmark_run
                 (id, tenant_id, suite_id, arm, subject_kind, capability_agent_id, label, model,
                  status, n, n_graded, n_resolved, n_no_attempt, counts, control_ok,
                  improvement_verdict, improvement_of_run_id, improvement_note, last_polled_at,
                  started_at, finished_at, environment, options, created_at, updated_at)
             VALUES ($1::uuid, $2, $3, $4, $5, $6::uuid, $7, 'local-llm', 'succeeded',
                     8, $8, $9, $10, $11, $12, $13, $14::uuid, $15,
                     now() - interval '2 hours', now() - interval '3 hours',
                     now() - interval '2 hours', '{}', $16,
                     now() - interval '3 hours', now() - interval '2 hours')
             ON CONFLICT (id) DO NOTHING",
        )
        .bind(run.id)
        .bind(tenant_id)
        .bind(run.suite_id)
        .bind(run.arm)
        .bind(subject_kind)
        .bind(run.agent)
        .bind(run.label)
        .bind(8 - run.withheld)
        .bind(run.resolved)
        .bind(run.withheld)
        .bind(&counts)
        .bind(run.control_ok)
        .bind(run.verdict)
        .bind(run.of_run)
        .bind(run.note)
        .bind(&run.options)
        .execute(&mut *conn)
        .await?;

        for (index, (instance,)) in instances.iter().enumerate() {
            let case_id = format!("{}{:012}", run.case_prefix, index + 1);
            let index = index as i32;
            // A withheld case is a producer that never attempted: `no_attempt` with a pending
            // verdict, so the graded read (resolved/unresolved) drops it while the all-cases read
            // counts it as unresolved.
            let (produce_status, verdict) = if index < run.resolved {
                ("ok", "resolved")
            } else if index < 8 - run.withheld {
                ("ok", "unresolved")
            } else {
                ("no_attempt", "pending")
            };
            sqlx::query(
                "INSERT INTO benchmark_case
                     (id, tenant_id, benchmark_run_id, instance_id, produce_status, attempts,
                      verdict, seconds, detail, created_at, updated_at)
                 VALUES ($1::uuid, $2, $3::uuid, $4, $5, 1, $6,
                         $7::numeric, '{}', now() - interval '3 hours', now() - interval '2 hours')
                 ON CONFLICT (id) DO NOTHING",
            )
            .bind(&case_id)
            .bind(tenant_id)
            .bind(run.id)
            .bind(instance)
            .bind(produce_status)
            .bind(verdict)
            .bind(45.0 + f64::from(index) * 17.5)
            .execute(&mut *conn)
            .await?;
        }
    }

    // The promoted baselines the trend reads; re-setting the same row is idempotent.
    sqlx::query(
        "UPDATE benchmark_suite
            SET baseline_run_id = $3::uuid, updated_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant_id)
    .bind(suite_id)
    .bind(BASELINE)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "UPDATE benchmark_suite
            SET baseline_run_id = $3::uuid, updated_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant_id)
    .bind(coverage_suite_id)
    // Bind the text form, exactly as the promoted-baseline update above: the two statements are
    // identical SQL, so a cached prepared statement prepared for a `&str` must not receive a
    // `Uuid`'s binary bytes (the coverage id's second byte is 0x95, which UTF-8 rejects).
    .bind(COVERAGE_BASELINE)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// One eval instrument (version, six cases, two metrics, a drawn split, one approved and one
/// pending sign-off), one completed baseline run with a result per case, and one planned climb.
async fn seed_eval(
    conn: &mut sqlx::PgConnection,
    tenant: TenantId,
    tenant_id: Uuid,
    alice: Uuid,
) -> Result<(), SeedError> {
    const EVAL_ID: &str = "0195f4d0-0000-7000-8000-000000000001";
    const VERSION_ID: &str = "0195f4d0-0000-7000-8000-000000000002";
    const RUN_ID: &str = "0195f4d0-0000-7000-8000-000000000003";
    const CLIMB_ID: &str = "0195f4d0-0000-7000-8000-000000000004";

    let cases: [(&str, &str, &str); 6] = [
        (
            "refund duplicate",
            "payments",
            "When a customer is charged twice for one order, find the duplicate and say how you would refund it.",
        ),
        (
            "webhook ordering",
            "payments",
            "Two webhooks for the same event arrive out of order. Explain how you decide which one wins.",
        ),
        (
            "retry storm",
            "infra",
            "A retry storm doubles traffic every minute. Name the first mitigation and why it comes first.",
        ),
        (
            "audit actor kind",
            "security",
            "An audit row must name the actor kind. Which kinds are legal and which one is missing?",
        ),
        (
            "idempotent replay",
            "payments",
            "A request is replayed with the same idempotency key. What must the server return?",
        ),
        (
            "held-out split",
            "infra",
            "Why must a test split stay unknown while the method is being tuned?",
        ),
    ];

    sqlx::query(
        "INSERT INTO eval
             (id, tenant_id, name, purpose, subject_kind, entry_action, model_ref, prompt_ref,
              inputs_schema, trace_source, status, current_version_id, created_by, created_at,
              updated_at)
         VALUES ($1::uuid, $2, 'bug-fix judge',
                 'Does the flow choose a correct, grounded fix?',
                 'completions', 'inference.chat', 'local-llm', 'agent@1',
                 '{}', 'synthesized', 'draft', $3::uuid, $4,
                 now() - interval '1 day', now() - interval '1 day')
         ON CONFLICT (id) DO NOTHING",
    )
    .bind(EVAL_ID)
    .bind(tenant_id)
    .bind(VERSION_ID)
    .bind(alice)
    .execute(&mut *conn)
    .await?;

    // `digest` is NOT NULL with no default: seed a placeholder, then replace it with the store's
    // own digest after the instrument's rows exist, so readiness and the sign-off tab agree.
    sqlx::query(
        "INSERT INTO eval_version
             (id, tenant_id, eval_id, version, digest, prices, harness_paths, created_by,
              created_at)
         VALUES ($1::uuid, $2, $3::uuid, 1, 'seed-placeholder',
                 '{\"input\": 3, \"output\": 15}', '{}', $4, now() - interval '1 day')
         ON CONFLICT (id) DO NOTHING",
    )
    .bind(VERSION_ID)
    .bind(tenant_id)
    .bind(EVAL_ID)
    .bind(alice)
    .execute(&mut *conn)
    .await?;

    for (ordinal, (_component, tag, input)) in cases.iter().enumerate() {
        let case_id = format!("0195f4d1-0000-7000-8000-{:012}", ordinal + 1);
        sqlx::query(
            "INSERT INTO eval_case
                 (id, tenant_id, version_id, ordinal, input, tags, source, gold_provenance,
                  split, created_at, updated_at)
             VALUES ($1::uuid, $2, $3::uuid, $4, $5, ARRAY[$6]::text[], 'handwritten',
                     'human_written', 'none', now() - interval '1 day',
                     now() - interval '1 day')
             ON CONFLICT (id) DO NOTHING",
        )
        .bind(&case_id)
        .bind(tenant_id)
        .bind(VERSION_ID)
        .bind(ordinal as i32)
        .bind(*input)
        .bind(*tag)
        .execute(&mut *conn)
        .await?;
    }

    for (ordinal, (key, role, kind, label, grader_kind, grader)) in [
        (
            "correct",
            "quality",
            "binary",
            "correct",
            "programmatic",
            serde_json::json!({"expect": "exact"}),
        ),
        (
            "grounded",
            "quality",
            "judge",
            "grounded",
            "rubric",
            serde_json::json!({}),
        ),
    ]
    .into_iter()
    .enumerate()
    {
        sqlx::query(
            "INSERT INTO eval_metric
                 (id, tenant_id, version_id, key, role, kind, better, label, grader_kind,
                  grader, rubric, ordinal, created_at)
             VALUES ($1::uuid, $2, $3::uuid, $4, $5, $6, 'higher', $7, $8, $9,
                     'The answer names the right fix and the evidence it relies on.', $10,
                     now() - interval '1 day')
             ON CONFLICT (id) DO NOTHING",
        )
        .bind(format!("0195f4d2-0000-7000-8000-{:012}", ordinal + 1))
        .bind(tenant_id)
        .bind(VERSION_ID)
        .bind(key)
        .bind(role)
        .bind(kind)
        .bind(label)
        .bind(grader_kind)
        .bind(grader)
        .bind(ordinal as i32)
        .execute(&mut *conn)
        .await?;
    }

    // The instrument digest, from the store's one implementation (never re-implemented here).
    let digest = crate::eval::version_digest_tx(
        &mut *conn,
        tenant,
        Uuid::parse_str(VERSION_ID).map_err(|error| SeedError::Eval(error.to_string()))?,
    )
    .await
    .map_err(|error| SeedError::Eval(error.to_string()))?;
    sqlx::query("UPDATE eval_version SET digest = $2 WHERE tenant_id = $1 AND id = $3::uuid")
        .bind(tenant_id)
        .bind(&digest)
        .bind(VERSION_ID)
        .execute(&mut *conn)
        .await?;

    // Draw and lock the split exactly as `evals.draw_split` does (same seed = the digest).
    let split_sha: Option<String> = sqlx::query_scalar(
        "SELECT split_sha256 FROM eval_version WHERE tenant_id = $1 AND id = $2::uuid",
    )
    .bind(tenant_id)
    .bind(VERSION_ID)
    .fetch_one(&mut *conn)
    .await?;
    if split_sha.is_none() {
        let rows = crate::eval::cases_for_split_tx(
            &mut *conn,
            tenant,
            Uuid::parse_str(VERSION_ID).map_err(|error| SeedError::Eval(error.to_string()))?,
        )
        .await
        .map_err(|error| SeedError::Eval(error.to_string()))?;
        let split_cases: Vec<conveyor_domain::eval::SplitCase<'_>> = rows
            .iter()
            .map(|(id, tags)| conveyor_domain::eval::SplitCase {
                id: *id,
                tags: tags.as_slice(),
            })
            .collect();
        let assignment = conveyor_domain::eval::draw_split(&split_cases, 0.7, digest.as_bytes())
            .map_err(|error| SeedError::Eval(error.to_string()))?;
        crate::eval::lock_split_tx(
            &mut *conn,
            tenant,
            Uuid::parse_str(VERSION_ID).map_err(|error| SeedError::Eval(error.to_string()))?,
            &assignment.split_sha256,
            &assignment.per_case,
        )
        .await
        .map_err(|error| SeedError::Eval(error.to_string()))?;
    }

    // Both sign-off rows: `eval_inputs` approved (so the tab shows a real decision), and
    // `eval_grading` pending (so Run start refuses and names the gate).
    for (id, gate, status) in [
        (
            "0195f4d3-0000-7000-8000-000000000001",
            "eval_inputs",
            "approved",
        ),
        (
            "0195f4d3-0000-7000-8000-000000000002",
            "eval_grading",
            "pending",
        ),
    ] {
        sqlx::query(
            "INSERT INTO approval
                 (id, tenant_id, eval_id, gate, kind, status, required_decisions, requested_by,
                  meta, created_at, updated_at)
             VALUES ($1::uuid, $2, $3::uuid, $4, 'eval', $5, 1, $6,
                     jsonb_build_object('artifact_sha256', $7, 'ask', $8),
                     now() - interval '20 hours', now() - interval '20 hours')
             ON CONFLICT (id) DO UPDATE
                 SET meta = EXCLUDED.meta, status = EXCLUDED.status, updated_at = now()",
        )
        .bind(id)
        .bind(tenant_id)
        .bind(EVAL_ID)
        .bind(gate)
        .bind(status)
        .bind(alice)
        .bind(&digest)
        .bind(match gate {
            "eval_inputs" => "The six cases and their golds are the instrument to measure.",
            _ => "The grading rubric is the instrument; approve it to run.",
        })
        .execute(&mut *conn)
        .await?;
    }
    // The grading gate is the fixture's open question. A re-seed resets its status, so any
    // decision a previous session recorded must go too — a pending gate with a decision row
    // is a state the product cannot produce, and it would refuse the next approve as
    // AlreadyDecided.
    sqlx::query(
        "DELETE FROM approval_decision
          WHERE tenant_id = $1 AND approval_id = '0195f4d3-0000-7000-8000-000000000002'::uuid",
    )
    .bind(tenant_id)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "INSERT INTO approval_decision
             (id, tenant_id, approval_id, approver_id, decision, note, decided_by_kind, created_at)
         VALUES ('0195f4d4-0000-7000-8000-000000000001'::uuid, $1,
                 '0195f4d3-0000-7000-8000-000000000001'::uuid, $2, 'approve',
                 'the inputs are the instrument', 'human', now() - interval '19 hours')
         ON CONFLICT (id) DO NOTHING",
    )
    .bind(tenant_id)
    .bind(alice)
    .execute(&mut *conn)
    .await?;

    // One completed baseline run and a result per case. The run is a record of what a driver
    // produced; it does not require the instrument to be ready now (the gate is on start).
    sqlx::query(
        "INSERT INTO eval_run
             (id, tenant_id, eval_id, version_id, variant, round, mode, reps, case_count,
              status, environment, summary, started_at, finished_at, created_at)
         VALUES ($1::uuid, $2, $3::uuid, $4::uuid, 'baseline', 0, 'full', 1, 6, 'complete',
                 '{}', '{}', now() - interval '50 minutes', now() - interval '40 minutes',
                 now() - interval '55 minutes')
         ON CONFLICT (id) DO NOTHING",
    )
    .bind(RUN_ID)
    .bind(tenant_id)
    .bind(EVAL_ID)
    .bind(VERSION_ID)
    .execute(&mut *conn)
    .await?;

    let scores = [
        (1.0_f64, 0.9_f64),
        (0.0, 0.4),
        (1.0, 1.0),
        (0.5, 0.7),
        (1.0, 0.8),
        (0.0, 0.3),
    ];
    for (ordinal, (correct, grounded)) in scores.iter().enumerate() {
        let case_id = format!("0195f4d1-0000-7000-8000-{:012}", ordinal + 1);
        let result_id = format!("0195f4d5-0000-7000-8000-{:012}", ordinal + 1);
        sqlx::query(
            "INSERT INTO eval_case_result
                 (id, tenant_id, eval_run_id, case_id, rep, status, grade, explanation, model,
                  usage, latency_ms, tool_calls, created_at)
             VALUES ($1::uuid, $2, $3::uuid, $4::uuid, 0, 'ok', $5, '{}',
                     'local-llm', $6, $7, 0, now() - interval '45 minutes')
             ON CONFLICT (id) DO NOTHING",
        )
        .bind(&result_id)
        .bind(tenant_id)
        .bind(RUN_ID)
        .bind(&case_id)
        .bind(serde_json::json!({"correct": correct, "grounded": grounded}))
        .bind(serde_json::json!({
            "prompt_tokens": 1200 + ordinal * 90,
            "completion_tokens": 280 + ordinal * 20,
            "total_tokens": 1480 + ordinal * 110
        }))
        .bind(2200 + (ordinal as i32) * 300)
        .execute(&mut *conn)
        .await?;
    }

    sqlx::query(
        "INSERT INTO eval_climb
             (id, tenant_id, eval_id, version_id, goal, direction, reps, stopping, plateau_k,
              max_rounds, delta, off_limits, approve_each_round, current_round, status,
              created_by, created_at, updated_at)
         VALUES ($1::uuid, $2, $3::uuid, $4::uuid,
                 '{\"target\": \"correct\", \"direction\": \"higher\", \"hold\": [], \"lever\": 0}',
                 'higher', 1, 'plateau', 3, 10, 0.05, ARRAY['grading'], true, 0, 'planned',
                 $5, now() - interval '18 hours', now() - interval '18 hours')
         ON CONFLICT (id) DO NOTHING",
    )
    .bind(CLIMB_ID)
    .bind(tenant_id)
    .bind(EVAL_ID)
    .bind(VERSION_ID)
    .bind(alice)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// One seat per agent room in the game's building, in `building.json` order.
/// The ids and names mirror `crates/walk-game/data/building.json` (its room ids are
/// stable slugs); the game joins a figure to its seat by `meta.station`, never by name.
const GAME_SEATS: [(&str, &str, &str); 72] = [
    ("ceo", "Ada Chen", "CEO"),
    ("bmc", "Jonas Beck", "Chief strategy officer"),
    ("om", "Mira Shah", "Chief operating officer"),
    ("gtm", "Ivo Klein", "Chief commercial officer"),
    ("cfo", "Noor Park", "Chief financial officer"),
    ("senior", "Lena Vale", "Senior operations director"),
    ("ea", "Pavel Lin", "Chief enterprise architect"),
    ("board", "Aya Silva", "Architecture Board chair"),
    ("lead0", "Nora Reed", "Finance director"),
    ("lead1", "Milo Hart", "HR director"),
    ("lead2", "Eli Novak", "Marketing director"),
    ("lead3", "Sofia Moss", "IT Operations director"),
    ("lead4", "Omar Hale", "Sales director"),
    ("lead5", "Liv Moreau", "Procurement director"),
    ("lead6", "Ari Kim", "R&D Management director"),
    ("lead7", "Leon Costa", "Product Management director"),
    ("lead8", "Eva Meyer", "Legal director"),
    ("ccmo", "Sam Lake", "Central change director"),
    (
        "pf0",
        "Iris Cole",
        "Portfolio manager · Enterprise development",
    ),
    (
        "pmo0",
        "Max Solis",
        "Portfolio office lead · Enterprise development",
    ),
    ("pf1", "Nia Ellis", "Portfolio manager · Service excellence"),
    (
        "pmo1",
        "Theo Wynn",
        "Portfolio office lead · Service excellence",
    ),
    ("ko", "Lea West", "Head of Kata"),
    ("staff1", "Ravi Sen", "HR partner"),
    ("staff0", "Mika Frost", "Finance specialist"),
    ("staff2", "Jules Day", "Marketing specialist"),
    ("staff4", "Alia Moon", "Sales specialist"),
    ("staff5", "Bo Grant", "Procurement specialist"),
    ("pm0", "June Fox", "Programme manager · Market intelligence"),
    (
        "pgmo0",
        "Remy Stone",
        "Programme office lead · Market intelligence",
    ),
    ("pm1", "Tara Ng", "Programme manager · Service reliability"),
    (
        "pgmo1",
        "Kai Ford",
        "Programme office lead · Service reliability",
    ),
    ("km", "Anya Liu", "Kata manager"),
    ("it0", "Bram King", "Security lead"),
    ("it1", "Zoe Mills", "Incidents lead"),
    ("it2", "Otto Lang", "Requests lead"),
    ("it3", "Maya Cruz", "Monitoring lead"),
    ("it4", "Leo Finch", "Standards management lead"),
    ("it5", "Rosa Pace", "Domain architecture lead"),
    ("it6", "Ezra Long", "Solution architecture lead"),
    (
        "project0",
        "Jin Park",
        "Project manager · Audience research",
    ),
    (
        "project1",
        "Liv Bell",
        "Project manager · Delivery assurance",
    ),
    ("coach", "Ida Dune", "Kanban coach"),
    ("op0", "Teo Gray", "Business analysis agent"),
    ("op1", "Amal Ray", "Administration agent"),
    ("op2", "Zara Lane", "Work processing agent"),
    ("op3", "Hugo Marsh", "Security analysis agent"),
    ("op4", "Pia Field", "Incident triage agent"),
    ("op5", "Luca Nash", "Request fulfilment agent"),
    ("op6", "Uma Page", "Telemetry analysis agent"),
    ("op7", "Tess May", "Standards review agent"),
    ("op8", "Jae Hill", "Domain modelling agent"),
    ("op9", "Lily Banks", "Solution design agent"),
    ("customer", "Cora Lane", "Customer"),
    ("team0", "Nico Moss", "Research team coordinator"),
    ("team1", "Finn Birch", "Media & analysis team coordinator"),
    ("team2", "Rae Cruz", "Engineering team coordinator"),
    ("run", "Mara Lane", "Run observer"),
    ("svc", "Nils Holm", "Service owner"),
    ("queue", "Devi Tran", "Runtime operator"),
    ("ns", "Alex Chen", "Cluster operator"),
    ("pod", "Sana Ford", "Workload operator"),
    ("node", "Tom Lake", "Node observer"),
    ("host", "Noa May", "Hardware steward"),
    ("os", "Mai Lane", "OS administrator"),
    ("disk", "Kai Day", "Hardware observer"),
    (
        "lab6",
        "Lin Moss",
        "Improvement engineer · Application intelligence",
    ),
    (
        "lab7",
        "Ada Chen 1",
        "Improvement engineer · Cluster intelligence",
    ),
    (
        "lab8",
        "Jonas Beck 1",
        "Improvement engineer · Hardware intelligence",
    ),
    ("cellWP-101", "Mira Shah 1", "Work package lead · WP-101"),
    ("cellWP-102", "Ivo Klein 1", "Work package lead · WP-102"),
    ("cellWP-103", "Noor Park 1", "Work package lead · WP-103"),
];

/// The GEMBA-WALK game fixtures (#1970): one seat per agent room and one meeting type.
///
/// The game (`crates/walk-game`) is a surface over the record: a figure in a room joins to
/// the tenant's seat whose `meta.station` names that room, and a board lane convenes a
/// meeting under a type the tenant already has. Without these rows the game can show the
/// building but cannot ask a colleague a question or convene from a lane.
///
/// The seat model follows the org's own uniqueness rule: `uq_position` is
/// (tenant, chain, scope, scope ids, job, parent) with NULLS NOT DISTINCT, so tenant-scoped
/// seats are told apart only by their `job_id` — each agent's seat *is* the agent's job
/// (`PositionCreateIn` §4.2). The fixture therefore seeds one industry, then the 71
/// `job_catalogue` rows (job_key = the room slug normalised to the catalogue's format),
/// then the 71 seats that reference them, staffed by the dev user: a vacant seat refuses
/// messages by design, and the colleague threads post to these seats.
///
/// Idempotent: fixed ids and `ON CONFLICT DO NOTHING`; a second `--dev-seed` changes nothing.
async fn seed_game_world(pool: &PgPool) -> Result<(), SeedError> {
    let tenant_id: Uuid = sqlx::query_scalar("SELECT id FROM tenant WHERE slug = 'dev-a'")
        .fetch_optional(pool)
        .await?
        .ok_or(SeedError::Missing("tenant", "dev-a"))?;

    // The tenant tables are row-level-security scoped to `app.current_tenant`: the writes run
    // in one scoped transaction, the way every other seed function does. Written straight at
    // the pool they fail the policy (measured: s07_seed red with 42501 on meeting_type).
    let mut tx = begin_scoped(pool, TenantId::from_uuid(tenant_id)?).await?;

    // The board lane's "Convene" action names this key; a tenant without the type could
    // only schedule with a full policy, which a game form cannot type.
    sqlx::query(
        "INSERT INTO meeting_type
             (id, tenant_id, key, name, purpose, status, version)
         VALUES ('0195f4e0-0000-7000-8000-000000000001'::uuid, $1, 'decision_review',
                 'Decision review', 'A forum that decides a card''s next step', 'active', 1)
         ON CONFLICT (tenant_id, key, version) DO NOTHING",
    )
    .bind(tenant_id)
    .execute(&mut *tx)
    .await?;

    // Every job belongs to an industry; the game's roster is the tenant's internal operations.
    sqlx::query(
        "INSERT INTO industry
             (id, tenant_id, key, name, status, meta, version)
         VALUES ('0195f4e3-0000-7000-8000-000000000001'::uuid, $1, 'internal',
                 'Internal operations', 'active', '{}'::jsonb, 1)
         ON CONFLICT (id) DO NOTHING",
    )
    .bind(tenant_id)
    .execute(&mut *tx)
    .await?;

    // The seats are staffed by the dev user so the message flow works end to end: a vacant
    // seat — no holder, no binding — refuses messages by design (`Vacant` in the
    // collaboration store), and the game's colleague threads post to exactly these seats.
    // The production hiring pipeline that binds agents to seats is out of the game's scope;
    // reusing the dev user seeds the staffed state without inventing users. The conflict
    // clause converges an existing dev database onto the staffed seat on a re-run.
    let holder: Uuid =
        sqlx::query_scalar("SELECT id FROM app_user WHERE oidc_subject = 'dev:alice'")
            .fetch_optional(&mut *tx)
            .await?
            .ok_or(SeedError::Missing("app_user", "dev:alice"))?;

    for (n, (room, agent, role)) in GAME_SEATS.iter().enumerate() {
        // The job_key must match `^[a-z][a-z0-9_]{1,63}$`, so the room slug is normalised
        // (`cellWP-101` -> `cellwp_101`); `meta.station` keeps the ORIGINAL slug — the game
        // joins a figure to its seat by the room id building.json gives.
        let job_key = room.to_lowercase().replace('-', "_");
        let job_id = format!("0195f4e2-0000-7000-8000-{:012x}", n + 1);
        sqlx::query(
            "INSERT INTO job_catalogue
                 (id, tenant_id, job_key, industry_id, family, title, status, definition,
                  meta, version)
             VALUES ($1::uuid, $2, $3,
                     '0195f4e3-0000-7000-8000-000000000001'::uuid, 'game', $4, 'active',
                     '{}'::jsonb, '{}'::jsonb, 1)
             ON CONFLICT (tenant_id, industry_id, job_key) DO NOTHING",
        )
        .bind(job_id.clone())
        .bind(tenant_id)
        .bind(job_key)
        .bind(agent)
        .execute(&mut *tx)
        .await?;

        let id = format!("0195f4e1-0000-7000-8000-{:012x}", n + 1);
        sqlx::query(
            "INSERT INTO position
                 (id, tenant_id, chain, scope_kind, title, status, meta, job_id,
                  holder_user_id, version)
             VALUES ($1::uuid, $2, 'line', 'tenant', $3, 'active',
                     jsonb_build_object('station', $4, 'role', $5), $6::uuid, $7::uuid, 1)
             ON CONFLICT (id) DO UPDATE SET holder_user_id = EXCLUDED.holder_user_id",
        )
        .bind(id)
        .bind(tenant_id)
        .bind(agent)
        .bind(room)
        .bind(role)
        .bind(job_id)
        .bind(holder)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(())
}

/// The default board template: one lane per `list.kind`, in lifecycle order.
pub const DEFAULT_BOARD_TEMPLATE: [&str; 5] = ["intake", "active", "waiting", "done", "archive"];

/// Insert the catalogue rows development needs, for every dev tenant.
///
/// Idempotent: every statement is `ON CONFLICT DO NOTHING`, so a second `--dev-seed` leaves
/// the rows byte-identical (the licence row in [`dev`] is the one deliberate exception).
///
/// It seeds three things, not one, because the first is unusable without the others:
///
/// 1. the worked `delivery` `project_type` row — its label and `meta` are read from the
///    embedded export, so the dev seed and `migrate --seed` cannot drift apart (S03 §5, S07);
/// 2. the `feature` and `bug` `card_type` rows the delivery matrix is keyed by — a matrix whose
///    card types do not exist denies every move, and `cards.create` could not name a type;
/// 3. the `standard` `board_template` row whose `meta.lists` is the five lane kinds
///    (`projects.create` creates exactly these lanes).
pub async fn catalogue(pool: &PgPool) -> Result<(), SeedError> {
    let export = catalogue_export()?;
    let delivery = export
        .entries
        .iter()
        .find(|entry| entry.kind == "project_type" && entry.code == "delivery")
        .ok_or_else(|| SeedError::Missing("catalogue_entry", "project_type/delivery"))?;
    let template = serde_json::json!({ "lists": DEFAULT_BOARD_TEMPLATE });
    for (slug, _) in DEV_TENANTS {
        // A test fixture may seed only one of the two dev tenants; an absent one is skipped,
        // not an error (the seed is idempotent, not mandatory).
        let Some(tenant_id): Option<Uuid> =
            sqlx::query_scalar("SELECT id FROM tenant WHERE slug = $1")
                .bind(slug)
                .fetch_optional(pool)
                .await?
        else {
            continue;
        };
        let tenant = TenantId::from_uuid(tenant_id)?;
        let mut tx = begin_scoped(pool, tenant).await?;

        sqlx::query(
            "INSERT INTO catalogue_entry (tenant_id, kind, code, label, meta, sort)
             VALUES ($1, 'project_type', $2, $3, $4, $5)
             ON CONFLICT (tenant_id, kind, code) DO NOTHING",
        )
        .bind(tenant_id)
        .bind(&delivery.code)
        .bind(&delivery.label)
        .bind(&delivery.meta)
        .bind(delivery.sort)
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            "INSERT INTO catalogue_entry (tenant_id, kind, code, label, meta, sort)
             VALUES ($1, 'board_template', 'standard', 'Standard board', $2, 0)
             ON CONFLICT (tenant_id, kind, code) DO NOTHING",
        )
        .bind(tenant_id)
        .bind(&template)
        .execute(&mut *tx)
        .await?;

        // `projects.create` starts every project with a `project_start_request_analysis` card
        // (S13 §5.8), so the dev/test catalogue must carry that type — a tenant seeded without it
        // cannot create a project at all.
        for (code, label) in [
            ("feature", "Feature"),
            ("bug", "Bug"),
            (
                "project_start_request_analysis",
                "Project start request analysis",
            ),
        ] {
            sqlx::query(
                "INSERT INTO card_type (tenant_id, code, label)
                 VALUES ($1, $2, $3)
                 ON CONFLICT (tenant_id, code) DO NOTHING",
            )
            .bind(tenant_id)
            .bind(code)
            .bind(label)
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;
        // SPEC D27: every seeded tenant gets the built-in prompt catalogue, so a fresh dev
        // database can run a resolved executor (and the copilot) without a manual seed.
        prompts_for_tenant(pool, tenant_id).await?;
    }
    Ok(())
}

/// One built-in prompt section.
struct PromptSeedSection {
    /// 1-based order within the recipe.
    position: i32,
    /// `prompt_section.source_kind`.
    source_kind: &'static str,
    /// A required section refuses a compile with no source.
    required: bool,
    /// Literal text for a `system` section; empty for rendered kinds.
    template: &'static str,
}

/// One built-in prompt recipe.
struct PromptSeed {
    /// `prompt.key`.
    key: &'static str,
    /// `prompt.version`.
    version: i32,
    /// `prompt.status`: `active` for the shipped defaults, `draft` for a proposed next version.
    status: &'static str,
    /// `prompt.title`.
    title: &'static str,
    /// Whole-prompt character ceiling (`prompt.budget_chars`); `None` is unbounded.
    budget_chars: Option<i32>,
    /// Sections in recipe order.
    sections: &'static [PromptSeedSection],
}

/// The built-in prompt catalogue (SPEC D27).
///
/// `system` sections carry their text; the other kinds are rendered from a run's facts, so their
/// template is empty. `agent@1` makes the process and capability components required — an
/// executor that cannot see its step or its capability must refuse before it spends a call — and
/// leaves the role, knowledge, memory and card optional, because a run may have none of them.
///
/// `agent@1` is immutable. `agent@2` is the proposed next version, seeded as a `draft` so a tenant
/// activates it deliberately: its instruction names the memory and prior-step sections as
/// untrusted data and the recipe carries a whole-prompt character ceiling.
const BUILTIN_PROMPTS: &[PromptSeed] = &[
    PromptSeed {
        key: "copilot_system",
        version: 1,
        status: "active",
        title: "Copilot system prompt",
        budget_chars: None,
        sections: &[PromptSeedSection {
            position: 1,
            source_kind: "system",
            required: true,
            template: crate::prompts::COPILOT_SYSTEM_V1,
        }],
    },
    PromptSeed {
        key: "prompt_compact",
        version: 1,
        status: "active",
        title: "Prompt part compaction",
        budget_chars: None,
        sections: &[PromptSeedSection {
            position: 1,
            source_kind: "system",
            required: true,
            template: crate::prompts::PROMPT_COMPACT_V1,
        }],
    },
    PromptSeed {
        key: "prompt_audit",
        version: 1,
        status: "active",
        title: "Prompt audit instruction",
        budget_chars: None,
        sections: &[PromptSeedSection {
            position: 1,
            source_kind: "system",
            required: true,
            template: crate::prompts::PROMPT_AUDIT_V1,
        }],
    },
    PromptSeed {
        key: "agent",
        version: 1,
        status: "active",
        title: "Capability agent",
        budget_chars: None,
        sections: &[
            PromptSeedSection {
                position: 1,
                source_kind: "system",
                required: true,
                template: crate::prompts::AGENT_V1,
            },
            PromptSeedSection {
                position: 2,
                source_kind: "process",
                required: true,
                template: "",
            },
            PromptSeedSection {
                position: 3,
                source_kind: "capability",
                required: true,
                template: "",
            },
            // The binding's declared perspective (`capability_agent.params->>'role'`). Optional:
            // an agent that declares no role compiles exactly as before.
            PromptSeedSection {
                position: 4,
                source_kind: "role",
                required: false,
                template: "",
            },
            PromptSeedSection {
                position: 5,
                source_kind: "knowledge",
                required: false,
                template: "",
            },
            // The card's hot memory, then one digest (S21 step 3, ADR 0009). Optional: a card
            // with no memory compiles exactly as before.
            PromptSeedSection {
                position: 6,
                source_kind: "memory",
                required: false,
                template: "",
            },
            PromptSeedSection {
                position: 7,
                source_kind: "project_card",
                required: false,
                template: "",
            },
        ],
    },
    PromptSeed {
        key: "agent",
        version: 2,
        status: "draft",
        title: "Capability agent v2",
        budget_chars: Some(60_000),
        sections: &[
            PromptSeedSection {
                position: 1,
                source_kind: "system",
                required: true,
                template: crate::prompts::AGENT_V2,
            },
            PromptSeedSection {
                position: 2,
                source_kind: "process",
                required: true,
                template: "",
            },
            PromptSeedSection {
                position: 3,
                source_kind: "capability",
                required: true,
                template: "",
            },
            PromptSeedSection {
                position: 4,
                source_kind: "role",
                required: false,
                template: "",
            },
            PromptSeedSection {
                position: 5,
                source_kind: "knowledge",
                required: false,
                template: "",
            },
            PromptSeedSection {
                position: 6,
                source_kind: "memory",
                required: false,
                template: "",
            },
            PromptSeedSection {
                position: 7,
                source_kind: "project_card",
                required: false,
                template: "",
            },
        ],
    },
];

/// The seeded `agent@1` recipe's whole-prompt character ceiling: the workflow engine's default
/// prompt ceiling (`DEFAULT_MAX_PROMPT_CHARS`, `crates/workflow/src/agent.rs`). Kept separate
/// from `BUILTIN_PROMPTS` and applied when the seeded row has no explicit budget; the S21 gate
/// greps `BUILTIN_PROMPTS`'s `PromptSeedSection` literals for the required process section.
fn seeded_prompt_budget(key: &str) -> Option<i32> {
    match key {
        "agent" => Some(60_000),
        _ => None,
    }
}

/// The explicit, normalized selector JSON written for a seeded section. The stored default
/// `'{}'` is valid, but writing the normalized config makes the seeded recipe's selection
/// explicit in the row: knowledge asks for the default 8 hits (`query` absent = derive from the
/// card), memory selects the default 8 hot rows plus one digest and the run's prior steps.
fn seeded_section_selector(key: &str, source_kind: &str) -> Value {
    match (key, source_kind) {
        ("agent", "knowledge") => serde_json::json!({"top_k": 8}),
        ("agent", "memory") => serde_json::json!({
            "kinds": [],
            "limit": 8,
            "include_digest": true,
            "include_steps": true,
            "step_limit": 8,
        }),
        _ => serde_json::json!({}),
    }
}

/// Seed the built-in prompts for one tenant (SPEC D27).
///
/// Every built-in seed must carry at least one section: an empty seed is refused with
/// [`SeedError::EmptyPrompt`] before its `prompt` row is written.
///
/// Idempotent **and additive**: an existing `(key, version)` is left exactly as it is, because a
/// seed must never overwrite a tenant's prompt — the row is the truth once it exists, and a change
/// is a new version, not an edit. `ON CONFLICT DO NOTHING` also leaves a tenant's own draft of the
/// same key (`uq_prompt_draft`) untouched when seeding the proposed `agent@2` draft.
pub async fn prompts_for_tenant(pool: &PgPool, tenant_id: Uuid) -> Result<(), SeedError> {
    let tenant = TenantId::from_uuid(tenant_id)?;
    let mut tx = begin_scoped(pool, tenant).await?;
    for prompt in BUILTIN_PROMPTS {
        if prompt.sections.is_empty() {
            return Err(SeedError::EmptyPrompt(prompt.key, prompt.version));
        }
        let inserted: Option<Uuid> = sqlx::query_scalar(
            "INSERT INTO prompt (tenant_id, key, version, status, title, budget_chars)
             VALUES ($1, $2, $3, $4, $5, $6)
             ON CONFLICT DO NOTHING
             RETURNING id",
        )
        .bind(tenant_id)
        .bind(prompt.key)
        .bind(prompt.version)
        .bind(prompt.status)
        .bind(prompt.title)
        .bind(
            prompt
                .budget_chars
                .or_else(|| seeded_prompt_budget(prompt.key)),
        )
        .fetch_optional(&mut *tx)
        .await?;
        let Some(prompt_id) = inserted else {
            continue;
        };
        for section in prompt.sections {
            sqlx::query(
                "INSERT INTO prompt_section
                     (tenant_id, prompt_id, position, source_kind, required, template, selector)
                 VALUES ($1, $2, $3, $4, $5, $6, $7)",
            )
            .bind(tenant_id)
            .bind(prompt_id)
            .bind(section.position)
            .bind(section.source_kind)
            .bind(section.required)
            .bind(section.template)
            .bind(seeded_section_selector(prompt.key, section.source_kind))
            .execute(&mut *tx)
            .await?;
        }
    }
    tx.commit().await?;
    Ok(())
}

// ── S07: the checked-in catalogue export ─────────────────────────────────────────────────
/// The catalogue export, embedded at compile time so a deployment carries it even when
/// `seed/` is absent from the image. Read-only, one-time export from RM (`generated_from` in
/// the document); it is imported, never regenerated here.
const CATALOGUE_EXPORT: &str = include_str!("../../../seed/catalogue.json");

/// The document as [`CatalogueExport`]. Only the two row arrays are modelled; the header
/// fields (`version`, `generated_from`, `source_note`, `matrix_note`) are documentation and
/// serde ignores them.
#[derive(Deserialize)]
struct CatalogueDocument {
    #[serde(default)]
    card_types: Vec<CardTypeDocument>,
    #[serde(default)]
    entries: Vec<EntryDocument>,
}

#[derive(Deserialize)]
struct EntryDocument {
    kind: String,
    code: String,
    label: String,
    #[serde(default = "empty_object")]
    meta: Value,
    #[serde(default)]
    sort: i32,
    #[serde(default = "active_by_default")]
    is_active: bool,
}

#[derive(Deserialize)]
struct CardTypeDocument {
    code: String,
    label: String,
    #[serde(default = "empty_object")]
    definition: Value,
    /// The export omits `is_active` on every card type; absent means offered.
    #[serde(default = "active_by_default")]
    is_active: bool,
}

fn active_by_default() -> bool {
    true
}

fn empty_object() -> Value {
    Value::Object(serde_json::Map::new())
}

/// The parsed contents of `seed/catalogue.json`, ready for the importer.
#[derive(Clone, Debug)]
pub struct CatalogueExport {
    /// The `catalogue_entry` rows.
    pub entries: Vec<ImportEntry>,
    /// The `card_type` rows — imported FIRST, because a project type's matrix is keyed by
    /// their codes.
    pub card_types: Vec<CardTypeImport>,
}

static EXPORT: OnceLock<CatalogueExport> = OnceLock::new();

/// The embedded catalogue export, parsed once and cloned per call.
///
/// The document is a build-time constant, so a parse failure is a programming error surfaced
/// as [`SeedError::Catalogue`], never a panic and never a runtime data error.
pub fn catalogue_export() -> Result<CatalogueExport, SeedError> {
    if let Some(export) = EXPORT.get() {
        return Ok(export.clone());
    }
    let export = parse_catalogue_export()?;
    // A concurrent first caller may win the slot; both parsed the same constant, so the
    // loser's value is identical and is simply dropped.
    let _ = EXPORT.set(export.clone());
    Ok(export)
}

fn parse_catalogue_export() -> Result<CatalogueExport, SeedError> {
    let document: CatalogueDocument = serde_json::from_str(CATALOGUE_EXPORT)
        .map_err(|error| SeedError::Catalogue(error.to_string()))?;
    Ok(CatalogueExport {
        entries: document
            .entries
            .into_iter()
            .map(|entry| ImportEntry {
                kind: entry.kind,
                code: entry.code,
                label: entry.label,
                meta: entry.meta,
                sort: entry.sort,
                is_active: entry.is_active,
            })
            .collect(),
        card_types: document
            .card_types
            .into_iter()
            .map(|card_type| CardTypeImport {
                code: card_type.code,
                label: card_type.label,
                definition: card_type.definition,
                is_active: card_type.is_active,
            })
            .collect(),
    })
}

// ── S15: the capability document ─────────────────────────────────────────────────────────

/// The capability seed, embedded at compile time. The 17 rows moved here from
/// `seed/catalogue.json` in S15, because a capability is an aggregate, not a catalogue kind.
const CAPABILITY_EXPORT: &str = include_str!("../../../seed/capability.json");

#[derive(Deserialize)]
struct CapabilityDocument {
    #[serde(default)]
    capabilities: Vec<CapabilityDocumentRow>,
    #[serde(default)]
    relations: Vec<RelationDocumentRow>,
}

#[derive(Deserialize)]
struct CapabilityDocumentRow {
    code: String,
    label: String,
    #[serde(default)]
    description: String,
    #[serde(default = "draft_status")]
    status: String,
    #[serde(default = "empty_object")]
    meta: Value,
}

#[derive(Deserialize)]
struct RelationDocumentRow {
    from: String,
    to: String,
    kind: String,
}

fn draft_status() -> String {
    "draft".to_owned()
}

/// The parsed contents of `seed/capability.json`.
#[derive(Clone, Debug)]
pub struct CapabilitySeedExport {
    /// The capability rows, in document order.
    pub capabilities: Vec<CapabilityImport>,
    /// The relation edges, by capability code.
    pub relations: Vec<RelationImport>,
}

static CAPABILITY_SEED: OnceLock<CapabilitySeedExport> = OnceLock::new();

/// The embedded capability export, parsed once and cloned per call.
pub fn capability_export() -> Result<CapabilitySeedExport, SeedError> {
    if let Some(export) = CAPABILITY_SEED.get() {
        return Ok(export.clone());
    }
    let export = parse_capability_export()?;
    let _ = CAPABILITY_SEED.set(export.clone());
    Ok(export)
}

fn parse_capability_export() -> Result<CapabilitySeedExport, SeedError> {
    let document: CapabilityDocument = serde_json::from_str(CAPABILITY_EXPORT)
        .map_err(|error| SeedError::CapabilityDocument(error.to_string()))?;
    Ok(CapabilitySeedExport {
        capabilities: document
            .capabilities
            .into_iter()
            .map(|row| CapabilityImport {
                code: row.code,
                label: row.label,
                description: row.description,
                status: row.status,
                meta: row.meta,
            })
            .collect(),
        relations: document
            .relations
            .into_iter()
            .map(|row| RelationImport {
                from_code: row.from,
                to_code: row.to,
                kind: row.kind,
            })
            .collect(),
    })
}

/// Import the embedded catalogue export into one tenant, or into every active tenant.
///
/// `Some(slug)` targets exactly that tenant and an unknown slug is [`SeedError::UnknownTenant`]
/// naming it; `None` targets every row of [`tenants::active_ids`], each re-read to its slug.
///
/// One [`begin_scoped`] transaction per tenant, importing the card types before the entries so
/// a project type's `meta.card_types` codes resolve, then committed. The importer is
/// idempotent, so a second run reports `{created: 0, updated: 0, skipped: n}` and rewrites
/// nothing; the returned counts are summed over both imports.
pub async fn seed_catalogue(
    pool: &PgPool,
    tenant_slug: Option<&str>,
) -> Result<Vec<(String, ImportCounts)>, SeedError> {
    let export = catalogue_export()?;
    let capability_seed = capability_export()?;
    let targets = match tenant_slug {
        Some(slug) => {
            let tenant_id: Option<Uuid> =
                sqlx::query_scalar("SELECT id FROM tenant WHERE slug = $1")
                    .bind(slug)
                    .fetch_optional(pool)
                    .await?;
            let tenant_id = tenant_id.ok_or_else(|| SeedError::UnknownTenant(slug.to_owned()))?;
            vec![(tenant_id, slug.to_owned())]
        }
        None => {
            let mut targets = Vec::new();
            for tenant in tenants::active_ids(pool).await? {
                let slug: Option<String> =
                    sqlx::query_scalar("SELECT slug FROM tenant WHERE id = $1")
                        .bind(tenant.as_uuid())
                        .fetch_optional(pool)
                        .await?;
                // `active_ids` and this re-read are two statements; a row both read cannot
                // lack a slug, so an absent one is a vanished tenant, not a typo.
                let slug = slug.ok_or(SeedError::Missing("tenant", "active tenant re-read"))?;
                targets.push((tenant.as_uuid(), slug));
            }
            targets
        }
    };

    let mut results = Vec::with_capacity(targets.len());
    for (tenant_id, slug) in targets {
        let tenant = TenantId::from_uuid(tenant_id)?;
        let mut tx = begin_scoped(pool, tenant).await?;
        let card_types = import_card_types_tx(&mut tx, tenant, &export.card_types).await?;
        let entries = import_entries_tx(&mut tx, tenant, &export.entries).await?;
        let capability_counts =
            import_capabilities_tx(&mut tx, tenant, &capability_seed.capabilities).await?;
        let relation_counts =
            import_relations_tx(&mut tx, tenant, &capability_seed.relations).await?;
        // SPEC D20/D29: the fixed system capabilities. The import cannot know which of RM's
        // vocabulary is system, so it is asserted here, after the rows exist — a later seed run
        // (or a tenant edit) that cleared it is corrected by the same statement.
        sqlx::query(
            "UPDATE capability SET kind = 'system'
              WHERE tenant_id = $1 AND code IN ('project_management', 'kanban_coach', 'kata')",
        )
        .bind(tenant_id)
        .execute(&mut *tx)
        .await?;
        // WP-PRICE: the committed default proposal/contract document templates
        // (`seed/sales-templates.json`) are installed beside the catalogue vocabulary,
        // look-up-first, so a tenant's own template versions are never overwritten. The counts
        // are not folded into `ImportCounts`, which accounts for `seed/catalogue.json` rows.
        crate::pricing::seed_sales_templates_tx(&mut tx, tenant)
            .await
            .map_err(|error| SeedError::SalesTemplates(error.to_string()))?;
        tx.commit().await?;
        // SPEC D27: every seeded tenant gets the built-in prompt catalogue.
        //
        // This is not decoration. A process agent pins `prompt_ref = agent@1`, and
        // `process_runs.start` refuses the whole run with `409 capability_not_ready`
        // (`PromptMissing`) when that pin is not an active prompt — before the run row, so a
        // tenant whose catalogue was installed without prompts has ZERO runnable processes and
        // `projects.create` rolls back with it. Measured on the live tenant 2026-11-15: 123
        // agents pinning `agent@1`, 333 published processes, 0 `prompt` rows. The dev seed
        // (`catalogue()` below) has always seeded them, which is why only production was
        // affected; installing them here covers `--seed` and `--process-catalogue` alike (the
        // latter calls this function first). Additive and idempotent: an existing
        // `(key, version)` is never rewritten.
        prompts_for_tenant(pool, tenant_id).await?;
        results.push((
            slug,
            ImportCounts {
                created: card_types.created
                    + entries.created
                    + capability_counts.created
                    + relation_counts.created,
                updated: card_types.updated
                    + entries.updated
                    + capability_counts.updated
                    + relation_counts.updated,
                skipped: card_types.skipped
                    + entries.skipped
                    + capability_counts.skipped
                    + relation_counts.skipped,
            },
        ));
    }
    Ok(results)
}

/// Install the built-in catalogue for one tenant: the catalogue vocabulary (card types,
/// catalogue entries, capabilities, relations), the built-in prompt catalogue, and the default
/// process catalogue.
///
/// This is the one helper `conveyor admin install` and HTTP provisioning (`create` and `retry`)
/// call, so a tenant born by either path owns the rows its first job needs: published processes
/// and the active prompts their agents pin (`agent@1`). Without it a freshly provisioned tenant
/// owns schedules but zero processes and zero prompts, so its first job cannot run while every
/// health check is green (#2692).
///
/// Idempotent: [`seed_catalogue`] and [`crate::process_seed::apply_all`] are look-up-first, so a
/// retry converges and creates nothing. Returns the default process catalogue's counts.
pub async fn install_tenant_catalogue(
    pool: &PgPool,
    tenant: TenantId,
) -> Result<crate::process_seed::SeedCounts, SeedError> {
    let thresholds = crate::seed_thresholds::platform_thresholds()?;
    install_tenant_catalogue_with(pool, tenant, &thresholds).await
}

/// [`install_tenant_catalogue`] with the default thresholds passed in, so a test can install
/// values the shipped document does not hold.
///
/// The thresholds belong to this install and not to [`seed_catalogue`]: `migrate --seed` without
/// a tenant refreshes the vocabulary of every active tenant, and there a default would give a
/// running tenant that chose no thresholds a maturity level nobody decided on.
pub async fn install_tenant_catalogue_with(
    pool: &PgPool,
    tenant: TenantId,
    thresholds: &[crate::seed_thresholds::DefaultThreshold],
) -> Result<crate::process_seed::SeedCounts, SeedError> {
    let slug: Option<String> = sqlx::query_scalar("SELECT slug FROM tenant WHERE id = $1")
        .bind(tenant.as_uuid())
        .fetch_optional(pool)
        .await?;
    let slug = slug.ok_or_else(|| SeedError::UnknownTenant(tenant.as_uuid().to_string()))?;
    seed_catalogue(pool, Some(&slug)).await?;
    crate::seed_ladder::seed_decision_policies(pool, Some(&slug)).await?;
    let mut tx = begin_scoped(pool, tenant).await?;
    crate::seed_thresholds::seed_thresholds_tx(&mut tx, tenant, thresholds).await?;
    tx.commit().await?;
    crate::process_seed::apply_all(pool, tenant)
        .await
        .map_err(|error| SeedError::Catalogue(format!("seed/processes: {error}")))
}
