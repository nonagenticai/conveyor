//! #1257 (U8, D78): the first-class portfolio store.
//!
//! One fresh migrated database per test; writes run as `conveyor_runtime` in a scoped
//! transaction, and the fixtures are superuser SQL (the positive control for FORCE RLS).
//!
//! `cargo test -p conveyor-store --test portfolio`.

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::{TenantId, Version};
use conveyor_store::begin_scoped;
use conveyor_store::portfolio::{
    NewPortfolioRow, PortfolioPage, PortfolioPatch, PortfolioStoreError, ProgrammePatch,
    create_portfolio_tx, ensure_portfolio_tx, get_portfolio_tx, list_portfolios_tx,
    update_portfolio_tx, update_programme_tx,
};
use conveyor_store::project::{
    NewProgramme, NewProject, ProjectStoreError, get_project_tx, insert_programme_tx,
    insert_project_tx,
};
use conveyor_store::spine::in_flight_tx;
use sqlx::PgPool;
use uuid::Uuid;

fn first_page() -> PortfolioPage {
    PortfolioPage::new(50)
}

async fn create_portfolio(pool: &PgPool, tenant: TenantId, key: &str) -> Uuid {
    let mut tx = begin_scoped(pool, tenant).await.expect("scope");
    let record = create_portfolio_tx(
        &mut tx,
        tenant,
        &NewPortfolioRow {
            key: key.to_owned(),
            name: format!("Portfolio {key}"),
            status: None,
            owner_user_id: None,
            meta: serde_json::json!({}),
        },
    )
    .await
    .expect("create the portfolio");
    tx.commit().await.expect("commit");
    record.id
}

#[tokio::test]
async fn portfolio_round_trips_and_bumps_the_version() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "portfolio-roundtrip").await;
    let tenant = TenantId::from_uuid(seed.tenant).expect("tenant");

    let created = {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        let record = create_portfolio_tx(
            &mut tx,
            tenant,
            &NewPortfolioRow {
                key: "alpha".to_owned(),
                name: "Alpha".to_owned(),
                status: None,
                owner_user_id: Some(seed.user),
                meta: serde_json::json!({"note": "first"}),
            },
        )
        .await
        .expect("create");
        tx.commit().await.expect("commit");
        record
    };
    assert_eq!(created.key, "alpha");
    assert_eq!(created.name, "Alpha");
    assert_eq!(created.status, "active", "the column default applies");
    assert_eq!(created.version.get(), 1);

    {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        let read = get_portfolio_tx(&mut tx, tenant, created.id)
            .await
            .expect("get")
            .expect("the portfolio exists");
        tx.commit().await.expect("commit");
        assert_eq!(read.id, created.id);
        assert_eq!(read.meta["note"], "first");
    }

    {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        let updated = update_portfolio_tx(
            &mut tx,
            tenant,
            created.id,
            Version::INITIAL,
            &PortfolioPatch {
                name: Some("Alpha II".to_owned()),
                ..PortfolioPatch::default()
            },
        )
        .await
        .expect("update");
        tx.commit().await.expect("commit");
        assert_eq!(updated.name, "Alpha II");
        assert_eq!(
            updated.version.get(),
            created.version.get() + 1,
            "one update, one version"
        );
    }

    {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        let stale = update_portfolio_tx(
            &mut tx,
            tenant,
            created.id,
            Version::INITIAL,
            &PortfolioPatch {
                name: Some("should not land".to_owned()),
                ..PortfolioPatch::default()
            },
        )
        .await;
        tx.rollback().await.expect("roll back the stale write");
        assert!(
            matches!(stale, Err(PortfolioStoreError::VersionMismatch { .. })),
            "a stale If-Match is a VersionMismatch: {stale:?}"
        );
    }

    {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        let (rows, cursor) = list_portfolios_tx(&mut tx, tenant, &first_page())
            .await
            .expect("list");
        tx.commit().await.expect("commit");
        assert!(cursor.is_none());
        assert!(
            rows.iter().any(|row| row.id == created.id),
            "the created portfolio is listed"
        );
        assert!(
            rows.iter().any(|row| row.id == seed.portfolio),
            "the fixture's default portfolio is listed"
        );
    }
}

