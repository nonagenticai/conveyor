#![forbid(unsafe_code)]
//! `capabilities.portfolio` (conveyor#3147 C-U1): the capability catalogue as the planning and
//! reporting unit.
//!
//! The read aggregates the tenant's active catalogue capabilities (`meta.catalogue_id='business'`)
//! by C-ID over the existing rows: the project links carried in `capability.meta.projects` resolve
//! to `project` rows; contracts (`architecture_contract`), benefits (`benefit_profile` and the
//! `benefit_link.capability_ref` trace) and evidence certificates (`proof`) resolve to those
//! projects or to the C-ID; `trace_link` edges touching a linked project are reported alongside.
//! Anything in the tenant not linked to a catalogue capability is reported under `unlinked` rather
//! than attached speculatively.

use std::collections::{BTreeSet, HashMap, HashSet};

use conveyor_domain::TenantId;
use conveyor_domain::capability::assessment::{self, Assessment};
use serde_json::Value;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use crate::capability::{CapabilityRecord, CapabilityStoreError};

/// The output schema version of the `capabilities.portfolio` read (the frozen-fixture pin).
pub const PORTFOLIO_SCHEMA_VERSION: &str = "capability-portfolio/v1";

/// One project link.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortfolioProject {
    /// The row id.
    pub id: Uuid,
    /// The tenant-unique project key.
    pub key: String,
    /// The display name.
    pub name: String,
    /// The project status.
    pub status: String,
}

/// One architecture contract linked through its project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortfolioContract {
    /// The row id.
    pub id: Uuid,
    /// The project it belongs to.
    pub project_id: Uuid,
    /// The contract kind.
    pub kind: String,
    /// The ADM phase code.
    pub phase_code: String,
    /// The title.
    pub title: String,
    /// `draft | live | superseded`.
    pub status: String,
}

/// One benefit profile linked through its project, its capability list or a benefit link.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortfolioBenefit {
    /// The row id.
    pub id: Uuid,
    /// The reference.
    pub reference: String,
    /// The status.
    pub status: String,
    /// The project, when the profile names one.
    pub project_id: Option<Uuid>,
}

/// One evidence certificate linked through its subject's project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortfolioEvidence {
    /// The proof row id.
    pub id: Uuid,
    /// The subject type.
    pub subject_type: String,
    /// The subject id.
    pub subject_id: Uuid,
    /// The specification the certificate answers.
    pub spec_name: String,
    /// `proven | unproven`.
    pub verdict: String,
}

/// One trace-link edge touching a linked project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortfolioTraceLink {
    /// The edge id.
    pub id: Uuid,
    /// The start end's type.
    pub from_type: String,
    /// The start end's id.
    pub from_id: Uuid,
    /// The pointed-at end's type.
    pub to_type: String,
    /// The pointed-at end's id.
    pub to_id: Uuid,
    /// The edge kind.
    pub kind: String,
}

/// One active catalogue capability with its linked delivery rows.
#[derive(Clone, Debug)]
pub struct PortfolioCapability {
    /// The capability row id.
    pub capability_id: Uuid,
    /// The catalogue code (`C-01`…`C-24`).
    pub code: String,
    /// The display label.
    pub label: String,
    /// The status (active for a catalogue row).
    pub status: String,
    /// The domain row id.
    pub domain_id: Uuid,
    /// The domain code.
    pub domain_code: String,
    /// The domain label.
    pub domain_label: String,
    /// The owner role carried in `meta.owner_role`.
    pub owner_role: Option<String>,
    /// The value-stream stages carried in `meta.value_streams` / `meta.value_stream_stages`.
    pub value_stream_stages: Vec<String>,
    /// The goals carried in `meta.goals`.
    pub goals: Vec<String>,
    /// The principles carried in `meta.principles`.
    pub principles: Vec<String>,
    /// The linked projects.
    pub projects: Vec<PortfolioProject>,
    /// The linked contracts.
    pub contracts: Vec<PortfolioContract>,
    /// The linked benefits.
    pub benefits: Vec<PortfolioBenefit>,
    /// The linked evidence certificates.
    pub evidence: Vec<PortfolioEvidence>,
    /// The trace-link edges touching the linked projects.
    pub trace_links: Vec<PortfolioTraceLink>,
    /// The KPI records and the heat-map criteria, from `meta`.
    pub assessment: Assessment,
}

