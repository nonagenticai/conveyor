//! What two accepted ARCH-DATA packages delivered, run through the product: the tenant's record as
//! the only source of the architecture (conveyor#3117) and the drop of the duplicate capability
//! table (conveyor#3165).
//!
//! `arch_package_content`, `capability_catalogue` and `campaign_join` cover the other packages.

use std::collections::{BTreeMap, BTreeSet};

use crate::arch;
use crate::support;

use conveyor_domain::development::{RollbackBoundary, Step, validate_evidence};
use serde_json::{Value, json};
use uuid::Uuid;

const PRINCIPLES: &str = include_str!("../../../docs/architecture/principles/catalogue.v5.json");
const OUTPUT_STANDARD: &str = include_str!("../../../seed/output-standard.json");
const RETIRED_TABLE: &str = include_str!("../../../migrations/0145_safe_work_items.sql");
const DROP: &str = include_str!("../../../migrations/0284_drop_business_capability.sql");
const DROP_PLAN: &str = include_str!(
    "../../../docs/evidence/architecture-buildout/du4-drop-business-capability/rollback-plan.json"
);

fn parse(document: &str) -> Value {
    serde_json::from_str(document).expect("a delivered JSON document")
}

fn text<'a>(value: &'a Value, field: &str) -> &'a str {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
}

fn rows<'a>(value: &'a Value, field: &str) -> &'a Vec<Value> {
    value[field]
        .as_array()
        .unwrap_or_else(|| panic!("{field} is not a list in {value}"))
}

async fn table_exists(pg: &support::Pg, table: &str) -> bool {
    sqlx::query_scalar("SELECT to_regclass('public.' || $1) IS NOT NULL")
        .bind(table)
        .fetch_one(&pg.super_pool)
        .await
        .expect("look the table up")
}

/// The codes of a tenant's business catalogue (`C-NN`), one per stored row.
async fn business_codes(pg: &support::Pg, tenant: Uuid) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT code FROM capability
          WHERE tenant_id = $1 AND (code ~* '^c-[0-9]+$' OR meta ? 'catalogue_id')
          ORDER BY code",
    )
    .bind(tenant)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the business catalogue")
}

/// @verify=ARCHPK.50
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_business_capability_comes_only_from_the_tenants_own_action() {
    let f = arch::fixture().await;
    let other = support::seed(&f.pg, "dev-b", "bob", "Bob").await;

    // Every capability seed runs first, and none of them writes the business catalogue.
    for round in ["before", "after"] {
        conveyor_store::seed::catalogue(&f.pg.owner)
            .await
            .expect("run the catalogue seed");
        conveyor_store::seed::seed_catalogue(&f.pg.owner, Some("dev-a"))
            .await
            .expect("run the capability seed");
        if round == "before" {
            assert_eq!(
                business_codes(&f.pg, f.seeded.tenant_id).await,
                Vec::<String>::new(),
                "a seed wrote business capabilities"
            );
            let created = arch::created(
                &f.running,
                "capabilities.create",
                json!({ "code": "C-01", "label": "Tenant A's own wording" }),
                None,
            )
            .await;
            assert_eq!(created["code"], "C-01", "{created}");
        }
    }
    let read = arch::ok(
        &f.running,
        "capabilities.get",
        json!({ "code": "C-01" }),
        None,
    )
    .await;
    assert_eq!(read["label"], "Tenant A's own wording", "{read}");
    assert_eq!(read["version"], 1, "a seed rewrote the row: {read}");

    // The code is unique in the tenant, and another tenant has its own row under the same code.
    let (status, refused) = arch::call(
        &f.running,
        "capabilities.create",
        json!({ "code": "C-01", "label": "A second definition" }),
        None,
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "capability.duplicate_code", "{refused}");
    assert_eq!(business_codes(&f.pg, f.seeded.tenant_id).await, ["C-01"]);
    assert_eq!(
        business_codes(&f.pg, other.tenant_id).await,
        Vec::<String>::new(),
        "a capability crossed into another tenant"
    );
    arch::created_as(
        &f.running,
        "dev:bob",
        "capabilities.create",
        json!({ "code": "C-01", "label": "Tenant B's own wording" }),
        None,
    )
    .await;
    assert_eq!(business_codes(&f.pg, other.tenant_id).await, ["C-01"]);

    assert!(
        !table_exists(&f.pg, "business_capability").await,
        "a second capability table exists"
    );
}

