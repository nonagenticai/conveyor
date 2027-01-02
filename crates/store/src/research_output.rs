//! R6 of the research capability (`docs/plans/research-capability/README.md` §4.3 item 8;
//! tracking issue #3423): output compilation and publication.
//!
//! A `research_output` is a prepared snapshot of one approved protocol version: the protocol
//! version, an optional sealed corpus version, the accepted claims and observations anchored to
//! that protocol version and the analysis runs of that protocol version, pinned by their
//! content hashes, plus the template identity. Preparation is content-addressed — identical
//! snapshot content in one project resolves to the same row.
//!
//! Compilation renders the snapshot under the template (the project's pinned profile version
//! or the built-in default renderer) into three hash-pinned documents — canonical JSON, HTML
//! and CSV — and a `governed_asset(kind='publication')` draft, and records a canonical manifest
//! whose `artifact_hash` is the JSON document's content hash. The output never recomputes the
//! producer's numbers: the analysis result bodies are copied verbatim into the artifact.
//!
//! Publication is a human-only approval gate (`research.output.publish`, quorum 1 or 2 from
//! the pinned profile's `publication.dual_control`); [`apply_output_publish_tx`] flips the
//! output to `published` and the governed asset to `approved` inside `approvals.decide`'s
//! transaction.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use conveyor_domain::AssetStatus;
use conveyor_domain::TenantId;
use conveyor_domain::compare::content_hash;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::governance::{
    GovernanceStoreError, NewAsset, get_asset_tx, insert_asset_tx, transition_asset_tx,
};
use crate::research_corpus::{ResearchCorpusStoreError, corpus_get_tx, corpus_version_get_tx};
use crate::research_profile::{
    ResearchProfileStoreError, profile_pin_get_tx, profile_version_get_tx,
};
use crate::research_protocol::{
    ResearchProtocolStoreError, protocol_get_tx, protocol_version_get_tx,
};

/// The snapshot schema token recorded in every prepared snapshot.
pub const SNAPSHOT_SCHEMA: &str = "conveyor.research.output_snapshot/1";
/// The artifact schema token recorded in the canonical JSON artifact.
pub const ARTIFACT_SCHEMA: &str = "conveyor.research.output/1";
/// The manifest schema token recorded in every output manifest.
pub const MANIFEST_SCHEMA: &str = "conveyor.research.output_manifest/1";
/// The built-in template name.
pub const DEFAULT_TEMPLATE: &str = "default";
/// The approval gate that publishes one output.
pub const OUTPUT_PUBLISH_GATE: &str = "research.output.publish";
/// The approval gate that records one declared role's sign-off over a compiled output
/// (`publication.signoff` in the pinned profile).
pub const OUTPUT_SIGNOFF_GATE: &str = "research.output.signoff";
/// The `meta.target` prefix for a publication gate.
pub const OUTPUT_TARGET_PREFIX: &str = "research_output/";
/// The `governed_asset.kind` of the compiled publication artifact.
pub const PUBLICATION_ASSET_KIND: &str = "publication";

/// Why an output read or write failed.
#[derive(Debug, thiserror::Error)]
pub enum ResearchOutputStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// The caller named a value the output model refuses (`output_invalid`).
    #[error("output_invalid: {0}")]
    Invalid(&'static str),
    /// The output was withdrawn or superseded and can no longer move.
    #[error("the output is {0}")]
    Withdrawn(String),
    /// A snapshotted claim is not accepted (or changed since the snapshot was prepared).
    #[error("claim {claim_id} is {state}")]
    UnresolvedClaim {
        /// The unresolved claim.
        claim_id: Uuid,
        /// `proposed | rejected | superseded | missing | changed`.
        state: String,
    },
    /// A snapshotted observation is not accepted (or changed since prepare).
    #[error("observation {observation_id} is {state}")]
    UnresolvedObservation {
        /// The unresolved observation.
        observation_id: Uuid,
        /// `proposed | rejected | superseded | missing | changed`.
        state: String,
    },
    /// The output cannot be published because it has not been compiled.
    #[error("output_not_compiled: the output is {0}")]
    NotCompiled(String),
    /// The output is already published.
    #[error("output_already_published: the output is already published")]
    AlreadyPublished,
    /// The publication approval the effect cited is not an approved publication gate.
    #[error("output_approval_not_passed: the publication approval has not passed")]
    ApprovalNotPassed,
}

fn protocol_error(error: ResearchProtocolStoreError) -> ResearchOutputStoreError {
    match error {
        ResearchProtocolStoreError::Database(db) => ResearchOutputStoreError::Database(db),
        ResearchProtocolStoreError::NotFound(what) => ResearchOutputStoreError::NotFound(what),
        _ => ResearchOutputStoreError::Invalid("the protocol row is not usable for an output"),
    }
}

fn corpus_error(error: ResearchCorpusStoreError) -> ResearchOutputStoreError {
    match error {
        ResearchCorpusStoreError::Database(db) => ResearchOutputStoreError::Database(db),
        ResearchCorpusStoreError::NotFound(what) => ResearchOutputStoreError::NotFound(what),
        _ => ResearchOutputStoreError::Invalid("the corpus row is not usable for an output"),
    }
}

fn profile_error(error: ResearchProfileStoreError) -> ResearchOutputStoreError {
    match error {
        ResearchProfileStoreError::Database(db) => ResearchOutputStoreError::Database(db),
        ResearchProfileStoreError::NotFound(what) => ResearchOutputStoreError::NotFound(what),
        _ => ResearchOutputStoreError::Invalid("the profile row is not usable for an output"),
    }
}

fn governance_error(error: GovernanceStoreError) -> ResearchOutputStoreError {
    match error {
        GovernanceStoreError::Database(db) => ResearchOutputStoreError::Database(db),
        GovernanceStoreError::NotFound => ResearchOutputStoreError::NotFound("governed asset"),
        _ => ResearchOutputStoreError::Invalid(
            "the governed publication asset is not in a state this transition accepts",
        ),
    }
}

/// One hash-pinned compiled document.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct OutputDocumentRef {
    /// The document row id.
    pub document_id: Uuid,
    /// The SHA-256 of the document body.
    pub content_hash: String,
}

/// One `research_output` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchOutputRow {
    /// Row id.
    pub id: Uuid,
    /// The owning project.
    pub project_id: Uuid,
    /// The pinned protocol version.
    pub protocol_version_id: Uuid,
    /// The pinned sealed corpus version, when named.
    pub corpus_version_id: Option<Uuid>,
    /// The pinned accepted claims (ascending id).
    pub claim_ids: Vec<Uuid>,
    /// The pinned accepted observations (ascending id).
    pub observation_ids: Vec<Uuid>,
    /// The pinned analysis runs (ascending id).
    pub analysis_run_ids: Vec<Uuid>,
    /// The canonical snapshot document.
    pub snapshot: Value,
    /// The canonical snapshot hash (includes the template identity).
    pub snapshot_hash: String,
    /// The template name (`default` for the built-in renderer).
    pub template_name: String,
    /// The pinned profile version that supplied the template, when it did.
    pub template_profile_version_id: Option<Uuid>,
    /// The SHA-256 of the template object.
    pub template_content_hash: Option<String>,
    /// `prepared | compiled | published`.
    pub status: String,
    /// `{json, html, csv}` -> `{document_id, content_hash}`.
    pub documents: Value,
    /// The canonical JSON artifact hash (the manifest's `artifact_hash`).
    pub artifact_hash: Option<String>,
    /// The canonical manifest.
    pub manifest: Value,
    /// The canonical manifest hash.
    pub manifest_hash: Option<String>,
    /// The governed publication asset.
    pub governed_asset_id: Option<Uuid>,
    /// The approval that published the output.
    pub publication_approval_id: Option<Uuid>,
    /// Who approved the publication.
    pub published_by: Option<Uuid>,
    /// When the output was published.
    pub published_at: Option<DateTime<Utc>>,
    /// The predecessor this output supersedes, when it supersedes one (R20-D).
    pub supersedes_id: Option<Uuid>,
    /// The person who withdrew or superseded the output (R20-D).
    pub withdrawn_by: Option<Uuid>,
    /// When the output was withdrawn or superseded (R20-D).
    pub withdrawn_at: Option<DateTime<Utc>>,
    /// Why the output was withdrawn or superseded (R20-D).
    pub withdraw_reason: String,
    /// The creating actor.
    pub created_by: Option<Uuid>,
    /// `user | agent | service`.
    pub created_by_kind: String,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

const OUTPUT_COLUMNS: &str = "id, project_id, protocol_version_id, corpus_version_id, claim_ids, \
                              observation_ids, analysis_run_ids, snapshot, snapshot_hash, \
                              template_name, template_profile_version_id, template_content_hash, \
                              status, documents, artifact_hash, manifest, manifest_hash, \
                              governed_asset_id, publication_approval_id, published_by, \
                              published_at, supersedes_id, withdrawn_by, withdrawn_at, \
                              withdraw_reason, created_by, created_by_kind, created_at, \
                              updated_at";

/// A new output to prepare (or resolve to the existing row of the same snapshot hash).
#[derive(Clone, Debug)]
pub struct NewResearchOutput {
    /// The protocol version to snapshot (its protocol anchors the project).
    pub protocol_version_id: Uuid,
    /// The sealed corpus version to pin, when named.
    pub corpus_version_id: Option<Uuid>,
    /// Explicit claim ids; `None` takes every accepted claim of the protocol version.
    pub claim_ids: Option<Vec<Uuid>>,
    /// Explicit observation ids; `None` takes every accepted observation of the protocol version.
    pub observation_ids: Option<Vec<Uuid>>,
    /// Explicit analysis run ids; `None` takes every run of the protocol version.
    pub analysis_run_ids: Option<Vec<Uuid>>,
    /// The template name; `None` is [`DEFAULT_TEMPLATE`].
    pub template_name: Option<String>,
    /// The creating actor.
    pub created_by: Option<Uuid>,
    /// `user | agent | service`.
    pub created_by_kind: String,
}

/// The compiled documents and manifest to record when an output moves to `compiled`.
#[derive(Clone, Debug)]
pub struct NewCompiledOutput {
    /// `{json, html, csv}` -> `{document_id, content_hash}`.
    pub documents: Value,
    /// The canonical JSON artifact hash.
    pub artifact_hash: String,
    /// The canonical manifest.
    pub manifest: Value,
    /// The canonical manifest hash.
    pub manifest_hash: String,
    /// The governed publication asset id.
    pub governed_asset_id: Uuid,
}

/// The publication pre-check: the row and the quorum the gate needs.
#[derive(Clone, Debug)]
pub struct PublishCheck {
    /// The compiled output.
    pub row: ResearchOutputRow,
    /// True when the project's pinned profile sets `publication.dual_control = true`.
    pub dual_control: bool,
    /// The per-role sign-off roles the pinned profile declares (`publication.signoff`), in
    /// declared order; each needs an approved `research.output.signoff` approval over the exact
    /// compiled artifact before the publication gate may open.
    pub signoff_roles: Vec<String>,
}

fn valid_hash(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

/// The built-in template: English headings and labels used when the pinned profile declares no
/// template of that name.
pub fn built_in_template() -> Value {
    json!({
        "title": "Research report",
        "locale": "en",
        "headings": {
            "summary": "Summary",
            "protocol": "Protocol",
            "corpus": "Corpus",
            "observations": "Observations",
            "claims": "Claims",
            "analysis": "Analysis"
        },
        "labels": {
            "statement": "Statement",
            "kind": "Kind",
            "basis": "Basis",
            "interpretation_state": "Interpretation state",
            "content_hash": "Content hash"
        }
    })
}

/// Resolve a named template from a pinned profile version's `definition.templates` map.
fn resolve_template(definition: &Value, name: &str) -> Option<Value> {
    definition
        .get("templates")
        .and_then(|templates| templates.get(name))
        .filter(|template| template.is_object())
        .cloned()
}

/// Resolve the template selection for a project: the pinned profile version's named template,
/// else the built-in default. Returns `(profile_version_id, content_hash, template)`.
async fn resolve_template_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    template_name: &str,
) -> Result<(Option<Uuid>, String, Value), ResearchOutputStoreError> {
    let pin = profile_pin_get_tx(&mut *conn, tenant, project_id)
        .await
        .map_err(profile_error)?;
    if let Some(pin) = pin {
        let version = profile_version_get_tx(&mut *conn, tenant, pin.profile_version_id)
            .await
            .map_err(profile_error)?;
        if let Some(template) = resolve_template(&version.definition, template_name) {
            return Ok((Some(version.id), content_hash(&template), template));
        }
        if template_name != DEFAULT_TEMPLATE {
            return Err(ResearchOutputStoreError::Invalid(
                "the pinned profile declares no template of that name",
            ));
        }
        let template = built_in_template();
        return Ok((None, content_hash(&template), template));
    }
    if template_name != DEFAULT_TEMPLATE {
        return Err(ResearchOutputStoreError::Invalid(
            "a named template requires a pinned research profile",
        ));
    }
    let template = built_in_template();
    Ok((None, content_hash(&template), template))
}

