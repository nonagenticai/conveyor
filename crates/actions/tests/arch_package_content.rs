//! What eight accepted ARCH packages delivered, driven through the product: escalation targets,
//! phase A and technology content, principle derivations, the capability decision and its concept
//! map, the business views and the outcome catalogue
//! (conveyor#3156, #3157, #3161, #3117, #3150, #3165, #3111, #3119). Two more read the data
//! catalogue that #3159 and #3165 changed.
//!
//! `arch_adm_content` and `arch_delivered_models` cover the other delivered content.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::arch;
use crate::support;

use conveyor_domain::model::ModelSnapshot;
use conveyor_store::work_package_lineage::{
    ProgrammeDefinitionJob, programme_definition_jobs_set_tx,
};
use serde_json::{Value, json};
use uuid::Uuid;

const ROLE_AGENTS: &str = include_str!("../../../seed/role-agents.json");
const PROGRAMME_DEFINITION: &str = include_str!("../../../seed/programme-definition.json");
const OUTPUT_STANDARD: &str = include_str!("../../../seed/output-standard.json");
const PHASES: &str = include_str!(
    "../../../docs/conveyor-strategy-architecture-2026-12-19/05-model/ADM-PHASE-ARTEFACTS.json"
);
const PRINCIPLES: &str =
    include_str!("../../../docs/architecture/p0/models/preliminary_psa.archimate.json");
const TARGET: &str = include_str!(
    "../../../docs/conveyor-strategy-architecture-2026-12-19/05-model/conveyor-target.archimate.json"
);
const OUTCOMES: &str = include_str!(
    "../../../docs/conveyor-strategy-architecture-2026-12-19/05-model/OUT-CATALOGUE.md"
);
const BUSINESS: &str =
    include_str!("../../../docs/architecture/conveyor-strategy/models/business_hld.archimate.json");

/// The roles that hold a preliminary architecture action (see `arch_role_grants`).
const ROLES: [&str; 9] = [
    "architect",
    "domain_architect",
    "enterprise_architect",
    "programme_architect",
    "quality_manager",
    "reviewer",
    "solution_architect",
    "strategic_architect",
    "system_architect",
];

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
        .unwrap_or_else(|| panic!("{field} is not a list"))
}

/// The jobs a role text escalates to, as job keys: `the SRO` is `sro`.
fn escalation_targets(role_text: &str) -> Vec<String> {
    role_text
        .split('.')
        .filter(|sentence| sentence.trim_start().starts_with("Escalate "))
        .flat_map(|sentence| {
            let (_, targets) = sentence
                .split_once(" to ")
                .unwrap_or_else(|| panic!("no escalation target in {sentence:?}"));
            targets.split(" and ")
        })
        .map(|target| {
            let target = target.trim();
            target
                .strip_prefix("the ")
                .unwrap_or(target)
                .to_lowercase()
                .replace(' ', "_")
        })
        .collect()
}

/// A target is the owner or a job of the tenant's catalogue. A draft job counts: the seed holds
/// `architecture_board` as a draft.
///
/// @verify=ARCHPK.9
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_escalation_target_of_an_architecture_role_is_a_real_job() {
    let pg = support::Pg::fresh().await;
    // The software organisation belongs to this tenant in the seed.
    let seeded = support::seed(&pg, "nonagentic", "alice", "Alice").await;
    conveyor_store::seed_organisation::seed_organisation(&pg.owner, Some("nonagentic"))
        .await
        .expect("seed the organisation");
    let governance: Vec<ProgrammeDefinitionJob> = rows(&parse(PROGRAMME_DEFINITION), "jobs")
        .iter()
        .map(|job| ProgrammeDefinitionJob {
            key: text(job, "key").to_owned(),
            title: text(job, "title").to_owned(),
            family: text(job, "family").to_owned(),
        })
        .collect();
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope the governance jobs");
    programme_definition_jobs_set_tx(&mut tx, seeded.tenant, &governance)
        .await
        .expect("seed the governance jobs");
    tx.commit().await.expect("commit the governance jobs");
    let running = support::Running::start(&pg).await;

    let role_texts = parse(ROLE_AGENTS)["role_text"].clone();
    for role in ROLES {
        let targets = escalation_targets(text(&role_texts, role));
        assert!(!targets.is_empty(), "{role} names no escalation target");
        for target in targets {
            if target == "owner" {
                continue; // a person, not a job
            }
            let page = arch::ok(
                &running,
                "job_catalogue.list",
                json!({ "code": target, "limit": 100 }),
                None,
            )
            .await;
            assert!(
                rows(&page, "items")
                    .iter()
                    .any(|job| job["key"] == target.as_str()),
                "{role} escalates to {target}, which is no job in the tenant"
            );
        }
    }
}

