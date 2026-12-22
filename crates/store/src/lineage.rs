//! `data.lineage_query` — the end-to-end lineage read model (roadmap H1-D3, DA-R02, DA-R09).
//!
//! One read over the recorded evidence: the ledgers and reference tables, stored refs, hashes,
//! snapshots/pages and pins. Every returned edge names the table, column and reference (or hash)
//! it was read from; a declared link whose target row or recorded reference is absent is not
//! guessed — it is reported in `gaps`, and the answer's `proven` flag is false.
//!
//! No second store and no shadow history: the read model composes the existing tables, the
//! `record_snapshot.json` artefact sources and the recorded columns. The gap register itself is a
//! committed JSON document (`docs/design/architecture/data-lineage-gaps.json`) read by the served
//! action and the acceptance harness from one source.

use std::collections::{HashMap, HashSet, VecDeque};

use conveyor_domain::TenantId;
use serde_json::Value;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

/// The gap register shared by the action and the non-compiling acceptance harness.
const GAP_REGISTER_JSON: &str =
    include_str!("../../../docs/design/architecture/data-lineage-gaps.json");

/// The knowledge-retrieval leaf ledger write path (0251, gap
/// `fetched_not_persisted_leaf_ids`). Declared from this module because
/// `crates/store/src/lib.rs` is outside this work package's edit allowlist; the ledger stays
/// in its own module rather than inside the read model (AP-28: lineage writes nothing).
#[path = "knowledge.rs"]
pub mod knowledge;