/// The canonical producer-flow counts of one output snapshot (`R20-D`): the number of claims,
/// observations and analysis runs the snapshot pins.
pub fn canonical_counts(snapshot: &Value) -> Value {
    fn count(snapshot: &Value, key: &str) -> usize {
        snapshot
            .get(key)
            .and_then(Value::as_array)
            .map_or(0, Vec::len)
    }
    json!({
        "claims": count(snapshot, "claims"),
        "observations": count(snapshot, "observations"),
        "analysis_runs": count(snapshot, "analysis_runs"),
    })
}

/// The SHA-256 of the canonical counts object (`R20-D`), pinned in manifests and artifacts.
pub fn canonical_counts_hash(snapshot: &Value) -> String {
    content_hash(&canonical_counts(snapshot))
}

/// Sort, reject duplicates and return ids in canonical order.
fn canonical_ids(
    ids: Vec<Uuid>,
    what: &'static str,
) -> Result<Vec<Uuid>, ResearchOutputStoreError> {
    let mut sorted = ids;
    sorted.sort();
    if sorted.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err(ResearchOutputStoreError::Invalid(what));
    }
    if sorted.len() > 2000 {
        return Err(ResearchOutputStoreError::Invalid(
            "at most 2000 ids per snapshot list",
        ));
    }
    Ok(sorted)
}

#[derive(sqlx::FromRow)]
struct ClaimPinRow {
    id: Uuid,
    protocol_version_id: Option<Uuid>,
    state: String,
    content_hash: String,
}

#[derive(sqlx::FromRow)]
struct ObservationPinRow {
    id: Uuid,
    protocol_version_id: Option<Uuid>,
    state: String,
    content_hash: String,
}

#[derive(sqlx::FromRow)]
struct RunPinRow {
    id: Uuid,
    spec_id: Uuid,
    spec_hash: String,
    project_id: Uuid,
    protocol_version_id: Option<Uuid>,
    manifest_hash: String,
    result_hash: String,
}

/// Resolve the pinned claims of one protocol version and build their snapshot entries.
async fn pin_claims_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Uuid,
    claim_ids: Option<Vec<Uuid>>,
) -> Result<(Vec<Uuid>, Vec<Value>), ResearchOutputStoreError> {
    let rows: Vec<ClaimPinRow> = match claim_ids {
        Some(ids) => {
            let ids = canonical_ids(ids, "a claim id repeats")?;
            let mut rows = Vec::with_capacity(ids.len());
            for id in ids {
                let row: Option<ClaimPinRow> = sqlx::query_as(
                    "SELECT id, protocol_version_id, state, content_hash
                       FROM research_claim
                      WHERE tenant_id = $1 AND id = $2",
                )
                .bind(tenant.as_uuid())
                .bind(id)
                .fetch_optional(&mut *conn)
                .await?;
                let row = row.ok_or(ResearchOutputStoreError::NotFound("research claim"))?;
                if row.protocol_version_id != Some(protocol_version_id) {
                    return Err(ResearchOutputStoreError::Invalid(
                        "a claim is anchored to another protocol version",
                    ));
                }
                if row.state != "accepted" {
                    return Err(ResearchOutputStoreError::UnresolvedClaim {
                        claim_id: row.id,
                        state: row.state,
                    });
                }
                rows.push(row);
            }
            rows
        }
        None => {
            sqlx::query_as(
                "SELECT id, protocol_version_id, state, content_hash
               FROM research_claim
              WHERE tenant_id = $1 AND protocol_version_id = $2 AND state = 'accepted'
              ORDER BY id",
            )
            .bind(tenant.as_uuid())
            .bind(protocol_version_id)
            .fetch_all(&mut *conn)
            .await?
        }
    };
    let ids: Vec<Uuid> = rows.iter().map(|row| row.id).collect();
    let entries: Vec<Value> = rows
        .iter()
        .map(|row| json!({"id": row.id, "content_hash": row.content_hash}))
        .collect();
    Ok((ids, entries))
}

/// Resolve the pinned observations of one protocol version and build their snapshot entries.
async fn pin_observations_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Uuid,
    observation_ids: Option<Vec<Uuid>>,
) -> Result<(Vec<Uuid>, Vec<Value>), ResearchOutputStoreError> {
    let rows: Vec<ObservationPinRow> = match observation_ids {
        Some(ids) => {
            let ids = canonical_ids(ids, "an observation id repeats")?;
            let mut rows = Vec::with_capacity(ids.len());
            for id in ids {
                let row: Option<ObservationPinRow> = sqlx::query_as(
                    "SELECT id, protocol_version_id, state, content_hash
                       FROM research_observation
                      WHERE tenant_id = $1 AND id = $2",
                )
                .bind(tenant.as_uuid())
                .bind(id)
                .fetch_optional(&mut *conn)
                .await?;
                let row = row.ok_or(ResearchOutputStoreError::NotFound("research observation"))?;
                if row.protocol_version_id != Some(protocol_version_id) {
                    return Err(ResearchOutputStoreError::Invalid(
                        "an observation is anchored to another protocol version",
                    ));
                }
                if row.state != "accepted" {
                    return Err(ResearchOutputStoreError::UnresolvedObservation {
                        observation_id: row.id,
                        state: row.state,
                    });
                }
                rows.push(row);
            }
            rows
        }
        None => {
            sqlx::query_as(
                "SELECT id, protocol_version_id, state, content_hash
               FROM research_observation
              WHERE tenant_id = $1 AND protocol_version_id = $2 AND state = 'accepted'
              ORDER BY id",
            )
            .bind(tenant.as_uuid())
            .bind(protocol_version_id)
            .fetch_all(&mut *conn)
            .await?
        }
    };
    let ids: Vec<Uuid> = rows.iter().map(|row| row.id).collect();
    let entries: Vec<Value> = rows
        .iter()
        .map(|row| json!({"id": row.id, "content_hash": row.content_hash}))
        .collect();
    Ok((ids, entries))
}

/// Resolve the pinned analysis runs of one project and protocol version.
async fn pin_runs_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    protocol_version_id: Uuid,
    analysis_run_ids: Option<Vec<Uuid>>,
) -> Result<(Vec<Uuid>, Vec<Value>), ResearchOutputStoreError> {
    let select = "SELECT r.id, r.spec_id, s.canonical_hash AS spec_hash, s.project_id, \
                         s.protocol_version_id, r.manifest_hash, r.result_hash \
                    FROM research_analysis_run r \
                    JOIN research_analysis_spec s \
                      ON s.tenant_id = r.tenant_id AND s.id = r.spec_id";
    let rows: Vec<RunPinRow> = match analysis_run_ids {
        Some(ids) => {
            let ids = canonical_ids(ids, "an analysis run id repeats")?;
            let mut rows = Vec::with_capacity(ids.len());
            for id in ids {
                let sql = format!("{select} WHERE r.tenant_id = $1 AND r.id = $2");
                let row: Option<RunPinRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
                    .bind(tenant.as_uuid())
                    .bind(id)
                    .fetch_optional(&mut *conn)
                    .await?;
                let row = row.ok_or(ResearchOutputStoreError::NotFound("research analysis run"))?;
                if row.project_id != project_id
                    || row.protocol_version_id != Some(protocol_version_id)
                {
                    return Err(ResearchOutputStoreError::Invalid(
                        "an analysis run belongs to another project or protocol version",
                    ));
                }
                rows.push(row);
            }
            rows
        }
        None => {
            let sql = format!(
                "{select} WHERE r.tenant_id = $1 AND s.project_id = $2 \
                             AND s.protocol_version_id = $3 ORDER BY r.id"
            );
            sqlx::query_as(sqlx::AssertSqlSafe(sql))
                .bind(tenant.as_uuid())
                .bind(project_id)
                .bind(protocol_version_id)
                .fetch_all(&mut *conn)
                .await?
        }
    };
    let ids: Vec<Uuid> = rows.iter().map(|row| row.id).collect();
    let entries: Vec<Value> = rows
        .iter()
        .map(|row| {
            json!({
                "id": row.id,
                "spec_id": row.spec_id,
                "spec_hash": row.spec_hash,
                "manifest_hash": row.manifest_hash,
                "result_hash": row.result_hash,
            })
        })
        .collect();
    Ok((ids, entries))
}

/// Prepare an output snapshot, or resolve to the existing row of the same snapshot hash.
/// Returns the row and whether this call created it.
pub async fn prepare_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewResearchOutput,
) -> Result<(ResearchOutputRow, bool), ResearchOutputStoreError> {
    if !["user", "agent", "service"].contains(&input.created_by_kind.as_str()) {
        return Err(ResearchOutputStoreError::Invalid(
            "created_by_kind is user, agent or service",
        ));
    }
    let version = protocol_version_get_tx(&mut *conn, tenant, input.protocol_version_id)
        .await
        .map_err(protocol_error)?;
    if version.status != "locked" {
        return Err(ResearchOutputStoreError::Invalid(
            "the protocol version must be locked before an output can be prepared",
        ));
    }
    let protocol = protocol_get_tx(&mut *conn, tenant, version.protocol_id)
        .await
        .map_err(protocol_error)?;
    let project_id = protocol
        .project_id
        .ok_or(ResearchOutputStoreError::Invalid(
            "the protocol is not anchored to a project",
        ))?;
    let corpus_content_hash = match input.corpus_version_id {
        Some(corpus_version_id) => {
            let corpus_version = corpus_version_get_tx(&mut *conn, tenant, corpus_version_id)
                .await
                .map_err(corpus_error)?;
            if corpus_version.status != "sealed" {
                return Err(ResearchOutputStoreError::Invalid(
                    "the corpus version must be sealed",
                ));
            }
            let Some(content_hash) = corpus_version.content_hash.clone() else {
                return Err(ResearchOutputStoreError::Invalid(
                    "the sealed corpus version carries no content hash",
                ));
            };
            let corpus = corpus_get_tx(&mut *conn, tenant, corpus_version.corpus_id)
                .await
                .map_err(corpus_error)?;
            if corpus.project_id != Some(project_id) {
                return Err(ResearchOutputStoreError::Invalid(
                    "the corpus version belongs to another project",
                ));
            }
            Some(content_hash)
        }
        None => None,
    };
    let (claim_ids, claim_entries) =
        pin_claims_tx(&mut *conn, tenant, version.id, input.claim_ids.clone()).await?;
    let (observation_ids, observation_entries) = pin_observations_tx(
        &mut *conn,
        tenant,
        version.id,
        input.observation_ids.clone(),
    )
    .await?;
    let (analysis_run_ids, run_entries) = pin_runs_tx(
        &mut *conn,
        tenant,
        project_id,
        version.id,
        input.analysis_run_ids.clone(),
    )
    .await?;
    let template_name = input
        .template_name
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or(DEFAULT_TEMPLATE)
        .to_owned();
    if template_name.len() > 64 {
        return Err(ResearchOutputStoreError::Invalid(
            "template_name is at most 64 characters",
        ));
    }
    let (template_profile_version_id, template_content_hash, template_value) =
        resolve_template_tx(&mut *conn, tenant, project_id, &template_name).await?;
    let snapshot = json!({
        "schema": SNAPSHOT_SCHEMA,
        "project_id": project_id,
        "protocol_version_id": version.id,
        "protocol_content_hash": version.content_hash,
        "corpus_version_id": input.corpus_version_id,
        "corpus_content_hash": corpus_content_hash,
        "claims": claim_entries,
        "observations": observation_entries,
        "analysis_runs": run_entries,
        "template": {
            "name": template_name,
            "profile_version_id": template_profile_version_id,
            "content_hash": template_content_hash,
            "definition": template_value,
        },
    });
    let snapshot_hash = content_hash(&snapshot);
    let id = Uuid::now_v7();
    let sql = format!(
        "INSERT INTO research_output
             (id, tenant_id, project_id, protocol_version_id, corpus_version_id, claim_ids,
              observation_ids, analysis_run_ids, snapshot, snapshot_hash, template_name,
              template_profile_version_id, template_content_hash, created_by,
              created_by_kind)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
         ON CONFLICT (tenant_id, project_id, snapshot_hash) DO NOTHING
         RETURNING {OUTPUT_COLUMNS}"
    );
    let inserted: Option<ResearchOutputRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(version.id)
        .bind(input.corpus_version_id)
        .bind(&claim_ids)
        .bind(&observation_ids)
        .bind(&analysis_run_ids)
        .bind(&snapshot)
        .bind(&snapshot_hash)
        .bind(&template_name)
        .bind(template_profile_version_id)
        .bind(&template_content_hash)
        .bind(input.created_by)
        .bind(&input.created_by_kind)
        .fetch_optional(&mut *conn)
        .await?;
    if let Some(row) = inserted {
        return Ok((row, true));
    }
    let select = format!(
        "SELECT {OUTPUT_COLUMNS} FROM research_output
          WHERE tenant_id = $1 AND project_id = $2 AND snapshot_hash = $3"
    );
    let existing: Option<ResearchOutputRow> = sqlx::query_as(sqlx::AssertSqlSafe(select))
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(&snapshot_hash)
        .fetch_optional(&mut *conn)
        .await?;
    existing
        .map(|row| (row, false))
        .ok_or(ResearchOutputStoreError::NotFound("research output"))
}

