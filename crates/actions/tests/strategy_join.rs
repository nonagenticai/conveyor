//! C-U4 — strategy/architecture join anchors: `strategy.set_create` accepts a programme or
//! portfolio anchor, `strategy.set_get` returns both anchors, and the tenant-composite FKs and
//! at-most-one CHECKs refuse a foreign-tenant or double anchor (conveyor#3159).
//!
//! `cargo test -p conveyor-actions --test strategy_join`.
//!
//! scenario id CU4.4 `a_strategy_set_carries_its_scope_anchors_and_refuses_foreign_or_double_ones`

mod support;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

async fn tenant_programme(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, owner_user_id)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!(
        "Strategy join programme {}",
        Uuid::now_v7().simple()
    ))
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert programme")
}

async fn tenant_portfolio(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO portfolio (tenant_id, key, name)
         VALUES ($1, $2, 'Strategy join portfolio') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("join-{}", Uuid::now_v7().simple()))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert portfolio")
}

async fn tenant_document(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO document (tenant_id, title, kind, status)
         VALUES ($1, 'Strategy join document', 'document', 'active') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert document")
}

async fn strategy_set_count(pg: &support::Pg, tenant: Uuid) -> i64 {
    sqlx::query_scalar("SELECT count(*)::bigint FROM strategy_set WHERE tenant_id = $1")
        .bind(tenant)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count strategy_set")
}

async fn document_count(pg: &support::Pg, tenant: Uuid) -> i64 {
    sqlx::query_scalar("SELECT count(*)::bigint FROM document WHERE tenant_id = $1")
        .bind(tenant)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count document")
}

/// The SQLSTATE of a refused direct write, for the composite-FK and CHECK refusal cases.
fn sqlstate(error: &sqlx::Error) -> Option<String> {
    error
        .as_database_error()
        .and_then(|database| database.code())
        .map(|code| code.into_owned())
}