/// Existing rows that no active catalogue capability links.
#[derive(Clone, Debug, Default)]
pub struct UnlinkedPortfolio {
    /// Projects not named by any selected capability's `meta.projects`.
    pub projects: Vec<PortfolioProject>,
    /// Contracts whose project is linked to no selected capability.
    pub contracts: Vec<PortfolioContract>,
    /// Benefits linked to no selected capability.
    pub benefits: Vec<PortfolioBenefit>,
    /// Evidence certificates whose subject resolves to no selected capability's project.
    pub evidence: Vec<PortfolioEvidence>,
}

/// The `capabilities.portfolio` read model.
#[derive(Clone, Debug)]
pub struct CapabilityPortfolio {
    /// The active catalogue capabilities, in code order.
    pub capabilities: Vec<PortfolioCapability>,
    /// The unlinked delivery rows.
    pub unlinked: UnlinkedPortfolio,
}

/// The catalogue links `capabilities.get` returns for a catalogue row.
#[derive(Clone, Debug)]
pub struct CapabilityCatalogueLinks {
    /// The catalogue id (`business`).
    pub catalogue_id: Option<String>,
    /// The accountable owner role.
    pub owner_role: Option<String>,
    /// The value-stream stages.
    pub value_stream_stages: Vec<String>,
    /// The goal ids.
    pub goals: Vec<String>,
    /// The principle ids.
    pub principles: Vec<String>,
    /// The resolved project links.
    pub projects: Vec<PortfolioProject>,
    /// The consumer procedure / metric.
    pub consumer: Option<String>,
}

#[derive(FromRow)]
struct CapabilityRow {
    id: Uuid,
    code: String,
    label: String,
    status: String,
    domain_id: Uuid,
    domain_code: String,
    domain_label: String,
    meta: Value,
}

#[derive(FromRow)]
struct ProjectRow {
    id: Uuid,
    key: String,
    name: String,
    status: String,
}

impl From<ProjectRow> for PortfolioProject {
    fn from(row: ProjectRow) -> Self {
        Self {
            id: row.id,
            key: row.key,
            name: row.name,
            status: row.status,
        }
    }
}

#[derive(FromRow)]
struct ContractRow {
    id: Uuid,
    project_id: Uuid,
    kind: String,
    phase_code: String,
    title: String,
    status: String,
}

impl From<ContractRow> for PortfolioContract {
    fn from(row: ContractRow) -> Self {
        Self {
            id: row.id,
            project_id: row.project_id,
            kind: row.kind,
            phase_code: row.phase_code,
            title: row.title,
            status: row.status,
        }
    }
}

#[derive(FromRow)]
struct BenefitRow {
    id: Uuid,
    reference: String,
    status: String,
    project_id: Option<Uuid>,
    capabilities: Value,
}

#[derive(FromRow)]
struct BenefitLinkRow {
    benefit_id: Uuid,
    capability_ref: String,
}

#[derive(FromRow)]
struct EvidenceRow {
    id: Uuid,
    subject_type: String,
    subject_id: Uuid,
    spec_name: String,
    verdict: String,
    project_id: Option<Uuid>,
}

#[derive(FromRow)]
struct TraceLinkRow {
    id: Uuid,
    from_type: String,
    from_id: Uuid,
    to_type: String,
    to_id: Uuid,
    kind: String,
}

/// A scalar value from a metadata array: a string, or an object naming `id`/`key`/`stage`.
fn scalar_string(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => {
            let trimmed = text.trim();
            (!trimmed.is_empty()).then(|| trimmed.to_owned())
        }
        Value::Object(map) => map
            .get("id")
            .or_else(|| map.get("key"))
            .or_else(|| map.get("stage"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_owned),
        _ => None,
    }
}