/// Read one output of this tenant.
pub async fn output_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    output_id: Uuid,
) -> Result<Option<ResearchOutputRow>, ResearchOutputStoreError> {
    let sql =
        format!("SELECT {OUTPUT_COLUMNS} FROM research_output WHERE tenant_id = $1 AND id = $2");
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(output_id)
        .fetch_optional(&mut *conn)
        .await?)
}

/// List outputs of this tenant, newest first, optionally by project and/or status.
pub async fn output_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Option<Uuid>,
    status: Option<&str>,
    limit: i64,
) -> Result<Vec<ResearchOutputRow>, ResearchOutputStoreError> {
    let limit = limit.clamp(1, 200);
    let sql = format!(
        "SELECT {OUTPUT_COLUMNS} FROM research_output
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR project_id = $2)
            AND ($3::text IS NULL OR status = $3)
          ORDER BY created_at DESC, id DESC
          LIMIT $4"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(status)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?)
}

/// Re-check a prepared output's snapshot against the live rows before compiling (R6.1).
///
/// Every snapshotted claim and observation must still be `accepted` with the pinned content
/// hash; the protocol version, corpus version and analysis runs must still hash as pinned.
/// Returns the row; a row that is already compiled or published is returned unchanged.
pub async fn compile_check_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    output_id: Uuid,
) -> Result<ResearchOutputRow, ResearchOutputStoreError> {
    let row = output_get_tx(&mut *conn, tenant, output_id)
        .await?
        .ok_or(ResearchOutputStoreError::NotFound("research output"))?;
    if row.status != "prepared" {
        return Ok(row);
    }
    let snapshot = &row.snapshot;
    for entry in snapshot
        .get("claims")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
    {
        let Some(claim_id) = entry
            .get("id")
            .and_then(Value::as_str)
            .and_then(|text| Uuid::parse_str(text).ok())
        else {
            return Err(ResearchOutputStoreError::Invalid(
                "the snapshot names an unparseable claim id",
            ));
        };
        let pinned = entry
            .get("content_hash")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let live: Option<(String, String)> = sqlx::query_as(
            "SELECT state, content_hash FROM research_claim
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(claim_id)
        .fetch_optional(&mut *conn)
        .await?;
        match live {
            None => {
                return Err(ResearchOutputStoreError::UnresolvedClaim {
                    claim_id,
                    state: "missing".to_owned(),
                });
            }
            Some((state, _)) if state != "accepted" => {
                return Err(ResearchOutputStoreError::UnresolvedClaim { claim_id, state });
            }
            Some((_, hash)) if hash != pinned => {
                return Err(ResearchOutputStoreError::UnresolvedClaim {
                    claim_id,
                    state: "changed".to_owned(),
                });
            }
            Some(_) => {}
        }
    }
    for entry in snapshot
        .get("observations")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
    {
        let Some(observation_id) = entry
            .get("id")
            .and_then(Value::as_str)
            .and_then(|text| Uuid::parse_str(text).ok())
        else {
            return Err(ResearchOutputStoreError::Invalid(
                "the snapshot names an unparseable observation id",
            ));
        };
        let pinned = entry
            .get("content_hash")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let live: Option<(String, String)> = sqlx::query_as(
            "SELECT state, content_hash FROM research_observation
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(observation_id)
        .fetch_optional(&mut *conn)
        .await?;
        match live {
            None => {
                return Err(ResearchOutputStoreError::UnresolvedObservation {
                    observation_id,
                    state: "missing".to_owned(),
                });
            }
            Some((state, _)) if state != "accepted" => {
                return Err(ResearchOutputStoreError::UnresolvedObservation {
                    observation_id,
                    state,
                });
            }
            Some((_, hash)) if hash != pinned => {
                return Err(ResearchOutputStoreError::UnresolvedObservation {
                    observation_id,
                    state: "changed".to_owned(),
                });
            }
            Some(_) => {}
        }
    }
    for entry in snapshot
        .get("analysis_runs")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
    {
        let Some(run_id) = entry
            .get("id")
            .and_then(Value::as_str)
            .and_then(|text| Uuid::parse_str(text).ok())
        else {
            return Err(ResearchOutputStoreError::Invalid(
                "the snapshot names an unparseable analysis run id",
            ));
        };
        let pinned_manifest = entry
            .get("manifest_hash")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let pinned_result = entry
            .get("result_hash")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let live: Option<(String, String, Uuid)> = sqlx::query_as(
            "SELECT manifest_hash, result_hash, result_document_id FROM research_analysis_run
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(run_id)
        .fetch_optional(&mut *conn)
        .await?;
        match live {
            Some((manifest_hash, result_hash, result_document_id))
                if manifest_hash == pinned_manifest && result_hash == pinned_result =>
            {
                // The producer's result bytes are the source of the artifact's numbers: the
                // stored result document must still exist, carry a body and hash to the run's
                // pinned `result_hash` before the output may compile.
                let body: Option<Option<String>> = sqlx::query_scalar(
                    "SELECT body FROM document WHERE tenant_id = $1 AND id = $2",
                )
                .bind(tenant.as_uuid())
                .bind(result_document_id)
                .fetch_optional(&mut *conn)
                .await?;
                let Some(Some(body)) = body else {
                    return Err(ResearchOutputStoreError::Invalid(
                        "an analysis run result document is missing its body",
                    ));
                };
                if crate::record::record_page::sha256_hex(body.as_bytes()) != result_hash {
                    return Err(ResearchOutputStoreError::Invalid(
                        "an analysis run result document does not match its result_hash",
                    ));
                }
                // R20-C (S3): an exploratory run, or a run whose diagnostic decision is not
                // accepted, cannot be compiled into a publication output.
                let publishability =
                    crate::research_analysis::run_publishability_tx(&mut *conn, tenant, run_id)
                        .await
                        .map_err(run_check_error)?;
                if let Some(detail) = publishability_refusal(publishability.refusal) {
                    return Err(ResearchOutputStoreError::Invalid(detail));
                }
            }
            _ => {
                return Err(ResearchOutputStoreError::Invalid(
                    "an analysis run no longer matches the snapshot",
                ));
            }
        }
    }
    let protocol_version = protocol_version_get_tx(&mut *conn, tenant, row.protocol_version_id)
        .await
        .map_err(protocol_error)?;
    if protocol_version.status != "locked" {
        return Err(ResearchOutputStoreError::Invalid(
            "the protocol version must be locked before an output can be compiled",
        ));
    }
    if snapshot
        .get("protocol_content_hash")
        .and_then(Value::as_str)
        != Some(protocol_version.content_hash.as_str())
    {
        return Err(ResearchOutputStoreError::Invalid(
            "the protocol version changed since the snapshot was prepared",
        ));
    }
    if let Some(corpus_version_id) = row.corpus_version_id {
        let corpus_version = corpus_version_get_tx(&mut *conn, tenant, corpus_version_id)
            .await
            .map_err(corpus_error)?;
        if snapshot.get("corpus_content_hash").and_then(Value::as_str)
            != corpus_version.content_hash.as_deref()
        {
            return Err(ResearchOutputStoreError::Invalid(
                "the corpus version changed since the snapshot was prepared",
            ));
        }
    }
    Ok(row)
}

/// The template object recorded in an output's snapshot (re-checked against its pinned hash).
pub async fn template_for_output_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    row: &ResearchOutputRow,
) -> Result<Value, ResearchOutputStoreError> {
    let template = row
        .snapshot
        .get("template")
        .and_then(|entry| entry.get("definition"))
        .cloned()
        .unwrap_or_else(built_in_template);
    let expected = row.template_content_hash.clone().unwrap_or_default();
    if content_hash(&template) != expected {
        return Err(ResearchOutputStoreError::Invalid(
            "the template does not match its pinned content hash",
        ));
    }
    if let Some(version_id) = row.template_profile_version_id {
        // The pinned profile version is immutable; re-read it so a deleted/changed row is a
        // refusal, not a silent fallback.
        let version = profile_version_get_tx(&mut *conn, tenant, version_id)
            .await
            .map_err(profile_error)?;
        let live = resolve_template(&version.definition, &row.template_name)
            .unwrap_or_else(built_in_template);
        if content_hash(&live) != expected {
            return Err(ResearchOutputStoreError::Invalid(
                "the pinned profile template no longer matches its content hash",
            ));
        }
    }
    Ok(template)
}

#[derive(sqlx::FromRow)]
struct ObservationArtifactRow {
    id: Uuid,
    evidence_id: Uuid,
    subject: String,
    field: String,
    value: Value,
    content_hash: String,
    accepted_by: Option<Uuid>,
    accepted_at: Option<DateTime<Utc>>,
}

#[derive(sqlx::FromRow)]
struct ClaimArtifactRow {
    id: Uuid,
    kind: String,
    statement: String,
    assertion_basis: String,
    basis_text: String,
    interpretation_state: Option<String>,
    content_hash: String,
    accepted_by: Option<Uuid>,
    accepted_at: Option<DateTime<Utc>>,
    meta: Value,
}

#[derive(sqlx::FromRow)]
struct ClaimEvidenceArtifactRow {
    evidence_id: Uuid,
    relation: String,
    note: String,
}

#[derive(sqlx::FromRow)]
struct RunArtifactRow {
    id: Uuid,
    spec_id: Uuid,
    method: String,
    estimand: String,
    parameters: Value,
    tolerance: Value,
    spec_hash: String,
    executor_kind: String,
    engine: String,
    engine_version: String,
    seed: Option<i64>,
    result_document_id: Uuid,
    result_hash: String,
    manifest_hash: String,
}

/// Build the canonical JSON artifact for one prepared output. Deterministic: no output id,
/// timestamps or actor; every value is copied from the immutable pinned rows (the analysis
/// result bodies are the producer's stored numbers, never recomputed).
pub async fn build_artifact_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    row: &ResearchOutputRow,
) -> Result<Value, ResearchOutputStoreError> {
    let protocol_version = protocol_version_get_tx(&mut *conn, tenant, row.protocol_version_id)
        .await
        .map_err(protocol_error)?;
    let corpus = match row.corpus_version_id {
        Some(corpus_version_id) => {
            let version = corpus_version_get_tx(&mut *conn, tenant, corpus_version_id)
                .await
                .map_err(corpus_error)?;
            Some(json!({
                "version_id": version.id,
                "version_no": version.version_no,
                "content_hash": version.content_hash,
                "member_hashes": version.member_hashes,
            }))
        }
        None => None,
    };
    let mut observations = Vec::with_capacity(row.observation_ids.len());
    for id in &row.observation_ids {
        let sql = "SELECT id, evidence_id, subject, field, value, content_hash, accepted_by, \
                          accepted_at FROM research_observation \
                    WHERE tenant_id = $1 AND id = $2";
        let observation: Option<ObservationArtifactRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
            .bind(tenant.as_uuid())
            .bind(id)
            .fetch_optional(&mut *conn)
            .await?;
        let observation =
            observation.ok_or(ResearchOutputStoreError::NotFound("research observation"))?;
        observations.push(json!({
            "id": observation.id,
            "evidence_id": observation.evidence_id,
            "subject": observation.subject,
            "field": observation.field,
            "value": observation.value,
            "content_hash": observation.content_hash,
            "accepted_by": observation.accepted_by,
            "accepted_at": observation.accepted_at,
        }));
    }
    let mut claims = Vec::with_capacity(row.claim_ids.len());
    for id in &row.claim_ids {
        let sql = "SELECT id, kind, statement, assertion_basis, basis_text, \
                          interpretation_state, content_hash, accepted_by, accepted_at, meta \
                     FROM research_claim WHERE tenant_id = $1 AND id = $2";
        let claim: Option<ClaimArtifactRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
            .bind(tenant.as_uuid())
            .bind(id)
            .fetch_optional(&mut *conn)
            .await?;
        let claim = claim.ok_or(ResearchOutputStoreError::NotFound("research claim"))?;
        let links: Vec<ClaimEvidenceArtifactRow> = sqlx::query_as(
            "SELECT evidence_id, relation, note FROM research_claim_evidence
              WHERE tenant_id = $1 AND claim_id = $2
              ORDER BY evidence_id, relation, id",
        )
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_all(&mut *conn)
        .await?;
        let links: Vec<Value> = links
            .iter()
            .map(|link| {
                json!({
                    "evidence_id": link.evidence_id,
                    "relation": link.relation,
                    "note": link.note,
                })
            })
            .collect();
        // The bilingual review fields recorded on the claim's meta are rendered as top-level
        // claim fields (`null` when the claim carries none).
        let language = claim
            .meta
            .get("language")
            .and_then(Value::as_str)
            .map(str::to_owned);
        let translation_status = claim
            .meta
            .get("translation_status")
            .and_then(Value::as_str)
            .map(str::to_owned);
        claims.push(json!({
            "id": claim.id,
            "kind": claim.kind,
            "statement": claim.statement,
            "assertion_basis": claim.assertion_basis,
            "basis_text": claim.basis_text,
            "interpretation_state": claim.interpretation_state,
            "content_hash": claim.content_hash,
            "accepted_by": claim.accepted_by,
            "accepted_at": claim.accepted_at,
            "language": language,
            "translation_status": translation_status,
            "evidence": links,
        }));
    }
    let mut runs = Vec::with_capacity(row.analysis_run_ids.len());
    for id in &row.analysis_run_ids {
        let sql = "SELECT r.id, r.spec_id, s.method, s.estimand, s.parameters, s.tolerance, \
                          s.canonical_hash AS spec_hash, r.executor_kind, r.engine, \
                          r.engine_version, r.seed, r.result_document_id, r.result_hash, \
                          r.manifest_hash \
                     FROM research_analysis_run r \
                     JOIN research_analysis_spec s \
                       ON s.tenant_id = r.tenant_id AND s.id = r.spec_id \
                    WHERE r.tenant_id = $1 AND r.id = $2";
        let run: Option<RunArtifactRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
            .bind(tenant.as_uuid())
            .bind(id)
            .fetch_optional(&mut *conn)
            .await?;
        let run = run.ok_or(ResearchOutputStoreError::NotFound("research analysis run"))?;
        let body: Option<Option<String>> =
            sqlx::query_scalar("SELECT body FROM document WHERE tenant_id = $1 AND id = $2")
                .bind(tenant.as_uuid())
                .bind(run.result_document_id)
                .fetch_optional(&mut *conn)
                .await?;
        let body = body.flatten().ok_or(ResearchOutputStoreError::Invalid(
            "an analysis run result document is missing its body",
        ))?;
        if crate::record::record_page::sha256_hex(body.as_bytes()) != run.result_hash {
            return Err(ResearchOutputStoreError::Invalid(
                "an analysis run result document does not match its result_hash",
            ));
        }
        let result: Value = serde_json::from_str::<Value>(&body).unwrap_or(Value::String(body));
        runs.push(json!({
            "id": run.id,
            "spec_id": run.spec_id,
            "method": run.method,
            "estimand": run.estimand,
            "parameters": run.parameters,
            "tolerance": run.tolerance,
            "spec_hash": run.spec_hash,
            "executor_kind": run.executor_kind,
            "engine": run.engine,
            "engine_version": run.engine_version,
            "seed": run.seed,
            "result_document_id": run.result_document_id,
            "result_hash": run.result_hash,
            "manifest_hash": run.manifest_hash,
            "result": result,
        }));
    }
    Ok(json!({
        "schema": ARTIFACT_SCHEMA,
        "hash_profile": crate::research_hash_profile::pin(),
        "snapshot": row.snapshot,
        "snapshot_hash": row.snapshot_hash,
        "template": {
            "name": row.template_name,
            "profile_version_id": row.template_profile_version_id,
            "content_hash": row.template_content_hash,
        },
        "protocol": {
            "version_id": protocol_version.id,
            "version_no": protocol_version.version_no,
            "content_hash": protocol_version.content_hash,
            "definition": protocol_version.definition,
        },
        "corpus": corpus,
        "observations": observations,
        "claims": claims,
        "analysis_runs": runs,
        "counts": canonical_counts(&row.snapshot),
        "canonical_counts_hash": canonical_counts_hash(&row.snapshot),
    }))
}

/// The canonical JSON rendering of the artifact.
pub fn render_json(artifact: &Value) -> String {
    serde_json::to_string_pretty(artifact).unwrap_or_else(|_| "{}".to_owned())
}

/// HTML-escape a text value.
fn html_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
    out
}