/// `(axis_a, axis_b) -> value`, refusing a repeated cell.
fn cells(entries: &Value) -> BTreeMap<(String, String), Value> {
    let list = entries.as_array().expect("a list of entries");
    let cells: BTreeMap<_, _> = list
        .iter()
        .map(|row| {
            let axes = (
                text(row, "axis_a").to_owned(),
                text(row, "axis_b").to_owned(),
            );
            (axes, row["value"].clone())
        })
        .collect();
    assert_eq!(cells.len(), list.len(), "two entries share one cell");
    cells
}

/// The artefacts are recorded as delivered; each contract gets the enacting action its approval
/// needs, which the delivered text lacks.
///
/// @verify=ARCHPK.10
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_delivered_phase_a_and_technology_content_is_recorded_and_approved() {
    let package = parse(PHASES);
    let f = arch::fixture().await;
    arch::tailor(&f, json!({}), json!({})).await;
    let project = arch::project(&f.running, "architecture").await;

    for (phase, key) in [
        ("phase_a", "stakeholder_map"),
        ("phase_a", "requirements_catalog"),
        ("phase_d", "technology_portfolio"),
    ] {
        let artefact = rows(&package[phase], "artefacts")
            .iter()
            .find(|artefact| artefact["artifact_type_key"] == key)
            .unwrap_or_else(|| panic!("{phase} delivers no {key}"));
        let expected = cells(&artefact["entries"]);
        assert!(!expected.is_empty(), "{key} was delivered without content");
        if key == "technology_portfolio" {
            let sets: BTreeSet<&str> = expected.values().map(|value| text(value, "set")).collect();
            assert_eq!(sets, BTreeSet::from(["baseline", "target"]));
        }

        let kind = text(artefact, "artifact_kind");
        let type_id = arch::type_id(&f.running, key).await;
        let mut extra = arch::artifact_extra(&f, &project, key, kind, type_id).await;
        for field in ["purpose", "scope", "stakeholders", "entries"] {
            extra[field] = artefact[field].clone();
        }
        let created = arch::artifact(
            &f.running,
            text(artefact, "phase_code"),
            text(artefact, "plateau"),
            kind,
            text(artefact, "title"),
            extra,
        )
        .await;
        let id = arch::id_of(&created);
        let read = arch::ok(
            &f.running,
            "architecture.artifacts_entries",
            json!({ "id": id }),
            None,
        )
        .await;
        assert_eq!(cells(&read["items"]), expected, "{key} reads back changed");
        let approved = arch::approve_artifact(&f, &id).await;
        assert_eq!(approved["status"], "approved", "{key}: {approved}");
    }

    for (phase, purpose, scope) in [
        ("phase_a", "assignment", "the scope lists of the body"),
        (
            "phase_h",
            "business_request",
            "the contracts without a review",
        ),
    ] {
        let contract = &package[phase]["contract"];
        let mut body = contract["body"].clone();
        // The delivered text does not declare the actions the contract enacts; approval needs it.
        body["enacting_actions"] = json!(["architecture.contracts_approve"]);
        let requested = arch::created(
            &f.running,
            "architecture.contracts_request",
            json!({
                "project_id": project,
                "kind": contract["kind"],
                "phase_code": contract["phase_code"],
                "title": contract["title"],
                "purpose": body[purpose],
                "scope": scope,
                "review_date": "2027-06-30",
                "body": body,
            }),
            None,
        )
        .await;
        assert_ne!(requested["status"], "live", "{requested}");
        let id = arch::id_of(&requested);
        let (status, refused) = arch::call(
            &f.running,
            "architecture.contracts_approve",
            json!({ "id": id, "delegation_ref": f.delegation }),
            Some("\"1\""),
        )
        .await;
        assert_eq!(status, 409, "{refused}");
        assert!(
            refused.to_string().contains("requester_is_approver"),
            "{refused}"
        );
        arch::approve_contract(&f, &id).await;
        let read = arch::ok(
            &f.running,
            "architecture.contracts_get",
            json!({ "id": id }),
            None,
        )
        .await;
        assert_eq!(read["status"], "live", "{read}");
        assert_eq!(read["body"], body, "the contract reads back changed");
    }
}

