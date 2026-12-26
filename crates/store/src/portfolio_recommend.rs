#![forbid(unsafe_code)]
//! #3354 — deterministic portfolio and catalogue recommendations.
//!
//! One tenant table, `portfolio_recommendation`, holds the signals `portfolio.recommend`
//! computes over the tenant's existing records. Every query filters `tenant_id = $1` and the
//! table is ENABLE/FORCE RLS with the tenant policy.
//!
//! **Record mapping** (there is no `project_capability` table — it was dropped by 0011):
//!
//! * **project → capability domain**: a project is linked to a capability through either
//!   `run.capability_id` on a run of that project, or a non-archived card on one of the
//!   project's boards whose `card_type.capability_id` is set. `capability.domain_id` names the
//!   domain (`capability_domain.code`). This is the one helper [`project_domains_tx`] and every
//!   signal reads.
//! * **deliverable → domain**: `project_deliverable.meta->>'domain_id'` when it names one of the
//!   project's capability domains, else `meta->>'capability_id'` resolved through that
//!   capability's `domain_id`; a deliverable with no such metadata is unscoped and ignored by
//!   `split`.
//! * **programme deliverable kinds**: the union of non-cancelled `project_deliverable.kind`
//!   (lower-cased, trimmed) over the programme's projects; the programme's context is the union
//!   of its projects' capability domains and `project_type_code` values.
//! * **unbound knowledge**: `capability_knowledge.required = true` rows name the capability
//!   candidates; the action layer calls the existing `capability_readiness_tx` for each and
//!   keeps only its knowledge blockers — no second rule lives here.
//! * **catalogue assets**: `authoring_asset` rows of kind `job`, `department` or `capability`
//!   in `draft | reviewed | published`, compared by a leaf-level field map of `payload`.
//!
//! Signals: `combine` (two programmes with shared deliverable kinds above the thresholds and a
//! shared capability domain or job family), `split` (one project spanning at least two
//! capability domains with pairwise-disjoint deliverable kind sets), `low_value_duplicate`
//! (two same-`project_type_code` projects with similar deliverables where one is near-zero
//! progress, or two same-kind assets with similar payloads), and `unbound_knowledge` (the action
//! layer). Thresholds are caller inputs; nothing here reads or mutates any source table.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::{Value, json};
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

/// Why a recommendation store operation failed.
#[derive(Debug, thiserror::Error)]
pub enum RecommendStoreError {
    /// No such recommendation in this tenant.
    #[error("the recommendation does not exist in this tenant")]
    NotFound,
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

const COLUMNS: &str = "id, kind, subject_kind, subject_ids, evidence, status, accepted_ref, \
                       note, extra, version, created_at, updated_at, evidence_fingerprint, \
                       computed_at, accepted_by, accepted_at";

/// One stored recommendation.
#[derive(Clone, Debug, FromRow)]
pub struct RecommendationRecord {
    /// The row id.
    pub id: Uuid,
    /// The signal (`combine | split | unbound_knowledge | low_value_duplicate`).
    pub kind: String,
    /// The subject vocabulary (`programme | project | capability | asset`).
    pub subject_kind: String,
    /// The sorted subject ids.
    pub subject_ids: Vec<Uuid>,
    /// The evidence document behind the signal.
    pub evidence: Value,
    /// `open | dismissed | accepted`.
    pub status: String,
    /// The human action the owner recorded on acceptance (a link/note only).
    pub accepted_ref: Option<String>,
    /// The owner's note.
    pub note: Option<String>,
    /// Extra non-evidence fields.
    pub extra: Value,
    /// The optimistic-concurrency version.
    pub version: i64,
    /// When the row was first written.
    pub created_at: DateTime<Utc>,
    /// When the row last changed.
    pub updated_at: DateTime<Utc>,
    /// Stable hash of the subject ids, evidence values and live-row state at emission
    /// (`None` on rows written before migration 0332).
    pub evidence_fingerprint: Option<String>,
    /// When the evidence fingerprint was computed.
    pub computed_at: Option<DateTime<Utc>>,
    /// The principal that accepted the recommendation.
    pub accepted_by: Option<Uuid>,
    /// When the recommendation was accepted.
    pub accepted_at: Option<DateTime<Utc>>,
}

/// One recommendation a pass computed, ready to upsert.
#[derive(Clone, Debug)]
pub struct NewRecommendation {
    /// The signal.
    pub kind: String,
    /// The subject kind.
    pub subject_kind: String,
    /// The subject ids, sorted and deduplicated.
    pub subject_ids: Vec<Uuid>,
    /// The evidence document.
    pub evidence: Value,
    /// Extra fields.
    pub extra: Value,
}

impl NewRecommendation {
    /// Build a recommendation with a deterministic sorted subject set.
    pub fn new(
        kind: &str,
        subject_kind: &str,
        mut subject_ids: Vec<Uuid>,
        evidence: Value,
        extra: Value,
    ) -> Self {
        subject_ids.sort();
        subject_ids.dedup();
        Self {
            kind: kind.to_owned(),
            subject_kind: subject_kind.to_owned(),
            subject_ids,
            evidence,
            extra,
        }
    }

