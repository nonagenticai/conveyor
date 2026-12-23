//! R12/R13 of the research capability (conveyor#3423): the research organisation template
//! installed into a tenant that already carries another industry template.
//!
//! `cargo test -p conveyor-store --test integration research_org_template`.

use crate::support;

use conveyor_store::seed_organisation::{seed_organisation, seed_research_organisation};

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