/// A delivered model, stored one action call per element and relationship.
struct Stored {
    model_id: String,
    version: i64,
    elements: BTreeMap<String, String>,
    relationships: BTreeMap<String, String>,
}

async fn store(running: &support::Running, document: &Value) -> Stored {
    let model = arch::created(
        running,
        "models.create",
        json!({
            "title": document["title"],
            "description": document["description"],
            "language": document["language"],
            "language_version": document["language_version"],
        }),
        None,
    )
    .await;
    let model_id = arch::id_of(&model);
    let mut elements = BTreeMap::new();
    for element in rows(document, "elements") {
        let created = arch::created(
            running,
            "model_elements.create",
            json!({
                "model_id": model_id,
                "kind": element["kind"],
                "name": element["name"],
                "documentation": element["documentation"],
                "meta": element["meta"],
            }),
            None,
        )
        .await;
        elements.insert(text(element, "key").to_owned(), arch::id_of(&created));
    }
    let mut relationships = BTreeMap::new();
    for relationship in rows(document, "relationships") {
        let created = arch::created(
            running,
            "model_relationships.create",
            json!({
                "model_id": model_id,
                "kind": relationship["kind"],
                "source_id": elements[text(relationship, "source")],
                "target_id": elements[text(relationship, "target")],
                "meta": relationship["meta"],
            }),
            None,
        )
        .await;
        relationships.insert(text(relationship, "key").to_owned(), arch::id_of(&created));
    }
    Stored {
        model_id,
        version: model["version"].as_i64().expect("the model version"),
        elements,
        relationships,
    }
}

async fn snapshot(pg: &support::Pg, seeded: &support::Seeded, model_id: &str) -> ModelSnapshot {
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the read");
    let model_id = Uuid::parse_str(model_id).expect("a model id");
    conveyor_store::model::load_snapshot_tx(&mut tx, seeded.tenant, model_id)
        .await
        .expect("read the stored model")
}

/// The delivered keys related by one kind: source to targets.
fn edges(stored: &Stored, graph: &ModelSnapshot, kind: &str) -> BTreeMap<String, BTreeSet<String>> {
    let keys: BTreeMap<&str, &str> = stored
        .elements
        .iter()
        .map(|(key, id)| (id.as_str(), key.as_str()))
        .collect();
    let mut edges: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for relationship in graph.relationships.iter().filter(|row| row.kind == kind) {
        let source = keys[relationship.source_id.to_string().as_str()].to_owned();
        let target = keys[relationship.target_id.to_string().as_str()].to_owned();
        edges.entry(source).or_default().insert(target);
    }
    edges
}