/// @verify=CU4.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_strategy_set_carries_its_scope_anchors_and_refuses_foreign_or_double_ones() {
    let (pg, running, seeded) = fixture().await;
    let programme_id = tenant_programme(&pg, &seeded).await;
    let portfolio_id = tenant_portfolio(&pg, &seeded).await;

    // A set anchored to a programme returns both anchors from set_get.
    let (status, created) = running
        .invoke(
            "strategy.set_create",
            TOKEN,
            json!({
                "subject": "conveyor",
                "title": "Programme-anchored strategy set",
                "programme_id": programme_id
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "strategy.set_create on a programme: {created}");
    let programme_set_id = text(output(&created), "id");
    assert_eq!(
        output(&created)["programme_id"],
        json!(programme_id),
        "{created}"
    );
    assert!(output(&created)["portfolio_id"].is_null(), "{created}");

    let (status, read) = running
        .invoke(
            "strategy.set_get",
            TOKEN,
            json!({"strategy_set_id": programme_set_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "strategy.set_get: {read}");
    assert_eq!(output(&read)["programme_id"], json!(programme_id));
    assert!(output(&read)["portfolio_id"].is_null(), "{read}");

    // A set anchored to a portfolio returns the portfolio anchor and a null programme.
    let (status, created) = running
        .invoke(
            "strategy.set_create",
            TOKEN,
            json!({
                "subject": "conveyor",
                "title": "Portfolio-anchored strategy set",
                "portfolio_id": portfolio_id
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "strategy.set_create on a portfolio: {created}");
    let portfolio_set_id = text(output(&created), "id");
    let (status, read) = running
        .invoke(
            "strategy.set_get",
            TOKEN,
            json!({"strategy_set_id": portfolio_set_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "strategy.set_get: {read}");
    assert_eq!(output(&read)["portfolio_id"], json!(portfolio_id));
    assert!(output(&read)["programme_id"].is_null(), "{read}");

    let sets_before = strategy_set_count(&pg, seeded.tenant_id).await;
    let documents_before = document_count(&pg, seeded.tenant_id).await;

    // Both anchors at once is refused 422 and writes no row.
    let (status, refused) = running
        .invoke(
            "strategy.set_create",
            TOKEN,
            json!({
                "subject": "conveyor",
                "title": "Double-anchored strategy set",
                "programme_id": programme_id,
                "portfolio_id": portfolio_id
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");

    // A foreign tenant's programme or portfolio is refused and writes no row.
    let other = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let other_programme = tenant_programme(&pg, &other).await;
    let other_portfolio = tenant_portfolio(&pg, &other).await;
    for (field, foreign_id) in [
        ("programme_id", other_programme),
        ("portfolio_id", other_portfolio),
    ] {
        let mut input = json!({
            "subject": "conveyor",
            "title": format!("Foreign {field} strategy set"),
        });
        input[field] = json!(foreign_id);
        let (status, refused) = running
            .invoke("strategy.set_create", TOKEN, input, None, None, None)
            .await;
        assert!(
            status == 404 || status == 422,
            "foreign {field} must refuse 404/422: {status} {refused}"
        );
    }
    assert_eq!(
        strategy_set_count(&pg, seeded.tenant_id).await,
        sets_before,
        "refused strategy set creates write no strategy_set row"
    );
    assert_eq!(
        document_count(&pg, seeded.tenant_id).await,
        documents_before,
        "refused strategy set creates write no governed document"
    );

    // The composite FK refuses a foreign tenant anchor even with RLS bypassed (owner pool).
    let document_id = tenant_document(&pg, &seeded).await;
    let error = sqlx::query(
        "INSERT INTO strategy_set (tenant_id, subject, title, document_id, programme_id)
         VALUES ($1, 'conveyor', 'Direct foreign programme', $2, $3)",
    )
    .bind(seeded.tenant_id)
    .bind(document_id)
    .bind(other_programme)
    .execute(&pg.super_pool)
    .await
    .expect_err("the composite FK refuses a foreign-tenant programme_id");
    assert_eq!(sqlstate(&error).as_deref(), Some("23503"), "{error}");

    let error = sqlx::query(
        "INSERT INTO strategy_set (tenant_id, subject, title, document_id, portfolio_id)
         VALUES ($1, 'conveyor', 'Direct foreign portfolio', $2, $3)",
    )
    .bind(seeded.tenant_id)
    .bind(document_id)
    .bind(other_portfolio)
    .execute(&pg.super_pool)
    .await
    .expect_err("the composite FK refuses a foreign-tenant portfolio_id");
    assert_eq!(sqlstate(&error).as_deref(), Some("23503"), "{error}");

    // The at-most-one CHECK refuses both anchors on one row.
    let error = sqlx::query(
        "INSERT INTO strategy_set
             (tenant_id, subject, title, document_id, programme_id, portfolio_id)
         VALUES ($1, 'conveyor', 'Direct double anchor', $2, $3, $4)",
    )
    .bind(seeded.tenant_id)
    .bind(document_id)
    .bind(programme_id)
    .bind(portfolio_id)
    .execute(&pg.super_pool)
    .await
    .expect_err("the at-most-one CHECK refuses programme_id and portfolio_id together");
    assert_eq!(sqlstate(&error).as_deref(), Some("23514"), "{error}");

    // The model anchors behave the same way: composite project FK, foreign programme FK and the
    // model at-most-one CHECK.
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, $2, 'Strategy join project', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("SJ-{}", Uuid::now_v7().simple()))
    .bind(programme_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert project");
    let other_project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name)
         VALUES ($1, $2, 'Other strategy join project') RETURNING id",
    )
    .bind(other.tenant_id)
    .bind(format!("OSJ-{}", Uuid::now_v7().simple()))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert other project");

    let error = sqlx::query(
        "INSERT INTO model (tenant_id, language, language_version, title, project_id)
         VALUES ($1, 'archimate', '3.2', 'Foreign project model', $2)",
    )
    .bind(seeded.tenant_id)
    .bind(other_project)
    .execute(&pg.super_pool)
    .await
    .expect_err("the composite model_project_fk refuses a foreign-tenant project_id");
    assert_eq!(sqlstate(&error).as_deref(), Some("23503"), "{error}");

    let error = sqlx::query(
        "INSERT INTO model (tenant_id, language, language_version, title, programme_id)
         VALUES ($1, 'archimate', '3.2', 'Foreign programme model', $2)",
    )
    .bind(seeded.tenant_id)
    .bind(other_programme)
    .execute(&pg.super_pool)
    .await
    .expect_err("the composite model_programme_fk refuses a foreign-tenant programme_id");
    assert_eq!(sqlstate(&error).as_deref(), Some("23503"), "{error}");

    let error = sqlx::query(
        "INSERT INTO model
             (tenant_id, language, language_version, title, project_id, programme_id)
         VALUES ($1, 'archimate', '3.2', 'Double anchor model', $2, $3)",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .bind(programme_id)
    .execute(&pg.super_pool)
    .await
    .expect_err("the model at-most-one CHECK refuses project_id and programme_id together");
    assert_eq!(sqlstate(&error).as_deref(), Some("23514"), "{error}");
}