/// One template text: the canonical `headings` / `labels` map first, then the legacy
/// `sections` object form (a map of section/label overrides); an absent or empty text falls
/// back to the caller's default. A `sections` **array** (as the seeded v1 profiles declare)
/// lists the template's editorial sections and carries no renderer text, so it falls back.
fn template_text(template: &Value, section: &str, key: &str, fallback: &str) -> String {
    template
        .get(section)
        .and_then(|map| map.get(key))
        .and_then(Value::as_str)
        .or_else(|| {
            template
                .get("sections")
                .and_then(|map| map.get(key))
                .and_then(Value::as_str)
        })
        .filter(|text| !text.trim().is_empty())
        .unwrap_or(fallback)
        .to_owned()
}

/// The template's locale: the canonical `locale`, else the legacy `language`, else `en`.
pub(crate) fn template_locale(template: &Value) -> &str {
    template
        .get("locale")
        .and_then(Value::as_str)
        .filter(|text| !text.trim().is_empty())
        .or_else(|| {
            template
                .get("language")
                .and_then(Value::as_str)
                .filter(|text| !text.trim().is_empty())
        })
        .unwrap_or("en")
}

fn html_heading(template: &Value, key: &str, fallback: &str) -> String {
    html_escape(&template_text(template, "headings", key, fallback))
}

fn html_label(template: &Value, key: &str, fallback: &str) -> String {
    html_escape(&template_text(template, "labels", key, fallback))
}

fn json_pre(value: &Value) -> String {
    let text = serde_json::to_string_pretty(value).unwrap_or_else(|_| "{}".to_owned());
    format!("<pre>{}</pre>", html_escape(&text))
}

/// The canonical content block a declared template section names. The canonical keys and the
/// Polish HTA section keys map onto the report's blocks; an unknown section renders a heading in
/// its declared place with no body.
fn section_content_kind(section: &str) -> Option<&'static str> {
    match section {
        "summary" | "streszczenie" | "abstract" => Some("summary"),
        "protocol" | "metodyka" | "method" | "methods" | "methodology" | "introduction" => {
            Some("protocol")
        }
        "corpus" | "related_work" => Some("corpus"),
        "observations" | "wyniki" | "results" | "evaluation" => Some("observations"),
        "claims" | "dyskusja" | "discussion" | "findings" | "interpretations" | "mappings"
        | "limitations" => Some("claims"),
        "analysis" | "rekomendacje" | "recommendations" | "conclusion" => Some("analysis"),
        "sources" | "zrodla" => Some("sources"),
        _ => None,
    }
}

/// The built-in English heading of a canonical content block.
fn default_heading(kind: &str) -> &'static str {
    match kind {
        "summary" => "Summary",
        "protocol" => "Protocol",
        "corpus" => "Corpus",
        "observations" => "Observations",
        "claims" => "Claims",
        "analysis" => "Analysis",
        "sources" => "Sources",
        _ => "Section",
    }
}

/// The sections a template declares, in order (`sections` as an array of keys). Empty when the
/// template declares none, in which case the canonical section order renders.
fn declared_sections(template: &Value) -> Vec<String> {
    template
        .get("sections")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::trim)
                .filter(|section| !section.is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

/// The heading text of one declared section: a heading named for the section key first, then the
/// canonical block's heading/label override, else the built-in English heading (or the section
/// key spelling when unknown).
fn section_heading(template: &Value, section: &str, kind: Option<&str>) -> String {
    if let Some(text) = template
        .get("headings")
        .and_then(|map| map.get(section))
        .and_then(Value::as_str)
        .filter(|text| !text.trim().is_empty())
    {
        return html_escape(text);
    }
    match kind {
        Some(kind) => html_heading(template, kind, default_heading(kind)),
        None => {
            let fallback = section.replace('_', " ");
            html_escape(&template_text(template, "headings", section, &fallback))
        }
    }
}

struct RenderArtifact<'a> {
    template: &'a Value,
    artifact: &'a Value,
    snapshot_hash: &'a str,
    protocol_content_hash: &'a str,
    claims: &'a [Value],
    observations: &'a [Value],
    runs: &'a [Value],
}

impl RenderArtifact<'_> {
    fn summary_body(&self) -> String {
        format!(
            "<p>snapshot: <code>{}</code></p>\n<p>protocol: <code>{}</code></p>\n\
             <p>claims: {}</p>\n<p>observations: {}</p>\n<p>analysis runs: {}</p>\n",
            html_escape(self.snapshot_hash),
            html_escape(self.protocol_content_hash),
            self.claims.len(),
            self.observations.len(),
            self.runs.len()
        )
    }

    fn protocol_body(&self) -> String {
        format!(
            "{}\n",
            json_pre(self.artifact.get("protocol").unwrap_or(&Value::Null))
        )
    }

    fn corpus_body(&self) -> Option<String> {
        self.artifact
            .get("corpus")
            .filter(|value| !value.is_null())
            .map(|corpus| format!("{}\n", json_pre(corpus)))
    }

    fn observations_body(&self) -> String {
        let mut body = String::from("<ul>\n");
        for observation in self.observations {
            body.push_str(&format!(
                "<li><strong>{}</strong> / {} — <code>{}</code></li>\n",
                html_escape(
                    observation
                        .get("subject")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                ),
                html_escape(
                    observation
                        .get("field")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                ),
                html_escape(
                    observation
                        .get("content_hash")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                )
            ));
        }
        body.push_str("</ul>\n");
        body
    }

    fn claims_body(&self) -> String {
        let template = self.template;
        let label_statement = html_label(template, "statement", "Statement");
        let label_kind = html_label(template, "kind", "Kind");
        let label_basis = html_label(template, "basis", "Basis");
        let label_state = html_label(template, "interpretation_state", "Interpretation state");
        let label_hash = html_label(template, "content_hash", "Content hash");
        let mut body = String::new();
        for claim in self.claims {
            body.push_str(&format!(
                "<article class=\"claim\">\n<p><em>{label_kind}:</em> {}</p>\n\
                 <p><em>{label_statement}:</em> {}</p>\n<p><em>{label_basis}:</em> {}</p>\n\
                 <p><em>{label_state}:</em> {}</p>\n<p><em>{label_hash}:</em> <code>{}</code></p>\n\
                 </article>\n",
                html_escape(claim.get("kind").and_then(Value::as_str).unwrap_or("")),
                html_escape(claim.get("statement").and_then(Value::as_str).unwrap_or("")),
                html_escape(
                    claim
                        .get("assertion_basis")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                ),
                html_escape(
                    claim
                        .get("interpretation_state")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                ),
                html_escape(
                    claim
                        .get("content_hash")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                )
            ));
        }
        body
    }

    fn analysis_body(&self) -> String {
        let mut body = String::new();
        for run in self.runs {
            body.push_str(&format!(
                "<article class=\"analysis-run\">\n<p><em>method:</em> {}</p>\n\
                 <p><em>result hash:</em> <code>{}</code></p>\n{}\n</article>\n",
                html_escape(run.get("method").and_then(Value::as_str).unwrap_or("")),
                html_escape(run.get("result_hash").and_then(Value::as_str).unwrap_or("")),
                json_pre(run.get("result").unwrap_or(&Value::Null))
            ));
        }
        body
    }

    fn sources_body(&self) -> String {
        let template = self.template;
        let label_claim = html_label(template, "claim", "claim");
        let label_observation = html_label(template, "observation", "observation");
        let mut body = String::from("<ul>\n");
        for claim in self.claims {
            let id = html_escape(claim.get("id").and_then(Value::as_str).unwrap_or(""));
            let evidence: Vec<String> = claim
                .get("evidence")
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|item| item.get("evidence_id").and_then(Value::as_str))
                        .map(html_escape)
                        .collect()
                })
                .unwrap_or_default();
            body.push_str(&format!(
                "<li><strong>{label_claim}</strong> <code>{id}</code>: {}</li>\n",
                evidence.join(", ")
            ));
        }
        for observation in self.observations {
            let id = html_escape(observation.get("id").and_then(Value::as_str).unwrap_or(""));
            let evidence_id = html_escape(
                observation
                    .get("evidence_id")
                    .and_then(Value::as_str)
                    .unwrap_or(""),
            );
            body.push_str(&format!(
                "<li><strong>{label_observation}</strong> <code>{id}</code>: <code>{evidence_id}</code></li>\n"
            ));
        }
        body.push_str("</ul>\n");
        body
    }

    fn body(&self, kind: &str) -> Option<String> {
        match kind {
            "summary" => Some(self.summary_body()),
            "protocol" => Some(self.protocol_body()),
            "corpus" => self.corpus_body(),
            "observations" => Some(self.observations_body()),
            "claims" => Some(self.claims_body()),
            "analysis" => Some(self.analysis_body()),
            "sources" => Some(self.sources_body()),
            _ => None,
        }
    }
}