/// The derivation and the realizing element are read from the stored model. The evidence paths are
/// read from the delivered file, and one existing path per principle is enough.
///
/// @verify=ARCHPK.11
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_principle_has_a_derivation_and_an_existing_realization() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let document = parse(PRINCIPLES);
    let stored = store(&running, &document).await;
    let graph = snapshot(&pg, &seeded, &stored.model_id).await;
    let kinds: BTreeMap<&str, &str> = rows(&document, "elements")
        .iter()
        .map(|element| (text(element, "key"), text(element, "kind")))
        .collect();
    let influences = edges(&stored, &graph, "influence");
    let realizations = edges(&stored, &graph, "realization");

    let package = parse(PHASES);
    let delivered = rows(&package["phase_preliminary"], "artefacts")
        .iter()
        .find(|artefact| artefact["artifact_type_key"] == "principle_realization")
        .expect("the delivered realizations");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for number in 1..=33 {
        let key = format!("ap-{number:02}");
        assert!(
            influences.get(&key).is_some_and(|targets| targets
                .iter()
                .any(|target| kinds[target.as_str()] == "goal")),
            "{key} derives from no goal in the stored model"
        );
        assert!(
            realizations.values().any(|targets| targets.contains(&key)),
            "nothing realizes {key} in the stored model"
        );
        let entry = rows(delivered, "entries")
            .iter()
            .find(|entry| text(entry, "axis_a").eq_ignore_ascii_case(&key))
            .unwrap_or_else(|| panic!("{key} has no delivered realization"));
        assert!(
            rows(&entry["value"], "realization")
                .iter()
                .any(|path| root.join(text(path, "evidence")).exists()),
            "no realization path of {key} exists: {entry}"
        );
    }
}

/// @verify=ARCHPK.12
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_new_tenant_gets_no_business_catalogue() {
    let pg = support::Pg::fresh().await;
    let provisioned = conveyor_store::provisioning::provision(
        &pg.runtime,
        &conveyor_store::provisioning::TenantProvision {
            slug: "catalogue-check",
            name: "Catalogue check",
            site_slug: "catalogue-check",
            admin_email: "catalogue-check@example.test",
            admin_name: "Catalogue Check",
            tenant_id: None,
            licence_token: None,
            request_id: Some("test.catalogue-check"),
        },
        "conveyor",
    )
    .await
    .expect("provision a tenant");
    let tenant = provisioned.tenant_id;
    let starters = i64::try_from(conveyor_store::provisioning::STARTER_CAPABILITIES.len())
        .expect("a small count");
    assert_eq!(business_catalogue_rows(&pg, tenant).await, (starters, 0));

    conveyor_store::seed::seed_catalogue(&pg.runtime, Some("catalogue-check"))
        .await
        .expect("run the capability seed");
    let (seeded, business) = business_catalogue_rows(&pg, tenant).await;
    assert!(seeded > starters, "the seed added nothing: {seeded}");
    assert_eq!(business, 0, "the seed wrote business catalogue rows");

    // The control: the same count sees such a row once there is one.
    sqlx::query("INSERT INTO capability (tenant_id, code, label) VALUES ($1, 'C-01', 'Control')")
        .bind(tenant)
        .execute(&pg.super_pool)
        .await
        .expect("write a business catalogue row");
    assert_eq!(
        business_catalogue_rows(&pg, tenant).await,
        (seeded + 1, 1),
        "the count misses a business catalogue row"
    );
}

/// All capabilities of a tenant, and those of the business catalogue (`C-01` to `C-24`).
async fn business_catalogue_rows(pg: &support::Pg, tenant: Uuid) -> (i64, i64) {
    sqlx::query_as(
        "SELECT count(*), count(*) FILTER (WHERE code ~* '^c-[0-9]+$' OR meta ? 'catalogue_id')
           FROM capability WHERE tenant_id = $1",
    )
    .bind(tenant)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the tenant's capabilities")
}

