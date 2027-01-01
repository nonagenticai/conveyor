//! #1257 (U8, D78): the four `portfolios.*` actions and the scoped in-flight read.
//!
//! The store is proved in `conveyor-store`'s `portfolio` target; this proves the action surface:
//! the manifest's scope/effect, the `If-Match` refusal, the duplicate's `409`, and that the
//! in-flight read is one portfolio's programmes and solo projects.
//!
//! `cargo test -p conveyor-actions --test portfolio`.

use crate::support;

use conveyor_actions::{Authority, InvokeRequest, Precondition, invoke, registry};
use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

fn request(
    action: &str,
    input: Value,
    actor_id: Uuid,
    precondition: Option<Precondition>,
) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition,
        idempotency_key: None,
        approval_id: None,
        actor_id,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: Some("rid-portfolio".to_owned()),
        trace_id: Some("trace-portfolio".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_family_creates_reads_lists_and_updates_under_if_match() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let suffix = Uuid::now_v7().simple().to_string();
    let key = format!("alpha-{suffix}");
    let name = format!("Alpha {suffix}");

    let created = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "portfolios.create",
            json!({"key": key, "name": name}),
            seeded.user_id,
            None,
        ),
    )
    .await
    .expect("create the portfolio");
    assert_eq!(created.status, 201, "{}", created.body);
    let id = output(&created.body)["id"]
        .as_str()
        .expect("the portfolio id")
        .to_owned();
    assert_eq!(output(&created.body)["status"], "active");
    assert_eq!(output(&created.body)["version"], 1);

    let read = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request("portfolios.get", json!({"id": id}), seeded.user_id, None),
    )
    .await
    .expect("get the portfolio");
    assert_eq!(read.status, 200, "{}", read.body);
    assert_eq!(output(&read.body)["key"], key);

    let listed = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "portfolios.list",
            json!({"limit": 50}),
            seeded.user_id,
            None,
        ),
    )
    .await
    .expect("list portfolios");
    assert_eq!(listed.status, 200, "{}", listed.body);
    assert!(
        output(&listed.body)["items"]
            .as_array()
            .expect("items")
            .iter()
            .any(|row| row["id"] == id),
        "the created portfolio is listed: {}",
        listed.body
    );

    let updated = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "portfolios.update",
            json!({"id": id, "name": "Alpha renamed"}),
            seeded.user_id,
            Some(Precondition::Version(1)),
        ),
    )
    .await
    .expect("update the portfolio");
    assert_eq!(updated.status, 200, "{}", updated.body);
    assert_eq!(output(&updated.body)["name"], "Alpha renamed");
    assert_eq!(output(&updated.body)["version"], 2);

    let stale = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "portfolios.update",
            json!({"id": id, "name": "should not land"}),
            seeded.user_id,
            Some(Precondition::Version(1)),
        ),
    )
    .await
    .expect_err("a stale If-Match is a 412");
    assert_eq!(stale.status, 412, "{stale:?}");

    let duplicate = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "portfolios.create",
            json!({"key": key, "name": "Another name"}),
            seeded.user_id,
            None,
        ),
    )
    .await
    .expect_err("a duplicate key is a 409");
    assert_eq!(duplicate.status, 409, "{duplicate:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn in_flight_reads_one_portfolios_programmes_and_solo_projects() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    // `projects.create` builds its board from the catalogue's board_template; without the
    // seed it refuses with `409 board-template-missing`.
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let suffix = Uuid::now_v7().simple().to_string();

    let portfolio = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "portfolios.create",
            json!({"key": format!("p-{suffix}"), "name": format!("Portfolio {suffix}")}),
            seeded.user_id,
            None,
        ),
    )
    .await
    .expect("create the portfolio");
    assert_eq!(portfolio.status, 201, "{}", portfolio.body);
    let portfolio_id = output(&portfolio.body)["id"]
        .as_str()
        .expect("portfolio id")
        .to_owned();

    let programme = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "programmes.create",
            json!({
                "name": format!("Programme {suffix}"),
                "portfolio_id": portfolio_id,
            }),
            seeded.user_id,
            None,
        ),
    )
    .await
    .expect("create the programme");
    assert_eq!(programme.status, 201, "{}", programme.body);
    let programme_id = output(&programme.body)["id"]
        .as_str()
        .expect("programme id")
        .to_owned();

    let member = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "projects.create",
            json!({
                "title": format!("Member {suffix}"),
                "programme_id": programme_id,
            }),
            seeded.user_id,
            None,
        ),
    )
    .await
    .expect("create the member project");
    assert_eq!(member.status, 201, "{}", member.body);
    let member_id = output(&member.body)["id"]
        .as_str()
        .expect("member id")
        .to_owned();

    let solo = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "projects.create",
            json!({
                "title": format!("Solo {suffix}"),
                "portfolio_id": portfolio_id,
            }),
            seeded.user_id,
            None,
        ),
    )
    .await
    .expect("create the solo project");
    assert_eq!(solo.status, 201, "{}", solo.body);
    let solo_id = output(&solo.body)["id"]
        .as_str()
        .expect("solo id")
        .to_owned();

    let in_flight = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "portfolio.in_flight",
            json!({"portfolio_id": portfolio_id}),
            seeded.user_id,
            None,
        ),
    )
    .await
    .expect("read the portfolio in flight");
    assert_eq!(in_flight.status, 200, "{}", in_flight.body);
    let items = output(&in_flight.body)["items"]
        .as_array()
        .expect("in-flight projects");
    let programmes = output(&in_flight.body)["programmes"]
        .as_array()
        .expect("in-flight programmes");
    assert!(
        items.iter().any(|row| row["id"] == solo_id),
        "the solo project is in flight: {}",
        in_flight.body
    );
    assert!(
        !items.iter().any(|row| row["id"] == member_id),
        "a project under a programme is not a second entry"
    );
    assert!(
        programmes.iter().any(|row| row["id"] == programme_id),
        "the programme is in flight"
    );
    // SPEC_V2 §10.5.9: the owning read carries the derived `work.progress` document and each
    // project's observed activity window, so the delivery view reads the server's counts.
    let progress = &output(&in_flight.body)["progress"];
    assert!(
        progress["portfolio"].is_object(),
        "the portfolio progress entry is published: {}",
        in_flight.body
    );
    for level in ["programme", "tranche", "project", "card"] {
        assert!(
            progress[level].is_object(),
            "the {level} progress map is published: {}",
            in_flight.body
        );
    }
    assert!(
        progress["project"][solo_id.as_str()]["total"].is_number(),
        "the solo project carries its derived totals: {}",
        in_flight.body
    );
    assert!(
        progress["programme"][programme_id.as_str()]["state"].is_string(),
        "the programme carries its derived state: {}",
        in_flight.body
    );
    assert!(
        output(&in_flight.body)["project_activity"].is_array(),
        "the observed activity windows are published: {}",
        in_flight.body
    );

    let unknown = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "portfolio.in_flight",
            json!({"portfolio_id": Uuid::now_v7().to_string()}),
            seeded.user_id,
            None,
        ),
    )
    .await
    .expect_err("an unknown portfolio is a 404");
    assert_eq!(unknown.status, 404, "{unknown:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_portfolio_action_names_its_scope_and_effect() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    for (action, effect, scope) in [
        ("portfolios.create", "write", "portfolio:write"),
        ("portfolios.get", "read", "portfolio:read"),
        ("portfolios.list", "read", "portfolio:read"),
        ("portfolios.update", "write", "portfolio:write"),
    ] {
        let described = invoke(
            &pg.runtime,
            registry(),
            seeded.tenant,
            request(
                "actions.describe",
                json!({"name": action}),
                seeded.user_id,
                None,
            ),
        )
        .await
        .expect("describe the action");
        assert_eq!(described.status, 200, "{}", described.body);
        assert_eq!(
            output(&described.body)["effect"],
            effect,
            "{action} effect: {}",
            described.body
        );
        let scopes = output(&described.body)["scopes"]
            .as_array()
            .expect("scopes");
        assert!(
            scopes.iter().any(|value| value == scope),
            "{action} must name {scope}: {}",
            described.body
        );
    }
}

