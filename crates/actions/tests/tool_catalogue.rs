//! T13 — the catalogue and the ledger reads (SPEC_V2 §11.8; issue #557).
//!
//! Every test runs against a fresh Postgres 18 and a real HTTP destination (the stub below).
//! The catalogue is read through `tools.list`; the ledger is written by a real `tools.call`
//! through a run-scoped binding, so the row the test reads back is the broker's own.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_store::{begin_scoped, tool};
use serde_json::{Value, json};
use uuid::Uuid;

/// The destination the coding toolkit dispatches to.
const CODING_URL: &str = "CONVEYOR_EXTERNAL_CODING_URL";

struct Stub {
    base: String,
}

async fn answer(uri: axum::http::Uri) -> axum::Json<Value> {
    axum::Json(json!({"stub": true, "path": uri.path()}))
}

impl Stub {
    async fn start() -> Stub {
        let app = axum::Router::new().fallback(axum::routing::any(answer));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the destination stub");
        let addr = listener.local_addr().expect("stub addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Stub {
            base: format!("http://{addr}"),
        }
    }
}

/// A seeded tenant, one running run, the published manifests and the action server.
struct Fixture {
    pg: support::Pg,
    tenant: TenantId,
    run_id: Uuid,
    running: support::Running,
    _stub: Stub,
}

impl Fixture {
    async fn new() -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        let stub = Stub::start().await;
        support::set_env(CODING_URL, &stub.base);
        let run_id = seed_run(&pg, seeded.tenant).await;
        let running = support::Running::start(&pg).await;
        let fixture = Fixture {
            pg,
            tenant: seeded.tenant,
            run_id,
            running,
            _stub: stub,
        };
        let (status, body) = fixture.invoke("toolkits.publish", json!({})).await;
        assert_eq!(status, 200, "publish: {body}");
        fixture.bind("coding", "read").await;
        fixture
    }

    async fn invoke(&self, action: &str, input: Value) -> (u16, Value) {
        self.running
            .invoke(action, "dev:alice", input, None, None, None)
            .await
    }

    /// Bind the run to one published toolkit, as a job binding would.
    async fn bind(&self, toolkit_key: &str, ceiling: &str) {
        let mut tx = begin_scoped(&self.pg.owner, self.tenant)
            .await
            .expect("a scoped write");
        let toolkit_id: Uuid =
            sqlx::query_scalar("SELECT id FROM toolkit WHERE tenant_id = $1 AND key = $2")
                .bind(self.tenant.as_uuid())
                .bind(toolkit_key)
                .fetch_one(&mut *tx)
                .await
                .expect("the published toolkit");
        sqlx::query(
            "INSERT INTO tool_binding (tenant_id, run_id, toolkit_id, effect_ceiling, enabled)
             VALUES ($1, $2, $3, $4, true)",
        )
        .bind(self.tenant.as_uuid())
        .bind(self.run_id)
        .bind(toolkit_id)
        .bind(ceiling)
        .execute(&mut *tx)
        .await
        .expect("insert the binding");
        tx.commit().await.expect("commit the binding");
    }

    async fn call(&self, name: &str, input: Value) -> (u16, Value) {
        self.invoke(
            "tools.call",
            json!({"run_id": self.run_id, "tool": name, "input": input}),
        )
        .await
    }
}

async fn seed_run(pg: &support::Pg, tenant: TenantId) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, tenant)
        .await
        .expect("a scoped write");
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(format!("T13-{}", Uuid::now_v7().simple()))
    .bind("Tool catalogue proof")
    .fetch_one(&mut *tx)
    .await
    .expect("insert the project");
    let run_id: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status) VALUES ($1, $2, 'running') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the run");
    tx.commit().await.expect("commit the fixture");
    run_id
}