#[tokio::test]
async fn portfolio_key_and_name_are_tenant_unique() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "portfolio-unique").await;
    let tenant = TenantId::from_uuid(seed.tenant).expect("tenant");
    create_portfolio(&db.runtime, tenant, "alpha").await;

    for (key, name) in [("alpha", "Another name"), ("beta", "Portfolio alpha")] {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        let refused = create_portfolio_tx(
            &mut tx,
            tenant,
            &NewPortfolioRow {
                key: key.to_owned(),
                name: name.to_owned(),
                status: None,
                owner_user_id: None,
                meta: serde_json::json!({}),
            },
        )
        .await;
        tx.rollback().await.expect("roll back the refused insert");
        assert!(
            matches!(refused, Err(PortfolioStoreError::Database(_))),
            "a duplicate key or name is the database's refusal: {refused:?}"
        );
    }
}

#[tokio::test]
async fn programme_defaults_to_the_default_portfolio_and_moves_with_its_projects() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "portfolio-move").await;
    let tenant = TenantId::from_uuid(seed.tenant).expect("tenant");

    let (programme, project) = {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        let programme = insert_programme_tx(&mut tx, tenant, &NewProgramme::new("Transformation"))
            .await
            .expect("create the programme");
        let project = insert_project_tx(
            &mut tx,
            tenant,
            &NewProject {
                programme_id: Some(programme.id),
                ..NewProject::new("TRANSFORM", "Transformation project")
            },
        )
        .await
        .expect("create the project");
        tx.commit().await.expect("commit");
        (programme, project)
    };
    assert_eq!(
        programme.portfolio_id, seed.portfolio,
        "an unplaced programme takes the tenant's default portfolio"
    );
    assert_eq!(
        project.portfolio_id, programme.portfolio_id,
        "a project under a programme follows the programme"
    );

    let second = create_portfolio(&db.runtime, tenant, "second").await;
    let (updated, moved) = {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        let updated = update_programme_tx(
            &mut tx,
            tenant,
            programme.id,
            programme.version,
            &ProgrammePatch {
                portfolio_id: Some(second),
                ..ProgrammePatch::default()
            },
        )
        .await
        .expect("move the programme");
        let moved = get_project_tx(&mut tx, tenant, project.id)
            .await
            .expect("read the project")
            .expect("the project exists");
        tx.commit().await.expect("commit");
        (updated, moved)
    };
    assert_eq!(updated.portfolio_id, second);
    assert_eq!(
        moved.portfolio_id, second,
        "moving the programme moves its projects in the same transaction"
    );
    assert_eq!(
        moved.version.get(),
        project.version.get() + 1,
        "the placement change bumps the project's version"
    );
}

#[tokio::test]
async fn a_solo_project_takes_an_explicit_portfolio_and_a_mismatch_is_refused() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "portfolio-membership").await;
    let tenant = TenantId::from_uuid(seed.tenant).expect("tenant");
    let second = create_portfolio(&db.runtime, tenant, "second").await;

    let programme = {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        let programme = insert_programme_tx(&mut tx, tenant, &NewProgramme::new("Programme"))
            .await
            .expect("create the programme");
        tx.commit().await.expect("commit");
        programme
    };

    {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        let refused = insert_project_tx(
            &mut tx,
            tenant,
            &NewProject {
                programme_id: Some(programme.id),
                portfolio_id: Some(second),
                ..NewProject::new("MISMATCH", "Mismatched placement")
            },
        )
        .await;
        tx.rollback().await.expect("roll back the refused insert");
        assert!(
            matches!(refused, Err(ProjectStoreError::PortfolioMismatch { .. })),
            "an explicit portfolio that disagrees with the programme is refused: {refused:?}"
        );
    }

    let solo = {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        let solo = insert_project_tx(
            &mut tx,
            tenant,
            &NewProject {
                portfolio_id: Some(second),
                ..NewProject::new("SOLO", "Solo project")
            },
        )
        .await
        .expect("create the solo project");
        tx.commit().await.expect("commit");
        solo
    };
    assert_eq!(solo.portfolio_id, second);
    assert!(
        solo.programme_id.is_none(),
        "a solo project has no programme"
    );
}

