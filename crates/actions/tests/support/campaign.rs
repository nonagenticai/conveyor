//! Campaign rows for tests that need one to exist without going through `campaign.create`.

use sqlx::AssertSqlSafe;
use uuid::Uuid;

use super::{Pg, Seeded};

/// A programme and one project in it, in the seeded tenant.
pub async fn campaign_anchors(pg: &Pg, seeded: &Seeded) -> (Uuid, Uuid) {
    let suffix = Uuid::now_v7().simple().to_string();
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, owner_user_id)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("Campaign programme {suffix}"))
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("campaign programme");
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, $2, 'Campaign project', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("CMP-{suffix}"))
    .bind(programme)
    .fetch_one(&pg.super_pool)
    .await
    .expect("campaign project");
    (programme, project)
}

/// A WBS node with a card of its own, in the seeded tenant and the given project.
pub async fn wbs_node(pg: &Pg, seeded: &Seeded, project: Uuid, kind: &str, status: &str) -> Uuid {
    let board: Uuid = sqlx::query_scalar(
        "INSERT INTO board (tenant_id, project_id, name) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(format!("Delivery {}", Uuid::now_v7()))
    .fetch_one(&pg.super_pool)
    .await
    .expect("work package board");
    let list: Uuid = sqlx::query_scalar(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         VALUES ($1, $2, 'Active', 1024, 'active') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(board)
    .fetch_one(&pg.super_pool)
    .await
    .expect("work package list");
    let card_type: Uuid = sqlx::query_scalar(
        "INSERT INTO card_type (tenant_id, code, label) VALUES ($1, 'campaign_work', 'Campaign work')
         ON CONFLICT (tenant_id, code) DO UPDATE SET label = excluded.label
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("work package card type");
    let card: Uuid = sqlx::query_scalar(
        "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, position, created_by)
         VALUES ($1, $2, $3, $4, 'Campaign work', 1024, $5) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(board)
    .bind(list)
    .bind(card_type)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("work package card");
    sqlx::query_scalar(
        "INSERT INTO wbs_node (tenant_id, project_id, kind, title, status, card_id)
         VALUES ($1, $2, $3, 'Campaign work', $4, $5) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(kind)
    .bind(status)
    .bind(card)
    .fetch_one(&pg.super_pool)
    .await
    .expect("wbs node")
}

/// The open work package a project needs before a campaign can be created in it.
pub async fn open_work_package(pg: &Pg, seeded: &Seeded, project: Uuid) -> Uuid {
    wbs_node(pg, seeded, project, "work_package", "open").await
}

/// A campaign in the seeded tenant with its own programme and project, and no work package: the
/// row a campaign from before that rule has.
pub async fn anchored_campaign(pg: &Pg, seeded: &Seeded, name: &str) -> Uuid {
    let (programme, project) = campaign_anchors(pg, seeded).await;
    sqlx::query_scalar(
        "INSERT INTO campaign (tenant_id, name, accountable_seat, programme_id, project_id)
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(name)
    .bind(seeded.user_id)
    .bind(programme)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("anchored campaign")
}

/// A campaign from before the anchors existed (0281): no programme and no project. The guard of
/// 0345 is off for this one insert only, because such a row can no longer be written.
pub async fn campaign_from_before_the_anchors(pg: &Pg, seeded: &Seeded, name: &str) -> Uuid {
    let guard = |state: &str| {
        AssertSqlSafe(format!(
            "ALTER TABLE campaign {state} TRIGGER campaign_anchor_guard"
        ))
    };
    let mut tx = pg.super_pool.begin().await.expect("begin");
    sqlx::query(guard("DISABLE"))
        .execute(&mut *tx)
        .await
        .expect("disable the guard");
    let campaign = sqlx::query_scalar(
        "INSERT INTO campaign (tenant_id, name, accountable_seat) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(name)
    .bind(seeded.user_id)
    .fetch_one(&mut *tx)
    .await
    .expect("campaign without anchors");
    sqlx::query(guard("ENABLE"))
        .execute(&mut *tx)
        .await
        .expect("enable the guard");
    tx.commit().await.expect("commit");
    campaign
}