#[tokio::test]
async fn the_catalogue_reads_only_published_and_pages() {
    let fixture = Fixture::new().await;

    // A draft toolkit version must never reach the catalogue.
    let mut tx = begin_scoped(&fixture.pg.owner, fixture.tenant)
        .await
        .expect("a scoped write");
    let coding = tool::latest_toolkit(&mut tx, fixture.tenant, "coding")
        .await
        .expect("read the toolkit")
        .expect("the toolkit is published");
    tool::set_toolkit_status(&mut tx, fixture.tenant, coding.id, "draft")
        .await
        .expect("draft the toolkit");
    tx.commit().await.expect("commit the draft");

    let (status, first) = fixture
        .invoke("tools.list", json!({"page": {"limit": 2}}))
        .await;
    assert_eq!(status, 200, "tools.list: {first}");
    let first_rows = first["output"]["items"]
        .as_array()
        .expect("the first page")
        .clone();
    assert_eq!(first_rows.len(), 2, "{first}");
    let cursor = first["output"]["next_cursor"]
        .as_str()
        .expect("more than one page of published tools");
    let (status, second) = fixture
        .invoke(
            "tools.list",
            json!({"page": {"limit": 2, "cursor": cursor}}),
        )
        .await;
    assert_eq!(status, 200, "tools.list page 2: {second}");
    let second_rows = second["output"]["items"]
        .as_array()
        .expect("the second page")
        .clone();
    assert!(!second_rows.is_empty(), "{second}");
    let mut seen = std::collections::HashSet::new();
    for row in first_rows.iter().chain(second_rows.iter()) {
        assert_ne!(
            row["toolkit"], "coding",
            "a draft toolkit is not published: {row}"
        );
        assert_ne!(row["status"], "draft", "{row}");
        let key = format!(
            "{}@{}:{}",
            row["toolkit"].as_str().unwrap_or_default(),
            row["toolkit_version"],
            row["tool"].as_str().unwrap_or_default()
        );
        assert!(seen.insert(key), "the cursor repeated a row: {row}");
    }
}

#[tokio::test]
async fn the_ledger_reads_back_one_call() {
    let fixture = Fixture::new().await;
    let (status, body) = fixture
        .call("coding.jobs_get", json!({"id": "job-1"}))
        .await;
    assert_eq!(status, 200, "tools.call: {body}");

    let (status, page) = fixture
        .invoke(
            "tool_calls.list",
            json!({"run_id": fixture.run_id, "page": {"limit": 10}}),
        )
        .await;
    assert_eq!(status, 200, "tool_calls.list: {page}");
    let rows = page["output"]["items"].as_array().expect("the ledger page");
    assert_eq!(rows.len(), 1, "one call is one ledger row: {page}");
    let row = &rows[0];
    assert_eq!(row["tool"], "coding.jobs_get", "{row}");
    assert_eq!(row["toolkit"], "coding", "{row}");
    assert_eq!(row["status"], "ok", "{row}");
    assert_eq!(row["run_id"], fixture.run_id.to_string(), "{row}");
    assert!(
        row["latency_ms"].as_i64().unwrap_or(-1) >= 0,
        "the broker records the call's latency: {row}"
    );
    assert!(
        row["tool_id"].is_string(),
        "the row pins the exact tool version: {row}"
    );
}

