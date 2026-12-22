//! `seed_programme`: the buildout programme and its projects are idempotent rows.
//!
//! The natural keys are `(tenant, programme.name)` and `(tenant, project.key)`. A second run
//! with an unchanged document creates nothing, bumps no version and leaves `updated_at` alone;
//! the programme owns its named meta keys and preserves every other key a later job wrote.
//!
//! `cargo test -p conveyor-store --test seed_programme`.
// @verify=MAIN-RED.1 the seed programme suite parses the definition and seeds idempotently

#[path = "support/mod.rs"]
mod support;

use conveyor_store::seed_programme::{seed_programme, seed_programme_tx};
use uuid::Uuid;

#[tokio::test]
async fn seed_programme_is_idempotent() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "prog").await;

    let first = seed_programme(&db.super_pool, Some("prog"))
        .await
        .expect("first run");
    assert_eq!(first.len(), 1, "one tenant targeted");
    let (slug, counts) = &first[0];
    assert_eq!(slug, "prog");
    assert_eq!(counts.created, 76, "the programme and its 75 projects");
    assert_eq!(counts.updated, 0);
    assert_eq!(counts.skipped, 0);

    let second = seed_programme(&db.super_pool, Some("prog"))
        .await
        .expect("second run");
    let counts = second[0].1;
    assert_eq!(counts.created, 0, "a second run creates nothing");
    assert_eq!(counts.updated, 0, "a second run updates nothing");
    assert_eq!(counts.skipped, 76);

    let programmes: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM programme WHERE tenant_id = $1 AND name = 'conveyor buildout'",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count programmes");
    assert_eq!(programmes, 1);

    let projects: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM project
          WHERE tenant_id = $1 AND programme_id IS NOT NULL AND meta ? 'track'",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count projects");
    assert_eq!(projects, 75);

    let versions: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM project
          WHERE tenant_id = $1 AND meta ? 'track' AND version <> 1",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count bumped versions");
    assert_eq!(versions, 0, "a repeated seed does not bump a version");
}

#[tokio::test]
async fn seed_programme_links_the_registered_issues() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "links").await;

    seed_programme(&db.super_pool, Some("links"))
        .await
        .expect("seed");

    let issues: serde_json::Value = sqlx::query_scalar(
        "SELECT meta -> 'issues' FROM project WHERE tenant_id = $1 AND key = 'S12'",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("S12 issues");
    // The seed is FROZEN: `seed/programme.json` is the bootstrap of record, so the live row must
    // carry exactly the seed's S12 list. The registry export (`docs/design/data/issues.json`) is
    // still refreshed, but it no longer regenerates the seed; a link below only has to name an
    // issue that still exists — it is not a set that must track every new S12-labelled unit.
    let frozen: serde_json::Value =
        serde_json::from_str(include_str!("../../../seed/programme.json"))
            .expect("the frozen seed parses");
    let mut expected: Vec<i64> = frozen["projects"]
        .as_array()
        .expect("projects")
        .iter()
        .find(|project| project["key"].as_str() == Some("S12"))
        .expect("S12 in the frozen seed")["meta"]["issues"]
        .as_array()
        .expect("S12 issues")
        .iter()
        .filter_map(|number| number.as_i64())
        .collect();
    expected.sort_unstable();
    assert!(!expected.is_empty(), "S12 links its units");
    let mut live: Vec<i64> = issues
        .as_array()
        .expect("the live S12 issues array")
        .iter()
        .filter_map(|number| number.as_i64())
        .collect();
    live.sort_unstable();
    assert_eq!(
        live, expected,
        "the live row carries the frozen seed's S12 list"
    );

    // A link is only real if the issue exists: the registry still carries every linked number.
    let registry: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/design/data/issues.json"
        ))
        .expect("the exported issue registry"),
    )
    .expect("the registry is JSON");
    let known: std::collections::HashSet<i64> = registry["issues"]
        .as_array()
        .expect("issues")
        .iter()
        .filter_map(|issue| issue["number"].as_i64())
        .collect();
    let missing: Vec<i64> = expected
        .iter()
        .copied()
        .filter(|number| !known.contains(number))
        .collect();
    assert!(
        missing.is_empty(),
        "S12 links issues the registry does not carry: {missing:?}"
    );

    let spec: serde_json::Value = sqlx::query_scalar(
        "SELECT meta -> 'issues' FROM project WHERE tenant_id = $1 AND key = 'SPEC-V2'",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("SPEC-V2 issues");
    assert_eq!(spec, serde_json::json!([24]));

    // Every project carries the plan and track that let the design site render the programme.
    let missing: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM project
          WHERE tenant_id = $1 AND meta ? 'track'
            AND (meta ->> 'plan' IS NULL OR meta ->> 'track' IS NULL)",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count incomplete projects");
    assert_eq!(missing, 0);
}

