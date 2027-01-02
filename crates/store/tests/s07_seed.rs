//! S07 seed: the checked-in catalogue export reaches the database through the one importer.
//!
//! The export (`seed/catalogue.json`) is a one-time read-only read of RM, so the assertions
//! are about what it must contain, not about a shape this workspace invented: `project_type`
//! rows carry the move matrix and the card types it is keyed by, `phase` rows exist, and the
//! import is idempotent — a second run rewrites nothing and reports every row as skipped.
//!
//! `cargo test -p conveyor-store --test s07_seed -- --nocapture`.

use crate::support;

use conveyor_store::seed::{SeedError, capability_export, catalogue_export, seed_catalogue};
use uuid::Uuid;

/// First run creates, second run skips exactly those rows; nothing is ever rewritten twice.
///
/// @verify=CRMVOCAB.3 — the export counts include the CRM vocabulary and the second run skips it.
#[tokio::test]
async fn the_catalogue_seed_imports_every_exported_row_and_is_idempotent() {
    let db = support::TestDb::fresh().await;
    // The real dev seed, not a fixture: `dev-a` is the tenant `migrate --dev-seed` leaves.
    conveyor_store::seed::dev(&db.owner)
        .await
        .expect("seed the dev tenants");

    let export = catalogue_export().expect("the embedded export parses");
    let capabilities = capability_export().expect("the embedded capability seed parses");
    // T9 (#81) adds one hand-authored `project_type` row: `architecture`, whose ADM phase
    // nodes are `wbs_node` rows, not catalogue phases (so it declares none and derives no map).
    // v1-p52-1 (#526) adds the six SPEC 5.2 project types the seed lacked — delivery,
    // improvement, development, operations, setup and media: 40 -> 46.
    // T4 (#75) adds the `coach` card type: 74 -> 75. T11 (#84) adds `incident`: 75 -> 76.
    // S18 P3a (#12) adds `benchmark`: 76 -> 77. T19 (#606) adds `meeting` and
    // `meeting_action`: 77 -> 79. T13 (#778) adds `tool_request`: 79 -> 80.
    // v1-p57-1 (#958) adds `procedure_intake`, the card an SOP intake opens: 80 -> 81.
    // #1329 adds the `bpmn_gateway` gate a converted BPMN gateway names: 46 -> 47.
    // B01 (#1713) adds the `blog_programme` and `blog_article` project types: 47 -> 49, and
    // the `blog_article` card type: 81 -> 82. #1749 (M5V) adds the `video_project` card type:
    // 82 -> 83. #2052 adds the CRM vocabulary: the `crm_company`, `crm_contact` and `crm_lead`
    // card types (83 -> 86) and the `crm` project type (49 -> 50).
    // #2105 adds the 17 content project types: the 16 blueprint codes plus `showcase` (50 -> 67).
    // #3050 adds `code_duplication_analysis`, the dedicated duplication card type: 86 -> 87.
    // #2945 (CONTENT WP5) adds `content_publication`, the checked content publication card: 87 -> 88.
    // R1 of the research capability (conveyor#3423) adds the `research` project type: 67 -> 68.
    // R12 of the research capability (conveyor#3423) adds its eight phase card types: 88 -> 95, and
    // R1's entry plus CONTENT WP5's type are carried in the merged export: 96 card types, 68 entries.
    // The C1 delivery fixes add the `delivery` card type (the SPEC_V2 §5.8 work-package marker the
    // board already keys on, and the card type the `development` project type's matrix carries):
    // 96 -> 97.
    assert_eq!(export.entries.len(), 68, "the export's catalogue entries");
    assert_eq!(export.card_types.len(), 97, "the export's card types");
    // #1612 adds `improvement` and `operations`, the two capability codes the live role
    // definitions name: 18 -> 20.
    assert_eq!(
        capabilities.capabilities.len(),
        20,
        "the 18 catalogue capability rows plus the 2 organisation extensions added by #1612"
    );
    let exported = (export.entries.len()
        + export.card_types.len()
        + capabilities.capabilities.len()
        + capabilities.relations.len()) as u64;

    let first = seed_catalogue(&db.runtime, Some("dev-a"))
        .await
        .expect("the first run imports the catalogue");
    assert_eq!(first.len(), 1, "one slug named, one tenant seeded");
    let (slug, first_counts) = first.first().expect("one tenant");
    assert_eq!(slug, "dev-a");
    println!("first run: {} {first_counts:?}", slug);
    assert!(
        first_counts.created > 0,
        "the export creates rows: {first_counts:?}"
    );
    assert_eq!(
        first_counts.created + first_counts.updated + first_counts.skipped,
        exported,
        "every exported card type and entry is accounted for exactly once"
    );

    let second = seed_catalogue(&db.runtime, Some("dev-a"))
        .await
        .expect("the second run is a no-op");
    let (slug, second_counts) = second.first().expect("one tenant");
    assert_eq!(slug, "dev-a");
    println!("second run: {} {second_counts:?}", slug);
    assert_eq!(second_counts.created, 0, "nothing is created twice");
    assert_eq!(second_counts.updated, 0, "nothing is rewritten");
    // Every exported row is skipped on the second run — including the one the DEV seed had
    // already written (`board_template/standard`), which the first run therefore skipped too.
    assert_eq!(
        second_counts.skipped, exported,
        "the second run skips exactly the exported rows"
    );
    assert_eq!(
        second_counts.skipped, exported,
        "the importer covers the whole export on a re-run"
    );

    // The CLI's default (no `--tenant`) resolves every active tenant: dev-a is already
    // imported and skips, dev-b is fresh and creates — the counts are per tenant, not global.
    // The sweep is ordered by id, and the kata tenant 0113 seeds at migration time sorts
    // before the dev seed's tenants, so compare the SET and look a tenant up by slug.
    let all = seed_catalogue(&db.runtime, None)
        .await
        .expect("the no-slug run covers every active tenant");
    println!("all-active run: {all:?}");
    let mut slugs: Vec<&str> = all.iter().map(|(slug, _)| slug.as_str()).collect();
    slugs.sort_unstable();
    assert_eq!(
        slugs,
        vec!["dev-a", "dev-b", "execution", "kata"],
        "every active tenant is seeded"
    );
    let counts = |slug: &str| {
        all.iter()
            .find(|(name, _)| name == slug)
            .map(|(_, counts)| *counts)
            .unwrap_or_else(|| panic!("{slug} is seeded: {all:?}"))
    };
    let dev_a = counts("dev-a");
    assert_eq!(
        (dev_a.created, dev_a.updated, dev_a.skipped),
        (0, 0, exported),
        "dev-a was already imported"
    );
    let dev_b = counts("dev-b");
    // dev-b's first run accounts for every exported row. The DEV seed already wrote
    // `board_template/standard`; the import brings that one row to the export's hand-authored
    // content (an UPDATE when they differ, a SKIP when they do not), so the invariant is that
    // the three counts sum to the export — not that `updated` is zero.
    assert_eq!(
        dev_b.created + dev_b.updated + dev_b.skipped,
        exported,
        "dev-b's first import accounts for every exported row"
    );
    assert!(
        dev_b.updated <= 1,
        "at most the dev-seeded board template is rewritten: {dev_b:?}"
    );

    // And the re-run is still idempotent: the one updated row is now identical and skipped.
    let again = seed_catalogue(&db.runtime, Some("dev-b"))
        .await
        .expect("a re-run of dev-b");
    let (_, second_b) = again.first().expect("one tenant");
    assert_eq!(
        (second_b.created, second_b.updated, second_b.skipped),
        (0, 0, exported),
        "a second dev-b run creates and rewrites nothing"
    );
}