/// #2312 P2.1 / #3501 — the published row carries its action's budget, clamped to the broker's
/// 1,500 s cap.
///
/// `media.generate_image` declares 1,500 s in the registry because the shared image host serves
/// one job at a time and its bounded worst case is the 120 s GPU lock wait + the 300 s idle-park
/// wake + the 900 s engine ceiling. The published tool row, the broker (`tools.call` /
/// `tools.resume`) and the `tool.timeout_secs` CHECK (`migrations/0269`) all carry the 1,500 s
/// cap, so the row resolves to `min(action budget, cap)`. Before conveyor#2312 `toolkits.publish`
/// clamped every row to 300 s and `migrations/0055` checked the same bound, so a default-step
/// call could never reach the action's budget. The assertion is against the registry rather than
/// a remembered number, so the row and the action cannot drift apart silently.
///
/// @verify=imagegen-published-timeout-1200
/// @verify=imagegen-published-timeout-1500
/// @verify=imagegen-fresh-publish-timeout-1500
#[tokio::test]
async fn the_published_tool_timeout_is_its_actions_budget_clamped_to_the_broker_cap() {
    let fixture = Fixture::new().await;
    let mut tx = begin_scoped(&fixture.pg.owner, fixture.tenant)
        .await
        .expect("a scoped read");
    let timeout_secs: i32 = sqlx::query_scalar(
        "SELECT t.timeout_secs \
           FROM tool t JOIN toolkit k ON k.id = t.toolkit_id \
          WHERE t.tenant_id = $1 AND k.key = 'image_gen' AND k.toolkit_version = 1 \
            AND t.key = 'generate'",
    )
    .bind(fixture.tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("the published image_gen.generate row");
    tx.commit().await.expect("commit the read");

    let action = conveyor_actions::registry::registry()
        .get("media.generate_image")
        .expect("media.generate_image is registered");
    let cap = conveyor_actions::toolkits::manifest::TOOL_TIMEOUT_SECS_CAP;
    assert_eq!(
        timeout_secs,
        i32::try_from(action.timeout_ms.div_ceil(1_000))
            .expect("the action budget fits in i32")
            .clamp(1, cap),
        "the published row is the action's budget clamped to the broker's cap"
    );
    assert_eq!(
        timeout_secs, 1_500,
        "the broker/tool schema cap carries the published default-step row at 1,500 s"
    );
    assert!(
        timeout_secs > 900,
        "the row must outlast the image host's own 900 s ceiling"
    );
}

/// #3532 (follow-up to #3501/#3503) — migration 0270 backfills pre-existing published
/// `media.generate_image` rows left behind by content-idempotent publishing.
///
/// A fresh database already carries the backfill migration, so this test reconstructs the
/// pre-0270 data state: a published row at 300 s (the live `image_gen.generate` v1/v2 value), a
/// row below 1,500 s, a row already at 1,500 s, a draft row, rows for other actions (including one
/// with a deliberate timeout class), then applies the migration SQL itself. Only the published
/// `media.generate_image` rows below 1,500 s move; a 1,501 s insert is still refused by the CHECK.
///
/// @verify=imagegen-existing-row-backfill-1500
#[tokio::test]
async fn existing_media_generate_image_rows_backfill_to_1500() {
    const MIGRATION: &str = include_str!("../../../migrations/0270_tool_row_timeout_backfill.sql");

    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let tenant = seeded.tenant;

    let mut tx = begin_scoped(&pg.owner, tenant)
        .await
        .expect("a scoped write");
    let toolkit_id: Uuid = sqlx::query_scalar(
        "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, auth_adapter, owner, status)
         VALUES ($1, 'image_gen', 1, 'Image generation', 'image_gen', 'none', 'platform', 'published')
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("insert the published toolkit");

    struct SeedRow<'a> {
        key: &'a str,
        timeout_secs: i32,
        timeout_class: Option<&'a str>,
        handler_action: &'a str,
        status: &'a str,
    }

    async fn insert_row(
        tx: &mut sqlx::PgConnection,
        tenant: TenantId,
        toolkit_id: Uuid,
        row: SeedRow<'_>,
    ) {
        sqlx::query(
            "INSERT INTO tool (tenant_id, toolkit_id, key, input_schema, effect, timeout_secs,
                               timeout_class, handler_action, status)
             VALUES ($1, $2, $3, '{\"type\": \"object\"}'::jsonb, 'spend', $4, $5, $6, $7)",
        )
        .bind(tenant.as_uuid())
        .bind(toolkit_id)
        .bind(row.key)
        .bind(row.timeout_secs)
        .bind(row.timeout_class)
        .bind(row.handler_action)
        .bind(row.status)
        .execute(&mut *tx)
        .await
        .expect("insert the pre-existing tool row");
    }

    let seed_rows = [
        SeedRow {
            key: "generate",
            timeout_secs: 300,
            timeout_class: None,
            handler_action: "media.generate_image",
            status: "published",
        },
        SeedRow {
            key: "generate_1200",
            timeout_secs: 1200,
            timeout_class: None,
            handler_action: "media.generate_image",
            status: "published",
        },
        SeedRow {
            key: "generate_classed",
            timeout_secs: 300,
            timeout_class: Some("standard"),
            handler_action: "media.generate_image",
            status: "published",
        },
        SeedRow {
            key: "generate_1500",
            timeout_secs: 1500,
            timeout_class: None,
            handler_action: "media.generate_image",
            status: "published",
        },
        SeedRow {
            key: "generate_draft",
            timeout_secs: 300,
            timeout_class: None,
            handler_action: "media.generate_image",
            status: "draft",
        },
        SeedRow {
            key: "generate_retired",
            timeout_secs: 300,
            timeout_class: None,
            handler_action: "media.generate_image",
            status: "retired",
        },
        SeedRow {
            key: "other_action",
            timeout_secs: 300,
            timeout_class: None,
            handler_action: "produce.speech",
            status: "published",
        },
        SeedRow {
            key: "other_action_classed",
            timeout_secs: 300,
            timeout_class: Some("standard"),
            handler_action: "coding_jobs.get",
            status: "published",
        },
    ];
    for row in seed_rows {
        insert_row(&mut tx, tenant, toolkit_id, row).await;
    }
    sqlx::raw_sql(MIGRATION)
        .execute(&mut *tx)
        .await
        .expect("apply migration 0270");

    let rows: Vec<(String, i32)> = sqlx::query_as(
        "SELECT key, timeout_secs FROM tool WHERE tenant_id = $1 AND toolkit_id = $2 ORDER BY key",
    )
    .bind(tenant.as_uuid())
    .bind(toolkit_id)
    .fetch_all(&mut *tx)
    .await
    .expect("read the tool rows after the backfill");
    tx.commit().await.expect("commit the backfill");

    let by_key: std::collections::HashMap<&str, i32> = rows
        .iter()
        .map(|(key, secs)| (key.as_str(), *secs))
        .collect();
    assert_eq!(
        by_key["generate"], 1_500,
        "a pre-existing published image row at 300 s is backfilled"
    );
    assert_eq!(
        by_key["generate_1200"], 1_500,
        "a published image row below 1,500 s is backfilled"
    );
    assert_eq!(
        by_key["generate_classed"], 1_500,
        "a published image row targeting this action is backfilled"
    );
    assert_eq!(
        by_key["generate_1500"], 1_500,
        "a row already at 1,500 s is preserved"
    );
    assert_eq!(
        by_key["generate_draft"], 300,
        "a draft row is not backfilled"
    );
    assert_eq!(
        by_key["generate_retired"], 300,
        "a retired row is not backfilled"
    );
    assert_eq!(
        by_key["other_action"], 300,
        "another action's row is untouched"
    );
    assert_eq!(
        by_key["other_action_classed"], 300,
        "another action's deliberate class row is untouched"
    );

    let mut refused = begin_scoped(&pg.owner, tenant)
        .await
        .expect("a scoped write for the CHECK refusal");
    let error = sqlx::query(
        "INSERT INTO tool (tenant_id, toolkit_id, key, input_schema, effect, timeout_secs,
                           handler_action, status)
         VALUES ($1, $2, 'over_cap', '{\"type\": \"object\"}'::jsonb, 'spend', 1501,
                 'media.generate_image', 'published')",
    )
    .bind(tenant.as_uuid())
    .bind(toolkit_id)
    .execute(&mut *refused)
    .await
    .expect_err("the 1..=1,500 CHECK must refuse 1,501 s");
    assert!(
        error.to_string().contains("tool_timeout_secs_check"),
        "the refusal names the timeout CHECK: {error}"
    );
}