#[tokio::test]
async fn seed_programme_preserves_meta_the_seed_does_not_own() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "meta").await;

    seed_programme(&db.super_pool, Some("meta"))
        .await
        .expect("seed");
    sqlx::query(
        "UPDATE project SET meta = meta || '{\"owner_note\":\"written by a later job\"}'::jsonb
          WHERE tenant_id = $1 AND key = 'T0'",
    )
    .bind(seeded.tenant)
    .execute(&db.super_pool)
    .await
    .expect("add a later key");

    let second = seed_programme(&db.super_pool, Some("meta"))
        .await
        .expect("second seed");
    assert_eq!(
        second[0].1.updated, 0,
        "the seed does not rewrite its own rows"
    );
    assert_eq!(second[0].1.skipped, 76);

    let (plan, note): (Option<String>, Option<String>) = sqlx::query_as(
        "SELECT meta ->> 'plan', meta ->> 'owner_note'
           FROM project WHERE tenant_id = $1 AND key = 'T0'",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("read the merged meta");
    assert_eq!(plan.as_deref(), Some("docs/SPEC_V2.md#12"));
    assert_eq!(note.as_deref(), Some("written by a later job"));
}

/// @verify=RECLOSE.5.1
#[tokio::test]
async fn seed_programme_does_not_reopen_a_closed_project() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "status").await;

    seed_programme(&db.super_pool, Some("status"))
        .await
        .expect("seed");
    // S04's seed status is `active`; the live lifecycle closes it. A refresh must not rewrite
    // the closed row back to the seed's plan status. S05 would not discriminate: its seed status
    // is already `closed`, so closing it here would leave the old code's comparison equal.
    sqlx::query("UPDATE project SET status = 'closed' WHERE tenant_id = $1 AND key = 'S04'")
        .bind(seeded.tenant)
        .execute(&db.super_pool)
        .await
        .expect("close S04, as the closure gate would");

    let second = seed_programme(&db.super_pool, Some("status"))
        .await
        .expect("second seed");
    assert_eq!(
        second[0].1.updated, 0,
        "the seed rewrote a row it does not own"
    );
    let status: String =
        sqlx::query_scalar("SELECT status FROM project WHERE tenant_id = $1 AND key = 'S04'")
            .bind(seeded.tenant)
            .fetch_one(&db.super_pool)
            .await
            .expect("read the status");
    assert_eq!(status, "closed", "a refresh reopened a closed project");
}

#[tokio::test]
async fn seed_programme_refuses_an_unknown_tenant() {
    let db = support::TestDb::fresh().await;
    let error = seed_programme(&db.super_pool, Some("no-such-tenant"))
        .await
        .expect_err("an unknown slug is a typed refusal");
    assert!(error.to_string().contains("no tenant with slug"));
}

