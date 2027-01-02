//! conveyor#3147 (C-U1) P2 — the database is the truth: the 24 active catalogue capabilities are
//! tenant rows created and published through the existing capability actions; there is no
//! catalogue seed file or importer; `capabilities.get` returns the catalogue links.
//!
//! `cargo test -p conveyor-actions --test capability_catalogue`.

mod support;

use std::path::PathBuf;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn fresh_running() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

async fn approve_gate(running: &support::Running, gate: &str, target: &str) -> Uuid {
    let (status, body) = running
        .invoke(
            "approvals.request",
            TOKEN,
            json!({
                "gate": gate,
                "kind": "human_approval",
                "target": target,
                "description": format!("{gate} on {target}"),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "open the {gate} gate: {body}");
    let id = output(&body)["id"]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .unwrap_or_else(|| panic!("the approval id: {body}"));
    let (status, decided) = running
        .invoke(
            "approvals.decide",
            support::REVIEWER,
            json!({"approval_id": id, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "approve the {gate} gate: {decided}");
    id
}

async fn domain_ids(running: &support::Running) -> std::collections::HashMap<String, String> {
    let (status, body) = running
        .invoke(
            "capability_domains.list",
            TOKEN,
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    output(&body)
        .as_array()
        .expect("the domain list")
        .iter()
        .map(|row| (text(row, "code"), text(row, "id")))
        .collect()
}

struct CatalogueDefinition {
    code: &'static str,
    domain: &'static str,
    label: &'static str,
    owner_role: &'static str,
    stages: &'static [&'static str],
    goals: &'static [&'static str],
    principles: &'static [&'static str],
}

const CATALOGUE: [CatalogueDefinition; 24] = [
    CatalogueDefinition {
        code: "C-01",
        domain: "programme_benefits",
        label: "Portfolio and programme management",
        owner_role: "SRO, BCM, programme manager",
        stages: &["ST-01", "ST-03"],
        goals: &["GO-09", "GO-12"],
        principles: &["AP-16", "AP-18"],
    },
    CatalogueDefinition {
        code: "C-02",
        domain: "strategy_architecture",
        label: "Enterprise architecture design (ADM)",
        owner_role: "programme architect; Board chair",
        stages: &["ST-02"],
        goals: &["GO-09", "GO-01"],
        principles: &["AP-11", "AP-15", "AP-17", "AP-20"],
    },
    CatalogueDefinition {
        code: "C-03",
        domain: "delivery_operations",
        label: "Project delivery",
        owner_role: "project manager; PM job",
        stages: &["ST-03"],
        goals: &["GO-09", "GO-04"],
        principles: &["AP-02", "AP-18"],
    },
    CatalogueDefinition {
        code: "C-04",
        domain: "delivery_operations",
        label: "Work-package completion",
        owner_role: "bound job; implementer seat",
        stages: &["ST-04"],
        goals: &["GO-03", "GO-01"],
        principles: &["AP-02", "AP-03", "AP-15"],
    },
    CatalogueDefinition {
        code: "C-05",
        domain: "organisation_governance",
        label: "Decision forums",
        owner_role: "meeting chair; governance_body",
        stages: &["ST-03"],
        goals: &["GO-01", "GO-09"],
        principles: &["AP-03", "AP-17"],
    },
    CatalogueDefinition {
        code: "C-06",
        domain: "organisation_governance",
        label: "Accountability assignment (RACI)",
        owner_role: "accountable seat (RACI A); position holder",
        stages: &["ST-03"],
        goals: &["GO-01", "GO-09"],
        principles: &["AP-03"],
    },
    CatalogueDefinition {
        code: "C-07",
        domain: "measurement_data",
        label: "Measurement and improvement",
        owner_role: "quality manager; kata owner",
        stages: &["ST-05", "ST-06", "ST-07", "ST-08"],
        goals: &["GO-06", "GO-05"],
        principles: &["AP-04", "AP-09", "AP-10"],
    },
    CatalogueDefinition {
        code: "C-08",
        domain: "platform_tools",
        label: "Tool governance",
        owner_role: "toolkit owner per service",
        stages: &["ST-04"],
        goals: &["GO-07"],
        principles: &["AP-19", "AP-20", "AP-11"],
    },
    CatalogueDefinition {
        code: "C-09",
        domain: "delivery_operations",
        label: "Software delivery",
        owner_role: "development job; release gate",
        stages: &["ST-04", "ST-07"],
        goals: &["GO-05", "GO-03"],
        principles: &["AP-06", "AP-17", "AP-20"],
    },
    CatalogueDefinition {
        code: "C-10",
        domain: "market_content",
        label: "Marketing",
        owner_role: "M4 accountable seat",
        stages: &["ST-09", "ST-10", "ST-11", "ST-12", "ST-13"],
        goals: &["GO-08"],
        principles: &["AP-01", "AP-03", "AP-14"],
    },
    CatalogueDefinition {
        code: "C-11",
        domain: "market_content",
        label: "Sales",
        owner_role: "accountable seat (R-H12); sales role",
        stages: &["ST-13", "ST-14"],
        goals: &["GO-08"],
        principles: &["AP-03"],
    },
    CatalogueDefinition {
        code: "C-12",
        domain: "market_content",
        label: "Content production",
        owner_role: "M5A/M5T/M5V/ASSET seat",
        stages: &["ST-11"],
        goals: &["GO-08"],
        principles: &["AP-08", "AP-19", "AP-20"],
    },
    CatalogueDefinition {
        code: "C-13",
        domain: "market_content",
        label: "Content analysis",
        owner_role: "M5B seat",
        stages: &["ST-11"],
        goals: &["GO-08"],
        principles: &["AP-04", "AP-14"],
    },
    CatalogueDefinition {
        code: "C-14",
        domain: "market_content",
        label: "Website review and redesign",
        owner_role: "M5C seat",
        stages: &["ST-10"],
        goals: &["GO-08"],
        principles: &["AP-14", "AP-20"],
    },
    CatalogueDefinition {
        code: "C-15",
        domain: "market_content",
        label: "Web presence",
        owner_role: "W1 seat",
        stages: &["ST-12"],
        goals: &["GO-08", "GO-10"],
        principles: &["AP-14", "AP-15", "AP-20"],
    },
    CatalogueDefinition {
        code: "C-16",
        domain: "measurement_data",
        label: "Knowledge and memory",
        owner_role: "knowledge owner; T8 job",
        stages: &["ST-06", "ST-04"],
        goals: &["GO-06", "GO-01"],
        principles: &["AP-04", "AP-11", "AP-15"],
    },
    CatalogueDefinition {
        code: "C-17",
        domain: "platform_tools",
        label: "Agent integration",
        owner_role: "A1/channel owner",
        stages: &["ST-04"],
        goals: &["GO-11", "GO-12"],
        principles: &["AP-01", "AP-19", "AP-20"],
    },
    CatalogueDefinition {
        code: "C-18",
        domain: "strategy_architecture",
        label: "Strategy and motivation modelling",
        owner_role: "programme architect",
        stages: &["ST-01", "ST-02", "ST-09"],
        goals: &["GO-09", "GO-01"],
        principles: &["AP-11", "AP-15", "AP-17"],
    },
    CatalogueDefinition {
        code: "C-19",
        domain: "strategy_architecture",
        label: "Architecture governance and compliance",
        owner_role: "Architecture Board",
        stages: &["ST-02"],
        goals: &["GO-01"],
        principles: &["AP-03", "AP-11", "AP-17", "AP-18"],
    },
    CatalogueDefinition {
        code: "C-20",
        domain: "strategy_architecture",
        label: "Capability-based planning",
        owner_role: "programme manager + programme architect",
        stages: &["ST-01", "ST-02"],
        goals: &["GO-09", "GO-04"],
        principles: &["AP-09", "AP-16", "AP-17", "AP-18"],
    },
    CatalogueDefinition {
        code: "C-21",
        domain: "programme_benefits",
        label: "Benefits realisation management",
        owner_role: "BCM owns; SRO accepts realisation",
        stages: &["ST-01", "ST-04"],
        goals: &["GO-04", "GO-01"],
        principles: &["AP-04", "AP-15", "AP-16"],
    },
    CatalogueDefinition {
        code: "C-22",
        domain: "measurement_data",
        label: "Data architecture and ownership",
        owner_role: "data owner/steward",
        stages: &["ST-02", "ST-08"],
        goals: &["GO-02", "GO-12", "GO-01"],
        principles: &["AP-11", "AP-13", "AP-15", "AP-16"],
    },
    CatalogueDefinition {
        code: "C-23",
        domain: "measurement_data",
        label: "Research",
        owner_role: "accountable seat (R-H12); research lead",
        stages: &["ST-06", "ST-08"],
        goals: &["GO-03", "GO-09"],
        principles: &["AP-04", "AP-14", "AP-15"],
    },
    CatalogueDefinition {
        code: "C-24",
        domain: "organisation_governance",
        label: "HR staffing",
        owner_role: "accountable seat (R-H12); HR desk owner",
        stages: &["ST-03"],
        goals: &["GO-09"],
        principles: &["AP-01", "AP-03"],
    },
];

fn active_codes() -> Vec<&'static str> {
    let mut codes: Vec<&'static str> = CATALOGUE.iter().map(|def| def.code).collect();
    codes.sort();
    codes
}

async fn create_and_publish(
    running: &support::Running,
    domain_id: &str,
    def: &CatalogueDefinition,
    projects: Vec<String>,
) -> (String, i64) {
    let (status, body) = running
        .invoke(
            "capabilities.create",
            TOKEN,
            json!({
                "code": def.code,
                "label": def.label,
                "description": format!("{} — {}", def.code, def.label),
                "domain_id": domain_id,
                "status": "draft",
                "meta": {
                    "catalogue_id": "business",
                    "catalogue_version": "2026-12-19",
                    "owner_role": def.owner_role,
                    "value_streams": def.stages,
                    "goals": def.goals,
                    "principles": def.principles,
                    "projects": projects,
                },
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "capabilities.create {}: {body}", def.code);
    let id = text(output(&body), "id");
    let version = output(&body)["version"].as_i64().expect("create version");
    let approval = approve_gate(running, "capabilities.publish", &id).await;
    let (status, published) = running
        .invoke_approved(
            "capabilities.publish",
            TOKEN,
            json!({"capability_id": id}),
            Some(&format!("\"{version}\"")),
            approval,
        )
        .await;
    assert_eq!(
        status, 200,
        "capabilities.publish {}: {published}",
        def.code
    );
    let out = output(&published);
    assert_eq!(
        text(out, "status"),
        "active",
        "{} is active: {published}",
        def.code
    );
    (id, out["version"].as_i64().expect("published version"))
}

/// scenario id CU1.8
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_24_active_capabilities_are_created_and_published_through_the_actions() {
    let (_pg, running, _seeded) = fresh_running().await;
    let domains = domain_ids(&running).await;
    assert_eq!(
        domains.len(),
        7,
        "the tenant has the seven default domains: {domains:?}"
    );

    let mut ids = Vec::new();
    for def in &CATALOGUE {
        let domain_id = domains
            .get(def.domain)
            .unwrap_or_else(|| panic!("the domain {} exists", def.domain));
        let (id, _) = create_and_publish(&running, domain_id, def, Vec::new()).await;
        ids.push((def.code, id, def.domain));
    }
    assert_eq!(ids.len(), 24, "24 active catalogue capabilities");

    let (status, body) = running
        .invoke(
            "capabilities.list",
            TOKEN,
            json!({"limit": 200}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = output(&body)["items"].as_array().expect("items");
    assert_eq!(
        items.len(),
        24,
        "exactly the 24 active catalogue rows: {body}"
    );
    let mut codes: Vec<&str> = items
        .iter()
        .filter_map(|row| row["code"].as_str())
        .collect();
    codes.sort_unstable();
    assert_eq!(codes, active_codes());
    for row in items {
        let code = text(row, "code");
        let def = CATALOGUE
            .iter()
            .find(|def| def.code == code)
            .unwrap_or_else(|| panic!("unexpected code {code}"));
        assert_eq!(row["status"], "active", "{code} is active: {row}");
        let expected_domain = domains[def.domain].clone();
        assert_eq!(
            row["domain_id"].as_str(),
            Some(expected_domain.as_str()),
            "{code} sits in {}",
            def.domain
        );
        assert_eq!(
            row["meta"]["catalogue_id"], "business",
            "{code} carries meta.catalogue_id='business': {row}"
        );
        assert_eq!(
            row["meta"]["owner_role"], def.owner_role,
            "{code} carries its owner role"
        );
    }

    // C-11 is an active catalogue row since M3 opened on 2026-12-27 (DEC-M3-DEFERRAL).
    let (status, body) = running
        .invoke(
            "capabilities.get",
            TOKEN,
            json!({"code": "C-11"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "C-11 is an active row: {body}");
    assert_eq!(output(&body)["code"], "C-11");
}

/// scenario id CU1.9
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_tenant_edit_through_update_survives_and_no_seed_path_overwrites_it() {
    let (pg, running, _seeded) = fresh_running().await;
    let domains = domain_ids(&running).await;
    let def = &CATALOGUE[0];
    let (id, version) = create_and_publish(&running, &domains[def.domain], def, Vec::new()).await;

    let (status, updated) = running
        .invoke(
            "capabilities.update",
            TOKEN,
            json!({
                "capability_id": id,
                "status": "draft",
                "label": "Portfolio and programme management — tenant edit",
                "meta": {
                    "catalogue_id": "business",
                    "catalogue_version": "2026-12-19",
                    "owner_role": "Tenant accountable owner",
                    "value_streams": def.stages,
                    "goals": def.goals,
                    "principles": def.principles,
                    "projects": [],
                },
            }),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "capabilities.update: {updated}");
    let edited_version = output(&updated)["version"].as_i64().expect("edit version");
    assert_eq!(edited_version, version + 1);

    let (status, got) = running
        .invoke(
            "capabilities.get",
            TOKEN,
            json!({"code": def.code}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "capabilities.get after edit: {got}");
    assert_eq!(
        output(&got)["label"],
        "Portfolio and programme management — tenant edit",
        "the tenant edit survives the read"
    );
    assert_eq!(
        output(&got)["meta"]["owner_role"],
        "Tenant accountable owner",
        "the edited metadata survives"
    );

    // The only other seed path in the tree is the 20-row agent-capability vocabulary; it writes
    // no C-ID rows and must not overwrite a tenant's catalogue row.
    conveyor_store::seed::seed_catalogue(&pg.runtime, Some("dev-a"))
        .await
        .expect("the agent-capability seed still runs");
    let (status, after_seed) = running
        .invoke(
            "capabilities.get",
            TOKEN,
            json!({"code": def.code}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{after_seed}");
    assert_eq!(
        output(&after_seed)["label"],
        "Portfolio and programme management — tenant edit",
        "no seed path overwrites the tenant's catalogue row"
    );
    assert_eq!(
        output(&after_seed)["meta"]["owner_role"],
        "Tenant accountable owner"
    );
    assert_eq!(
        output(&after_seed)["version"],
        edited_version,
        "no seed path bumps or rewrites the row"
    );
}

/// scenario id CU1.7
/// scenario id CU1.10
#[test]
fn no_catalogue_seed_or_importer_exists_and_the_agent_vocabulary_stays_separate() {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let seed_dir = manifest.join("../../seed");
    assert!(
        !seed_dir.join("capability-catalogue.json").exists(),
        "no seed/capability-catalogue.json exists (the database is the truth, R-12/R-14)"
    );

    let raw = std::fs::read_to_string(seed_dir.join("capability.json"))
        .expect("seed/capability.json is present");
    let document: Value = serde_json::from_str(&raw).expect("seed/capability.json parses");
    let rows = document["capabilities"]
        .as_array()
        .expect("capabilities array");
    assert_eq!(rows.len(), 20, "the agent-capability vocabulary is 20 rows");
    let source_note = document["source_note"].as_str().expect("source_note");
    assert!(
        source_note.contains("20") && !source_note.contains("18 capability"),
        "source_note names 20 rows: {source_note}"
    );
    for row in rows {
        let code = row["code"].as_str().expect("a capability code");
        assert!(
            !code.starts_with("C-"),
            "the agent vocabulary carries no catalogue C-ID: {code}"
        );
        assert!(
            row["meta"].get("catalogue_id").is_none(),
            "{code} carries no catalogue_id"
        );
    }
    assert!(
        !raw.contains("catalogue_id"),
        "seed/capability.json stays separate from the catalogue"
    );

    let export = conveyor_store::seed::capability_export().expect("the embedded seed parses");
    assert_eq!(export.capabilities.len(), 20);
    for row in &export.capabilities {
        assert!(!row.code.starts_with("C-"), "{} is not a C-ID", row.code);
        assert!(
            row.meta.get("catalogue_id").is_none(),
            "{} carries no catalogue_id",
            row.code
        );
    }

    // No catalogue importer branch exists in the store's capability module.
    let source = std::fs::read_to_string(manifest.join("../../crates/store/src/capability.rs"))
        .expect("capability store source");
    assert!(
        !source.contains("capability-catalogue"),
        "no catalogue seed importer path exists in crates/store/src/capability.rs"
    );
    assert!(
        !source.contains("catalogue_id"),
        "import_capability_tx has no catalogue branch"
    );
}

/// scenario id CU1.11
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn capabilities_get_returns_the_catalogue_links_for_an_active_row() {
    let (pg, running, seeded) = fresh_running().await;
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, 'PROJ-C01', 'C-01 delivery')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert a project link");
    let domains = domain_ids(&running).await;
    let def = CATALOGUE
        .iter()
        .find(|def| def.code == "C-01")
        .expect("C-01");
    let (_id, _version) = create_and_publish(
        &running,
        &domains[def.domain],
        def,
        vec![project_id.to_string()],
    )
    .await;

    let (status, body) = running
        .invoke(
            "capabilities.get",
            TOKEN,
            json!({"code": "C-01"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "capabilities.get C-01: {body}");
    let out = output(&body);
    assert_eq!(out["code"], "C-01");
    assert_eq!(out["domain"]["code"], "programme_benefits");
    assert_eq!(out["catalogue"]["catalogue_id"], "business");
    assert_eq!(out["catalogue"]["owner_role"], def.owner_role);
    let strings = |value: &Value| -> Vec<String> {
        value
            .as_array()
            .expect("an array")
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect()
    };
    assert_eq!(
        strings(&out["catalogue"]["value_stream_stages"]),
        def.stages
            .iter()
            .map(|s| (*s).to_owned())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        strings(&out["catalogue"]["goals"]),
        def.goals
            .iter()
            .map(|s| (*s).to_owned())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        strings(&out["catalogue"]["principles"]),
        def.principles
            .iter()
            .map(|s| (*s).to_owned())
            .collect::<Vec<_>>()
    );
    let projects = out["catalogue"]["projects"]
        .as_array()
        .expect("project links");
    assert_eq!(projects.len(), 1, "one resolved project link: {out}");
    assert_eq!(projects[0]["id"], project_id.to_string());
    assert_eq!(projects[0]["key"], "PROJ-C01");
    assert_eq!(projects[0]["name"], "C-01 delivery");
    assert_eq!(projects[0]["status"], "active");
}