/// #3538 (follow-up to #3532/#3534) — migration 0271 applies the backfill under FORCE RLS.
///
/// 0270's UPDATE ran as `conveyor_migrate` (NOSUPERUSER NOBYPASSRLS) with no tenant GUC, while
/// `tool` carries FORCE ROW LEVEL SECURITY and `tenant_isolation` on `app_current_tenant()`: the
/// policy matched zero rows silently and the live rows stayed at 300 s. This test reproduces that
/// exact session: fixtures are inserted as the superuser (the positive control), then the 0270
/// UPDATE runs as `pg.owner` in a transaction and must affect zero rows; migration 0271 then runs
/// as `pg.owner` in its own transaction and must move the published image rows to 1,500 s while
/// restoring FORCE RLS.
///
/// @verify=imagegen-existing-row-backfill-rls-1500
#[tokio::test]
async fn existing_media_generate_image_rows_backfill_under_force_rls() {
    const BACKFILL_0270: &str =
        include_str!("../../../migrations/0270_tool_row_timeout_backfill.sql");
    const BACKFILL_0271: &str =
        include_str!("../../../migrations/0271_tool_row_timeout_backfill_rls.sql");

    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let tenant = seeded.tenant;

    let (role, is_super, bypass_rls): (String, bool, bool) = sqlx::query_as(
        "SELECT current_user, r.rolsuper, r.rolbypassrls
           FROM pg_roles r
          WHERE r.rolname = current_user",
    )
    .fetch_one(&pg.owner)
    .await
    .expect("read the migration role attributes");
    assert_eq!(
        role, "conveyor_migrate",
        "the migration session runs as the schema owner"
    );
    assert!(!is_super, "conveyor_migrate is NOSUPERUSER");
    assert!(!bypass_rls, "conveyor_migrate is NOBYPASSRLS");

    let (row_security, force_rls): (bool, bool) = sqlx::query_as(
        "SELECT relrowsecurity, relforcerowsecurity
           FROM pg_class
          WHERE oid = 'tool'::regclass",
    )
    .fetch_one(&pg.super_pool)
    .await
    .expect("read tool's RLS flags");
    assert!(row_security && force_rls, "tool has RLS enabled and forced");

    let toolkit_id: Uuid = sqlx::query_scalar(
        "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, auth_adapter, owner, status)
         VALUES ($1, 'image_gen', 1, 'Image generation', 'image_gen', 'none', 'platform', 'published')
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the published toolkit as superuser");

    let seed_rows: [(&str, i32, Option<&str>, &str, &str); 6] = [
        ("generate", 300, None, "media.generate_image", "published"),
        (
            "generate_1200",
            1200,
            None,
            "media.generate_image",
            "published",
        ),
        (
            "generate_classed",
            300,
            Some("standard"),
            "media.generate_image",
            "published",
        ),
        (
            "generate_1500",
            1500,
            None,
            "media.generate_image",
            "published",
        ),
        ("generate_draft", 300, None, "media.generate_image", "draft"),
        ("other_action", 300, None, "produce.speech", "published"),
    ];
    for (key, timeout_secs, timeout_class, handler_action, status) in seed_rows {
        sqlx::query(
            "INSERT INTO tool (tenant_id, toolkit_id, key, input_schema, effect, timeout_secs,
                               timeout_class, handler_action, status)
             VALUES ($1, $2, $3, '{\"type\": \"object\"}'::jsonb, 'spend', $4, $5, $6, $7)",
        )
        .bind(tenant.as_uuid())
        .bind(toolkit_id)
        .bind(key)
        .bind(timeout_secs)
        .bind(timeout_class)
        .bind(handler_action)
        .bind(status)
        .execute(&pg.super_pool)
        .await
        .expect("insert the pre-existing tool row as superuser");
    }

    // Negative control: the applied 0270 statement as the migration role, no tenant GUC, FORCE
    // RLS active — filtered to zero rows, never refused (the measured live failure mode).
    let mut tx = pg.owner.begin().await.expect("migration-role transaction");
    let blind = sqlx::raw_sql(BACKFILL_0270)
        .execute(&mut *tx)
        .await
        .expect("run the 0270 UPDATE as the migration role");
    assert_eq!(
        blind.rows_affected(),
        0,
        "without lifting FORCE RLS the policy must match zero rows; it matched {}",
        blind.rows_affected()
    );
    tx.commit().await.expect("commit the 0270 attempt");

    let unchanged: i32 = sqlx::query_scalar(
        "SELECT timeout_secs FROM tool WHERE tenant_id = $1 AND toolkit_id = $2 AND key = 'generate'",
    )
    .bind(tenant.as_uuid())
    .bind(toolkit_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the row after the blind 0270 statement");
    assert_eq!(
        unchanged, 300,
        "0270 leaves the row at 300 s under FORCE RLS"
    );

    // The fix: 0271 lifts FORCE for the transaction, runs the same UPDATE and restores FORCE.
    let mut tx = pg.owner.begin().await.expect("migration-role transaction");
    sqlx::raw_sql(BACKFILL_0271)
        .execute(&mut *tx)
        .await
        .expect("apply migration 0271 as the migration role");
    tx.commit().await.expect("commit migration 0271");

    let rows: Vec<(String, i32)> = sqlx::query_as(
        "SELECT key, timeout_secs FROM tool WHERE tenant_id = $1 AND toolkit_id = $2 ORDER BY key",
    )
    .bind(tenant.as_uuid())
    .bind(toolkit_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the tool rows after 0271");
    let by_key: std::collections::HashMap<&str, i32> = rows
        .iter()
        .map(|(key, secs)| (key.as_str(), *secs))
        .collect();
    assert_eq!(
        by_key["generate"], 1_500,
        "the published image row at 300 s moves to 1,500 s under the migration role"
    );
    assert_eq!(
        by_key["generate_1200"], 1_500,
        "a published image row below 1,500 s moves to 1,500 s"
    );
    assert_eq!(
        by_key["generate_classed"], 1_500,
        "a published image row targeting this action moves to 1,500 s"
    );
    assert_eq!(
        by_key["generate_1500"], 1_500,
        "a row already at 1,500 s is preserved"
    );
    assert_eq!(
        by_key["generate_draft"], 300,
        "a draft row is not backfilled"
    );
    assert_eq!(
        by_key["other_action"], 300,
        "another action's row is untouched"
    );

    let (_, force_after): (bool, bool) = sqlx::query_as(
        "SELECT relrowsecurity, relforcerowsecurity
           FROM pg_class
          WHERE oid = 'tool'::regclass",
    )
    .fetch_one(&pg.super_pool)
    .await
    .expect("read tool's RLS flags after 0271");
    assert!(force_after, "migration 0271 must restore FORCE RLS on tool");

    let visible: i64 =
        sqlx::query_scalar("SELECT count(*) FROM tool WHERE tenant_id = $1 AND toolkit_id = $2")
            .bind(tenant.as_uuid())
            .bind(toolkit_id)
            .fetch_one(&pg.owner)
            .await
            .expect("count rows as the migration role with no tenant GUC");
    assert_eq!(
        visible, 0,
        "FORCE RLS is restored: the migration role sees no rows without a tenant GUC"
    );
}

/// #3563 — migration 0272 generalises the published-row timeout backfill beyond
/// media.generate_image: slow-class rows move to 1,500 s and timeout_class NULL rows for the
/// actions whose budgets moved move to their action's current budget (below target only),
/// under FORCE RLS lifted and restored by the migration.
///
/// @verify=timeout-published-rows-backfill
#[tokio::test]
async fn published_tool_rows_backfill_to_their_actions_current_budget() {
    const BACKFILL_0272: &str =
        include_str!("../../../migrations/0272_tool_row_timeout_backfill_general.sql");

    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let tenant = seeded.tenant;

    let toolkit_id: Uuid = sqlx::query_scalar(
        "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, auth_adapter, owner, status)
         VALUES ($1, 'caps', 1, 'Caps', 'caps', 'none', 'platform', 'published')
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the published toolkit as superuser");

    let seed_rows: [(&str, i32, Option<&str>, &str, &str); 14] = [
        ("svg_below", 300, None, "media.generate_svg", "published"),
        ("speech_below", 300, None, "produce.speech", "published"),
        (
            "transcribe_below",
            300,
            None,
            "media.transcribe",
            "published",
        ),
        (
            "transcribe_above",
            900,
            None,
            "media.transcribe",
            "published",
        ),
        ("ocr_below", 300, None, "analyse.ocr", "published"),
        ("vision_below", 300, None, "analyse.vision", "published"),
        (
            "studio_media",
            300,
            None,
            "studio.media_generate",
            "published",
        ),
        (
            "studio_clip_regenerate",
            300,
            None,
            "studio.clip_regenerate",
            "published",
        ),
        (
            "studio_clip_renarrate",
            300,
            None,
            "studio.clip_renarrate",
            "published",
        ),
        (
            "storyboard_panel",
            300,
            None,
            "storyboards.panel_image",
            "published",
        ),
        (
            "video_below",
            300,
            None,
            "media.generate_video",
            "published",
        ),
        (
            "slow_class",
            1_200,
            Some("slow"),
            "media.generate_svg",
            "published",
        ),
        (
            "standard_class",
            300,
            Some("standard"),
            "studio.media_generate",
            "published",
        ),
        ("draft_row", 300, None, "studio.media_generate", "draft"),
    ];
    for (key, timeout_secs, timeout_class, handler_action, status) in seed_rows {
        sqlx::query(
            "INSERT INTO tool (tenant_id, toolkit_id, key, input_schema, effect, timeout_secs,
                               timeout_class, handler_action, status)
             VALUES ($1, $2, $3, '{\"type\": \"object\"}'::jsonb, 'spend', $4, $5, $6, $7)",
        )
        .bind(tenant.as_uuid())
        .bind(toolkit_id)
        .bind(key)
        .bind(timeout_secs)
        .bind(timeout_class)
        .bind(handler_action)
        .bind(status)
        .execute(&pg.super_pool)
        .await
        .expect("insert the pre-existing tool row as superuser");
    }

    let mut tx = pg.owner.begin().await.expect("migration-role transaction");
    sqlx::raw_sql(BACKFILL_0272)
        .execute(&mut *tx)
        .await
        .expect("apply migration 0272 as the migration role");
    tx.commit().await.expect("commit migration 0272");

    let rows: Vec<(String, i32)> = sqlx::query_as(
        "SELECT key, timeout_secs FROM tool WHERE tenant_id = $1 AND toolkit_id = $2 ORDER BY key",
    )
    .bind(tenant.as_uuid())
    .bind(toolkit_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the tool rows after 0272");
    let by_key: std::collections::HashMap<&str, i32> = rows
        .iter()
        .map(|(key, secs)| (key.as_str(), *secs))
        .collect();
    assert_eq!(by_key["svg_below"], 1_200);
    assert_eq!(by_key["speech_below"], 1_200);
    assert_eq!(by_key["transcribe_below"], 600);
    assert_eq!(
        by_key["transcribe_above"], 900,
        "a row already above its target is untouched"
    );
    assert_eq!(by_key["ocr_below"], 1_200);
    assert_eq!(by_key["vision_below"], 600);
    assert_eq!(by_key["studio_media"], 1_500);
    assert_eq!(by_key["studio_clip_regenerate"], 1_500);
    assert_eq!(by_key["studio_clip_renarrate"], 1_500);
    assert_eq!(by_key["storyboard_panel"], 1_500);
    assert_eq!(by_key["video_below"], 1_500);
    assert_eq!(by_key["slow_class"], 1_500, "slow now resolves to 1,500 s");
    assert_eq!(
        by_key["standard_class"], 300,
        "a declared non-slow class is untouched"
    );
    assert_eq!(by_key["draft_row"], 300, "a draft row is not backfilled");

    let (_, force_after): (bool, bool) = sqlx::query_as(
        "SELECT relrowsecurity, relforcerowsecurity
           FROM pg_class
          WHERE oid = 'tool'::regclass",
    )
    .fetch_one(&pg.super_pool)
    .await
    .expect("read tool's RLS flags after 0272");
    assert!(force_after, "migration 0272 must restore FORCE RLS on tool");

    let visible: i64 =
        sqlx::query_scalar("SELECT count(*) FROM tool WHERE tenant_id = $1 AND toolkit_id = $2")
            .bind(tenant.as_uuid())
            .bind(toolkit_id)
            .fetch_one(&pg.owner)
            .await
            .expect("count rows as the migration role with no tenant GUC");
    assert_eq!(visible, 0, "FORCE RLS is restored");
}
