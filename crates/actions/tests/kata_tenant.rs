//! The kata's own tenant (SPEC_V2 §6.3, D45, D-T5-6; conveyor#975).
//!
//! A systemic kata improves a NAMED tenant's system, but its row and every Get are written in
//! the `kata` tenant — the actor holds a membership there, so there is no cross-tenant write to
//! authorize and no scope switch. The coached tenant is a pinned reference the kata never
//! writes in.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use serde_json::json;
use uuid::Uuid;

/// Count the kata-family rows a tenant owns INSIDE its scope. Every one of these tables is
/// FORCE ROW LEVEL SECURITY, so an unscoped `pg.owner` count would be zero for every tenant.
async fn kata_rows_in(pg: &support::Pg, tenant: TenantId) -> Vec<(String, i64)> {
    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scope");
    let rows: Vec<(String, i64)> = sqlx::query_as(
        "SELECT 'kata'::text, count(*) FROM kata WHERE tenant_id = $1
         UNION ALL SELECT 'kata_get', count(*) FROM kata_get WHERE tenant_id = $1
         UNION ALL SELECT 'kata_measurement', count(*) FROM kata_measurement WHERE tenant_id = $1
         UNION ALL SELECT 'kata_revert', count(*) FROM kata_revert WHERE tenant_id = $1
         UNION ALL SELECT 'kata_adoption', count(*) FROM kata_adoption WHERE tenant_id = $1
         UNION ALL SELECT 'kata_candidate', count(*) FROM kata_candidate WHERE tenant_id = $1
         UNION ALL SELECT 'kata_propagation', count(*) FROM kata_propagation
          WHERE tenant_id = $1",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *tx)
    .await
    .expect("count the kata-family rows");
    tx.commit().await.expect("commit");
    rows
}

fn count_of(rows: &[(String, i64)], table: &str) -> i64 {
    *rows
        .iter()
        .find(|(name, _)| name == table)
        .map(|(_, count)| count)
        .unwrap_or_else(|| panic!("{table} is in the count set"))
}

#[tokio::test]
async fn a_systemic_kata_opens_in_the_kata_tenant() {
    let pg = support::Pg::fresh().await;
    // Tenant A — the tenant the kata coaches.
    let coached = support::seed(&pg, "dev-a", "alice", "Alice").await;
    // The kata tenant comes from 0113_kata_tenant.sql; the fixture only adds a principal whose
    // ONLY membership is there, plus the spine and instrument the open requires.
    let anchor = support::kata::kata_tenant(&pg).await;
    let instrument =
        support::kata::instrument(&pg, &anchor.seeded, &[0.5], &[0.0], &[0.5], &[0.0]).await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "kata.open",
            anchor.token,
            json!({
                "job_binding_id": anchor.binding_id,
                "signature": "systemic-kata-tenant",
                "title": "A systemic improvement",
                "target_surface": "procedure",
                "target_ref": "process:delivery",
                "target_tenant_id": coached.tenant_id,
                "instrument_version_id": instrument.version_id,
                "threshold": 0.1,
                "noise_band": 0.0,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let id: Uuid = Uuid::parse_str(body["output"]["id"].as_str().expect("the kata id"))
        .expect("the kata id is a uuid");
    assert_eq!(
        body["output"]["target_tenant_id"],
        json!(coached.tenant_id.to_string()),
        "the view names the pinned target tenant"
    );

    let mut tx = begin_scoped(&pg.owner, anchor.seeded.tenant)
        .await
        .expect("scope");
    let row: (Uuid, Option<Uuid>) =
        sqlx::query_as("SELECT tenant_id, target_tenant_id FROM kata WHERE id = $1")
            .bind(id)
            .fetch_one(&mut *tx)
            .await
            .expect("read the kata row");
    tx.commit().await.expect("commit");

    assert_ne!(
        anchor.seeded.tenant_id, coached.tenant_id,
        "the fixture proves two distinct tenants"
    );
    assert_eq!(
        row.0, anchor.seeded.tenant_id,
        "the kata row is written under tenant `kata`, not the coached tenant"
    );
    assert_eq!(
        row.1,
        Some(coached.tenant_id),
        "the row pins tenant A as its target"
    );

    running.shutdown().await;
}

#[tokio::test]
async fn the_kata_pins_its_target_tenant_and_writes_no_target_row() {
    let pg = support::Pg::fresh().await;
    let coached = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let anchor = support::kata::kata_tenant(&pg).await;
    let instrument = support::kata::instrument(
        &pg,
        &anchor.seeded,
        &[0.9, 0.9],
        &[0.0, 0.0],
        &[0.4, 0.4],
        &[0.9, 0.9],
    )
    .await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "kata.open",
            anchor.token,
            json!({
                "job_binding_id": anchor.binding_id,
                "signature": "pinned-target",
                "title": "A kata that names its target",
                "target_surface": "procedure",
                "target_ref": "process:delivery",
                "target_tenant_id": coached.tenant_id,
                "instrument_version_id": instrument.version_id,
                "threshold": 0.1,
                "noise_band": 0.0,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let kata = body["output"]["id"]
        .as_str()
        .expect("the kata id")
        .to_owned();

    // Advance the kata through the Gets the loop records after the open.
    support::kata::to_proposed(&running, &anchor, &kata, &instrument, "process:delivery:v2").await;

    // The kata's own rows are all in the kata tenant...
    let in_kata = kata_rows_in(&pg, anchor.seeded.tenant).await;
    assert_eq!(count_of(&in_kata, "kata"), 1, "one kata row");
    assert_eq!(
        count_of(&in_kata, "kata_get"),
        4,
        "the four Gets the advance recorded"
    );

    // ...and the coached tenant owns nothing the kata wrote, in any family table.
    for (table, count) in kata_rows_in(&pg, coached.tenant).await {
        assert_eq!(
            count, 0,
            "the kata wrote no {table} row in the coached tenant"
        );
    }

    // The coached tenant's own actor cannot open a kata: the write scope is the kata tenant.
    let a_spine = support::kata::spine(&pg, &coached).await;
    let a_instrument =
        support::kata::instrument(&pg, &coached, &[0.5], &[0.0], &[0.5], &[0.0]).await;
    let (status, body) = running
        .invoke(
            "kata.open",
            "dev:alice",
            json!({
                "job_binding_id": a_spine.binding_id,
                "signature": "from-the-coached-tenant",
                "title": "A kata opened from the coached tenant",
                "target_surface": "procedure",
                "target_ref": "process:delivery",
                "target_tenant_id": coached.tenant_id,
                "instrument_version_id": a_instrument.version_id,
                "threshold": 0.1,
                "noise_band": 0.0,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "kata_tenant_required", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains(&anchor.seeded.tenant_id.to_string())),
        "the refusal names the kata tenant: {body}"
    );
    for (table, count) in kata_rows_in(&pg, coached.tenant).await {
        assert_eq!(
            count, 0,
            "the refused open wrote no {table} row in the coached tenant"
        );
    }

    running.shutdown().await;
}