/// Collect the string tokens of each named key, in key order.
fn meta_tokens(meta: &Value, keys: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    for key in keys {
        match meta.get(*key) {
            Some(Value::Array(items)) => {
                out.extend(items.iter().filter_map(scalar_string));
            }
            Some(Value::String(text)) if !text.trim().is_empty() => {
                out.push(text.trim().to_owned());
            }
            _ => {}
        }
    }
    out
}

fn json_tokens(value: &Value) -> Vec<String> {
    value
        .as_array()
        .map(|items| items.iter().filter_map(scalar_string).collect())
        .unwrap_or_default()
}

fn json_contains_code(value: &Value, code: &str, capability_id: &str) -> bool {
    json_tokens(value)
        .iter()
        .any(|token| token == code || token == capability_id)
}

/// Resolve metadata project links (ids or keys) against the tenant's project rows.
fn resolve_projects(tokens: &[String], projects: &[PortfolioProject]) -> Vec<PortfolioProject> {
    let mut seen = HashSet::new();
    let mut resolved = Vec::new();
    for token in tokens {
        let token = token.trim();
        if token.is_empty() {
            continue;
        }
        let found = Uuid::parse_str(token)
            .ok()
            .and_then(|id| projects.iter().find(|project| project.id == id))
            .or_else(|| projects.iter().find(|project| project.key == token));
        if let Some(project) = found
            && seen.insert(project.id)
        {
            resolved.push(project.clone());
        }
    }
    resolved.sort_by(|left, right| {
        left.key
            .cmp(&right.key)
            .then_with(|| left.id.cmp(&right.id))
    });
    resolved
}

/// Read the catalogue links embedded in a capability's `meta`, resolving project links inside the
/// tenant. `None` when the row carries no catalogue fields at all.
pub async fn catalogue_links_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    record: &CapabilityRecord,
) -> Result<Option<CapabilityCatalogueLinks>, CapabilityStoreError> {
    let meta = &record.meta;
    let keys = [
        "catalogue_id",
        "owner_role",
        "value_stream_stages",
        "value_streams",
        "goals",
        "principles",
        "projects",
        "project_ids",
        "project_keys",
        "consumer",
    ];
    if !keys.iter().any(|key| meta.get(*key).is_some()) {
        return Ok(None);
    }
    let project_tokens = meta_tokens(meta, &["projects", "project_ids", "project_keys"]);
    let projects = if project_tokens.is_empty() {
        Vec::new()
    } else {
        let rows: Vec<ProjectRow> = sqlx::query_as(
            "SELECT id, key, name, status
               FROM project
              WHERE tenant_id = $1
              ORDER BY key, id",
        )
        .bind(tenant.as_uuid())
        .fetch_all(&mut *conn)
        .await?;
        let all: Vec<PortfolioProject> = rows.into_iter().map(Into::into).collect();
        resolve_projects(&project_tokens, &all)
    };
    Ok(Some(CapabilityCatalogueLinks {
        catalogue_id: meta
            .get("catalogue_id")
            .and_then(Value::as_str)
            .map(str::to_owned),
        owner_role: meta
            .get("owner_role")
            .and_then(Value::as_str)
            .map(str::to_owned),
        value_stream_stages: meta_tokens(meta, &["value_stream_stages", "value_streams"]),
        goals: meta_tokens(meta, &["goals"]),
        principles: meta_tokens(meta, &["principles"]),
        projects,
        consumer: meta
            .get("consumer")
            .and_then(Value::as_str)
            .map(str::to_owned),
    }))
}