    fn key(&self) -> (String, String, Vec<Uuid>) {
        (
            self.kind.clone(),
            self.subject_kind.clone(),
            self.subject_ids.clone(),
        )
    }
}

/// Caller-supplied thresholds for one pass.
#[derive(Clone, Copy, Debug)]
pub struct RecommendThresholds {
    /// Minimum Jaccard similarity (`0..=1`).
    pub min_jaccard: f64,
    /// Minimum number of shared deliverable kinds.
    pub min_shared_kinds: usize,
    /// Largest completed/total deliverable ratio counted as near-zero progress (`0..=1`).
    pub max_progress_ratio: f64,
}

/// What one refresh pass changed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RefreshSummary {
    /// Distinct computed signals evaluated.
    pub evaluated: usize,
    /// New open rows inserted.
    pub created: usize,
    /// Open rows whose evidence changed.
    pub updated: usize,
    /// Open rows or non-open decisions left untouched.
    pub unchanged: usize,
    /// Open rows whose evidence disappeared and were dismissed.
    pub dismissed: usize,
    /// Open rows remaining after the pass.
    pub open: usize,
}

/// One required knowledge pack for a capability.
#[derive(Clone, Debug)]
pub struct RequiredPack {
    /// The strata pack key.
    pub pack_key: String,
    /// The pinned pack version.
    pub pack_version: i32,
}

/// One capability carrying at least one required knowledge pin.
#[derive(Clone, Debug)]
pub struct CapabilityRequirement {
    /// The capability id.
    pub capability_id: Uuid,
    /// The tenant-unique capability code.
    pub capability_code: String,
    /// The required packs in key/version order.
    pub packs: Vec<RequiredPack>,
}

/// A rounded similarity for the evidence document.
fn round6(value: f64) -> f64 {
    (value * 1_000_000.0).round() / 1_000_000.0
}

/// Shared count and Jaccard similarity of two string sets.
fn jaccard(a: &BTreeSet<String>, b: &BTreeSet<String>) -> (usize, f64) {
    if a.is_empty() && b.is_empty() {
        return (0, 0.0);
    }
    let shared = a.intersection(b).count();
    let union = a.union(b).count();
    (shared, shared as f64 / union as f64)
}

/// Shared members of two string sets, sorted.
fn intersection(a: &BTreeSet<String>, b: &BTreeSet<String>) -> Vec<String> {
    a.intersection(b).cloned().collect()
}

#[derive(FromRow)]
struct ProjectRow {
    id: Uuid,
    key: String,
    name: String,
    project_type_code: Option<String>,
    programme_id: Option<Uuid>,
    status: String,
}

#[derive(FromRow)]
struct ProgrammeRow {
    id: Uuid,
    name: String,
}

#[derive(FromRow)]
struct DeliverableRow {
    id: Uuid,
    project_id: Uuid,
    kind: String,
    status: String,
    meta: Value,
}

#[derive(FromRow)]
struct ProjectDomainRow {
    project_id: Uuid,
    domain_id: Uuid,
    domain_code: String,
}

#[derive(FromRow)]
struct CapabilityDomainRow {
    capability_id: Uuid,
    domain_id: Uuid,
}

#[derive(FromRow)]
struct AssetRow {
    id: Uuid,
    kind: String,
    key: String,
    status: String,
    payload: Value,
}

#[derive(FromRow)]
struct KnowledgeRow {
    capability_id: Uuid,
    capability_code: String,
    pack_key: String,
    pack_version: i32,
}