#[tokio::test]
async fn in_flight_reads_one_portfolio_programmes_and_solo_projects_only() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "portfolio-in-flight").await;
    let tenant = TenantId::from_uuid(seed.tenant).expect("tenant");
    let first = seed.portfolio;
    let second = create_portfolio(&db.runtime, tenant, "second").await;

    let (programme_a, member_a, solo_a, programme_b, member_b) = {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        let programme_a = insert_programme_tx(&mut tx, tenant, &NewProgramme::new("A"))
            .await
            .expect("programme A");
        let member_a = insert_project_tx(
            &mut tx,
            tenant,
            &NewProject {
                programme_id: Some(programme_a.id),
                ..NewProject::new("MEMBER-A", "Member A")
            },
        )
        .await
        .expect("member A");
        let solo_a = insert_project_tx(
            &mut tx,
            tenant,
            &NewProject {
                portfolio_id: Some(first),
                ..NewProject::new("SOLO-A", "Solo A")
            },
        )
        .await
        .expect("solo A");
        let programme_b = insert_programme_tx(
            &mut tx,
            tenant,
            &NewProgramme {
                portfolio_id: Some(second),
                ..NewProgramme::new("B")
            },
        )
        .await
        .expect("programme B");
        let member_b = insert_project_tx(
            &mut tx,
            tenant,
            &NewProject {
                programme_id: Some(programme_b.id),
                ..NewProject::new("MEMBER-B", "Member B")
            },
        )
        .await
        .expect("member B");
        tx.commit().await.expect("commit");
        (programme_a, member_a, solo_a, programme_b, member_b)
    };
    assert_eq!(programme_a.portfolio_id, first);
    assert_eq!(member_a.portfolio_id, first);
    assert_eq!(programme_b.portfolio_id, second);
    assert_eq!(member_b.portfolio_id, second);

    {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        let in_flight = in_flight_tx(&mut tx, tenant, Some(first))
            .await
            .expect("in flight for the first portfolio");
        tx.commit().await.expect("commit");
        assert!(
            in_flight.projects.iter().any(|row| row.id == solo_a.id),
            "the solo project is in flight"
        );
        assert!(
            !in_flight.projects.iter().any(|row| row.id == member_a.id),
            "a project under a programme is listed through its programme, not twice"
        );
        assert!(
            !in_flight.projects.iter().any(|row| row.id == member_b.id),
            "another portfolio's project is not in this portfolio"
        );
        assert!(
            in_flight
                .programmes
                .iter()
                .any(|row| row.id == programme_a.id),
            "the portfolio's programme is in flight"
        );
        assert!(
            !in_flight
                .programmes
                .iter()
                .any(|row| row.id == programme_b.id),
            "another portfolio's programme is not in this portfolio"
        );
    }

    {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        let in_flight = in_flight_tx(&mut tx, tenant, Some(second))
            .await
            .expect("in flight for the second portfolio");
        tx.commit().await.expect("commit");
        assert!(
            in_flight
                .programmes
                .iter()
                .any(|row| row.id == programme_b.id),
            "the second portfolio's programme is in flight"
        );
        assert!(
            !in_flight.projects.iter().any(|row| row.id == solo_a.id),
            "the first portfolio's solo project is not in the second"
        );
    }

    {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        let default = in_flight_tx(&mut tx, tenant, None)
            .await
            .expect("the default portfolio is the omitted id");
        tx.commit().await.expect("commit");
        assert!(
            default.projects.iter().any(|row| row.id == solo_a.id),
            "None reads the tenant's default portfolio"
        );
    }

    {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        let unknown = in_flight_tx(&mut tx, tenant, Some(Uuid::now_v7())).await;
        tx.rollback().await.expect("roll back the unknown read");
        assert!(
            matches!(
                unknown,
                Err(conveyor_store::spine::PlanStoreError::NotFound { .. })
            ),
            "an unknown portfolio id is a NotFound: {unknown:?}"
        );
    }
}

#[tokio::test]
async fn another_tenants_portfolio_is_invisible_and_unassignable() {
    let db = support::TestDb::fresh().await;
    let mine = support::seed_tenant(&db.super_pool, "portfolio-mine").await;
    let theirs = support::seed_tenant(&db.super_pool, "portfolio-theirs").await;
    let tenant = TenantId::from_uuid(mine.tenant).expect("tenant");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    assert!(
        get_portfolio_tx(&mut tx, tenant, theirs.portfolio)
            .await
            .expect("get")
            .is_none(),
        "another tenant's portfolio id reads as absent"
    );
    let refused = ensure_portfolio_tx(&mut tx, tenant, theirs.portfolio).await;
    assert!(
        matches!(refused, Err(PortfolioStoreError::NotFound)),
        "another tenant's portfolio id is refused: {refused:?}"
    );
    tx.rollback().await.expect("roll back");
}
