//! `migrate --seed` organisation import: the design site's organisation fixtures become real
//! rows (SPEC_V2 §4; T0 P4).
//!
//! The document is `seed/organisation.json`, transcribed from `docs/design/v2.js`'s
//! `F.industries|departments|jobs` fixtures and SPEC_V2 §4.6. It is an **image input**
//! (`include_str!`), so a publish must never rewrite it — a seed change is a repository PR, a
//! new image and a `migrate --seed` run.
//!
//! **Idempotent, precisely.** Natural keys are `(tenant, industry.key)`,
//! `(tenant, department.name)`, `(tenant, job_catalogue.job_key)` and "a job has at least one
//! release". A second run creates no row, bumps no version and leaves `updated_at` alone.
//!
//! Every tenant named in the document receives only its own rows: `nonagentic` gets the
//! software industry, its nine departments and fifty-seven jobs (thirty-six described, including
//! five architecture jobs, and twenty-one drafts); `AHTAPol` gets the
//! `health-technology-assessment` industry with its four departments and fourteen described
//! jobs (the nine research drafts activated with anatomy and five added: `research_lead`,
//! `data_extractor`, `appraiser`, `legal_analyst`, `legal_governance_owner`); `w2v` gets the
//! `media` industry with its five departments and ten draft jobs (SPEC_V2 §4.6, D60); `research`
//! gets the field-neutral `research` industry with its six departments and fifteen described
//! jobs (R1 of the research capability, conveyor#3423).
//!
//! **Seed-owned drafts become described, never the reverse.** A job row the seed already
//! created as an undescribed draft (empty `definition`) is upgraded — anatomy written, status
//! set to the document's, one release compiled — when the document now describes it. A tenant
//! that has written its own anatomy is never overwritten: the upgrade needs an empty
//! definition and a `draft` status. The second run changes nothing.
//!
//! **Positions.** The document's optional `positions` array seeds one department-scoped line
//! seat per entry — a seat, not a person: no holder is written, so the seat is vacant by
//! construction. Its `authority` rows are written only when the tenant has a member to record
//! as `updated_by` (the earliest member); a tenant with no member still gets the seat.
//!
//! **Installable template.** [`seed_research_organisation`] installs the same `research`
//! industry rows (departments, jobs, positions) into any named tenant on request — the
//! `migrate --research-organisation --tenant <slug>` path, never part of `--seed` for a tenant
//! that does not own the industry.
//!
//! No binding is seeded: a binding needs a real executor configuration (a process or an
//! agent), and inventing one would be the mock data pretending to be execution state.

use conveyor_domain::TenantId;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::actions::{NewDepartment, department_create};
use crate::organisation::{
    JobPatch, NewIndustry, NewJob, PlacementIn, industry_create_tx, job_activate_tx, job_create_tx,
    job_get_tx, job_release_publish_tx, job_update_tx,
};
use crate::positions::{NewAuthority, NewPosition, position_authority_set_tx, position_create_tx};
use crate::scope::begin_scoped;
use crate::seed::SeedError;
use crate::seed_programme::targets;

/// The checked-in organisation document.
pub const ORGANISATION_EXPORT: &str = include_str!("../../../seed/organisation.json");

/// The `research` industry template key — the rows [`seed_research_organisation`] installs into
/// any named tenant.
pub const RESEARCH_INDUSTRY: &str = "research";

/// The software industry key — the business consumer's research template lives in the software
/// tenant's `strategy`, `marketing` and `sales` departments (README §4.2).
pub const BUSINESS_INDUSTRY: &str = "software";

/// The AHTAPol health-technology-assessment industry key — the HTA profile's role mappings
/// point into its `evidence`, `health economics`, `assessment` and `guidelines` departments.
pub const AHTAPOL_HTA_INDUSTRY: &str = "health-technology-assessment";

/// The three software departments business research lives in (README §4.2).
pub const BUSINESS_DEPARTMENTS: [&str; 3] = ["strategy", "marketing", "sales"];

/// The software department computer-science research lives in (README §4.2: the software
/// tenant's R&D/engineering department; R18-C).
pub const CS_RESEARCH_DEPARTMENT: &str = "research_engineering";

/// The business research job keys placed in the software industry. Every business research job
/// mirrors the field-neutral `research` industry template's job of the same key.
pub const BUSINESS_RESEARCH_JOB_KEYS: [&str; 15] = [
    "research_lead",
    "research_governance_owner",
    "legal_governance_owner",
    "information_specialist",
    "screening_reviewer",
    "systematic_reviewer",
    "data_extractor",
    "appraiser",
    "methodologist",
    "statistician",
    "synthesis_author",
    "legal_analyst",
    "terminology_curator",
    "report_author",
    "publication_manager",
];

/// The document's top level.
#[derive(Debug, Deserialize)]
pub struct OrganisationExport {
    /// The document format; only `1` is accepted.
    pub version: u32,
    /// Every industry in the document, each naming its tenant.
    pub industries: Vec<IndustrySeed>,
    /// Every department, placed in one industry.
    pub departments: Vec<DepartmentSeed>,
    /// Every catalogue position.
    pub jobs: Vec<JobSeed>,
    /// Every seeded seat (a seat, not a person: no holder is written).
    #[serde(default)]
    pub positions: Vec<PositionSeed>,
}

/// One industry row the seed owns.
#[derive(Debug, Deserialize)]
pub struct IndustrySeed {
    /// Stable slug.
    pub key: String,
    /// Display name.
    pub name: String,
    /// The tenant slug this row belongs to (`nonagentic`, `AHTAPol`, `w2v`).
    pub tenant: String,
    /// A one-line note, stored in `meta.note`.
    #[serde(default)]
    pub note: Option<String>,
}

/// One department row the seed owns.
#[derive(Debug, Deserialize)]
pub struct DepartmentSeed {
    /// The seed's own key (department names are unique per tenant; this is the readable id).
    pub key: String,
    /// The name written to `department.name` (unique per tenant).
    pub name: String,
    /// The industry key it belongs to.
    pub industry: String,
    /// 1-based order inside the industry.
    pub ordinal: i32,
    /// The industry's primary department.
    pub is_primary: bool,
    /// The department's first work (documentation only; the table has no column for it).
    #[serde(default)]
    #[allow(dead_code)]
    pub first: Option<String>,
}

/// One catalogue position the seed owns.
#[derive(Debug, Deserialize)]
pub struct JobSeed {
    /// Stable job key (`^[a-z][a-z0-9_]{1,63}$`).
    pub key: String,
    /// Display title.
    pub title: String,
    /// The job family.
    pub family: String,
    /// The industry key.
    pub industry: String,
    /// The department name it is placed in.
    pub department: String,
    /// `draft | active`.
    pub status: String,
    /// The draft anatomy (§4.2), compiled into the release snapshot.
    #[serde(default)]
    pub definition: Value,
}

/// One seeded seat (a department-scoped line position, vacant by construction).
#[derive(Debug, Deserialize)]
pub struct PositionSeed {
    /// Display title of the seat.
    pub title: String,
    /// The industry key the seat's department belongs to.
    pub industry: String,
    /// The department name the seat serves (its scope row).
    pub department: String,
    /// The job key the seat is (its meta-role and authority base).
    pub job: String,
    /// The seat's authority rows.
    #[serde(default)]
    pub authority: Vec<AuthoritySeed>,
}

/// One `position_authority` row a seeded seat carries.
#[derive(Debug, Deserialize)]
pub struct AuthoritySeed {
    /// The action the row is about (`<plural>.<verb>`).
    pub action: String,
    /// The decision class within the action.
    pub decision_class: String,
    /// `true` grants; `false` withholds.
    pub allowed: bool,
    /// The largest effect a grant carries.
    #[serde(default)]
    pub max_effect: Option<String>,
}

/// What one organisation seed run did in one tenant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OrganisationCounts {
    /// Rows inserted (industries + departments + jobs + positions).
    pub created: i64,
    /// Rows already present.
    pub skipped: i64,
    /// Seed-owned draft jobs upgraded to the document's described anatomy.
    pub updated: i64,
    /// Releases compiled for jobs that had none.
    pub releases_published: i64,
    /// Position authority rows written on the seeded seats.
    pub authority_created: i64,
}

/// Parse the embedded document. A malformed document is a build-time error.
pub fn organisation_export() -> Result<OrganisationExport, SeedError> {
    let export: OrganisationExport = serde_json::from_str(ORGANISATION_EXPORT)
        .map_err(|error| SeedError::OrganisationDocument(error.to_string()))?;
    if export.version != 1 {
        return Err(SeedError::OrganisationDocument(format!(
            "unsupported version {}",
            export.version
        )));
    }
    Ok(export)
}

/// The rows the seed owns for one tenant: the industries it names (or the template industry it
/// installs) and the departments, jobs and positions placed in them.
struct TenantRows<'a> {
    industries: Vec<&'a IndustrySeed>,
    departments: Vec<&'a DepartmentSeed>,
    jobs: Vec<&'a JobSeed>,
    positions: Vec<&'a PositionSeed>,
    /// When set, every job row is placed in this department instead of the row's own
    /// `department` field (the CS template reuses the software job rows inside
    /// `research_engineering` — R18-C).
    job_department: Option<&'a str>,
}

impl<'a> TenantRows<'a> {
    fn for_tenant(export: &'a OrganisationExport, slug: &str) -> Self {
        let industries: Vec<&IndustrySeed> = export
            .industries
            .iter()
            .filter(|row| row.tenant == slug)
            .collect();
        Self::from_industries(export, industries)
    }

    fn for_industry(export: &'a OrganisationExport, industry_key: &str) -> Self {
        let industries: Vec<&IndustrySeed> = export
            .industries
            .iter()
            .filter(|row| row.key == industry_key)
            .collect();
        Self::from_industries(export, industries)
    }

    /// The business research template: the software industry's `strategy`, `marketing` and
    /// `sales` departments, the business research jobs placed in them and their seats. The
    /// software industry row itself is included so the template installs into a fresh tenant.
    fn for_business(export: &'a OrganisationExport) -> Self {
        let is_business_department = |name: &str| BUSINESS_DEPARTMENTS.contains(&name);
        let is_business_job = |key: &str| BUSINESS_RESEARCH_JOB_KEYS.contains(&key);
        let industries: Vec<&IndustrySeed> = export
            .industries
            .iter()
            .filter(|row| row.key == BUSINESS_INDUSTRY)
            .collect();
        let departments = export
            .departments
            .iter()
            .filter(|row| row.industry == BUSINESS_INDUSTRY && is_business_department(&row.name))
            .collect();
        let jobs = export
            .jobs
            .iter()
            .filter(|row| row.industry == BUSINESS_INDUSTRY && is_business_job(&row.key))
            .collect();
        let positions = export
            .positions
            .iter()
            .filter(|row| {
                row.industry == BUSINESS_INDUSTRY
                    && is_business_department(&row.department)
                    && is_business_job(&row.job)
            })
            .collect();
        Self {
            industries,
            departments,
            jobs,
            positions,
            job_department: None,
        }
    }