/// Render the canonical sections in the fixed order (no declared `sections` array).
fn push_canonical_sections(html: &mut String, ctx: &RenderArtifact<'_>) {
    let template = ctx.template;
    html.push_str(&format!(
        "<section id=\"summary\">\n<h2>{}</h2>\n{}</section>\n",
        html_heading(template, "summary", "Summary"),
        ctx.summary_body()
    ));
    html.push_str(&format!(
        "<section id=\"protocol\">\n<h2>{}</h2>\n{}</section>\n",
        html_heading(template, "protocol", "Protocol"),
        ctx.protocol_body()
    ));
    if let Some(body) = ctx.corpus_body() {
        html.push_str(&format!(
            "<section id=\"corpus\">\n<h2>{}</h2>\n{}</section>\n",
            html_heading(template, "corpus", "Corpus"),
            body
        ));
    }
    html.push_str(&format!(
        "<section id=\"observations\">\n<h2>{}</h2>\n{}</section>\n",
        html_heading(template, "observations", "Observations"),
        ctx.observations_body()
    ));
    html.push_str(&format!(
        "<section id=\"claims\">\n<h2>{}</h2>\n{}</section>\n",
        html_heading(template, "claims", "Claims"),
        ctx.claims_body()
    ));
    html.push_str(&format!(
        "<section id=\"analysis\">\n<h2>{}</h2>\n{}</section>\n",
        html_heading(template, "analysis", "Analysis"),
        ctx.analysis_body()
    ));
}

/// Render the artifact as a self-contained HTML report under the template. Deterministic: no
/// timestamps, no output id, no random values. A template that declares a `sections` array
/// renders each declared section in that order with its heading; a template without one renders
/// the canonical sections in the fixed order.
pub fn render_html(artifact: &Value, template: &Value) -> String {
    let title = html_escape(
        template
            .get("title")
            .and_then(Value::as_str)
            .filter(|text| !text.trim().is_empty())
            .unwrap_or("Research report"),
    );
    let locale = html_escape(template_locale(template));
    let snapshot_hash = artifact
        .get("snapshot_hash")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let claims = artifact
        .get("claims")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let observations = artifact
        .get("observations")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let runs = artifact
        .get("analysis_runs")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let protocol_content_hash = artifact
        .get("protocol")
        .and_then(|protocol| protocol.get("content_hash"))
        .and_then(Value::as_str)
        .unwrap_or_default();
    let ctx = RenderArtifact {
        template,
        artifact,
        snapshot_hash,
        protocol_content_hash,
        claims: &claims,
        observations: &observations,
        runs: &runs,
    };
    let mut html = String::new();
    html.push_str("<!doctype html>\n<html lang=\"");
    html.push_str(&locale);
    html.push_str("\">\n<head>\n<meta charset=\"utf-8\">\n<title>");
    html.push_str(&title);
    html.push_str("</title>\n</head>\n<body>\n");
    html.push_str(&format!("<h1>{title}</h1>\n"));
    let sections = declared_sections(template);
    if sections.is_empty() {
        push_canonical_sections(&mut html, &ctx);
    } else {
        for section in &sections {
            let kind = section_content_kind(section);
            let heading = section_heading(template, section, kind);
            let body = kind.and_then(|kind| ctx.body(kind)).unwrap_or_default();
            html.push_str(&format!(
                "<section id=\"{}\">\n<h2>{heading}</h2>\n{body}</section>\n",
                html_escape(section)
            ));
        }
    }
    html.push_str("</body>\n</html>\n");
    html
}

/// One CSV field: quote when it contains a comma, quote or line break.
fn csv_field(text: &str) -> String {
    if text.contains([',', '"', '\n', '\r']) {
        let mut out = String::with_capacity(text.len() + 2);
        out.push('"');
        for ch in text.chars() {
            if ch == '"' {
                out.push('"');
            }
            out.push(ch);
        }
        out.push('"');
        out
    } else {
        text.to_owned()
    }
}

/// Render the artifact's claims as CSV under the template labels. Deterministic.
pub fn render_csv(artifact: &Value, template: &Value) -> String {
    let headers = [
        ("kind", template_text(template, "labels", "kind", "kind")),
        (
            "statement",
            template_text(template, "labels", "statement", "statement"),
        ),
        (
            "assertion_basis",
            template_text(template, "labels", "basis", "assertion_basis"),
        ),
        (
            "interpretation_state",
            template_text(
                template,
                "labels",
                "interpretation_state",
                "interpretation_state",
            ),
        ),
        (
            "content_hash",
            template_text(template, "labels", "content_hash", "content_hash"),
        ),
        (
            "language",
            template_text(template, "labels", "language", "language"),
        ),
        (
            "translation_status",
            template_text(
                template,
                "labels",
                "translation_status",
                "translation_status",
            ),
        ),
    ];
    let mut out = String::new();
    let header_line: Vec<String> = headers
        .iter()
        .map(|(key, label)| csv_field(&format!("{label} ({key})")))
        .collect();
    out.push_str(&header_line.join(","));
    out.push('\n');
    let claims = artifact
        .get("claims")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for claim in &claims {
        let fields: Vec<String> = [
            "kind",
            "statement",
            "assertion_basis",
            "interpretation_state",
            "content_hash",
            "language",
            "translation_status",
        ]
        .iter()
        .map(|key| csv_field(claim.get(*key).and_then(Value::as_str).unwrap_or("")))
        .collect();
        out.push_str(&fields.join(","));
        out.push('\n');
    }
    out
}

