//! R12/R13 of the research capability (conveyor#3423): the research organisation template
//! installed into a tenant that already carries another industry template.
//!
//! `cargo test -p conveyor-store --test integration research_org_template`.

use crate::support;

use conveyor_store::seed_organisation::{
    seed_organisation, seed_research_activation, seed_research_organisation,
};

async fn member(db: &support::TestDb, tenant: uuid::Uuid, user: uuid::Uuid) {
    sqlx::query(
        "INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')
         ON CONFLICT (tenant_id, user_id) DO NOTHING",
    )
    .bind(tenant)
    .bind(user)
    .execute(&db.super_pool)
    .await
    .expect("seed membership");
}

/// Installing the research template into a tenant that already carries the
/// health-technology-assessment template creates the research departments under the research
/// industry (a colliding name like `evidence` stays distinct per industry) and places the
/// research jobs that have no shared job key in the research departments.
#[tokio::test]
async fn research_template_lands_in_its_own_industry_departments_over_hta() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "AHTAPol").await;
    member(&db, seeded.tenant, seeded.user).await;

    let hta = seed_organisation(&db.super_pool, Some("AHTAPol"))
        .await
        .expect("seed the HTA template");
    assert_eq!(hta.len(), 1);
    assert!(hta[0].1.created > 0, "the HTA template rows are created");

    let research = seed_research_organisation(&db.super_pool, "AHTAPol")
        .await
        .expect("install the research template");
    assert!(
        research.created > 0,
        "the research template rows are created"
    );

    // Two `evidence` departments: one for each industry.
    let departments: Vec<(String, String)> = sqlx::query_as(
        "SELECT d.name, i.key FROM department d
           JOIN industry i ON i.tenant_id = d.tenant_id AND i.id = d.industry_id
          WHERE d.tenant_id = $1
          ORDER BY i.key, d.name",
    )
    .bind(seeded.tenant)
    .fetch_all(&db.super_pool)
    .await
    .expect("list departments");
    assert!(
        departments
            .iter()
            .any(|(name, industry)| name == "evidence" && industry == "research"),
        "the research `evidence` department exists under the research industry: {departments:?}"
    );
    assert!(
        departments.iter().any(|(name, industry)| {
            name == "evidence" && industry == "health-technology-assessment"
        }),
        "the HTA `evidence` department stays under HTA: {departments:?}"
    );

    // Research jobs without a shared job key are placed in the research departments.
    let placed: Vec<(String, String)> = sqlx::query_as(
        "SELECT j.job_key, d.name FROM job_catalogue j
           JOIN job_department jd
             ON jd.tenant_id = j.tenant_id AND jd.job_id = j.id AND jd.is_primary
           JOIN department d ON d.tenant_id = jd.tenant_id AND d.id = jd.department_id
           JOIN industry i ON i.tenant_id = d.tenant_id AND i.id = d.industry_id
          WHERE j.tenant_id = $1 AND i.key = 'research'",
    )
    .bind(seeded.tenant)
    .fetch_all(&db.super_pool)
    .await
    .expect("list placements");
    for (job, department) in [
        ("methodologist", "synthesis"),
        ("statistician", "synthesis"),
        ("synthesis_author", "synthesis"),
        ("publication_manager", "output"),
        ("research_governance_owner", "research governance"),
    ] {
        assert!(
            placed
                .iter()
                .any(|(key, name)| key == job && name == department),
            "{job} is placed in the research {department} department: {placed:?}"
        );
    }
}