async fn projects_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<ProjectRow>, RecommendStoreError> {
    let rows = sqlx::query_as(
        "SELECT id, key, name, project_type_code, programme_id, status
           FROM project
          WHERE tenant_id = $1
            AND status NOT IN ('archived', 'closed')
          ORDER BY id",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows)
}

async fn programmes_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<ProgrammeRow>, RecommendStoreError> {
    let rows = sqlx::query_as(
        "SELECT id, name FROM programme
          WHERE tenant_id = $1
            AND status NOT IN ('closed', 'archived', 'cancelled', 'retired')
          ORDER BY id",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows)
}

async fn deliverables_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<DeliverableRow>, RecommendStoreError> {
    let rows = sqlx::query_as(
        "SELECT pd.id, pd.project_id, lower(btrim(pd.kind)) AS kind, pd.status, pd.meta
           FROM project_deliverable pd
           JOIN project p
             ON p.tenant_id = pd.tenant_id AND p.id = pd.project_id
          WHERE pd.tenant_id = $1
            AND pd.status <> 'cancelled'
            AND p.status NOT IN ('archived', 'closed')
          ORDER BY pd.project_id, pd.id",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows)
}

/// The project → capability-domain links (runs and card types), deduplicated.
async fn project_domains_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<ProjectDomainRow>, RecommendStoreError> {
    let rows = sqlx::query_as(
        "SELECT p.id AS project_id, cd.id AS domain_id, cd.code AS domain_code
           FROM project p
           JOIN run r
             ON r.tenant_id = p.tenant_id AND r.project_id = p.id
            AND r.capability_id IS NOT NULL
           JOIN capability c
             ON c.tenant_id = r.tenant_id AND c.id = r.capability_id
            AND c.status = 'active'
           JOIN capability_domain cd
             ON cd.tenant_id = c.tenant_id AND cd.id = c.domain_id
          WHERE p.tenant_id = $1
            AND p.status NOT IN ('archived', 'closed')
         UNION
         SELECT p.id, cd.id, cd.code
           FROM project p
           JOIN board b
             ON b.tenant_id = p.tenant_id AND b.project_id = p.id
           JOIN card ca
             ON ca.tenant_id = b.tenant_id AND ca.board_id = b.id
            AND ca.archived_at IS NULL
           JOIN card_type ct
             ON ct.tenant_id = ca.tenant_id AND ct.id = ca.card_type_id
            AND ct.capability_id IS NOT NULL
           JOIN capability c
             ON c.tenant_id = ct.tenant_id AND c.id = ct.capability_id
            AND c.status = 'active'
           JOIN capability_domain cd
             ON cd.tenant_id = c.tenant_id AND cd.id = c.domain_id
          WHERE p.tenant_id = $1
            AND p.status NOT IN ('archived', 'closed')
          ORDER BY 1, 3",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows)
}

async fn capability_domains_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<HashMap<Uuid, Uuid>, RecommendStoreError> {
    let rows: Vec<CapabilityDomainRow> = sqlx::query_as(
        "SELECT id AS capability_id, domain_id FROM capability
          WHERE tenant_id = $1 AND status = 'active'",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| (row.capability_id, row.domain_id))
        .collect())
}

async fn run_counts_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<HashMap<Uuid, i64>, RecommendStoreError> {
    let rows: Vec<(Uuid, i64)> = sqlx::query_as(
        "SELECT r.project_id, count(*)
           FROM run r
           JOIN project p
             ON p.tenant_id = r.tenant_id AND p.id = r.project_id
          WHERE r.tenant_id = $1
            AND p.status NOT IN ('archived', 'closed')
            AND r.status <> 'cancelled'
          GROUP BY r.project_id",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows.into_iter().collect())
}

struct ProgrammeAgg {
    id: Uuid,
    name: String,
    kinds: BTreeSet<String>,
    domains: BTreeSet<String>,
    type_codes: BTreeSet<String>,
}

/// Compute `combine`, `split` and project `low_value_duplicate` recommendations.
pub async fn compute_project_recommendations_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    thresholds: &RecommendThresholds,
) -> Result<Vec<NewRecommendation>, RecommendStoreError> {
    let projects = projects_tx(&mut *conn, tenant).await?;
    let programmes = programmes_tx(&mut *conn, tenant).await?;
    let deliverables = deliverables_tx(&mut *conn, tenant).await?;
    let project_domains = project_domains_tx(&mut *conn, tenant).await?;
    let capability_domains = capability_domains_tx(&mut *conn, tenant).await?;
    let run_counts = run_counts_tx(&mut *conn, tenant).await?;

    let project_by_id: HashMap<Uuid, &ProjectRow> = projects
        .iter()
        .map(|project| (project.id, project))
        .collect();

    // Per-project deliverable summary: kinds, completed/total, and the raw rows for split.
    let mut kinds_by_project: HashMap<Uuid, BTreeSet<String>> = HashMap::new();
    let mut deliverables_by_project: HashMap<Uuid, Vec<&DeliverableRow>> = HashMap::new();
    for deliverable in &deliverables {
        kinds_by_project
            .entry(deliverable.project_id)
            .or_default()
            .insert(deliverable.kind.clone());
        deliverables_by_project
            .entry(deliverable.project_id)
            .or_default()
            .push(deliverable);
    }

    // Per-project capability domains: domain_id → code.
    let mut domains_by_project: HashMap<Uuid, BTreeMap<Uuid, String>> = HashMap::new();
    for link in &project_domains {
        domains_by_project
            .entry(link.project_id)
            .or_default()
            .insert(link.domain_id, link.domain_code.clone());
    }

    let mut out: Vec<NewRecommendation> = Vec::new();

    // ── combine: pairs of programmes with overlapping deliverable kinds ─────────────────
    let mut programme_aggs: BTreeMap<Uuid, ProgrammeAgg> = programmes
        .iter()
        .map(|programme| {
            (
                programme.id,
                ProgrammeAgg {
                    id: programme.id,
                    name: programme.name.clone(),
                    kinds: BTreeSet::new(),
                    domains: BTreeSet::new(),
                    type_codes: BTreeSet::new(),
                },
            )
        })
        .collect();
    for project in &projects {
        let Some(programme_id) = project.programme_id else {
            continue;
        };
        let Some(agg) = programme_aggs.get_mut(&programme_id) else {
            continue;
        };
        if let Some(code) = project
            .project_type_code
            .as_deref()
            .map(str::trim)
            .filter(|code| !code.is_empty())
        {
            agg.type_codes.insert(code.to_owned());
        }
        if let Some(kinds) = kinds_by_project.get(&project.id) {
            agg.kinds.extend(kinds.iter().cloned());
        }
        if let Some(domains) = domains_by_project.get(&project.id) {
            agg.domains.extend(domains.values().cloned());
        }
    }
    let agg_vec: Vec<&ProgrammeAgg> = programme_aggs.values().collect();
    for i in 0..agg_vec.len() {
        for j in (i + 1)..agg_vec.len() {
            let a = agg_vec[i];
            let b = agg_vec[j];
            let (shared, ratio) = jaccard(&a.kinds, &b.kinds);
            if shared < thresholds.min_shared_kinds || ratio < thresholds.min_jaccard {
                continue;
            }
            let shared_domains = intersection(&a.domains, &b.domains);
            let shared_types = intersection(&a.type_codes, &b.type_codes);
            let has_context = !a.domains.is_empty()
                || !a.type_codes.is_empty()
                || !b.domains.is_empty()
                || !b.type_codes.is_empty();
            let context_ok = !has_context || !shared_domains.is_empty() || !shared_types.is_empty();
            if !context_ok {
                continue;
            }
            let shared_kinds = intersection(&a.kinds, &b.kinds);
            let evidence = json!({
                "shared_kinds": shared_kinds,
                "shared_deliverable_count": shared,
                "jaccard": round6(ratio),
                "thresholds": {
                    "min_jaccard": thresholds.min_jaccard,
                    "min_shared_kinds": thresholds.min_shared_kinds,
                },
                "shared_capability_domains": shared_domains,
                "shared_project_type_codes": shared_types,
                "subjects": [
                    {
                        "kind": "programme",
                        "id": a.id.to_string(),
                        "name": a.name.clone(),
                        "deliverable_kinds": a.kinds.iter().cloned().collect::<Vec<_>>(),
                    },
                    {
                        "kind": "programme",
                        "id": b.id.to_string(),
                        "name": b.name.clone(),
                        "deliverable_kinds": b.kinds.iter().cloned().collect::<Vec<_>>(),
                    },
                ],
            });
            out.push(NewRecommendation::new(
                "combine",
                "programme",
                vec![a.id, b.id],
                evidence,
                json!({}),
            ));
        }
    }

    // ── split: one project spanning >=2 domains with disjoint deliverable sets ──────────
    let mut project_ids: Vec<Uuid> = projects.iter().map(|project| project.id).collect();
    project_ids.sort();
    for project_id in project_ids {
        let Some(domains) = domains_by_project.get(&project_id) else {
            continue;
        };
        if domains.len() < 2 {
            continue;
        }
        let Some(project) = project_by_id.get(&project_id) else {
            continue;
        };
        let Some(rows) = deliverables_by_project.get(&project_id) else {
            continue;
        };
        let mut by_domain: BTreeMap<Uuid, Vec<(Uuid, String)>> = BTreeMap::new();
        for deliverable in rows {
            let domain_id = deliverable_domain(deliverable, domains, &capability_domains);
            if let Some(domain_id) = domain_id {
                by_domain
                    .entry(domain_id)
                    .or_default()
                    .push((deliverable.id, deliverable.kind.clone()));
            }
        }
        if by_domain.len() < 2 {
            continue;
        }
        let kind_sets: Vec<(Uuid, BTreeSet<String>)> = by_domain
            .iter()
            .map(|(domain_id, items)| {
                (
                    *domain_id,
                    items.iter().map(|(_, kind)| kind.clone()).collect(),
                )
            })
            .collect();
        let mut disjoint = true;
        'pairs: for i in 0..kind_sets.len() {
            for j in (i + 1)..kind_sets.len() {
                if kind_sets[i]
                    .1
                    .intersection(&kind_sets[j].1)
                    .next()
                    .is_some()
                {
                    disjoint = false;
                    break 'pairs;
                }
            }
        }
        if !disjoint {
            continue;
        }
        let sets: Vec<Value> = by_domain
            .iter()
            .map(|(domain_id, items)| {
                let kinds: BTreeSet<String> =
                    items.iter().map(|(_, kind)| kind.clone()).collect();
                json!({
                    "domain_id": domain_id.to_string(),
                    "domain_code": domains.get(domain_id).cloned().unwrap_or_default(),
                    "deliverable_ids": items.iter().map(|(id, _)| id.to_string()).collect::<Vec<_>>(),
                    "deliverable_kinds": kinds.into_iter().collect::<Vec<_>>(),
                })
            })
            .collect();
        let capability_domains_json: Vec<Value> = domains
            .iter()
            .map(|(domain_id, code)| {
                json!({"domain_id": domain_id.to_string(), "domain_code": code})
            })
            .collect();
        let evidence = json!({
            "project_id": project.id.to_string(),
            "project_key": project.key.clone(),
            "project_name": project.name.clone(),
            "capability_domains": capability_domains_json,
            "deliverable_sets": sets,
            "disjoint": true,
        });
        out.push(NewRecommendation::new(
            "split",
            "project",
            vec![project.id],
            evidence,
            json!({}),
        ));
    }

    // ── low_value_duplicate: same project_type_code, similar deliverables, near-zero progress
    let mut by_type: BTreeMap<String, Vec<&ProjectRow>> = BTreeMap::new();
    for project in &projects {
        if project.status == "archived" || project.status == "closed" {
            continue;
        }
        let Some(code) = project
            .project_type_code
            .as_deref()
            .map(str::trim)
            .filter(|code| !code.is_empty())
        else {
            continue;
        };
        by_type.entry(code.to_owned()).or_default().push(project);
    }
    for (type_code, group) in &by_type {
        for i in 0..group.len() {
            for j in (i + 1)..group.len() {
                let a = group[i];
                let b = group[j];
                let empty = BTreeSet::new();
                let a_kinds = kinds_by_project.get(&a.id).unwrap_or(&empty);
                let b_kinds = kinds_by_project.get(&b.id).unwrap_or(&empty);
                let (shared, ratio) = jaccard(a_kinds, b_kinds);
                if shared < thresholds.min_shared_kinds || ratio < thresholds.min_jaccard {
                    continue;
                }
                let a_rows = deliverables_by_project
                    .get(&a.id)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]);
                let b_rows = deliverables_by_project
                    .get(&b.id)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]);
                let a_total = a_rows.len();
                let a_completed = a_rows
                    .iter()
                    .filter(|row| row.status == "completed")
                    .count();
                let b_total = b_rows.len();
                let b_completed = b_rows
                    .iter()
                    .filter(|row| row.status == "completed")
                    .count();
                let a_ratio = if a_total == 0 {
                    0.0
                } else {
                    a_completed as f64 / a_total as f64
                };
                let b_ratio = if b_total == 0 {
                    0.0
                } else {
                    b_completed as f64 / b_total as f64
                };
                let a_low = a_ratio <= thresholds.max_progress_ratio;
                let b_low = b_ratio <= thresholds.max_progress_ratio;
                if !a_low && !b_low {
                    continue;
                }
                let mut low_value_ids = Vec::new();
                if a_low {
                    low_value_ids.push(a.id.to_string());
                }
                if b_low {
                    low_value_ids.push(b.id.to_string());
                }
                let evidence = json!({
                    "project_type_code": type_code,
                    "shared_kinds": intersection(a_kinds, b_kinds),
                    "shared_deliverable_count": shared,
                    "jaccard": round6(ratio),
                    "thresholds": {
                        "min_jaccard": thresholds.min_jaccard,
                        "min_shared_kinds": thresholds.min_shared_kinds,
                        "max_progress_ratio": thresholds.max_progress_ratio,
                    },
                    "progress": [
                        {
                            "project_id": a.id.to_string(),
                            "key": a.key.clone(),
                            "name": a.name.clone(),
                            "completed": a_completed,
                            "total": a_total,
                            "progress_ratio": round6(a_ratio),
                            "run_count": run_counts.get(&a.id).copied().unwrap_or(0),
                            "low_value": a_low,
                        },
                        {
                            "project_id": b.id.to_string(),
                            "key": b.key.clone(),
                            "name": b.name.clone(),
                            "completed": b_completed,
                            "total": b_total,
                            "progress_ratio": round6(b_ratio),
                            "run_count": run_counts.get(&b.id).copied().unwrap_or(0),
                            "low_value": b_low,
                        },
                    ],
                    "low_value_project_ids": low_value_ids,
                });
                out.push(NewRecommendation::new(
                    "low_value_duplicate",
                    "project",
                    vec![a.id, b.id],
                    evidence,
                    json!({}),
                ));
            }
        }
    }

    Ok(out)
}