/// The approvals the output manifest records: the protocol lock and the acceptance gates of
/// the snapshotted claims and observations, sorted so the manifest is canonical.
pub async fn output_approvals_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    row: &ResearchOutputRow,
) -> Result<Vec<Value>, ResearchOutputStoreError> {
    let mut approvals: Vec<(String, String, Uuid, String)> = Vec::new();
    let target = format!("research_protocol_version/{}", row.protocol_version_id);
    let lock: Option<(Uuid, String)> = sqlx::query_as(
        "SELECT id, status FROM approval
          WHERE tenant_id = $1 AND gate = 'research.protocol.lock'
            AND meta->>'target' = $2
          ORDER BY created_at DESC, id DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(&target)
    .fetch_optional(&mut *conn)
    .await?;
    if let Some((approval_id, status)) = lock {
        approvals.push((
            target,
            "research.protocol.lock".to_owned(),
            approval_id,
            status,
        ));
    }
    for claim_id in &row.claim_ids {
        let approval: Option<(String, String, Uuid)> = sqlx::query_as(
            "SELECT a.gate, a.status, a.id
               FROM research_claim c
               JOIN approval a ON a.tenant_id = c.tenant_id AND a.id = c.approval_id
              WHERE c.tenant_id = $1 AND c.id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(claim_id)
        .fetch_optional(&mut *conn)
        .await?;
        if let Some((gate, status, approval_id)) = approval {
            approvals.push((
                format!("research_claim/{claim_id}"),
                gate,
                approval_id,
                status,
            ));
        }
    }
    for observation_id in &row.observation_ids {
        let approval: Option<(String, String, Uuid)> = sqlx::query_as(
            "SELECT a.gate, a.status, a.id
               FROM research_observation o
               JOIN approval a ON a.tenant_id = o.tenant_id AND a.id = o.approval_id
              WHERE o.tenant_id = $1 AND o.id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(observation_id)
        .fetch_optional(&mut *conn)
        .await?;
        if let Some((gate, status, approval_id)) = approval {
            approvals.push((
                format!("research_observation/{observation_id}"),
                gate,
                approval_id,
                status,
            ));
        }
    }
    approvals.sort_by(|a, b| (&a.0, &a.1, a.2).cmp(&(&b.0, &b.1, b.2)));
    approvals.dedup();
    Ok(approvals
        .into_iter()
        .map(|(target, gate, approval_id, status)| {
            json!({
                "gate": gate,
                "target": target,
                "approval_id": approval_id,
                "status": status,
            })
        })
        .collect())
}

/// The rights snapshots of every evidence row an output's snapshot references: the evidence
/// linked to its claims (`research_claim_evidence`), the evidence of its observations and the
/// `research_evidence` inputs of its analysis runs' specs. Ordered by evidence id, distinct.
pub async fn output_evidence_rights_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    row: &ResearchOutputRow,
) -> Result<Vec<(Uuid, Value)>, sqlx::Error> {
    let mut found: BTreeMap<Uuid, Value> = BTreeMap::new();
    if !row.claim_ids.is_empty() {
        let rows: Vec<(Uuid, Value)> = sqlx::query_as(
            "SELECT DISTINCT e.id, e.rights
               FROM research_claim_evidence ce
               JOIN research_evidence e
                 ON e.tenant_id = ce.tenant_id AND e.id = ce.evidence_id
              WHERE ce.tenant_id = $1 AND ce.claim_id = ANY($2)",
        )
        .bind(tenant.as_uuid())
        .bind(&row.claim_ids)
        .fetch_all(&mut *conn)
        .await?;
        for (id, rights) in rows {
            found.insert(id, rights);
        }
    }
    if !row.observation_ids.is_empty() {
        let rows: Vec<(Uuid, Value)> = sqlx::query_as(
            "SELECT o.evidence_id, e.rights
               FROM research_observation o
               JOIN research_evidence e
                 ON e.tenant_id = o.tenant_id AND e.id = o.evidence_id
              WHERE o.tenant_id = $1 AND o.id = ANY($2)",
        )
        .bind(tenant.as_uuid())
        .bind(&row.observation_ids)
        .fetch_all(&mut *conn)
        .await?;
        for (id, rights) in rows {
            found.insert(id, rights);
        }
    }
    if !row.analysis_run_ids.is_empty() {
        let specs: Vec<(Value,)> = sqlx::query_as(
            "SELECT s.inputs
               FROM research_analysis_run r
               JOIN research_analysis_spec s
                 ON s.tenant_id = r.tenant_id AND s.id = r.spec_id
              WHERE r.tenant_id = $1 AND r.id = ANY($2)",
        )
        .bind(tenant.as_uuid())
        .bind(&row.analysis_run_ids)
        .fetch_all(&mut *conn)
        .await?;
        // R20 adversarial audit fix: an analysis run can cite evidence through observation and
        // claim inputs as well as evidence inputs; every referenced evidence row is collected
        // so compile/export rights checks see the whole transitive set.
        let mut evidence_ids: Vec<Uuid> = Vec::new();
        let mut observation_ids: Vec<Uuid> = Vec::new();
        let mut claim_ids: Vec<Uuid> = Vec::new();
        for (inputs,) in specs {
            let Some(items) = inputs.as_array() else {
                continue;
            };
            for item in items {
                let Some(id) = item
                    .get("id")
                    .and_then(Value::as_str)
                    .and_then(|raw| Uuid::parse_str(raw).ok())
                else {
                    continue;
                };
                match item.get("kind").and_then(Value::as_str) {
                    Some("research_evidence") => evidence_ids.push(id),
                    Some("research_observation") => observation_ids.push(id),
                    Some("research_claim") => claim_ids.push(id),
                    _ => {}
                }
            }
        }
        if !observation_ids.is_empty() {
            let rows: Vec<(Uuid, Value)> = sqlx::query_as(
                "SELECT o.evidence_id, e.rights
                   FROM research_observation o
                   JOIN research_evidence e
                     ON e.tenant_id = o.tenant_id AND e.id = o.evidence_id
                  WHERE o.tenant_id = $1 AND o.id = ANY($2)",
            )
            .bind(tenant.as_uuid())
            .bind(&observation_ids)
            .fetch_all(&mut *conn)
            .await?;
            for (id, rights) in rows {
                found.insert(id, rights);
            }
        }
        if !claim_ids.is_empty() {
            let rows: Vec<(Uuid, Value)> = sqlx::query_as(
                "SELECT DISTINCT ce.evidence_id, e.rights
                   FROM research_claim_evidence ce
                   JOIN research_evidence e
                     ON e.tenant_id = ce.tenant_id AND e.id = ce.evidence_id
                  WHERE ce.tenant_id = $1 AND ce.claim_id = ANY($2)",
            )
            .bind(tenant.as_uuid())
            .bind(&claim_ids)
            .fetch_all(&mut *conn)
            .await?;
            for (id, rights) in rows {
                found.insert(id, rights);
            }
        }
        if !evidence_ids.is_empty() {
            let rows: Vec<(Uuid, Value)> = sqlx::query_as(
                "SELECT id, rights FROM research_evidence
                  WHERE tenant_id = $1 AND id = ANY($2)",
            )
            .bind(tenant.as_uuid())
            .bind(&evidence_ids)
            .fetch_all(&mut *conn)
            .await?;
            for (id, rights) in rows {
                found.insert(id, rights);
            }
        }
    }
    Ok(found.into_iter().collect())
}

/// The pinned context recorded in an output manifest (README §4.6): the protocol and corpus
/// version hashes, the pinned profile version, the source retrieval metadata and rights
/// snapshots of the referenced evidence, the extraction/appraisal proposal versions and the
/// supersession links of the snapshotted claims and observations. Every field is derived from
/// the ledger rows, never from a clock or an actor.
#[derive(Clone, Debug, Default)]
pub struct OutputManifestContext {
    /// `{version_id, version_no, content_hash}` of the output's protocol version.
    pub protocol: Option<Value>,
    /// `{version_id, version_no, content_hash}` of the output's sealed corpus version.
    pub corpus: Option<Value>,
    /// `{version_id, version_no, content_hash}` of the project's pinned profile version.
    pub profile: Option<Value>,
    /// `[{evidence_id, source_id, content_hash, origin}]` for evidence linked to a source.
    pub sources: Vec<Value>,
    /// `[{kind, id, target_kind, target_id, model, prompt_version, ...}]` proposal rows.
    pub prompts: Vec<Value>,
    /// `[{kind, id, supersedes_id, superseded_by}]` for supersession links.
    pub supersessions: Vec<Value>,
    /// `[{evidence_id, rights}]` for every referenced evidence row.
    pub rights: Vec<Value>,
    /// `{languages: [..], template_locale: ".."}` — the pinned profile's declared languages
    /// and the template's locale (the bilingual review fields' frame).
    pub translation: Value,
    /// The compile-time environment block (README §4.6): app build identity, OS, numerical
    /// backend, hardware class, validation suite, packages and convergence settings.
    pub environment: Value,
    /// `[{mapping_id, claim_id, from_vocabulary, from_code, to_vocabulary, to_code, relation,
    /// method, confidence, content_hash}]` — the project's accepted terminology mappings,
    /// ordered by mapping id (`R17-C`).
    pub terminology: Vec<Value>,
}

/// Resolve the pinned context of an output manifest from the ledger rows.
pub async fn output_manifest_context_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    row: &ResearchOutputRow,
) -> Result<OutputManifestContext, ResearchOutputStoreError> {
    let protocol = sqlx::query_as::<_, (i32, String)>(
        "SELECT version_no, content_hash FROM research_protocol_version
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(row.protocol_version_id)
    .fetch_optional(&mut *conn)
    .await?
    .map(|(version_no, content_hash)| {
        json!({
            "version_id": row.protocol_version_id,
            "version_no": version_no,
            "content_hash": content_hash,
        })
    });
    let corpus = match row.corpus_version_id {
        Some(corpus_version_id) => {
            let found: Option<(i32, Option<String>)> = sqlx::query_as(
                "SELECT version_no, content_hash FROM research_corpus_version
                  WHERE tenant_id = $1 AND id = $2",
            )
            .bind(tenant.as_uuid())
            .bind(corpus_version_id)
            .fetch_optional(&mut *conn)
            .await?;
            found.map(|(version_no, content_hash)| {
                json!({
                    "version_id": corpus_version_id,
                    "version_no": version_no,
                    "content_hash": content_hash,
                })
            })
        }
        None => None,
    };
    let mut languages: Vec<String> = Vec::new();
    let profile = match profile_pin_get_tx(&mut *conn, tenant, row.project_id)
        .await
        .map_err(profile_error)?
    {
        Some(pin) => {
            let version = profile_version_get_tx(&mut *conn, tenant, pin.profile_version_id)
                .await
                .map_err(profile_error)?;
            if let Some(items) = version
                .definition
                .get("languages")
                .and_then(Value::as_array)
            {
                for item in items {
                    if let Some(language) = item
                        .as_str()
                        .map(str::trim)
                        .filter(|value| !value.is_empty())
                        && !languages.iter().any(|existing| existing == language)
                    {
                        languages.push(language.to_owned());
                    }
                }
            }
            Some(json!({
                "version_id": pin.profile_version_id,
                "version_no": pin.version_no,
                "content_hash": pin.content_hash,
            }))
        }
        None => None,
    };
    let output_locale = row
        .snapshot
        .get("template")
        .and_then(|entry| entry.get("definition"))
        .map(template_locale)
        .unwrap_or("en")
        .to_owned();
    let translation = json!({
        "languages": languages,
        "template_locale": output_locale,
    });
    let evidence_rights = output_evidence_rights_tx(&mut *conn, tenant, row)
        .await
        .map_err(ResearchOutputStoreError::Database)?;
    let evidence_ids: Vec<Uuid> = evidence_rights.iter().map(|(id, _)| *id).collect();
    let rights: Vec<Value> = evidence_rights
        .iter()
        .map(|(id, snapshot)| json!({"evidence_id": id, "rights": snapshot}))
        .collect();

    let mut sources = Vec::new();
    if !evidence_ids.is_empty() {
        let rows: Vec<(Uuid, Uuid, String, Value)> = sqlx::query_as(
            "SELECT e.id, s.id, s.content_hash, s.origin
               FROM research_evidence e
               JOIN research_source s
                 ON s.tenant_id = e.tenant_id AND s.id = e.research_source_id
              WHERE e.tenant_id = $1 AND e.id = ANY($2)
              ORDER BY e.id, s.id",
        )
        .bind(tenant.as_uuid())
        .bind(&evidence_ids)
        .fetch_all(&mut *conn)
        .await?;
        for (evidence_id, source_id, content_hash, origin) in rows {
            sources.push(json!({
                "evidence_id": evidence_id,
                "source_id": source_id,
                "content_hash": content_hash,
                "origin": origin,
            }));
        }
    }

    let mut prompts: Vec<Value> = Vec::new();
    if !evidence_ids.is_empty() {
        let rows: Vec<(Uuid, Option<Uuid>, String, String, String)> = sqlx::query_as(
            "SELECT id, evidence_id, method, model, prompt_version
               FROM research_extraction_proposal
              WHERE tenant_id = $1 AND evidence_id = ANY($2)
              ORDER BY created_at, id",
        )
        .bind(tenant.as_uuid())
        .bind(&evidence_ids)
        .fetch_all(&mut *conn)
        .await?;
        for (id, evidence_id, method, model, prompt_version) in rows {
            prompts.push(json!({
                "kind": "extraction_proposal",
                "id": id,
                "target_kind": "evidence",
                "target_id": evidence_id,
                "method": method,
                "model": model,
                "prompt_version": prompt_version,
            }));
        }
    }
    for (target_kind, ids) in [
        ("evidence", &evidence_ids),
        ("claim", &row.claim_ids),
        ("observation", &row.observation_ids),
    ] {
        if ids.is_empty() {
            continue;
        }
        let rows: Vec<(Uuid, String, String, String, String, Uuid)> = sqlx::query_as(
            "SELECT id, framework, method, model, prompt_version, target_id
               FROM research_appraisal_draft
              WHERE tenant_id = $1 AND target_kind = $2 AND target_id = ANY($3)
              ORDER BY created_at, id",
        )
        .bind(tenant.as_uuid())
        .bind(target_kind)
        .bind(ids)
        .fetch_all(&mut *conn)
        .await?;
        for (id, framework, method, model, prompt_version, target_id) in rows {
            prompts.push(json!({
                "kind": "appraisal_draft",
                "id": id,
                "target_kind": target_kind,
                "target_id": target_id,
                "framework": framework,
                "method": method,
                "model": model,
                "prompt_version": prompt_version,
            }));
        }
    }
    prompts.sort_by(|left, right| {
        let key = |value: &Value| {
            (
                value
                    .get("kind")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned(),
                value
                    .get("target_id")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned(),
                value
                    .get("id")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned(),
            )
        };
        key(left).cmp(&key(right))
    });

    let mut supersessions: Vec<Value> = Vec::new();
    if !row.claim_ids.is_empty() {
        let rows: Vec<(Uuid, Option<Uuid>, Option<Uuid>)> = sqlx::query_as(
            "SELECT id, supersedes_id, superseded_by FROM research_claim
              WHERE tenant_id = $1 AND id = ANY($2)
              ORDER BY id",
        )
        .bind(tenant.as_uuid())
        .bind(&row.claim_ids)
        .fetch_all(&mut *conn)
        .await?;
        for (id, supersedes_id, superseded_by) in rows {
            if supersedes_id.is_some() || superseded_by.is_some() {
                supersessions.push(json!({
                    "kind": "research_claim",
                    "id": id,
                    "supersedes_id": supersedes_id,
                    "superseded_by": superseded_by,
                }));
            }
        }
    }
    if !row.observation_ids.is_empty() {
        let rows: Vec<(Uuid, Option<Uuid>, Option<Uuid>)> = sqlx::query_as(
            "SELECT id, supersedes_id, superseded_by FROM research_observation
              WHERE tenant_id = $1 AND id = ANY($2)
              ORDER BY id",
        )
        .bind(tenant.as_uuid())
        .bind(&row.observation_ids)
        .fetch_all(&mut *conn)
        .await?;
        for (id, supersedes_id, superseded_by) in rows {
            if supersedes_id.is_some() || superseded_by.is_some() {
                supersessions.push(json!({
                    "kind": "research_observation",
                    "id": id,
                    "supersedes_id": supersedes_id,
                    "superseded_by": superseded_by,
                }));
            }
        }
    }

    let terminology = crate::research_terminology_mapping::accepted_mapping_manifest_tx(
        &mut *conn,
        tenant,
        row.project_id,
    )
    .await?;
    let environment = crate::research_analysis::manifest_environment(
        "conveyor-actions",
        "none",
        &["conveyor-actions", "conveyor-store"],
        Value::Null,
        "research.output_verify",
    );
    Ok(OutputManifestContext {
        protocol,
        corpus,
        profile,
        sources,
        prompts,
        supersessions,
        rights,
        translation,
        environment,
        terminology,
    })
}

/// Assemble the canonical output manifest. It excludes the output id, timestamps, actor and
/// durations, so identical snapshot and template produce the same manifest hash.
pub fn build_output_manifest(
    row: &ResearchOutputRow,
    documents: &Value,
    artifact_hash: &str,
    approvals: &[Value],
) -> Value {
    build_output_manifest_with_context(
        row,
        documents,
        artifact_hash,
        approvals,
        &OutputManifestContext::default(),
    )
}

/// Assemble the canonical output manifest with the pinned context (README §4.6): the same
/// canonical body as [`build_output_manifest`] plus the protocol/corpus/profile versions, the
/// source retrieval metadata, the proposal versions, the supersession links and the rights
/// snapshots.
pub fn build_output_manifest_with_context(
    row: &ResearchOutputRow,
    documents: &Value,
    artifact_hash: &str,
    approvals: &[Value],
    context: &OutputManifestContext,
) -> Value {
    json!({
        "schema": MANIFEST_SCHEMA,
        "hash_profile": crate::research_hash_profile::pin(),
        "snapshot": row.snapshot,
        "snapshot_hash": row.snapshot_hash,
        "protocol": context.protocol,
        "corpus": context.corpus,
        "profile": context.profile,
        "template": {
            "name": row.template_name,
            "profile_version_id": row.template_profile_version_id,
            "content_hash": row.template_content_hash,
        },
        "sources": context.sources,
        "prompts": context.prompts,
        "supersessions": context.supersessions,
        "terminology": context.terminology,
        "rights": context.rights,
        "translation": context.translation,
        "executor": "in_process",
        "engine": {
            "name": "conveyor-actions",
            "version": env!("CARGO_PKG_VERSION"),
            "seed": null,
        },
        "tolerances": null,
        "documents": {
            "json": documents.get("json").and_then(|entry| entry.get("content_hash")),
            "html": documents.get("html").and_then(|entry| entry.get("content_hash")),
            "csv": documents.get("csv").and_then(|entry| entry.get("content_hash")),
        },
        "counts": canonical_counts(&row.snapshot),
        "canonical_counts_hash": canonical_counts_hash(&row.snapshot),
        "artifact_hash": artifact_hash,
        "approvals": approvals,
        "environment": context.environment,
    })
}

/// The canonical manifest hash.
pub fn manifest_hash(manifest: &Value) -> String {
    content_hash(manifest)
}

/// Record the compiled documents and manifest on a prepared output (idempotent: an already
/// compiled row is returned unchanged when its artifact hash matches).
pub async fn mark_compiled_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    output_id: Uuid,
    input: &NewCompiledOutput,
) -> Result<ResearchOutputRow, ResearchOutputStoreError> {
    if !valid_hash(&input.artifact_hash) || !valid_hash(&input.manifest_hash) {
        return Err(ResearchOutputStoreError::Invalid(
            "artifact_hash and manifest_hash must be 64 lowercase hex characters",
        ));
    }
    if !input.documents.is_object() || !input.manifest.is_object() {
        return Err(ResearchOutputStoreError::Invalid(
            "documents and manifest must be JSON objects",
        ));
    }
    for key in ["json", "html", "csv"] {
        let hash = input
            .documents
            .get(key)
            .and_then(|entry| entry.get("content_hash"))
            .and_then(Value::as_str);
        if !hash.is_some_and(valid_hash) {
            return Err(ResearchOutputStoreError::Invalid(
                "documents must name json, html and csv with content hashes",
            ));
        }
    }
    let sql = format!(
        "UPDATE research_output
            SET status = 'compiled', documents = $3, artifact_hash = $4, manifest = $5,
                manifest_hash = $6, governed_asset_id = $7, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND status = 'prepared'
         RETURNING {OUTPUT_COLUMNS}"
    );
    let updated: Option<ResearchOutputRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(output_id)
        .bind(&input.documents)
        .bind(&input.artifact_hash)
        .bind(&input.manifest)
        .bind(&input.manifest_hash)
        .bind(input.governed_asset_id)
        .fetch_optional(&mut *conn)
        .await?;
    if let Some(row) = updated {
        return Ok(row);
    }
    let row = output_get_tx(&mut *conn, tenant, output_id)
        .await?
        .ok_or(ResearchOutputStoreError::NotFound("research output"))?;
    if row.status == "compiled"
        && row.artifact_hash.as_deref() == Some(input.artifact_hash.as_str())
    {
        return Ok(row);
    }
    Err(ResearchOutputStoreError::Invalid(
        "the output is not in a state that accepts a compilation",
    ))
}

/// Create the governed publication asset draft for one compiled output.
pub async fn create_publication_asset_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    row: &ResearchOutputRow,
    artifact_hash: &str,
    title: &str,
    author: Option<Uuid>,
) -> Result<Uuid, ResearchOutputStoreError> {
    let mut asset = NewAsset::new(
        conveyor_domain::AssetKind::Publication,
        format!("research-output-{}", row.id),
        title,
    );
    asset.project_id = Some(row.project_id);
    asset.author_id = author;
    asset.meta = json!({
        "research_output_id": row.id,
        "snapshot_hash": row.snapshot_hash,
        "artifact_hash": artifact_hash,
        "protocol_version_id": row.protocol_version_id,
    });
    let created = insert_asset_tx(&mut *conn, tenant, &asset)
        .await
        .map_err(governance_error)?;
    Ok(created.id)
}

