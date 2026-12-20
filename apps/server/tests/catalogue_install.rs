//! S13 / audit W6 — one command installs a tenant that can actually run.
//!
//! `migrate --process-catalogue --tenant <slug>` is the production install. Before 2026-11-10 it
//! installed processes, SOPs, agents and maps but NOT the vocabulary they name: a gate step's
//! `human_approval` was "not a gate in this tenant's catalogue", a card-type process's type was
//! absent, and a map's project type did not exist. The install now runs the catalogue vocabulary
//! first, and this test is the proof that the sequence works from a fresh database — through the
//! SAME functions the CLI calls, with no test-only SQL.
//!
//! `crates/actions/tests/process_catalogue.rs` proves the installed catalogue then RUNS end to end.

#[path = "common/mod.rs"]
mod common;

use uuid::Uuid;

/// @verify=SEEDCLEAN.5.1 — the README records the remaining embedded catalogue and the
/// production `--process-catalogue` install path still works on a fresh database.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn one_command_installs_a_runnable_tenant_from_a_fresh_database() {
    let db = common::TestDb::fresh().await;
    // The dev tenants, exactly as `migrate --dev-seed` creates them: the CLI runs this on
    // `DATABASE_MIGRATE_URL`, so the owner pool is the faithful one (the runtime role has no
    // grants on the seed's tables).
    conveyor_store::seed::dev(&db.owner)
        .await
        .expect("dev tenants");

    let counts = conveyor_server::seed::seed_process_catalogue(&db.owner, Some("dev-a"))
        .await
        .expect("the production install command");
    let dev_a = counts
        .into_iter()
        .find(|(slug, _)| slug == "dev-a")
        .map(|(_, counts)| counts)
        .expect("dev-a was installed");
    // Invariants, not frozen seed counts (#2970): the install created positive rows, the
    // reported counts match the database rows, and no published process or agent step is orphaned.
    assert!(
        dev_a.processes > 0,
        "the install creates processes: {dev_a:?}"
    );
    assert!(dev_a.maps > 0, "the install creates maps: {dev_a:?}");
    assert!(dev_a.agents > 0, "the install creates agents: {dev_a:?}");
    assert!(dev_a.sops > 0, "the install creates SOPs: {dev_a:?}");

    let tenant: Uuid = sqlx::query_scalar("SELECT id FROM tenant WHERE slug = 'dev-a'")
        .fetch_one(&db.super_pool)
        .await
        .expect("the tenant");

    let (db_processes, db_agents, db_sops, db_maps): (i64, i64, i64, i64) = sqlx::query_as(
        "SELECT
           (SELECT count(*) FROM process WHERE tenant_id = $1),
           (SELECT count(*) FROM capability_agent
             WHERE tenant_id = $1 AND role = 'process_agent'),
           (SELECT count(*) FROM procedure WHERE tenant_id = $1),
           (SELECT count(*) FROM process_map WHERE tenant_id = $1)",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("database row counts");
    assert_eq!(
        db_processes as usize, dev_a.processes,
        "process count matches rows"
    );
    assert_eq!(db_agents as usize, dev_a.agents, "agent count matches rows");
    assert_eq!(db_sops as usize, dev_a.sops, "SOP count matches rows");
    assert_eq!(db_maps as usize, dev_a.maps, "map count matches rows");

    let orphan_published: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM process p
          WHERE p.tenant_id = $1 AND p.status = 'published'
            AND NOT EXISTS (
                SELECT 1 FROM process_step s
                 WHERE s.process_id = p.id AND s.tenant_id = p.tenant_id)",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("orphan published processes");
    assert_eq!(orphan_published, 0, "every published process has steps");

    let unresolved_steps: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM process_step s
          WHERE s.tenant_id = $1 AND s.kind = 'agent'
            AND (
                s.process_agent_id IS NULL
                OR s.capability_id IS NULL
                OR s.procedure_id IS NULL
                OR NOT EXISTS (
                    SELECT 1 FROM capability_agent a
                     WHERE a.id = s.process_agent_id AND a.tenant_id = s.tenant_id
                       AND a.status = 'active')
                OR NOT EXISTS (
                    SELECT 1 FROM procedure pr
                     WHERE pr.id = s.procedure_id AND pr.tenant_id = s.tenant_id
                       AND pr.status = 'published')
            )",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("unresolved agent steps");
    assert_eq!(unresolved_steps, 0, "every agent step resolves");

    let unserved_agents: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM capability_agent a
          WHERE a.tenant_id = $1
            AND NOT EXISTS (
                SELECT 1 FROM unnest($2::text[]) alias WHERE alias = a.model_ref)",
    )
    .bind(tenant)
    .bind(conveyor_store::test_tenant::served_aliases().expect("served aliases"))
    .fetch_one(&db.super_pool)
    .await
    .expect("unserved agents");
    assert_eq!(
        unserved_agents, 0,
        "every installed agent names a served alias"
    );

    // The vocabulary a process NAMES is present: the gate code, the card types, the capability.
    let gates: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM catalogue_entry
          WHERE tenant_id = $1 AND kind = 'gate' AND code = 'human_approval'",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("the gate code");
    assert_eq!(gates, 1, "a seeded gate step must resolve");

    let card_types: i64 = sqlx::query_scalar("SELECT count(*) FROM card_type WHERE tenant_id = $1")
        .bind(tenant)
        .fetch_one(&db.super_pool)
        .await
        .expect("the card types");
    assert!(card_types >= 70, "the catalogue's card types: {card_types}");
    let dangling_card_types: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM process p
          WHERE p.tenant_id = $1 AND p.card_type_id IS NOT NULL
            AND NOT EXISTS (
                SELECT 1 FROM card_type c
                 WHERE c.id = p.card_type_id AND c.tenant_id = p.tenant_id)",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("dangling card type processes");
    assert_eq!(dangling_card_types, 0, "every process card type resolves");
    let card_type_processes: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM process p
           JOIN card_type c ON c.id = p.card_type_id AND c.tenant_id = p.tenant_id
          WHERE p.tenant_id = $1",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("card type processes");
    assert!(
        card_type_processes > 0,
        "the catalogue binds card-type processes"
    );

    let kata: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM capability WHERE tenant_id = $1 AND code = 'kata'",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("the kata capability");
    assert_eq!(kata, 1, "kata.open must resolve its capability");

    // A gate process and a call process are published, with the steps that make them what they
    // are — the two step kinds the seed could not express before 2026-11-10.
    let (status, steps): (String, i64) = sqlx::query_as(
        "SELECT p.status, count(s.id) FROM process p
           JOIN process_step s ON s.process_id = p.id AND s.tenant_id = p.tenant_id
          WHERE p.tenant_id = $1 AND p.key = 'ask_fr'
          GROUP BY p.status",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("the ask_fr process");
    assert_eq!(status, "published");
    assert_eq!(steps, 2, "an agent step and the human gate");

    let gate_step: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM process_step s JOIN process p ON p.id = s.process_id
          WHERE p.tenant_id = $1 AND p.key = 'ask_fr' AND s.kind = 'gate'
            AND s.gate_kind = 'human_approval'",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("the ask_fr gate step");
    assert_eq!(gate_step, 1);

    let call_step: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM process_step s JOIN process p ON p.id = s.process_id
          WHERE p.tenant_id = $1 AND p.key = 'cap.kanban_coach.handle_error'
            AND s.kind = 'call' AND s.child_process_key = 'kata.open'",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("the coach's kata call");
    assert_eq!(call_step, 1);

    // The process a project starts is published with a live executor and a published SOP: the
    // three facts `process_runs.start` would otherwise refuse on.
    let (agent_live, sop_published): (i64, i64) = sqlx::query_as(
        "SELECT
           (SELECT count(*) FROM capability_agent a
              JOIN process_step s ON s.process_agent_id = a.id
              JOIN process p ON p.id = s.process_id
             WHERE p.tenant_id = $1 AND p.key = 'bug_analysis.READY'
               AND a.status = 'active' AND a.role = 'process_agent'),
           (SELECT count(*) FROM procedure pr
             WHERE pr.tenant_id = $1 AND pr.status = 'published')",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("the start process's readiness facts");
    assert!(agent_live >= 1, "bug_analysis.READY binds a live agent");
    assert!(
        sop_published >= 350,
        "the published SOP catalogue is installed: {sop_published}"
    );
    let unsupported_processes: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM process p
          WHERE p.tenant_id = $1 AND p.status = 'published'
            AND NOT EXISTS (
                SELECT 1 FROM process_step s
                  JOIN procedure pr ON pr.id = s.procedure_id
                 WHERE s.process_id = p.id AND s.tenant_id = p.tenant_id
                   AND pr.tenant_id = p.tenant_id AND pr.status = 'published')",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("published processes without a published SOP");
    assert_eq!(
        unsupported_processes, 0,
        "every published process binds a published SOP"
    );

    // Idempotent: a second install creates nothing.
    let again = conveyor_server::seed::seed_process_catalogue(&db.owner, Some("dev-a"))
        .await
        .expect("a second install");
    let again = again
        .into_iter()
        .find(|(slug, _)| slug == "dev-a")
        .map(|(_, counts)| counts)
        .expect("dev-a again");
    assert_eq!(again.processes, 0, "a re-run creates no process: {again:?}");
    assert_eq!(again.maps, 0, "a re-run creates no map: {again:?}");

    // The DB-registered test tenant is ordinary rows from a runtime fixture; its invariants
    // hold independently of the embedded catalogue's counts.
    let fixture = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/conveyor-test.json");
    let test_tenant = conveyor_store::test_tenant::register_test_tenant(&db.owner, &fixture)
        .await
        .expect("the conveyor-test fixture registers");
    assert!(test_tenant.created > 0);
    let served = conveyor_store::test_tenant::served_aliases().expect("served aliases");
    let test_unserved: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM capability_agent a
          WHERE a.tenant_id = $1
            AND NOT EXISTS (
                SELECT 1 FROM unnest($2::text[]) alias WHERE alias = a.model_ref)",
    )
    .bind(test_tenant.tenant_id)
    .bind(served)
    .fetch_one(&db.super_pool)
    .await
    .expect("test tenant agents");
    assert_eq!(test_unserved, 0, "test tenant agents name served aliases");
    let test_unresolved: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM process_step s
          WHERE s.tenant_id = $1 AND s.kind = 'agent'
            AND (s.process_agent_id IS NULL OR s.procedure_id IS NULL OR s.capability_id IS NULL
                 OR NOT EXISTS (SELECT 1 FROM procedure pr
                                 WHERE pr.id = s.procedure_id AND pr.status = 'published'))",
    )
    .bind(test_tenant.tenant_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("test tenant steps");
    assert_eq!(test_unresolved, 0, "test tenant process steps resolve");
}