/// @verify=ARCHPK.13
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_concept_map_names_tables_that_exist() {
    let pg = support::Pg::fresh().await;
    let standard = parse(OUTPUT_STANDARD);
    let tables: BTreeMap<&str, &str> = rows(&standard["standards"], "concepts")
        .iter()
        .filter_map(|concept| {
            let table = concept["implementation"]["table"].as_str()?;
            Some((text(concept, "key"), table))
        })
        .collect();
    assert_eq!(tables.get("business_capability"), Some(&"capability"));
    let exists = async |table: &str| -> bool {
        sqlx::query_scalar("SELECT to_regclass('public.' || $1) IS NOT NULL")
            .bind(table)
            .fetch_one(&pg.super_pool)
            .await
            .expect("look the table up")
    };
    for (concept, table) in tables {
        assert!(exists(table).await, "{concept} names no table: {table}");
    }
    assert!(
        !exists("business_capability").await,
        "the duplicate is back"
    );
}

/// Draw one delivered view on the stored model and return its id.
async fn draw(
    running: &support::Running,
    document: &Value,
    stored: &Stored,
    view: &Value,
) -> String {
    let created = arch::created(
        running,
        "model_views.create",
        json!({
            "model_id": stored.model_id,
            "kind": view["kind"],
            "name": view["name"],
            "meta": view["meta"],
        }),
        None,
    )
    .await;
    let view_id = arch::id_of(&created);
    let mut objects = BTreeMap::new();
    for object in rows(view, "objects") {
        let element = &stored.elements[text(object, "element")];
        let placed = arch::created(
            running,
            "view_objects.create",
            json!({
                "view_id": view_id,
                "element_id": element,
                "bounds": object["bounds"],
                "position": object["position"],
            }),
            None,
        )
        .await;
        objects.insert(text(object, "element").to_owned(), arch::id_of(&placed));
    }
    for connection in rows(view, "connections") {
        let key = connection.as_str().expect("a relationship key");
        let relationship = rows(document, "relationships")
            .iter()
            .find(|row| row["key"] == key)
            .unwrap_or_else(|| panic!("no relationship {key}"));
        arch::created(
            running,
            "view_connections.create",
            json!({
                "view_id": view_id,
                "relationship_id": stored.relationships[key],
                "source_object_id": objects[text(relationship, "source")],
                "target_object_id": objects[text(relationship, "target")],
            }),
            None,
        )
        .await;
    }
    view_id
}

/// @verify=ARCHPK.15
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_four_remaining_business_views_render_and_bind_their_artefacts() {
    let f = arch::fixture().await;
    arch::tailor(&f, json!({}), json!({})).await;
    let project = arch::project(&f.running, "architecture").await;
    let document = parse(BUSINESS);
    let stored = store(&f.running, &document).await;

    let mut views = Vec::new();
    for view in rows(&document, "views") {
        if view["artifact_type_key"] == "business_capability_map" {
            continue; // bound before this package
        }
        let view_id = draw(&f.running, &document, &stored, view).await;
        views.push((text(view, "artifact_type_key").to_owned(), view_id));
    }
    let types: Vec<&str> = views.iter().map(|(key, _)| key.as_str()).collect();
    assert_eq!(
        types,
        [
            "business_footprint",
            "functional_decomposition",
            "business_footprint",
            "value_stream_stages"
        ]
    );

    let published = arch::created(
        &f.running,
        "models.publish",
        json!({ "id": stored.model_id }),
        Some(&format!("\"{}\"", stored.version)),
    )
    .await;
    let mut images = BTreeSet::new();
    for (key, view_id) in &views {
        let image = arch::ok(
            &f.running,
            "models.render",
            json!({ "model_id": stored.model_id, "view_id": view_id }),
            None,
        )
        .await;
        assert_eq!(image["media_type"], "image/svg+xml", "{key}");
        images.insert(text(&image, "content_sha256").to_owned());

        let type_id = arch::type_id(&f.running, key).await;
        let mut extra = arch::artifact_extra(&f, &project, key, "diagram", type_id).await;
        extra["meta"]["model_id"] = json!(stored.model_id);
        extra["meta"]["view_id"] = json!(view_id);
        extra["meta"]["graph_hash"] = published["content_hash"].clone();
        let artefact = arch::artifact(&f.running, "b", "hld", "diagram", key, extra).await;
        let id = arch::id_of(&artefact);
        arch::approve_artifact(&f, &id).await;
        let read = arch::ok(
            &f.running,
            "architecture.artifacts_get",
            json!({ "id": id }),
            None,
        )
        .await;
        assert_eq!(read["status"], "approved", "{key}: {read}");
        assert_eq!(read["model_binding"]["view_id"], json!(view_id), "{read}");
        assert_eq!(read["model_binding"]["state"], "published", "{read}");
    }
    assert_eq!(images.len(), views.len(), "two views draw the same picture");
}