    /// The computer-science consumer's rows (R18-C): the software tenant's
    /// `research_engineering` department and the research job positions placed in it, reusing
    /// the software industry's research job rows.
    fn for_cs(export: &'a OrganisationExport) -> Self {
        let is_cs_department = |name: &str| name == CS_RESEARCH_DEPARTMENT;
        let is_business_job = |key: &str| BUSINESS_RESEARCH_JOB_KEYS.contains(&key);
        let industries: Vec<&IndustrySeed> = export
            .industries
            .iter()
            .filter(|row| row.key == BUSINESS_INDUSTRY)
            .collect();
        let departments = export
            .departments
            .iter()
            .filter(|row| row.industry == BUSINESS_INDUSTRY && is_cs_department(&row.name))
            .collect();
        let jobs = export
            .jobs
            .iter()
            .filter(|row| row.industry == BUSINESS_INDUSTRY && is_business_job(&row.key))
            .collect();
        let positions = export
            .positions
            .iter()
            .filter(|row| {
                row.industry == BUSINESS_INDUSTRY
                    && is_cs_department(&row.department)
                    && is_business_job(&row.job)
            })
            .collect();
        Self {
            industries,
            departments,
            jobs,
            positions,
            job_department: Some(CS_RESEARCH_DEPARTMENT),
        }
    }

    fn from_industries(export: &'a OrganisationExport, industries: Vec<&'a IndustrySeed>) -> Self {
        let owns = |industry: &str| industries.iter().any(|row| row.key == industry);
        let departments = export
            .departments
            .iter()
            .filter(|row| owns(&row.industry))
            .collect();
        let jobs = export
            .jobs
            .iter()
            .filter(|row| owns(&row.industry))
            .collect();
        let positions = export
            .positions
            .iter()
            .filter(|row| owns(&row.industry))
            .collect();
        Self {
            industries,
            departments,
            jobs,
            positions,
            job_department: None,
        }
    }

    fn is_empty(&self) -> bool {
        self.industries.is_empty()
    }
}

/// A job the seed document describes: a non-empty definition object compiles a release.
fn is_described(job: &JobSeed) -> bool {
    job.definition
        .as_object()
        .is_some_and(|definition| !definition.is_empty())
}

/// Apply the organisation document to one tenant, or to every active tenant.
pub async fn seed_organisation(
    pool: &PgPool,
    tenant_slug: Option<&str>,
) -> Result<Vec<(String, OrganisationCounts)>, SeedError> {
    let export = organisation_export()?;
    let targets = targets(pool, tenant_slug).await?;
    let mut results = Vec::with_capacity(targets.len());
    for (tenant_id, slug) in targets {
        let rows = TenantRows::for_tenant(&export, &slug);
        if rows.is_empty() {
            results.push((slug, OrganisationCounts::default()));
            continue;
        }
        let counts = apply_rows(pool, tenant_id, &rows).await?;
        results.push((slug, counts));
    }
    Ok(results)
}

/// Install the `research` industry template (departments, jobs, positions) into ONE named
/// tenant — the `migrate --research-organisation --tenant <slug>` path.
///
/// The template rows are the document's `research` industry rows, so the first-class research
/// tenant and a tenant that installs the template receive the same rows. Idempotent: a second
/// run creates nothing.
pub async fn seed_research_organisation(
    pool: &PgPool,
    tenant_slug: &str,
) -> Result<OrganisationCounts, SeedError> {
    let export = organisation_export()?;
    let (tenant_id, _) = targets(pool, Some(tenant_slug))
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| SeedError::UnknownTenant(tenant_slug.to_owned()))?;
    let rows = TenantRows::for_industry(&export, RESEARCH_INDUSTRY);
    if rows.is_empty() {
        return Err(SeedError::OrganisationDocument(format!(
            "the organisation document declares no {RESEARCH_INDUSTRY:?} industry template"
        )));
    }
    apply_rows(pool, tenant_id, &rows).await
}

/// Install the business research organisation template into ONE named tenant — the business
/// consumer's rows (README §4.2): the software industry's `strategy`, `marketing` and `sales`
/// departments, the business research jobs placed in them and their vacant seats. Idempotent: a
/// second run creates nothing.
pub async fn seed_business_research_organisation(
    pool: &PgPool,
    tenant_slug: &str,
) -> Result<OrganisationCounts, SeedError> {
    let export = organisation_export()?;
    let (tenant_id, _) = targets(pool, Some(tenant_slug))
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| SeedError::UnknownTenant(tenant_slug.to_owned()))?;
    let rows = TenantRows::for_business(&export);
    if rows.is_empty() {
        return Err(SeedError::OrganisationDocument(format!(
            "the organisation document declares no {BUSINESS_INDUSTRY:?} business research template"
        )));
    }
    apply_rows(pool, tenant_id, &rows).await
}

/// Install the computer-science consumer's research organisation (R18-C): the software tenant's
/// `research_engineering` department and its research positions, reusing the software research
/// job rows.
pub async fn seed_cs_research_organisation(
    pool: &PgPool,
    tenant_slug: &str,
) -> Result<OrganisationCounts, SeedError> {
    let export = organisation_export()?;
    let (tenant_id, _) = targets(pool, Some(tenant_slug))
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| SeedError::UnknownTenant(tenant_slug.to_owned()))?;
    let rows = TenantRows::for_cs(&export);
    if rows.is_empty() {
        return Err(SeedError::OrganisationDocument(format!(
            "the organisation document declares no {BUSINESS_INDUSTRY:?} computer-science research template"
        )));
    }
    apply_rows(pool, tenant_id, &rows).await
}

/// Apply one tenant's rows in one tenant-scoped transaction.
async fn apply_rows(
    pool: &PgPool,
    tenant_id: Uuid,
    rows: &TenantRows<'_>,
) -> Result<OrganisationCounts, SeedError> {
    let tenant = TenantId::from_uuid(tenant_id)?;
    let mut tx = begin_scoped(pool, tenant).await?;
    let mut counts = OrganisationCounts::default();

    let mut industry_ids: Vec<(String, Uuid)> = Vec::new();
    for industry in &rows.industries {
        let id = match industry_id(&mut tx, tenant_id, &industry.key).await? {
            Some(id) => {
                counts.skipped += 1;
                id
            }
            None => {
                let row = industry_create_tx(
                    &mut tx,
                    tenant,
                    &NewIndustry {
                        key: industry.key.clone(),
                        name: industry.name.clone(),
                        meta: json!({"note": industry.note}),
                    },
                )
                .await?;
                counts.created += 1;
                row.id
            }
        };
        industry_ids.push((industry.key.clone(), id));
    }

    // Departments and jobs are keyed by (industry, name/key): two industries in one tenant may
    // share a department name (`evidence`) or a job key, and a template must place its jobs in
    // its own industry's department and reuse its own industry's job row.
    let mut department_ids: Vec<(String, String, Uuid)> = Vec::new();
    for department in &rows.departments {
        let industry_id = *industry_ids
            .iter()
            .find(|(key, _)| key == &department.industry)
            .map(|(_, id)| id)
            .ok_or(SeedError::Missing("industry", "department placement"))?;
        let id =
            match department_id_by_name(&mut tx, tenant_id, &department.name, &department.industry)
                .await?
            {
                Some(id) => {
                    counts.skipped += 1;
                    id
                }
                None => {
                    let row = department_create(
                        &mut tx,
                        tenant,
                        &NewDepartment {
                            name: &department.name,
                            parent_id: None,
                            industry_id: Some(industry_id),
                            ordinal: Some(department.ordinal),
                            is_primary: department.is_primary,
                        },
                    )
                    .await?;
                    counts.created += 1;
                    row.id
                }
            };
        department_ids.push((department.industry.clone(), department.name.clone(), id));
    }

    let mut job_ids: Vec<(String, String, Uuid)> = Vec::new();
    for job in &rows.jobs {
        let industry_id = *industry_ids
            .iter()
            .find(|(key, _)| key == &job.industry)
            .map(|(_, id)| id)
            .ok_or(SeedError::Missing("industry", "job"))?;
        let placement_department = rows.job_department.unwrap_or(job.department.as_str());
        let department_id = *department_ids
            .iter()
            .find(|(industry, name, _)| industry == &job.industry && name == placement_department)
            .map(|(_, _, id)| id)
            .ok_or(SeedError::Missing("department", "job placement"))?;
        let described = is_described(job);
        let job_id = match job_id_by_key(&mut tx, tenant_id, industry_id, &job.key).await? {
            Some(id) => {
                counts.skipped += 1;
                // A seed-owned draft the document now describes is upgraded: anatomy written,
                // status set to the document's, one release compiled. A tenant that wrote its
                // own anatomy (or an already-described job) is never overwritten.
                if described {
                    let current = job_get_tx(&mut tx, tenant, id).await?;
                    let seed_owned_draft = current.status == "draft"
                        && current
                            .definition
                            .as_object()
                            .is_some_and(|definition| definition.is_empty());
                    if seed_owned_draft {
                        job_update_tx(
                            &mut tx,
                            tenant,
                            id,
                            current.version,
                            &JobPatch {
                                definition: Some(job.definition.clone()),
                                ..JobPatch::default()
                            },
                        )
                        .await?;
                        if job.status == "active" {
                            job_activate_tx(&mut tx, tenant, id).await?;
                        }
                        counts.updated += 1;
                    }
                }
                id
            }
            None => {
                let created = job_create_tx(
                    &mut tx,
                    tenant,
                    &NewJob {
                        job_key: job.key.clone(),
                        industry_id,
                        family: job.family.clone(),
                        title: job.title.clone(),
                        status: job.status.clone(),
                        definition: job.definition.clone(),
                        meta: json!({"source": "docs/design/v2.js + SPEC_V2 §4.6"}),
                        departments: vec![PlacementIn {
                            department_id,
                            ordinal: 1,
                            is_primary: true,
                        }],
                    },
                )
                .await?;
                counts.created += 1;
                created.id
            }
        };
        job_ids.push((job.industry.clone(), job.key.clone(), job_id));
        // Only a described job compiles a release: a draft catalogue row carries no anatomy,
        // so a release of `{}` would be a meaningless immutable artefact.
        if !described || release_exists(&mut tx, tenant_id, job_id).await? {
            continue;
        }
        job_release_publish_tx(&mut tx, tenant, job_id).await?;
        counts.releases_published += 1;
    }

    // Positions: a seat, not a person — no holder is written, so every seeded seat is vacant.
    let actor = seed_actor(&mut tx, tenant_id).await?;
    for position in &rows.positions {
        let department_id = *department_ids
            .iter()
            .find(|(industry, name, _)| {
                industry == &position.industry && name == &position.department
            })
            .map(|(_, _, id)| id)
            .ok_or(SeedError::Missing("department", "position scope"))?;
        let job_id = *job_ids
            .iter()
            .find(|(industry, key, _)| industry == &position.industry && key == &position.job)
            .map(|(_, _, id)| id)
            .ok_or(SeedError::Missing("job", "position"))?;
        let existing: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM position
              WHERE tenant_id = $1 AND chain = 'line' AND scope_kind = 'department'
                AND department_id = $2 AND job_id = $3 AND parent_position_id IS NULL",
        )
        .bind(tenant_id)
        .bind(department_id)
        .bind(job_id)
        .fetch_optional(&mut *tx)
        .await?;
        let position_id = match existing {
            Some(id) => {
                counts.skipped += 1;
                id
            }
            None => {
                let row = position_create_tx(
                    &mut tx,
                    tenant,
                    &NewPosition {
                        chain: "line".to_owned(),
                        scope_kind: "department".to_owned(),
                        department_id: Some(department_id),
                        portfolio_id: None,
                        value_stream_id: None,
                        programme_id: None,
                        tranche_id: None,
                        project_id: None,
                        team_id: None,
                        work_package_id: None,
                        capability_id: None,
                        job_id: Some(job_id),
                        parent_position_id: None,
                        holder_user_id: None,
                        binding_id: None,
                        title: position.title.clone(),
                        meta: json!({"source": "seed/organisation.json"}),
                    },
                )
                .await?;
                counts.created += 1;
                row.id
            }
        };
        // `position_authority.updated_by` is a member's app_user id; a tenant with no member
        // still gets the seat, and the authority rows follow when a member exists.
        let Some(actor) = actor else {
            continue;
        };
        for authority in &position.authority {
            let exists: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM position_authority
                                 WHERE tenant_id = $1 AND position_id = $2 AND action = $3
                                   AND decision_class = $4)",
            )
            .bind(tenant_id)
            .bind(position_id)
            .bind(&authority.action)
            .bind(&authority.decision_class)
            .fetch_one(&mut *tx)
            .await?;
            if exists {
                continue;
            }
            position_authority_set_tx(
                &mut tx,
                tenant,
                &NewAuthority {
                    position_id,
                    action: authority.action.clone(),
                    decision_class: authority.decision_class.clone(),
                    allowed: authority.allowed,
                    max_effect: authority.max_effect.clone(),
                },
                actor,
            )
            .await?;
            counts.authority_created += 1;
        }
    }

    // R11 (design §4.2): installing the research industry template also seeds the research
    // governance board's standing forum and its RACI accountable row. Both are idempotent and
    // the board starts `draft` — a seed never writes an approval or activates a board.
    if rows
        .industries
        .iter()
        .any(|row| row.key == RESEARCH_INDUSTRY)
    {
        seed_research_governance(&mut tx, tenant_id, &department_ids, &job_ids).await?;
    }

    tx.commit().await?;
    Ok(counts)
}

