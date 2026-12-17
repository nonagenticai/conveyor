#![forbid(unsafe_code)]
//! The data lineage read model's served action (roadmap H1-D3, DA-R02, DA-R09).
//!
//! `data.lineage_query` answers the provenance of a document, an output page, a served record
//! page, a card/run or a strata pack over the record's ledgers, references, hashes, snapshots and
//! pins. Every edge cites the recorded table, column and reference (or hash); a declared link
//! with no recorded target is refused as speculation and named in `gaps`. `subject_type: "gaps"`
//! returns the gap register itself, one source shared with the acceptance harness.

use conveyor_store as store;
use conveyor_store::lineage::{
    LineageEdge, LineageEvidence, LineageGap, LineageGraph, LineageNode, LineageQuery,
    LineageStoreError,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;

use crate::control::{invalid, store_error};
use crate::invoke::{ActionError, HandlerCtx};

/// `data.lineage_query` — the subject and traversal options.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LineageQueryIn {
    /// The subject kind: `document`, `output_page`, `record_page`, `card`, `run`,
    /// `strata_pack` or `gaps` (the gap register).
    pub subject_type: String,
    /// The subject id: a UUID, an `docs/output-<id>.html` path, a `docs/standards/<id>.html`
    /// path, a strata pack key, or omitted for `gaps`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject_id: Option<String>,
    /// The record page/snapshot version when the subject is a record page; newest when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<i64>,
    /// `ancestors`, `descendants` or `both` (the default).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<String>,
    /// Maximum hops from the subject (default 4, capped at 6).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_depth: Option<u32>,
}

/// One node on a lineage path.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LineageNodeOut {
    /// The node kind (`document`, `artefact`, `run`, `minio_object`, …).
    pub node_type: String,
    /// The node id (UUID, path or pack key).
    pub id: String,
    /// The physical table the node's row lives in, when one does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub table: Option<String>,
    /// A readable label (title, name, path, status).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The recorded content hash, when one exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    /// The path for a page node.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// The record/snapshot version for a versioned node.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<i64>,
    /// The git commit a record snapshot names (`record_snapshot.source_sha`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_sha: Option<String>,
}

/// The recorded evidence one edge cites.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LineageEvidenceOut {
    /// The table (or ledger) the reference is recorded in.
    pub table: String,
    /// The column (or JSON pointer) the reference is recorded in.
    pub column: String,
    /// The recorded reference value (an id, key or pointer).
    pub value: String,
    /// The recorded content hash, when the edge also carries one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
}

/// One evidenced edge; `from` is the source and `to` derives from it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LineageEdgeOut {
    pub from: LineageNodeOut,
    pub to: LineageNodeOut,
    /// The edge relation (`renders_output_page`, `cited_by_artefact`, `has_run`, …).
    pub relation: String,
    pub evidence: LineageEvidenceOut,
}

/// One named gap: a missing link or a known open provenance gap.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LineageGapOut {
    pub code: String,
    pub subject_type: String,
    pub subject_id: String,
    pub relation: String,
    pub detail: String,
    pub owner: String,
    /// `open` or `closed`.
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence: Option<String>,
}

/// The lineage answer for one subject.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LineageQueryOut {
    pub subject: LineageNodeOut,
    pub ancestors: Vec<LineageEdgeOut>,
    pub descendants: Vec<LineageEdgeOut>,
    pub gaps: Vec<LineageGapOut>,
    /// True only when every returned path edge is recorded and no open gap was encountered.
    pub proven: bool,
}

fn node_out(node: LineageNode) -> LineageNodeOut {
    LineageNodeOut {
        node_type: node.node_type,
        id: node.id,
        table: node.table,
        label: node.label,
        sha256: node.sha256,
        path: node.path,
        version: node.version,
        source_sha: node.source_sha,
    }
}

fn evidence_out(evidence: LineageEvidence) -> LineageEvidenceOut {
    LineageEvidenceOut {
        table: evidence.table,
        column: evidence.column,
        value: evidence.value,
        sha256: evidence.sha256,
    }
}

fn edge_out(edge: LineageEdge) -> LineageEdgeOut {
    LineageEdgeOut {
        from: node_out(edge.from),
        to: node_out(edge.to),
        relation: edge.relation,
        evidence: evidence_out(edge.evidence),
    }
}

fn gap_out(gap: LineageGap) -> LineageGapOut {
    LineageGapOut {
        code: gap.code,
        subject_type: gap.subject_type,
        subject_id: gap.subject_id,
        relation: gap.relation,
        detail: gap.detail,
        owner: gap.owner,
        status: gap.status,
        evidence: gap.evidence,
    }
}

fn graph_out(graph: LineageGraph) -> LineageQueryOut {
    LineageQueryOut {
        subject: node_out(graph.subject),
        ancestors: graph.ancestors.into_iter().map(edge_out).collect(),
        descendants: graph.descendants.into_iter().map(edge_out).collect(),
        gaps: graph.gaps.into_iter().map(gap_out).collect(),
        proven: graph.proven,
    }
}

fn lineage_error(error: LineageStoreError, action: &str) -> ActionError {
    match error {
        LineageStoreError::UnknownSubjectType(value) => invalid(
            "subject_type",
            "invalid_value",
            format!(
                "{value:?} is not a lineage subject type; expected one of {}",
                store::lineage::SUBJECT_TYPES.join(", ")
            ),
        ),
        LineageStoreError::MissingSubjectId => invalid(
            "subject_id",
            "required",
            "subject_id is required for this subject_type",
        ),
        LineageStoreError::InvalidSubjectId(detail) => {
            invalid("subject_id", "invalid_value", detail)
        }
        LineageStoreError::InvalidDirection(detail) => {
            invalid("direction", "invalid_value", detail)
        }
        LineageStoreError::NotFound(what) => ActionError::new(
            404,
            "not_found",
            format!("no {what} in this tenant matches the lineage subject"),
        ),
        LineageStoreError::GapRegister(detail) => {
            tracing::error!(%detail, action, "lineage gap register is unreadable");
            ActionError::internal()
        }
        LineageStoreError::Database(error) => store_error(error, action),
    }
}

#[crate::action(
    name = "data.lineage_query",
    version = 1,
    kind = "internal",
    scopes = ["governance:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn data_lineage_query(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: LineageQueryIn,
) -> Result<LineageQueryOut, ActionError> {
    let query = LineageQuery {
        subject_type: input.subject_type,
        subject_id: input.subject_id,
        version: input.version,
        direction: input.direction.unwrap_or_else(|| "both".to_owned()),
        max_depth: input.max_depth,
    };
    let graph = store::lineage::query_lineage_tx(&mut *tx, ctx.tenant, &query)
        .await
        .map_err(|error| lineage_error(error, ctx.action))?;
    Ok(graph_out(graph))
}