/// The confirmed rows of the outcome catalogue: outcome key to `(name, goals)`.
fn confirmed_outcomes() -> BTreeMap<String, (String, BTreeSet<String>)> {
    OUTCOMES
        .split("## Confirmed OUT catalogue")
        .nth(1)
        .and_then(|section| section.split("\n## ").next())
        .expect("the confirmed catalogue")
        .lines()
        .filter(|line| line.starts_with("| `OUT-"))
        .map(|line| {
            let columns: Vec<&str> = line.split('|').map(str::trim).collect();
            let goals = columns[4]
                .split("-> ")
                .skip(1)
                .map(|goal| goal.chars().take(5).collect())
                .collect();
            let code = columns[1].trim_matches('`');
            let operational = columns[3].trim_matches('`').split(' ').next();
            let name = format!(
                "{code} {} ({})",
                columns[2],
                operational.expect("the operational outcome")
            );
            (code.to_lowercase(), (name, goals))
        })
        .collect()
}

/// @verify=ARCHPK.16
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_model_holds_exactly_the_confirmed_outcomes_and_goals() {
    let confirmed = confirmed_outcomes();
    assert_eq!(confirmed.len(), 4, "{confirmed:?}");

    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let stored = store(&running, &parse(TARGET)).await;
    let graph = snapshot(&pg, &seeded, &stored.model_id).await;
    let mut realized = edges(&stored, &graph, "realization");
    let outcomes: BTreeMap<String, (String, BTreeSet<String>)> = stored
        .elements
        .iter()
        .filter_map(|(key, id)| {
            let element = graph
                .elements
                .iter()
                .find(|element| element.id.to_string() == *id)?;
            (element.kind == "outcome").then(|| {
                let goals = realized.remove(key).unwrap_or_default();
                (key.clone(), (element.name.clone(), goals))
            })
        })
        .collect();
    assert_eq!(outcomes, confirmed);
}

/// @verify=ARCHPK.19
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_architecture_anchor_columns_are_described_in_the_data_catalogue() {
    let f = arch::fixture().await;
    for (table, columns) in [
        ("model", &["programme_id", "portfolio_id"][..]),
        ("strategy_set", &["programme_id", "portfolio_id"][..]),
        (
            "campaign",
            &["programme_id", "project_id", "strategy_set_id"][..],
        ),
    ] {
        let read = arch::ok(
            &f.running,
            "data.catalog_get",
            json!({"table": table}),
            None,
        )
        .await;
        for column in columns {
            let entry = rows(&read, "columns")
                .iter()
                .find(|entry| entry["name"] == *column)
                .unwrap_or_else(|| panic!("{table}.{column} is not in the catalogue"));
            for field in [
                "definition",
                "glossary_term",
                "owner",
                "classification",
                "retention_class",
            ] {
                assert!(
                    !text(entry, field).trim().is_empty(),
                    "{table}.{column} has no {field}"
                );
            }
        }
    }
}