/// The research governance board's stable key (a `governance_body` row).
pub const RESEARCH_GOVERNANCE_BOARD_KEY: &str = "research_governance_board";

/// The standing forum type of the research governance board (a `meeting_type` row).
pub const RESEARCH_GOVERNANCE_MEETING_TYPE_KEY: &str = "research_governance_review";

/// The research department whose seat is accountable for the department's subjects.
const RESEARCH_GOVERNANCE_DEPARTMENT: &str = "research governance";

/// Seed the research governance board, its standing forum type and the RACI `A` over the
/// research governance department (R11, design §4.2).
///
/// Idempotent: each statement converges on the existing row. The board is created `draft`
/// (the table's default); activating it is the board's own approval, which no seed writes.
/// The RACI row names the department-scoped `research_lead` seat when the template created it
/// — the seat is vacant by construction, so an accountable exists with no holder until a tenant
/// seats one.
async fn seed_research_governance(
    conn: &mut PgConnection,
    tenant_id: Uuid,
    department_ids: &[(String, String, Uuid)],
    job_ids: &[(String, String, Uuid)],
) -> Result<(), SeedError> {
    if !department_ids.iter().any(|(industry, name, _)| {
        industry == RESEARCH_INDUSTRY && name == RESEARCH_GOVERNANCE_DEPARTMENT
    }) {
        return Ok(());
    }
    sqlx::query(
        "INSERT INTO meeting_type
             (tenant_id, key, name, purpose, quorum, decision_rule, status, version)
         VALUES ($1, $2, 'Research governance review',
                 'Standing forum of the research governance board: protocol lock and research gates',
                 1, 'chair', 'active', 1)
         ON CONFLICT (tenant_id, key, version) DO NOTHING",
    )
    .bind(tenant_id)
    .bind(RESEARCH_GOVERNANCE_MEETING_TYPE_KEY)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "INSERT INTO governance_body
             (tenant_id, kind, key, name, charter, commissioning_authority, meeting_type_key)
         VALUES ($1, 'other', $2, 'Research governance board', $3, $4, $5)
         ON CONFLICT (tenant_id, key) DO NOTHING",
    )
    .bind(tenant_id)
    .bind(RESEARCH_GOVERNANCE_BOARD_KEY)
    .bind(
        "Owns the research protocol, its lock, the methods/ethics gate and the \
         legal-governance seat; one accountable (RACI A) seat per research project.",
    )
    .bind("the research industry template")
    .bind(RESEARCH_GOVERNANCE_MEETING_TYPE_KEY)
    .execute(&mut *conn)
    .await?;
    // R15-E: every research department carries one RACI accountable row naming its lead seat —
    // the research governance department keeps `research_lead`, the other departments name
    // their principal seat (`information_specialist`, `systematic_reviewer`, `methodologist`,
    // `legal_analyst`, `publication_manager`). Every seat is vacant by construction, so an
    // accountable exists with no holder until a tenant seats one.
    for (department_name, job_key) in [
        (RESEARCH_GOVERNANCE_DEPARTMENT, "research_lead"),
        ("discovery", "information_specialist"),
        ("evidence", "systematic_reviewer"),
        ("synthesis", "methodologist"),
        ("legal", "legal_analyst"),
        ("output", "publication_manager"),
    ] {
        let Some(department_id) = department_ids
            .iter()
            .find(|(industry, name, _)| industry == RESEARCH_INDUSTRY && name == department_name)
            .map(|(_, _, id)| *id)
        else {
            continue;
        };
        let Some(job_id) = job_ids
            .iter()
            .find(|(industry, key, _)| industry == RESEARCH_INDUSTRY && key == job_key)
            .map(|(_, _, id)| *id)
        else {
            continue;
        };
        let seat: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM position
              WHERE tenant_id = $1 AND chain = 'line' AND scope_kind = 'department'
                AND department_id = $2 AND job_id = $3 AND parent_position_id IS NULL",
        )
        .bind(tenant_id)
        .bind(department_id)
        .bind(job_id)
        .fetch_optional(&mut *conn)
        .await?;
        let Some(position_id) = seat else {
            continue;
        };
        sqlx::query(
            "INSERT INTO raci_assignment (tenant_id, subject_kind, subject_id, letter, position_id)
             VALUES ($1, 'department', $2, 'A', $3)
             ON CONFLICT DO NOTHING",
        )
        .bind(tenant_id)
        .bind(department_id)
        .bind(position_id)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

/// The tenant's earliest member — the `updated_by` actor a seeded authority row records.
async fn seed_actor(conn: &mut PgConnection, tenant_id: Uuid) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT user_id FROM membership WHERE tenant_id = $1
          ORDER BY created_at, user_id LIMIT 1",
    )
    .bind(tenant_id)
    .fetch_optional(&mut *conn)
    .await
}

async fn industry_id(
    conn: &mut PgConnection,
    tenant_id: Uuid,
    key: &str,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar("SELECT id FROM industry WHERE tenant_id = $1 AND key = $2")
        .bind(tenant_id)
        .bind(key)
        .fetch_optional(&mut *conn)
        .await
}

/// A department, scoped to its industry: two industries in one tenant may share a department
/// name (`evidence`) or a job key, and a template must place its jobs in its own department.
async fn department_id_by_name(
    conn: &mut PgConnection,
    tenant_id: Uuid,
    name: &str,
    industry_key: &str,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT d.id FROM department d
           JOIN industry i ON i.tenant_id = d.tenant_id AND i.id = d.industry_id
          WHERE d.tenant_id = $1 AND d.name = $2 AND i.key = $3",
    )
    .bind(tenant_id)
    .bind(name)
    .bind(industry_key)
    .fetch_optional(&mut *conn)
    .await
}

/// A job catalogue row, scoped to its industry (migration 0268): two industries in one tenant
/// may carry the same job key, and a template must resolve its own industry's row.
async fn job_id_by_key(
    conn: &mut PgConnection,
    tenant_id: Uuid,
    industry_id: Uuid,
    key: &str,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT id FROM job_catalogue
          WHERE tenant_id = $1 AND industry_id = $2 AND job_key = $3",
    )
    .bind(tenant_id)
    .bind(industry_id)
    .bind(key)
    .fetch_optional(&mut *conn)
    .await
}

async fn release_exists(
    conn: &mut PgConnection,
    tenant_id: Uuid,
    job_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM job_release WHERE tenant_id = $1 AND job_id = $2)",
    )
    .bind(tenant_id)
    .bind(job_id)
    .fetch_one(&mut *conn)
    .await
}

// ── R7/R9-A: the seeded research profiles (the research capability, conveyor#3423) ──────

/// The tenant-scoped profile key of the legal research profile.
pub const LEGAL_RESEARCH_PROFILE_KEY: &str = "legal-research";
/// The tenant-scoped profile key of the business research profile (strategy/marketing/sales).
pub const BUSINESS_RESEARCH_PROFILE_KEY: &str = "business-research";
/// The tenant-scoped profile key of the AHTAPol health-technology-assessment profile.
pub const AHTAPOL_HTA_PROFILE_KEY: &str = "ahtapol-hta";
/// The tenant-scoped profile key of the computer science research profile.
pub const CS_RESEARCH_PROFILE_KEY: &str = "cs-research";