/// The project capability domain a deliverable belongs to, via its metadata, when that domain is
/// one of the project's linked capability domains.
fn deliverable_domain(
    deliverable: &DeliverableRow,
    project_domains: &BTreeMap<Uuid, String>,
    capability_domains: &HashMap<Uuid, Uuid>,
) -> Option<Uuid> {
    if let Some(raw) = deliverable.meta.get("domain_id").and_then(Value::as_str)
        && let Ok(domain_id) = Uuid::parse_str(raw)
        && project_domains.contains_key(&domain_id)
    {
        return Some(domain_id);
    }
    if let Some(raw) = deliverable
        .meta
        .get("capability_id")
        .and_then(Value::as_str)
        && let Ok(capability_id) = Uuid::parse_str(raw)
        && let Some(domain_id) = capability_domains.get(&capability_id)
        && project_domains.contains_key(domain_id)
    {
        return Some(*domain_id);
    }
    None
}

/// Flatten a payload document into leaf-path → canonical scalar value entries.
fn flatten_payload(payload: &Value, prefix: &str, out: &mut BTreeMap<String, String>) {
    match payload {
        Value::Object(map) => {
            if map.is_empty() {
                if !prefix.is_empty() {
                    out.insert(prefix.to_owned(), "{}".to_owned());
                }
                return;
            }
            for (key, value) in map {
                let path = if prefix.is_empty() {
                    key.clone()
                } else {
                    format!("{prefix}.{key}")
                };
                flatten_payload(value, &path, out);
            }
        }
        other => {
            if !prefix.is_empty() {
                out.insert(
                    prefix.to_owned(),
                    serde_json::to_string(other).unwrap_or_default(),
                );
            }
        }
    }
}

