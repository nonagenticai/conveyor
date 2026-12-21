// @verify=UNBLOCK.2
//! The content-procedure seed (`seed/content-produce-procedures.json`) is installed into a fresh
//! tenant as published SOPs and matching published processes, so a workflow procedure node can
//! resolve a seeded procedure key and start its process.

#[path = "support/mod.rs"]
mod support;

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use conveyor_domain::TenantId;
use conveyor_store::process_seed::SeedCounts;
use conveyor_store::{begin_scoped, procedure, process, seed};
use serde_json::Value;

fn content_document() -> Value {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../seed/content-produce-procedures.json");
    let raw = fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    serde_json::from_str(&raw).unwrap_or_else(|error| panic!("parse {}: {error}", path.display()))
}

fn row_keys(document: &Value) -> Vec<(String, usize)> {
    let mut rows = Vec::new();
    for section in ["stages", "procedures"] {
        for row in document[section]
            .as_array()
            .unwrap_or_else(|| panic!("{section} is an array"))
        {
            let key = row["key"].as_str().expect("a row key").to_owned();
            let count = row["steps"].as_array().expect("row steps").len();
            if !rows.iter().any(|(existing, _)| existing == &key) {
                rows.push((key, count));
            }
        }
    }
    rows
}

// @verify=UNBLOCK.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn demo_procedures_seed_sop_and_process_rows() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "content-procedures").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("non-nil tenant");

    let first = seed::install_tenant_catalogue(&db.runtime, tenant)
        .await
        .expect("the tenant catalogue installs the content procedures");
    assert!(
        first.sops > 0 && first.processes > 0,
        "the install created seeded SOPs and processes: {first:?}"
    );

    let document = content_document();
    let rows = row_keys(&document);
    assert!(
        rows.iter()
            .any(|(key, _)| key.as_str() == "merqi.demo_video.script_doctor"),
        "the demo procedure bindings are in the seed"
    );

    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope the content-procedure check");
    let published_ids = procedure::published_ids_tx(&mut tx, tenant)
        .await
        .expect("read published SOP ids");

    for (key, step_count) in &rows {
        let sop = procedure::published_by_key_tx(&mut tx, tenant, key)
            .await
            .unwrap_or_else(|error| panic!("resolve SOP {key}: {error}"));
        let sop = sop.unwrap_or_else(|| panic!("{key}: no published SOP in a fresh tenant"));
        assert_eq!(sop.status, "published", "{key}: SOP status");
        assert_eq!(sop.key, key.as_str(), "{key}: SOP key");

        let published = process::published_by_key_tx(&mut tx, tenant, key)
            .await
            .unwrap_or_else(|error| panic!("resolve process {key}: {error}"));
        let published =
            published.unwrap_or_else(|| panic!("{key}: no published process in a fresh tenant"));
        assert_eq!(published.status, "published", "{key}: process status");
        assert_eq!(published.key, key.as_str(), "{key}: process key");

        let steps = process::list_steps_tx(&mut tx, tenant, published.id)
            .await
            .unwrap_or_else(|error| panic!("list steps for {key}: {error}"));
        assert_eq!(
            steps.len(),
            *step_count,
            "{key}: the published process carries every seeded step"
        );
        assert_eq!(
            steps[0].procedure_id,
            Some(sop.id),
            "{key}: the first step binds the SOP carrying the procedure key"
        );
        for step in &steps {
            let procedure_id = step
                .procedure_id
                .unwrap_or_else(|| panic!("{key} step {} has no SOP", step.position));
            assert!(
                published_ids.contains(&procedure_id),
                "{key} step {} binds a published SOP",
                step.position
            );
        }
    }

    // The demo-film chain's procedure keys all resolve as published SOP and process rows.
    for key in [
        "merqi.demo_video.script_doctor",
        "merqi.demo_video.claim_finish",
        "merqi.demo_video.retention_plan",
        "merqi.demo_video.reconcile_timeline",
        "merqi.demo_video.demo_video_footage_direction",
        "merqi.showcase.demo_video_sound_director",
        "merqi.promo.promo_visual_director",
        "merqi.demo_package.assemble",
    ] {
        assert!(
            procedure::published_by_key_tx(&mut tx, tenant, key)
                .await
                .expect("resolve demo SOP")
                .is_some(),
            "{key}: demo SOP resolves"
        );
        assert!(
            process::published_by_key_tx(&mut tx, tenant, key)
                .await
                .expect("resolve demo process")
                .is_some(),
            "{key}: demo process resolves"
        );
    }
    tx.commit().await.expect("commit the check");

    // No content key has a draft or a version 2: the seed is additive and idempotent.
    let duplicates: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM (
           SELECT key FROM procedure WHERE tenant_id = $1 GROUP BY key HAVING count(*) > 1
         ) duplicate",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count duplicate SOP keys");
    assert_eq!(duplicates, 0, "no content SOP key has a second version");
    let draft_processes: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM process WHERE tenant_id = $1 AND status <> 'published'",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count non-published processes");
    assert_eq!(draft_processes, 0, "no content process is left in draft");

    let again = seed::install_tenant_catalogue(&db.runtime, tenant)
        .await
        .expect("a second catalogue install converges");
    assert_eq!(
        again,
        SeedCounts::default(),
        "the second install creates nothing: {again:?}"
    );

    // And an explicit content-only apply is also a no-op on the converged tenant.
    let content_again = conveyor_store::process_seed::apply_content_procedures(&db.runtime, tenant)
        .await
        .expect("a second content-only apply converges");
    assert_eq!(
        content_again,
        SeedCounts::default(),
        "the content seed is idempotent: {content_again:?}"
    );

    // Every seeded row key still resolves after the second install.
    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope after the second install");
    let present: BTreeSet<String> =
        sqlx::query_scalar("SELECT key FROM process WHERE tenant_id = $1 AND status = 'published'")
            .bind(seeded.tenant)
            .fetch_all(&mut *tx)
            .await
            .expect("published process keys")
            .into_iter()
            .collect();
    for (key, _) in &rows {
        assert!(
            present.contains(key),
            "{key}: still published after a second install"
        );
    }
    tx.commit().await.expect("commit after the second install");
}