/// The crosswalk is read from the delivered file; its targets are looked up in the stored,
/// approved catalogue.
///
/// @verify=ARCHPK.51
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_thirteen_data_principles_are_part_of_the_one_catalogue() {
    let f = arch::fixture().await;
    arch::tailor(&f, json!({}), json!({})).await;
    let project = arch::project(&f.running, "architecture").await;
    let key = "principles_catalog";
    let type_id = arch::type_id(&f.running, key).await;
    // The helper fills the entries and the hash from the delivered catalogue.
    let extra = arch::artifact_extra(&f, &project, key, key, type_id).await;
    let created = arch::artifact(&f.running, "preliminary", "psa", key, key, extra).await;
    let id = arch::id_of(&created);
    let approved = arch::approve_artifact(&f, &id).await;
    assert_eq!(approved["status"], "approved", "{approved}");

    let read = arch::ok(
        &f.running,
        "architecture.artifacts_entries",
        json!({ "id": id }),
        None,
    )
    .await;
    let stored: BTreeMap<&str, &Value> = rows(&read, "items")
        .iter()
        .map(|entry| (text(entry, "axis_a"), &entry["value"]))
        .collect();
    assert!(
        stored.keys().all(|id| id.starts_with("AP-")),
        "a second numbering is still in use: {:?}",
        stored.keys()
    );

    let delivered = parse(PRINCIPLES);
    let mut successors = BTreeSet::new();
    for number in 1..=13 {
        let old = format!("DP-{number}");
        let new = text(&delivered["crosswalk"]["data_principles_dp"], &old);
        let value = stored
            .get(new)
            .unwrap_or_else(|| panic!("{old} became {new}, which is not in the catalogue"));
        assert_eq!(value["category"], "data_principle", "{new}: {value}");
        assert!(
            text(value, "origin").starts_with(&format!("{old} ")),
            "{new} does not come from {old}: {value}"
        );
        assert!(!text(value, "statement").trim().is_empty(), "{value}");
        successors.insert(new.to_owned());
    }
    let data_principles: BTreeSet<String> = stored
        .iter()
        .filter(|(_, value)| value["category"] == "data_principle")
        .map(|(id, _)| (*id).to_owned())
        .collect();
    assert_eq!(successors.len(), 13, "two data principles were merged");
    assert_eq!(successors, data_principles);
}

/// @verify=ARCHPK.52
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_trace_from_a_capability_keeps_its_citation() {
    let f = arch::fixture().await;
    let project = arch::project(&f.running, "architecture").await;
    let capability = arch::created(
        &f.running,
        "capabilities.create",
        json!({ "code": "C-22", "label": "Data architecture and ownership" }),
        None,
    )
    .await;
    let capability = arch::id_of(&capability);
    let edge = |meta: Value| {
        json!({
            "from_type": "capability",
            "from_id": capability,
            "to_type": "project",
            "to_id": project,
            "kind": "traces",
            "meta": meta,
        })
    };

    let (status, refused) =
        arch::call(&f.running, "trace_links.create", edge(json!("AP-21")), None).await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["errors"][0]["field"], "meta", "{refused}");

    let citation = json!({ "citation": { "document": "PF-1 v5", "entry": "AP-21" } });
    arch::created(
        &f.running,
        "trace_links.create",
        edge(citation.clone()),
        None,
    )
    .await;
    let listed = arch::ok(
        &f.running,
        "trace_links.list",
        json!({ "from_type": "capability", "from_id": capability }),
        None,
    )
    .await;
    let items = rows(&listed, "items");
    assert_eq!(items.len(), 1, "{listed}");
    assert_eq!(items[0]["to_id"], project.as_str(), "{listed}");
    assert_eq!(items[0]["meta"], citation, "{listed}");
}

/// The statement with which the earlier release created the duplicate table.
fn retired_table() -> &'static str {
    let start = RETIRED_TABLE
        .find("CREATE TABLE business_capability (")
        .expect("the statement that created the table");
    let statement = &RETIRED_TABLE[start..];
    let end = statement.find("\n);").expect("the end of the statement") + "\n);".len();
    &statement[..end]
}