/// Compute near-duplicate catalogue recommendations over `authoring_asset` rows.
pub async fn compute_catalogue_recommendations_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    min_jaccard: f64,
) -> Result<Vec<NewRecommendation>, RecommendStoreError> {
    let assets: Vec<AssetRow> = sqlx::query_as(
        "SELECT id, kind, key, status, payload
           FROM authoring_asset
          WHERE tenant_id = $1
            AND kind IN ('job', 'department', 'capability')
            AND status IN ('draft', 'reviewed', 'published')
          ORDER BY kind, id",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;

    let mut by_kind: BTreeMap<String, Vec<&AssetRow>> = BTreeMap::new();
    for asset in &assets {
        by_kind.entry(asset.kind.clone()).or_default().push(asset);
    }

    let mut out = Vec::new();
    for (kind, group) in &by_kind {
        let flattened: Vec<BTreeMap<String, String>> = group
            .iter()
            .map(|asset| {
                let mut fields = BTreeMap::new();
                flatten_payload(&asset.payload, "", &mut fields);
                fields
            })
            .collect();
        for i in 0..group.len() {
            for j in (i + 1)..group.len() {
                let a = group[i];
                let b = group[j];
                let a_fields = &flattened[i];
                let b_fields = &flattened[j];
                let mut union: BTreeSet<String> = BTreeSet::new();
                union.extend(a_fields.keys().cloned());
                union.extend(b_fields.keys().cloned());
                if union.is_empty() {
                    continue;
                }
                let mut shared_fields = Vec::new();
                let mut differing_fields = Vec::new();
                let mut only_in_one = Vec::new();
                for field in &union {
                    match (a_fields.get(field), b_fields.get(field)) {
                        (Some(a_value), Some(b_value)) if a_value == b_value => {
                            shared_fields.push(field.clone());
                        }
                        (Some(_), Some(_)) => differing_fields.push(field.clone()),
                        _ => only_in_one.push(field.clone()),
                    }
                }
                let similarity = shared_fields.len() as f64 / union.len() as f64;
                if similarity < min_jaccard {
                    continue;
                }
                let evidence = json!({
                    "asset_kind": kind,
                    "shared_fields": shared_fields,
                    "differing_fields": differing_fields,
                    "only_in_one": only_in_one,
                    "jaccard": round6(similarity),
                    "thresholds": {"min_jaccard": min_jaccard},
                    "assets": [
                        {"id": a.id.to_string(), "key": a.key.clone(), "status": a.status.clone()},
                        {"id": b.id.to_string(), "key": b.key.clone(), "status": b.status.clone()},
                    ],
                    "suggested_actions": ["authoring.review", "authoring.publish", "archive"],
                });
                out.push(NewRecommendation::new(
                    "low_value_duplicate",
                    "asset",
                    vec![a.id, b.id],
                    evidence,
                    json!({}),
                ));
            }
        }
    }
    Ok(out)
}

/// Every capability carrying at least one required knowledge pin, with its packs.
pub async fn capabilities_with_required_knowledge_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<CapabilityRequirement>, RecommendStoreError> {
    let rows: Vec<KnowledgeRow> = sqlx::query_as(
        "SELECT ck.capability_id, c.code AS capability_code, ck.pack_key, ck.pack_version
           FROM capability_knowledge ck
           JOIN capability c
             ON c.tenant_id = ck.tenant_id AND c.id = ck.capability_id
          WHERE ck.tenant_id = $1 AND ck.required
            AND c.status = 'active'
          ORDER BY ck.capability_id, ck.pack_key, ck.pack_version",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;

    let mut grouped: Vec<CapabilityRequirement> = Vec::new();
    for row in rows {
        match grouped.last_mut() {
            Some(current) if current.capability_id == row.capability_id => {
                current.packs.push(RequiredPack {
                    pack_key: row.pack_key,
                    pack_version: row.pack_version,
                });
            }
            _ => grouped.push(CapabilityRequirement {
                capability_id: row.capability_id,
                capability_code: row.capability_code,
                packs: vec![RequiredPack {
                    pack_key: row.pack_key,
                    pack_version: row.pack_version,
                }],
            }),
        }
    }
    Ok(grouped)
}

/// The table and live-status predicate for one subject kind.
///
/// `programme` rows are live unless closed, archived, cancelled or retired; `project` rows
/// unless archived or closed; `capability` rows only while active (draft and retired are not
/// live); `authoring_asset` rows while draft, reviewed or published (the catalogue signal's
/// own selection). A deleted row is simply absent.
fn live_subject_table(subject_kind: &str) -> Option<(&'static str, &'static str)> {
    match subject_kind {
        "programme" => Some((
            "programme",
            "status NOT IN ('closed', 'archived', 'cancelled', 'retired')",
        )),
        "project" => Some(("project", "status NOT IN ('archived', 'closed')")),
        "capability" => Some(("capability", "status = 'active'")),
        "asset" => Some((
            "authoring_asset",
            "status IN ('draft', 'reviewed', 'published')",
        )),
        _ => None,
    }
}

/// Whether every subject id is a live row of `subject_kind` in the tenant.
///
/// Used by the emission guard and by `accepted_ref` resolution: a recommendation whose subject
/// row is missing or non-live is suppressed, and an accepted ref must name a live record.
pub async fn all_subjects_live_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    subject_kind: &str,
    subject_ids: &[Uuid],
) -> Result<bool, RecommendStoreError> {
    let Some((table, live)) = live_subject_table(subject_kind) else {
        return Ok(false);
    };
    if subject_ids.is_empty() {
        return Ok(false);
    }
    let unique: BTreeSet<Uuid> = subject_ids.iter().copied().collect();
    let sql = format!(
        "SELECT count(*) FROM {table}
          WHERE tenant_id = $1 AND id = ANY($2) AND {live}"
    );
    let count: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(unique.iter().copied().collect::<Vec<_>>())
        .fetch_one(&mut *conn)
        .await?;
    Ok(count == i64::try_from(unique.len()).unwrap_or(0))
}

/// The current status of each subject row that exists, keyed by id string.
async fn subject_states_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    subject_kind: &str,
    subject_ids: &[Uuid],
) -> Result<BTreeMap<String, String>, RecommendStoreError> {
    let Some((table, _live)) = live_subject_table(subject_kind) else {
        return Ok(BTreeMap::new());
    };
    if subject_ids.is_empty() {
        return Ok(BTreeMap::new());
    }
    let sql = format!(
        "SELECT id::text, status FROM {table}
          WHERE tenant_id = $1 AND id = ANY($2)"
    );
    let rows: Vec<(String, String)> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(subject_ids.to_vec())
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows.into_iter().collect())
}