/// The profile definition that frames one output: the output's pinned
/// `template_profile_version_id` when recorded, else the project's current pin (R20
/// adversarial audit fix). Publication policy and sign-off role authorities always come from
/// this definition, never from whatever the project is pinned to at decision time.
pub async fn output_profile_definition_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    row: &ResearchOutputRow,
) -> Result<Option<Value>, ResearchOutputStoreError> {
    if let Some(version_id) = row.template_profile_version_id {
        let version = profile_version_get_tx(&mut *conn, tenant, version_id)
            .await
            .map_err(profile_error)?;
        return Ok(Some(version.definition));
    }
    let Some(pin) = profile_pin_get_tx(&mut *conn, tenant, row.project_id)
        .await
        .map_err(profile_error)?
    else {
        return Ok(None);
    };
    let version = profile_version_get_tx(&mut *conn, tenant, pin.profile_version_id)
        .await
        .map_err(profile_error)?;
    Ok(Some(version.definition))
}

/// Pre-check a publication request: the output must be compiled; reports whether the output's
/// pinned profile version requires dual control and sign-off roles.
pub async fn publish_check_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    output_id: Uuid,
) -> Result<PublishCheck, ResearchOutputStoreError> {
    let row = output_get_tx(&mut *conn, tenant, output_id)
        .await?
        .ok_or(ResearchOutputStoreError::NotFound("research output"))?;
    match row.status.as_str() {
        "prepared" => return Err(ResearchOutputStoreError::NotCompiled(row.status)),
        "published" => return Err(ResearchOutputStoreError::AlreadyPublished),
        "compiled" => {}
        "withdrawn" | "superseded" => return Err(ResearchOutputStoreError::Withdrawn(row.status)),
        _ => {
            return Err(ResearchOutputStoreError::Invalid(
                "the output status is unknown",
            ));
        }
    }
    // R20-C (S3): every analysis run in the compiled snapshot must still be a publication run
    // with an accepted diagnostic decision (a decision recorded after compilation binds too).
    for entry in row
        .snapshot
        .get("analysis_runs")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
    {
        let Some(run_id) = entry
            .get("id")
            .and_then(Value::as_str)
            .and_then(|text| Uuid::parse_str(text).ok())
        else {
            return Err(ResearchOutputStoreError::Invalid(
                "the snapshot names an unparseable analysis run id",
            ));
        };
        let publishability =
            crate::research_analysis::run_publishability_tx(&mut *conn, tenant, run_id)
                .await
                .map_err(run_check_error)?;
        if let Some(detail) = publishability_refusal(publishability.refusal) {
            return Err(ResearchOutputStoreError::Invalid(detail));
        }
    }
    let mut dual_control = false;
    let mut signoff_roles: Vec<String> = Vec::new();
    if let Some(definition) = output_profile_definition_tx(&mut *conn, tenant, &row).await? {
        // R19-A: fail closed. A malformed publication block is refused, never defaulted to
        // "no dual control, no sign-off roles".
        (dual_control, signoff_roles) = crate::research_profile::publication_policy(&definition)
            .map_err(ResearchOutputStoreError::Invalid)?;
    }
    Ok(PublishCheck {
        row,
        dual_control,
        signoff_roles,
    })
}

/// The sign-off roles of an output that have no approved `research.output.signoff` approval
/// over its exact compiled artifact (`artifact_hash`), in the declared order.
pub async fn missing_output_signoffs_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    row: &ResearchOutputRow,
    roles: &[String],
) -> Result<Vec<String>, ResearchOutputStoreError> {
    if roles.is_empty() {
        return Ok(Vec::new());
    }
    let target = format!("{OUTPUT_TARGET_PREFIX}{}", row.id);
    let artifact_hash = row.artifact_hash.clone().unwrap_or_default();
    let signed: Vec<Option<String>> = sqlx::query_scalar(
        "SELECT meta->>'role'
           FROM approval
          WHERE tenant_id = $1 AND gate = $2 AND status = 'approved'
            AND meta->>'target' = $3
            AND COALESCE(meta->>'artifact_hash', '') = $4",
    )
    .bind(tenant.as_uuid())
    .bind(OUTPUT_SIGNOFF_GATE)
    .bind(&target)
    .bind(&artifact_hash)
    .fetch_all(&mut *conn)
    .await?;
    let signed: Vec<String> = signed.into_iter().flatten().collect();
    Ok(roles
        .iter()
        .filter(|role| !signed.iter().any(|value| value == *role))
        .cloned()
        .collect())
}