#[tokio::test]
async fn seed_programme_tx_is_idempotent_and_rolls_back_whole() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "progtx").await;
    let tenant = conveyor_domain::TenantId::from_uuid(seeded.tenant).expect("non-nil tenant");

    let mut tx = conveyor_store::begin_scoped(&db.super_pool, tenant)
        .await
        .expect("scoped tx");
    let first = seed_programme_tx(&mut tx, tenant).await.expect("first run");
    assert_eq!(first.created, 76, "the programme and its 75 projects");
    assert_eq!(first.skipped, 0);
    tx.commit().await.expect("commit");

    let mut tx = conveyor_store::begin_scoped(&db.super_pool, tenant)
        .await
        .expect("scoped tx");
    let second = seed_programme_tx(&mut tx, tenant)
        .await
        .expect("second run");
    assert_eq!(second.created, 0, "a second run creates nothing");
    assert_eq!(second.updated, 0, "a second run updates nothing");
    assert_eq!(second.skipped, 76);
    tx.commit().await.expect("commit");

    // A rollback publishes nothing: the caller owns the transaction.
    let other = support::seed_tenant(&db.super_pool, "progtx-rollback").await;
    let before: i64 = sqlx::query_scalar("SELECT count(*) FROM project WHERE tenant_id = $1")
        .bind(other.tenant)
        .fetch_one(&db.super_pool)
        .await
        .expect("count the tenant's fixture rows");
    let other_tenant = conveyor_domain::TenantId::from_uuid(other.tenant).expect("non-nil tenant");
    let mut tx = conveyor_store::begin_scoped(&db.super_pool, other_tenant)
        .await
        .expect("scoped tx");
    let pending = seed_programme_tx(&mut tx, other_tenant)
        .await
        .expect("pending run");
    assert_eq!(pending.created, 76);
    tx.rollback().await.expect("rollback");
    let after: i64 = sqlx::query_scalar("SELECT count(*) FROM project WHERE tenant_id = $1")
        .bind(other.tenant)
        .fetch_one(&db.super_pool)
        .await
        .expect("count projects after the rollback");
    assert_eq!(
        after, before,
        "a rolled-back seed adds no project row to the tenant"
    );
}