/// The three field profiles `migrate --research-profiles` installs (`R9.1`). The gated legal
/// profile keeps its own `--legal-research-profile` flag.
pub const RESEARCH_PROFILE_KEYS: [&str; 3] = [
    BUSINESS_RESEARCH_PROFILE_KEY,
    AHTAPOL_HTA_PROFILE_KEY,
    CS_RESEARCH_PROFILE_KEY,
];

/// What one research profile seed run did: `created` rows written, `skipped` already present.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LegalProfileCounts {
    /// The profile identity was created on this run.
    pub profile_created: bool,
    /// A version was written (and, when a member exists, activated) on this run.
    pub version_created: bool,
    /// An active version already existed and was left untouched.
    pub skipped: bool,
}

/// One seeded research profile: its identity and its version-1 definition.
#[derive(Clone, Debug)]
pub struct ResearchProfileSeedSpec {
    /// The tenant-scoped profile key.
    pub key: &'static str,
    /// Display name.
    pub name: &'static str,
    /// One-line description.
    pub description: &'static str,
    /// Free metadata stored on the profile identity.
    pub meta: Value,
    /// The version-1 definition.
    pub definition: Value,
}

/// The canonical English report headings a seeded profile template declares (the output
/// renderer's `headings` map: summary, protocol, corpus, observations, claims, analysis).
fn output_headings_en() -> Value {
    json!({
        "summary": "Summary",
        "protocol": "Protocol",
        "corpus": "Corpus",
        "observations": "Observations",
        "claims": "Claims",
        "analysis": "Analysis",
        "sources": "Sources"
    })
}

/// The canonical English report labels (the output renderer's `labels` map).
fn output_labels_en() -> Value {
    json!({
        "statement": "Statement",
        "kind": "Kind",
        "basis": "Basis",
        "interpretation_state": "Interpretation state",
        "content_hash": "Content hash",
        "language": "Language",
        "translation_status": "Translation status"
    })
}

/// The canonical Polish report headings for the bilingual HTA templates.
fn output_headings_pl() -> Value {
    json!({
        "summary": "Streszczenie",
        "protocol": "Protokół",
        "corpus": "Korpus",
        "observations": "Obserwacje",
        "claims": "Twierdzenia",
        "analysis": "Analiza",
        "sources": "Źródła"
    })
}

/// The canonical Polish report labels for the bilingual HTA templates.
fn output_labels_pl() -> Value {
    json!({
        "statement": "Twierdzenie",
        "kind": "Rodzaj",
        "basis": "Podstawa",
        "interpretation_state": "Stan interpretacji",
        "content_hash": "Hash treści",
        "language": "Język",
        "translation_status": "Status tłumaczenia",
        "claim": "Twierdzenie",
        "observation": "Obserwacja"
    })
}

/// The `legal-research` profile definition (version 1).
///
/// Legal research runs on the same kernel as every other field: legal source kinds, the claim
/// kinds and interpretation states under the interpretation ceiling (hard-capped at
/// `machine_proposed` while the legal-governance seat is vacant), the terminology-mapping
/// relation vocabulary and its confidence range, the rights/retention policy and the publication
/// dual-control requirement. It names no canonical regulatory entity: the regulatory model stays
/// behind the ADR + legal-governance seat gate (`crate::research_denylist`).
pub fn legal_research_profile_definition() -> Value {
    json!({
        "field": "legal",
        "source_kinds": [
            "statute", "regulation", "guideline", "case_law", "secondary",
            "journal_article", "preprint",
            // R18-B: the discovery/web resolver's own kinds (source_resolve emits these).
            "web_page", "report", "book", "book_chapter", "dataset", "standard"
        ],
        "claim_kinds": ["finding", "interpretation", "mapping"],
        "interpretation_states": ["machine_proposed", "non_authoritative_summary", "authoritative"],
        // The profile's ceiling is configuration; the vacancy rule caps the effective ceiling at
        // machine_proposed until a seated legal-governance holder (research.interpretation_accept)
        // exists, and only that holder may decide an interpretation above machine_proposed.
        "interpretation_ceiling": "authoritative",
        "appraisal_frameworks": ["applicability"],
        "allowed_transitions": {
            "protocol": ["draft->locked"],
            "corpus": ["open->sealed"],
            "observation": ["proposed->accepted", "proposed->rejected", "accepted->superseded"],
            "claim": ["proposed->accepted", "proposed->rejected", "accepted->superseded"],
            "output": ["prepared->compiled", "compiled->published"]
        },
        "gates": [
            "research.protocol.lock", "research.screening.complete",
            "research.observation.accept", "research.claim.accept", "research.output.publish"
        ],
        "question": {
            "normative_question": {"type": "string", "required": true},
            "jurisdiction": {"type": "string", "required": true},
            "as_of": {"type": "string", "required": false},
            "sources": {"type": "array", "required": false}
        },
        "eligibility": {
            "include": {"type": "array", "required": true},
            "exclude": {"type": "array", "required": true}
        },
        "extraction": {
            "schemas": {
                "legal_source": {
                    "additional": false,
                    "fields": {
                        "provision": {"type": "string", "required": true},
                        "quote": {"type": "string", "required": true},
                        "locator": {"type": "string", "required": true},
                        "jurisdiction": {"type": "string", "required": false}
                    }
                }
            }
        },
        "appraisal": {
            "schemas": {
                "applicability": {
                    "additional": false,
                    "fields": {
                        "relevance": {"type": "string", "required": true},
                        "authority": {"type": "string", "required": true}
                    }
                }
            }
        },
        "outcome": {
            "findings": {"type": "array", "required": true},
            "interpretations": {"type": "array", "required": false},
            "mappings": {"type": "array", "required": false}
        },
        "enabled_packs": ["appraisal", "terminology-mapping"],
        "enabled_methods": [],
        "terminology_bindings": {
            "relations": ["exact", "broader", "narrower", "related", "not_equivalent"],
            "methods": ["manual", "algorithmic", "dictionary", "embedding", "expert_panel"],
            "min_confidence": 0.0,
            "max_confidence": 1.0,
            "bilingual_review": false,
            "jurisdictions": ["international", "EU", "US", "UK", "PL"],
            "authority_types": ["statute", "regulation", "guideline", "case_law", "secondary"]
        },
        "rights": {
            "default_display": "restricted",
            "store": true,
            "process": true,
            "export": false,
            "redistribute": false
        },
        "retention": {
            "class": "tenant-lifetime",
            "source_documents": "tenant-lifetime",
            "interpretations": "permanent"
        },
        "publication": {
            "dual_control": true
        },
        "templates": {
            "default": {
                "title": "Legal research output",
                "locale": "en",
                "sections": ["summary", "findings", "interpretations", "mappings", "method", "sources"],
                "headings": output_headings_en(),
                "labels": output_labels_en()
            }
        }
    })
}

/// The `business-research` profile definition (version 1): strategy, marketing and sales
/// research over the same kernel — market, customer and competitor sources, finding and
/// recommendation claims, and the strategy brief / market scan templates.
pub fn business_research_profile_definition() -> Value {
    json!({
        "field": "business",
        "source_kinds": [
            "market_report", "customer_data", "competitor_source", "survey",
            "internal_document", "web_capture", "journal_article", "preprint",
            // R18-B: the discovery/web resolver's own kinds (source_resolve emits these).
            "web_page", "report", "book", "book_chapter", "dataset", "guideline", "standard"
        ],
        "claim_kinds": ["finding", "recommendation", "hypothesis"],
        "interpretation_states": ["machine_proposed"],
        "interpretation_ceiling": "machine_proposed",
        "appraisal_frameworks": ["applicability"],
        "screening": {
            "stages": ["title_abstract", "full_text"],
            "decisions": ["include", "exclude", "maybe", "uncertain"]
        },
        // Business research lives in the software tenant's strategy, marketing and sales
        // departments using the same jobs and procedures (README §4.2).
        "role_mappings": {
            "research_lead": {"industry": BUSINESS_INDUSTRY, "department": "strategy", "job": "research_lead"},
            "research_governance_owner": {"industry": BUSINESS_INDUSTRY, "department": "strategy", "job": "research_governance_owner"},
            "legal_governance_owner": {"industry": BUSINESS_INDUSTRY, "department": "strategy", "job": "legal_governance_owner"},
            "methodologist": {"industry": BUSINESS_INDUSTRY, "department": "strategy", "job": "methodologist"},
            "statistician": {"industry": BUSINESS_INDUSTRY, "department": "strategy", "job": "statistician"},
            "synthesis_author": {"industry": BUSINESS_INDUSTRY, "department": "strategy", "job": "synthesis_author"},
            "information_specialist": {"industry": BUSINESS_INDUSTRY, "department": "marketing", "job": "information_specialist"},
            "screening_reviewer": {"industry": BUSINESS_INDUSTRY, "department": "marketing", "job": "screening_reviewer"},
            "systematic_reviewer": {"industry": BUSINESS_INDUSTRY, "department": "marketing", "job": "systematic_reviewer"},
            "data_extractor": {"industry": BUSINESS_INDUSTRY, "department": "marketing", "job": "data_extractor"},
            "appraiser": {"industry": BUSINESS_INDUSTRY, "department": "marketing", "job": "appraiser"},
            "terminology_curator": {"industry": BUSINESS_INDUSTRY, "department": "marketing", "job": "terminology_curator"},
            "legal_analyst": {"industry": BUSINESS_INDUSTRY, "department": "sales", "job": "legal_analyst"},
            "report_author": {"industry": BUSINESS_INDUSTRY, "department": "sales", "job": "report_author"},
            "publication_manager": {"industry": BUSINESS_INDUSTRY, "department": "sales", "job": "publication_manager"}
        },
        "allowed_transitions": {
            "protocol": ["draft->locked"],
            "corpus": ["open->sealed"],
            "observation": ["proposed->accepted", "proposed->rejected", "accepted->superseded"],
            "claim": ["proposed->accepted", "proposed->rejected", "accepted->superseded"],
            "output": ["prepared->compiled", "compiled->published"]
        },
        "gates": [
            "research.protocol.lock", "research.screening.complete",
            "research.observation.accept", "research.claim.accept", "research.output.publish"
        ],
        "question": {
            "decision": {"type": "string", "required": true},
            "population": {"type": "string", "required": true},
            "offering": {"type": "string", "required": false},
            "comparator": {"type": "string", "required": false},
            "outcomes": {"type": "array", "required": true},
            "timeframe": {"type": "string", "required": false},
            "function": {"type": "string", "required": false},
            "market": {"type": "string", "required": false},
            "segment": {"type": "string", "required": false},
            "channel": {"type": "string", "required": false},
            "sales_motion": {"type": "string", "required": false}
        },
        "eligibility": {
            "include": {"type": "array", "required": true},
            "exclude": {"type": "array", "required": true}
        },
        "extraction": {
            "schemas": {
                "market_evidence": {
                    "additional": false,
                    "fields": {
                        "claim": {"type": "string", "required": true},
                        "metric": {"type": "string", "required": false},
                        "value": {"type": "number", "required": false},
                        "period": {"type": "string", "required": false}
                    }
                },
                "customer_evidence": {
                    "additional": false,
                    "fields": {
                        "segment": {"type": "string", "required": true},
                        "need": {"type": "string", "required": true},
                        "evidence": {"type": "string", "required": false}
                    }
                },
                "experiment_outcome": {
                    "additional": false,
                    "fields": {
                        "arm": {"type": "string", "required": true},
                        "metric": {"type": "string", "required": true},
                        "n": {"type": "number", "required": true},
                        "mean": {"type": "number", "required": true},
                        "sd": {"type": "number", "required": true},
                        "relative_lift": {"type": "number", "required": false}
                    }
                }
            }
        },
        "appraisal": {
            "schemas": {
                "applicability": {
                    "additional": false,
                    "fields": {
                        "relevance": {"type": "string", "required": true},
                        "confidence": {"type": "string", "required": true}
                    }
                }
            }
        },
        "outcome": {
            "findings": {"type": "array", "required": true},
            "recommendations": {"type": "array", "required": false},
            "risks": {"type": "array", "required": false},
            "market_outcomes": {"type": "array", "required": false},
            "sales_outcomes": {"type": "array", "required": false},
            "experiment_outcomes": {"type": "array", "required": false}
        },
        "enabled_packs": ["systematic-review", "appraisal", "market-research"],
        "enabled_methods": ["confidence_interval", "trend", "experiment"],
        "rights": {
            "default_display": "internal",
            "store": true,
            "process": true,
            "export": true,
            "redistribute": false
        },
        "retention": {
            "class": "tenant-lifetime",
            "source_documents": "tenant-lifetime"
        },
        "publication": {
            "dual_control": false
        },
        "templates": {
            "default": {
                "title": "Business research brief",
                "locale": "en",
                "sections": ["summary", "findings", "recommendations", "method", "sources"],
                "headings": output_headings_en(),
                "labels": output_labels_en()
            },
            "market_scan": {
                "title": "Market scan",
                "locale": "en",
                "sections": ["summary", "market", "competitors", "customers", "risks", "sources"],
                "headings": output_headings_en(),
                "labels": output_labels_en()
            }
        }
    })
}

