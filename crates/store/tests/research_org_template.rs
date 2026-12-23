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