/// The evidence fingerprint of one computed recommendation: a stable SHA-256 over the canonical
/// subject ids, kind/subject vocabulary, evidence, extra fields and the live status of every
/// subject row. Emission stores it and acceptance recomputes it in the same transaction.
pub async fn recommendation_fingerprint_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    item: &NewRecommendation,
) -> Result<String, RecommendStoreError> {
    let live_state =
        subject_states_tx(&mut *conn, tenant, &item.subject_kind, &item.subject_ids).await?;
    let subject_ids: Vec<String> = item
        .subject_ids
        .iter()
        .map(Uuid::to_string)
        .collect::<Vec<_>>();
    let document = json!({
        "kind": item.kind,
        "subject_kind": item.subject_kind,
        "subject_ids": subject_ids,
        "evidence": item.evidence,
        "extra": item.extra,
        "live_state": live_state,
    });
    let canonical = crate::outbox::canonical_json(&document);
    let bytes = serde_json::to_vec(&canonical)
        .map_err(|error| RecommendStoreError::Database(sqlx::Error::Encode(Box::new(error))))?;
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(&bytes);
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    Ok(out)
}

/// Upsert the computed recommendations as open rows, leave accepted/dismissed decisions alone,
/// and dismiss open rows whose evidence is no longer computed.
///
/// One `INSERT ... ON CONFLICT (tenant_id, kind, subject_kind, subject_ids) DO UPDATE ... WHERE
/// status = 'open'` per computed key: two concurrent passes race on the unique key and the
/// loser takes the conflict update instead of failing with 23505 (#3770 P7). The fingerprint
/// and `computed_at` are written with the evidence; an unchanged open row is left untouched.
pub async fn refresh_recommendations_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    computed: &[NewRecommendation],
) -> Result<RefreshSummary, RecommendStoreError> {
    let mut unique: BTreeMap<(String, String, Vec<Uuid>), &NewRecommendation> = BTreeMap::new();
    for item in computed {
        unique.entry(item.key()).or_insert(item);
    }

    let mut summary = RefreshSummary {
        evaluated: unique.len(),
        ..RefreshSummary::default()
    };
    let mut computed_keys: BTreeSet<(String, String, Vec<Uuid>)> = BTreeSet::new();

    for (key, item) in &unique {
        computed_keys.insert(key.clone());
        let fingerprint = recommendation_fingerprint_tx(&mut *conn, tenant, item).await?;
        let inserted: Option<bool> = sqlx::query_scalar(
            "INSERT INTO portfolio_recommendation
                 (tenant_id, kind, subject_kind, subject_ids, evidence, extra, status,
                  evidence_fingerprint, computed_at)
             VALUES ($1, $2, $3, $4, $5, $6, 'open', $7, now())
             ON CONFLICT (tenant_id, kind, subject_kind, subject_ids) DO UPDATE
                SET evidence = EXCLUDED.evidence,
                    extra = EXCLUDED.extra,
                    evidence_fingerprint = EXCLUDED.evidence_fingerprint,
                    computed_at = now(),
                    updated_at = now(),
                    version = portfolio_recommendation.version + 1
              WHERE portfolio_recommendation.status = 'open'
                AND (portfolio_recommendation.evidence IS DISTINCT FROM EXCLUDED.evidence
                     OR portfolio_recommendation.extra IS DISTINCT FROM EXCLUDED.extra
                     OR portfolio_recommendation.evidence_fingerprint
                        IS DISTINCT FROM EXCLUDED.evidence_fingerprint)
             RETURNING (xmax = 0)",
        )
        .bind(tenant.as_uuid())
        .bind(&item.kind)
        .bind(&item.subject_kind)
        .bind(item.subject_ids.as_slice())
        .bind(&item.evidence)
        .bind(&item.extra)
        .bind(&fingerprint)
        .fetch_optional(&mut *conn)
        .await?;
        match inserted {
            Some(true) => summary.created += 1,
            Some(false) => summary.updated += 1,
            None => summary.unchanged += 1,
        }
    }

    let open_rows: Vec<(Uuid, String, String, Vec<Uuid>)> = sqlx::query_as(
        "SELECT id, kind, subject_kind, subject_ids
           FROM portfolio_recommendation
          WHERE tenant_id = $1 AND status = 'open'
          ORDER BY id
          FOR UPDATE",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    for (id, kind, subject_kind, subject_ids) in open_rows {
        let key = (kind, subject_kind, subject_ids);
        if computed_keys.contains(&key) {
            continue;
        }
        sqlx::query(
            "UPDATE portfolio_recommendation
                SET status = 'dismissed', updated_at = now(), version = version + 1
              WHERE tenant_id = $1 AND id = $2 AND status = 'open'",
        )
        .bind(tenant.as_uuid())
        .bind(id)
        .execute(&mut *conn)
        .await?;
        summary.dismissed += 1;
    }

    let open: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM portfolio_recommendation WHERE tenant_id = $1 AND status = 'open'",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *conn)
    .await?;
    summary.open = usize::try_from(open).unwrap_or(0);
    Ok(summary)
}