/// The `ahtapol-hta` profile definition (version 1): health-technology assessment over the same
/// kernel — PICOTS questions and PRISMA screening, RoB/GRADE/AGREE/applicability appraisal,
/// economic-model inputs, bilingual Polish/English templates and dual-control sign-off
/// publication. Interpretations are capped at `non_authoritative_summary` (and at
/// `machine_proposed` while the legal-governance seat is vacant, per the kernel's vacancy rule).
pub fn ahtapol_hta_profile_definition() -> Value {
    json!({
        "field": "hta",
        "source_kinds": [
            "clinical_trial", "systematic_review", "guideline", "hta_report", "registry",
            "economic_model", "journal_article", "preprint",
            // R18-B: the discovery/web resolver's own kinds (source_resolve emits these).
            "web_page", "report", "book", "book_chapter", "dataset", "standard"
        ],
        "claim_kinds": ["finding", "recommendation", "interpretation", "mapping"],
        "interpretation_states": [
            "machine_proposed", "non_authoritative_summary", "authoritative"
        ],
        "interpretation_ceiling": "non_authoritative_summary",
        "screening_frameworks": ["picots", "prisma"],
        "screening": {
            "stages": ["title_abstract", "full_text"],
            "decisions": ["include", "exclude", "maybe", "uncertain"]
        },
        "appraisal_frameworks": [
            "rob", "grade", "agree", "applicability", "etd", "model_structure"
        ],
        // R17-A: the 14 AHTAPol HTA jobs map to the seeded departments they are placed in.
        "role_mappings": {
            "information_specialist": {"industry": AHTAPOL_HTA_INDUSTRY, "department": "evidence", "job": "information_specialist"},
            "screening_reviewer": {"industry": AHTAPOL_HTA_INDUSTRY, "department": "evidence", "job": "screening_reviewer"},
            "systematic_reviewer": {"industry": AHTAPOL_HTA_INDUSTRY, "department": "evidence", "job": "systematic_reviewer"},
            "data_extractor": {"industry": AHTAPOL_HTA_INDUSTRY, "department": "evidence", "job": "data_extractor"},
            "appraiser": {"industry": AHTAPOL_HTA_INDUSTRY, "department": "evidence", "job": "appraiser"},
            "health_economist": {"industry": AHTAPOL_HTA_INDUSTRY, "department": "health economics", "job": "health_economist"},
            "biostatistician": {"industry": AHTAPOL_HTA_INDUSTRY, "department": "health economics", "job": "biostatistician"},
            "hta_analyst": {"industry": AHTAPOL_HTA_INDUSTRY, "department": "assessment", "job": "hta_analyst"},
            "report_author": {"industry": AHTAPOL_HTA_INDUSTRY, "department": "assessment", "job": "report_author"},
            "research_lead": {"industry": AHTAPOL_HTA_INDUSTRY, "department": "assessment", "job": "research_lead"},
            "legal_analyst": {"industry": AHTAPOL_HTA_INDUSTRY, "department": "assessment", "job": "legal_analyst"},
            "guideline_methodologist": {"industry": AHTAPOL_HTA_INDUSTRY, "department": "guidelines", "job": "guideline_methodologist"},
            "terminology_curator": {"industry": AHTAPOL_HTA_INDUSTRY, "department": "guidelines", "job": "terminology_curator"},
            "legal_governance_owner": {"industry": AHTAPOL_HTA_INDUSTRY, "department": "guidelines", "job": "legal_governance_owner"}
        },
        "economic_model": {
            "required": true,
            "inputs": ["perspective", "time_horizon", "discount_rate", "cycle_length"],
            "uncertainty": ["deterministic", "probabilistic"]
        },
        "languages": ["pl", "en"],
        "allowed_transitions": {
            "protocol": ["draft->locked"],
            "corpus": ["open->sealed"],
            "observation": ["proposed->accepted", "proposed->rejected", "accepted->superseded"],
            "claim": ["proposed->accepted", "proposed->rejected", "accepted->superseded"],
            "output": ["prepared->compiled", "compiled->published"]
        },
        "gates": [
            "research.protocol.lock", "research.screening.complete",
            "research.observation.accept", "research.claim.accept", "research.output.publish"
        ],
        "question": {
            "population": {"type": "string", "required": true},
            "intervention": {"type": "string", "required": true},
            "comparator": {"type": "string", "required": false},
            "outcomes": {"type": "array", "required": true},
            "timing": {"type": "string", "required": false},
            "setting": {"type": "string", "required": false},
            "study_design": {"type": "array", "required": false}
        },
        "eligibility": {
            "include": {"type": "array", "required": true},
            "exclude": {"type": "array", "required": true}
        },
        "extraction": {
            "schemas": {
                "picots": {
                    "additional": false,
                    "fields": {
                        "population": {"type": "string", "required": true},
                        "intervention": {"type": "string", "required": true},
                        "comparator": {"type": "string", "required": false},
                        "outcomes": {"type": "array", "required": true},
                        "study_design": {"type": "array", "required": false},
                        "follow_up_months": {"type": "number", "required": false}
                    }
                },
                "hta_outcomes": {
                    "additional": false,
                    "fields": {
                        "outcome": {"type": "string", "required": true},
                        "effect_measure": {"type": "string", "required": true},
                        "value": {"type": "number", "required": true},
                        "ci_lower": {"type": "number", "required": false},
                        "ci_upper": {"type": "number", "required": false}
                    }
                },
                "guideline_extraction": {
                    "additional": false,
                    "fields": {
                        "guideline_title": {"type": "string", "required": true},
                        "issuer": {"type": "string", "required": true},
                        "recommendation_text": {"type": "string", "required": true},
                        "strength": {"type": "string", "required": false},
                        "evidence_level": {"type": "string", "required": false}
                    }
                },
                "economic_model_inputs": {
                    "additional": false,
                    "fields": {
                        "perspective": {"type": "string", "required": true},
                        "time_horizon": {"type": "string", "required": true},
                        "discount_rate": {"type": "number", "required": true},
                        "cycle_length": {"type": "number", "required": true},
                        "uncertainty": {"type": "string", "required": false}
                    }
                }
            }
        },
        "appraisal": {
            "schemas": {
                "rob": {
                    "additional": false,
                    "fields": {
                        "domain": {"type": "string", "required": true},
                        "judgement": {"type": "string", "required": true},
                        "rationale": {"type": "string", "required": false}
                    }
                },
                "grade": {
                    "additional": false,
                    "fields": {
                        "certainty": {"type": "string", "required": true},
                        "rationale": {"type": "string", "required": false}
                    }
                },
                "agree": {
                    "additional": false,
                    "fields": {
                        "domain": {"type": "string", "required": true},
                        "score": {"type": "number", "required": true}
                    }
                },
                "applicability": {
                    "additional": false,
                    "fields": {
                        "relevance": {"type": "string", "required": true},
                        "transferability": {"type": "string", "required": false}
                    }
                },
                "etd": {
                    "additional": false,
                    "fields": {
                        "domain": {"type": "string", "required": true},
                        "judgement": {"type": "string", "required": true},
                        "rationale": {"type": "string", "required": false}
                    }
                },
                "model_structure": {
                    "additional": false,
                    "fields": {
                        "component": {"type": "string", "required": true},
                        "structure": {"type": "string", "required": true},
                        "rationale": {"type": "string", "required": false}
                    }
                }
            }
        },
        "outcome": {
            "clinical_outcomes": {"type": "array", "required": true},
            "economic_outcomes": {"type": "array", "required": false},
            "recommendations": {"type": "array", "required": false}
        },
        "enabled_packs": [
            "systematic-review", "evidence-synthesis", "appraisal", "decision-modelling",
            "health-economics", "terminology-mapping", "guideline-intelligence"
        ],
        "enabled_methods": [
            "meta_analysis", "confidence_interval", "trend", "diagnostic_accuracy",
            "decision_tree", "markov_cohort", "cost_effectiveness",
            "budget_impact", "rate_meta", "probabilistic_analysis"
        ],
        "terminology_bindings": {
            "vocabularies": ["icd10", "icd11", "snomed", "atc"],
            "bilingual_review": true
        },
        "rights": {
            "default_display": "restricted",
            "store": true,
            "process": true,
            "export": false,
            "redistribute": false
        },
        "retention": {
            "class": "tenant-lifetime",
            "source_documents": "tenant-lifetime",
            "interpretations": "permanent"
        },
        "publication": {
            "dual_control": true,
            "signoff": ["clinical", "economic", "legal_governance"],
            // R16-C: each sign-off role names the `position_authority.action` a seated holder
            // must carry to decide the role's `research.output.signoff` approval.
            "role_authorities": {
                "clinical": "research.output_signoff_clinical",
                "economic": "research.output_signoff_economic",
                "legal_governance": "research.interpretation_accept"
            }
        },
        "templates": {
            "default": {
                "title": "Raport HTA",
                "locale": "pl",
                "sections": ["streszczenie", "metodyka", "wyniki", "dyskusja", "rekomendacje", "zrodla"],
                "headings": output_headings_pl(),
                "labels": output_labels_pl()
            },
            "hta_report_pl": {
                "title": "Raport HTA",
                "locale": "pl",
                "sections": ["streszczenie", "metodyka", "wyniki", "dyskusja", "rekomendacje", "zrodla"],
                "headings": output_headings_pl(),
                "labels": output_labels_pl()
            },
            "hta_report_en": {
                "title": "HTA report (English)",
                "locale": "en",
                "sections": ["summary", "methods", "results", "discussion", "recommendations", "sources"],
                "headings": output_headings_en(),
                "labels": output_labels_en()
            }
        }
    })
}