/// #782 P5: the bootstrap seed and the live rows agree, a live unit row never rewrites the
/// seed, and a re-seed leaves the unit alone. The snapshot's `delivery` section is the row
/// path; `seed/programme.json` stays the frozen bootstrap.
///
/// @verify=M2.8 — the M2 project is a live row with its definition fields (phase A, tranche 14,
/// the brief plan, this unit as its open issue) and no `development_projects` charter.
#[tokio::test]
async fn the_frozen_seed_matches_the_live_rows_and_a_unit_never_rewrites_it() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "parity").await;
    let first = seed_programme(&db.super_pool, Some("parity"))
        .await
        .expect("seed the programme");
    assert_eq!(first[0].1.created, 76);

    // #2104 M2 (playbook §4/§5): the M2 row is live with its definition fields, and a docs-only
    // project takes no development_projects charter.
    let (status, meta): (String, serde_json::Value) =
        sqlx::query_as("SELECT status, meta FROM project WHERE tenant_id = $1 AND key = 'M2'")
            .bind(seeded.tenant)
            .fetch_one(&db.super_pool)
            .await
            .expect("the M2 project row");
    // Owner direction 2026-12-10: merqi is deferred, so M2 is seeded paused.
    assert_eq!(status, "paused");
    assert_eq!(meta["adm_phase"], serde_json::json!("A"));
    assert_eq!(meta["tranche"], serde_json::json!(14));
    assert_eq!(
        meta["plan"],
        serde_json::json!("docs/plans/merqi/M0/briefs/M2-target-architecture.md")
    );
    assert_eq!(meta["issues"], serde_json::json!([2104]));
    assert_eq!(meta["track"], serde_json::json!("merqi"));
    let charters: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM development_project
          WHERE tenant_id = $1
            AND project_id = (SELECT id FROM project WHERE tenant_id = $1 AND key = 'M2')",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count M2 charters");
    assert_eq!(charters, 0, "a docs-only project takes no charter");

    let frozen: serde_json::Value =
        serde_json::from_str(include_str!("../../../seed/programme.json"))
            .expect("the frozen seed parses");
    let mut seed_keys: Vec<String> = frozen["projects"]
        .as_array()
        .expect("the seed's projects")
        .iter()
        .filter_map(|row| {
            row.get("key")
                .and_then(|key| key.as_str())
                .map(str::to_owned)
        })
        .collect();
    seed_keys.sort();
    let live_keys: Vec<String> = sqlx::query_scalar(
        "SELECT key FROM project
          WHERE tenant_id = $1 AND programme_id IS NOT NULL AND meta ? 'track'
          ORDER BY key",
    )
    .bind(seeded.tenant)
    .fetch_all(&db.super_pool)
    .await
    .expect("the live project keys");
    assert_eq!(
        live_keys, seed_keys,
        "the frozen seed and the live rows agree"
    );

    // A unit is a live row on its own table; chartering one must not edit the seed's project.
    sqlx::query("INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')")
        .bind(seeded.tenant)
        .bind(seeded.user)
        .execute(&db.super_pool)
        .await
        .expect("membership");
    let project: Uuid =
        sqlx::query_scalar("SELECT id FROM project WHERE tenant_id = $1 AND key = 'S00'")
            .bind(seeded.tenant)
            .fetch_one(&db.super_pool)
            .await
            .expect("the S00 project");
    let tenant = conveyor_domain::TenantId::from_uuid(seeded.tenant).expect("non-nil tenant");
    let mut conn = db.super_pool.acquire().await.expect("connection");
    let unit = conveyor_store::development::insert_tx(
        &mut conn,
        tenant,
        &conveyor_store::development::NewDevelopmentProject {
            project_id: project,
            repo: "nonagenticai/conveyor".to_owned(),
            lane: "issue/782-unit-record-site".to_owned(),
            issue_ref: Some("nonagenticai/conveyor#782".to_owned()),
            implementer_id: seeded.user,
            gate_set: serde_json::json!(["review", "merge", "deploy"]),
            instrument_ref: None,
            acceptance_command: "bash scripts/ci/gate.sh".to_owned(),
            created_by: Some(seeded.user),
        },
    )
    .await
    .expect("charter the unit");
    drop(conn);

    // The re-seed is a no-op and the live unit is untouched: the seed never rewrites the row.
    let second = seed_programme(&db.super_pool, Some("parity"))
        .await
        .expect("second seed");
    assert_eq!(second[0].1.created, 0, "a re-seed creates nothing");
    assert_eq!(second[0].1.updated, 0, "a re-seed updates nothing");
    let still: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM development_project WHERE tenant_id = $1 AND project_id = $2",
    )
    .bind(seeded.tenant)
    .bind(project)
    .fetch_optional(&db.super_pool)
    .await
    .expect("read the unit back");
    assert_eq!(still, Some(unit.id), "the live unit row is not the seed's");

    let after: Vec<String> = sqlx::query_scalar(
        "SELECT key FROM project
          WHERE tenant_id = $1 AND programme_id IS NOT NULL AND meta ? 'track'
          ORDER BY key",
    )
    .bind(seeded.tenant)
    .fetch_all(&db.super_pool)
    .await
    .expect("the live project keys after the unit");
    assert_eq!(
        after, seed_keys,
        "the unit did not rewrite the seed's projects"
    );
}