/// @verify=PBF-01.3 — AS-01 svc-01.3: an update without its precondition is refused with 409
/// and the stored row keeps version 3.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_update_without_if_match_is_refused_with_409() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let suffix = Uuid::now_v7().simple().to_string();

    let created = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "portfolios.create",
            json!({"key": format!("pre-{suffix}"), "name": format!("Precondition {suffix}")}),
            seeded.user_id,
            None,
        ),
    )
    .await
    .expect("create the portfolio");
    assert_eq!(created.status, 201, "{}", created.body);
    let id = output(&created.body)["id"]
        .as_str()
        .expect("the portfolio id")
        .to_owned();

    // Bring the row to version 3 through the guarded update path.
    for version in [1_i64, 2_i64] {
        let updated = invoke(
            &pg.runtime,
            registry(),
            seeded.tenant,
            request(
                "portfolios.update",
                json!({"id": id, "name": format!("Portfolio at version {}", version + 1)}),
                seeded.user_id,
                Some(Precondition::Version(version)),
            ),
        )
        .await
        .expect("a matching If-Match updates the portfolio");
        assert_eq!(updated.status, 200, "{}", updated.body);
        assert_eq!(output(&updated.body)["version"], version + 1);
    }

    let refused = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "portfolios.update",
            json!({"id": id, "name": "should not land"}),
            seeded.user_id,
            None,
        ),
    )
    .await
    .expect_err("an update without its precondition is refused with 409");
    assert_eq!(refused.status, 409, "{refused:?}");

    let read = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request("portfolios.get", json!({"id": id}), seeded.user_id, None),
    )
    .await
    .expect("read the portfolio");
    assert_eq!(read.status, 200, "{}", read.body);
    assert_eq!(
        output(&read.body)["version"],
        3,
        "the refused update left the stored row at version 3: {}",
        read.body
    );
    assert_eq!(
        output(&read.body)["name"],
        "Portfolio at version 3",
        "the refused update wrote no name: {}",
        read.body
    );
}