/// The `cs-research` profile definition (version 1): computer science research over the same
/// kernel — papers, preprints, repositories, datasets and benchmarks, with statistical,
/// formal, Lean 4 and experiment analysis engines.
pub fn cs_research_profile_definition() -> Value {
    json!({
        "field": "computer_science",
        "source_kinds": [
            "paper", "preprint", "journal_article", "repo", "dataset", "benchmark",
            // R18-B: the discovery/web resolver's own kinds (source_resolve emits these).
            "web_page", "report", "book", "book_chapter", "guideline", "standard"
        ],
        "claim_kinds": ["finding", "hypothesis", "recommendation"],
        "interpretation_states": ["machine_proposed"],
        "interpretation_ceiling": "machine_proposed",
        "appraisal_frameworks": ["applicability", "rob"],
        "analysis_engines": ["stats", "formal", "lean4", "experiment"],
        // R18-C: CS research lives in the software tenant's R&D/engineering department using
        // the same research jobs (README §4.2).
        "role_mappings": {
            "research_lead": {"industry": BUSINESS_INDUSTRY, "department": CS_RESEARCH_DEPARTMENT, "job": "research_lead"},
            "research_governance_owner": {"industry": BUSINESS_INDUSTRY, "department": CS_RESEARCH_DEPARTMENT, "job": "research_governance_owner"},
            "legal_governance_owner": {"industry": BUSINESS_INDUSTRY, "department": CS_RESEARCH_DEPARTMENT, "job": "legal_governance_owner"},
            "information_specialist": {"industry": BUSINESS_INDUSTRY, "department": CS_RESEARCH_DEPARTMENT, "job": "information_specialist"},
            "screening_reviewer": {"industry": BUSINESS_INDUSTRY, "department": CS_RESEARCH_DEPARTMENT, "job": "screening_reviewer"},
            "systematic_reviewer": {"industry": BUSINESS_INDUSTRY, "department": CS_RESEARCH_DEPARTMENT, "job": "systematic_reviewer"},
            "data_extractor": {"industry": BUSINESS_INDUSTRY, "department": CS_RESEARCH_DEPARTMENT, "job": "data_extractor"},
            "appraiser": {"industry": BUSINESS_INDUSTRY, "department": CS_RESEARCH_DEPARTMENT, "job": "appraiser"},
            "methodologist": {"industry": BUSINESS_INDUSTRY, "department": CS_RESEARCH_DEPARTMENT, "job": "methodologist"},
            "statistician": {"industry": BUSINESS_INDUSTRY, "department": CS_RESEARCH_DEPARTMENT, "job": "statistician"},
            "synthesis_author": {"industry": BUSINESS_INDUSTRY, "department": CS_RESEARCH_DEPARTMENT, "job": "synthesis_author"},
            "legal_analyst": {"industry": BUSINESS_INDUSTRY, "department": CS_RESEARCH_DEPARTMENT, "job": "legal_analyst"},
            "terminology_curator": {"industry": BUSINESS_INDUSTRY, "department": CS_RESEARCH_DEPARTMENT, "job": "terminology_curator"},
            "report_author": {"industry": BUSINESS_INDUSTRY, "department": CS_RESEARCH_DEPARTMENT, "job": "report_author"},
            "publication_manager": {"industry": BUSINESS_INDUSTRY, "department": CS_RESEARCH_DEPARTMENT, "job": "publication_manager"}
        },
        "allowed_transitions": {
            "protocol": ["draft->locked"],
            "corpus": ["open->sealed"],
            "observation": ["proposed->accepted", "proposed->rejected", "accepted->superseded"],
            "claim": ["proposed->accepted", "proposed->rejected", "accepted->superseded"],
            "output": ["prepared->compiled", "compiled->published"]
        },
        "gates": [
            "research.protocol.lock", "research.screening.complete",
            "research.observation.accept", "research.claim.accept", "research.output.publish"
        ],
        "question": {
            "problem": {"type": "string", "required": true},
            "hypothesis": {"type": "string", "required": true},
            "baselines": {"type": "array", "required": false},
            "datasets": {"type": "array", "required": false},
            "metrics": {"type": "array", "required": false}
        },
        "eligibility": {
            "include": {"type": "array", "required": true},
            "exclude": {"type": "array", "required": true}
        },
        "extraction": {
            "schemas": {
                "benchmark_result": {
                    "additional": false,
                    "fields": {
                        "dataset": {"type": "string", "required": true},
                        "model": {"type": "string", "required": true},
                        "metric": {"type": "string", "required": true},
                        "value": {"type": "number", "required": true},
                        "baseline": {"type": "number", "required": false}
                    }
                },
                "paper_claim": {
                    "additional": false,
                    "fields": {
                        "claim": {"type": "string", "required": true},
                        "evidence": {"type": "string", "required": true}
                    }
                },
                "repo_evidence": {
                    "additional": false,
                    "fields": {
                        "repo": {"type": "string", "required": true},
                        "commit": {"type": "string", "required": true},
                        "path": {"type": "string", "required": true},
                        "claim": {"type": "string", "required": true}
                    }
                }
            }
        },
        "appraisal": {
            "schemas": {
                "rob": {
                    "additional": false,
                    "fields": {
                        "bias_risk": {"type": "string", "required": true},
                        "rationale": {"type": "string", "required": false}
                    }
                },
                "applicability": {
                    "additional": false,
                    "fields": {
                        "relevance": {"type": "string", "required": true}
                    }
                }
            }
        },
        "outcome": {
            "findings": {"type": "array", "required": true},
            "reproducibility": {"type": "object", "required": false},
            "limitations": {"type": "array", "required": false}
        },
        "enabled_packs": ["systematic-review", "evidence-synthesis", "appraisal"],
        "enabled_methods": [
            "meta_analysis", "confidence_interval", "trend", "diagnostic_accuracy",
            "experiment", "formal_translate", "formal_verify", "lean4_check", "lean4_prove"
        ],
        "rights": {
            "default_display": "internal",
            "store": true,
            "process": true,
            "export": true,
            "redistribute": false
        },
        "retention": {
            "class": "tenant-lifetime",
            "source_documents": "tenant-lifetime"
        },
        "publication": {
            "dual_control": false
        },
        "templates": {
            "default": {
                "title": "Research paper",
                "locale": "en",
                "sections": [
                    "abstract", "introduction", "related_work", "method", "evaluation",
                    "limitations", "conclusion", "sources"
                ],
                "headings": output_headings_en(),
                "labels": output_labels_en()
            }
        }
    })
}

/// The seed spec for one research profile key; `None` for an unknown key.
pub fn research_profile_seed_spec(key: &str) -> Option<ResearchProfileSeedSpec> {
    match key {
        LEGAL_RESEARCH_PROFILE_KEY => Some(ResearchProfileSeedSpec {
            key: LEGAL_RESEARCH_PROFILE_KEY,
            name: "Legal research",
            description: "The gated legal research profile: legal source kinds, \
                          interpretation ceiling and terminology mapping.",
            meta: json!({"field": "legal", "seed": "legal-research-profile"}),
            definition: legal_research_profile_definition(),
        }),
        BUSINESS_RESEARCH_PROFILE_KEY => Some(ResearchProfileSeedSpec {
            key: BUSINESS_RESEARCH_PROFILE_KEY,
            name: "Business research",
            description: "The business research profile: market, customer and competitor \
                          sources for strategy, marketing and sales research.",
            meta: json!({"field": "business", "seed": "business-research-profile"}),
            definition: business_research_profile_definition(),
        }),
        AHTAPOL_HTA_PROFILE_KEY => Some(ResearchProfileSeedSpec {
            key: AHTAPOL_HTA_PROFILE_KEY,
            name: "AHTAPol HTA research",
            description: "The AHTAPol health-technology-assessment profile: PICOTS, PRISMA, \
                          RoB, GRADE, AGREE, economic modelling and bilingual Polish/English \
                          sign-off reports.",
            meta: json!({"field": "hta", "seed": "ahtapol-hta-profile"}),
            definition: ahtapol_hta_profile_definition(),
        }),
        CS_RESEARCH_PROFILE_KEY => Some(ResearchProfileSeedSpec {
            key: CS_RESEARCH_PROFILE_KEY,
            name: "Computer science research",
            description: "The computer science research profile: papers, preprints, \
                          repositories, datasets and benchmarks with statistical, formal and \
                          Lean 4 analysis.",
            meta: json!({"field": "computer_science", "seed": "cs-research-profile"}),
            definition: cs_research_profile_definition(),
        }),
        _ => None,
    }
}

