//! conveyor#3147 (C-U1) P3 — `capabilities.portfolio`: the capability catalogue as the planning
//! and reporting unit, measured by the frozen fixture set with its version pin
//! (`fixtures/capability_portfolio_v1.json`, noise band N/A per R-12).
//!
//! `cargo test -p conveyor-actions --test capability_portfolio`.

mod support;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const FIXTURE: &str = include_str!("fixtures/capability_portfolio_v1.json");

#[derive(serde::Deserialize)]
struct DomainSeed {
    id: String,
    code: String,
    label: String,
}

#[derive(serde::Deserialize)]
struct ProgrammeSeed {
    id: String,
    name: String,
}

#[derive(serde::Deserialize)]
struct ProjectSeed {
    id: String,
    key: String,
    name: String,
    status: String,
}

#[derive(serde::Deserialize)]
struct CapabilitySeed {
    id: String,
    code: String,
    label: String,
    domain_code: String,
    meta: Value,
}

#[derive(serde::Deserialize)]
struct ContractSeed {
    id: String,
    project_id: String,
    kind: String,
    phase_code: String,
    title: String,
    status: String,
}

#[derive(serde::Deserialize)]
struct BenefitSeed {
    id: String,
    reference: String,
    status: String,
    project_id: Option<String>,
    capabilities: Vec<String>,
}

#[derive(serde::Deserialize)]
struct BenefitLinkSeed {
    benefit_id: String,
    capability_ref: String,
}

#[derive(serde::Deserialize)]
struct RunSeed {
    id: String,
    project_id: String,
}

#[derive(serde::Deserialize)]
struct ProofSeed {
    id: String,
    subject_type: String,
    subject_id: String,
    spec_name: String,
    verdict: String,
    certificate: String,
    facts: String,
    key: String,
}

#[derive(serde::Deserialize)]
struct TraceLinkSeed {
    id: String,
    from_type: String,
    from_id: String,
    to_type: String,
    to_id: String,
    kind: String,
}

#[derive(serde::Deserialize)]
struct Fixture {
    schema_version: String,
    domains: Vec<DomainSeed>,
    programme: ProgrammeSeed,
    projects: Vec<ProjectSeed>,
    capabilities: Vec<CapabilitySeed>,
    contracts: Vec<ContractSeed>,
    benefits: Vec<BenefitSeed>,
    benefit_links: Vec<BenefitLinkSeed>,
    runs: Vec<RunSeed>,
    proofs: Vec<ProofSeed>,
    trace_links: Vec<TraceLinkSeed>,
    expected: Value,
}