/// Apply the publication approval to a compiled output (R6.2, R6.3): flips the output to
/// `published` and the governed publication asset to `approved`. Called inside
/// `approvals.decide`'s transaction only when the gate has passed.
pub async fn apply_output_publish_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    output_id: Uuid,
    approval_id: Uuid,
    approver: Option<Uuid>,
) -> Result<ResearchOutputRow, ResearchOutputStoreError> {
    let row = output_get_tx(&mut *conn, tenant, output_id)
        .await?
        .ok_or(ResearchOutputStoreError::NotFound("research output"))?;
    if row.status == "published" {
        return Ok(row);
    }
    if row.status != "compiled" {
        return Err(ResearchOutputStoreError::NotCompiled(row.status));
    }
    // Re-check the publication preconditions at the apply point, not only when the gate is
    // requested: a direct `approvals.request` must not be able to publish an output that still
    // lacks a declared role's sign-off over its exact compiled artifact.
    let check = publish_check_tx(&mut *conn, tenant, output_id).await?;
    let missing_signoffs =
        missing_output_signoffs_tx(&mut *conn, tenant, &check.row, &check.signoff_roles).await?;
    if !missing_signoffs.is_empty() {
        return Err(ResearchOutputStoreError::ApprovalNotPassed);
    }
    let target = format!("{OUTPUT_TARGET_PREFIX}{output_id}");
    let approval: Option<(String, String, Option<String>, i32)> = sqlx::query_as(
        "SELECT gate, status, meta->>'target', required_decisions FROM approval
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_optional(&mut *conn)
    .await?;
    match approval {
        Some((gate, status, approval_target, required_decisions))
            if gate == OUTPUT_PUBLISH_GATE
                && status == "approved"
                && approval_target.as_deref() == Some(target.as_str())
                && (!check.dual_control || required_decisions >= 2) => {}
        _ => return Err(ResearchOutputStoreError::ApprovalNotPassed),
    }
    let sql = format!(
        "UPDATE research_output
            SET status = 'published', publication_approval_id = $3, published_by = $4,
                published_at = now(), updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND status = 'compiled'
         RETURNING {OUTPUT_COLUMNS}"
    );
    let published: Option<ResearchOutputRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(output_id)
        .bind(approval_id)
        .bind(approver)
        .fetch_optional(&mut *conn)
        .await?;
    let published = published.ok_or(ResearchOutputStoreError::NotCompiled(
        "no longer compiled".to_owned(),
    ))?;
    if let Some(asset_id) = published.governed_asset_id {
        let asset = get_asset_tx(&mut *conn, tenant, asset_id)
            .await
            .map_err(governance_error)?
            .ok_or(ResearchOutputStoreError::NotFound("governed asset"))?;
        let status = asset.status;
        if let Some(approver) = approver
            && matches!(status, AssetStatus::Draft | AssetStatus::InReview)
        {
            crate::approval::record_gate_approver_tx(
                &mut *conn,
                tenant,
                asset_id,
                approval_id,
                approver,
            )
            .await?;
        }
        if status == AssetStatus::Draft {
            transition_asset_tx(
                &mut *conn,
                tenant,
                asset_id,
                AssetStatus::InReview,
                approver,
            )
            .await
            .map_err(governance_error)?;
            transition_asset_tx(
                &mut *conn,
                tenant,
                asset_id,
                AssetStatus::Approved,
                approver,
            )
            .await
            .map_err(governance_error)?;
        } else if status == AssetStatus::InReview {
            transition_asset_tx(
                &mut *conn,
                tenant,
                asset_id,
                AssetStatus::Approved,
                approver,
            )
            .await
            .map_err(governance_error)?;
        } else if status != AssetStatus::Approved {
            return Err(ResearchOutputStoreError::Invalid(
                "the governed publication asset is not in a state that accepts approval",
            ));
        }
    }
    Ok(published)
}

// ── R16-A: output verification ────────────────────────────────────────────────────────────

/// The verification result of one compiled output.
#[derive(Clone, Debug)]
pub struct OutputVerifyReport {
    /// The output verified.
    pub output_id: Uuid,
    /// Whether every compiled document and the artifact hash verified.
    pub verified: bool,
    /// The artifact hash recorded on the output (`""` when the output was never compiled).
    pub artifact_hash: String,
    /// The number of compiled documents whose body hash matched their recorded hash.
    pub documents_verified: i64,
    /// Every mismatch found (empty when verified).
    pub mismatches: Vec<String>,
}

/// Re-hash every compiled document of an output and compare the artifact hash with the canonical
/// JSON document hash. Read-only; a missing output is [`ResearchOutputStoreError::NotFound`].
pub async fn verify_output_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    output_id: Uuid,
) -> Result<OutputVerifyReport, ResearchOutputStoreError> {
    let row = output_get_tx(&mut *conn, tenant, output_id)
        .await?
        .ok_or(ResearchOutputStoreError::NotFound("research output"))?;
    let mut mismatches = Vec::new();
    let mut documents_verified = 0i64;
    let mut json_recorded_hash: Option<String> = None;
    let mut json_recomputed_hash: Option<String> = None;
    let mut json_body_text: Option<String> = None;
    for format in ["json", "html", "csv"] {
        let Some(entry) = row.documents.get(format) else {
            mismatches.push(format!("document {format}: missing from the output"));
            continue;
        };
        let document_id = entry
            .get("document_id")
            .and_then(Value::as_str)
            .and_then(|text| Uuid::parse_str(text).ok());
        let recorded_hash = entry
            .get("content_hash")
            .and_then(Value::as_str)
            .unwrap_or("");
        let Some(document_id) = document_id else {
            mismatches.push(format!(
                "document {format}: document_id is missing or malformed"
            ));
            continue;
        };
        if format == "json" {
            json_recorded_hash = Some(recorded_hash.to_owned());
        }
        let document: Option<(Option<String>, Option<String>)> = sqlx::query_as(
            "SELECT content_hash, body FROM document WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(document_id)
        .fetch_optional(&mut *conn)
        .await?;
        let Some((column_hash, body)) = document else {
            mismatches.push(format!("document {format}: {document_id} is missing"));
            continue;
        };
        let mut ok = true;
        if column_hash.as_deref() != Some(recorded_hash) {
            mismatches.push(format!(
                "document {format}: content_hash {} does not match recorded {recorded_hash}",
                column_hash.as_deref().unwrap_or("null")
            ));
            ok = false;
        }
        let Some(body) = body else {
            mismatches.push(format!("document {format}: body is missing"));
            continue;
        };
        if format == "json" {
            json_body_text = Some(body.clone());
        }
        let recomputed = crate::record::record_page::sha256_hex(body.as_bytes());
        if recomputed != recorded_hash {
            mismatches.push(format!(
                "document {format}: body hash {recomputed} does not match recorded {recorded_hash}"
            ));
            ok = false;
        }
        if format == "json" {
            json_recomputed_hash = Some(recomputed);
        }
        if ok {
            documents_verified += 1;
        }
    }
    let artifact_hash = row.artifact_hash.clone().unwrap_or_default();
    if artifact_hash.is_empty() {
        mismatches.push("artifact_hash: missing".to_owned());
    } else {
        match json_recorded_hash.as_deref() {
            Some(recorded) if recorded == artifact_hash => {}
            Some(recorded) => mismatches.push(format!(
                "artifact_hash: {artifact_hash} does not match the JSON document hash {recorded}"
            )),
            None => mismatches
                .push("artifact_hash: the output records no JSON document hash".to_owned()),
        }
        if let Some(recomputed) = json_recomputed_hash.as_deref()
            && recomputed != artifact_hash
        {
            mismatches.push(format!(
                "artifact_hash: {artifact_hash} does not match the canonical JSON document hash {recomputed}"
            ));
        }
    }
    // The recorded snapshot and manifest hashes must still agree with the stored JSON, not
    // merely with one another.
    let recomputed_snapshot_hash = content_hash(&row.snapshot);
    if recomputed_snapshot_hash != row.snapshot_hash {
        mismatches.push(format!(
            "snapshot_hash: {} does not match the snapshot hash {recomputed_snapshot_hash}",
            row.snapshot_hash
        ));
    }
    let recomputed_manifest_hash = manifest_hash(&row.manifest);
    match row.manifest_hash.as_deref() {
        Some(recorded) if recorded == recomputed_manifest_hash.as_str() => {}
        Some(recorded) => mismatches.push(format!(
            "manifest_hash: {recorded} does not match the manifest hash {recomputed_manifest_hash}"
        )),
        None if row.status == "prepared" => {}
        None => mismatches.push("manifest_hash: missing for a compiled output".to_owned()),
    }
    // The project's accepted terminology mappings the manifest pins (R17-C).
    let current_terminology = Value::Array(
        crate::research_terminology_mapping::accepted_mapping_manifest_tx(
            &mut *conn,
            tenant,
            row.project_id,
        )
        .await?,
    );
    let recorded_terminology = row
        .manifest
        .get("terminology")
        .cloned()
        .unwrap_or_else(|| Value::Array(Vec::new()));
    if recorded_terminology != current_terminology {
        mismatches.push(format!(
            "terminology: the manifest's terminology block ({}) does not match the project's current accepted mappings ({})",
            content_hash(&recorded_terminology),
            content_hash(&current_terminology)
        ));
    }
    // R20-D (S4): the producer flow counts and their canonical hash must agree across the
    // snapshot, the compiled artifact JSON and the manifest; any drift is a mismatch.
    if row.status != "prepared" {
        let expected_counts = canonical_counts(&row.snapshot);
        let expected_counts_hash = canonical_counts_hash(&row.snapshot);
        match row.manifest.get("counts") {
            Some(recorded) if recorded == &expected_counts => {}
            _ => mismatches.push(format!(
                "counts: the manifest counts do not match the snapshot counts {expected_counts}"
            )),
        }
        match row
            .manifest
            .get("canonical_counts_hash")
            .and_then(Value::as_str)
        {
            Some(recorded) if recorded == expected_counts_hash => {}
            _ => mismatches.push(format!(
                "counts: the manifest canonical_counts_hash does not match {expected_counts_hash}"
            )),
        }
        if let Some(body) = json_body_text.as_deref() {
            match serde_json::from_str::<Value>(body) {
                Ok(artifact) => {
                    if artifact.get("counts") != Some(&expected_counts) {
                        mismatches.push(format!(
                            "counts: the compiled artifact counts do not match the snapshot counts {expected_counts}"
                        ));
                    }
                    if artifact
                        .get("canonical_counts_hash")
                        .and_then(Value::as_str)
                        != Some(expected_counts_hash.as_str())
                    {
                        mismatches.push(format!(
                            "counts: the compiled artifact canonical_counts_hash does not match {expected_counts_hash}"
                        ));
                    }
                }
                Err(_) => mismatches
                    .push("counts: the compiled JSON artifact body is not parseable".to_owned()),
            }
        }
    }
    Ok(OutputVerifyReport {
        output_id: row.id,
        verified: mismatches.is_empty(),
        artifact_hash,
        documents_verified,
        mismatches,
    })
}

// ── R20-D — withdraw and supersede (S4) ──────────────────────────────────────────────────

/// Withdraw a published output (R20-D, S4): the state moves only through the human
/// `research.output_withdraw` action, from `published` to `withdrawn`, recording who withdrew
/// it and why. Terminal: a withdrawn output never moves again; a corrected output is a new row.
pub async fn output_withdraw_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    output_id: Uuid,
    withdrawn_by: Option<Uuid>,
    reason: &str,
) -> Result<ResearchOutputRow, ResearchOutputStoreError> {
    let row = output_get_tx(&mut *conn, tenant, output_id)
        .await?
        .ok_or(ResearchOutputStoreError::NotFound("research output"))?;
    match row.status.as_str() {
        "published" => {}
        "withdrawn" | "superseded" => {
            return Err(ResearchOutputStoreError::Invalid(
                "the output is already withdrawn or superseded",
            ));
        }
        _ => {
            return Err(ResearchOutputStoreError::Invalid(
                "only a published output can be withdrawn",
            ));
        }
    }
    let reason = reason.trim();
    if reason.chars().count() > 1000 {
        return Err(ResearchOutputStoreError::Invalid(
            "the withdrawal reason is at most 1000 characters",
        ));
    }
    let sql = format!(
        "UPDATE research_output
            SET status = 'withdrawn', withdrawn_by = $3, withdrawn_at = now(),
                withdraw_reason = $4, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND status = 'published'
         RETURNING {OUTPUT_COLUMNS}"
    );
    let updated: Option<ResearchOutputRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(output_id)
        .bind(withdrawn_by)
        .bind(reason)
        .fetch_optional(&mut *conn)
        .await?;
    updated.ok_or(ResearchOutputStoreError::Invalid(
        "the output is no longer published",
    ))
}

/// Supersede a published output with a successor output row (R20-D, S4): the predecessor
/// moves from `published` to `superseded` (recording who and why) and the successor links
/// back through `supersedes_id`. The successor must be a different output of the same project
/// with a different snapshot, still `prepared` or `compiled` and not already linked. Returns
/// `(predecessor, successor)`.
pub async fn output_supersede_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    output_id: Uuid,
    successor_id: Uuid,
    withdrawn_by: Option<Uuid>,
    reason: &str,
) -> Result<(ResearchOutputRow, ResearchOutputRow), ResearchOutputStoreError> {
    if output_id == successor_id {
        return Err(ResearchOutputStoreError::Invalid(
            "an output cannot supersede itself",
        ));
    }
    let predecessor = output_get_tx(&mut *conn, tenant, output_id)
        .await?
        .ok_or(ResearchOutputStoreError::NotFound("research output"))?;
    if predecessor.status != "published" {
        return Err(ResearchOutputStoreError::Invalid(
            "only a published output can be superseded",
        ));
    }
    let successor = output_get_tx(&mut *conn, tenant, successor_id)
        .await?
        .ok_or(ResearchOutputStoreError::NotFound("research output"))?;
    if successor.project_id != predecessor.project_id {
        return Err(ResearchOutputStoreError::Invalid(
            "the successor belongs to another project",
        ));
    }
    if successor.snapshot_hash == predecessor.snapshot_hash {
        return Err(ResearchOutputStoreError::Invalid(
            "the successor must pin a different snapshot",
        ));
    }
    if successor.supersedes_id.is_some() {
        return Err(ResearchOutputStoreError::Invalid(
            "the successor already supersedes an output",
        ));
    }
    if !matches!(successor.status.as_str(), "prepared" | "compiled") {
        return Err(ResearchOutputStoreError::Invalid(
            "the successor must be prepared or compiled, not published or withdrawn",
        ));
    }
    let reason = reason.trim();
    if reason.chars().count() > 1000 {
        return Err(ResearchOutputStoreError::Invalid(
            "the supersession reason is at most 1000 characters",
        ));
    }
    let successor_sql = format!(
        "UPDATE research_output
            SET supersedes_id = $3, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND supersedes_id IS NULL
            AND status IN ('prepared', 'compiled')
         RETURNING {OUTPUT_COLUMNS}"
    );
    let successor: Option<ResearchOutputRow> = sqlx::query_as(sqlx::AssertSqlSafe(successor_sql))
        .bind(tenant.as_uuid())
        .bind(successor_id)
        .bind(output_id)
        .fetch_optional(&mut *conn)
        .await?;
    let successor = successor.ok_or(ResearchOutputStoreError::Invalid(
        "the successor is no longer prepared or compiled",
    ))?;
    let predecessor_sql = format!(
        "UPDATE research_output
            SET status = 'superseded', withdrawn_by = $3, withdrawn_at = now(),
                withdraw_reason = $4, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND status = 'published'
         RETURNING {OUTPUT_COLUMNS}"
    );
    let predecessor: Option<ResearchOutputRow> =
        sqlx::query_as(sqlx::AssertSqlSafe(predecessor_sql))
            .bind(tenant.as_uuid())
            .bind(output_id)
            .bind(withdrawn_by)
            .bind(reason)
            .fetch_optional(&mut *conn)
            .await?;
    let predecessor = predecessor.ok_or(ResearchOutputStoreError::Invalid(
        "the predecessor is no longer published",
    ))?;
    Ok((predecessor, successor))
}

// ── R20-C — analysis-run publishability refusal (S3) ─────────────────────────────────────

/// The refusal detail for an analysis run that is not publishable (R20-C, S3).
fn publishability_refusal(refusal: Option<&'static str>) -> Option<&'static str> {
    match refusal {
        None => None,
        Some("exploratory") => Some(
            "an exploratory analysis run cannot be compiled or published; record the spec with use_mode publication",
        ),
        Some("unreviewed") => Some(
            "an analysis run without an accepted diagnostic decision cannot be compiled or published",
        ),
        Some("rejected") => Some("a rejected analysis run cannot be compiled or published"),
        Some(_) => Some("the analysis run is not publishable"),
    }
}

/// Map the analysis-run publishability lookup's store error into the output store's error.
fn run_check_error(
    error: crate::research_analysis::ResearchAnalysisStoreError,
) -> ResearchOutputStoreError {
    match error {
        crate::research_analysis::ResearchAnalysisStoreError::Database(error) => {
            ResearchOutputStoreError::Database(error)
        }
        crate::research_analysis::ResearchAnalysisStoreError::NotFound(_) => {
            ResearchOutputStoreError::Invalid("an analysis run of the snapshot no longer exists")
        }
        crate::research_analysis::ResearchAnalysisStoreError::Invalid(detail) => {
            ResearchOutputStoreError::Invalid(detail)
        }
    }
}