/// Install one named research profile (identity, version 1, active when the tenant has a member)
/// into ONE named tenant — the `migrate --research-profiles` / `--legal-research-profile` path.
///
/// Idempotent: an existing active version is left untouched, and a draft version 1 is activated
/// when a member is present. The database refuses the write when a denied regulatory identifier
/// appears in the definition (`crate::research_denylist`); the seed checks before writing.
pub async fn seed_research_profile(
    pool: &PgPool,
    tenant_slug: &str,
    key: &str,
) -> Result<LegalProfileCounts, SeedError> {
    use crate::research_profile::{
        NewResearchProfile, NewResearchProfileVersion, ResearchProfileStoreError,
        profile_activate_tx, profile_active_version_tx, profile_create_tx, profile_get_by_key_tx,
        profile_version_create_tx, profile_version_list_tx,
    };

    let spec = research_profile_seed_spec(key).ok_or_else(|| {
        SeedError::OrganisationDocument(format!("unknown research profile key {key}"))
    })?;
    crate::research_denylist::ensure_no_denied_identifier(&spec.definition).map_err(|denied| {
        SeedError::OrganisationDocument(format!(
            "the research profile definition names a denied identifier: {denied}"
        ))
    })?;

    let (tenant_id, _) = targets(pool, Some(tenant_slug))
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| SeedError::UnknownTenant(tenant_slug.to_owned()))?;
    let tenant = TenantId::from_uuid(tenant_id)?;
    let mut tx = begin_scoped(pool, tenant).await?;
    let actor = seed_actor(&mut tx, tenant_id).await?;
    let mut counts = LegalProfileCounts::default();

    let profile = match profile_get_by_key_tx(&mut tx, tenant, spec.key).await {
        Ok(row) => row,
        Err(ResearchProfileStoreError::NotFound(_)) => {
            let row = profile_create_tx(
                &mut tx,
                tenant,
                &NewResearchProfile {
                    key: spec.key.to_owned(),
                    name: spec.name.to_owned(),
                    description: spec.description.to_owned(),
                    meta: spec.meta.clone(),
                    created_by: actor,
                },
            )
            .await?;
            counts.profile_created = true;
            row
        }
        Err(error) => return Err(error.into()),
    };

    // R13-D: an active version whose definition matches the current seed spec is left alone;
    // when the seed spec changed (a pre-R13 tenant keeps the old immutable version 1), a new
    // version carrying the current definition is created and activated (forward-only).
    let desired_hash = conveyor_domain::compare::content_hash(&spec.definition);
    let active = profile_active_version_tx(&mut tx, tenant, profile.id).await?;
    let active_matches = active
        .as_ref()
        .is_some_and(|version| version.content_hash == desired_hash);
    if active_matches {
        counts.skipped = true;
    } else {
        let versions = profile_version_list_tx(&mut tx, tenant, profile.id).await?;
        let matching_draft = versions
            .iter()
            .find(|version| version.status == "draft" && version.content_hash == desired_hash);
        let version_id = match matching_draft {
            Some(draft) => draft.id,
            None => {
                let row = profile_version_create_tx(
                    &mut tx,
                    tenant,
                    &NewResearchProfileVersion {
                        profile_id: profile.id,
                        definition: spec.definition.clone(),
                        created_by: actor,
                    },
                )
                .await?;
                counts.version_created = true;
                row.id
            }
        };
        match actor {
            Some(actor) => {
                profile_activate_tx(&mut tx, tenant, version_id, Some(actor)).await?;
            }
            None => {
                counts.skipped = true;
            }
        }
    }
    tx.commit().await?;
    Ok(counts)
}

/// Install the `legal-research` profile into one named tenant — the
/// `migrate --legal-research-profile --tenant <slug>` path.
pub async fn seed_legal_research_profile(
    pool: &PgPool,
    tenant_slug: &str,
) -> Result<LegalProfileCounts, SeedError> {
    seed_research_profile(pool, tenant_slug, LEGAL_RESEARCH_PROFILE_KEY).await
}

/// Install the three field research profiles (`business-research`, `ahtapol-hta`,
/// `cs-research`) into one named tenant — the `migrate --research-profiles --tenant <slug>`
/// path. Each is idempotent on its own; one failure stops the run.
pub async fn seed_research_profiles(
    pool: &PgPool,
    tenant_slug: &str,
) -> Result<Vec<(&'static str, LegalProfileCounts)>, SeedError> {
    let mut out = Vec::with_capacity(RESEARCH_PROFILE_KEYS.len());
    for key in RESEARCH_PROFILE_KEYS {
        let counts = seed_research_profile(pool, tenant_slug, key).await?;
        out.push((key, counts));
    }
    Ok(out)
}

// ── R12: research consumer activation (conveyor#3423) ───────────────────────────────────────

/// The four research consumers `migrate --research-activation` installs (`R12.2`).
pub const RESEARCH_CONSUMERS: [&str; 4] = ["business", "ahtapol", "cs", "legal"];

/// One research consumer the activation installs into a tenant: the profile that fields it, the
/// starter research project pinned to that profile, the anchored starter protocol and the RACI
/// `A` over the project.
#[derive(Clone, Debug)]
pub struct ResearchConsumerSpec {
    /// The consumer key (`business | ahtapol | cs | legal`).
    pub key: &'static str,
    /// The seeded research profile key (`seed_research_profile`).
    pub profile_key: &'static str,
    /// The starter research project key.
    pub project_key: &'static str,
    /// The starter research project name.
    pub project_name: &'static str,
    /// The starter research project description.
    pub project_description: &'static str,
    /// The starter protocol key.
    pub protocol_key: &'static str,
    /// The starter protocol title.
    pub protocol_title: &'static str,
    /// The starter protocol description.
    pub protocol_description: &'static str,
    /// The starter protocol version-1 definition (a JSON object; the team amends by a new
    /// version, never by editing this one).
    pub protocol_definition: Value,
}

/// The automation policy every starter protocol carries: nothing is automatic by default.
fn starter_automation_policy() -> Value {
    json!({
        "auto_exclude": false,
        "auto_appraise": false,
        "auto_interpret": false,
        "auto_publish": false
    })
}

/// The business (strategy, marketing, sales) consumer — the software tenant's profile over the
/// same field-neutral kernel.
pub fn business_research_consumer_definition() -> Value {
    json!({
        "field": "business",
        "profile_key": BUSINESS_RESEARCH_PROFILE_KEY,
        "status": "starter",
        // R16-C: the starter question conforms to the profile's declared `question` schema —
        // the required fields carry non-null values of their declared types.
        "question": {
            "decision": "the business decision the research informs (strategy, marketing or sales)",
            "population": "customers, segments or markets in scope",
            "offering": "the offering, campaign, price or sales motion under evaluation",
            "comparator": "the current position or the alternative",
            "outcomes": ["demand", "revenue", "retention", "acquisition_cost"],
            "timeframe": "the market or segment and timeframe",
            "function": "strategy",
            "market": "the market in scope",
            "segment": "the customer segment in scope",
            "channel": "the channel in scope",
            "sales_motion": "the sales motion in scope"
        },
        "eligibility": {"include": [], "exclude": []},
        "methods": [],
        "automation_policy": starter_automation_policy()
    })
}

/// The AHTAPol health-technology-assessment consumer — PICOTS, PRISMA, RoB/GRADE/AGREE and the
/// bilingual Polish/English sign-off report.
pub fn ahtapol_hta_consumer_definition() -> Value {
    json!({
        "field": "hta",
        "profile_key": AHTAPOL_HTA_PROFILE_KEY,
        "status": "starter",
        "question": {
            "population": "the population in scope",
            "intervention": "the health technology under assessment",
            "comparator": "standard of care or no intervention",
            "outcomes": ["clinical_outcomes", "economic_outcomes"],
            "timing": "the follow-up horizon in scope",
            "setting": "the healthcare setting in scope",
            "study_design": ["randomised_controlled_trial"]
        },
        "frameworks": {
            "screening": ["picots", "prisma"],
            "appraisal": ["rob", "grade", "agree", "applicability"]
        },
        "languages": ["pl", "en"],
        "eligibility": {"include": [], "exclude": []},
        "methods": [],
        "automation_policy": starter_automation_policy()
    })
}

/// The computer science research consumer — papers, preprints, repositories, datasets and
/// benchmarks with the statistical, formal, Lean 4 and experiment analysis engines.
pub fn cs_research_consumer_definition() -> Value {
    json!({
        "field": "computer_science",
        "profile_key": CS_RESEARCH_PROFILE_KEY,
        "status": "starter",
        "question": {
            "problem": "the computer science problem in scope",
            "hypothesis": "the hypothesis the research tests",
            "baselines": [],
            "datasets": [],
            "metrics": []
        },
        "analysis_engines": ["stats", "formal", "lean4", "experiment"],
        "eligibility": {"include": [], "exclude": []},
        "methods": [],
        "automation_policy": starter_automation_policy()
    })
}

/// The legal research consumer — ungated ordinary legal sources only. The legal-governance seat
/// is seeded vacant and the interpretation ceiling stays `machine_proposed`; no canonical
/// regulatory entity is created (the regulatory ADR + seated legal-governance owner gate it).
pub fn legal_research_consumer_definition() -> Value {
    json!({
        "field": "legal",
        "profile_key": LEGAL_RESEARCH_PROFILE_KEY,
        "status": "starter",
        "question": {
            "normative_question": "the legal question the research answers",
            "jurisdiction": "PL",
            "as_of": "current",
            "sources": ["statute", "regulation", "guideline", "case_law", "secondary"]
        },
        "interpretation_ceiling": "machine_proposed",
        "note": "the legal-governance seat is vacant by default; the kernel caps interpretations \
                 at machine_proposed until a holder is seated",
        "eligibility": {"include": [], "exclude": []},
        "methods": [],
        "automation_policy": starter_automation_policy()
    })
}

/// The consumer spec for one consumer key; `None` for an unknown key.
pub fn research_consumer_spec(key: &str) -> Option<ResearchConsumerSpec> {
    match key {
        "business" => Some(ResearchConsumerSpec {
            key: "business",
            profile_key: BUSINESS_RESEARCH_PROFILE_KEY,
            project_key: "research-business",
            project_name: "Business research — strategy, marketing and sales",
            project_description: "Conveyor strategy, marketing and sales research over the \
                                  field-neutral research kernel, pinned to the business-research \
                                  profile.",
            protocol_key: "research-business-protocol",
            protocol_title: "Business research protocol",
            protocol_description: "Starter protocol for business research (strategy, marketing, \
                                   sales); amend through a new protocol version.",
            protocol_definition: business_research_consumer_definition(),
        }),
        "ahtapol" => Some(ResearchConsumerSpec {
            key: "ahtapol",
            profile_key: AHTAPOL_HTA_PROFILE_KEY,
            project_key: "research-ahtapol",
            project_name: "AHTAPol HTA research",
            project_description: "AHTAPol health-technology-assessment research over the \
                                  field-neutral research kernel, pinned to the ahtapol-hta profile.",
            protocol_key: "research-ahtapol-protocol",
            protocol_title: "AHTAPol HTA protocol",
            protocol_description: "Starter PICOTS/PRISMA protocol for an AHTAPol assessment; \
                                   amend through a new protocol version.",
            protocol_definition: ahtapol_hta_consumer_definition(),
        }),
        "cs" => Some(ResearchConsumerSpec {
            key: "cs",
            profile_key: CS_RESEARCH_PROFILE_KEY,
            project_key: "research-cs",
            project_name: "Computer science research",
            project_description: "Computer science research over the field-neutral research \
                                  kernel, pinned to the cs-research profile.",
            protocol_key: "research-cs-protocol",
            protocol_title: "Computer science research protocol",
            protocol_description: "Starter protocol for a computer science research question; \
                                   amend through a new protocol version.",
            protocol_definition: cs_research_consumer_definition(),
        }),
        "legal" => Some(ResearchConsumerSpec {
            key: "legal",
            profile_key: LEGAL_RESEARCH_PROFILE_KEY,
            project_key: "research-legal",
            project_name: "Legal research",
            project_description: "Ungated legal research over the field-neutral research kernel, \
                                  pinned to the legal-research profile; the legal-governance seat \
                                  stays vacant and the regulatory model stays gated.",
            protocol_key: "research-legal-protocol",
            protocol_title: "Legal research protocol",
            protocol_description: "Starter protocol for a legal research question over ordinary \
                                   legal sources; amend through a new protocol version.",
            protocol_definition: legal_research_consumer_definition(),
        }),
        _ => None,
    }
}

