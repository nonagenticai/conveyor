//! T13 toolkit catalogue, #2092 slice B — TOOL.9: a promotion stamps the platform version.
//!
//! `crates/api/tests/tool_promotion.rs::a_promotion_stamps_the_platform_version` is the
//! scenario's `Verify:` target. The design record's "no authoring action stamps a platform
//! version" refusal is replaced by `tool_authoring.promote`'s `accepted` row carrying the
//! stamped version (migrations/0166_toolkit_publication_invariants.sql).

// @verify=TOOL.9
#[path = "../../actions/tests/support/mod.rs"]
mod support;

use conveyor_store::begin_scoped;
use serde_json::json;
use uuid::Uuid;

#[tokio::test(flavor = "multi_thread")]
async fn a_promotion_stamps_the_platform_version() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // A promotable toolkit: published, tenant-catalogued. A development project carries the
    // platform review and an approved review gate sanctions the promotion.
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("TP-{}", Uuid::now_v7().simple()))
    .bind("Promotion proof")
    .fetch_one(&mut *tx)
    .await
    .expect("insert the project");
    let development_project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO development_project (tenant_id, project_id, repo, lane, implementer_id,
                                          acceptance_command)
         VALUES ($1, $2, 'nonagenticai/conveyor', 'issue/2168-toolkit-b', $3, 'true')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .bind(seeded.user_id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the development project");
    sqlx::query(
        "INSERT INTO approval (tenant_id, gate, kind, status, meta)
         VALUES ($1, 'development_projects.review', 'development', 'approved', $2)",
    )
    .bind(seeded.tenant_id)
    .bind(json!({"development_project_id": development_project_id.to_string()}))
    .execute(&mut *tx)
    .await
    .expect("approve the platform review");
    let toolkit_id: Uuid = sqlx::query_scalar(
        "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, auth_adapter,
                              owner, status, meta)
         VALUES ($1, 'promoted', 2, 'Promoted', 'promoted', 'none', 'tenant', 'published',
                 '{\"catalog\": \"tenant\"}'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the toolkit");
    tx.commit().await.expect("commit the fixture");

    let (status, body) = running
        .invoke(
            "tool_authoring.promote",
            "dev:alice",
            json!({
                "toolkit_id": toolkit_id,
                "development_project_id": development_project_id
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "the promotion succeeds: {body}");
    let out = &body["output"];
    assert_eq!(out["status"], "accepted", "{body}");
    assert_eq!(out["platform_version"], 1, "{body}");

    // The row reads back with the stamped version.
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let (status, platform_version): (String, Option<i64>) = sqlx::query_as(
        "SELECT status, platform_version
           FROM tool_promotion
          WHERE tenant_id = $1 AND toolkit_id = $2
          ORDER BY platform_version DESC NULLS LAST
          LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(toolkit_id)
    .fetch_one(&mut *tx)
    .await
    .expect("read the promotion row");
    tx.commit().await.expect("commit");
    assert_eq!((status.as_str(), platform_version), ("accepted", Some(1)));
}