/// List the tenant's recommendations, newest first, with optional status and kind filters.
pub async fn list_recommendations_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    status: Option<&str>,
    kind: Option<&str>,
    limit: i64,
) -> Result<Vec<RecommendationRecord>, RecommendStoreError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM portfolio_recommendation
          WHERE tenant_id = $1
            AND ($2::text IS NULL OR status = $2)
            AND ($3::text IS NULL OR kind = $3)
          ORDER BY created_at DESC, id DESC
          LIMIT $4"
    );
    let rows = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(status)
        .bind(kind)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// One page of recommendations with the truncation truth (#3770 P8).
#[derive(Clone, Debug)]
pub struct RecommendationPage {
    /// The rows on this page (`limit` or fewer).
    pub rows: Vec<RecommendationRecord>,
    /// Whether more rows exist beyond this page.
    pub truncated: bool,
    /// The offset of the next page when `truncated`.
    pub next_offset: Option<i64>,
    /// How many open recommendations the tenant has under the kind filter.
    pub open_count: usize,
}

/// List one page of recommendations, newest first, reporting truncation and the open count.
pub async fn list_recommendations_page_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    status: Option<&str>,
    kind: Option<&str>,
    limit: i64,
    offset: i64,
) -> Result<RecommendationPage, RecommendStoreError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM portfolio_recommendation
          WHERE tenant_id = $1
            AND ($2::text IS NULL OR status = $2)
            AND ($3::text IS NULL OR kind = $3)
          ORDER BY created_at DESC, id DESC
          LIMIT $4 OFFSET $5"
    );
    let mut rows = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(status)
        .bind(kind)
        .bind(limit + 1)
        .bind(offset)
        .fetch_all(&mut *conn)
        .await?;
    let truncated = i64::try_from(rows.len()).unwrap_or(0) > limit;
    if truncated {
        rows.truncate(usize::try_from(limit).unwrap_or(0));
    }
    let next_offset = truncated.then_some(offset + limit);
    let open_count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM portfolio_recommendation
          WHERE tenant_id = $1 AND status = 'open'
            AND ($2::text IS NULL OR kind = $2)",
    )
    .bind(tenant.as_uuid())
    .bind(kind)
    .fetch_one(&mut *conn)
    .await?;
    Ok(RecommendationPage {
        rows,
        truncated,
        next_offset,
        open_count: usize::try_from(open_count).unwrap_or(0),
    })
}