/// @verify=ARCHPK.20 (ARCH-PRINCIPLES PU3.5)
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_data_catalogue_equals_the_migrated_database() {
    let f = arch::fixture().await;
    let listed = arch::ok(&f.running, "data.catalog_list", json!({}), None).await;
    let mut catalogued = BTreeSet::new();
    for entry in rows(&listed, "tables") {
        let table = text(entry, "table");
        let read = arch::ok(
            &f.running,
            "data.catalog_get",
            json!({"table": table}),
            None,
        )
        .await;
        for column in rows(&read, "columns") {
            catalogued.insert(format!("{table}.{}", text(column, "name")));
        }
    }
    // The migration ledger is sqlx's own table, not application data.
    let migrated: BTreeSet<String> = sqlx::query_scalar::<_, String>(
        "SELECT c.relname || '.' || a.attname
           FROM pg_attribute a JOIN pg_class c ON c.oid = a.attrelid
          WHERE c.relnamespace = 'public'::regnamespace AND c.relkind IN ('r', 'p')
            AND a.attnum > 0 AND NOT a.attisdropped AND c.relname <> '_sqlx_migrations'",
    )
    .fetch_all(&f.pg.super_pool)
    .await
    .expect("read the migrated columns")
    .into_iter()
    .collect();
    assert!(!migrated.is_empty(), "the database has no tables");
    let undescribed: Vec<_> = migrated.difference(&catalogued).collect();
    let absent: Vec<_> = catalogued.difference(&migrated).collect();
    assert!(
        undescribed.is_empty() && absent.is_empty(),
        "not in the catalogue: {undescribed:?}; not in the database: {absent:?}"
    );

    let (status, refused) = arch::call(
        &f.running,
        "data.catalog_get",
        json!({"table": "business_capability"}),
        None,
    )
    .await;
    assert_eq!(status, 404, "the retired table is catalogued: {refused}");
}

/// The elements that the product reports as drawn on no view.
async fn undrawn(running: &support::Running, model_id: &str) -> Vec<Value> {
    let read = arch::ok(
        running,
        "models.gaps",
        json!({ "model_id": model_id }),
        None,
    )
    .await;
    rows(&read, "gaps")
        .iter()
        .filter(|gap| gap["code"] == "undrawn_element")
        .map(|gap| gap["element_id"].clone())
        .collect()
}

/// @verify=ARCHPK.21 (ARCH-PRINCIPLES PU3.2)
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn both_principle_views_draw_every_principle() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let document = parse(PRINCIPLES);
    let stored = store(&running, &document).await;
    for view in rows(&document, "views") {
        draw(&running, &document, &stored, view).await;
    }
    arch::created(
        &running,
        "models.publish",
        json!({ "id": stored.model_id }),
        Some(&format!("\"{}\"", stored.version)),
    )
    .await;

    let graph = snapshot(&pg, &seeded, &stored.model_id).await;
    let principles: BTreeMap<Uuid, &str> = graph
        .elements
        .iter()
        .filter(|element| element.kind == "principle")
        .map(|element| (element.id, element.name.as_str()))
        .collect();
    assert_eq!(principles.len(), 33, "{principles:?}");
    assert_eq!(graph.views.len(), 2, "derivation and realization");
    for view in &graph.views {
        let drawn: BTreeSet<Uuid> = view
            .objects
            .iter()
            .filter_map(|object| object.element_id)
            .collect();
        let missing: Vec<&str> = principles
            .iter()
            .filter(|(id, _)| !drawn.contains(id))
            .map(|(_, name)| *name)
            .collect();
        assert!(
            missing.is_empty(),
            "{} does not draw {missing:?}",
            view.name
        );
    }
    assert_eq!(
        undrawn(&running, &stored.model_id).await,
        Vec::<Value>::new()
    );

    // The control: the product names an element that no view draws.
    let extra = arch::created(
        &running,
        "model_elements.create",
        json!({ "model_id": stored.model_id, "kind": "principle", "name": "Not drawn" }),
        None,
    )
    .await;
    assert_eq!(
        undrawn(&running, &stored.model_id).await,
        [extra["id"].clone()]
    );
}
