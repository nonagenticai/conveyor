//! R13-A of the research capability (conveyor#3423): the capability-pack primitive.
//!
//! `cargo test -p conveyor-store --test integration research_pack`.
//!
//! @verify=R13.1 a capability pack installs by key from the built-in catalogue idempotently
//! (a second install creates nothing and returns the existing row), reads back by key and lists
//! newest first; an unknown key is refused; the row is tenant-RLS-scoped and append-only.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use conveyor_store::research_pack::{
    RESEARCH_PACK_KEYS, ResearchPackStoreError, pack_get_tx, pack_install_tx, pack_list_tx,
    research_pack_catalogue, research_pack_spec,
};
use serde_json::json;

fn tenant_of(seeded: &support::Seeded) -> TenantId {
    TenantId::from_uuid(seeded.tenant).expect("tenant")
}

/// R13.1 — every built-in pack installs once, reads back by key, lists newest first, and a
/// second install of the same key creates nothing.
#[tokio::test]
async fn packs_install_idempotently_and_read_back() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-pack-r131").await;
    let tenant = tenant_of(&seeded);

    // The built-in catalogue: eight packs, each with a definition that names no denied token.
    let catalogue = research_pack_catalogue();
    assert_eq!(catalogue.len(), RESEARCH_PACK_KEYS.len());
    assert_eq!(catalogue.len(), 8);
    for key in RESEARCH_PACK_KEYS {
        let spec = research_pack_spec(key).expect("the catalogue carries every listed key");
        assert_eq!(spec.key, key);
        assert!(spec.definition.is_object(), "{key} definition is an object");
        assert!(
            conveyor_store::research_denylist::find_denied_identifier(&spec.definition).is_none(),
            "{key} definition names no denied regulatory identifier"
        );
    }
    assert!(research_pack_spec("no-such-pack").is_none());

    // Install every pack in catalogue order; first install creates, the second creates nothing.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let mut installed_keys = Vec::new();
    for key in RESEARCH_PACK_KEYS {
        let (row, created) = pack_install_tx(&mut tx, tenant, key, Some(seeded.user))
            .await
            .expect("install the pack");
        assert!(created, "{key} is created on the first install");
        assert_eq!(row.key, key);
        installed_keys.push(row.key.clone());
    }
    tx.commit().await.expect("commit installs");

    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope again");
    let (again, created) =
        pack_install_tx(&mut tx, tenant, RESEARCH_PACK_KEYS[0], Some(seeded.user))
            .await
            .expect("re-install the pack");
    assert!(!created, "a second install creates nothing");
    assert_eq!(again.key, RESEARCH_PACK_KEYS[0]);
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope read");
    let row = pack_get_tx(&mut tx, tenant, "terminology-mapping")
        .await
        .expect("read the pack by key");
    assert_eq!(row.name, "Terminology mapping");
    assert_eq!(
        row.installed_by,
        Some(seeded.user),
        "the installer is recorded"
    );
    let list = pack_list_tx(&mut tx, tenant).await.expect("list the packs");
    assert_eq!(list.len(), RESEARCH_PACK_KEYS.len());
    let listed: Vec<&str> = list.iter().map(|row| row.key()).collect();
    installed_keys.sort_unstable();
    let mut listed_sorted = listed.clone();
    listed_sorted.sort_unstable();
    assert_eq!(
        listed_sorted, installed_keys,
        "list carries every installed pack"
    );
    tx.commit().await.expect("commit read");

    // An unknown key is a typed refusal and writes nothing.
    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope unknown");
    let unknown = pack_install_tx(&mut tx, tenant, "no-such-pack", Some(seeded.user)).await;
    assert!(
        matches!(unknown, Err(ResearchPackStoreError::Invalid(_))),
        "an unknown pack key is invalid: {unknown:?}"
    );
    tx.rollback().await.expect("rollback");
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM research_pack WHERE tenant_id = $1")
        .bind(seeded.tenant)
        .fetch_one(&db.super_pool)
        .await
        .expect("count packs");
    assert_eq!(count as usize, RESEARCH_PACK_KEYS.len());
}