/// @verify=contentwp1.1r — the CONTENT project is registered in the frozen programme seed with
/// pinned counts, its metadata, no umbrella merqi row and the channel specifics left on their
/// owning rows.
#[tokio::test]
async fn content_project_registered() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "content").await;
    let first = seed_programme(&db.super_pool, Some("content"))
        .await
        .expect("seed the programme");
    assert_eq!(first[0].1.created, 76, "the programme and its 75 projects");

    let projects: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM project
          WHERE tenant_id = $1 AND programme_id IS NOT NULL AND meta ? 'track'",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count the seeded projects");
    assert_eq!(projects, 75, "the register carries the pinned 75 projects");

    let (name, programme_stage, status, repo_url, meta): (
        String,
        String,
        String,
        String,
        serde_json::Value,
    ) = sqlx::query_as(
        "SELECT name, programme_stage, status, repo_url, meta
           FROM project WHERE tenant_id = $1 AND key = 'CONTENT'",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("the CONTENT project row");
    assert_eq!(name, "Content production");
    assert_eq!(programme_stage, "delivery");
    assert_eq!(status, "active");
    assert_eq!(repo_url, "https://github.com/nonagenticai/conveyor");
    assert_eq!(
        meta["plan"],
        serde_json::json!("docs/plans/content-production.md")
    );
    assert_eq!(meta["track"], serde_json::json!("content"));
    assert_eq!(meta["tranche"], serde_json::json!(15));
    assert_eq!(meta["adm_phase"], serde_json::json!("A"));
    assert_eq!(meta["measured_status"], serde_json::json!("proposed"));
    assert_eq!(meta["plan_status"], serde_json::json!("planned"));
    assert!(
        meta["depends_on"].as_array().is_some(),
        "the CONTENT row declares meta.depends_on: {meta}"
    );
    assert_eq!(meta["issues"], serde_json::json!([2941]));
    let outputs: Vec<&str> = meta["expected_outputs"]
        .as_array()
        .expect("the CONTENT row declares expected_outputs")
        .iter()
        .filter_map(|value| value.as_str())
        .collect();
    for wanted in [
        "project-brief",
        "inception-analysis",
        "architecture-design",
        "user-stories",
        "acceptance-criteria",
        "definition-of-ready",
        "definition-of-done",
    ] {
        assert!(
            outputs.contains(&wanted),
            "the CONTENT row declares {wanted}: {outputs:?}"
        );
    }
    assert!(
        meta["gate"]
            .as_str()
            .is_some_and(|gate| !gate.trim().is_empty()),
        "the CONTENT row declares a gate: {meta}"
    );

    let umbrella: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM project
          WHERE tenant_id = $1 AND upper(key) LIKE 'MERQI%'",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count umbrella merqi rows");
    assert_eq!(umbrella, 0, "no umbrella merqi project row exists");

    for (key, track, plan) in [
        ("W1", "web", "docs/plans/web-presence.md"),
        ("BLOG-PROGRAMME", "programme", "docs/plans/blog/00-INDEX.md"),
        (
            "M5A",
            "merqi",
            "docs/plans/merqi/M0/briefs/M5A-content-creation.md",
        ),
        (
            "M5T",
            "merqi",
            "docs/plans/merqi/M0/briefs/M5T-content-tool-estate.md",
        ),
        (
            "M5V",
            "merqi",
            "docs/plans/merqi/M0/briefs/M5V-video-editing-studio.md",
        ),
        (
            "M4",
            "merqi",
            "docs/plans/merqi/M0/briefs/M4-marketing-capability.md",
        ),
        ("M8", "merqi", "docs/plans/merqi/M8/strategy-capability.md"),
    ] {
        let row: (String, String) = sqlx::query_as(
            "SELECT meta ->> 'track', meta ->> 'plan'
               FROM project WHERE tenant_id = $1 AND key = $2",
        )
        .bind(seeded.tenant)
        .bind(key)
        .fetch_one(&db.super_pool)
        .await
        .expect("the channel-specific project row");
        assert_eq!(row.0, track, "{key} keeps track {track}");
        assert_eq!(row.1, plan, "{key} keeps plan {plan}");
    }
}

