//! #1257 (U8, D78, T20 §4): the portfolio seat scope.
//!
//! `cargo test -p conveyor-store --test positions`.

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use conveyor_store::positions::{
    NewPosition, PositionStoreError, position_create_tx, position_get_tx, positions_list_tx,
};
use uuid::Uuid;

fn portfolio_seat(portfolio: Uuid, parent: Option<Uuid>, title: &str) -> NewPosition {
    NewPosition {
        chain: "change".to_owned(),
        scope_kind: "portfolio".to_owned(),
        department_id: None,
        portfolio_id: Some(portfolio),
        value_stream_id: None,
        tranche_id: None,
        team_id: None,
        programme_id: None,
        project_id: None,
        work_package_id: None,
        capability_id: None,
        job_id: None,
        parent_position_id: parent,
        holder_user_id: None,
        binding_id: None,
        title: title.to_owned(),
        meta: serde_json::json!({}),
    }
}

fn programme_seat(programme: Uuid, parent: Option<Uuid>) -> NewPosition {
    NewPosition {
        chain: "change".to_owned(),
        scope_kind: "programme".to_owned(),
        department_id: None,
        portfolio_id: None,
        value_stream_id: None,
        tranche_id: None,
        team_id: None,
        programme_id: Some(programme),
        project_id: None,
        work_package_id: None,
        capability_id: None,
        job_id: None,
        parent_position_id: parent,
        holder_user_id: None,
        binding_id: None,
        title: "Programme seat".to_owned(),
        meta: serde_json::json!({}),
    }
}

#[tokio::test]
async fn a_portfolio_seat_round_trips_and_lists_by_its_scope() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "positions-portfolio").await;
    let tenant = TenantId::from_uuid(seed.tenant).expect("tenant");

    let created = {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        let seat = position_create_tx(
            &mut tx,
            tenant,
            &portfolio_seat(seed.portfolio, None, "Portfolio manager"),
        )
        .await
        .expect("create the portfolio seat");
        tx.commit().await.expect("commit");
        seat
    };
    assert_eq!(created.scope_kind, "portfolio");
    assert_eq!(created.scope_id(), Some(seed.portfolio));

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let read = position_get_tx(&mut tx, tenant, created.id)
        .await
        .expect("get the seat");
    assert_eq!(read.scope_id(), Some(seed.portfolio));
    let listed = positions_list_tx(
        &mut tx,
        tenant,
        Some("change"),
        Some("portfolio"),
        Some(seed.portfolio),
        None,
    )
    .await
    .expect("list the portfolio seats");
    tx.rollback().await.expect("roll back");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, created.id);
}

#[tokio::test]
async fn a_portfolio_seat_must_name_exactly_its_portfolio_row() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "positions-shape").await;
    let tenant = TenantId::from_uuid(seed.tenant).expect("tenant");

    {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        let mut wrong = portfolio_seat(seed.portfolio, None, "Wrong");
        wrong.portfolio_id = None;
        wrong.programme_id = Some(seed.programme);
        let refused = position_create_tx(&mut tx, tenant, &wrong).await;
        tx.rollback().await.expect("roll back");
        assert!(
            matches!(refused, Err(PositionStoreError::InvalidScope(_))),
            "a portfolio seat that names a programme row is refused: {refused:?}"
        );
    }

    {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        let mut missing = portfolio_seat(seed.portfolio, None, "Missing");
        missing.portfolio_id = None;
        let refused = position_create_tx(&mut tx, tenant, &missing).await;
        tx.rollback().await.expect("roll back");
        assert!(
            matches!(refused, Err(PositionStoreError::InvalidScope(_))),
            "a portfolio seat without its row is refused: {refused:?}"
        );
    }

    let other = support::seed_tenant(&db.super_pool, "positions-shape-other").await;
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let refused = position_create_tx(
        &mut tx,
        tenant,
        &portfolio_seat(other.portfolio, None, "Other tenant"),
    )
    .await;
    tx.rollback().await.expect("roll back");
    assert!(
        matches!(refused, Err(PositionStoreError::NotFound("portfolio"))),
        "another tenant's portfolio row does not resolve: {refused:?}"
    );
}

#[tokio::test]
async fn a_portfolio_seat_commands_a_programme_seat_and_not_the_reverse() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "positions-rank").await;
    let tenant = TenantId::from_uuid(seed.tenant).expect("tenant");

    let (portfolio, programme) = {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        let portfolio = position_create_tx(
            &mut tx,
            tenant,
            &portfolio_seat(seed.portfolio, None, "Portfolio"),
        )
        .await
        .expect("portfolio seat");
        let programme = position_create_tx(
            &mut tx,
            tenant,
            &programme_seat(seed.programme, Some(portfolio.id)),
        )
        .await
        .expect("a programme seat is below its portfolio seat");
        tx.commit().await.expect("commit");
        (portfolio, programme)
    };

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let lower = position_create_tx(
        &mut tx,
        tenant,
        &portfolio_seat(seed.portfolio, Some(programme.id), "Below a programme"),
    )
    .await;
    tx.rollback().await.expect("roll back");
    assert!(
        matches!(lower, Err(PositionStoreError::ScopeViolation(_))),
        "a portfolio seat cannot hang below a programme seat: {lower:?}"
    );
    assert_eq!(portfolio.scope_kind, "portfolio");
    assert_eq!(programme.parent_position_id, Some(portfolio.id));
}

#[tokio::test]
async fn the_unique_index_distinguishes_seats_by_portfolio() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "positions-unique").await;
    let tenant = TenantId::from_uuid(seed.tenant).expect("tenant");

    {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        position_create_tx(
            &mut tx,
            tenant,
            &portfolio_seat(seed.portfolio, None, "First"),
        )
        .await
        .expect("first seat");
        let duplicate = position_create_tx(
            &mut tx,
            tenant,
            &portfolio_seat(seed.portfolio, None, "Second"),
        )
        .await;
        tx.rollback().await.expect("roll back");
        assert!(
            matches!(duplicate, Err(PositionStoreError::Database(_))),
            "two seats for the same portfolio and parent collide: {duplicate:?}"
        );
    }

    let second = {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        let row = sqlx::query_scalar(
            "INSERT INTO portfolio (tenant_id, key, name) VALUES ($1, 'second', 'Second')
             RETURNING id",
        )
        .bind(seed.tenant)
        .fetch_one(&mut *tx)
        .await
        .expect("second portfolio");
        tx.commit().await.expect("commit");
        row
    };
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    position_create_tx(
        &mut tx,
        tenant,
        &portfolio_seat(second, None, "Another portfolio"),
    )
    .await
    .expect("a different portfolio is a different seat namespace");
    tx.commit().await.expect("commit");
}