/// The matrix is keyed by card types, so both must be stored — and the derived codes present.
#[tokio::test]
async fn the_seeded_project_type_carries_its_matrix_and_the_derived_codes_are_present() {
    let db = support::TestDb::fresh().await;
    conveyor_store::seed::dev(&db.owner)
        .await
        .expect("seed the dev tenants");
    seed_catalogue(&db.runtime, Some("dev-a"))
        .await
        .expect("import the catalogue");

    let tenant: Uuid = sqlx::query_scalar("SELECT id FROM tenant WHERE slug = 'dev-a'")
        .fetch_one(&db.super_pool)
        .await
        .expect("dev-a exists");

    let meta: serde_json::Value = sqlx::query_scalar(
        "SELECT meta FROM catalogue_entry
          WHERE tenant_id = $1 AND kind = 'project_type' AND code = 'it'",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("project_type/it is imported");
    println!(
        "project_type/it meta keys: {:?}",
        meta.as_object()
            .map(|object| object.keys().cloned().collect::<Vec<_>>())
    );
    assert!(
        meta.get("matrix").is_some_and(serde_json::Value::is_object),
        "meta.matrix is the from-kind -> to-kinds map: {meta}"
    );
    assert!(
        meta.get("card_types")
            .is_some_and(serde_json::Value::is_array),
        "meta.card_types lists the codes the matrix is keyed by: {meta}"
    );

    // The export MUST carry the `standard` board template. `projects.create` and
    // `project_requests.promote` both default to it (S05's DEFAULT_TEMPLATE_CODE), and it
    // used to come only from the development seed — so a tenant seeded from the export alone
    // could not create a project at all. RM ships only `default`, so this row is
    // hand-authored in `seed/catalogue.json`.
    let lanes: serde_json::Value = sqlx::query_scalar(
        "SELECT meta -> 'lists' FROM catalogue_entry
          WHERE tenant_id = $1 AND kind = 'board_template' AND code = 'standard'",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("board_template/standard is imported");
    assert_eq!(
        lanes.as_array().map(Vec::len),
        Some(5),
        "the standard template must list the five lane kinds: {lanes}"
    );

    // The RM export's own codes, in the vocabularies `catalogue_entry` stores.
    for (kind, code) in [("project_type", "it"), ("phase", "design")] {
        let present: bool = sqlx::query_scalar(
            "SELECT EXISTS (
                 SELECT 1 FROM catalogue_entry
                  WHERE tenant_id = $1 AND kind = $2 AND code = $3
             )",
        )
        .bind(tenant)
        .bind(kind)
        .bind(code)
        .fetch_one(&db.super_pool)
        .await
        .expect("existence probe");
        assert!(
            present,
            "{kind}/{code} comes from the RM export and must be imported"
        );
    }

    // `card_type` is its own table, not one of the eleven catalogue kinds (S07 §5.4): the
    // matrix's codes live here, which is why the seed imports the types before the entries.
    let card_types: Vec<String> = sqlx::query_scalar(
        "SELECT code FROM card_type
          WHERE tenant_id = $1 AND code IN ('architecture_epic', 'architecture_task')
          ORDER BY code",
    )
    .bind(tenant)
    .fetch_all(&db.super_pool)
    .await
    .expect("read the derived card types");
    println!("derived card types imported: {card_types:?}");
    assert_eq!(card_types, vec!["architecture_epic", "architecture_task"]);
}

/// #2052 — the CRM vocabulary: the three types are `card_type` rows and the `crm` project
/// type's move matrix is keyed by them.
///
/// @verify=CRMVOCAB.2
#[tokio::test]
async fn the_crm_vocabulary_is_seeded_with_its_move_matrix() {
    let db = support::TestDb::fresh().await;
    conveyor_store::seed::dev(&db.owner)
        .await
        .expect("seed the dev tenants");
    seed_catalogue(&db.runtime, Some("dev-a"))
        .await
        .expect("import the catalogue");

    let tenant: Uuid = sqlx::query_scalar("SELECT id FROM tenant WHERE slug = 'dev-a'")
        .fetch_one(&db.super_pool)
        .await
        .expect("dev-a exists");

    let codes: Vec<String> = sqlx::query_scalar(
        "SELECT code FROM card_type
          WHERE tenant_id = $1 AND code LIKE 'crm\\_%' ESCAPE '\\'
          ORDER BY code",
    )
    .bind(tenant)
    .fetch_all(&db.super_pool)
    .await
    .expect("read the CRM card types");
    assert_eq!(
        codes,
        vec!["crm_company", "crm_contact", "crm_lead"],
        "the three CRM types are seeded"
    );

    let meta: serde_json::Value = sqlx::query_scalar(
        "SELECT meta FROM catalogue_entry
          WHERE tenant_id = $1 AND kind = 'project_type' AND code = 'crm'",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("project_type/crm is imported");

    let matrix = meta["matrix"]
        .as_object()
        .expect("the crm project type carries a move matrix");
    let mut keys: Vec<&str> = matrix.keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        vec!["crm_company", "crm_contact", "crm_lead"],
        "the matrix is keyed by the three CRM types: {meta}"
    );
    assert_eq!(
        matrix["crm_lead"]["intake"],
        serde_json::json!(["active", "archive"]),
        "a lead enters active or archive from intake"
    );
    assert_eq!(
        matrix["crm_lead"]["done"],
        serde_json::json!(["archive"]),
        "a lead leaves done only to archive"
    );
}

/// `--tenant` is typed by hand: an unknown slug must fail naming it, never mean "all".
#[tokio::test]
async fn an_unknown_tenant_slug_is_an_error_that_names_it() {
    let db = support::TestDb::fresh().await;
    let refused = seed_catalogue(&db.runtime, Some("dev-z")).await;
    assert!(
        matches!(&refused, Err(SeedError::UnknownTenant(slug)) if slug == "dev-z"),
        "an unknown slug is refused when it names no tenant: {refused:?}"
    );
    let message = refused.expect_err("the call failed").to_string();
    println!("refusal: {message}");
    assert!(
        message.contains("dev-z"),
        "the error names the slug that failed: {message}"
    );
}

/// @verify=dev-seed-kata-1 — a plain dev seed gives the kata tenant the shipped benchmark suite,
/// the instrument its end-to-end proof opens a kata against (conveyor#1981; measured #2342).
#[tokio::test]
async fn the_dev_seed_gives_the_kata_tenant_its_benchmark_suite() {
    let db = support::TestDb::fresh().await;
    conveyor_store::seed::dev(&db.owner)
        .await
        .expect("seed the dev tenants");

    let suites: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM benchmark_suite bs
           JOIN tenant t ON t.id = bs.tenant_id
          WHERE t.slug = 'kata' AND bs.slug = 'verified50-v1'",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("count the kata tenant's seeded suite");
    assert_eq!(
        suites, 1,
        "the kata tenant carries the seeded benchmark suite"
    );
}

/// @verify=dev-seed-kata-2 — the empty tenant stays empty, and a second dev seed creates no new
/// suite row (the seed's idempotence the local harness relies on).
#[tokio::test]
async fn the_dev_seed_leaves_dev_b_empty_and_is_idempotent() {
    let db = support::TestDb::fresh().await;
    conveyor_store::seed::dev(&db.owner)
        .await
        .expect("seed the dev tenants");
    conveyor_store::seed::dev(&db.owner)
        .await
        .expect("a second dev seed is a no-op");

    let dev_b: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM benchmark_suite bs
           JOIN tenant t ON t.id = bs.tenant_id
          WHERE t.slug = 'dev-b'",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("count dev-b's suites");
    assert_eq!(dev_b, 0, "the empty tenant carries no benchmark suite");

    let kata: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM benchmark_suite bs
           JOIN tenant t ON t.id = bs.tenant_id
          WHERE t.slug = 'kata' AND bs.slug = 'verified50-v1'",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("count the kata tenant's suites");
    assert_eq!(kata, 1, "the second run creates no duplicate suite");
}