fn uuid(raw: &str) -> Uuid {
    Uuid::parse_str(raw).unwrap_or_else(|error| panic!("{raw:?} is not a uuid: {error}"))
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

/// scenario id CU1.12
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn capabilities_portfolio_aggregates_by_c_id_and_reports_unlinked_items() {
    let fixture: Fixture = serde_json::from_str(FIXTURE).expect("the frozen fixture parses");
    assert_eq!(
        fixture.schema_version, "capability-portfolio/v1",
        "the fixture's version pin matches the action output schema"
    );

    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let tenant = seeded.tenant_id;

    // The frozen fixture set: seven domains, one programme, three projects, three active
    // catalogue capabilities, three contracts, four benefits (one linked by benefit_link), one
    // run, two evidence certificates (one linked by subject project, one unlinked) and one
    // trace link. Every id is fixed by the fixture, so the expected output is exact.
    for domain in &fixture.domains {
        sqlx::query(
            "INSERT INTO capability_domain (id, tenant_id, code, label)
             VALUES ($1, $2, $3, $4)",
        )
        .bind(uuid(&domain.id))
        .bind(tenant)
        .bind(&domain.code)
        .bind(&domain.label)
        .execute(&pg.super_pool)
        .await
        .expect("insert a fixture domain");
    }
    sqlx::query("INSERT INTO programme (id, tenant_id, name) VALUES ($1, $2, $3)")
        .bind(uuid(&fixture.programme.id))
        .bind(tenant)
        .bind(&fixture.programme.name)
        .execute(&pg.super_pool)
        .await
        .expect("insert the fixture programme");
    for project in &fixture.projects {
        sqlx::query(
            "INSERT INTO project (id, tenant_id, key, name, status)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(uuid(&project.id))
        .bind(tenant)
        .bind(&project.key)
        .bind(&project.name)
        .bind(&project.status)
        .execute(&pg.super_pool)
        .await
        .expect("insert a fixture project");
    }
    let domains_by_code: std::collections::HashMap<&str, Uuid> = fixture
        .domains
        .iter()
        .map(|domain| (domain.code.as_str(), uuid(&domain.id)))
        .collect();
    for capability in &fixture.capabilities {
        let domain_id = domains_by_code
            .get(capability.domain_code.as_str())
            .unwrap_or_else(|| panic!("unknown domain {}", capability.domain_code));
        sqlx::query(
            "INSERT INTO capability (id, tenant_id, domain_id, code, label, status, meta)
             VALUES ($1, $2, $3, $4, $5, 'active', $6)",
        )
        .bind(uuid(&capability.id))
        .bind(tenant)
        .bind(*domain_id)
        .bind(&capability.code)
        .bind(&capability.label)
        .bind(&capability.meta)
        .execute(&pg.super_pool)
        .await
        .expect("insert a fixture capability");
    }
    for contract in &fixture.contracts {
        sqlx::query(
            "INSERT INTO architecture_contract
                 (id, tenant_id, project_id, kind, phase_code, title, status)
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(uuid(&contract.id))
        .bind(tenant)
        .bind(uuid(&contract.project_id))
        .bind(&contract.kind)
        .bind(&contract.phase_code)
        .bind(&contract.title)
        .bind(&contract.status)
        .execute(&pg.super_pool)
        .await
        .expect("insert a fixture contract");
    }
    for benefit in &fixture.benefits {
        sqlx::query(
            "INSERT INTO benefit_profile
                 (id, tenant_id, programme_id, reference, status, project_id, capabilities)
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(uuid(&benefit.id))
        .bind(tenant)
        .bind(uuid(&fixture.programme.id))
        .bind(&benefit.reference)
        .bind(&benefit.status)
        .bind(benefit.project_id.as_deref().map(uuid))
        .bind(json!(benefit.capabilities.clone()))
        .execute(&pg.super_pool)
        .await
        .expect("insert a fixture benefit");
    }
    for link in &fixture.benefit_links {
        sqlx::query(
            "INSERT INTO benefit_link
                 (tenant_id, programme_id, output_ref, capability_ref, operational_outcome,
                  benefit_id, strategic_objective)
             VALUES ($1, $2, 'OUT-04', $3, 'operational outcome', $4, 'strategic objective')",
        )
        .bind(tenant)
        .bind(uuid(&fixture.programme.id))
        .bind(&link.capability_ref)
        .bind(uuid(&link.benefit_id))
        .execute(&pg.super_pool)
        .await
        .expect("insert a fixture benefit link");
    }
    for run in &fixture.runs {
        sqlx::query(
            "INSERT INTO run (id, tenant_id, project_id, status)
             VALUES ($1, $2, $3, 'succeeded')",
        )
        .bind(uuid(&run.id))
        .bind(tenant)
        .bind(uuid(&run.project_id))
        .execute(&pg.super_pool)
        .await
        .expect("insert a fixture run");
    }
    let digest = "a".repeat(64);
    for proof in &fixture.proofs {
        sqlx::query(
            "INSERT INTO proof
                 (id, tenant_id, subject_type, subject_id, spec_name, spec_sha256,
                  facts_canonical, facts_sha256, lean_source, theorem, trust, verdict,
                  idempotency_key, certificate_sha256)
             VALUES ($1, $2, $3, $4, $5, $6, '{}', $7, 'theorem t : True := trivial', 't',
                     'kernel', $8, $9, $10)",
        )
        .bind(uuid(&proof.id))
        .bind(tenant)
        .bind(&proof.subject_type)
        .bind(uuid(&proof.subject_id))
        .bind(&proof.spec_name)
        .bind(&digest)
        .bind(&proof.facts)
        .bind(&proof.verdict)
        .bind(&proof.key)
        .bind(&proof.certificate)
        .execute(&pg.super_pool)
        .await
        .expect("insert a fixture proof");
    }
    for link in &fixture.trace_links {
        sqlx::query(
            "INSERT INTO trace_link (id, tenant_id, from_type, from_id, to_type, to_id, kind)
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(uuid(&link.id))
        .bind(tenant)
        .bind(&link.from_type)
        .bind(uuid(&link.from_id))
        .bind(&link.to_type)
        .bind(uuid(&link.to_id))
        .bind(&link.kind)
        .execute(&pg.super_pool)
        .await
        .expect("insert a fixture trace link");
    }

    let running = support::Running::start(&pg).await;
    let (status, body) = running
        .invoke("capabilities.portfolio", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "capabilities.portfolio: {body}");
    let got = output(&body);
    assert_eq!(
        got, &fixture.expected,
        "the portfolio read matches the frozen fixture exactly"
    );
}