// ── INFLIGHTREADS.1: portfolio.in_flight statement count (issue #4641) ─────────────────────

use conveyor_domain::TenantId;
use conveyor_store::proof::{LinkGrade, NewProof, ProofTrust};
use std::cell::RefCell;
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Metadata, Subscriber};

const FEATURE: &str = "Feature: the in-flight work package\n\n  @verify=V1\n  Scenario: the first part\n    Given a work package\n    When the first part is executed\n    Then the first scenario passes\n\n  @verify=V2\n  Scenario: the second part\n    Given a work package\n    When the second part is executed\n    Then the second scenario passes\n";
const FIRST: &str = "the-first-part";
const SECOND: &str = "the-second-part";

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

thread_local! {
    static RECORDED_STATEMENTS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

struct StatementRecorder;

#[derive(Default)]
struct StatementSql {
    text: Option<String>,
}

impl tracing::field::Visit for StatementSql {
    fn record_str(&mut self, field: &tracing::field::Field, value: &str) {
        if field.name() == "db.statement" {
            self.text = Some(value.to_owned());
        }
    }

    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        if field.name() == "db.statement" && self.text.is_none() {
            self.text = Some(format!("{value:?}"));
        }
    }
}

impl Subscriber for StatementRecorder {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        metadata.target() == "sqlx::query"
    }

    fn new_span(&self, _span: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }

    fn record(&self, _span: &Id, _values: &Record<'_>) {}

    fn record_follows_from(&self, _span: &Id, _follows: &Id) {}

    fn event(&self, event: &Event<'_>) {
        if event.metadata().target() != "sqlx::query" {
            return;
        }
        let mut visitor = StatementSql::default();
        event.record(&mut visitor);
        RECORDED_STATEMENTS.with(|recorded| {
            recorded.borrow_mut().push(visitor.text.unwrap_or_default());
        });
    }

    fn enter(&self, _span: &Id) {}

    fn exit(&self, _span: &Id) {}
}

fn reset_statements() {
    RECORDED_STATEMENTS.with(|recorded| recorded.borrow_mut().clear());
}

fn recorded_statements() -> Vec<String> {
    RECORDED_STATEMENTS.with(|recorded| recorded.borrow().clone())
}

async fn count_statements<T>(future: impl std::future::Future<Output = T>) -> (T, Vec<String>) {
    reset_statements();
    let guard = tracing::subscriber::set_default(StatementRecorder);
    let value = future.await;
    let statements = recorded_statements();
    drop(guard);
    (value, statements)
}