/// Aggregate the tenant's active catalogue capabilities by C-ID over existing rows and trace
/// links, reporting everything unlinked as unlinked.
pub async fn portfolio_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    portfolio_id: Option<Uuid>,
) -> Result<CapabilityPortfolio, CapabilityStoreError> {
    if let Some(portfolio_id) = portfolio_id {
        let present: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM portfolio WHERE tenant_id = $1 AND id = $2)",
        )
        .bind(tenant.as_uuid())
        .bind(portfolio_id)
        .fetch_one(&mut *conn)
        .await?;
        if !present {
            return Err(CapabilityStoreError::NotFound);
        }
    }

    let capability_rows: Vec<CapabilityRow> = sqlx::query_as(
        "SELECT c.id, c.code, c.label, c.status, c.domain_id,
                d.code AS domain_code, d.label AS domain_label, c.meta
           FROM capability c
           JOIN capability_domain d
             ON d.tenant_id = c.tenant_id AND d.id = c.domain_id
          WHERE c.tenant_id = $1
            AND c.status = 'active'
            AND c.meta->>'catalogue_id' = 'business'
            AND ($2::uuid IS NULL OR c.portfolio_id = $2)
          ORDER BY c.code",
    )
    .bind(tenant.as_uuid())
    .bind(portfolio_id)
    .fetch_all(&mut *conn)
    .await?;

    let project_rows: Vec<ProjectRow> = sqlx::query_as(
        "SELECT id, key, name, status
           FROM project
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR portfolio_id = $2)
          ORDER BY key, id",
    )
    .bind(tenant.as_uuid())
    .bind(portfolio_id)
    .fetch_all(&mut *conn)
    .await?;
    let all_projects: Vec<PortfolioProject> = project_rows.into_iter().map(Into::into).collect();
    let selected_project_ids: HashSet<Uuid> = all_projects.iter().map(|p| p.id).collect();

    let contract_rows: Vec<ContractRow> = sqlx::query_as(
        "SELECT id, project_id, kind, phase_code, title, status
           FROM architecture_contract
          WHERE tenant_id = $1
          ORDER BY title, id",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;

    let benefit_rows: Vec<BenefitRow> = sqlx::query_as(
        "SELECT id, reference, status, project_id, capabilities
           FROM benefit_profile
          WHERE tenant_id = $1
          ORDER BY reference, id",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    let link_rows: Vec<BenefitLinkRow> = sqlx::query_as(
        "SELECT benefit_id, capability_ref
           FROM benefit_link
          WHERE tenant_id = $1
          ORDER BY benefit_id, capability_ref",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    let mut benefit_links: HashMap<Uuid, Vec<String>> = HashMap::new();
    for link in link_rows {
        benefit_links
            .entry(link.benefit_id)
            .or_default()
            .push(link.capability_ref);
    }

    let evidence_rows: Vec<EvidenceRow> = sqlx::query_as(
        "SELECT p.id, p.subject_type, p.subject_id, p.spec_name, p.verdict,
                COALESCE(r.project_id, w.project_id, bd.project_id) AS project_id
           FROM proof p
           LEFT JOIN run r
             ON r.tenant_id = p.tenant_id AND r.id = p.subject_id
            AND p.subject_type = 'run'
           LEFT JOIN wbs_node w
             ON w.tenant_id = p.tenant_id AND w.id = p.subject_id
            AND p.subject_type = 'wbs_node'
           LEFT JOIN card c
             ON c.tenant_id = p.tenant_id AND c.id = p.subject_id
            AND p.subject_type = 'card'
           LEFT JOIN board bd
             ON bd.tenant_id = p.tenant_id AND bd.id = c.board_id
          WHERE p.tenant_id = $1
          ORDER BY p.id",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;

    let trace_rows: Vec<TraceLinkRow> = sqlx::query_as(
        "SELECT id, from_type, from_id, to_type, to_id, kind
           FROM trace_link
          WHERE tenant_id = $1
          ORDER BY id",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;

    let mut capabilities: Vec<PortfolioCapability> = Vec::with_capacity(capability_rows.len());
    let mut capability_projects: Vec<HashSet<Uuid>> = Vec::with_capacity(capability_rows.len());
    let mut linked_project_ids: HashSet<Uuid> = HashSet::new();
    for row in capability_rows {
        let tokens = meta_tokens(&row.meta, &["projects", "project_ids", "project_keys"]);
        let projects = resolve_projects(&tokens, &all_projects);
        let ids: HashSet<Uuid> = projects.iter().map(|project| project.id).collect();
        linked_project_ids.extend(ids.iter().copied());
        capability_projects.push(ids);
        capabilities.push(PortfolioCapability {
            capability_id: row.id,
            code: row.code,
            label: row.label,
            status: row.status,
            domain_id: row.domain_id,
            domain_code: row.domain_code,
            domain_label: row.domain_label,
            owner_role: row
                .meta
                .get("owner_role")
                .and_then(Value::as_str)
                .map(str::to_owned),
            value_stream_stages: meta_tokens(&row.meta, &["value_stream_stages", "value_streams"]),
            goals: meta_tokens(&row.meta, &["goals"]),
            principles: meta_tokens(&row.meta, &["principles"]),
            projects,
            contracts: Vec::new(),
            benefits: Vec::new(),
            evidence: Vec::new(),
            trace_links: Vec::new(),
            assessment: assessment::assess(&row.meta),
        });
    }
    let mut assessments: Vec<&mut Assessment> = capabilities
        .iter_mut()
        .map(|capability| &mut capability.assessment)
        .collect();
    assessment::scale(&mut assessments);

    let mut unlinked = UnlinkedPortfolio {
        projects: all_projects
            .iter()
            .filter(|project| !linked_project_ids.contains(&project.id))
            .cloned()
            .collect(),
        contracts: Vec::new(),
        benefits: Vec::new(),
        evidence: Vec::new(),
    };

    for row in contract_rows {
        if !selected_project_ids.contains(&row.project_id) {
            continue;
        }
        let record: PortfolioContract = row.into();
        let mut linked = false;
        for (index, ids) in capability_projects.iter().enumerate() {
            if ids.contains(&record.project_id) {
                capabilities[index].contracts.push(record.clone());
                linked = true;
            }
        }
        if !linked {
            unlinked.contracts.push(record);
        }
    }

    for row in benefit_rows {
        let refs = benefit_links.get(&row.id).map(Vec::as_slice).unwrap_or(&[]);
        let mut matched: Vec<usize> = Vec::new();
        for (index, capability) in capabilities.iter().enumerate() {
            let capability_id = capability.capability_id.to_string();
            let by_project = row
                .project_id
                .is_some_and(|id| capability_projects[index].contains(&id));
            let by_list = json_contains_code(&row.capabilities, &capability.code, &capability_id);
            let by_link = refs
                .iter()
                .any(|reference| reference == &capability.code || reference == &capability_id);
            if by_project || by_list || by_link {
                matched.push(index);
            }
        }
        if portfolio_id.is_some()
            && row
                .project_id
                .is_none_or(|id| !selected_project_ids.contains(&id))
            && matched.is_empty()
        {
            continue;
        }
        let record = PortfolioBenefit {
            id: row.id,
            reference: row.reference,
            status: row.status,
            project_id: row.project_id,
        };
        if matched.is_empty() {
            unlinked.benefits.push(record);
        } else {
            for index in matched {
                capabilities[index].benefits.push(record.clone());
            }
        }
    }

    for row in evidence_rows {
        let record = PortfolioEvidence {
            id: row.id,
            subject_type: row.subject_type,
            subject_id: row.subject_id,
            spec_name: row.spec_name,
            verdict: row.verdict,
        };
        let mut linked = false;
        if let Some(project_id) = row.project_id {
            if portfolio_id.is_some() && !selected_project_ids.contains(&project_id) {
                continue;
            }
            for (index, ids) in capability_projects.iter().enumerate() {
                if ids.contains(&project_id) {
                    capabilities[index].evidence.push(record.clone());
                    linked = true;
                }
            }
        } else if portfolio_id.is_some() {
            continue;
        }
        if !linked {
            unlinked.evidence.push(record);
        }
    }

    for row in trace_rows {
        let record = PortfolioTraceLink {
            id: row.id,
            from_type: row.from_type,
            from_id: row.from_id,
            to_type: row.to_type,
            to_id: row.to_id,
            kind: row.kind,
        };
        let mut matched: BTreeSet<usize> = BTreeSet::new();
        for (index, ids) in capability_projects.iter().enumerate() {
            let from_project = record.from_type == "project" && ids.contains(&record.from_id);
            let to_project = record.to_type == "project" && ids.contains(&record.to_id);
            if from_project || to_project {
                matched.insert(index);
            }
        }
        for index in matched {
            capabilities[index].trace_links.push(record.clone());
        }
    }

    Ok(CapabilityPortfolio {
        capabilities,
        unlinked,
    })
}