/// What one research activation run did (`R12.2`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResearchActivationCounts {
    /// Organisation template rows created.
    pub organisation_created: i64,
    /// Organisation template rows already present.
    pub organisation_skipped: i64,
    /// The consumer profile seed counts.
    pub profile: LegalProfileCounts,
    /// The starter project was created on this run.
    pub project_created: bool,
    /// The profile pin was created on this run.
    pub pin_created: bool,
    /// The starter protocol identity was created on this run.
    pub protocol_created: bool,
    /// The starter protocol version 1 was created on this run.
    pub version_created: bool,
    /// The project's RACI `A` row was created on this run.
    pub accountable_created: bool,
    /// Capability packs installed on this run (the consumer profile's `enabled_packs`).
    pub packs_installed: i64,
}

/// Activate one research consumer in one named tenant — the
/// `migrate --research-activation --tenant <slug> --research-consumer <key>` path (R12).
///
/// The `business` consumer installs the software tenant's own `strategy`, `marketing` and
/// `sales` business research template (R16-C); every other consumer installs the field-neutral
/// `research` industry template. Idempotent: the organisation template, the consumer's profile, the starter project
/// pinned to the active profile version, the anchored starter protocol version 1 and the RACI
/// `A` over the project naming the department-scoped `research_lead` seat (vacant by
/// construction — no holder is written). A second run creates nothing.
pub async fn seed_research_activation(
    pool: &PgPool,
    tenant_slug: &str,
    consumer_key: &str,
) -> Result<ResearchActivationCounts, SeedError> {
    use crate::research_profile::{
        NewResearchProfilePin, ResearchProfileStoreError, profile_active_version_tx,
        profile_get_by_key_tx, profile_pin_get_tx, profile_pin_tx,
    };
    use crate::research_protocol::{
        NewResearchProtocol, NewResearchProtocolVersion, ResearchProtocolStoreError,
        protocol_create_tx, protocol_get_by_key_tx, protocol_version_create_tx,
        protocol_version_list_tx,
    };

    let spec = research_consumer_spec(consumer_key).ok_or_else(|| {
        SeedError::ResearchConsumer(format!("unknown research consumer {consumer_key:?}"))
    })?;
    // R16-C: business research lives in the software tenant's own departments (strategy,
    // marketing, sales) using the same jobs; the other consumers install the field-neutral
    // `research` industry template.
    let organisation = match spec.key {
        "business" => seed_business_research_organisation(pool, tenant_slug).await?,
        // R18-C: computer-science research lives in the software tenant's R&D/engineering
        // department rather than the generic research template.
        "cs" => seed_cs_research_organisation(pool, tenant_slug).await?,
        _ => seed_research_organisation(pool, tenant_slug).await?,
    };
    let profile = seed_research_profile(pool, tenant_slug, spec.profile_key).await?;

    let (tenant_id, _) = targets(pool, Some(tenant_slug))
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| SeedError::UnknownTenant(tenant_slug.to_owned()))?;
    let tenant = TenantId::from_uuid(tenant_id)?;
    let mut tx = begin_scoped(pool, tenant).await?;
    let actor = seed_actor(&mut tx, tenant_id).await?;

    // The starter project: `research` type in the `protocol` phase, created once by its key.
    let (project, project_created) =
        match crate::project::get_project_by_key_tx(&mut tx, tenant, spec.project_key).await? {
            Some(project) => (project, false),
            None => {
                let mut input =
                    crate::project::NewProject::new(spec.project_key, spec.project_name);
                input.description = spec.project_description.to_owned();
                input.status = Some("active".to_owned());
                input.project_type_code = Some("research".to_owned());
                input.phase_code = Some("protocol".to_owned());
                input.meta = json!({"consumer": spec.key, "seed": "research-activation"});
                let project = crate::project::ensure_project_tx(&mut tx, tenant, &input).await?;
                (project, true)
            }
        };

    // Pin the project to the consumer profile's active version.
    let profile_row = match profile_get_by_key_tx(&mut tx, tenant, spec.profile_key).await {
        Ok(row) => row,
        Err(ResearchProfileStoreError::NotFound(_)) => {
            return Err(SeedError::ResearchConsumer(format!(
                "the {} profile is missing after its seed in tenant {tenant_slug:?}",
                spec.profile_key
            )));
        }
        Err(error) => return Err(error.into()),
    };
    let active = profile_active_version_tx(&mut tx, tenant, profile_row.id)
        .await?
        .ok_or_else(|| {
            SeedError::ResearchConsumer(format!(
                "the {} profile has no active version in tenant {tenant_slug:?}; \
                 seat a tenant member so the seed can activate it",
                spec.profile_key
            ))
        })?;
    let pin_created = match profile_pin_get_tx(&mut tx, tenant, project.id).await? {
        Some(_) => false,
        None => {
            profile_pin_tx(
                &mut tx,
                tenant,
                &NewResearchProfilePin {
                    project_id: project.id,
                    profile_version_id: active.id,
                    pinned_by: actor,
                },
            )
            .await?;
            true
        }
    };

    // The anchored starter protocol and its version 1.
    let existing_protocol = match protocol_get_by_key_tx(&mut tx, tenant, spec.protocol_key).await {
        Ok(row) => Some(row),
        Err(ResearchProtocolStoreError::NotFound(_)) => None,
        Err(error) => return Err(error.into()),
    };
    let (protocol, protocol_created) = match existing_protocol {
        Some(row) => (row, false),
        None => {
            let row = protocol_create_tx(
                &mut tx,
                tenant,
                &NewResearchProtocol {
                    key: spec.protocol_key.to_owned(),
                    title: spec.protocol_title.to_owned(),
                    description: spec.protocol_description.to_owned(),
                    project_id: Some(project.id),
                    meta: json!({"consumer": spec.key, "seed": "research-activation"}),
                    created_by: actor,
                },
            )
            .await?;
            (row, true)
        }
    };
    let versions = protocol_version_list_tx(&mut tx, tenant, protocol.id).await?;
    let version_created = if versions.is_empty() {
        protocol_version_create_tx(
            &mut tx,
            tenant,
            &NewResearchProtocolVersion {
                protocol_id: protocol.id,
                definition: spec.protocol_definition.clone(),
                created_by: actor,
            },
        )
        .await?;
        true
    } else {
        false
    };

    // The project's accountable seat: RACI `A` over the project naming the department-scoped
    // `research_lead` seat (vacant by construction; seeding writes no holder).
    let accountable_created =
        seed_project_accountable(&mut tx, tenant_id, project.id, spec.key).await?;

    // R13-A: install the capability packs the consumer profile enables; idempotent by key.
    let mut packs_installed = 0_i64;
    for pack_key in crate::research_pack::enabled_pack_keys(&active.definition) {
        let Some(pack) = crate::research_pack::research_pack_spec(&pack_key) else {
            return Err(SeedError::ResearchConsumer(format!(
                "the {} profile enables pack {pack_key:?}, which is not in the capability-pack \
                 catalogue",
                spec.profile_key
            )));
        };
        let (_, created) =
            crate::research_pack::pack_install_tx(&mut tx, tenant, pack.key, actor).await?;
        if created {
            packs_installed += 1;
        }
    }

    tx.commit().await?;
    Ok(ResearchActivationCounts {
        organisation_created: organisation.created,
        organisation_skipped: organisation.skipped,
        profile,
        project_created,
        pin_created,
        protocol_created,
        version_created,
        accountable_created,
        packs_installed,
    })
}

/// Seed the RACI `A` over one research project naming the tenant's `research_lead`
/// department-scoped seat. Returns whether the row was created.
///
/// The business consumer's `research_lead` seat is the software industry's `strategy`
/// department seat; every other consumer's is the `research` industry's `research governance`
/// seat.
async fn seed_project_accountable(
    conn: &mut PgConnection,
    tenant_id: Uuid,
    project_id: Uuid,
    consumer_key: &str,
) -> Result<bool, SeedError> {
    let (industry_key, department_name) = match consumer_key {
        "business" => (BUSINESS_INDUSTRY, "strategy"),
        "cs" => (BUSINESS_INDUSTRY, CS_RESEARCH_DEPARTMENT),
        _ => (RESEARCH_INDUSTRY, RESEARCH_GOVERNANCE_DEPARTMENT),
    };
    let Some(department_id) =
        department_id_by_name(&mut *conn, tenant_id, department_name, industry_key).await?
    else {
        return Ok(false);
    };
    let Some(industry_uuid) = industry_id(&mut *conn, tenant_id, industry_key).await? else {
        return Ok(false);
    };
    let Some(job_id) = job_id_by_key(&mut *conn, tenant_id, industry_uuid, "research_lead").await?
    else {
        return Ok(false);
    };
    let seat: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM position
          WHERE tenant_id = $1 AND chain = 'line' AND scope_kind = 'department'
            AND department_id = $2 AND job_id = $3 AND parent_position_id IS NULL",
    )
    .bind(tenant_id)
    .bind(department_id)
    .bind(job_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(position_id) = seat else {
        return Ok(false);
    };
    let result = sqlx::query(
        "INSERT INTO raci_assignment (tenant_id, subject_kind, subject_id, letter, position_id)
         VALUES ($1, 'project', $2, 'A', $3)
         ON CONFLICT DO NOTHING",
    )
    .bind(tenant_id)
    .bind(project_id)
    .bind(position_id)
    .execute(&mut *conn)
    .await?;
    Ok(result.rows_affected() > 0)
}
