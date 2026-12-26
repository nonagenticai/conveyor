//! R16-C of the research capability (conveyor#3423): the business research organisation
//! template in the software tenant, the research/AHTAPol grant completion, the AHTAPol
//! publication sign-off authority rows and the profile/starter conformance the audit found.
//!
//! `cargo test -p conveyor-store --test integration research_r16_seed`.

use crate::support;

use conveyor_store::seed_organisation::{
    BUSINESS_DEPARTMENTS, BUSINESS_INDUSTRY, BUSINESS_RESEARCH_JOB_KEYS, seed_research_activation,
};
use serde_json::Value;
use std::collections::BTreeSet;

const ORGANISATION: &str = include_str!("../../../seed/organisation.json");

fn organisation() -> Value {
    serde_json::from_str(ORGANISATION).expect("seed/organisation.json parses")
}

/// Every `research.*` action registered by the actions crate (`name = "research.…"` attributes
/// across `crates/actions/src`).
fn registered_research_actions() -> BTreeSet<String> {
    fn walk(dir: &std::path::Path, out: &mut BTreeSet<String>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().and_then(|ext| ext.to_str()) == Some("rs") {
                let text = std::fs::read_to_string(&path).unwrap_or_default();
                let mut rest = text.as_str();
                while let Some(idx) = rest.find("name = \"research.") {
                    let after = &rest[idx + "name = \"".len()..];
                    let Some(end) = after.find('"') else {
                        break;
                    };
                    out.insert(after[..end].to_owned());
                    rest = &after[end + 1..];
                }
            }
        }
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../actions/src");
    let mut out = BTreeSet::new();
    walk(&root, &mut out);
    assert!(
        out.len() >= 90,
        "the research actions were parsed: {}",
        out.len()
    );
    out
}

fn business_jobs_scope(job: &Value) -> bool {
    let industry = job["industry"].as_str().unwrap_or_default();
    let key = job["key"].as_str().unwrap_or_default();
    industry == BUSINESS_INDUSTRY && BUSINESS_RESEARCH_JOB_KEYS.contains(&key)
}

fn research_or_hta_scope(job: &Value) -> bool {
    matches!(
        job["industry"].as_str().unwrap_or_default(),
        "research" | "health-technology-assessment"
    )
}