/// How one loose ledger reference is closed by the schema and/or validated by the read model.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReferenceClosure {
    /// A tenant-composite foreign key added by 0251 (the named constraint).
    ForeignKey(&'static str),
    /// A check constraint added by 0251 or an earlier migration (the named constraint).
    CheckConstraint(&'static str),
    /// A polymorphic reference: it cannot be a single-table FK; the discriminator column names
    /// the target node kind and the read model validates both against its node registry.
    Polymorphic(&'static str),
    /// A correlation id resolved through the recorded correlation columns named here.
    Correlation(&'static str),
    /// An external store/reference pinned by content identity or external id; never a table FK.
    External(&'static str),
    /// A deliberately unconstrained lifecycle boundary, documented in the migration.
    Deliberate(&'static str),
}

/// One loose ledger reference and its closure.
#[derive(Clone, Copy, Debug)]
pub struct ReferenceSpec {
    pub table: &'static str,
    pub column: &'static str,
    pub closure: ReferenceClosure,
    pub target: &'static str,
}

/// The typed reference registry for gap `loose_ledger_references` (0251). Every reference the
/// gap register names is declared once with the real constraint or read-model boundary that
/// closes it; the lineage loaders validate polymorphic and correlation references against this
/// registry and never claim a foreign key that does not exist in `migrations/`.
pub const REFERENCE_REGISTRY: [ReferenceSpec; 18] = [
    ReferenceSpec {
        table: "event",
        column: "aggregate_id",
        closure: ReferenceClosure::Polymorphic("aggregate_type"),
        target: "typed aggregate row",
    },
    ReferenceSpec {
        table: "event",
        column: "aggregate_type",
        closure: ReferenceClosure::CheckConstraint("event_aggregate_type_not_blank"),
        target: "reference discriminator",
    },
    ReferenceSpec {
        table: "audit_event",
        column: "resource_id",
        closure: ReferenceClosure::Polymorphic("resource_type"),
        target: "typed resource row",
    },
    ReferenceSpec {
        table: "action_invocation",
        column: "trace_id",
        closure: ReferenceClosure::Correlation(
            "inference_call.trace_id, conversation_turn.trace_id, run:<uuid>",
        ),
        target: "correlation peer rows",
    },
    ReferenceSpec {
        table: "inference_call",
        column: "run_id",
        closure: ReferenceClosure::Deliberate(
            "caller-supplied UsageContext attribution; the append-only ledger records calls whose run row is absent or pruned, so no FK is enforced; lineage names a missing run",
        ),
        target: "run",
    },
    ReferenceSpec {
        table: "eval_trace",
        column: "eval_run_id",
        closure: ReferenceClosure::ForeignKey("eval_trace_eval_run_fk"),
        target: "eval_run",
    },
    ReferenceSpec {
        table: "runner_artefact",
        column: "object_key",
        closure: ReferenceClosure::External(
            "runner_artefact_key_shape; content identity runner_artefact.sha256; MinIO object",
        ),
        target: "minio_object",
    },
    ReferenceSpec {
        table: "document",
        column: "external_ref",
        closure: ReferenceClosure::External(
            "document_external_ref_shape; strata pack key or external URL",
        ),
        target: "strata_pack or external_url",
    },
    ReferenceSpec {
        table: "knowledge_retrieval",
        column: "capability_id",
        closure: ReferenceClosure::Deliberate(
            "0104 deliberate no-FK: the metric ledger outlives a retired capability",
        ),
        target: "capability",
    },
    ReferenceSpec {
        table: "knowledge_retrieval",
        column: "run_id",
        closure: ReferenceClosure::ForeignKey("knowledge_retrieval_run_fk"),
        target: "run",
    },
    ReferenceSpec {
        table: "development_project",
        column: "issue_ref",
        closure: ReferenceClosure::CheckConstraint("development_project_issue_ref_shape"),
        target: "github_issue",
    },
    ReferenceSpec {
        table: "development_step",
        column: "evidence",
        closure: ReferenceClosure::CheckConstraint(
            "development_step_evidence_is_object; conveyor_domain::development::validate_evidence",
        ),
        target: "pinned delivery evidence",
    },
    ReferenceSpec {
        table: "development_closure",
        column: "pr_url",
        closure: ReferenceClosure::CheckConstraint("development_closure_reference_shape"),
        target: "github_pull_request",
    },
    ReferenceSpec {
        table: "development_closure",
        column: "ci_run_id",
        closure: ReferenceClosure::CheckConstraint("development_closure_reference_shape"),
        target: "github_check_run",
    },
    ReferenceSpec {
        table: "development_closure",
        column: "merge_sha",
        closure: ReferenceClosure::CheckConstraint("development_closure_reference_shape"),
        target: "git_commit",
    },
    ReferenceSpec {
        table: "development_closure",
        column: "deployed_digest",
        closure: ReferenceClosure::CheckConstraint("development_closure_reference_shape"),
        target: "deployed_image_digest",
    },
    ReferenceSpec {
        table: "development_closure",
        column: "live_check",
        closure: ReferenceClosure::CheckConstraint("development_closure_live_check_is_object"),
        target: "live_probe_observation",
    },
    ReferenceSpec {
        table: "development_closure",
        column: "closure",
        closure: ReferenceClosure::CheckConstraint("development_closure_document_is_object"),
        target: "closure_document",
    },
];

/// The registry entry for one loose reference, when the gap register names it.
pub fn reference_spec(table: &str, column: &str) -> Option<&'static ReferenceSpec> {
    REFERENCE_REGISTRY
        .iter()
        .find(|spec| spec.table == table && spec.column == column)
}

/// Whether a polymorphic discriminator names a node kind the read model can resolve. A
/// discriminator outside this list is not a registered reference type.
pub fn is_registered_reference_kind(kind: &str) -> bool {
    matches!(
        kind,
        "card"
            | "document"
            | "run"
            | "run_step"
            | "project"
            | "board"
            | "governed_asset"
            | "architecture_artifact"
            | "architecture_contract"
            | "feature"
            | "runner_artefact"
            | "tool_call"
            | "list"
            | "process"
            | "workflow"
            | "procedure"
            | "capability"
            | "knowledge_retrieval"
            | "approval"
            | "development_project"
            | "tool"
            | "model_element"
            | "benefit_profile"
            | "programme"
            | "value_stream"
            | "nonfunctional_requirement"
            | "strategy_set"
            | "campaign"
    )
}

/// The subject kinds `data.lineage_query` accepts.
pub const SUBJECT_TYPES: [&str; 12] = [
    "document",
    "output_page",
    "record_page",
    "card",
    "run",
    "strata_pack",
    "action_invocation",
    "event",
    "audit_event",
    "knowledge_retrieval",
    "knowledge_leaf",
    "gaps",
];

/// One node on a lineage path.
#[derive(Clone, Debug)]
pub struct LineageNode {
    pub node_type: String,
    pub id: String,
    pub table: Option<String>,
    pub label: Option<String>,
    pub sha256: Option<String>,
    pub path: Option<String>,
    pub version: Option<i64>,
    pub source_sha: Option<String>,
}

/// The recorded evidence one edge cites: table, column and the reference/hash value.
#[derive(Clone, Debug)]
pub struct LineageEvidence {
    pub table: String,
    pub column: String,
    pub value: String,
    pub sha256: Option<String>,
}

/// One evidenced edge; `from` is the source and `to` is what derives from it.
#[derive(Clone, Debug)]
pub struct LineageEdge {
    pub from: LineageNode,
    pub to: LineageNode,
    pub relation: String,
    pub evidence: LineageEvidence,
}

/// One named gap: a missing link or a known open provenance gap with its owner.
#[derive(Clone, Debug)]
pub struct LineageGap {
    pub code: String,
    pub subject_type: String,
    pub subject_id: String,
    pub relation: String,
    pub detail: String,
    pub owner: String,
    pub status: String,
    pub evidence: Option<String>,
}

/// The query answer for one subject.
#[derive(Clone, Debug)]
pub struct LineageGraph {
    pub subject: LineageNode,
    pub ancestors: Vec<LineageEdge>,
    pub descendants: Vec<LineageEdge>,
    pub gaps: Vec<LineageGap>,
    pub proven: bool,
}

/// The query input, already validated into primitives by the action layer.
#[derive(Clone, Debug)]
pub struct LineageQuery {
    pub subject_type: String,
    pub subject_id: Option<String>,
    pub version: Option<i64>,
    pub direction: String,
    pub max_depth: Option<u32>,
}

/// Why a lineage query could not answer.
#[derive(Debug, thiserror::Error)]
pub enum LineageStoreError {
    #[error("unsupported subject type {0:?}")]
    UnknownSubjectType(String),
    #[error("subject_id is required for this subject type")]
    MissingSubjectId,
    #[error("{0}")]
    InvalidSubjectId(String),
    #[error("{0}")]
    InvalidDirection(String),
    #[error("no {0} in this tenant matches the subject")]
    NotFound(&'static str),
    #[error("the lineage gap register is unreadable: {0}")]
    GapRegister(String),
    #[error("database: {0}")]
    Database(#[from] sqlx::Error),
}

impl LineageNode {
    fn row(node_type: &str, table: &str, id: Uuid) -> Self {
        Self {
            node_type: node_type.to_owned(),
            id: id.to_string(),
            table: Some(table.to_owned()),
            label: None,
            sha256: None,
            path: None,
            version: None,
            source_sha: None,
        }
    }
}

impl LineageEvidence {
    fn column(table: &str, column: &str, value: impl Into<String>) -> Self {
        Self {
            table: table.to_owned(),
            column: column.to_owned(),
            value: value.into(),
            sha256: None,
        }
    }

    fn with_sha(mut self, sha: Option<&str>) -> Self {
        self.sha256 = sha.map(str::to_owned);
        self
    }
}

fn edge(
    from: LineageNode,
    to: LineageNode,
    relation: &str,
    evidence: LineageEvidence,
) -> LineageEdge {
    LineageEdge {
        from,
        to,
        relation: relation.to_owned(),
        evidence,
    }
}

fn open_gap(
    code: &str,
    subject_type: &str,
    subject_id: &str,
    relation: &str,
    detail: impl Into<String>,
    owner: &str,
) -> LineageGap {
    LineageGap {
        code: code.to_owned(),
        subject_type: subject_type.to_owned(),
        subject_id: subject_id.to_owned(),
        relation: relation.to_owned(),
        detail: detail.into(),
        owner: owner.to_owned(),
        status: "open".to_owned(),
        evidence: None,
    }
}

#[derive(Clone, Debug, Default)]
struct Neighbors {
    incoming: Vec<LineageEdge>,
    outgoing: Vec<LineageEdge>,
    gaps: Vec<LineageGap>,
}

impl Neighbors {
    fn incoming(&mut self, edge: LineageEdge) {
        self.incoming.push(edge);
    }

    fn outgoing(&mut self, edge: LineageEdge) {
        self.outgoing.push(edge);
    }

    fn gap(&mut self, gap: LineageGap) {
        self.gaps.push(gap);
    }
}

struct Loader<'a> {
    conn: &'a mut PgConnection,
    tenant: Uuid,
}

/// Parse a record_page / output_page reference into a UUID.
fn parse_uuid_reference(raw: &str) -> Option<Uuid> {
    let text = raw.trim();
    if let Ok(id) = Uuid::parse_str(text) {
        return Some(id);
    }
    for prefix in ["docs/output-", "output-"] {
        if let Some(rest) = text.strip_prefix(prefix)
            && let Some(stem) = rest.strip_suffix(".html")
            && let Ok(id) = Uuid::parse_str(stem)
        {
            return Some(id);
        }
    }
    None
}

fn edge_key(edge: &LineageEdge) -> String {
    format!(
        "{}|{}|{}|{}|{}|{}|{}|{}",
        edge.from.node_type,
        edge.from.id,
        edge.to.node_type,
        edge.to.id,
        edge.relation,
        edge.evidence.table,
        edge.evidence.column,
        edge.evidence.value
    )
}

fn sort_edges(edges: &mut [LineageEdge]) {
    edges.sort_by_key(edge_key);
}

fn gap_key(gap: &LineageGap) -> String {
    format!(
        "{}|{}|{}|{}|{}",
        gap.code, gap.subject_type, gap.subject_id, gap.relation, gap.detail
    )
}

fn read_gap_register() -> Result<Vec<LineageGap>, LineageStoreError> {
    let value: Value = serde_json::from_str(GAP_REGISTER_JSON)
        .map_err(|error| LineageStoreError::GapRegister(error.to_string()))?;
    let entries = value
        .get("gaps")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut gaps = Vec::with_capacity(entries.len());
    for entry in entries {
        let text = |key: &str| {
            entry
                .get(key)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned()
        };
        let evidence = entry
            .get("evidence")
            .and_then(Value::as_str)
            .filter(|text| !text.trim().is_empty())
            .map(str::to_owned);
        gaps.push(LineageGap {
            code: text("code"),
            subject_type: "gaps".to_owned(),
            subject_id: "all".to_owned(),
            relation: text("relation"),
            detail: text("detail"),
            owner: text("owner"),
            status: text("status"),
            evidence,
        });
    }
    Ok(gaps)
}

/// Answer one lineage query inside the caller's transaction and tenant.
pub async fn query_lineage_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    query: &LineageQuery,
) -> Result<LineageGraph, LineageStoreError> {
    let direction = query.direction.trim().to_ascii_lowercase();
    if !matches!(direction.as_str(), "ancestors" | "descendants" | "both") {
        return Err(LineageStoreError::InvalidDirection(format!(
            "{:?} is not a lineage direction; expected ancestors, descendants or both",
            query.direction
        )));
    }
    if query.subject_type == "gaps" {
        let gaps = read_gap_register()?;
        let proven = gaps.iter().all(|gap| gap.status == "closed");
        return Ok(LineageGraph {
            subject: LineageNode {
                node_type: "gaps".to_owned(),
                id: "all".to_owned(),
                table: None,
                label: Some("lineage gaps register".to_owned()),
                sha256: None,
                path: None,
                version: None,
                source_sha: None,
            },
            ancestors: Vec::new(),
            descendants: Vec::new(),
            gaps,
            proven,
        });
    }
    if !SUBJECT_TYPES.contains(&query.subject_type.as_str()) {
        return Err(LineageStoreError::UnknownSubjectType(
            query.subject_type.clone(),
        ));
    }

    let mut loader = Loader {
        conn,
        tenant: tenant.as_uuid(),
    };
    let subject = resolve_subject(&mut loader, query).await?;

    let max_depth = query.max_depth.unwrap_or(4).clamp(1, 6) as usize;
    let want_ancestors = matches!(direction.as_str(), "ancestors" | "both");
    let want_descendants = matches!(direction.as_str(), "descendants" | "both");

    let mut cache: HashMap<(String, String), Neighbors> = HashMap::new();
    let mut gaps: Vec<LineageGap> = Vec::new();
    let mut gaps_seen: HashSet<String> = HashSet::new();
    let mut ancestors: Vec<LineageEdge> = Vec::new();
    let mut descendants: Vec<LineageEdge> = Vec::new();

    if want_ancestors {
        let mut ancestor_seen: HashSet<String> = HashSet::new();
        let mut visited: HashSet<(String, String)> = HashSet::new();
        let mut queue: VecDeque<(LineageNode, usize)> = VecDeque::new();
        visited.insert((subject.node_type.clone(), subject.id.clone()));
        queue.push_back((subject.clone(), 0));
        while let Some((current, depth)) = queue.pop_front() {
            if depth >= max_depth {
                continue;
            }
            let neighbors = load_neighbors(&mut loader, &mut cache, &current).await?;
            for gap in &neighbors.gaps {
                if gaps_seen.insert(gap_key(gap)) {
                    gaps.push(gap.clone());
                }
            }
            for edge in &neighbors.incoming {
                if ancestor_seen.insert(edge_key(edge)) {
                    ancestors.push(edge.clone());
                }
                let next = edge.from.clone();
                if visited.insert((next.node_type.clone(), next.id.clone())) {
                    queue.push_back((next, depth + 1));
                }
            }
        }
    }
    if want_descendants {
        let mut descendant_seen: HashSet<String> = HashSet::new();
        let mut visited: HashSet<(String, String)> = HashSet::new();
        let mut queue: VecDeque<(LineageNode, usize)> = VecDeque::new();
        visited.insert((subject.node_type.clone(), subject.id.clone()));
        queue.push_back((subject.clone(), 0));
        while let Some((current, depth)) = queue.pop_front() {
            if depth >= max_depth {
                continue;
            }
            let neighbors = load_neighbors(&mut loader, &mut cache, &current).await?;
            for gap in &neighbors.gaps {
                if gaps_seen.insert(gap_key(gap)) {
                    gaps.push(gap.clone());
                }
            }
            for edge in &neighbors.outgoing {
                if descendant_seen.insert(edge_key(edge)) {
                    descendants.push(edge.clone());
                }
                let next = edge.to.clone();
                if visited.insert((next.node_type.clone(), next.id.clone())) {
                    queue.push_back((next, depth + 1));
                }
            }
        }
    }

    sort_edges(&mut ancestors);
    sort_edges(&mut descendants);
    let proven = !gaps.iter().any(|gap| gap.status != "closed");

    Ok(LineageGraph {
        subject,
        ancestors,
        descendants,
        gaps,
        proven,
    })
}

async fn load_neighbors(
    loader: &mut Loader<'_>,
    cache: &mut HashMap<(String, String), Neighbors>,
    node: &LineageNode,
) -> Result<Neighbors, sqlx::Error> {
    let key = (node.node_type.clone(), node.id.clone());
    if let Some(hit) = cache.get(&key) {
        return Ok(hit.clone());
    }
    let neighbors = loader.neighbors(node).await?;
    cache.insert(key, neighbors.clone());
    Ok(neighbors)
}

async fn resolve_subject(
    loader: &mut Loader<'_>,
    query: &LineageQuery,
) -> Result<LineageNode, LineageStoreError> {
    let raw = query.subject_id.as_deref().unwrap_or("").trim().to_owned();
    let ledger_subject = match query.subject_type.as_str() {
        "action_invocation" => Some((
            "action_invocation",
            "action_invocation",
            "action invocation",
        )),
        "event" => Some(("event", "event", "event")),
        "audit_event" => Some(("audit_event", "audit_event", "audit event")),
        "knowledge_retrieval" => Some((
            "knowledge_retrieval",
            "knowledge_retrieval",
            "knowledge retrieval",
        )),
        "knowledge_leaf" => Some((
            "knowledge_leaf",
            "knowledge_retrieval_leaf",
            "knowledge leaf",
        )),
        _ => None,
    };
    if let Some((kind, table, what)) = ledger_subject {
        if raw.is_empty() {
            return Err(LineageStoreError::MissingSubjectId);
        }
        let id = Uuid::parse_str(&raw).map_err(|_| {
            LineageStoreError::InvalidSubjectId(format!("{raw:?} is not a {what} id"))
        })?;
        return loader
            .exists_subject(kind, table, id)
            .await?
            .ok_or(LineageStoreError::NotFound(what));
    }
    match query.subject_type.as_str() {
        "document" => {
            if raw.is_empty() {
                return Err(LineageStoreError::MissingSubjectId);
            }
            let id = Uuid::parse_str(&raw).map_err(|_| {
                LineageStoreError::InvalidSubjectId(format!("{raw:?} is not a document id"))
            })?;
            loader
                .document_node(id)
                .await?
                .ok_or(LineageStoreError::NotFound("document"))
        }
        "output_page" => {
            if raw.is_empty() {
                return Err(LineageStoreError::MissingSubjectId);
            }
            let id = parse_uuid_reference(&raw).ok_or_else(|| {
                LineageStoreError::InvalidSubjectId(format!(
                    "{raw:?} is not an output page path or document id"
                ))
            })?;
            let row = sqlx::query(
                "SELECT id, title, content_hash, version
                   FROM document WHERE tenant_id = $1 AND id = $2",
            )
            .bind(loader.tenant)
            .bind(id)
            .fetch_optional(&mut *loader.conn)
            .await?
            .ok_or(LineageStoreError::NotFound("output page"))?;
            let path = format!("docs/output-{id}.html");
            Ok(LineageNode {
                node_type: "output_page".to_owned(),
                id: path.clone(),
                table: Some("document".to_owned()),
                label: Some(row.get::<String, _>("title")),
                sha256: row.get::<Option<String>, _>("content_hash"),
                path: Some(path),
                version: Some(row.get::<i64, _>("version")),
                source_sha: None,
            })
        }
        "record_page" => {
            if raw.is_empty() {
                return Err(LineageStoreError::MissingSubjectId);
            }
            let row = if let Ok(id) = Uuid::parse_str(&raw) {
                sqlx::query(
                    "SELECT id, version, path, sha256 FROM record_page
                      WHERE tenant_id = $1 AND id = $2",
                )
                .bind(loader.tenant)
                .bind(id)
                .fetch_optional(&mut *loader.conn)
                .await?
            } else {
                sqlx::query(
                    "SELECT id, version, path, sha256 FROM record_page
                      WHERE tenant_id = $1 AND path = $2
                        AND ($3::bigint IS NULL OR version = $3)
                      ORDER BY version DESC, id DESC LIMIT 1",
                )
                .bind(loader.tenant)
                .bind(&raw)
                .bind(query.version)
                .fetch_optional(&mut *loader.conn)
                .await?
            };
            let row = row.ok_or(LineageStoreError::NotFound("record page"))?;
            let path: String = row.get("path");
            Ok(LineageNode {
                node_type: "record_page".to_owned(),
                id: row.get::<Uuid, _>("id").to_string(),
                table: Some("record_page".to_owned()),
                label: Some(path.clone()),
                sha256: Some(row.get::<String, _>("sha256")),
                path: Some(path),
                version: Some(row.get::<i64, _>("version")),
                source_sha: None,
            })
        }
        "card" => {
            if raw.is_empty() {
                return Err(LineageStoreError::MissingSubjectId);
            }
            let id = Uuid::parse_str(&raw).map_err(|_| {
                LineageStoreError::InvalidSubjectId(format!("{raw:?} is not a card id"))
            })?;
            loader
                .card_node(id)
                .await?
                .ok_or(LineageStoreError::NotFound("card"))
        }
        "run" => {
            if raw.is_empty() {
                return Err(LineageStoreError::MissingSubjectId);
            }
            let id = Uuid::parse_str(&raw).map_err(|_| {
                LineageStoreError::InvalidSubjectId(format!("{raw:?} is not a run id"))
            })?;
            loader
                .run_node(id)
                .await?
                .ok_or(LineageStoreError::NotFound("run"))
        }
        "strata_pack" => {
            if raw.is_empty() {
                return Err(LineageStoreError::MissingSubjectId);
            }
            let exists: bool = sqlx::query_scalar(
                "SELECT EXISTS(
                    SELECT 1 FROM capability_knowledge WHERE tenant_id = $1 AND pack_key = $2
                    UNION ALL
                    SELECT 1 FROM procedure WHERE tenant_id = $1 AND knowledge_pack_ref = $2
                    UNION ALL
                    SELECT 1 FROM process WHERE tenant_id = $1 AND knowledge_pack_ref = $2
                    UNION ALL
                    SELECT 1 FROM document WHERE tenant_id = $1 AND external_ref = $2
                 )",
            )
            .bind(loader.tenant)
            .bind(&raw)
            .fetch_one(&mut *loader.conn)
            .await?;
            if !exists {
                return Err(LineageStoreError::NotFound("strata pack"));
            }
            Ok(LineageNode {
                node_type: "strata_pack".to_owned(),
                id: raw.clone(),
                table: Some("capability_knowledge".to_owned()),
                label: Some(raw),
                sha256: None,
                path: None,
                version: query.version,
                source_sha: None,
            })
        }
        other => Err(LineageStoreError::UnknownSubjectType(other.to_owned())),
    }
}

impl Loader<'_> {
    /// Resolve a ledger row subject by its primary key inside the caller's tenant. The table
    /// name comes from a fixed list of lineage ledger tables, never from input.
    async fn exists_subject(
        &mut self,
        kind: &str,
        table: &str,
        id: Uuid,
    ) -> Result<Option<LineageNode>, sqlx::Error> {
        let sql = match table {
            "action_invocation" => {
                "SELECT EXISTS(SELECT 1 FROM action_invocation WHERE tenant_id = $1 AND id = $2)"
            }
            "event" => "SELECT EXISTS(SELECT 1 FROM event WHERE tenant_id = $1 AND id = $2)",
            "audit_event" => {
                "SELECT EXISTS(SELECT 1 FROM audit_event WHERE tenant_id = $1 AND id = $2)"
            }
            "knowledge_retrieval" => {
                "SELECT EXISTS(SELECT 1 FROM knowledge_retrieval WHERE tenant_id = $1 AND id = $2)"
            }
            "knowledge_retrieval_leaf" => {
                "SELECT EXISTS(SELECT 1 FROM knowledge_retrieval_leaf WHERE tenant_id = $1 AND id = $2)"
            }
            _ => return Ok(None),
        };
        let exists: bool = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .bind(self.tenant)
            .bind(id)
            .fetch_one(&mut *self.conn)
            .await?;
        Ok(exists.then(|| LineageNode::row(kind, table, id)))
    }

    async fn neighbors(&mut self, node: &LineageNode) -> Result<Neighbors, sqlx::Error> {
        let mut neighbors = match node.node_type.as_str() {
            "document" => self.load_document(node).await?,
            "output_page" => self.load_output_page(node).await?,
            "record_page" => self.load_record_page(node).await?,
            "artefact" => self.load_artefact(node).await?,
            "card" => self.load_card(node).await?,
            "run" => self.load_run(node).await?,
            "run_step" => self.load_run_step(node).await?,
            "tool_call" => self.load_tool_call(node).await?,
            "inference_call" => self.load_inference_call(node).await?,
            "action_invocation" => self.load_action_invocation(node).await?,
            "audit_event" => self.load_audit_event(node).await?,
            "event" => self.load_event(node).await?,
            "card_ledger" => self.load_card_ledger(node).await?,
            "decision" => self.load_decision(node).await?,
            "revision" => self.load_revision(node).await?,
            "board" => self.load_board(node).await?,
            "strata_pack" => self.load_strata_pack(node).await?,
            "capability" => self.load_capability(node).await?,
            "knowledge_retrieval" => self.load_knowledge_retrieval(node).await?,
            "knowledge_leaf" => self.load_knowledge_leaf(node).await?,
            "procedure" => self.load_procedure(node).await?,
            "process" => self.load_process(node).await?,
            "runner_artefact" => self.load_runner_artefact(node).await?,
            "runner_run" => self.load_runner_run(node).await?,
            "minio_object" => self.load_minio_object(node).await?,
            // A snapshot itself is an input with no outgoing-from-ancestor reader; the record
            // page and artefact loaders carry the snapshot's edges.
            "record_snapshot"
            | "project"
            | "list"
            | "tool"
            | "governed_asset"
            | "architecture_artifact"
            | "architecture_contract"
            | "feature"
            | "workflow"
            | "capability_agent"
            | "job" => Neighbors::default(),
            _ => Neighbors::default(),
        };
        let (trace_in, trace_out, trace_gaps) = self.load_trace_links(node).await?;
        neighbors.incoming.extend(trace_in);
        neighbors.outgoing.extend(trace_out);
        neighbors.gaps.extend(trace_gaps);
        Ok(neighbors)
    }

    // ── reusable row-node lookups ─────────────────────────────────────────────────────────

    async fn document_node(&mut self, id: Uuid) -> Result<Option<LineageNode>, sqlx::Error> {
        let row = sqlx::query(
            "SELECT id, title, content_hash, version FROM document
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_optional(&mut *self.conn)
        .await?;
        Ok(row.map(|row| {
            let mut node = LineageNode::row("document", "document", row.get("id"));
            node.label = Some(row.get::<String, _>("title"));
            node.sha256 = row.get::<Option<String>, _>("content_hash");
            node.version = Some(row.get::<i64, _>("version"));
            node
        }))
    }

    async fn card_node(&mut self, id: Uuid) -> Result<Option<LineageNode>, sqlx::Error> {
        let row =
            sqlx::query("SELECT id, name, version FROM card WHERE tenant_id = $1 AND id = $2")
                .bind(self.tenant)
                .bind(id)
                .fetch_optional(&mut *self.conn)
                .await?;
        Ok(row.map(|row| {
            let mut node = LineageNode::row("card", "card", row.get("id"));
            node.label = Some(row.get::<String, _>("name"));
            node.version = Some(row.get::<i64, _>("version"));
            node
        }))
    }

    async fn run_node(&mut self, id: Uuid) -> Result<Option<LineageNode>, sqlx::Error> {
        let row =
            sqlx::query("SELECT id, status, version FROM run WHERE tenant_id = $1 AND id = $2")
                .bind(self.tenant)
                .bind(id)
                .fetch_optional(&mut *self.conn)
                .await?;
        Ok(row.map(|row| {
            let mut node = LineageNode::row("run", "run", row.get("id"));
            node.label = Some(row.get::<String, _>("status"));
            node.version = Some(row.get::<i64, _>("version"));
            node
        }))
    }

    async fn run_step_node(&mut self, id: Uuid) -> Result<Option<LineageNode>, sqlx::Error> {
        let row = sqlx::query(
            "SELECT id, position, action, output_hash FROM run_step
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_optional(&mut *self.conn)
        .await?;
        Ok(row.map(|row| {
            let position: i32 = row.get("position");
            let action: String = row.get("action");
            let mut node = LineageNode::row("run_step", "run_step", row.get("id"));
            node.label = Some(format!("{position}: {action}"));
            node.sha256 = row.get::<Option<String>, _>("output_hash");
            node
        }))
    }

    async fn project_node(&mut self, id: Uuid) -> Result<Option<LineageNode>, sqlx::Error> {
        let row =
            sqlx::query("SELECT id, name, version FROM project WHERE tenant_id = $1 AND id = $2")
                .bind(self.tenant)
                .bind(id)
                .fetch_optional(&mut *self.conn)
                .await?;
        Ok(row.map(|row| {
            let mut node = LineageNode::row("project", "project", row.get("id"));
            node.label = Some(row.get::<String, _>("name"));
            node.version = Some(row.get::<i64, _>("version"));
            node
        }))
    }

    async fn board_node(&mut self, id: Uuid) -> Result<Option<LineageNode>, sqlx::Error> {
        let row = sqlx::query("SELECT id, name FROM board WHERE tenant_id = $1 AND id = $2")
            .bind(self.tenant)
            .bind(id)
            .fetch_optional(&mut *self.conn)
            .await?;
        Ok(row.map(|row| {
            let mut node = LineageNode::row("board", "board", row.get("id"));
            node.label = Some(row.get::<String, _>("name"));
            node
        }))
    }

    async fn resolve_node(
        &mut self,
        kind: &str,
        id: Uuid,
    ) -> Result<Option<LineageNode>, sqlx::Error> {
        match kind {
            "card" => self.card_node(id).await,
            "document" => self.document_node(id).await,
            "run" => self.run_node(id).await,
            "run_step" => self.run_step_node(id).await,
            "project" => self.project_node(id).await,
            "board" => self.board_node(id).await,
            "governed_asset" => {
                let row = sqlx::query(
                    "SELECT id, title FROM governed_asset WHERE tenant_id = $1 AND id = $2",
                )
                .bind(self.tenant)
                .bind(id)
                .fetch_optional(&mut *self.conn)
                .await?;
                Ok(row.map(|row| {
                    let mut node =
                        LineageNode::row("governed_asset", "governed_asset", row.get("id"));
                    node.label = Some(row.get::<String, _>("title"));
                    node
                }))
            }
            "architecture_artifact" => {
                let row = sqlx::query(
                    "SELECT id, title FROM architecture_artifact WHERE tenant_id = $1 AND id = $2",
                )
                .bind(self.tenant)
                .bind(id)
                .fetch_optional(&mut *self.conn)
                .await?;
                Ok(row.map(|row| {
                    let mut node = LineageNode::row(
                        "architecture_artifact",
                        "architecture_artifact",
                        row.get("id"),
                    );
                    node.label = Some(row.get::<String, _>("title"));
                    node
                }))
            }
            "architecture_contract" => {
                let row = sqlx::query(
                    "SELECT id, title FROM architecture_contract WHERE tenant_id = $1 AND id = $2",
                )
                .bind(self.tenant)
                .bind(id)
                .fetch_optional(&mut *self.conn)
                .await?;
                Ok(row.map(|row| {
                    let mut node = LineageNode::row(
                        "architecture_contract",
                        "architecture_contract",
                        row.get("id"),
                    );
                    node.label = Some(row.get::<String, _>("title"));
                    node
                }))
            }
            "feature" => {
                let row =
                    sqlx::query("SELECT id, name FROM feature WHERE tenant_id = $1 AND id = $2")
                        .bind(self.tenant)
                        .bind(id)
                        .fetch_optional(&mut *self.conn)
                        .await?;
                Ok(row.map(|row| {
                    let mut node = LineageNode::row("feature", "feature", row.get("id"));
                    node.label = Some(row.get::<String, _>("name"));
                    node
                }))
            }
            "runner_artefact" => {
                let row = sqlx::query(
                    "SELECT id, name, sha256 FROM runner_artefact
                      WHERE tenant_id = $1 AND id = $2",
                )
                .bind(self.tenant)
                .bind(id)
                .fetch_optional(&mut *self.conn)
                .await?;
                Ok(row.map(|row| {
                    let mut node =
                        LineageNode::row("runner_artefact", "runner_artefact", row.get("id"));
                    node.label = Some(row.get::<String, _>("name"));
                    node.sha256 = Some(row.get::<String, _>("sha256"));
                    node
                }))
            }
            "tool_call" => {
                let row = sqlx::query(
                    "SELECT id, tool_key, input_hash FROM tool_call
                      WHERE tenant_id = $1 AND id = $2",
                )
                .bind(self.tenant)
                .bind(id)
                .fetch_optional(&mut *self.conn)
                .await?;
                Ok(row.map(|row| {
                    let mut node = LineageNode::row("tool_call", "tool_call", row.get("id"));
                    node.label = Some(row.get::<String, _>("tool_key"));
                    node.sha256 = Some(row.get::<String, _>("input_hash"));
                    node
                }))
            }
            "list" => {
                let row = sqlx::query("SELECT id, name FROM list WHERE tenant_id = $1 AND id = $2")
                    .bind(self.tenant)
                    .bind(id)
                    .fetch_optional(&mut *self.conn)
                    .await?;
                Ok(row.map(|row| {
                    let mut node = LineageNode::row("list", "list", row.get("id"));
                    node.label = Some(row.get::<String, _>("name"));
                    node
                }))
            }
            "process" => {
                let row =
                    sqlx::query("SELECT id, title FROM process WHERE tenant_id = $1 AND id = $2")
                        .bind(self.tenant)
                        .bind(id)
                        .fetch_optional(&mut *self.conn)
                        .await?;
                Ok(row.map(|row| {
                    let mut node = LineageNode::row("process", "process", row.get("id"));
                    node.label = Some(row.get::<String, _>("title"));
                    node
                }))
            }
            "workflow" => {
                let row = sqlx::query("SELECT id FROM workflow WHERE tenant_id = $1 AND id = $2")
                    .bind(self.tenant)
                    .bind(id)
                    .fetch_optional(&mut *self.conn)
                    .await?;
                Ok(row.map(|row| LineageNode::row("workflow", "workflow", row.get("id"))))
            }
            "procedure" => {
                let row =
                    sqlx::query("SELECT id, title FROM procedure WHERE tenant_id = $1 AND id = $2")
                        .bind(self.tenant)
                        .bind(id)
                        .fetch_optional(&mut *self.conn)
                        .await?;
                Ok(row.map(|row| {
                    let mut node = LineageNode::row("procedure", "procedure", row.get("id"));
                    node.label = Some(row.get::<String, _>("title"));
                    node
                }))
            }
            "capability" => {
                let row = sqlx::query(
                    "SELECT id, code, label FROM capability WHERE tenant_id = $1 AND id = $2",
                )
                .bind(self.tenant)
                .bind(id)
                .fetch_optional(&mut *self.conn)
                .await?;
                Ok(row.map(|row| {
                    let code: String = row.get("code");
                    let label: String = row.get("label");
                    let mut node = LineageNode::row("capability", "capability", row.get("id"));
                    node.label = Some(format!("{code}: {label}"));
                    node
                }))
            }
            "knowledge_retrieval" => {
                let row = sqlx::query(
                    "SELECT id, packs, hits FROM knowledge_retrieval
                      WHERE tenant_id = $1 AND id = $2",
                )
                .bind(self.tenant)
                .bind(id)
                .fetch_optional(&mut *self.conn)
                .await?;
                Ok(row.map(|row| {
                    let packs: i32 = row.get("packs");
                    let hits: i32 = row.get("hits");
                    let mut node = LineageNode::row(
                        "knowledge_retrieval",
                        "knowledge_retrieval",
                        row.get("id"),
                    );
                    node.label = Some(format!("packs={packs} hits={hits}"));
                    node
                }))
            }
            "approval" => {
                let row =
                    sqlx::query("SELECT id, status FROM approval WHERE tenant_id = $1 AND id = $2")
                        .bind(self.tenant)
                        .bind(id)
                        .fetch_optional(&mut *self.conn)
                        .await?;
                Ok(row.map(|row| {
                    let mut node = LineageNode::row("approval", "approval", row.get("id"));
                    node.label = Some(row.get::<String, _>("status"));
                    node
                }))
            }
            "development_project" => {
                let row = sqlx::query(
                    "SELECT id FROM development_project WHERE tenant_id = $1 AND id = $2",
                )
                .bind(self.tenant)
                .bind(id)
                .fetch_optional(&mut *self.conn)
                .await?;
                Ok(row.map(|row| {
                    LineageNode::row("development_project", "development_project", row.get("id"))
                }))
            }
            "tool" => {
                let row = sqlx::query("SELECT id FROM tool WHERE tenant_id = $1 AND id = $2")
                    .bind(self.tenant)
                    .bind(id)
                    .fetch_optional(&mut *self.conn)
                    .await?;
                Ok(row.map(|row| LineageNode::row("tool", "tool", row.get("id"))))
            }
            "model_element" => {
                let row = sqlx::query(
                    "SELECT id, name FROM model_element WHERE tenant_id = $1 AND id = $2",
                )
                .bind(self.tenant)
                .bind(id)
                .fetch_optional(&mut *self.conn)
                .await?;
                Ok(row.map(|row| {
                    let mut node =
                        LineageNode::row("model_element", "model_element", row.get("id"));
                    node.label = Some(row.get::<String, _>("name"));
                    node
                }))
            }
            "benefit_profile" => {
                let row = sqlx::query(
                    "SELECT id, reference FROM benefit_profile WHERE tenant_id = $1 AND id = $2",
                )
                .bind(self.tenant)
                .bind(id)
                .fetch_optional(&mut *self.conn)
                .await?;
                Ok(row.map(|row| {
                    let mut node =
                        LineageNode::row("benefit_profile", "benefit_profile", row.get("id"));
                    node.label = Some(row.get::<String, _>("reference"));
                    node
                }))
            }
            "programme" => {
                let row =
                    sqlx::query("SELECT id, name FROM programme WHERE tenant_id = $1 AND id = $2")
                        .bind(self.tenant)
                        .bind(id)
                        .fetch_optional(&mut *self.conn)
                        .await?;
                Ok(row.map(|row| {
                    let mut node = LineageNode::row("programme", "programme", row.get("id"));
                    node.label = Some(row.get::<String, _>("name"));
                    node
                }))
            }
            "value_stream" => {
                let row = sqlx::query(
                    "SELECT id, name FROM value_stream WHERE tenant_id = $1 AND id = $2",
                )
                .bind(self.tenant)
                .bind(id)
                .fetch_optional(&mut *self.conn)
                .await?;
                Ok(row.map(|row| {
                    let mut node = LineageNode::row("value_stream", "value_stream", row.get("id"));
                    node.label = Some(row.get::<String, _>("name"));
                    node
                }))
            }
            "nonfunctional_requirement" => {
                let row = sqlx::query(
                    "SELECT id, name FROM nonfunctional_requirement
                      WHERE tenant_id = $1 AND id = $2",
                )
                .bind(self.tenant)
                .bind(id)
                .fetch_optional(&mut *self.conn)
                .await?;
                Ok(row.map(|row| {
                    let mut node = LineageNode::row(
                        "nonfunctional_requirement",
                        "nonfunctional_requirement",
                        row.get("id"),
                    );
                    node.label = Some(row.get::<String, _>("name"));
                    node
                }))
            }
            "strategy_set" => {
                let row = sqlx::query(
                    "SELECT id, title FROM strategy_set WHERE tenant_id = $1 AND id = $2",
                )
                .bind(self.tenant)
                .bind(id)
                .fetch_optional(&mut *self.conn)
                .await?;
                Ok(row.map(|row| {
                    let mut node = LineageNode::row("strategy_set", "strategy_set", row.get("id"));
                    node.label = Some(row.get::<String, _>("title"));
                    node
                }))
            }
            "campaign" => {
                let row =
                    sqlx::query("SELECT id, name FROM campaign WHERE tenant_id = $1 AND id = $2")
                        .bind(self.tenant)
                        .bind(id)
                        .fetch_optional(&mut *self.conn)
                        .await?;
                Ok(row.map(|row| {
                    let mut node = LineageNode::row("campaign", "campaign", row.get("id"));
                    node.label = Some(row.get::<String, _>("name"));
                    node
                }))
            }
            _ => Ok(None),
        }
    }

    async fn resolve_trace_end(
        &mut self,
        end_type: &str,
        id: Uuid,
    ) -> Result<Option<LineageNode>, sqlx::Error> {
        let kind = match end_type {
            "governed_asset" => "governed_asset",
            "card" => "card",
            "project" => "project",
            "document" => "document",
            "feature" => "feature",
            "architecture_artifact" => "architecture_artifact",
            "architecture_contract" => "architecture_contract",
            "run" => "run",
            "step" => "run_step",
            "artefact" => "runner_artefact",
            "evidence" => "tool_call",
            "model_element" => "model_element",
            "benefit_profile" => "benefit_profile",
            "programme" => "programme",
            "capability" => "capability",
            "value_stream" => "value_stream",
            "nonfunctional_requirement" => "nonfunctional_requirement",
            "strategy_set" => "strategy_set",
            "campaign" => "campaign",
            _ => return Ok(None),
        };
        self.resolve_node(kind, id).await
    }

    async fn load_trace_links(
        &mut self,
        node: &LineageNode,
    ) -> Result<(Vec<LineageEdge>, Vec<LineageEdge>, Vec<LineageGap>), sqlx::Error> {
        let end_type = match node.node_type.as_str() {
            "card" => "card",
            "document" => "document",
            "project" => "project",
            "run" => "run",
            "run_step" => "step",
            "runner_artefact" => "artefact",
            "tool_call" => "evidence",
            "governed_asset" => "governed_asset",
            "feature" => "feature",
            "architecture_artifact" => "architecture_artifact",
            "architecture_contract" => "architecture_contract",
            "model_element" => "model_element",
            "benefit_profile" => "benefit_profile",
            "programme" => "programme",
            "capability" => "capability",
            "value_stream" => "value_stream",
            "nonfunctional_requirement" => "nonfunctional_requirement",
            "strategy_set" => "strategy_set",
            "campaign" => "campaign",
            _ => return Ok((Vec::new(), Vec::new(), Vec::new())),
        };
        let Ok(node_id) = Uuid::parse_str(&node.id) else {
            return Ok((Vec::new(), Vec::new(), Vec::new()));
        };
        let rows = sqlx::query(
            "SELECT id, from_type, from_id, to_type, to_id, kind FROM trace_link
              WHERE tenant_id = $1
                AND ((from_type = $2 AND from_id = $3) OR (to_type = $2 AND to_id = $3))
              ORDER BY created_at, id LIMIT 200",
        )
        .bind(self.tenant)
        .bind(end_type)
        .bind(node_id)
        .fetch_all(&mut *self.conn)
        .await?;
        let mut incoming = Vec::new();
        let mut outgoing = Vec::new();
        let mut gaps = Vec::new();
        for row in rows {
            let link_id: Uuid = row.get("id");
            let from_type: String = row.get("from_type");
            let from_id: Uuid = row.get("from_id");
            let to_type: String = row.get("to_type");
            let to_id: Uuid = row.get("to_id");
            let kind: String = row.get("kind");
            if from_type == end_type && from_id == node_id {
                match self.resolve_trace_end(&to_type, to_id).await? {
                    Some(target) => outgoing.push(edge(
                        node.clone(),
                        target,
                        &format!("trace_link:{kind}"),
                        LineageEvidence::column("trace_link", "to_id", to_id.to_string()),
                    )),
                    None => gaps.push(open_gap(
                        "trace_link_target_missing",
                        &node.node_type,
                        &node.id,
                        "trace_link",
                        format!(
                            "trace_link {link_id} ({from_type}:{from_id} -> {to_type}:{to_id}) names a target row that does not exist in this tenant"
                        ),
                        "governance",
                    )),
                }
            }
            if to_type == end_type && to_id == node_id {
                match self.resolve_trace_end(&from_type, from_id).await? {
                    Some(source) => incoming.push(edge(
                        source,
                        node.clone(),
                        &format!("trace_link:{kind}"),
                        LineageEvidence::column("trace_link", "from_id", from_id.to_string()),
                    )),
                    None => gaps.push(open_gap(
                        "trace_link_source_missing",
                        &node.node_type,
                        &node.id,
                        "trace_link",
                        format!(
                            "trace_link {link_id} ({from_type}:{from_id} -> {to_type}:{to_id}) names a source row that does not exist in this tenant"
                        ),
                        "governance",
                    )),
                }
            }
        }
        Ok((incoming, outgoing, gaps))
    }

    // ── document / output page / record page / artefact ───────────────────────────────────

    async fn load_document(&mut self, node: &LineageNode) -> Result<Neighbors, sqlx::Error> {
        let Ok(id) = Uuid::parse_str(&node.id) else {
            return Ok(Neighbors::default());
        };
        let row = sqlx::query(
            "SELECT id, title, content_hash, object_key, project_id, card_id, parent_document_id,
                    (published_at IS NOT NULL AND status = 'active'
                     AND (body IS NOT NULL OR (object_key IS NOT NULL AND content_hash IS NOT NULL)))
                        AS renders_output,
                    external_ref, version
               FROM document WHERE tenant_id = $1 AND id = $2",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_optional(&mut *self.conn)
        .await?;
        let Some(row) = row else {
            return Ok(Neighbors::default());
        };
        let mut current = node.clone();
        let title: String = row.get("title");
        let content_hash: Option<String> = row.get("content_hash");
        let object_key: Option<String> = row.get("object_key");
        let project_id: Option<Uuid> = row.get("project_id");
        let card_id: Option<Uuid> = row.get("card_id");
        let parent_document_id: Option<Uuid> = row.get("parent_document_id");
        let renders_output: bool = row.get("renders_output");
        let external_ref: Option<String> = row.get("external_ref");
        let version: i64 = row.get("version");
        current.label = Some(title.clone());
        current.sha256 = content_hash.clone();
        current.version = Some(version);

        let mut neighbors = Neighbors::default();

        // Ancestors: project, card, parent document.
        if let Some(project_id) = project_id {
            match self.project_node(project_id).await? {
                Some(project) => neighbors.incoming(edge(
                    project,
                    current.clone(),
                    "owns_document",
                    LineageEvidence::column("document", "project_id", project_id.to_string()),
                )),
                None => neighbors.gap(open_gap(
                    "document_project_missing",
                    "document",
                    &current.id,
                    "project_id",
                    format!("document.project_id names project {project_id}, which does not exist"),
                    "documents",
                )),
            }
        }
        if let Some(card_id) = card_id {
            match self.card_node(card_id).await? {
                Some(card) => neighbors.incoming(edge(
                    card,
                    current.clone(),
                    "produces_document",
                    LineageEvidence::column("document", "card_id", card_id.to_string())
                        .with_sha(content_hash.as_deref()),
                )),
                None => neighbors.gap(open_gap(
                    "document_card_missing",
                    "document",
                    &current.id,
                    "card_id",
                    format!("document.card_id names card {card_id}, which does not exist"),
                    "documents",
                )),
            }
        }
        if let Some(parent_document_id) = parent_document_id {
            match self.document_node(parent_document_id).await? {
                Some(parent) => neighbors.incoming(edge(
                    parent,
                    current.clone(),
                    "parents_document",
                    LineageEvidence::column(
                        "document",
                        "parent_document_id",
                        parent_document_id.to_string(),
                    ),
                )),
                None => neighbors.gap(open_gap(
                    "document_parent_missing",
                    "document",
                    &current.id,
                    "parent_document_id",
                    format!(
                        "document.parent_document_id names document {parent_document_id}, which does not exist"
                    ),
                    "documents",
                )),
            }
        }

        // Descendants: output page, attachments, MinIO object, record artefacts, events, revisions.
        if renders_output {
            let path = format!("docs/output-{id}.html");
            let output = LineageNode {
                node_type: "output_page".to_owned(),
                id: path.clone(),
                table: Some("document".to_owned()),
                label: Some(title.clone()),
                sha256: content_hash.clone(),
                path: Some(path),
                version: Some(version),
                source_sha: None,
            };
            neighbors.outgoing(edge(
                current.clone(),
                output,
                "renders_output_page",
                LineageEvidence::column("document", "id", id.to_string())
                    .with_sha(content_hash.as_deref()),
            ));
            if content_hash.is_none() {
                neighbors.gap(open_gap(
                    "output_page_hash_unrecorded",
                    "document",
                    &current.id,
                    "renders_output_page",
                    format!(
                        "published document {id} renders docs/output-{id}.html but document.content_hash is null; the provenance hash is unrecorded"
                    ),
                    "documents",
                ));
            }
        }

        let attachments = sqlx::query(
            "SELECT id, title, content_hash, version FROM document
              WHERE tenant_id = $1 AND parent_document_id = $2 AND status <> 'deleted'
              ORDER BY created_at, id LIMIT 100",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_all(&mut *self.conn)
        .await?;
        for attachment in attachments {
            let attachment_id: Uuid = attachment.get("id");
            let mut child = LineageNode::row("document", "document", attachment_id);
            child.label = Some(attachment.get::<String, _>("title"));
            child.sha256 = attachment.get::<Option<String>, _>("content_hash");
            child.version = Some(attachment.get::<i64, _>("version"));
            let child_hash = child.sha256.clone();
            neighbors.outgoing(edge(
                current.clone(),
                child,
                "has_attachment",
                LineageEvidence::column("document", "parent_document_id", id.to_string())
                    .with_sha(child_hash.as_deref()),
            ));
        }

        if let Some(key) = object_key.clone() {
            let object = LineageNode {
                node_type: "minio_object".to_owned(),
                id: key.clone(),
                table: Some("document".to_owned()),
                label: Some(key.clone()),
                sha256: content_hash.clone(),
                path: None,
                version: None,
                source_sha: None,
            };
            neighbors.outgoing(edge(
                current.clone(),
                object,
                "stored_as_object",
                LineageEvidence::column("document", "object_key", key.clone())
                    .with_sha(content_hash.as_deref()),
            ));
            if content_hash.is_none() {
                neighbors.gap(open_gap(
                    "object_hash_unrecorded",
                    "document",
                    &current.id,
                    "object_key",
                    format!("document {id} names object {key} with no document.content_hash"),
                    "documents",
                ));
            }
        }

        if let Some(reference) = external_ref
            .clone()
            .filter(|value| !value.trim().is_empty())
        {
            // document.external_ref is an external reference (typed registry: External): a
            // strata pack key (`store/job`) or an external URL captured as a source document.
            // No single-table FK exists or is claimed; the edge cites the recorded ref.
            let is_url = reference.starts_with("http://") || reference.starts_with("https://");
            let (node_type, relation) = if is_url {
                ("external_url", "cites_external_url")
            } else {
                ("strata_pack", "ingested_to_pack")
            };
            let target = LineageNode {
                node_type: node_type.to_owned(),
                id: reference.clone(),
                table: Some("document".to_owned()),
                label: Some(reference.clone()),
                sha256: None,
                path: None,
                version: None,
                source_sha: None,
            };
            neighbors.outgoing(edge(
                current.clone(),
                target,
                relation,
                LineageEvidence::column("document", "external_ref", reference.clone())
                    .with_sha(content_hash.as_deref()),
            ));
        }

        // The served record artefacts that cite this document as a source.
        let id_text = id.to_string();
        let snapshots = sqlx::query(
            "SELECT version, json FROM record_snapshot
              WHERE tenant_id = $1 ORDER BY version DESC, id DESC LIMIT 5",
        )
        .bind(self.tenant)
        .fetch_all(&mut *self.conn)
        .await?;
        for snapshot in snapshots {
            let snapshot_version: i64 = snapshot.get("version");
            let json: String = snapshot.get("json");
            let Ok(document) = serde_json::from_str::<Value>(&json) else {
                continue;
            };
            let Some(artefacts) = document.get("artefacts").and_then(Value::as_array) else {
                continue;
            };
            for (artefact_index, artefact) in artefacts.iter().enumerate() {
                let Some(sections) = artefact.get("sections").and_then(Value::as_array) else {
                    continue;
                };
                let mut cited = false;
                let mut pointers: Vec<String> = Vec::new();
                for (section_index, section) in sections.iter().enumerate() {
                    let Some(sources) = section.get("sources").and_then(Value::as_array) else {
                        continue;
                    };
                    for (source_index, source) in sources.iter().enumerate() {
                        if source.get("kind").and_then(Value::as_str) != Some("documents") {
                            continue;
                        }
                        let Some(items) = source.get("items").and_then(Value::as_array) else {
                            continue;
                        };
                        for (item_index, item) in items.iter().enumerate() {
                            if item.get("id").and_then(Value::as_str) == Some(id_text.as_str()) {
                                cited = true;
                                pointers.push(format!(
                                    "json#/artefacts/{artefact_index}/sections/{section_index}/sources/{source_index}/items/{item_index}/id"
                                ));
                            }
                        }
                    }
                }
                if !cited {
                    continue;
                }
                let Some(artefact_id) = artefact.get("id").and_then(Value::as_str) else {
                    continue;
                };
                let document_field = artefact.get("document");
                let path = document_field
                    .and_then(|doc| doc.get("path"))
                    .and_then(Value::as_str)
                    .map(str::to_owned);
                let sha = document_field
                    .and_then(|doc| doc.get("sha256"))
                    .and_then(Value::as_str)
                    .map(str::to_owned);
                let artefact_node = LineageNode {
                    node_type: "artefact".to_owned(),
                    id: format!("{artefact_id}@{snapshot_version}"),
                    table: Some("record_snapshot".to_owned()),
                    label: Some(artefact_id.to_owned()),
                    sha256: sha,
                    path,
                    version: Some(snapshot_version),
                    source_sha: None,
                };
                let pointer = pointers
                    .first()
                    .cloned()
                    .unwrap_or_else(|| "json#/artefacts".to_owned());
                neighbors.outgoing(edge(
                    current.clone(),
                    artefact_node,
                    "cited_by_record_artefact",
                    LineageEvidence::column("record_snapshot", &pointer, id.to_string())
                        .with_sha(content_hash.as_deref()),
                ));
            }
        }

        let events = sqlx::query(
            "SELECT id, topic, type FROM event
              WHERE tenant_id = $1 AND aggregate_type = 'document' AND aggregate_id = $2
              ORDER BY seq LIMIT 50",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_all(&mut *self.conn)
        .await?;
        for event in events {
            let mut event_node = LineageNode::row("event", "event", event.get("id"));
            let topic: String = event.get("topic");
            let kind: String = event.get("type");
            event_node.label = Some(format!("{topic}: {kind}"));
            neighbors.outgoing(edge(
                current.clone(),
                event_node,
                "emits_event",
                LineageEvidence::column("event", "aggregate_id", id.to_string()),
            ));
        }

        let revisions = sqlx::query(
            "SELECT id, seq, content_hash FROM revision
              WHERE tenant_id = $1 AND entity_type = 'document' AND entity_id = $2
              ORDER BY seq LIMIT 50",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_all(&mut *self.conn)
        .await?;
        for revision in revisions {
            let row_hash = revision.get::<String, _>("content_hash");
            let mut revision_node = LineageNode::row("revision", "revision", revision.get("id"));
            revision_node.label = Some(format!("seq={}", revision.get::<i32, _>("seq")));
            revision_node.sha256 = Some(row_hash.clone());
            neighbors.outgoing(edge(
                current.clone(),
                revision_node,
                "has_revision",
                LineageEvidence::column("revision", "entity_id", id.to_string())
                    .with_sha(Some(&row_hash)),
            ));
        }

        Ok(neighbors)
    }

    async fn load_output_page(&mut self, node: &LineageNode) -> Result<Neighbors, sqlx::Error> {
        let Some(id) = parse_uuid_reference(node.path.as_deref().unwrap_or(&node.id)) else {
            return Ok(Neighbors::default());
        };
        let Some(document) = self.document_node(id).await? else {
            let mut neighbors = Neighbors::default();
            neighbors.gap(open_gap(
                "output_page_document_missing",
                "output_page",
                &node.id,
                "output_page_to_document",
                format!(
                    "output page {} names document {id}, which does not exist",
                    node.id
                ),
                "documents",
            ));
            return Ok(neighbors);
        };
        let mut neighbors = Neighbors::default();
        let path = format!("docs/output-{id}.html");
        let output = LineageNode {
            node_type: "output_page".to_owned(),
            id: path.clone(),
            table: Some("document".to_owned()),
            label: document.label.clone(),
            sha256: document.sha256.clone(),
            path: Some(path.clone()),
            version: document.version,
            source_sha: None,
        };
        neighbors.incoming(edge(
            document.clone(),
            output.clone(),
            "renders_output_page",
            LineageEvidence::column("document", "id", id.to_string())
                .with_sha(document.sha256.as_deref()),
        ));
        if document.sha256.is_none() {
            neighbors.gap(open_gap(
                "output_page_hash_unrecorded",
                "output_page",
                &node.id,
                "renders_output_page",
                format!("output page {path} cites document {id} with no document.content_hash"),
                "documents",
            ));
        }
        let attachments = sqlx::query(
            "SELECT id, title, content_hash, version FROM document
              WHERE tenant_id = $1 AND parent_document_id = $2 AND status <> 'deleted'
              ORDER BY created_at, id LIMIT 100",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_all(&mut *self.conn)
        .await?;
        for attachment in attachments {
            let attachment_id: Uuid = attachment.get("id");
            let mut child = LineageNode::row("document", "document", attachment_id);
            child.label = Some(attachment.get::<String, _>("title"));
            child.sha256 = attachment.get::<Option<String>, _>("content_hash");
            child.version = Some(attachment.get::<i64, _>("version"));
            let child_hash = child.sha256.clone();
            neighbors.outgoing(edge(
                output.clone(),
                child,
                "embeds_attachment",
                LineageEvidence::column("document", "parent_document_id", id.to_string())
                    .with_sha(child_hash.as_deref()),
            ));
        }
        Ok(neighbors)
    }

    async fn load_record_page(&mut self, node: &LineageNode) -> Result<Neighbors, sqlx::Error> {
        let Ok(record_page_id) = Uuid::parse_str(&node.id) else {
            return Ok(Neighbors::default());
        };
        let row = sqlx::query(
            "SELECT id, version, path, sha256 FROM record_page
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(self.tenant)
        .bind(record_page_id)
        .fetch_optional(&mut *self.conn)
        .await?;
        let Some(row) = row else {
            return Ok(Neighbors::default());
        };
        let version: i64 = row.get("version");
        let path: String = row.get("path");
        let sha256: String = row.get("sha256");
        let mut neighbors = Neighbors::default();
        let snapshot = sqlx::query(
            "SELECT id, source_sha, json FROM record_snapshot
              WHERE tenant_id = $1 AND version = $2 ORDER BY id DESC LIMIT 1",
        )
        .bind(self.tenant)
        .bind(version)
        .fetch_optional(&mut *self.conn)
        .await?;
        let Some(snapshot) = snapshot else {
            neighbors.gap(open_gap(
                "missing_record_snapshot",
                "record_page",
                &node.id,
                "record_page_to_snapshot",
                format!("record_page version {version} has no record_snapshot row"),
                "record",
            ));
            return Ok(neighbors);
        };
        let snapshot_id: Uuid = snapshot.get("id");
        let source_sha: Option<String> = snapshot.get("source_sha");
        let json: String = snapshot.get("json");
        let mut snapshot_node = LineageNode::row("record_snapshot", "record_snapshot", snapshot_id);
        snapshot_node.version = Some(version);
        snapshot_node.source_sha = source_sha;
        neighbors.incoming(edge(
            snapshot_node.clone(),
            node.clone(),
            "renders_record_page",
            LineageEvidence::column("record_page", "version", version.to_string()),
        ));

        let document: Value = match serde_json::from_str(&json) {
            Ok(value) => value,
            Err(error) => {
                neighbors.gap(open_gap(
                    "unreadable_snapshot_json",
                    "record_page",
                    &node.id,
                    "record_page_to_artefact",
                    format!("record_snapshot v{version} json is not valid JSON: {error}"),
                    "record",
                ));
                return Ok(neighbors);
            }
        };
        let Some(artefacts) = document.get("artefacts").and_then(Value::as_array) else {
            neighbors.gap(open_gap(
                "record_page_artefact_missing",
                "record_page",
                &node.id,
                "record_page_to_artefact",
                format!("record_snapshot v{version} carries no artefacts array for page {path}"),
                "record",
            ));
            return Ok(neighbors);
        };
        let found = artefacts.iter().enumerate().find(|(_, artefact)| {
            artefact
                .get("document")
                .and_then(|doc| doc.get("path"))
                .and_then(Value::as_str)
                == Some(path.as_str())
        });
        let Some((index, artefact)) = found else {
            neighbors.gap(open_gap(
                "record_page_artefact_missing",
                "record_page",
                &node.id,
                "record_page_to_artefact",
                format!(
                    "record_snapshot v{version} has no artefact document at path {path}; the page has no recorded document link"
                ),
                "record",
            ));
            return Ok(neighbors);
        };
        let Some(artefact_id) = artefact.get("id").and_then(Value::as_str) else {
            neighbors.gap(open_gap(
                "record_page_artefact_missing",
                "record_page",
                &node.id,
                "record_page_to_artefact",
                format!("record_snapshot v{version} artefact at {path} has no id"),
                "record",
            ));
            return Ok(neighbors);
        };
        let document_path = artefact
            .get("document")
            .and_then(|doc| doc.get("path"))
            .and_then(Value::as_str)
            .unwrap_or(path.as_str());
        let document_sha = artefact
            .get("document")
            .and_then(|doc| doc.get("sha256"))
            .and_then(Value::as_str)
            .unwrap_or("");
        let artefact_node = LineageNode {
            node_type: "artefact".to_owned(),
            id: format!("{artefact_id}@{version}"),
            table: Some("record_snapshot".to_owned()),
            label: Some(artefact_id.to_owned()),
            sha256: Some(document_sha.to_owned()),
            path: Some(document_path.to_owned()),
            version: Some(version),
            source_sha: None,
        };
        neighbors.incoming(edge(
            snapshot_node,
            artefact_node.clone(),
            "contains_artefact",
            LineageEvidence::column(
                "record_snapshot",
                &format!("json#/artefacts/{index}/id"),
                artefact_id.to_string(),
            ),
        ));
        if document_sha != sha256 {
            neighbors.gap(open_gap(
                "record_page_sha_mismatch",
                "record_page",
                &node.id,
                "record_page_to_artefact",
                format!(
                    "record_page.sha256 {sha256} disagrees with record_snapshot v{version} artefact {artefact_id} document.sha256 {document_sha}"
                ),
                "record",
            ));
        } else {
            neighbors.incoming(edge(
                artefact_node,
                node.clone(),
                "renders_page",
                LineageEvidence::column("record_page", "sha256", sha256.clone())
                    .with_sha(Some(&sha256)),
            ));
        }
        Ok(neighbors)
    }

    async fn load_artefact(&mut self, node: &LineageNode) -> Result<Neighbors, sqlx::Error> {
        let Some((artefact_id, version_text)) = node.id.rsplit_once('@') else {
            return Ok(Neighbors::default());
        };
        let Ok(version) = version_text.parse::<i64>() else {
            return Ok(Neighbors::default());
        };
        let snapshot = sqlx::query(
            "SELECT id, source_sha, json FROM record_snapshot
              WHERE tenant_id = $1 AND version = $2 ORDER BY id DESC LIMIT 1",
        )
        .bind(self.tenant)
        .bind(version)
        .fetch_optional(&mut *self.conn)
        .await?;
        let mut neighbors = Neighbors::default();
        let Some(snapshot) = snapshot else {
            neighbors.gap(open_gap(
                "missing_record_snapshot",
                "artefact",
                &node.id,
                "artefact_to_snapshot",
                format!("artefact {artefact_id} at version {version} has no record_snapshot row"),
                "record",
            ));
            return Ok(neighbors);
        };
        let snapshot_id: Uuid = snapshot.get("id");
        let source_sha: Option<String> = snapshot.get("source_sha");
        let json: String = snapshot.get("json");
        let mut snapshot_node = LineageNode::row("record_snapshot", "record_snapshot", snapshot_id);
        snapshot_node.version = Some(version);
        snapshot_node.source_sha = source_sha;
        let document: Value = match serde_json::from_str(&json) {
            Ok(value) => value,
            Err(error) => {
                neighbors.gap(open_gap(
                    "unreadable_snapshot_json",
                    "artefact",
                    &node.id,
                    "artefact_to_snapshot",
                    format!("record_snapshot v{version} json is not valid JSON: {error}"),
                    "record",
                ));
                return Ok(neighbors);
            }
        };
        let Some(artefacts) = document.get("artefacts").and_then(Value::as_array) else {
            neighbors.gap(open_gap(
                "artefact_missing_in_snapshot",
                "artefact",
                &node.id,
                "artefact_to_snapshot",
                format!("record_snapshot v{version} carries no artefacts array"),
                "record",
            ));
            return Ok(neighbors);
        };
        let found = artefacts
            .iter()
            .enumerate()
            .find(|(_, artefact)| artefact.get("id").and_then(Value::as_str) == Some(artefact_id));
        let Some((artefact_index, artefact)) = found else {
            neighbors.gap(open_gap(
                "artefact_missing_in_snapshot",
                "artefact",
                &node.id,
                "artefact_to_snapshot",
                format!("artefact {artefact_id} is not present in record_snapshot v{version}"),
                "record",
            ));
            return Ok(neighbors);
        };
        let mut current = node.clone();
        current.table = Some("record_snapshot".to_owned());
        current.label = Some(artefact_id.to_owned());
        current.version = Some(version);
        current.path = artefact
            .get("document")
            .and_then(|doc| doc.get("path"))
            .and_then(Value::as_str)
            .map(str::to_owned);
        current.sha256 = artefact
            .get("document")
            .and_then(|doc| doc.get("sha256"))
            .and_then(Value::as_str)
            .map(str::to_owned);
        neighbors.incoming(edge(
            snapshot_node,
            current.clone(),
            "contains_artefact",
            LineageEvidence::column(
                "record_snapshot",
                &format!("json#/artefacts/{artefact_index}/id"),
                artefact_id.to_string(),
            ),
        ));

        if let Some(sections) = artefact.get("sections").and_then(Value::as_array) {
            for (section_index, section) in sections.iter().enumerate() {
                let Some(sources) = section.get("sources").and_then(Value::as_array) else {
                    continue;
                };
                for (source_index, source) in sources.iter().enumerate() {
                    if source.get("kind").and_then(Value::as_str) != Some("documents") {
                        continue;
                    }
                    let Some(items) = source.get("items").and_then(Value::as_array) else {
                        continue;
                    };
                    for (item_index, item) in items.iter().enumerate() {
                        let Some(raw_id) = item.get("id").and_then(Value::as_str) else {
                            neighbors.gap(open_gap(
                                "cited_document_id_missing",
                                "artefact",
                                &node.id,
                                "artefact_to_document",
                                format!(
                                    "record_snapshot v{version} artefact {artefact_id} section {section_index} source {source_index} item {item_index} has no document id"
                                ),
                                "documents",
                            ));
                            continue;
                        };
                        let Ok(document_uuid) = Uuid::parse_str(raw_id) else {
                            neighbors.gap(open_gap(
                                "cited_document_id_invalid",
                                "artefact",
                                &node.id,
                                "artefact_to_document",
                                format!(
                                    "record_snapshot v{version} artefact {artefact_id} cites {raw_id:?}, which is not a document id"
                                ),
                                "documents",
                            ));
                            continue;
                        };
                        let pointer = format!(
                            "json#/artefacts/{artefact_index}/sections/{section_index}/sources/{source_index}/items/{item_index}/id"
                        );
                        match self.document_node(document_uuid).await? {
                            Some(document) => {
                                if document.sha256.is_none() {
                                    neighbors.gap(open_gap(
                                        "cited_document_hash_unrecorded",
                                        "artefact",
                                        &node.id,
                                        "artefact_to_document",
                                        format!(
                                            "record_snapshot v{version} artefact {artefact_id} cites document {document_uuid} whose content_hash is null"
                                        ),
                                        "documents",
                                    ));
                                }
                                let hash = document.sha256.clone();
                                neighbors.incoming(edge(
                                    document,
                                    current.clone(),
                                    "cited_by_artefact",
                                    LineageEvidence::column("record_snapshot", &pointer, raw_id.to_owned())
                                        .with_sha(hash.as_deref()),
                                ));
                            }
                            None => neighbors.gap(open_gap(
                                "cited_document_missing",
                                "artefact",
                                &node.id,
                                "artefact_to_document",
                                format!(
                                    "record_snapshot v{version} artefact {artefact_id} cites document {document_uuid}, which does not exist in this tenant"
                                ),
                                "documents",
                            )),
                        }
                    }
                }
            }
        }

        // The record page rendered for this artefact, when one is stored at the version.
        if let Some(path) = current.path.clone() {
            let pages = sqlx::query(
                "SELECT id, path, sha256, version FROM record_page
                  WHERE tenant_id = $1 AND version = $2 AND path = $3",
            )
            .bind(self.tenant)
            .bind(version)
            .bind(&path)
            .fetch_all(&mut *self.conn)
            .await?;
            for page in pages {
                let mut page_node = LineageNode::row("record_page", "record_page", page.get("id"));
                let page_path: String = page.get("path");
                let page_sha: String = page.get("sha256");
                page_node.label = Some(page_path.clone());
                page_node.path = Some(page_path);
                page_node.sha256 = Some(page_sha.clone());
                page_node.version = Some(page.get::<i64, _>("version"));
                if current.sha256.as_deref() == Some(page_sha.as_str()) {
                    neighbors.outgoing(edge(
                        current.clone(),
                        page_node,
                        "renders_page",
                        LineageEvidence::column("record_page", "sha256", page_sha)
                            .with_sha(current.sha256.as_deref()),
                    ));
                }
            }
        }
        Ok(neighbors)
    }

    // ── cards, runs, execution ledgers ────────────────────────────────────────────────────

    async fn load_card(&mut self, node: &LineageNode) -> Result<Neighbors, sqlx::Error> {
        let Ok(id) = Uuid::parse_str(&node.id) else {
            return Ok(Neighbors::default());
        };
        let row = sqlx::query(
            "SELECT id, name, parent_card_id, board_id, list_id, version
               FROM card WHERE tenant_id = $1 AND id = $2",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_optional(&mut *self.conn)
        .await?;
        let Some(row) = row else {
            return Ok(Neighbors::default());
        };
        let mut current = node.clone();
        let name: String = row.get("name");
        let parent_card_id: Option<Uuid> = row.get("parent_card_id");
        let board_id: Uuid = row.get("board_id");
        let list_id: Uuid = row.get("list_id");
        current.label = Some(name);
        current.version = Some(row.get::<i64, _>("version"));
        let mut neighbors = Neighbors::default();

        match self.board_node(board_id).await? {
            Some(board) => neighbors.incoming(edge(
                board,
                current.clone(),
                "holds_card",
                LineageEvidence::column("card", "board_id", board_id.to_string()),
            )),
            None => neighbors.gap(open_gap(
                "card_board_missing",
                "card",
                &current.id,
                "board_id",
                format!("card.board_id names board {board_id}, which does not exist"),
                "boards",
            )),
        }
        let list_row = sqlx::query("SELECT id, name FROM list WHERE tenant_id = $1 AND id = $2")
            .bind(self.tenant)
            .bind(list_id)
            .fetch_optional(&mut *self.conn)
            .await?;
        match list_row {
            Some(list_row) => {
                let mut list_node = LineageNode::row("list", "list", list_row.get("id"));
                list_node.label = Some(list_row.get::<String, _>("name"));
                neighbors.incoming(edge(
                    list_node,
                    current.clone(),
                    "contains_card",
                    LineageEvidence::column("card", "list_id", list_id.to_string()),
                ));
            }
            None => neighbors.gap(open_gap(
                "card_list_missing",
                "card",
                &current.id,
                "list_id",
                format!("card.list_id names list {list_id}, which does not exist"),
                "boards",
            )),
        }
        if let Some(parent_card_id) = parent_card_id {
            match self.card_node(parent_card_id).await? {
                Some(parent) => neighbors.incoming(edge(
                    parent,
                    current.clone(),
                    "parent_of_card",
                    LineageEvidence::column("card", "parent_card_id", parent_card_id.to_string()),
                )),
                None => neighbors.gap(open_gap(
                    "card_parent_missing",
                    "card",
                    &current.id,
                    "parent_card_id",
                    format!(
                        "card.parent_card_id names card {parent_card_id}, which does not exist"
                    ),
                    "boards",
                )),
            }
        }

        let runs = sqlx::query(
            "SELECT id, status, version FROM run
              WHERE tenant_id = $1 AND card_id = $2 ORDER BY created_at DESC, id LIMIT 100",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_all(&mut *self.conn)
        .await?;
        for run in runs {
            let mut run_node = LineageNode::row("run", "run", run.get("id"));
            run_node.label = Some(run.get::<String, _>("status"));
            run_node.version = Some(run.get::<i64, _>("version"));
            neighbors.outgoing(edge(
                current.clone(),
                run_node,
                "has_run",
                LineageEvidence::column("run", "card_id", id.to_string()),
            ));
        }
        let documents = sqlx::query(
            "SELECT id, title, content_hash, version FROM document
              WHERE tenant_id = $1 AND card_id = $2 ORDER BY created_at, id LIMIT 100",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_all(&mut *self.conn)
        .await?;
        for document in documents {
            let mut document_node = LineageNode::row("document", "document", document.get("id"));
            document_node.label = Some(document.get::<String, _>("title"));
            document_node.sha256 = document.get::<Option<String>, _>("content_hash");
            document_node.version = Some(document.get::<i64, _>("version"));
            let hash = document_node.sha256.clone();
            neighbors.outgoing(edge(
                current.clone(),
                document_node,
                "produces_document",
                LineageEvidence::column("document", "card_id", id.to_string())
                    .with_sha(hash.as_deref()),
            ));
        }
        let ledgers = sqlx::query(
            "SELECT id, kind FROM card_ledger
              WHERE tenant_id = $1 AND card_id = $2 ORDER BY created_at, id LIMIT 100",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_all(&mut *self.conn)
        .await?;
        for ledger in ledgers {
            let mut ledger_node = LineageNode::row("card_ledger", "card_ledger", ledger.get("id"));
            ledger_node.label = Some(ledger.get::<String, _>("kind"));
            neighbors.outgoing(edge(
                current.clone(),
                ledger_node,
                "has_ledger_row",
                LineageEvidence::column("card_ledger", "card_id", id.to_string()),
            ));
        }
        let decisions = sqlx::query(
            "SELECT id, kind FROM decision
              WHERE tenant_id = $1 AND card_id = $2 ORDER BY created_at DESC, id LIMIT 50",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_all(&mut *self.conn)
        .await?;
        for decision in decisions {
            let mut decision_node = LineageNode::row("decision", "decision", decision.get("id"));
            decision_node.label = Some(decision.get::<String, _>("kind"));
            neighbors.outgoing(edge(
                current.clone(),
                decision_node,
                "has_decision",
                LineageEvidence::column("decision", "card_id", id.to_string()),
            ));
        }
        let events = sqlx::query(
            "SELECT id, topic, type FROM event
              WHERE tenant_id = $1 AND aggregate_type = 'card' AND aggregate_id = $2
              ORDER BY seq LIMIT 50",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_all(&mut *self.conn)
        .await?;
        for event in events {
            let mut event_node = LineageNode::row("event", "event", event.get("id"));
            let topic: String = event.get("topic");
            let kind: String = event.get("type");
            event_node.label = Some(format!("{topic}: {kind}"));
            neighbors.outgoing(edge(
                current.clone(),
                event_node,
                "emits_event",
                LineageEvidence::column("event", "aggregate_id", id.to_string()),
            ));
        }
        Ok(neighbors)
    }

    async fn load_run(&mut self, node: &LineageNode) -> Result<Neighbors, sqlx::Error> {
        let Ok(id) = Uuid::parse_str(&node.id) else {
            return Ok(Neighbors::default());
        };
        let row = sqlx::query(
            "SELECT id, card_id, project_id, process_id, workflow_id, status, version
               FROM run WHERE tenant_id = $1 AND id = $2",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_optional(&mut *self.conn)
        .await?;
        let Some(row) = row else {
            return Ok(Neighbors::default());
        };
        let mut current = node.clone();
        let card_id: Option<Uuid> = row.get("card_id");
        let project_id: Uuid = row.get("project_id");
        let process_id: Option<Uuid> = row.get("process_id");
        let workflow_id: Option<Uuid> = row.get("workflow_id");
        current.label = Some(row.get::<String, _>("status"));
        current.version = Some(row.get::<i64, _>("version"));
        let mut neighbors = Neighbors::default();

        if let Some(card_id) = card_id {
            match self.card_node(card_id).await? {
                Some(card) => neighbors.incoming(edge(
                    card,
                    current.clone(),
                    "has_run",
                    LineageEvidence::column("run", "card_id", card_id.to_string()),
                )),
                None => neighbors.gap(open_gap(
                    "run_card_missing",
                    "run",
                    &current.id,
                    "card_id",
                    format!("run.card_id names card {card_id}, which does not exist"),
                    "runs",
                )),
            }
        }
        match self.project_node(project_id).await? {
            Some(project) => neighbors.incoming(edge(
                project,
                current.clone(),
                "owns_run",
                LineageEvidence::column("run", "project_id", project_id.to_string()),
            )),
            None => neighbors.gap(open_gap(
                "run_project_missing",
                "run",
                &current.id,
                "project_id",
                format!("run.project_id names project {project_id}, which does not exist"),
                "runs",
            )),
        }
        if let Some(process_id) = process_id {
            match self.resolve_node("process", process_id).await? {
                Some(process) => neighbors.incoming(edge(
                    process,
                    current.clone(),
                    "executes_process",
                    LineageEvidence::column("run", "process_id", process_id.to_string()),
                )),
                None => neighbors.gap(open_gap(
                    "run_process_missing",
                    "run",
                    &current.id,
                    "process_id",
                    format!("run.process_id names process {process_id}, which does not exist"),
                    "processes",
                )),
            }
        }
        if let Some(workflow_id) = workflow_id {
            match self.resolve_node("workflow", workflow_id).await? {
                Some(workflow) => neighbors.incoming(edge(
                    workflow,
                    current.clone(),
                    "executes_workflow",
                    LineageEvidence::column("run", "workflow_id", workflow_id.to_string()),
                )),
                None => neighbors.gap(open_gap(
                    "run_workflow_missing",
                    "run",
                    &current.id,
                    "workflow_id",
                    format!("run.workflow_id names workflow {workflow_id}, which does not exist"),
                    "workflows",
                )),
            }
        }

        let steps = sqlx::query(
            "SELECT id, position, action, output_hash FROM run_step
              WHERE tenant_id = $1 AND run_id = $2 ORDER BY position, attempt, id LIMIT 200",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_all(&mut *self.conn)
        .await?;
        for step in steps {
            let position: i32 = step.get("position");
            let action: String = step.get("action");
            let mut step_node = LineageNode::row("run_step", "run_step", step.get("id"));
            step_node.label = Some(format!("{position}: {action}"));
            step_node.sha256 = step.get::<Option<String>, _>("output_hash");
            neighbors.outgoing(edge(
                current.clone(),
                step_node,
                "has_step",
                LineageEvidence::column("run_step", "run_id", id.to_string()),
            ));
        }
        let tool_calls = sqlx::query(
            "SELECT id, tool_key, input_hash, status FROM tool_call
              WHERE tenant_id = $1 AND run_id = $2 ORDER BY created_at DESC, id LIMIT 100",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_all(&mut *self.conn)
        .await?;
        for call in tool_calls {
            let mut call_node = LineageNode::row("tool_call", "tool_call", call.get("id"));
            call_node.label = Some(call.get::<String, _>("tool_key"));
            call_node.sha256 = Some(call.get::<String, _>("input_hash"));
            neighbors.outgoing(edge(
                current.clone(),
                call_node,
                "calls_tool",
                LineageEvidence::column("tool_call", "run_id", id.to_string()),
            ));
        }
        let calls = sqlx::query(
            "SELECT id, model FROM inference_call
              WHERE tenant_id = $1 AND run_id = $2 ORDER BY created_at DESC, id LIMIT 100",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_all(&mut *self.conn)
        .await?;
        for call in calls {
            let mut call_node =
                LineageNode::row("inference_call", "inference_call", call.get("id"));
            call_node.label = Some(call.get::<String, _>("model"));
            neighbors.outgoing(edge(
                current.clone(),
                call_node,
                "invokes_inference",
                LineageEvidence::column("inference_call", "run_id", id.to_string()),
            ));
        }
        let events = sqlx::query(
            "SELECT id, topic, type FROM event
              WHERE tenant_id = $1 AND aggregate_type = 'run' AND aggregate_id = $2
              ORDER BY seq LIMIT 50",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_all(&mut *self.conn)
        .await?;
        for event in events {
            let mut event_node = LineageNode::row("event", "event", event.get("id"));
            let topic: String = event.get("topic");
            let kind: String = event.get("type");
            event_node.label = Some(format!("{topic}: {kind}"));
            neighbors.outgoing(edge(
                current.clone(),
                event_node,
                "emits_event",
                LineageEvidence::column("event", "aggregate_id", id.to_string()),
            ));
        }
        Ok(neighbors)
    }

    async fn load_run_step(&mut self, node: &LineageNode) -> Result<Neighbors, sqlx::Error> {
        let Ok(id) = Uuid::parse_str(&node.id) else {
            return Ok(Neighbors::default());
        };
        let row = sqlx::query(
            "SELECT id, run_id, position, action, output_hash, process_step_id, output
               FROM run_step WHERE tenant_id = $1 AND id = $2",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_optional(&mut *self.conn)
        .await?;
        let Some(row) = row else {
            return Ok(Neighbors::default());
        };
        let mut current = node.clone();
        let run_id: Uuid = row.get("run_id");
        let position: i32 = row.get("position");
        let action: String = row.get("action");
        let output_hash: Option<String> = row.get("output_hash");
        let process_step_id: Option<Uuid> = row.get("process_step_id");
        let output: Value = row.get("output");
        current.label = Some(format!("{position}: {action}"));
        current.sha256 = output_hash;
        let mut neighbors = Neighbors::default();

        match self.run_node(run_id).await? {
            Some(run) => neighbors.incoming(edge(
                run,
                current.clone(),
                "has_step",
                LineageEvidence::column("run_step", "run_id", run_id.to_string()),
            )),
            None => neighbors.gap(open_gap(
                "run_step_run_missing",
                "run_step",
                &current.id,
                "run_id",
                format!("run_step.run_id names run {run_id}, which does not exist"),
                "runs",
            )),
        }
        if let Some(process_step_id) = process_step_id {
            let exists: bool = sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM process_step WHERE tenant_id = $1 AND id = $2)",
            )
            .bind(self.tenant)
            .bind(process_step_id)
            .fetch_one(&mut *self.conn)
            .await?;
            if !exists {
                neighbors.gap(open_gap(
                    "run_step_process_step_missing",
                    "run_step",
                    &current.id,
                    "process_step_id",
                    format!(
                        "run_step.process_step_id names process_step {process_step_id}, which does not exist"
                    ),
                    "processes",
                ));
            }
        }

        let tool_calls = sqlx::query(
            "SELECT id, tool_key, input_hash FROM tool_call
              WHERE tenant_id = $1 AND run_step_id = $2 ORDER BY created_at DESC, id LIMIT 100",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_all(&mut *self.conn)
        .await?;
        for call in tool_calls {
            let mut call_node = LineageNode::row("tool_call", "tool_call", call.get("id"));
            call_node.label = Some(call.get::<String, _>("tool_key"));
            call_node.sha256 = Some(call.get::<String, _>("input_hash"));
            neighbors.outgoing(edge(
                current.clone(),
                call_node,
                "calls_tool",
                LineageEvidence::column("tool_call", "run_step_id", id.to_string()),
            ));
        }
        let calls = sqlx::query(
            "SELECT id, model FROM inference_call
              WHERE tenant_id = $1 AND run_step_id = $2 ORDER BY created_at DESC, id LIMIT 100",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_all(&mut *self.conn)
        .await?;
        for call in calls {
            let mut call_node =
                LineageNode::row("inference_call", "inference_call", call.get("id"));
            call_node.label = Some(call.get::<String, _>("model"));
            neighbors.outgoing(edge(
                current.clone(),
                call_node,
                "invokes_inference",
                LineageEvidence::column("inference_call", "run_step_id", id.to_string()),
            ));
        }
        for pointer in ["/job_id", "/output/job_id"] {
            if let Some(raw) = output.pointer(pointer).and_then(Value::as_str)
                && let Ok(job_id) = Uuid::parse_str(raw)
            {
                let exists: bool =
                    sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM job WHERE id = $1)")
                        .bind(job_id)
                        .fetch_one(&mut *self.conn)
                        .await?;
                if exists {
                    let mut job_node = LineageNode::row("job", "job", job_id);
                    job_node.table = Some("job".to_owned());
                    neighbors.outgoing(edge(
                        current.clone(),
                        job_node,
                        "dispatched_job",
                        LineageEvidence::column("run_step", "output", job_id.to_string()),
                    ));
                }
            }
        }
        Ok(neighbors)
    }

    async fn load_tool_call(&mut self, node: &LineageNode) -> Result<Neighbors, sqlx::Error> {
        let Ok(id) = Uuid::parse_str(&node.id) else {
            return Ok(Neighbors::default());
        };
        let row = sqlx::query(
            "SELECT id, run_id, run_step_id, card_id, tool_id, tool_key, input_hash
               FROM tool_call WHERE tenant_id = $1 AND id = $2",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_optional(&mut *self.conn)
        .await?;
        let Some(row) = row else {
            return Ok(Neighbors::default());
        };
        let mut current = node.clone();
        let run_id: Option<Uuid> = row.get("run_id");
        let run_step_id: Option<Uuid> = row.get("run_step_id");
        let card_id: Option<Uuid> = row.get("card_id");
        let tool_id: Uuid = row.get("tool_id");
        current.label = Some(row.get::<String, _>("tool_key"));
        current.sha256 = Some(row.get::<String, _>("input_hash"));
        let mut neighbors = Neighbors::default();

        if let Some(run_id) = run_id {
            match self.run_node(run_id).await? {
                Some(run) => neighbors.incoming(edge(
                    run,
                    current.clone(),
                    "calls_tool",
                    LineageEvidence::column("tool_call", "run_id", run_id.to_string()),
                )),
                None => neighbors.gap(open_gap(
                    "tool_call_run_missing",
                    "tool_call",
                    &current.id,
                    "run_id",
                    format!("tool_call.run_id names run {run_id}, which does not exist"),
                    "tools",
                )),
            }
        }
        if let Some(run_step_id) = run_step_id {
            match self.run_step_node(run_step_id).await? {
                Some(step) => neighbors.incoming(edge(
                    step,
                    current.clone(),
                    "calls_tool",
                    LineageEvidence::column("tool_call", "run_step_id", run_step_id.to_string()),
                )),
                None => neighbors.gap(open_gap(
                    "tool_call_run_step_missing",
                    "tool_call",
                    &current.id,
                    "run_step_id",
                    format!(
                        "tool_call.run_step_id names run_step {run_step_id}, which does not exist"
                    ),
                    "tools",
                )),
            }
        }
        if let Some(card_id) = card_id {
            match self.card_node(card_id).await? {
                Some(card) => neighbors.incoming(edge(
                    card,
                    current.clone(),
                    "calls_tool",
                    LineageEvidence::column("tool_call", "card_id", card_id.to_string()),
                )),
                None => neighbors.gap(open_gap(
                    "tool_call_card_missing",
                    "tool_call",
                    &current.id,
                    "card_id",
                    format!("tool_call.card_id names card {card_id}, which does not exist"),
                    "tools",
                )),
            }
        }
        match self.resolve_node("tool", tool_id).await? {
            Some(tool) => neighbors.incoming(edge(
                tool,
                current.clone(),
                "invokes_tool",
                LineageEvidence::column("tool_call", "tool_id", tool_id.to_string()),
            )),
            None => neighbors.gap(open_gap(
                "tool_call_tool_missing",
                "tool_call",
                &current.id,
                "tool_id",
                format!("tool_call.tool_id names tool {tool_id}, which does not exist"),
                "tools",
            )),
        }
        Ok(neighbors)
    }

    async fn load_inference_call(&mut self, node: &LineageNode) -> Result<Neighbors, sqlx::Error> {
        let Ok(id) = Uuid::parse_str(&node.id) else {
            return Ok(Neighbors::default());
        };
        let row = sqlx::query(
            "SELECT id, run_id, run_step_id, action_invocation_id, trace_id, prompt_sha256, model,
                    outcome
               FROM inference_call WHERE tenant_id = $1 AND id = $2",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_optional(&mut *self.conn)
        .await?;
        let Some(row) = row else {
            return Ok(Neighbors::default());
        };
        let mut current = node.clone();
        let run_id: Option<Uuid> = row.get("run_id");
        let run_step_id: Option<Uuid> = row.get("run_step_id");
        let action_invocation_id: Option<Uuid> = row.get("action_invocation_id");
        let prompt_sha256: Option<String> = row.get("prompt_sha256");
        current.label = Some(row.get::<String, _>("model"));
        current.sha256 = prompt_sha256.clone();
        let mut neighbors = Neighbors::default();

        if let Some(run_id) = run_id {
            match self.run_node(run_id).await? {
                Some(run) => neighbors.incoming(edge(
                    run,
                    current.clone(),
                    "invokes_inference",
                    LineageEvidence::column("inference_call", "run_id", run_id.to_string()),
                )),
                None => neighbors.gap(open_gap(
                    "inference_call_run_missing",
                    "inference_call",
                    &current.id,
                    "run_id",
                    format!(
                        "inference_call.run_id names run {run_id}, which does not exist in this tenant (deliberate no-FK attribution boundary; typed reference registry)"
                    ),
                    "inference",
                )),
            }
        }
        if let Some(run_step_id) = run_step_id {
            match self.run_step_node(run_step_id).await? {
                Some(step) => neighbors.incoming(edge(
                    step,
                    current.clone(),
                    "invokes_inference",
                    LineageEvidence::column(
                        "inference_call",
                        "run_step_id",
                        run_step_id.to_string(),
                    ),
                )),
                None => neighbors.gap(open_gap(
                    "inference_call_run_step_missing",
                    "inference_call",
                    &current.id,
                    "run_step_id",
                    format!(
                        "inference_call.run_step_id names run_step {run_step_id}, which does not exist"
                    ),
                    "inference",
                )),
            }
        }
        if let Some(invocation_id) = action_invocation_id {
            let exists: bool = sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM action_invocation WHERE tenant_id = $1 AND id = $2)",
            )
            .bind(self.tenant)
            .bind(invocation_id)
            .fetch_one(&mut *self.conn)
            .await?;
            if exists {
                let mut invocation =
                    LineageNode::row("action_invocation", "action_invocation", invocation_id);
                invocation.table = Some("action_invocation".to_owned());
                neighbors.incoming(edge(
                    invocation,
                    current.clone(),
                    "invokes_inference",
                    LineageEvidence::column(
                        "inference_call",
                        "action_invocation_id",
                        invocation_id.to_string(),
                    ),
                ));
            } else {
                neighbors.gap(open_gap(
                    "inference_call_invocation_missing",
                    "inference_call",
                    &current.id,
                    "action_invocation_id",
                    format!(
                        "inference_call.action_invocation_id names action_invocation {invocation_id}, which does not exist"
                    ),
                    "inference",
                ));
            }
        }
        Ok(neighbors)
    }

    async fn load_action_invocation(
        &mut self,
        node: &LineageNode,
    ) -> Result<Neighbors, sqlx::Error> {
        let Ok(id) = Uuid::parse_str(&node.id) else {
            return Ok(Neighbors::default());
        };
        let row = sqlx::query(
            "SELECT id, action, trace_id, outcome FROM action_invocation
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_optional(&mut *self.conn)
        .await?;
        let Some(row) = row else {
            return Ok(Neighbors::default());
        };
        let mut current = node.clone();
        let action: String = row.get("action");
        let trace_id: Option<String> = row.get("trace_id");
        current.label = Some(action);
        let mut neighbors = Neighbors::default();
        let calls = sqlx::query(
            "SELECT id, model FROM inference_call
              WHERE tenant_id = $1 AND action_invocation_id = $2
              ORDER BY created_at DESC, id LIMIT 100",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_all(&mut *self.conn)
        .await?;
        for call in calls {
            let mut call_node =
                LineageNode::row("inference_call", "inference_call", call.get("id"));
            call_node.label = Some(call.get::<String, _>("model"));
            neighbors.outgoing(edge(
                current.clone(),
                call_node,
                "invokes_inference",
                LineageEvidence::column("inference_call", "action_invocation_id", id.to_string()),
            ));
        }
        if let Some(trace_id) = trace_id.filter(|value| !value.trim().is_empty()) {
            // Typed reference registry (`action_invocation.trace_id` is Correlation): the id
            // is not an FK; resolve it through the recorded correlation columns
            // (`inference_call.trace_id`, `conversation_turn.trace_id`) and the `run:<uuid>`
            // convention the process/workflow steps record.
            let calls = sqlx::query(
                "SELECT id, model FROM inference_call
                  WHERE tenant_id = $1 AND trace_id = $2
                  ORDER BY created_at DESC, id LIMIT 100",
            )
            .bind(self.tenant)
            .bind(&trace_id)
            .fetch_all(&mut *self.conn)
            .await?;
            for call in calls {
                let mut call_node =
                    LineageNode::row("inference_call", "inference_call", call.get("id"));
                call_node.label = Some(call.get::<String, _>("model"));
                neighbors.outgoing(edge(
                    current.clone(),
                    call_node,
                    "correlates_trace",
                    LineageEvidence::column("action_invocation", "trace_id", trace_id.clone()),
                ));
            }
            let turns = sqlx::query(
                "SELECT id, role FROM conversation_turn
                  WHERE tenant_id = $1 AND trace_id = $2
                  ORDER BY seq, id LIMIT 100",
            )
            .bind(self.tenant)
            .bind(&trace_id)
            .fetch_all(&mut *self.conn)
            .await?;
            for turn in turns {
                let mut turn_node =
                    LineageNode::row("conversation_turn", "conversation_turn", turn.get("id"));
                turn_node.label = Some(turn.get::<String, _>("role"));
                neighbors.outgoing(edge(
                    current.clone(),
                    turn_node,
                    "correlates_trace",
                    LineageEvidence::column("action_invocation", "trace_id", trace_id.clone()),
                ));
            }
            if let Some(raw_run) = trace_id.strip_prefix("run:")
                && let Ok(run_id) = Uuid::parse_str(raw_run)
                && let Some(run) = self.run_node(run_id).await?
            {
                neighbors.outgoing(edge(
                    current.clone(),
                    run,
                    "trace_run",
                    LineageEvidence::column("action_invocation", "trace_id", trace_id.clone()),
                ));
            }
        }
        Ok(neighbors)
    }

    async fn load_audit_event(&mut self, node: &LineageNode) -> Result<Neighbors, sqlx::Error> {
        let Ok(id) = Uuid::parse_str(&node.id) else {
            return Ok(Neighbors::default());
        };
        let row = sqlx::query(
            "SELECT id, action, resource_type, resource_id FROM audit_event
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_optional(&mut *self.conn)
        .await?;
        let Some(row) = row else {
            return Ok(Neighbors::default());
        };
        let mut current = node.clone();
        let action: String = row.get("action");
        let resource_type: Option<String> = row.get("resource_type");
        let resource_id: Option<Uuid> = row.get("resource_id");
        current.label = Some(action);
        let mut neighbors = Neighbors::default();
        let registry_validated = reference_spec("audit_event", "resource_id")
            .is_some_and(|spec| matches!(spec.closure, ReferenceClosure::Polymorphic(_)));
        match (resource_type.as_deref(), resource_id) {
            (Some(kind), Some(resource_id)) if !kind.trim().is_empty() => {
                match self.resolve_node(kind, resource_id).await? {
                    Some(resource) => neighbors.incoming(edge(
                        resource,
                        current.clone(),
                        "audited",
                        LineageEvidence::column(
                            "audit_event",
                            "resource_id",
                            resource_id.to_string(),
                        ),
                    )),
                    None => neighbors.gap(open_gap(
                        "audit_event_resource_unresolved",
                        "audit_event",
                        &current.id,
                        "resource_id",
                        format!(
                            "audit_event {id} names resource {kind}:{resource_id}, which is not resolvable in this tenant (polymorphic discriminator {} against the typed reference registry {registry_validated})",
                            if is_registered_reference_kind(kind) {
                                "registered"
                            } else {
                                "unregistered"
                            }
                        ),
                        "audit",
                    )),
                }
            }
            (Some(kind), None) if !kind.trim().is_empty() => {
                neighbors.gap(open_gap(
                    "audit_event_resource_unresolved",
                    "audit_event",
                    &current.id,
                    "resource_id",
                    format!("audit_event {id} names resource_type {kind} without a resource_id"),
                    "audit",
                ));
            }
            _ => {}
        }
        Ok(neighbors)
    }

    async fn load_event(&mut self, node: &LineageNode) -> Result<Neighbors, sqlx::Error> {
        let Ok(id) = Uuid::parse_str(&node.id) else {
            return Ok(Neighbors::default());
        };
        let row = sqlx::query(
            "SELECT id, topic, type, aggregate_type, aggregate_id FROM event
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_optional(&mut *self.conn)
        .await?;
        let Some(row) = row else {
            return Ok(Neighbors::default());
        };
        let mut current = node.clone();
        let topic: String = row.get("topic");
        let kind: String = row.get("type");
        let aggregate_type: String = row.get("aggregate_type");
        let aggregate_id: Uuid = row.get("aggregate_id");
        current.label = Some(format!("{topic}: {kind}"));
        let mut neighbors = Neighbors::default();
        if !is_registered_reference_kind(&aggregate_type) {
            neighbors.gap(open_gap(
                "event_aggregate_type_unregistered",
                "event",
                &current.id,
                "aggregate_id",
                format!(
                    "event {id} names aggregate type {aggregate_type:?}, which is not in the typed reference registry (event.aggregate_id is polymorphic; no single-table FK)"
                ),
                "platform",
            ));
        } else {
            match self.resolve_node(&aggregate_type, aggregate_id).await? {
                Some(aggregate) => neighbors.incoming(edge(
                    aggregate,
                    current.clone(),
                    "emits_event",
                    LineageEvidence::column("event", "aggregate_id", aggregate_id.to_string()),
                )),
                None => neighbors.gap(open_gap(
                    "event_aggregate_missing",
                    "event",
                    &current.id,
                    "aggregate_id",
                    format!(
                        "event {id} names aggregate {aggregate_type}:{aggregate_id}, which does not exist in this tenant (typed reference validated by the registry)"
                    ),
                    "platform",
                )),
            }
        }
        Ok(neighbors)
    }

    async fn load_card_ledger(&mut self, node: &LineageNode) -> Result<Neighbors, sqlx::Error> {
        let Ok(id) = Uuid::parse_str(&node.id) else {
            return Ok(Neighbors::default());
        };
        let row = sqlx::query(
            "SELECT id, card_id, kind FROM card_ledger WHERE tenant_id = $1 AND id = $2",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_optional(&mut *self.conn)
        .await?;
        let Some(row) = row else {
            return Ok(Neighbors::default());
        };
        let mut current = node.clone();
        current.label = Some(row.get::<String, _>("kind"));
        let card_id: Uuid = row.get("card_id");
        let mut neighbors = Neighbors::default();
        match self.card_node(card_id).await? {
            Some(card) => neighbors.incoming(edge(
                card,
                current,
                "has_ledger_row",
                LineageEvidence::column("card_ledger", "card_id", card_id.to_string()),
            )),
            None => neighbors.gap(open_gap(
                "card_ledger_card_missing",
                "card_ledger",
                &node.id,
                "card_id",
                format!("card_ledger.card_id names card {card_id}, which does not exist"),
                "boards",
            )),
        }
        Ok(neighbors)
    }

    async fn load_decision(&mut self, node: &LineageNode) -> Result<Neighbors, sqlx::Error> {
        let Ok(id) = Uuid::parse_str(&node.id) else {
            return Ok(Neighbors::default());
        };
        let row = sqlx::query(
            "SELECT id, card_id, project_id, kind FROM decision
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_optional(&mut *self.conn)
        .await?;
        let Some(row) = row else {
            return Ok(Neighbors::default());
        };
        let mut current = node.clone();
        current.label = Some(row.get::<String, _>("kind"));
        let card_id: Option<Uuid> = row.get("card_id");
        let project_id: Option<Uuid> = row.get("project_id");
        let mut neighbors = Neighbors::default();
        if let Some(card_id) = card_id
            && let Some(card) = self.card_node(card_id).await?
        {
            neighbors.incoming(edge(
                card,
                current.clone(),
                "has_decision",
                LineageEvidence::column("decision", "card_id", card_id.to_string()),
            ));
        }
        if let Some(project_id) = project_id
            && let Some(project) = self.project_node(project_id).await?
        {
            neighbors.incoming(edge(
                project,
                current.clone(),
                "has_decision",
                LineageEvidence::column("decision", "project_id", project_id.to_string()),
            ));
        }
        Ok(neighbors)
    }

    async fn load_revision(&mut self, node: &LineageNode) -> Result<Neighbors, sqlx::Error> {
        let Ok(id) = Uuid::parse_str(&node.id) else {
            return Ok(Neighbors::default());
        };
        let row = sqlx::query(
            "SELECT id, entity_type, entity_id, seq, content_hash FROM revision
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_optional(&mut *self.conn)
        .await?;
        let Some(row) = row else {
            return Ok(Neighbors::default());
        };
        let mut current = node.clone();
        let entity_type: String = row.get("entity_type");
        let entity_id: Uuid = row.get("entity_id");
        let seq: i32 = row.get("seq");
        let content_hash: String = row.get("content_hash");
        current.label = Some(format!("seq={seq}"));
        current.sha256 = Some(content_hash.clone());
        let mut neighbors = Neighbors::default();
        match self.resolve_node(&entity_type, entity_id).await? {
            Some(entity) => neighbors.incoming(edge(
                entity,
                current,
                "has_revision",
                LineageEvidence::column("revision", "entity_id", entity_id.to_string())
                    .with_sha(Some(&content_hash)),
            )),
            None => neighbors.gap(open_gap(
                "revision_entity_unresolved",
                "revision",
                &node.id,
                "entity_id",
                format!(
                    "revision {id} names {entity_type}:{entity_id}, which is not resolvable — the revision reference is loose"
                ),
                "platform",
            )),
        }
        Ok(neighbors)
    }

    // ── board / strata / capability / execution objects ───────────────────────────────────

    async fn load_board(&mut self, node: &LineageNode) -> Result<Neighbors, sqlx::Error> {
        let Ok(id) = Uuid::parse_str(&node.id) else {
            return Ok(Neighbors::default());
        };
        let row =
            sqlx::query("SELECT id, project_id, name FROM board WHERE tenant_id = $1 AND id = $2")
                .bind(self.tenant)
                .bind(id)
                .fetch_optional(&mut *self.conn)
                .await?;
        let Some(row) = row else {
            return Ok(Neighbors::default());
        };
        let mut current = node.clone();
        let project_id: Uuid = row.get("project_id");
        current.label = Some(row.get::<String, _>("name"));
        let mut neighbors = Neighbors::default();
        match self.project_node(project_id).await? {
            Some(project) => neighbors.incoming(edge(
                project,
                current,
                "owns_board",
                LineageEvidence::column("board", "project_id", project_id.to_string()),
            )),
            None => neighbors.gap(open_gap(
                "board_project_missing",
                "board",
                &node.id,
                "project_id",
                format!("board.project_id names project {project_id}, which does not exist"),
                "boards",
            )),
        }
        Ok(neighbors)
    }

    async fn load_strata_pack(&mut self, node: &LineageNode) -> Result<Neighbors, sqlx::Error> {
        let pack_key = node.id.clone();
        let mut neighbors = Neighbors::default();

        let procedures = sqlx::query(
            "SELECT id, title FROM procedure
              WHERE tenant_id = $1 AND knowledge_pack_ref = $2 ORDER BY id LIMIT 100",
        )
        .bind(self.tenant)
        .bind(&pack_key)
        .fetch_all(&mut *self.conn)
        .await?;
        for row in procedures {
            let mut procedure = LineageNode::row("procedure", "procedure", row.get("id"));
            procedure.label = Some(row.get::<String, _>("title"));
            neighbors.incoming(edge(
                procedure,
                node.clone(),
                "paired_knowledge_pack",
                LineageEvidence::column("procedure", "knowledge_pack_ref", pack_key.clone()),
            ));
        }
        let processes = sqlx::query(
            "SELECT id, title FROM process
              WHERE tenant_id = $1 AND knowledge_pack_ref = $2 ORDER BY id LIMIT 100",
        )
        .bind(self.tenant)
        .bind(&pack_key)
        .fetch_all(&mut *self.conn)
        .await?;
        for row in processes {
            let mut process = LineageNode::row("process", "process", row.get("id"));
            process.label = Some(row.get::<String, _>("title"));
            neighbors.incoming(edge(
                process,
                node.clone(),
                "paired_knowledge_pack",
                LineageEvidence::column("process", "knowledge_pack_ref", pack_key.clone()),
            ));
        }
        let documents = sqlx::query(
            "SELECT id, title, content_hash FROM document
              WHERE tenant_id = $1 AND external_ref = $2 ORDER BY id LIMIT 100",
        )
        .bind(self.tenant)
        .bind(&pack_key)
        .fetch_all(&mut *self.conn)
        .await?;
        for row in documents {
            let mut document = LineageNode::row("document", "document", row.get("id"));
            document.label = Some(row.get::<String, _>("title"));
            document.sha256 = row.get::<Option<String>, _>("content_hash");
            let hash = document.sha256.clone();
            neighbors.incoming(edge(
                document,
                node.clone(),
                "ingested_to_pack",
                LineageEvidence::column("document", "external_ref", pack_key.clone())
                    .with_sha(hash.as_deref()),
            ));
        }
        if neighbors.incoming.is_empty() {
            neighbors.gap(open_gap(
                "strata_pack_source_unrecorded",
                "strata_pack",
                &pack_key,
                "pack_source",
                format!(
                    "no procedure, process or document records strata pack {pack_key:?} as its source"
                ),
                "documents",
            ));
        }

        // The persisted fetched leaf evidence (0251): leaf -> pack edges from
        // knowledge_retrieval_leaf, so a pack's ancestors include the leaves knowledge.query
        // actually fetched and sent for it.
        let leaves = sqlx::query(
            "SELECT DISTINCT leaf_id, pack_version
               FROM knowledge_retrieval_leaf
              WHERE tenant_id = $1 AND pack_key = $2
                AND ($3::bigint IS NULL OR pack_version = $3)
              ORDER BY pack_version, leaf_id LIMIT 200",
        )
        .bind(self.tenant)
        .bind(&pack_key)
        .bind(node.version)
        .fetch_all(&mut *self.conn)
        .await?;
        for leaf in leaves {
            let leaf_id: Uuid = leaf.get("leaf_id");
            let pack_version: i32 = leaf.get("pack_version");
            let mut leaf_node =
                LineageNode::row("knowledge_leaf", "knowledge_retrieval_leaf", leaf_id);
            leaf_node.label = Some(format!("{pack_key}@{pack_version}"));
            leaf_node.version = Some(i64::from(pack_version));
            neighbors.incoming(edge(
                leaf_node,
                node.clone(),
                "leaf_in_pack",
                LineageEvidence::column("knowledge_retrieval_leaf", "pack_key", pack_key.clone()),
            ));
        }

        let bindings = sqlx::query(
            "SELECT capability_id, pack_version FROM capability_knowledge
              WHERE tenant_id = $1 AND pack_key = $2
                AND ($3::bigint IS NULL OR pack_version = $3)
              ORDER BY pack_version, id LIMIT 100",
        )
        .bind(self.tenant)
        .bind(&pack_key)
        .bind(node.version)
        .fetch_all(&mut *self.conn)
        .await?;
        let mut bound = 0usize;
        for row in bindings {
            bound += 1;
            let capability_id: Uuid = row.get("capability_id");
            match self.resolve_node("capability", capability_id).await? {
                Some(capability) => neighbors.outgoing(edge(
                    node.clone(),
                    capability,
                    "binds_capability_knowledge",
                    LineageEvidence::column("capability_knowledge", "pack_key", pack_key.clone()),
                )),
                None => neighbors.gap(open_gap(
                    "capability_knowledge_capability_missing",
                    "strata_pack",
                    &pack_key,
                    "capability_knowledge",
                    format!(
                        "capability_knowledge.pack_key {pack_key:?} names capability {capability_id}, which does not exist"
                    ),
                    "capabilities",
                )),
            }
        }
        if bound == 0 {
            neighbors.gap(open_gap(
                "strata_pack_no_capability_binding",
                "strata_pack",
                &pack_key,
                "capability_knowledge",
                format!(
                    "no capability_knowledge row binds strata pack {pack_key:?}; what the pack feeds is unrecorded"
                ),
                "capabilities",
            ));
        }
        Ok(neighbors)
    }

    async fn load_capability(&mut self, node: &LineageNode) -> Result<Neighbors, sqlx::Error> {
        let Ok(id) = Uuid::parse_str(&node.id) else {
            return Ok(Neighbors::default());
        };
        let row =
            sqlx::query("SELECT id, code, label FROM capability WHERE tenant_id = $1 AND id = $2")
                .bind(self.tenant)
                .bind(id)
                .fetch_optional(&mut *self.conn)
                .await?;
        let Some(row) = row else {
            return Ok(Neighbors::default());
        };
        let mut current = node.clone();
        let code: String = row.get("code");
        let label: String = row.get("label");
        current.label = Some(format!("{code}: {label}"));
        let mut neighbors = Neighbors::default();

        let bindings = sqlx::query(
            "SELECT pack_key, pack_version FROM capability_knowledge
              WHERE tenant_id = $1 AND capability_id = $2
              ORDER BY pack_key, pack_version LIMIT 100",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_all(&mut *self.conn)
        .await?;
        for binding in bindings {
            let pack_key: String = binding.get("pack_key");
            let pack_version: i32 = binding.get("pack_version");
            let pack = LineageNode {
                node_type: "strata_pack".to_owned(),
                id: pack_key.clone(),
                table: Some("capability_knowledge".to_owned()),
                label: Some(pack_key.clone()),
                sha256: None,
                path: None,
                version: Some(i64::from(pack_version)),
                source_sha: None,
            };
            neighbors.incoming(edge(
                pack,
                current.clone(),
                "binds_capability_knowledge",
                LineageEvidence::column("capability_knowledge", "pack_key", pack_key),
            ));
        }
        let retrievals = sqlx::query(
            "SELECT id, packs, hits FROM knowledge_retrieval
              WHERE tenant_id = $1 AND capability_id = $2
              ORDER BY created_at DESC, id LIMIT 100",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_all(&mut *self.conn)
        .await?;
        for retrieval in retrievals {
            let packs: i32 = retrieval.get("packs");
            let hits: i32 = retrieval.get("hits");
            let mut retrieval_node = LineageNode::row(
                "knowledge_retrieval",
                "knowledge_retrieval",
                retrieval.get("id"),
            );
            retrieval_node.label = Some(format!("packs={packs} hits={hits}"));
            neighbors.outgoing(edge(
                current.clone(),
                retrieval_node,
                "records_retrieval",
                LineageEvidence::column("knowledge_retrieval", "capability_id", id.to_string()),
            ));
        }
        let agents = sqlx::query(
            "SELECT id, key FROM capability_agent
              WHERE tenant_id = $1 AND capability_id = $2 ORDER BY id LIMIT 100",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_all(&mut *self.conn)
        .await?;
        for agent in agents {
            let mut agent_node =
                LineageNode::row("capability_agent", "capability_agent", agent.get("id"));
            agent_node.label = Some(agent.get::<String, _>("key"));
            neighbors.outgoing(edge(
                current.clone(),
                agent_node,
                "has_agent",
                LineageEvidence::column("capability_agent", "capability_id", id.to_string()),
            ));
        }
        Ok(neighbors)
    }

    async fn load_knowledge_retrieval(
        &mut self,
        node: &LineageNode,
    ) -> Result<Neighbors, sqlx::Error> {
        let Ok(id) = Uuid::parse_str(&node.id) else {
            return Ok(Neighbors::default());
        };
        let row = sqlx::query(
            "SELECT id, capability_id, packs, hits, run_id FROM knowledge_retrieval
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_optional(&mut *self.conn)
        .await?;
        let Some(row) = row else {
            return Ok(Neighbors::default());
        };
        let mut current = node.clone();
        let capability_id: Uuid = row.get("capability_id");
        let packs: i32 = row.get("packs");
        let hits: i32 = row.get("hits");
        let run_id: Option<Uuid> = row.get("run_id");
        current.label = Some(format!("packs={packs} hits={hits}"));
        let mut neighbors = Neighbors::default();
        match self.resolve_node("capability", capability_id).await? {
            Some(capability) => neighbors.incoming(edge(
                capability,
                current.clone(),
                "records_retrieval",
                LineageEvidence::column("knowledge_retrieval", "capability_id", capability_id.to_string()),
            )),
            None => neighbors.gap(open_gap(
                "knowledge_retrieval_capability_missing",
                "knowledge_retrieval",
                &current.id,
                "capability_id",
                format!(
                    "knowledge_retrieval.capability_id names capability {capability_id}, which does not exist in this tenant (deliberate no-FK boundary in 0104; the ledger outlives a retired capability)"
                ),
                "capabilities",
            )),
        }
        if let Some(run_id) = run_id {
            match self.run_node(run_id).await? {
                Some(run) => neighbors.incoming(edge(
                    run,
                    current.clone(),
                    "retrieves_in_run",
                    LineageEvidence::column("knowledge_retrieval", "run_id", run_id.to_string()),
                )),
                None => neighbors.gap(open_gap(
                    "knowledge_retrieval_run_missing",
                    "knowledge_retrieval",
                    &current.id,
                    "run_id",
                    format!("knowledge_retrieval.run_id names run {run_id}, which does not exist"),
                    "capabilities",
                )),
            }
        }
        // The fetched leaf ids persisted with this retrieval (0251): every contributing pack's
        // leaves become knowledge_leaf nodes with retrieval -> leaf evidence. The old open
        // `fetched_not_persisted_leaf_ids` gap is gone; a pre-0251 row with counts but no
        // persisted leaf rows is named as a data gap instead.
        let leaves = sqlx::query(
            "SELECT leaf_id, pack_key, pack_version
               FROM knowledge_retrieval_leaf
              WHERE tenant_id = $1 AND retrieval_id = $2
              ORDER BY pack_key, pack_version, leaf_id LIMIT 500",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_all(&mut *self.conn)
        .await?;
        let mut seen_leaves: HashSet<String> = HashSet::new();
        for leaf in leaves {
            let leaf_id: Uuid = leaf.get("leaf_id");
            let pack_key: String = leaf.get("pack_key");
            let pack_version: i32 = leaf.get("pack_version");
            let leaf_key = leaf_id.to_string();
            if !seen_leaves.insert(leaf_key) {
                continue;
            }
            let mut leaf_node =
                LineageNode::row("knowledge_leaf", "knowledge_retrieval_leaf", leaf_id);
            leaf_node.label = Some(format!("{pack_key}@{pack_version}"));
            leaf_node.version = Some(i64::from(pack_version));
            neighbors.outgoing(edge(
                current.clone(),
                leaf_node,
                "fetched_leaf",
                LineageEvidence::column("knowledge_retrieval_leaf", "leaf_id", leaf_id.to_string()),
            ));
        }
        if packs > 0 && seen_leaves.is_empty() {
            neighbors.gap(open_gap(
                "knowledge_retrieval_leaf_ids_unrecorded",
                "knowledge_retrieval",
                &current.id,
                "knowledge_retrieval_leaf_ids",
                format!(
                    "knowledge_retrieval {} recorded {packs} contributing pack(s) with no persisted knowledge_retrieval_leaf rows (written before 0251)",
                    current.id
                ),
                "capabilities",
            ));
        }
        Ok(neighbors)
    }

    async fn load_knowledge_leaf(&mut self, node: &LineageNode) -> Result<Neighbors, sqlx::Error> {
        let Ok(leaf_id) = Uuid::parse_str(&node.id) else {
            return Ok(Neighbors::default());
        };
        let rows = sqlx::query(
            "SELECT retrieval_id, pack_key, pack_version
               FROM knowledge_retrieval_leaf
              WHERE tenant_id = $1 AND leaf_id = $2
              ORDER BY pack_key, pack_version, retrieval_id LIMIT 200",
        )
        .bind(self.tenant)
        .bind(leaf_id)
        .fetch_all(&mut *self.conn)
        .await?;
        let mut neighbors = Neighbors::default();
        let mut seen_packs: HashSet<String> = HashSet::new();
        let mut seen_retrievals: HashSet<Uuid> = HashSet::new();
        let leaf_key = leaf_id.to_string();
        for row in rows {
            let retrieval_id: Uuid = row.get("retrieval_id");
            let pack_key: String = row.get("pack_key");
            let pack_version: i32 = row.get("pack_version");
            if seen_packs.insert(pack_key.clone()) {
                let pack = LineageNode {
                    node_type: "strata_pack".to_owned(),
                    id: pack_key.clone(),
                    table: Some("knowledge_retrieval_leaf".to_owned()),
                    label: Some(pack_key.clone()),
                    sha256: None,
                    path: None,
                    version: Some(i64::from(pack_version)),
                    source_sha: None,
                };
                neighbors.outgoing(edge(
                    node.clone(),
                    pack,
                    "leaf_in_pack",
                    LineageEvidence::column(
                        "knowledge_retrieval_leaf",
                        "pack_key",
                        pack_key.clone(),
                    ),
                ));
            }
            if seen_retrievals.insert(retrieval_id) {
                let mut retrieval =
                    LineageNode::row("knowledge_retrieval", "knowledge_retrieval", retrieval_id);
                retrieval.label = Some(format!("fetched leaf {leaf_key}"));
                neighbors.incoming(edge(
                    retrieval,
                    node.clone(),
                    "fetched_leaf",
                    LineageEvidence::column(
                        "knowledge_retrieval_leaf",
                        "leaf_id",
                        leaf_key.clone(),
                    ),
                ));
            }
        }
        Ok(neighbors)
    }

    async fn load_procedure(&mut self, node: &LineageNode) -> Result<Neighbors, sqlx::Error> {
        let Ok(id) = Uuid::parse_str(&node.id) else {
            return Ok(Neighbors::default());
        };
        let row = sqlx::query(
            "SELECT id, title, knowledge_pack_ref, source_asset_id FROM procedure
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_optional(&mut *self.conn)
        .await?;
        let Some(row) = row else {
            return Ok(Neighbors::default());
        };
        let mut current = node.clone();
        let title: String = row.get("title");
        let pack_ref: String = row.get("knowledge_pack_ref");
        let source_asset_id: Option<Uuid> = row.get("source_asset_id");
        current.label = Some(title);
        let mut neighbors = Neighbors::default();
        if let Some(source_asset_id) = source_asset_id {
            match self.resolve_node("governed_asset", source_asset_id).await? {
                Some(asset) => neighbors.incoming(edge(
                    asset,
                    current.clone(),
                    "derives_procedure",
                    LineageEvidence::column(
                        "procedure",
                        "source_asset_id",
                        source_asset_id.to_string(),
                    ),
                )),
                None => neighbors.gap(open_gap(
                    "procedure_source_missing",
                    "procedure",
                    &current.id,
                    "source_asset_id",
                    format!(
                        "procedure.source_asset_id names governed_asset {source_asset_id}, which does not exist"
                    ),
                    "governance",
                )),
            }
        }
        if !pack_ref.trim().is_empty() {
            let pack = LineageNode {
                node_type: "strata_pack".to_owned(),
                id: pack_ref.clone(),
                table: Some("procedure".to_owned()),
                label: Some(pack_ref.clone()),
                sha256: None,
                path: None,
                version: None,
                source_sha: None,
            };
            neighbors.outgoing(edge(
                current,
                pack,
                "paired_knowledge_pack",
                LineageEvidence::column("procedure", "knowledge_pack_ref", pack_ref),
            ));
        }
        Ok(neighbors)
    }

    async fn load_process(&mut self, node: &LineageNode) -> Result<Neighbors, sqlx::Error> {
        let Ok(id) = Uuid::parse_str(&node.id) else {
            return Ok(Neighbors::default());
        };
        let row = sqlx::query(
            "SELECT id, title, knowledge_pack_ref, source_asset_id FROM process
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_optional(&mut *self.conn)
        .await?;
        let Some(row) = row else {
            return Ok(Neighbors::default());
        };
        let mut current = node.clone();
        let title: String = row.get("title");
        let pack_ref: String = row.get("knowledge_pack_ref");
        let source_asset_id: Option<Uuid> = row.get("source_asset_id");
        current.label = Some(title);
        let mut neighbors = Neighbors::default();
        if let Some(source_asset_id) = source_asset_id {
            match self.resolve_node("governed_asset", source_asset_id).await? {
                Some(asset) => neighbors.incoming(edge(
                    asset,
                    current.clone(),
                    "derives_process",
                    LineageEvidence::column("process", "source_asset_id", source_asset_id.to_string()),
                )),
                None => neighbors.gap(open_gap(
                    "process_source_missing",
                    "process",
                    &current.id,
                    "source_asset_id",
                    format!(
                        "process.source_asset_id names governed_asset {source_asset_id}, which does not exist"
                    ),
                    "governance",
                )),
            }
        }
        if !pack_ref.trim().is_empty() {
            let pack = LineageNode {
                node_type: "strata_pack".to_owned(),
                id: pack_ref.clone(),
                table: Some("process".to_owned()),
                label: Some(pack_ref.clone()),
                sha256: None,
                path: None,
                version: None,
                source_sha: None,
            };
            neighbors.outgoing(edge(
                current,
                pack,
                "paired_knowledge_pack",
                LineageEvidence::column("process", "knowledge_pack_ref", pack_ref),
            ));
        }
        Ok(neighbors)
    }

    async fn load_runner_artefact(&mut self, node: &LineageNode) -> Result<Neighbors, sqlx::Error> {
        let Ok(id) = Uuid::parse_str(&node.id) else {
            return Ok(Neighbors::default());
        };
        let row = sqlx::query(
            "SELECT id, run_id, name, sha256, object_key FROM runner_artefact
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_optional(&mut *self.conn)
        .await?;
        let Some(row) = row else {
            return Ok(Neighbors::default());
        };
        let mut current = node.clone();
        let run_id: Uuid = row.get("run_id");
        let name: String = row.get("name");
        let sha256: String = row.get("sha256");
        let object_key: String = row.get("object_key");
        current.label = Some(name);
        current.sha256 = Some(sha256.clone());
        let mut neighbors = Neighbors::default();
        let runner = sqlx::query(
            "SELECT id, status, job_name FROM runner_run WHERE tenant_id = $1 AND id = $2",
        )
        .bind(self.tenant)
        .bind(run_id)
        .fetch_optional(&mut *self.conn)
        .await?;
        match runner {
            Some(runner) => {
                let mut runner_node =
                    LineageNode::row("runner_run", "runner_run", runner.get("id"));
                runner_node.label = Some(runner.get::<String, _>("job_name"));
                neighbors.incoming(edge(
                    runner_node,
                    current.clone(),
                    "produced_artefact",
                    LineageEvidence::column("runner_artefact", "run_id", run_id.to_string())
                        .with_sha(Some(&sha256)),
                ));
            }
            None => neighbors.gap(open_gap(
                "runner_artefact_run_missing",
                "runner_artefact",
                &current.id,
                "run_id",
                format!("runner_artefact.run_id names runner_run {run_id}, which does not exist"),
                "platform",
            )),
        }
        let object = LineageNode {
            node_type: "minio_object".to_owned(),
            id: object_key.clone(),
            table: Some("runner_artefact".to_owned()),
            label: Some(object_key.clone()),
            sha256: Some(sha256.clone()),
            path: None,
            version: None,
            source_sha: None,
        };
        neighbors.outgoing(edge(
            current,
            object,
            "stored_as_object",
            LineageEvidence::column("runner_artefact", "object_key", object_key)
                .with_sha(Some(&sha256)),
        ));
        Ok(neighbors)
    }

    async fn load_runner_run(&mut self, node: &LineageNode) -> Result<Neighbors, sqlx::Error> {
        let Ok(id) = Uuid::parse_str(&node.id) else {
            return Ok(Neighbors::default());
        };
        let row = sqlx::query(
            "SELECT id, job_id, job_name, status FROM runner_run
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(self.tenant)
        .bind(id)
        .fetch_optional(&mut *self.conn)
        .await?;
        let Some(row) = row else {
            return Ok(Neighbors::default());
        };
        let mut current = node.clone();
        let job_id: Uuid = row.get("job_id");
        current.label = Some(row.get::<String, _>("job_name"));
        let mut neighbors = Neighbors::default();
        let mut job = LineageNode::row("job", "job", job_id);
        job.table = Some("job".to_owned());
        neighbors.incoming(edge(
            job,
            current,
            "dispatches_runner_run",
            LineageEvidence::column("runner_run", "job_id", job_id.to_string()),
        ));
        Ok(neighbors)
    }

    async fn load_minio_object(&mut self, node: &LineageNode) -> Result<Neighbors, sqlx::Error> {
        let key = node.id.clone();
        let mut neighbors = Neighbors::default();
        let documents = sqlx::query(
            "SELECT id, title, content_hash FROM document
              WHERE tenant_id = $1 AND object_key = $2 ORDER BY id LIMIT 100",
        )
        .bind(self.tenant)
        .bind(&key)
        .fetch_all(&mut *self.conn)
        .await?;
        for row in documents {
            let hash: Option<String> = row.get("content_hash");
            let mut document = LineageNode::row("document", "document", row.get("id"));
            document.label = Some(row.get::<String, _>("title"));
            document.sha256 = hash.clone();
            neighbors.incoming(edge(
                document,
                node.clone(),
                "stored_as_object",
                LineageEvidence::column("document", "object_key", key.clone())
                    .with_sha(hash.as_deref()),
            ));
        }
        let artefacts = sqlx::query(
            "SELECT id, name, sha256 FROM runner_artefact
              WHERE tenant_id = $1 AND object_key = $2 ORDER BY id LIMIT 100",
        )
        .bind(self.tenant)
        .bind(&key)
        .fetch_all(&mut *self.conn)
        .await?;
        for row in artefacts {
            let sha: String = row.get("sha256");
            let mut artefact =
                LineageNode::row("runner_artefact", "runner_artefact", row.get("id"));
            artefact.label = Some(row.get::<String, _>("name"));
            artefact.sha256 = Some(sha.clone());
            neighbors.incoming(edge(
                artefact,
                node.clone(),
                "stored_as_object",
                LineageEvidence::column("runner_artefact", "object_key", key.clone())
                    .with_sha(Some(&sha)),
            ));
        }
        if neighbors.incoming.is_empty() {
            neighbors.gap(open_gap(
                "object_owner_unrecorded",
                "minio_object",
                &key,
                "object_key",
                format!("no document or runner_artefact row records object_key {key:?}"),
                "platform",
            ));
        }
        Ok(neighbors)
    }
}