/// R15.5 — every research job has one vacant department-scoped seat and every research
/// department carries one RACI accountable row naming its lead seat; the AHTAPol template
/// seeds a research seat for each of its fourteen described jobs; the research toolkit seed
/// carries the R15 tools and stays draft.
#[tokio::test]
async fn research_template_seats_and_raci_cover_every_department() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-seats").await;
    member(&db, seeded.tenant, seeded.user).await;
    let counts = seed_research_organisation(&db.super_pool, "research-seats")
        .await
        .expect("install the research template");
    assert_eq!(
        counts.created, 37,
        "1 industry + 6 departments + 15 jobs + 15 seats"
    );
    assert_eq!(
        counts.releases_published, 15,
        "the fifteen described research jobs"
    );
    assert_eq!(counts.skipped, 0);

    // One vacant seat per research job, department-scoped.
    let seats: Vec<(String, String, Option<uuid::Uuid>)> = sqlx::query_as(
        "SELECT j.job_key, d.name, p.holder_user_id
           FROM position p
           JOIN job_catalogue j ON j.tenant_id = p.tenant_id AND j.id = p.job_id
           JOIN department d ON d.tenant_id = p.tenant_id AND d.id = p.department_id
           JOIN industry i ON i.tenant_id = d.tenant_id AND i.id = d.industry_id
          WHERE p.tenant_id = $1 AND i.key = 'research'
            AND p.chain = 'line' AND p.scope_kind = 'department'
          ORDER BY j.job_key",
    )
    .bind(seeded.tenant)
    .fetch_all(&db.super_pool)
    .await
    .expect("list the research seats");
    assert_eq!(seats.len(), 15, "one seat per research job: {seats:?}");
    assert!(
        seats.iter().all(|(_, _, holder)| holder.is_none()),
        "every seeded seat stays vacant: {seats:?}"
    );

    // Every research department has one RACI A naming its lead seat.
    let raci: Vec<(String, String)> = sqlx::query_as(
        "SELECT d.name, j.job_key
           FROM raci_assignment r
           JOIN department d ON d.id = r.subject_id AND d.tenant_id = r.tenant_id
           JOIN position p ON p.id = r.position_id AND p.tenant_id = r.tenant_id
           JOIN job_catalogue j ON j.id = p.job_id AND j.tenant_id = p.tenant_id
           JOIN industry i ON i.id = d.industry_id AND i.tenant_id = d.tenant_id
          WHERE r.tenant_id = $1 AND r.subject_kind = 'department' AND r.letter = 'A'
            AND i.key = 'research'
          ORDER BY d.name",
    )
    .bind(seeded.tenant)
    .fetch_all(&db.super_pool)
    .await
    .expect("list the research department RACI rows");
    assert_eq!(
        raci.len(),
        6,
        "every research department has one accountable: {raci:?}"
    );
    for expected in [
        ("research governance", "research_lead"),
        ("discovery", "information_specialist"),
        ("evidence", "systematic_reviewer"),
        ("synthesis", "methodologist"),
        ("legal", "legal_analyst"),
        ("output", "publication_manager"),
    ] {
        assert!(
            raci.iter()
                .any(|(department, job)| department == expected.0 && job == expected.1),
            "the {} department names its accountable seat {}: {raci:?}",
            expected.0,
            expected.1
        );
    }

    // The AHTAPol template seeds a research seat for each of its fourteen described jobs.
    let hta_tenant = support::seed_tenant(&db.super_pool, "AHTAPol").await;
    let hta = seed_organisation(&db.super_pool, Some("AHTAPol"))
        .await
        .expect("seed the HTA template");
    assert_eq!(hta.len(), 1);
    let hta_seats: i64 = sqlx::query_scalar(
        "SELECT count(*)
           FROM position p
           JOIN department d ON d.tenant_id = p.tenant_id AND d.id = p.department_id
           JOIN industry i ON i.tenant_id = d.tenant_id AND i.id = d.industry_id
          WHERE p.tenant_id = $1 AND i.key = 'health-technology-assessment'
            AND p.chain = 'line' AND p.scope_kind = 'department'",
    )
    .bind(hta_tenant.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count the AHTAPol seats");
    assert_eq!(hta_seats, 14, "one AHTAPol seat per described job");

    // The research toolkit stays draft and carries the R15 tools.
    let toolkit: serde_json::Value =
        serde_json::from_str(include_str!("../../../seed/toolkits/research.json"))
            .expect("the research toolkit parses");
    assert_eq!(toolkit["status"], "draft", "the toolkit stays draft");
    let actions: Vec<&str> = toolkit["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .filter_map(|tool| tool["action"].as_str())
        .collect();
    assert_eq!(actions.len(), 13, "thirteen research toolkit tools");
    for action in [
        "research.repo_capture",
        "research.guideline_register",
        "research.output_signoff",
    ] {
        assert!(
            actions.contains(&action),
            "{action} is a research toolkit tool"
        );
    }
}

/// R16-C — the business consumer installs the software tenant's own business research template:
/// the `strategy`, `marketing` and `sales` departments under the `software` industry, the
/// fifteen business research jobs placed in them, one vacant seat per job with the research
/// template's authority shape (the `research_lead` protocol lock and the legal-governance
/// seat's interpretation and ADR authorities), and the project RACI `A` naming the software
/// `research_lead` seat. Idempotent: a second activation creates nothing.
#[tokio::test]
async fn business_consumer_installs_the_software_business_research_template() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-business-template").await;
    member(&db, seeded.tenant, seeded.user).await;

    let first = seed_research_activation(&db.super_pool, "research-business-template", "business")
        .await
        .expect("activate the business consumer");
    assert_eq!(
        first.organisation_created, 34,
        "1 industry + 3 departments + 15 jobs + 15 vacant seats"
    );
    assert_eq!(
        first.packs_installed, 3,
        "the business profile's enabled packs"
    );
    let second = seed_research_activation(&db.super_pool, "research-business-template", "business")
        .await
        .expect("second activation");
    assert_eq!(
        second.organisation_created, 0,
        "a second activation creates no organisation row"
    );

    // Only the software industry is installed — no field-neutral research industry.
    let industries: Vec<String> =
        sqlx::query_scalar("SELECT key FROM industry WHERE tenant_id = $1 ORDER BY key")
            .bind(seeded.tenant)
            .fetch_all(&db.super_pool)
            .await
            .expect("list industries");
    assert_eq!(industries, ["software"], "only the software industry");

    let departments: Vec<(String, i32, bool)> = sqlx::query_as(
        "SELECT d.name, d.ordinal, d.is_primary
           FROM department d
           JOIN industry i ON i.tenant_id = d.tenant_id AND i.id = d.industry_id
          WHERE d.tenant_id = $1 AND i.key = 'software'
          ORDER BY d.ordinal",
    )
    .bind(seeded.tenant)
    .fetch_all(&db.super_pool)
    .await
    .expect("list software departments");
    assert_eq!(
        departments,
        vec![
            ("strategy".to_owned(), 6, false),
            ("marketing".to_owned(), 7, false),
            ("sales".to_owned(), 8, false),
        ],
        "the three business departments are the software industry's next ordinals"
    );

    let placements: Vec<(String, String)> = sqlx::query_as(
        "SELECT j.job_key, d.name
           FROM job_catalogue j
           JOIN job_department jd
             ON jd.tenant_id = j.tenant_id AND jd.job_id = j.id AND jd.is_primary
           JOIN department d ON d.tenant_id = jd.tenant_id AND d.id = jd.department_id
           JOIN industry i ON i.tenant_id = d.tenant_id AND i.id = d.industry_id
          WHERE j.tenant_id = $1 AND i.key = 'software'
          ORDER BY j.job_key",
    )
    .bind(seeded.tenant)
    .fetch_all(&db.super_pool)
    .await
    .expect("list business job placements");
    assert_eq!(placements.len(), 15, "fifteen business research jobs");
    for (key, department) in [
        ("research_lead", "strategy"),
        ("research_governance_owner", "strategy"),
        ("legal_governance_owner", "strategy"),
        ("methodologist", "strategy"),
        ("statistician", "strategy"),
        ("synthesis_author", "strategy"),
        ("information_specialist", "marketing"),
        ("screening_reviewer", "marketing"),
        ("systematic_reviewer", "marketing"),
        ("data_extractor", "marketing"),
        ("appraiser", "marketing"),
        ("terminology_curator", "marketing"),
        ("legal_analyst", "sales"),
        ("report_author", "sales"),
        ("publication_manager", "sales"),
    ] {
        assert!(
            placements
                .iter()
                .any(|(job, dept)| job == key && dept == department),
            "{key} is placed in the business {department} department: {placements:?}"
        );
    }

    // One vacant seat per business job, carrying the research template's authority shape.
    let seats: Vec<(String, String, Option<uuid::Uuid>)> = sqlx::query_as(
        "SELECT j.job_key, d.name, p.holder_user_id
           FROM position p
           JOIN job_catalogue j ON j.tenant_id = p.tenant_id AND j.id = p.job_id
           JOIN department d ON d.tenant_id = p.tenant_id AND d.id = p.department_id
           JOIN industry i ON i.tenant_id = d.tenant_id AND i.id = d.industry_id
          WHERE p.tenant_id = $1 AND i.key = 'software'
            AND p.chain = 'line' AND p.scope_kind = 'department'
          ORDER BY j.job_key",
    )
    .bind(seeded.tenant)
    .fetch_all(&db.super_pool)
    .await
    .expect("list the business seats");
    assert_eq!(
        seats.len(),
        15,
        "one seat per business research job: {seats:?}"
    );
    assert!(
        seats.iter().all(|(_, _, holder)| holder.is_none()),
        "every business seat stays vacant: {seats:?}"
    );
    let (research_lead_action, research_lead_allowed): (String, bool) = sqlx::query_as(
        "SELECT pa.action, pa.allowed
           FROM position_authority pa
           JOIN position p ON p.id = pa.position_id AND p.tenant_id = pa.tenant_id
           JOIN job_catalogue j ON j.id = p.job_id AND j.tenant_id = p.tenant_id
           JOIN industry i ON i.id = j.industry_id AND i.tenant_id = j.tenant_id
          WHERE pa.tenant_id = $1 AND i.key = 'software' AND j.job_key = 'research_lead'",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("the business research lead authority row");
    assert!(research_lead_allowed);
    assert_eq!(research_lead_action, "research.protocol_lock");
    let legal_rows: i64 = sqlx::query_scalar(
        "SELECT count(*)
           FROM position_authority pa
           JOIN position p ON p.id = pa.position_id AND p.tenant_id = pa.tenant_id
           JOIN job_catalogue j ON j.id = p.job_id AND j.tenant_id = p.tenant_id
           JOIN industry i ON i.id = j.industry_id AND i.tenant_id = j.tenant_id
          WHERE pa.tenant_id = $1 AND i.key = 'software'
            AND j.job_key = 'legal_governance_owner' AND pa.allowed
            AND pa.action IN ('research.interpretation_accept', 'research.regulatory_adr_accept')",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count the legal-governance authority rows");
    assert_eq!(legal_rows, 2);

    // The project's RACI A names the software research_lead seat.
    let (job_key, industry_key, holder): (String, String, Option<uuid::Uuid>) = sqlx::query_as(
        "SELECT j.job_key, i.key, p.holder_user_id
           FROM raci_assignment r
           JOIN position p ON p.id = r.position_id AND p.tenant_id = r.tenant_id
           JOIN job_catalogue j ON j.id = p.job_id AND j.tenant_id = p.tenant_id
           JOIN industry i ON i.id = j.industry_id AND i.tenant_id = j.tenant_id
           JOIN project pr ON pr.id = r.subject_id AND pr.tenant_id = r.tenant_id
          WHERE r.tenant_id = $1 AND r.subject_kind = 'project' AND r.letter = 'A'
            AND pr.key = 'research-business'",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("the business project's RACI A row");
    assert_eq!(job_key, "research_lead");
    assert_eq!(industry_key, "software");
    assert!(holder.is_none());
}

/// R18-C — the computer-science consumer installs the software tenant's own R&D/engineering
/// research template: the `research_engineering` department under the `software` industry with
/// the fifteen research jobs and one vacant seat per job; a second activation creates nothing.
///
/// @verify=R18.3 the cs consumer activation creates the software `research_engineering`
/// department and its 15 research seats, and installs only the software industry.
#[tokio::test]
async fn cs_consumer_installs_the_software_research_engineering_template() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-cs-template").await;
    member(&db, seeded.tenant, seeded.user).await;

    let first = seed_research_activation(&db.super_pool, "research-cs-template", "cs")
        .await
        .expect("activate the cs consumer");
    assert_eq!(
        first.organisation_created, 32,
        "1 industry + 1 department + 15 jobs + 15 vacant seats"
    );
    let second = seed_research_activation(&db.super_pool, "research-cs-template", "cs")
        .await
        .expect("second activation");
    assert_eq!(
        second.organisation_created, 0,
        "a second activation creates no organisation row"
    );
    let industries: Vec<String> =
        sqlx::query_scalar("SELECT key FROM industry WHERE tenant_id = $1 ORDER BY key")
            .bind(seeded.tenant)
            .fetch_all(&db.super_pool)
            .await
            .expect("list industries");
    assert_eq!(industries, ["software"], "only the software industry");
    let departments: Vec<(String, i32)> = sqlx::query_as(
        "SELECT d.name, d.ordinal
           FROM department d
           JOIN industry i ON i.tenant_id = d.tenant_id AND i.id = d.industry_id
          WHERE d.tenant_id = $1 AND i.key = 'software'
          ORDER BY d.ordinal",
    )
    .bind(seeded.tenant)
    .fetch_all(&db.super_pool)
    .await
    .expect("list software departments");
    assert_eq!(
        departments,
        vec![("research_engineering".to_owned(), 9)],
        "the software R&D/engineering research department"
    );
    let seats: i64 = sqlx::query_scalar(
        "SELECT count(*)
           FROM position p
           JOIN department d ON d.tenant_id = p.tenant_id AND d.id = p.department_id
           JOIN industry i ON i.tenant_id = d.tenant_id AND i.id = d.industry_id
          WHERE p.tenant_id = $1 AND i.key = 'software' AND d.name = 'research_engineering'
            AND p.holder_user_id IS NULL",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count the CS research seats");
    assert_eq!(seats, 15, "one vacant seat per research job");
}