/// The seed binds `project.tranche_id` and keeps the active `project_tranche_membership` rows
/// the stream × tranche matrix reads consistent with it, idempotently.
#[tokio::test]
async fn seed_programme_maintains_active_tranche_memberships() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "memberships").await;

    seed_programme(&db.super_pool, Some("memberships"))
        .await
        .expect("seed");

    let bound: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM project WHERE tenant_id = $1 AND tranche_id IS NOT NULL",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count tranche-bound projects");
    assert_eq!(bound, 75, "every seeded project binds its meta.tranche");

    let active: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM project_tranche_membership
          WHERE tenant_id = $1 AND effective_to IS NULL",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count active tranche memberships");
    assert_eq!(active, bound, "one active membership per bound project");

    let mismatched: i64 = sqlx::query_scalar(
        "SELECT count(*)
           FROM project p
           JOIN project_tranche_membership m
             ON m.tenant_id = p.tenant_id AND m.project_id = p.id
          WHERE p.tenant_id = $1 AND m.effective_to IS NULL
            AND m.tranche_id <> p.tranche_id",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count mismatched memberships");
    assert_eq!(mismatched, 0, "every active membership matches tranche_id");

    let first_total: i64 =
        sqlx::query_scalar("SELECT count(*) FROM project_tranche_membership WHERE tenant_id = $1")
            .bind(seeded.tenant)
            .fetch_one(&db.super_pool)
            .await
            .expect("count membership history");
    assert_eq!(first_total, bound, "a fresh seed writes no history row");

    // A second seed adds no membership row and no history row.
    seed_programme(&db.super_pool, Some("memberships"))
        .await
        .expect("re-seed");
    let second_total: i64 =
        sqlx::query_scalar("SELECT count(*) FROM project_tranche_membership WHERE tenant_id = $1")
            .bind(seeded.tenant)
            .fetch_one(&db.super_pool)
            .await
            .expect("count membership history after re-seed");
    assert_eq!(second_total, first_total, "a repeated seed is a no-op");

    // A stale active membership is closed with history and the matching one opened; the
    // insert-select repairs both states without touching the project's tranche column.
    let project: Uuid =
        sqlx::query_scalar("SELECT id FROM project WHERE tenant_id = $1 AND key = 'T1'")
            .bind(seeded.tenant)
            .fetch_one(&db.super_pool)
            .await
            .expect("the seeded T1 project");
    let expected_tranche: Uuid =
        sqlx::query_scalar("SELECT tranche_id FROM project WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant)
            .bind(project)
            .fetch_one(&db.super_pool)
            .await
            .expect("T1's tranche");
    let wrong_tranche: Uuid = sqlx::query_scalar(
        "SELECT id FROM programme_tranche
          WHERE tenant_id = $1 AND id <> $2
          ORDER BY number DESC LIMIT 1",
    )
    .bind(seeded.tenant)
    .bind(expected_tranche)
    .fetch_one(&db.super_pool)
    .await
    .expect("another tranche of the programme");
    sqlx::query("DELETE FROM project_tranche_membership WHERE tenant_id = $1 AND project_id = $2")
        .bind(seeded.tenant)
        .bind(project)
        .execute(&db.super_pool)
        .await
        .expect("delete T1's membership");
    sqlx::query(
        "INSERT INTO project_tranche_membership (tenant_id, project_id, tranche_id)
         VALUES ($1, $2, $3)",
    )
    .bind(seeded.tenant)
    .bind(project)
    .bind(wrong_tranche)
    .execute(&db.super_pool)
    .await
    .expect("insert a stale active membership");

    seed_programme(&db.super_pool, Some("memberships"))
        .await
        .expect("repair seed");

    let repaired: Option<Uuid> = sqlx::query_scalar(
        "SELECT tranche_id FROM project_tranche_membership
          WHERE tenant_id = $1 AND project_id = $2 AND effective_to IS NULL",
    )
    .bind(seeded.tenant)
    .bind(project)
    .fetch_optional(&db.super_pool)
    .await
    .expect("T1's repaired active membership");
    assert_eq!(repaired, Some(expected_tranche));
    let history: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM project_tranche_membership
          WHERE tenant_id = $1 AND project_id = $2 AND effective_to IS NOT NULL",
    )
    .bind(seeded.tenant)
    .bind(project)
    .fetch_one(&db.super_pool)
    .await
    .expect("T1's closed history row");
    assert_eq!(
        history, 1,
        "the stale active membership is closed, not deleted"
    );
    let active_after: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM project_tranche_membership
          WHERE tenant_id = $1 AND effective_to IS NULL",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count active memberships after repair");
    assert_eq!(active_after, bound);
}