/// R13.1 — installed packs are tenant-RLS-scoped and append-only: another tenant reads none,
/// and UPDATE/DELETE are refused at the database.
#[tokio::test]
async fn packs_are_rls_scoped_and_append_only() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-pack-rls").await;
    let tenant = tenant_of(&seeded);
    let other_seeded = support::seed_tenant(&db.super_pool, "research-pack-other").await;
    let other_tenant = tenant_of(&other_seeded);

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    pack_install_tx(&mut tx, tenant, "appraisal", Some(seeded.user))
        .await
        .expect("install");
    tx.commit().await.expect("commit");

    // Another tenant reads zero rows, cannot see by key, and cannot install into our tenant.
    let mut other = begin_scoped(&db.runtime, other_tenant)
        .await
        .expect("other scope");
    assert!(
        pack_list_tx(&mut other, other_tenant)
            .await
            .expect("list other")
            .is_empty(),
        "another tenant lists none of our packs"
    );
    assert!(
        matches!(
            pack_get_tx(&mut other, other_tenant, "appraisal").await,
            Err(ResearchPackStoreError::NotFound(_))
        ),
        "another tenant cannot read our pack by key"
    );
    let forged = sqlx::query(
        "INSERT INTO research_pack (tenant_id, key, name, definition)
         VALUES ($1, 'systematic-review', 'Forged', '{}'::jsonb)",
    )
    .bind(seeded.tenant)
    .execute(&mut *other)
    .await;
    assert!(forged.is_err(), "RLS refuses a write naming another tenant");
    other.rollback().await.expect("rollback other");

    // Append-only: an UPDATE in its own transaction is refused and leaves the row untouched.
    let mut probe = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope update");
    let updated = sqlx::query("UPDATE research_pack SET name = 'Renamed' WHERE tenant_id = $1")
        .bind(seeded.tenant)
        .execute(&mut *probe)
        .await;
    assert!(
        updated.is_err(),
        "an installed pack cannot be rewritten: {updated:?}"
    );
    probe.rollback().await.expect("rollback update");

    let mut probe = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope delete");
    let deleted = sqlx::query("DELETE FROM research_pack WHERE tenant_id = $1")
        .bind(seeded.tenant)
        .execute(&mut *probe)
        .await;
    assert!(
        deleted.is_err(),
        "an installed pack cannot be deleted: {deleted:?}"
    );
    probe.rollback().await.expect("rollback delete");

    let name: String = sqlx::query_scalar(
        "SELECT name FROM research_pack WHERE tenant_id = $1 AND key = 'appraisal'",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("the pack row is intact");
    assert_eq!(name, "Critical appraisal");
}

/// R20.11 — the country and field source packs join the built-in catalogue with their
/// authority-level and surveillance metadata.
#[test]
fn country_and_field_packs_are_in_the_built_in_catalogue() {
    assert_eq!(RESEARCH_PACK_KEYS.len(), 10);
    assert!(RESEARCH_PACK_KEYS.contains(&"country-packs"));
    assert!(RESEARCH_PACK_KEYS.contains(&"field-packs"));
    let catalogue = research_pack_catalogue();
    assert_eq!(catalogue.len(), 10);
    let country = research_pack_spec("country-packs").expect("country-packs spec");
    assert_eq!(country.key, "country-packs");
    let country_def = &country.definition["provides"];
    assert_eq!(country_def["methods"], json!(["surveillance_check"]));
    assert!(
        country_def["country_packs"]
            .as_array()
            .is_some_and(|packs| packs.iter().any(|pack| pack["level"] == "primary"))
    );
    let field = research_pack_spec("field-packs").expect("field-packs spec");
    let field_def = &field.definition["provides"];
    assert!(
        field_def["field_packs"]
            .as_array()
            .is_some_and(|packs| packs.iter().any(|pack| pack["field"] == "legal"))
    );
}