/// Seed one tenant with `count` complete work packages, each with a valid spec, an approved
/// `card_done` gate and cited step, run and certificate evidence. Returns the portfolio id.
async fn seed_progress_tenant(
    pg: &support::Pg,
    seeded: &support::Seeded,
    suffix: &str,
    count: usize,
) -> Uuid {
    let tenant = seeded.tenant_id;
    let tenant_id = TenantId::from_uuid(tenant).expect("non-nil tenant");
    let portfolio: Uuid = sqlx::query_scalar(
        "INSERT INTO portfolio (tenant_id, key, name) VALUES ($1, 'default', 'Default portfolio') \
         ON CONFLICT (tenant_id, key) DO UPDATE SET name = excluded.name RETURNING id",
    )
    .bind(tenant)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the tenant portfolio");
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, status, owner_user_id, portfolio_id) \
         VALUES ($1, $2, 'active', $3, $4) RETURNING id",
    )
    .bind(tenant)
    .bind(format!("Programme {suffix}"))
    .bind(seeded.user_id)
    .bind(portfolio)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the programme");
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, status, programme_id, portfolio_id, owner_user_id) \
         VALUES ($1, $2, $3, 'active', $4, $5, $6) RETURNING id",
    )
    .bind(tenant)
    .bind(format!("PRJ-{suffix}"))
    .bind(format!("Project {suffix}"))
    .bind(programme)
    .bind(portfolio)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the project");
    let board: Uuid = sqlx::query_scalar(
        "INSERT INTO board (tenant_id, project_id, name, position) VALUES ($1, $2, $3, 0) RETURNING id",
    )
    .bind(tenant)
    .bind(project)
    .bind(format!("Board {suffix}"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the board");
    let list: Uuid = sqlx::query_scalar(
        "INSERT INTO list (tenant_id, board_id, name, position, kind) \
         VALUES ($1, $2, 'Done', 1024, 'done') RETURNING id",
    )
    .bind(tenant)
    .bind(board)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the done lane");
    let delivery: Uuid = sqlx::query_scalar(
        "INSERT INTO card_type (tenant_id, code, label) VALUES ($1, 'delivery', 'Delivery') RETURNING id",
    )
    .bind(tenant)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the delivery card type");
    let pinned = conveyor_domain::work_package_spec::spec_sha256(
        "a delivery team",
        "the work package to carry its acceptance",
        "done is judged per scenario",
        FEATURE,
        &ready_dor(),
    );
    for index in 0..count {
        let card: Uuid = sqlx::query_scalar(
            "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, position, created_by) \
             VALUES ($1, $2, $3, $4, $5, 1024, $6) RETURNING id",
        )
        .bind(tenant)
        .bind(board)
        .bind(list)
        .bind(delivery)
        .bind(format!("WP {suffix} {index}"))
        .bind(seeded.user_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the work-package card");
        sqlx::query(
            "INSERT INTO work_package_spec (tenant_id, card_id, story_persona, story_action, \
             story_benefit, feature, dor) \
             VALUES ($1, $2, 'a delivery team', 'the work package to carry its acceptance', \
                     'done is judged per scenario', $3, $4)",
        )
        .bind(tenant)
        .bind(card)
        .bind(FEATURE)
        .bind(ready_dor())
        .execute(&pg.super_pool)
        .await
        .expect("the work-package spec");
        let run: Uuid = sqlx::query_scalar(
            "INSERT INTO run (tenant_id, card_id, project_id, status, scenario_keys, \
             work_package_spec_version) \
             VALUES ($1, $2, $3, 'succeeded', ARRAY[$4, $5]::text[], \
                     (SELECT version FROM work_package_spec WHERE tenant_id = $1 AND card_id = $2)) \
             RETURNING id",
        )
        .bind(tenant)
        .bind(card)
        .bind(project)
        .bind(FIRST)
        .bind(SECOND)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the succeeded run");
        let step: Uuid = sqlx::query_scalar(
            "INSERT INTO run_step (tenant_id, run_id, position, attempt, action, status, scenario_keys) \
             VALUES ($1, $2, 1, 1, 'test', 'succeeded', ARRAY[$3, $4]::text[]) RETURNING id",
        )
        .bind(tenant)
        .bind(run)
        .bind(FIRST)
        .bind(SECOND)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the succeeded step");
        let facts = json!({
            "kind": "scenario_contract",
            "spec_sha256": pinned,
            "scenarios": [{"key": FIRST}, {"key": SECOND}],
        });
        let facts_canonical = conveyor_domain::compare::canonical_json(&facts);
        let facts_sha256 =
            conveyor_domain::compare::content_hash(&Value::String(facts_canonical.clone()));
        let new_proof = NewProof {
            subject_type: "card".to_owned(),
            subject_id: card,
            spec_name: "the work package".to_owned(),
            spec_sha256: pinned.clone(),
            facts_canonical: facts_canonical.clone(),
            facts_sha256: facts_sha256.clone(),
            lean_source: "theorem t : True := by decide".to_owned(),
            theorem: "t".to_owned(),
            trust: ProofTrust::Kernel,
            proven: true,
            computation_time_ms: None,
            prover_identity: json!({"toolchain": "test"}),
            invocation_id: None,
            idempotency_key: format!("proof-{suffix}-{index}"),
            link_grade: LinkGrade::Assumed,
            link: json!({}),
        };
        let mut conn = pg
            .super_pool
            .acquire()
            .await
            .expect("a superuser connection for the certificate");
        let proof = conveyor_store::proof::insert_tx(&mut conn, tenant_id, &new_proof)
            .await
            .expect("the certificate");
        drop(conn);
        let evidence = json!([
            {"scenario": FIRST, "step_id": step.to_string()},
            {"scenario": SECOND, "run_id": run.to_string()},
            {"scenario": FIRST, "proof_id": proof.id.to_string()},
        ]);
        sqlx::query(
            "INSERT INTO approval (tenant_id, card_id, gate, kind, status, meta) \
             VALUES ($1, $2, 'card_done', 'gate', 'approved', $3)",
        )
        .bind(tenant)
        .bind(card)
        .bind(json!({"evidence": evidence}))
        .execute(&pg.super_pool)
        .await
        .expect("the approved card_done gate");
    }
    portfolio
}

/// @verify=INFLIGHTREADS.1 — a small and a large tenant send the same statement count.
#[tokio::test]
async fn in_flight_sends_the_same_statements_for_a_small_and_a_large_tenant() {
    let pg = support::Pg::fresh().await;
    let small = support::seed(&pg, "small-tenant", "small-user", "Small User").await;
    let large = support::seed(&pg, "large-tenant", "large-user", "Large User").await;
    let small_portfolio = seed_progress_tenant(&pg, &small, "small", 2).await;
    let large_portfolio = seed_progress_tenant(&pg, &large, "large", 40).await;

    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(1)
        .min_connections(0)
        .connect(&pg.runtime_url)
        .await
        .expect("the counting pool");
    sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&pool)
        .await
        .expect("warm the counting pool");

    let (small_outcome, small_statements) = count_statements(invoke(
        &pool,
        registry(),
        small.tenant,
        request(
            "portfolio.in_flight",
            json!({"portfolio_id": small_portfolio.to_string()}),
            small.user_id,
            None,
        ),
    ))
    .await;
    assert_eq!(small_outcome.expect("the small in_flight").status, 200);
    let (large_outcome, large_statements) = count_statements(invoke(
        &pool,
        registry(),
        large.tenant,
        request(
            "portfolio.in_flight",
            json!({"portfolio_id": large_portfolio.to_string()}),
            large.user_id,
            None,
        ),
    ))
    .await;
    assert_eq!(large_outcome.expect("the large in_flight").status, 200);
    let (describe_outcome, describe_statements) = count_statements(invoke(
        &pool,
        registry(),
        small.tenant,
        request(
            "actions.describe",
            json!({"name": "portfolio.in_flight"}),
            small.user_id,
            None,
        ),
    ))
    .await;
    assert_eq!(describe_outcome.expect("actions.describe").status, 200);

    let mut tx = conveyor_store::begin_scoped(&pool, small.tenant)
        .await
        .expect("scope the direct reads");
    reset_statements();
    let guard = tracing::subscriber::set_default(StatementRecorder);
    let _in_flight =
        conveyor_store::spine::in_flight_tx(&mut tx, small.tenant, Some(small_portfolio))
            .await
            .expect("the in-flight set");
    let _progress = conveyor_store::progress::work_progress_tenant_tx(&mut tx, small.tenant)
        .await
        .expect("the progress document");
    let _activity = conveyor_store::progress::project_activity_tx(&mut tx, small.tenant)
        .await
        .expect("the project activity");
    let direct_statements = recorded_statements();
    drop(guard);
    tx.rollback().await.expect("rollback the direct reads");
    eprintln!(
        "INFLIGHTREADS.1 small={} large={} describe={} direct={}",
        small_statements.len(),
        large_statements.len(),
        describe_statements.len(),
        direct_statements.len()
    );

    assert_eq!(
        small_statements.len(),
        large_statements.len(),
        "the small tenant sent {} statements and the large tenant sent {}",
        small_statements.len(),
        large_statements.len()
    );
    assert_eq!(
        direct_statements.len(),
        19,
        "the action's own reads are 4 + 14 + 1 = 19: {direct_statements:#?}"
    );
    assert_eq!(
        small_statements.len(),
        describe_statements.len() + direct_statements.len(),
        "the invocation adds only the action's reads to the engine's fixed {} statements",
        describe_statements.len()
    );
    assert_eq!(
        large_statements.len(),
        describe_statements.len() + direct_statements.len()
    );
}