/// The migrated database has no such table any more, so the test puts the earlier release's table
/// back and runs the delivered migration over it as the schema owner.
///
/// @verify=ARCHPK.53
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_drop_migration_removes_the_duplicate_and_keeps_the_capabilities() {
    let f = arch::fixture().await;
    let applied: bool =
        sqlx::query_scalar("SELECT success FROM _sqlx_migrations WHERE version = 284")
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("the drop is in the migration ledger");
    assert!(applied);
    assert!(!table_exists(&f.pg, "business_capability").await);

    let capability = arch::created(
        &f.running,
        "capabilities.create",
        json!({ "code": "C-03", "label": "Project delivery" }),
        None,
    )
    .await;

    sqlx::raw_sql(retired_table())
        .execute(&f.pg.owner)
        .await
        .expect("put the earlier release's table back");
    let portfolio: Uuid = sqlx::query_scalar(
        "INSERT INTO portfolio (tenant_id, key, name) VALUES ($1, 'drop-check', 'Drop check')
         RETURNING id",
    )
    .bind(f.seeded.tenant_id)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("insert a portfolio");
    sqlx::query(
        "INSERT INTO business_capability (tenant_id, portfolio_id, key, name)
         VALUES ($1, $2, 'C-03', 'Project delivery')",
    )
    .bind(f.seeded.tenant_id)
    .bind(portfolio)
    .execute(&f.pg.super_pool)
    .await
    .expect("insert a duplicate definition");
    assert!(table_exists(&f.pg, "business_capability").await);

    sqlx::raw_sql(DROP)
        .execute(&f.pg.owner)
        .await
        .expect("run the delivered migration as the schema owner");
    assert!(!table_exists(&f.pg, "business_capability").await);

    // The concept map's table for a business capability is the one the action writes.
    let standard = parse(OUTPUT_STANDARD);
    let concept = rows(&standard["standards"], "concepts")
        .iter()
        .find(|concept| concept["key"] == "business_capability")
        .expect("the concept map names the business capability");
    let table = text(&concept["implementation"], "table");
    assert!(table_exists(&f.pg, table).await, "{table} does not exist");
    let held: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT count(*) FROM \"{table}\" WHERE tenant_id = $1 AND id::text = $2"
    )))
    .bind(f.seeded.tenant_id)
    .bind(arch::id_of(&capability))
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("read the concept's table");
    assert_eq!(held, 1, "{table} does not hold the capability");
    let read = arch::ok(
        &f.running,
        "capabilities.get",
        json!({ "code": "C-03" }),
        None,
    )
    .await;
    assert_eq!(read["id"], capability["id"], "{read}");
}

/// @verify=ARCHPK.54
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_served_data_catalogue_lists_every_table_but_the_dropped_one() {
    let f = arch::fixture().await;
    let listed = arch::ok(&f.running, "data.catalog_list", json!({}), None).await;
    let served: BTreeSet<String> = rows(&listed, "tables")
        .iter()
        .map(|entry| text(entry, "table").to_owned())
        .collect();
    // The migration ledger is sqlx's own table, not application data.
    let migrated: BTreeSet<String> = sqlx::query_scalar::<_, String>(
        "SELECT relname::text FROM pg_class
          WHERE relnamespace = 'public'::regnamespace AND relkind IN ('r', 'p')
            AND relname <> '_sqlx_migrations'",
    )
    .fetch_all(&f.pg.super_pool)
    .await
    .expect("read the migrated tables")
    .into_iter()
    .collect();
    assert_eq!(served, migrated);
    assert!(served.contains("capability"));

    for (table, expected) in [("capability", 200), ("business_capability", 404)] {
        let (status, body) = arch::call(
            &f.running,
            "data.catalog_get",
            json!({ "table": table }),
            None,
        )
        .await;
        assert_eq!(status, expected, "{table}: {body}");
    }
}

/// The delivered plan names no earlier image digest, which a recorded plan needs; the test adds
/// one. It does not check the generation numbers in the plan.
///
/// @verify=ARCHPK.55
#[test]
fn the_drop_plan_allows_only_a_schema_restore() {
    let mut plan = parse(DROP_PLAN);
    let boundary = RollbackBoundary::decide(
        plan["backward_compatible"]
            .as_bool()
            .expect("the plan declares its boundary"),
        plan["restore_path"].as_str(),
    )
    .expect("a complete boundary");
    assert!(!boundary.application_only(), "{boundary:?}");
    assert!(
        boundary
            .restore_path()
            .is_some_and(|path| path.contains("before 0284")),
        "{boundary:?}"
    );

    plan["prior_digest"] = json!("sha256:prior");
    validate_evidence(Step::RollbackPlan, &plan).expect("the plan is a valid rollback step");
    plan["restore_path"] = Value::Null;
    let refused = validate_evidence(Step::RollbackPlan, &plan)
        .expect_err("a plan without its restore path is refused");
    assert!(refused.to_string().contains("restore_path"), "{refused}");
}