/// Read one recommendation or `None`.
pub async fn get_recommendation_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<RecommendationRecord>, RecommendStoreError> {
    let sql =
        format!("SELECT {COLUMNS} FROM portfolio_recommendation WHERE tenant_id = $1 AND id = $2");
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// Dismiss one open recommendation, guarded by its expected version (#3770 P7).
///
/// Returns `None` when the row moved (version mismatch) or is already accepted — nothing is
/// written in that case.
pub async fn dismiss_recommendation_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: i64,
    note: Option<&str>,
) -> Result<Option<RecommendationRecord>, RecommendStoreError> {
    let sql = format!(
        "UPDATE portfolio_recommendation
            SET status = 'dismissed', accepted_ref = NULL, note = $4, updated_at = now(),
                version = version + 1
          WHERE tenant_id = $1 AND id = $2 AND version = $3 AND status <> 'accepted'
          RETURNING {COLUMNS}"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(expected_version)
        .bind(note)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// Dismiss a stale open recommendation in the caller's transaction, guarded by its expected
/// version and leaving an accepted row untouched. Returns whether a row was dismissed.
pub async fn dismiss_stale_recommendation_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: i64,
) -> Result<bool, RecommendStoreError> {
    let result = sqlx::query(
        "UPDATE portfolio_recommendation
            SET status = 'dismissed', updated_at = now(), version = version + 1
          WHERE tenant_id = $1 AND id = $2 AND version = $3 AND status <> 'accepted'",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .bind(expected_version)
    .execute(&mut *conn)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Accept one recommendation with a version-guarded update (#3770 P4/P5/P7).
///
/// Stores the accepted ref, note, attribution (`accepted_by`/`accepted_at`), the recomputed
/// evidence and its fingerprint, and advances the version. Returns `None` when the row moved
/// (concurrent accept, version mismatch) or is already accepted — nothing is written then.
#[allow(clippy::too_many_arguments)]
pub async fn accept_recommendation_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: i64,
    accepted_ref: Option<&str>,
    note: Option<&str>,
    accepted_by: Uuid,
    fingerprint: &str,
    evidence: &Value,
    extra: &Value,
) -> Result<Option<RecommendationRecord>, RecommendStoreError> {
    let sql = format!(
        "UPDATE portfolio_recommendation
            SET status = 'accepted', accepted_ref = $4, note = $5,
                accepted_by = $6, accepted_at = now(),
                evidence = $7, extra = $8,
                evidence_fingerprint = $9,
                computed_at = coalesce(computed_at, now()),
                updated_at = now(), version = version + 1
          WHERE tenant_id = $1 AND id = $2 AND version = $3 AND status <> 'accepted'
          RETURNING {COLUMNS}"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(expected_version)
        .bind(accepted_ref)
        .bind(note)
        .bind(accepted_by)
        .bind(evidence)
        .bind(extra)
        .bind(fingerprint)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}