/// R16-C — every `research.*` grant on the research, AHTAPol and business research jobs names
/// a registered action; the human-only `research.dedupe_resolve` is not granted; every business
/// research job mirrors the field-neutral research template job's grant list.
#[test]
fn research_grants_name_registered_actions_and_human_only_actions_stay_withheld() {
    let doc = organisation();
    let registered = registered_research_actions();
    let jobs = doc["jobs"].as_array().expect("jobs");
    let mut checked = 0_usize;
    let mut research_union = BTreeSet::new();
    for job in jobs {
        if !research_or_hta_scope(job) && !business_jobs_scope(job) {
            continue;
        }
        checked += 1;
        let key = job["key"].as_str().unwrap_or_default();
        let industry = job["industry"].as_str().unwrap_or_default();
        let grants = job["definition"]["grants"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        let mut ops = BTreeSet::new();
        for grant in &grants {
            let op = grant["op"].as_str().expect("grant op");
            assert!(
                ops.insert(op.to_owned()),
                "{industry}/{key}: duplicate grant {op}"
            );
            if op.starts_with("research.") {
                assert!(
                    registered.contains(op),
                    "{industry}/{key}: grant {op} is not a registered research action"
                );
            }
            assert!(
                grant["max_side_effect"].is_string(),
                "{industry}/{key}: grant {op} names its ceiling"
            );
        }
        assert!(
            !ops.contains("research.dedupe_resolve"),
            "{industry}/{key}: the human-only dedupe resolve is not granted to an agent job"
        );
        if industry == "research" {
            research_union.extend(ops);
        }
    }
    assert!(
        checked >= 44,
        "research, AHTAPol and business jobs are checked: {checked}"
    );
    for action in [
        "research.pack_install",
        "research.profile_create",
        "research.search_run",
        "research.repo_capture",
        "research.guideline_register",
        "research.dedupe_run",
        "research.evidence_snapshot",
        "research.object_revise",
        "research.screen_stages",
        "research.import_create",
        "research.media_transcript",
    ] {
        assert!(
            research_union.contains(action),
            "the research template grants {action} across its jobs"
        );
    }

    // Business research jobs mirror the research template job's grants exactly.
    let research_jobs: std::collections::BTreeMap<&str, &Value> = jobs
        .iter()
        .filter(|job| job["industry"] == "research")
        .map(|job| (job["key"].as_str().unwrap_or_default(), job))
        .collect();
    let business: Vec<&Value> = jobs.iter().filter(|job| business_jobs_scope(job)).collect();
    assert_eq!(
        business.len(),
        BUSINESS_RESEARCH_JOB_KEYS.len(),
        "every business research job has a row"
    );
    for job in business {
        let key = job["key"].as_str().unwrap_or_default();
        let template = research_jobs
            .get(key)
            .unwrap_or_else(|| panic!("the field-neutral {key} job exists"));
        assert_eq!(
            job["definition"]["grants"], template["definition"]["grants"],
            "{key}: the business job mirrors the research template grants"
        );
    }
}

/// R16-C — the business profile's `role_mappings` name the software departments the seed
/// organisation actually places the business research jobs in.
#[test]
fn business_role_mappings_resolve_to_seeded_software_departments_and_jobs() {
    let definition = conveyor_store::seed_organisation::business_research_profile_definition();
    let mappings = definition["role_mappings"]
        .as_object()
        .expect("role_mappings");
    assert_eq!(mappings.len(), BUSINESS_RESEARCH_JOB_KEYS.len());
    let doc = organisation();
    let jobs = doc["jobs"].as_array().expect("jobs");
    for key in BUSINESS_RESEARCH_JOB_KEYS {
        let mapping = mappings
            .get(key)
            .unwrap_or_else(|| panic!("role_mappings maps {key}"));
        assert_eq!(mapping["industry"], BUSINESS_INDUSTRY);
        let department = mapping["department"].as_str().expect("department");
        assert!(BUSINESS_DEPARTMENTS.contains(&department));
        assert_eq!(mapping["job"], key);
        let job = jobs
            .iter()
            .find(|job| business_jobs_scope(job) && job["key"] == key)
            .unwrap_or_else(|| panic!("the business job {key} exists"));
        assert_eq!(
            job["department"], department,
            "{key} is mapped to the department the seed places it in"
        );
    }
    let departments: Vec<&Value> = doc["departments"]
        .as_array()
        .expect("departments")
        .iter()
        .filter(|row| row["industry"] == BUSINESS_INDUSTRY)
        .collect();
    assert_eq!(
        departments.len(),
        9,
        "five original + three business + one CS research_engineering department"
    );
    for name in BUSINESS_DEPARTMENTS {
        assert!(
            departments
                .iter()
                .any(|row| row["name"] == name && row["is_primary"] == false),
            "the software industry carries the non-primary {name} department"
        );
    }
}

/// R16-C — the AHTAPol seats carry the per-role publication sign-off authorities the profile's
/// `publication.role_authorities` names (clinical on hta_analyst, economic on health_economist
/// and biostatistician, legal governance behind the existing vacant-seat authority), and every
/// seeded authority action matches the `position_authority` action format (exactly one dot).
#[test]
fn ahtapol_positions_carry_publication_signoff_authorities() {
    let doc = organisation();
    let hta = conveyor_store::seed_organisation::ahtapol_hta_profile_definition();
    let authorities = hta["publication"]["role_authorities"]
        .as_object()
        .expect("publication.role_authorities");
    let clinical = authorities["clinical"]
        .as_str()
        .expect("clinical authority");
    let economic = authorities["economic"]
        .as_str()
        .expect("economic authority");
    let legal = authorities["legal_governance"]
        .as_str()
        .expect("legal-governance authority");
    assert_eq!(clinical, "research.output_signoff_clinical");
    assert_eq!(economic, "research.output_signoff_economic");
    assert_eq!(legal, "research.interpretation_accept");

    let positions = doc["positions"].as_array().expect("positions");
    let mut all_actions = BTreeSet::new();
    for position in positions {
        for row in position["authority"]
            .as_array()
            .cloned()
            .unwrap_or_default()
        {
            let action = row["action"].as_str().expect("authority action");
            let dots = action.matches('.').count();
            assert_eq!(
                dots, 1,
                "position_authority admits one dot: {action} ({})",
                position["title"]
            );
            all_actions.insert((
                position["industry"].as_str().unwrap_or_default().to_owned(),
                position["job"].as_str().unwrap_or_default().to_owned(),
                action.to_owned(),
            ));
        }
    }
    for (job, action) in [
        ("hta_analyst", clinical),
        ("health_economist", economic),
        ("biostatistician", economic),
        ("legal_governance_owner", legal),
    ] {
        assert!(
            all_actions.contains(&(
                "health-technology-assessment".to_owned(),
                job.to_owned(),
                action.to_owned()
            )),
            "{job} carries {action}"
        );
    }
}

/// R16-C — activating the business consumer in a fresh tenant installs the software business
/// template (no `research` industry), keeps every seat vacant and seeds the project's RACI `A`
/// on the software `research_lead` seat; a second run creates nothing.
#[tokio::test]
async fn business_activation_installs_software_business_template_once() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-r16-business").await;
    sqlx::query(
        "INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')
         ON CONFLICT (tenant_id, user_id) DO NOTHING",
    )
    .bind(seeded.tenant)
    .bind(seeded.user)
    .execute(&db.super_pool)
    .await
    .expect("seed membership");

    let first = seed_research_activation(&db.super_pool, "research-r16-business", "business")
        .await
        .expect("first business activation");
    assert_eq!(
        first.organisation_created, 34,
        "1 industry + 3 departments + 15 jobs + 15 vacant seats"
    );
    assert!(first.accountable_created, "the project RACI A is created");
    assert_eq!(first.packs_installed, 3, "enabled packs installed once");

    let second = seed_research_activation(&db.super_pool, "research-r16-business", "business")
        .await
        .expect("second business activation");
    assert_eq!(second.organisation_created, 0, "no second template row");
    assert!(!second.accountable_created, "no second RACI A");

    let industries: Vec<String> =
        sqlx::query_scalar("SELECT key FROM industry WHERE tenant_id = $1 ORDER BY key")
            .bind(seeded.tenant)
            .fetch_all(&db.super_pool)
            .await
            .expect("industries");
    assert_eq!(industries, [BUSINESS_INDUSTRY]);

    let vacant: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM position WHERE tenant_id = $1 AND holder_user_id IS NOT NULL",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count held seats");
    assert_eq!(vacant, 0, "every seeded seat is vacant");

    let job_key: String = sqlx::query_scalar(
        "SELECT j.job_key
           FROM raci_assignment r
           JOIN position p ON p.id = r.position_id AND p.tenant_id = r.tenant_id
           JOIN job_catalogue j ON j.id = p.job_id AND j.tenant_id = p.tenant_id
           JOIN project pr ON pr.id = r.subject_id AND pr.tenant_id = r.tenant_id
          WHERE r.tenant_id = $1 AND r.subject_kind = 'project' AND r.letter = 'A'
            AND pr.key = 'research-business'",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("the project RACI A");
    assert_eq!(job_key, "research_lead");
}

/// R16-C — every business research job row carries a non-empty definition and a limit budget,
/// so the business template compiles one release per described job.
#[test]
fn business_research_jobs_are_described_with_limits() {
    let doc = organisation();
    let jobs: Vec<&Value> = doc["jobs"]
        .as_array()
        .expect("jobs")
        .iter()
        .filter(|job| business_jobs_scope(job))
        .collect();
    assert_eq!(jobs.len(), 15);
    for job in jobs {
        let key = job["key"].as_str().unwrap_or_default();
        assert_eq!(job["status"], "active", "{key} is active");
        assert!(
            job["definition"]["grants"]
                .as_array()
                .is_some_and(|g| !g.is_empty()),
            "{key} declares grants"
        );
        assert!(
            job["definition"]["limits"]["cost_budget_usd"].is_number(),
            "{key} declares its resolver budget"
        );
    }
    let positions: Vec<&Value> = doc["positions"]
        .as_array()
        .expect("positions")
        .iter()
        .filter(|position| {
            position["industry"] == BUSINESS_INDUSTRY
                && BUSINESS_DEPARTMENTS
                    .contains(&position["department"].as_str().unwrap_or_default())
        })
        .collect();
    assert_eq!(positions.len(), 15, "one software seat per business job");
}
