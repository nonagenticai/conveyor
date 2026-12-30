#![forbid(unsafe_code)]
//! T16 — the SOP / process-document intake path: `procedures.ingest_sop` · `.ingest_process` ·
//! `.ingest_rdf` · `.validate` · `.review_source`.
//!
//! A tenant document is **untrusted input**. It enters as a `governed_asset(kind='sop_source')`
//! with provenance; the action then starts a run of the published authoring process
//! (`procedure.author`, v1-p57-1), whose one computed step is `procedures.convert_source`. That
//! step converts it into a **draft** SOP judge and a **draft** executable process (activities →
//! steps, gateways → gates, prose → PDDL steps). The split is the recoverable one: the source is
//! recorded before the run starts, so a converter failure leaves it recorded and the step's job
//! retried. Every intake is one card and one run row. Nothing it asks
//! for is granted: the drafts land unpublished, a tool request takes the governed path §11.6 item
//! 3 defines (a `tool_request` card for a development job, or a binding to the immutable
//! published version the step rebinds to), and every publish is a human gate
//! (`processes.publish`, T16 P2).
//!
//! **The strata decision (owner, 2026-11-19; #413).** An RDF/OWL/Turtle document is not parsed
//! here. It is stored as a document and handed to `strata_ingest`; the returned job id is the
//! knowledge pack the derived procedure names. conveyor runs no RDF store, reasoner or parser, and
//! creates no local ontology rows.
//!
//! **Two spaces, never mixed (D53).** The knowledge space is the strata pack; the action space is
//! the step's PDDL action text and its ground-literal preconditions/effects
//! (`conveyor_domain::pddl`). A converted step is `computed` and names the registry action it
//! invokes; the diagram/prose text becomes its `action_text`, never an instruction to the engine.

use base64::Engine as _;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::{Connection, PgConnection};
use uuid::Uuid;

use conveyor_auth::Role;
use conveyor_domain::process::StepInput;
use conveyor_domain::{AssetKind, AssetStatus, DeciderKind, TenantId};
use conveyor_store as store;
use conveyor_store::governance::NewAsset;
use conveyor_store::process::{NewProcess, ProcessDerivation};

use crate::integrations::convert::{ConvertRequest, ModelDraft};
use crate::integrations::strata_dependency::{
    StrataDependencyError, StrataService, resolve_strata_dependency,
};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

/// The converter names, recorded on the process so a re-ingest is reproducible.
pub const PROSE_CONVERTER: &str = "prose@1";
/// The tenant-unique key of the system project that owns procedure-intake cards.
///
/// `board.project_id` is `NOT NULL`, so a card's board belongs to a project. An intake names no
/// project by default, so the tenant gets one system desk: found or created on first use, marked
/// in `meta.system`, never edited by a later intake.
pub const INTAKE_PROJECT_KEY: &str = "procedure-intake";
/// The card type an intake card carries. It is not a work package, so §5.8's INVEST gate does not
/// apply; it is created on first use, so a tenant seeded before this type existed can still intake.
pub const INTAKE_CARD_TYPE: &str = "procedure_intake";
/// The published process every intake starts (`seed/processes/named.yaml`). Its one computed step
/// invokes `procedures.convert_source`.
pub const AUTHORING_PROCESS_KEY: &str = "procedure.author";
/// The BPMN reader's version.
pub const BPMN_CONVERTER: &str = "bpmn@2";
/// The draw.io reader's version.
pub const DRAWIO_CONVERTER: &str = "drawio@1";
/// The Visio reader's version.
pub const VISIO_CONVERTER: &str = "visio@1";
/// A source document larger than this is a mistake, not an SOP.
pub const MAX_SOURCE_BYTES: usize = 10 * 1024 * 1024;
/// The strata secret a tenant must hold before an RDF import can be submitted.
pub const INGEST_TOKEN_SECRET: &str = "strata_ingest.token";

// ── inputs and outputs ───────────────────────────────────────────────────────────────────

/// How the source is carried.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SourceIn {
    /// `pdf | text | url | bpmn | drawio | vsdx | rdf`.
    pub kind: String,
    /// The media type, when the caller knows it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_type: Option<String>,
    /// The file name, for provenance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    /// The bytes, base64-encoded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_base64: Option<String>,
    /// The text, when the source is text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// The address, when the source is a URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// `procedures.ingest_sop` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct IngestSopIn {
    /// The SOP's title.
    pub title: String,
    /// The process key the draft takes (an existing key gets the next draft version).
    pub process_key: String,
    /// The `sop_source` asset key; unique per tenant.
    pub source_key: String,
    /// The document.
    pub source: SourceIn,
    /// The project the asset belongs to, when any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<Uuid>,
    /// The model or schema id the router should use.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// The industry the derived job is placed in; without it no job draft is created.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub industry_id: Option<Uuid>,
    /// The department the derived job is placed in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub department_id: Option<Uuid>,
    /// When present, the source is also submitted to `strata_ingest` and its job id becomes the
    /// knowledge pack the drafts name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strata_store_id: Option<Uuid>,
}

/// `procedures.ingest_sop` output: the recorded source and the authoring run converting it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct IngestQueuedOut {
    /// The governed source asset, recorded before the run starts.
    pub source_asset_id: Uuid,
    /// The run of the published authoring process that converts it.
    pub run_id: Uuid,
    /// `queued` — the conversion has not run yet.
    pub state: String,
}

/// The authoring run's payload (`run.inputs.job`). The source is already recorded; the run's one
/// computed step converts it.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct IngestJobIn {
    /// The governed source asset the action recorded.
    pub source_asset_id: Uuid,
    /// The requester the drafts are attributed to.
    pub actor_id: Uuid,
    /// The requester's kind (`user`, `agent`, `service`), preserved so a human intake's
    /// `cards.create` keeps its `created_by`.
    pub actor_kind: String,
    /// The SOP's title.
    pub title: String,
    /// The process key the draft takes.
    pub process_key: String,
    /// The project the source belongs to, when any.
    pub project_id: Option<Uuid>,
    /// The industry the derived job is placed in, when any.
    pub industry_id: Option<Uuid>,
    /// The department the derived job is placed in, when any.
    pub department_id: Option<Uuid>,
    /// The model or schema id the router should use.
    pub model: Option<String>,
    /// The document, exactly as the action received it.
    pub source: SourceIn,
}

/// A queued conversion's failure, classified for the worker's retry decision.
#[derive(Debug, Clone)]
pub struct IngestJobError {
    /// Whether another attempt can succeed.
    pub retryable: bool,
    /// The failure the worker records.
    pub error: ActionError,
}

impl IngestJobError {
    /// A failure a retry may fix — the converter did not answer.
    pub fn retryable(error: ActionError) -> Self {
        Self {
            retryable: true,
            error,
        }
    }

    /// A failure no retry can fix — the payload, the draft or its key is wrong.
    pub fn permanent(error: ActionError) -> Self {
        Self {
            retryable: false,
            error,
        }
    }
}

impl From<ActionError> for IngestJobError {
    fn from(error: ActionError) -> Self {
        Self::permanent(error)
    }
}

/// `procedures.ingest_process` input (BPMN 2.0, draw.io or Visio .vsdx).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct IngestProcessIn {
    /// The diagram's title.
    pub title: String,
    /// The process key the draft takes.
    pub process_key: String,
    /// The `sop_source` asset key.
    pub source_key: String,
    /// The diagram (base64 or text).
    pub source: SourceIn,
    /// The project the asset belongs to, when any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<Uuid>,
    /// When present, also submit to `strata_ingest` and name the pack.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strata_store_id: Option<Uuid>,
}

/// `procedures.ingest_rdf` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct IngestRdfIn {
    /// The ontology's title.
    pub title: String,
    /// The `sop_source` asset key.
    pub source_key: String,
    /// The document (base64 or text).
    pub source: SourceIn,
    /// The project the asset belongs to, when any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<Uuid>,
    /// The strata store the document lands in. Required: the knowledge lives there.
    pub strata_store_id: Uuid,
}

/// What a completed conversion returns (the `procedure.ingest` job's result).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct IngestOut {
    /// The governed source asset.
    pub source_asset_id: Uuid,
    /// The draft SOP judge.
    pub procedure_id: Uuid,
    /// The draft executable process; `None` when the source derives no executable step, so the
    /// procedure is the human contract and no process exists (#1639).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub process_id: Option<Uuid>,
    /// How many steps the draft carries.
    pub steps: usize,
    /// The converter that produced the draft.
    pub converter_version: String,
    /// The strata knowledge pack, `""` when none was paired.
    pub knowledge_pack_ref: String,
    /// The capability draft, when the SOP named one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capability_id: Option<Uuid>,
    /// The agent draft, when the SOP named one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_id: Option<Uuid>,
    /// The job draft, when the caller supplied a placement.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub job_id: Option<Uuid>,
}

/// `procedures.ingest_batch` input (§5.6: a tenant supplies SOPs singly or as a batch).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct IngestBatchIn {
    /// The sources. Each item is exactly one `procedures.ingest_sop` input.
    pub items: Vec<IngestSopIn>,
}

/// One item's outcome in a batch.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct IngestBatchItemOut {
    /// The item's position in the request.
    pub index: usize,
    /// `queued` or `refused`.
    pub outcome: String,
    /// The queued conversion, when the item landed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub draft: Option<IngestQueuedOut>,
    /// `code: detail` of the refusal, when the item did not land.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refusal: Option<String>,
}

/// What a batch returns.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct IngestBatchOut {
    /// One result per item, in request order.
    pub items: Vec<IngestBatchItemOut>,
    /// How many items were queued for conversion.
    pub drafted: usize,
    /// How many items were refused.
    pub refused: usize,
    /// Always zero: a batch never publishes itself (§5.6).
    pub published: usize,
}

/// The most sources one batch may carry.
pub const MAX_BATCH_ITEMS: usize = 200;

/// What an RDF import returns.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct IngestRdfOut {
    /// The governed source asset.
    pub source_asset_id: Uuid,
    /// The stored document.
    pub document_id: Uuid,
    /// The strata job id, recorded as the knowledge pack.
    pub knowledge_pack_ref: String,
}

/// `procedures.validate` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ValidateIn {
    /// The draft process to validate.
    pub process_id: Uuid,
}

/// The validation's answer.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ValidateOut {
    /// Whether the draft may be published (subject to the human gate).
    pub valid: bool,
    /// One line per check that passed.
    pub checks: Vec<String>,
}

/// `procedures.review_source` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReviewSourceIn {
    /// The `sop_source` asset.
    pub asset_id: Uuid,
    /// `approve | reject`.
    pub decision: String,
    /// Why, recorded on the asset.
    #[serde(default)]
    pub note: String,
    /// The published delegation a rule act names (§5.4). A machine decider needs this, or a
    /// tenant policy that names its kind (§5.6).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delegation_ref: Option<Uuid>,
}

/// The review's answer.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ReviewSourceOut {
    /// The reviewed asset.
    pub asset_id: Uuid,
    /// Its status after the review (`approved`, or `draft` after a rejection).
    pub status: String,
}

// ── shared helpers ───────────────────────────────────────────────────────────────────────

fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![crate::spec::FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

/// The source's bytes, media type and a printable provenance summary.
fn decode_source(source: &SourceIn) -> Result<(Vec<u8>, String), ActionError> {
    let media = source.media_type.clone().unwrap_or_else(|| {
        match source.kind.trim().to_ascii_lowercase().as_str() {
            "pdf" => "application/pdf".to_owned(),
            "bpmn" | "drawio" | "draw.io" | "draw_io" | "mxfile" => "application/xml".to_owned(),
            "vsdx" | "visio" | "visio-vsdx" | "vsd" => {
                "application/vnd.ms-visio.drawing".to_owned()
            }
            "rdf" => "text/turtle".to_owned(),
            _ => "text/plain".to_owned(),
        }
    });
    let bytes = if let Some(base64) = source.content_base64.as_deref() {
        base64::engine::general_purpose::STANDARD
            .decode(base64.trim())
            .map_err(|error| invalid("source.content_base64", "invalid_value", error.to_string()))?
    } else if let Some(text) = source.text.as_deref() {
        text.as_bytes().to_vec()
    } else if let Some(url) = source.url.as_deref() {
        // A URL is PROVENANCE here: the conversion is the model's fetch, not this action's. The
        // stored bytes are the address itself, so the source asset remains content-addressed.
        url.as_bytes().to_vec()
    } else {
        return Err(invalid(
            "source",
            "required",
            "supply content_base64, text or url",
        ));
    };
    if bytes.is_empty() {
        return Err(invalid("source", "empty", "the source document is empty"));
    }
    if bytes.len() > MAX_SOURCE_BYTES {
        return Err(ActionError::new(
            413,
            "payload_too_large",
            format!(
                "the source is {} bytes; the cap is {MAX_SOURCE_BYTES}",
                bytes.len()
            ),
        ));
    }
    Ok((bytes, media))
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// The uniform strata_ingest dependency failure as the procedure intake's typed refusal.
fn strata_dependency_error(error: StrataDependencyError) -> ActionError {
    match &error {
        StrataDependencyError::Unconfigured { .. }
        | StrataDependencyError::InvalidDestination { .. } => ActionError::new(
            503,
            "source.strata_unavailable",
            format!("strata_ingest is not configured: {error}"),
        ),
        StrataDependencyError::InvalidTenantToken { .. }
        | StrataDependencyError::TenantTokenMissing { .. } => ActionError::new(
            422,
            "source.strata_not_configured",
            format!("{error}; create a credential before importing an ontology"),
        ),
        StrataDependencyError::MintFailed { .. } => {
            ActionError::new(503, "strata_dependency_unavailable", format!("{error}"))
        }
        StrataDependencyError::Database { .. } => {
            tracing::error!(%error, "procedures.ingest: resolve the strata ingest dependency");
            ActionError::internal()
        }
    }
}

/// Submit a stored document to `strata_ingest` and return the knowledge-pack reference.
///
/// The document is written to the object store and the `document` row in the caller's transaction,
/// exactly as `documents.create` does; the push copies `documents.ingest`'s credential discipline —
/// the tenant's own token, never a shared or default one.
///
/// **Call it last.** Strata's 202 cannot be rolled back, so every refusal the caller can know from
/// its own database comes first (RQ-07). What stays open is the window `documents.ingest` has too:
/// when this transaction does not commit after the 202, strata and the object store keep a
/// document no row names. The retry then lands on the SAME upstream source, because
/// [`upstream_source_id`] is derived from the request and not from a row that was rolled back.
async fn submit_to_strata(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    title: &str,
    source_key: &str,
    bytes: &[u8],
    media_type: &str,
    store_id: Uuid,
) -> Result<(Uuid, String), ActionError> {
    let dependency = resolve_strata_dependency(
        &mut *tx,
        ctx.tenant,
        StrataService::Ingest,
        Some(ctx.actor_id),
    )
    .await
    .map_err(strata_dependency_error)?;
    let token = dependency.token;

    let ingest =
        crate::integrations::ingest::Ingest::from_base(&dependency.base_url).ok_or_else(|| {
            ActionError::new(
                503,
                "source.strata_unavailable",
                "the strata_ingest endpoint URL is malformed",
            )
        })?;

    let content_hash = sha256_hex(bytes);
    let objects = crate::integrations::objects::Objects::from_env().ok_or_else(|| {
        ActionError::new(
            503,
            "source.storage_unavailable",
            "the object store is not configured",
        )
    })?;
    let document_id = Uuid::now_v7();
    let key =
        crate::integrations::objects::key_for(ctx.tenant.as_uuid(), document_id, &content_hash);
    let source_id = upstream_source_id(ctx.tenant, source_key, &content_hash);
    let meta = json!({
        "content_type": media_type,
        "size_bytes": bytes.len() as i64,
        "source": "procedures.ingest",
    });
    store::document::create_document_tx(
        &mut *tx,
        ctx.tenant,
        &store::document::NewDocument {
            id: document_id,
            project_id: None,
            kind: "document".to_owned(),
            title: title.to_owned(),
            status: "active".to_owned(),
            object_key: Some(key.clone()),
            content_hash: Some(content_hash),
            card_id: None,
            parent_document_id: None,
            body: None,
            external_ref: None,
            meta,
            publishable: false,
            category: None,
            unit: None,
            created_by: Some(ctx.actor_id),
            updated_by: Some(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "create the source document row");
        ActionError::internal()
    })?;
    objects
        .put(&key, bytes.to_vec().into())
        .await
        .map_err(|error| {
            tracing::error!(%error, "store the source document");
            ActionError::internal()
        })?;

    let request = crate::integrations::ingest::IngestRequest {
        store_id,
        source_id: Some(source_id),
        source_run: None,
        options: None,
        filename: title.to_owned(),
        content_type: media_type.to_owned(),
        bytes: bytes.to_vec().into(),
    };
    let accepted = match ingest.submit(&token, request).await {
        Ok(accepted) => accepted,
        Err(error) => {
            tracing::error!(%error, "submit the source to strata_ingest");
            // The document row rolls back with this refusal, so its object goes too.
            if let Err(error) = objects.delete(&key).await {
                tracing::error!(%error, "remove the object of a source strata did not accept");
            }
            return Err(ActionError::new(
                502,
                "source.strata_failed",
                "strata_ingest did not accept the document",
            ));
        }
    };
    let reference = format!("{store_id}/{}", accepted.job_id);
    store::document::set_external_ref_tx(&mut *tx, ctx.tenant, document_id, &reference)
        .await
        .map_err(|error| {
            tracing::error!(%error, "record the strata job id");
            ActionError::internal()
        })?;
    Ok((document_id, reference))
}

/// The `source_id` strata files an ingested source under: the same request always names the same
/// one, so a retry names the upstream source of the first attempt instead of a second.
fn upstream_source_id(tenant: TenantId, source_key: &str, content_hash: &str) -> String {
    let name = format!(
        "conveyor:procedures.ingest:{tenant}:{}:{content_hash}",
        source_key.trim()
    );
    format!(
        "conveyor:{}",
        Uuid::new_v5(&Uuid::NAMESPACE_URL, name.as_bytes())
    )
}

/// Create the source asset. `meta` carries the provenance and the pack reference; the tool
/// request is not known yet (only the conversion names it) and is never granted here.
async fn create_source_asset(
    tx: &mut PgConnection,
    tenant: TenantId,
    actor_id: Uuid,
    title: &str,
    key: &str,
    project_id: Option<Uuid>,
    meta: Value,
) -> Result<Uuid, ActionError> {
    let mut asset = NewAsset::new(AssetKind::SopSource, key.trim(), title.trim());
    asset.project_id = project_id;
    asset.owner_user_id = Some(actor_id);
    asset.author_id = Some(actor_id);
    asset.meta = meta;
    match store::governance::insert_asset_tx(&mut *tx, tenant, &asset).await {
        Ok(asset) => Ok(asset.id),
        Err(store::governance::GovernanceStoreError::Database(error))
            if error
                .as_database_error()
                .and_then(|db| db.constraint())
                .is_some_and(|name| name == "governed_asset_tenant_kind_key_key") =>
        {
            Err(ActionError::new(
                409,
                "source.conflict",
                format!("a sop_source with the key {key:?} already exists in this tenant"),
            ))
        }
        Err(error) => {
            tracing::error!(%error, "create the sop_source asset");
            Err(ActionError::internal())
        }
    }
}

/// Record on the source asset what only the strata push could tell: `facts`, an object.
async fn record_strata_facts_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    source_asset_id: Uuid,
    facts: Value,
) -> Result<(), ActionError> {
    let record = store::governance::get_asset_record_tx(&mut *tx, ctx.tenant, source_asset_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "read the source asset for its knowledge pack");
            ActionError::internal()
        })?
        .ok_or_else(ActionError::internal)?;
    let mut meta = record.meta.clone();
    if let (Some(object), Value::Object(facts)) = (meta.as_object_mut(), facts) {
        object.extend(facts);
    }
    store::governance::update_asset_tx(
        &mut *tx,
        ctx.tenant,
        source_asset_id,
        record.version,
        &store::governance::AssetPatch {
            key: None,
            title: None,
            body: None,
            project_id: None,
            owner_user_id: None,
            phase_code: None,
            acceptance: None,
            links: None,
            lens: None,
            meta: Some(meta),
        },
        Some(ctx.actor_id),
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "record the knowledge pack on the source asset");
        ActionError::internal()
    })?;
    Ok(())
}

/// One draft step as both converters produce it.
struct DraftStep {
    /// `computed` for an activity, `gate` for a BPMN gateway (the domain's `StepKind` vocabulary).
    kind: String,
    action: String,
    action_text: String,
    actor: Option<String>,
    preconditions: Vec<String>,
    effects: Value,
    /// The gateway outcomes the step routes on (#1577); `{}` for an activity.
    routing: Value,
}

/// Whether a conversion can derive a publishable process: at least one activity exists and every
/// activity names an executable step (a `computed` step with an action). A human lifecycle names
/// none, so it derives the SOP only — the procedure is the human contract (#1639).
fn derives_process(steps: &[DraftStep]) -> bool {
    let mut activities = 0usize;
    for step in steps {
        if step.kind == "gate" {
            continue;
        }
        activities += 1;
        if step.kind != "computed" || step.action.trim().is_empty() {
            return false;
        }
    }
    activities > 0
}

/// The gate catalogue code a converted BPMN gateway carries. The seed ships it; a tenant that has
/// not imported it refuses a process publish with `UnknownGate`, so the import precedes any
/// converted process publication.
const BPMN_GATEWAY_GATE_KIND: &str = "bpmn_gateway";

/// Parse the model's draft into canonical steps; a malformed literal refuses the whole draft.
fn model_steps(draft: &ModelDraft) -> Result<Vec<DraftStep>, ActionError> {
    let mut out = Vec::with_capacity(draft.steps.len());
    for (index, step) in draft.steps.iter().enumerate() {
        let preconditions = conveyor_domain::pddl::parse_preconditions(
            "pddl_preconditions",
            &json!(step.preconditions),
        )
        .map_err(|error| {
            invalid(
                &format!("draft.steps[{index}].preconditions"),
                "invalid_value",
                error.detail,
            )
        })?;
        let empty_effects = json!({"add": [], "delete": []});
        let effects_value = if step.effects.is_null() {
            &empty_effects
        } else {
            &step.effects
        };
        let effects = conveyor_domain::pddl::parse_effects("pddl_effects", effects_value).map_err(
            |error| {
                invalid(
                    &format!("draft.steps[{index}].effects"),
                    "invalid_value",
                    error.detail,
                )
            },
        )?;
        out.push(DraftStep {
            kind: "computed".to_owned(),
            action: step.action.trim().to_owned(),
            action_text: if step.action_text.trim().is_empty() {
                format!("step_{}", index + 1)
            } else {
                step.action_text.trim().to_owned()
            },
            actor: step.actor.clone(),
            preconditions: preconditions
                .iter()
                .map(conveyor_domain::pddl::literal_text)
                .collect(),
            effects: effects.to_json(),
            routing: json!({}),
        });
    }
    Ok(out)
}

/// Build the `StepInput`s for a draft: every step names the SOP judge, so nothing is judged by
/// nobody (the publish-time rule D28 exists to keep).
fn step_inputs(steps: &[DraftStep], procedure_id: Uuid) -> Vec<StepInput> {
    steps
        .iter()
        .map(|step| {
            let is_gate = step.kind == "gate";
            let routed = step
                .routing
                .as_object()
                .is_some_and(|object| !object.is_empty());
            StepInput {
                action: step.action.clone(),
                kind: Some(step.kind.clone()),
                actor: step.actor.clone(),
                capability_id: None,
                process_agent_id: None,
                procedure_id: Some(procedure_id),
                child_process_key: None,
                input_template: json!({}),
                gate_kind: if is_gate {
                    Some(BPMN_GATEWAY_GATE_KIND.to_owned())
                } else {
                    None
                },
                // A routed gateway's rejection follows the model's rejected path; an
                // unrouted step keeps the ordinary fail-on-error policy.
                on_result: Some(if routed { "continue" } else { "fail" }.to_owned()),
                max_attempts: Some(1),
                outputs: Vec::new(),
                action_text: Some(step.action_text.clone()),
                pddl_preconditions: json!(step.preconditions),
                pddl_effects: step.effects.clone(),
            }
        })
        .collect()
}

/// The routing JSON a frozen gateway step carries (#1577): the outcome label -> target, where a
/// target is a step position or a named end event.
fn routing_value(
    step: &crate::procedure::convert::bpmn::BpmnStep,
    positions: &std::collections::HashMap<&str, i32>,
    ends: &std::collections::HashMap<&str, &str>,
) -> Value {
    use crate::procedure::convert::bpmn::RouteTarget;
    if step.routing.routes.is_empty() {
        return json!({});
    }
    let mut outcomes = serde_json::Map::new();
    for route in &step.routing.routes {
        let target = match &route.target {
            RouteTarget::Step(id) => {
                let Some(position) = positions.get(id.as_str()) else {
                    // The converter proved the id is one of its ordered steps; a breach would be
                    // a converter bug. Keep the step linear rather than route to position 0.
                    return json!({});
                };
                json!({ "position": position })
            }
            RouteTarget::End(id) => json!({
                "end": ends.get(id.as_str()).copied().unwrap_or(id.as_str())
            }),
        };
        outcomes.insert(route.outcome.clone(), target);
    }
    json!({
        "outcomes": outcomes,
        "default": step.routing.default_outcome,
        "max_traversals": step.routing.max_traversals,
    })
}

/// Create the draft SOP judge + the draft executable and their derivation facts.
#[allow(clippy::too_many_arguments)]
async fn create_derived_drafts(
    tx: &mut PgConnection,
    tenant: TenantId,
    actor_id: Uuid,
    title: &str,
    process_key: &str,
    source_asset_id: Uuid,
    knowledge_pack_ref: &str,
    converter: &str,
    domain: &str,
    init: &Value,
    notes: &[String],
    steps: &[DraftStep],
    derive_process: bool,
) -> Result<(Uuid, Option<Uuid>), ActionError> {
    // The judge states what "done" means for every converted step; an empty acceptance list would
    // ask the judge to accept anything, which `procedures.publish` refuses.
    let criteria: Vec<Value> = steps
        .iter()
        .enumerate()
        .map(|(index, step)| {
            json!({
                "criterion": format!(
                    "step {} `{}` executes and its declared effect holds",
                    index + 1,
                    step.action_text
                )
            })
        })
        .collect();
    let sop = store::procedure::NewSop {
        key: process_key.to_owned(),
        title: title.to_owned(),
        description: format!("Converted from source {source_asset_id} by {converter}."),
        // What the converter could not carry travels with the draft, so the reviewer reads the
        // caveat without a second record: an empty list leaves the DoR exactly as before.
        definition_of_ready: if notes.is_empty() {
            json!({})
        } else {
            json!({ "converter_notes": notes })
        },
        definition_of_done: json!({}),
        acceptance_criteria: json!(criteria),
        inspection: json!({"kind": "checker", "rule": "non_empty"}),
        outputs: json!([]),
        source_asset_id: Some(source_asset_id),
        knowledge_pack_ref: knowledge_pack_ref.to_owned(),
        action_text: Some(domain.to_owned()),
    };
    let procedure = store::procedure::create_draft_tx(&mut *tx, tenant, &sop)
        .await
        .map_err(|error| match error {
            store::procedure::SopStoreError::DraftExists => ActionError::new(
                409,
                "procedure.draft_exists",
                format!(
                    "the key {process_key:?} already has a draft SOP; publish it before re-ingesting"
                ),
            ),
            other => {
                tracing::error!(error = %other, "create the derived SOP judge");
                ActionError::internal()
            }
        })?;

    // A source with no executable step derives the SOP only: the procedure is the human
    // contract, and a derived process whose every activity has no action could never publish,
    // so it must not be created as a permanent draft (#1639).
    if !derive_process {
        return Ok((procedure.id, None));
    }

    // A key that already exists gets the NEXT version (the version family's rule); its steps are
    // replaced by this conversion, never merged with the previous draft's.
    //
    // A corrected source re-ingested against a key whose latest version is still a converted
    // draft supersedes that draft in place. A draft is mutable until it is published, and the
    // previous conversion's draft can be neither published (its computed steps name no
    // registered action until the tenant binds them) nor retired (retire accepts a published
    // version), so refusing here would make a correction impossible. A hand-authored draft
    // (no source) keeps the refusal: it is a person's work, never an ingest's to overwrite.
    let inputs = step_inputs(steps, procedure.id);
    let routings: Vec<Value> = steps.iter().map(|step| step.routing.clone()).collect();
    let description = format!("Converted from source {source_asset_id} by {converter}.");
    let process = match store::process::get_process_by_key_tx(&mut *tx, tenant, process_key, None)
        .await
        .map_err(|error| {
            tracing::error!(%error, "read the derived key's latest version");
            ActionError::internal()
        })? {
        Some(latest) if latest.status == "draft" && latest.source_asset_id.is_some() => {
            store::process::update_draft_tx(
                &mut *tx,
                tenant,
                latest.id,
                &store::process::DraftPatch {
                    expected: None,
                    title: Some(title),
                    description: Some(description.as_str()),
                    card_type_id: None,
                    steps: Some(&inputs),
                    routings: Some(&routings),
                },
            )
            .await
            .map_err(|error| {
                tracing::error!(%error, "supersede the derived process draft");
                ActionError::internal()
            })?
        }
        Some(latest) => {
            let forked = store::process::fork_version_tx(
                &mut *tx,
                tenant,
                latest.id,
                Some(actor_id),
            )
            .await
            .map_err(|error| match error {
                store::process::ProcessStoreError::DraftExists => ActionError::new(
                    409,
                    "process.draft_exists",
                    format!(
                        "the key {process_key:?} already has a draft; publish or retire it before re-ingesting"
                    ),
                ),
                other => {
                    tracing::error!(error = %other, "fork the derived process");
                    ActionError::internal()
                }
            })?;
            store::process::replace_steps_tx(&mut *tx, tenant, forked.id, &inputs, Some(&routings))
                .await
                .map_err(|error| {
                    tracing::error!(%error, "replace the forked draft's steps");
                    ActionError::internal()
                })?;
            forked
        }
        None => {
            let created = store::process::create_draft_tx(
                &mut *tx,
                tenant,
                &NewProcess {
                    key: process_key.to_owned(),
                    title: title.to_owned(),
                    description: description.clone(),
                    card_type_id: None,
                    list_kind: None,
                    project_type_id: None,
                    outputs: json!([]),
                    capability_id: None,
                    owner_user_id: Some(actor_id),
                },
            )
            .await
            .map_err(|error| {
                tracing::error!(%error, "create the derived process draft");
                ActionError::internal()
            })?;
            store::process::insert_steps_tx(&mut *tx, tenant, created.id, &inputs, Some(&routings))
                .await
                .map_err(|error| {
                    tracing::error!(%error, "write the derived steps");
                    ActionError::internal()
                })?;
            created
        }
    };
    store::process::set_process_derivation_tx(
        &mut *tx,
        tenant,
        process.id,
        &ProcessDerivation {
            source_asset_id,
            knowledge_pack_ref: knowledge_pack_ref.to_owned(),
            converter_version: converter.to_owned(),
            pddl_domain: domain.to_owned(),
            pddl_init: init.clone(),
        },
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "write the derivation facts");
        ActionError::internal()
    })?;
    Ok((procedure.id, Some(process.id)))
}

// ── the actions ──────────────────────────────────────────────────────────────────────────

/// Ingest a prose SOP: record the source and queue its conversion (`procedure.ingest`).
#[crate::action(
    name = "procedures.ingest_sop",
    version = 1,
    kind = "internal",
    scopes = ["processes:write"],
    idempotent = false,
    timeout_ms = 120_000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn procedures_ingest_sop(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IngestSopIn,
) -> Result<HandlerOutput<IngestQueuedOut>, ActionError> {
    Ok(HandlerOutput::ok(
        ingest_sop_enqueue_tx(&mut *tx, &ctx, input).await?,
    ))
}

/// The intake action's one writer: validate, record the source, enqueue the conversion.
/// `procedures.ingest_batch` runs it once per item on its own savepoint.
async fn ingest_sop_enqueue_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    input: IngestSopIn,
) -> Result<IngestQueuedOut, ActionError> {
    if input.title.trim().is_empty() {
        return Err(invalid("title", "required", "must not be empty"));
    }
    if input.process_key.trim().is_empty() {
        return Err(invalid("process_key", "required", "must not be empty"));
    }
    if input.source_key.trim().is_empty() {
        return Err(invalid("source_key", "required", "must not be empty"));
    }
    let (bytes, media_type) = decode_source(&input.source)?;
    // RQ-07: a tenant with no usable converter is refused here, before the source is stored, sent
    // to strata or queued. Accepting it would answer `queued` for a run that can only fail.
    crate::integrations::convert::resolve(&mut *tx, ctx.tenant).await?;

    // The source is recorded BEFORE the job exists: a converter failure leaves it recorded and
    // the job retryable. `requested_tools` is absent — only the conversion names it, and every
    // request is REFUSED by `procedures.validate`, never granted here.
    let meta = json!({
        "source_kind": input.source.kind,
        "media_type": media_type,
        "filename": input.source.filename,
        "url": input.source.url,
        "sha256": sha256_hex(&bytes),
        "converter_version": PROSE_CONVERTER,
        "knowledge_pack_ref": "",
    });
    let source_asset_id = create_source_asset(
        &mut *tx,
        ctx.tenant,
        ctx.actor_id,
        &input.title,
        &input.source_key,
        input.project_id,
        meta,
    )
    .await?;
    // The run payload. The caller's identity rides it because the step executes as the engine
    // (`service`): the drafts and any tool-request card must still name the requester.
    let job = IngestJobIn {
        source_asset_id,
        actor_id: ctx.actor_id,
        actor_kind: ctx.actor_kind.clone(),
        title: input.title,
        process_key: input.process_key,
        project_id: input.project_id,
        industry_id: input.industry_id,
        department_id: input.department_id,
        model: input.model,
        source: input.source,
    };
    ensure_intake_card_type_tx(&mut *tx, ctx.tenant).await?;
    let lane = intake_lane_tx(&mut *tx, ctx.tenant, job.project_id).await?;
    let card_id =
        open_intake_card(&mut *tx, ctx, &lane, &job.title, job.source_asset_id, &job).await?;
    // The run IS the conversion's record: one intake card, one run, its one computed step. The
    // start path enqueues the step job; a converter 5xx is that job's own bounded retry, and the
    // step's idempotency key is what makes a replay land the drafts exactly once.
    let started = crate::process::runs::process_runs_start(
        &mut *tx,
        ctx.clone(),
        crate::process::views::ProcessRunStartIn {
            card_id,
            process_id: None,
            process_key: Some(AUTHORING_PROCESS_KEY.to_owned()),
            inputs: json!({"job": serde_json::to_value(&job).expect("serialisable")}),
            job_binding_id: None,
            release_hash: None,
            parent_run_id: None,
            step_id: None,
            workflow_step_id: None,
        },
    )
    .await?;
    let run_id = Uuid::parse_str(&started.value.id).map_err(|error| {
        tracing::error!(%error, "procedures.ingest_sop: parse the authoring run id");
        ActionError::internal()
    })?;
    // Last: the key, the board, its lane and the authoring process have all been claimed or
    // checked above, and a concurrent intake of the same key waits on this one's asset row.
    if let Some(store_id) = input.strata_store_id {
        let (_, knowledge_pack_ref) = submit_to_strata(
            &mut *tx,
            ctx,
            &job.title,
            &input.source_key,
            &bytes,
            &media_type,
            store_id,
        )
        .await?;
        record_strata_facts_tx(
            &mut *tx,
            ctx,
            source_asset_id,
            json!({"knowledge_pack_ref": knowledge_pack_ref}),
        )
        .await?;
    }
    Ok(IngestQueuedOut {
        source_asset_id,
        run_id,
        state: "queued".to_owned(),
    })
}

/// The lane the intake card is born on: the named project's board, or the tenant's system desk.
struct IntakeLane {
    board_id: Uuid,
    list_id: Uuid,
}

/// Resolve the intake lane, creating the tenant's system desk the first time it is needed.
async fn intake_lane_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    project_id: Option<Uuid>,
) -> Result<IntakeLane, ActionError> {
    let project_id = match project_id {
        Some(project_id) => project_id,
        None => ensure_intake_project_tx(&mut *tx, tenant).await?,
    };
    let board = store::board::list_boards_tx(&mut *tx, tenant, project_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "read the intake project's boards");
            ActionError::internal()
        })?
        .into_iter()
        .next()
        .ok_or_else(|| {
            ActionError::new(
                409,
                "intake_board_missing",
                "the intake's project has no board; create one before recording an SOP",
            )
        })?;
    let list_id = store::list::first_list_id_tx(&mut *tx, tenant, board.id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "read the intake board's first lane");
            ActionError::internal()
        })?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "intake_lane_missing",
                "the intake's board has no lane; create one before recording an SOP",
            )
        })?;
    Ok(IntakeLane {
        board_id: board.id,
        list_id,
    })
}

/// Find or create the tenant's system intake project and its standard board.
///
/// The project key is unique per tenant and the store's ensure is `ON CONFLICT DO NOTHING`, so two
/// concurrent intakes converge on one desk; the board is repaired lane by lane by the store's own
/// idempotent helper.
async fn ensure_intake_project_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
) -> Result<Uuid, ActionError> {
    let mut new = store::project::NewProject::new(INTAKE_PROJECT_KEY, "Procedure intake");
    new.description = "The tenant's system desk for SOP conversion runs: every \
        `procedures.ingest_sop` that names no project records its intake card and starts its \
        authoring run here."
        .to_owned();
    new.project_type_code = Some("meta_procedure".to_owned());
    new.meta = json!({"system": "procedure-intake"});
    let project = store::project::ensure_project_tx(&mut *tx, tenant, &new)
        .await
        .map_err(|error| {
            tracing::error!(%error, "ensure the tenant's intake project");
            ActionError::internal()
        })?;
    let template = conveyor_domain::Code::parse(store::board::DEFAULT_TEMPLATE_CODE)
        .map_err(|_| ActionError::internal())?;
    let kinds = store::board::template_lanes_tx(&mut *tx, tenant, &template)
        .await
        .map_err(|error| {
            tracing::error!(%error, "read the standard board template");
            ActionError::internal()
        })?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "board_template_missing",
                "the tenant has no active `standard` board template; run `conveyor migrate --seed`",
            )
        })?;
    store::board::ensure_board_from_template_tx(
        &mut *tx,
        tenant,
        project.id,
        store::board::DEFAULT_BOARD_NAME,
        &kinds,
        json!({}),
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "ensure the intake board");
        ActionError::internal()
    })?;
    Ok(project.id)
}

/// Ensure the intake card type exists in this tenant (created on first use, race-safe).
async fn ensure_intake_card_type_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
) -> Result<(), ActionError> {
    let code =
        conveyor_domain::Code::parse(INTAKE_CARD_TYPE).map_err(|_| ActionError::internal())?;
    store::board::ensure_card_type_tx(
        &mut *tx,
        tenant,
        &store::board::NewCardType::new(code, "Procedure intake"),
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "ensure the intake card type");
        ActionError::internal()
    })
}

/// Open the one intake card the conversion's run executes on.
async fn open_intake_card(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    lane: &IntakeLane,
    title: &str,
    source_asset_id: Uuid,
    job: &IngestJobIn,
) -> Result<Uuid, ActionError> {
    let created = crate::board::cards::cards_create(
        &mut *tx,
        ctx.clone(),
        crate::board::views::CardCreateIn {
            board_id: lane.board_id,
            list_id: lane.list_id,
            name: format!("SOP intake: {title}"),
            description: Some(format!(
                "One recorded SOP source ({source_asset_id}) awaiting conversion by the \
                 published authoring process `{AUTHORING_PROCESS_KEY}`. The drafts it lands stay \
                 unpublished; publishing them is `processes.publish`'s human gate."
            )),
            card_type_code: INTAKE_CARD_TYPE.to_owned(),
            due_at: None,
            start_at: None,
            parent_card_id: None,
            job_binding_id: None,
            feature_id: None,
            meta: Some(json!({
                "source_asset_id": source_asset_id.to_string(),
                "process_key": job.process_key,
                "opened_by": "procedures.ingest_sop",
            })),
            trace_link: None,
            internal_coach_card: false,
            internal_system_card: true,
        },
    )
    .await?;
    Uuid::parse_str(&created.value.id).map_err(|error| {
        tracing::error!(%error, "parse the intake card id");
        ActionError::internal()
    })
}

/// The authoring run's one computed step: the recorded intake job, converted.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ConvertSourceIn {
    /// The job `procedures.ingest_sop` recorded on the run (`run.inputs.job`).
    pub job: IngestJobIn,
}

/// Convert one recorded SOP source — the published `procedure.author` process's computed step.
///
/// The process, not a bespoke worker arm, drives this: the step's job retries a converter failure
/// under the same idempotency key, and the intake recorded the source before the run started.
#[crate::action(
    name = "procedures.convert_source",
    version = 1,
    kind = "internal",
    scopes = ["processes:write"],
    idempotent = true,
    timeout_ms = 300_000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn procedures_convert_source(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ConvertSourceIn,
) -> Result<HandlerOutput<IngestOut>, ActionError> {
    let out = run_ingest_job(&mut *tx, ctx.tenant, input.job)
        .await
        .map_err(|error| {
            if !error.retryable {
                return error.error;
            }
            // The step executor classifies a 5xx as a retryable step failure: the `process.step`
            // job re-invokes this action under the same key (its own attempt budget), and the
            // derivation check makes the retry land the drafts exactly once. A 4xx would be
            // recorded as a failed step and end the run instead.
            ActionError::new(503, "procedure.convert_retryable", error.error.detail)
        })?;
    Ok(HandlerOutput::ok(out))
}

/// Run one queued conversion: decode, convert, and land the draft set unpublished.
///
/// The source asset is already recorded by the action; this job NEVER creates it. That split is
/// what makes a converter failure recoverable: the source row stands and the job row is
/// retried, so the drafts land on the attempt that converts.
pub async fn run_ingest_job(
    tx: &mut PgConnection,
    tenant: TenantId,
    input: IngestJobIn,
) -> Result<IngestOut, IngestJobError> {
    // A retry whose success ack was lost finds this asset's derivation already committed (the
    // conversion is one transaction): every draft landed, so return them instead of re-creating
    // — `create_derived_drafts` would dead-letter the job on `DraftExists`. Checked before the
    // converter so a retry never re-buys the model call.
    let existing =
        store::process::get_derived_drafts_by_source_tx(&mut *tx, tenant, input.source_asset_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "read the source's existing derivation");
                IngestJobError::retryable(ActionError::internal())
            })?;
    if let Some(existing) = existing {
        return Ok(IngestOut {
            source_asset_id: input.source_asset_id,
            procedure_id: existing.procedure_id,
            process_id: Some(existing.process_id),
            steps: existing.steps,
            converter_version: existing.converter_version,
            knowledge_pack_ref: existing.knowledge_pack_ref,
            // The first attempt also committed these; their ids are not re-read here.
            capability_id: None,
            agent_id: None,
            job_id: None,
        });
    }
    let (bytes, media_type) = decode_source(&input.source)?;
    let content_base64 = if input.source.content_base64.is_some() {
        Some(base64::engine::general_purpose::STANDARD.encode(&bytes))
    } else {
        None
    };
    let draft = crate::integrations::convert::convert(
        &mut *tx,
        tenant,
        &ConvertRequest {
            title: &input.title,
            kind: &input.source.kind,
            media_type: &media_type,
            content_base64: content_base64.as_deref(),
            text: input.source.text.as_deref(),
            url: input.source.url.as_deref(),
            model: input.model.as_deref(),
        },
    )
    .await
    .map_err(IngestJobError::retryable)?;
    let steps = model_steps(&draft).map_err(IngestJobError::permanent)?;
    if steps.is_empty() {
        return Err(IngestJobError::permanent(ActionError::new(
            422,
            "converter.invalid",
            "the conversion produced no steps",
        )));
    }
    // §11.6 item 3: the conversion names the operations it would use; record them on the source
    // so `procedures.validate` reads the request the draft carried. The list is a REQUEST — a
    // published toolkit resolves it, a missing one becomes a tool-request card, and nothing is
    // granted here.
    let record = store::governance::get_asset_record_tx(&mut *tx, tenant, input.source_asset_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "read the source asset for its tool request");
            IngestJobError::permanent(ActionError::internal())
        })?
        .ok_or_else(|| {
            IngestJobError::permanent(ActionError::new(
                422,
                "source.missing",
                format!(
                    "the source asset {} no longer exists",
                    input.source_asset_id
                ),
            ))
        })?;
    // The intake recorded the pack on the source once strata accepted the document.
    let knowledge_pack_ref = record.meta["knowledge_pack_ref"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    let mut meta = record.meta.clone();
    if let Some(object) = meta.as_object_mut() {
        object.insert(
            "requested_tools".to_owned(),
            json!(draft.requested_tools.clone()),
        );
    }
    store::governance::update_asset_tx(
        &mut *tx,
        tenant,
        input.source_asset_id,
        record.version,
        &store::governance::AssetPatch {
            key: None,
            title: None,
            body: None,
            project_id: None,
            owner_user_id: None,
            phase_code: None,
            acceptance: None,
            links: None,
            lens: None,
            meta: Some(meta),
        },
        Some(input.actor_id),
    )
    .await
    .map_err(|error| match error {
        // A reviewer edited the source between this job's read and its write. The write is
        // locked against the caller's `version`, so nothing was lost; a retry re-reads and
        // records the tool request on the new version.
        store::governance::GovernanceStoreError::VersionMismatch { .. } => {
            tracing::warn!(%error, "the source moved while recording its tool request");
            IngestJobError::retryable(ActionError::new(
                409,
                "source.conflict",
                "the source was edited while its conversion recorded the tool request",
            ))
        }
        other => {
            tracing::error!(%other, "record the conversion's tool request on the source");
            IngestJobError::permanent(ActionError::internal())
        }
    })?;
    let init =
        conveyor_domain::pddl::parse_state("pddl_init", &json!(draft.init)).map_err(|error| {
            IngestJobError::permanent(invalid("draft.init", "invalid_value", error.detail))
        })?;
    let init = conveyor_domain::pddl::state_json(&init);
    let (procedure_id, process_id) = create_derived_drafts(
        &mut *tx,
        tenant,
        input.actor_id,
        &input.title,
        &input.process_key,
        input.source_asset_id,
        &knowledge_pack_ref,
        PROSE_CONVERTER,
        &draft.domain,
        &init,
        &[],
        &steps,
        true,
    )
    .await?;
    // The prose converter always derives a process; `None` here is an invariant breach.
    let process_id = process_id.ok_or_else(ActionError::internal)?;

    // §11.6 item 3 — a requested operation with no published tool opens a tool-request card for
    // a development job. The SOP itself grants nothing: the derived agent's `allowed_actions`
    // stays empty, and the request is a card, never a grant.
    let step_refs: Vec<Value> = steps
        .iter()
        .enumerate()
        .map(|(index, step)| {
            json!({
                "position": index + 1,
                "action": step.action,
                "action_text": step.action_text,
            })
        })
        .collect();
    let _tool_requests = open_missing_tool_requests(
        &mut *tx,
        tenant,
        input.actor_id,
        &input.actor_kind,
        &ToolRequestContext {
            project_id: input.project_id,
            source_asset_id: input.source_asset_id,
            process_id,
            process_key: &input.process_key,
        },
        &draft.requested_tools,
        &step_refs,
    )
    .await?;

    // The design-reuse drafts (P1.4): capability, agent and job, all unpublished. The agent's
    // allowed_actions is EMPTY — an SOP cannot grant a tool (P5.2).
    let capability_id = match draft.capability.as_ref() {
        Some(capability) => Some(
            store::capability::create_capability_tx(
                &mut *tx,
                tenant,
                &store::capability::NewCapability {
                    portfolio_id: None,
                    parent_id: None,
                    domain_id: None,
                    action_patterns: Vec::new(),
                    code: capability.code.clone(),
                    label: capability.label.clone(),
                    description: capability.description.clone(),
                    status: "draft".to_owned(),
                    meta: json!({"source_asset_id": input.source_asset_id}),
                },
            )
            .await
            .map_err(|error| {
                tracing::error!(%error, "create the derived capability draft");
                ActionError::internal()
            })?
            .id,
        ),
        None => None,
    };
    let agent_id = match (draft.agent.as_ref(), capability_id) {
        (Some(agent), Some(capability_id)) => Some(
            store::capability::create_agent_tx(
                &mut *tx,
                tenant,
                &store::capability::NewAgent {
                    capability_id,
                    key: agent.key.clone(),
                    status: "draft".to_owned(),
                    // The column is NOT NULL with a non-blank CHECK and the SOP names no model:
                    // the estate default the ladder's seed uses is recorded, so a reviewer sees
                    // what the draft would run on rather than an empty cell.
                    model_ref: if agent.model_ref.trim().is_empty() {
                        "jev-latest".to_owned()
                    } else {
                        agent.model_ref.clone()
                    },
                    prompt_ref: None,
                    params: json!({}),
                    allowed_actions: Vec::new(),
                    max_iterations: 1,
                    timeout_secs: 60,
                },
            )
            .await
            .map_err(|error| {
                tracing::error!(%error, "create the derived agent draft");
                ActionError::internal()
            })?
            .id,
        ),
        _ => None,
    };
    let job_id = match (draft.job.as_ref(), input.industry_id, input.department_id) {
        (Some(job), Some(industry_id), Some(department_id)) => Some(
            store::organisation::job_create_tx(
                &mut *tx,
                tenant,
                &store::organisation::NewJob {
                    job_key: job.job_key.clone(),
                    industry_id,
                    family: job.family.clone(),
                    title: job.title.clone(),
                    status: "draft".to_owned(),
                    definition: json!({}),
                    meta: json!({"source_asset_id": input.source_asset_id}),
                    departments: vec![store::organisation::PlacementIn {
                        department_id,
                        ordinal: 1,
                        is_primary: true,
                    }],
                },
            )
            .await
            .map_err(|error| {
                tracing::error!(%error, "create the derived job draft");
                ActionError::internal()
            })?
            .id,
        ),
        _ => None,
    };

    Ok(IngestOut {
        source_asset_id: input.source_asset_id,
        procedure_id,
        process_id: Some(process_id),
        steps: steps.len(),
        converter_version: PROSE_CONVERTER.to_owned(),
        knowledge_pack_ref,
        capability_id,
        agent_id,
        job_id,
    })
}

/// Ingest a batch of SOPs: N queued conversions with per-item results, never a publish (§5.6).
///
/// A batch never publishes itself: every item is recorded and queued exactly as a single
/// `procedures.ingest_sop` is, the conversion runs as a `procedure.ingest` job, and the answer's
/// `published` is always zero. Each item runs on its own savepoint, so a refused item leaves no
/// partial rows behind while the items before it stand.
#[crate::action(
    name = "procedures.ingest_batch",
    version = 1,
    kind = "internal",
    scopes = ["processes:write"],
    idempotent = false,
    timeout_ms = 600_000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn procedures_ingest_batch(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IngestBatchIn,
) -> Result<HandlerOutput<IngestBatchOut>, ActionError> {
    if input.items.is_empty() {
        return Err(invalid(
            "items",
            "required",
            "a batch carries at least one source",
        ));
    }
    if input.items.len() > MAX_BATCH_ITEMS {
        return Err(invalid(
            "items",
            "invalid_value",
            format!("a batch carries at most {MAX_BATCH_ITEMS} sources"),
        ));
    }
    let mut items = Vec::with_capacity(input.items.len());
    for (index, item) in input.items.into_iter().enumerate() {
        // A savepoint, not a second transaction: the handler is already inside the
        // invocation's transaction, and `Connection::begin` nests as `SAVEPOINT` on an active
        // one (the catalogue import's dry run is the precedent). A refused item rolls back
        // alone and the outer transaction stays usable for the items that follow.
        let mut savepoint = tx.begin().await.map_err(|error| {
            tracing::error!(%error, "begin a batch item's savepoint");
            ActionError::internal()
        })?;
        match ingest_sop_enqueue_tx(&mut savepoint, &ctx, item).await {
            Ok(draft) => {
                savepoint.commit().await.map_err(|error| {
                    tracing::error!(%error, "commit a batch item");
                    ActionError::internal()
                })?;
                items.push(IngestBatchItemOut {
                    index,
                    outcome: "queued".to_owned(),
                    draft: Some(draft),
                    refusal: None,
                });
            }
            Err(error) => {
                savepoint.rollback().await.map_err(|error| {
                    tracing::error!(%error, "roll back a refused batch item");
                    ActionError::internal()
                })?;
                items.push(IngestBatchItemOut {
                    index,
                    outcome: "refused".to_owned(),
                    draft: None,
                    refusal: Some(format!("{}: {}", error.code, error.detail)),
                });
            }
        }
    }
    let drafted = items.iter().filter(|item| item.outcome == "queued").count();
    Ok(HandlerOutput::created(IngestBatchOut {
        drafted,
        refused: items.len() - drafted,
        published: 0,
        items,
    }))
}

/// Which process-document reader converts a source kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ProcessFormat {
    Bpmn,
    Drawio,
    Visio,
}

impl ProcessFormat {
    fn converter_version(self) -> &'static str {
        match self {
            Self::Bpmn => BPMN_CONVERTER,
            Self::Drawio => DRAWIO_CONVERTER,
            Self::Visio => VISIO_CONVERTER,
        }
    }

    fn parse(self, bytes: &[u8]) -> Result<crate::procedure::convert::ProcessDraft, String> {
        match self {
            Self::Bpmn => {
                crate::procedure::convert::bpmn::parse(bytes).map_err(|error| error.detail)
            }
            Self::Drawio => {
                crate::procedure::convert::drawio::parse(bytes).map_err(|error| error.detail)
            }
            Self::Visio => {
                crate::procedure::convert::visio::parse(bytes).map_err(|error| error.detail)
            }
        }
    }
}

fn process_format(kind: &str) -> Result<ProcessFormat, ActionError> {
    match kind.trim().to_ascii_lowercase().as_str() {
        "bpmn" => Ok(ProcessFormat::Bpmn),
        "drawio" | "draw.io" | "draw_io" | "mxfile" => Ok(ProcessFormat::Drawio),
        "vsdx" | "visio" | "visio-vsdx" | "vsd" => Ok(ProcessFormat::Visio),
        other => Err(ActionError::new(
            422,
            "converter.invalid",
            format!("unsupported process diagram source kind {other:?}; use bpmn, drawio or vsdx"),
        )),
    }
}

/// Record the governed source of a diagram the converter refused, in its own committed
/// transaction: the refusal rolls the caller's back, and the source must stand with no draft row.
/// A direct handler context with no pool falls back to the caller's transaction.
async fn record_refused_source(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    input: &IngestProcessIn,
    meta: Value,
) -> Result<Uuid, ActionError> {
    if let Some(pool) = ctx.pool.as_ref() {
        let mut side = store::begin_scoped(pool, ctx.tenant)
            .await
            .map_err(|error| {
                tracing::error!(%error, "begin the process source transaction");
                ActionError::internal()
            })?;
        match create_source_asset(
            &mut side,
            ctx.tenant,
            ctx.actor_id,
            &input.title,
            &input.source_key,
            input.project_id,
            meta,
        )
        .await
        {
            Ok(id) => {
                side.commit().await.map_err(|error| {
                    tracing::error!(%error, "commit the process source asset");
                    ActionError::internal()
                })?;
                Ok(id)
            }
            Err(error) => {
                let _ = side.rollback().await;
                Err(error)
            }
        }
    } else {
        create_source_asset(
            &mut *tx,
            ctx.tenant,
            ctx.actor_id,
            &input.title,
            &input.source_key,
            input.project_id,
            meta,
        )
        .await
    }
}

/// A diagram read into canonical steps.
struct ConvertedDiagram {
    steps: Vec<DraftStep>,
    /// What the conversion could not carry, for the source and the draft.
    notes: Vec<String>,
    /// Whether an executable process can be derived, or only the SOP (#1639).
    derive_process: bool,
}

/// Read a diagram into canonical steps. Pure: it writes nothing and calls nobody.
fn convert_diagram(format: ProcessFormat, bytes: &[u8]) -> Result<ConvertedDiagram, ActionError> {
    let draft = format.parse(bytes).map_err(|detail| {
        ActionError::new(
            422,
            "converter.invalid",
            format!("the diagram could not be read: {detail}"),
        )
    })?;
    // The converter's route targets name element ids; the frozen step table is keyed by
    // position, so the two maps resolve them here, once, from the same ordered draft.
    let positions: std::collections::HashMap<&str, i32> = draft
        .steps
        .iter()
        .enumerate()
        .map(|(index, step)| {
            (
                step.action_text.as_str(),
                i32::try_from(index + 1).unwrap_or(i32::MAX),
            )
        })
        .collect();
    let ends: std::collections::HashMap<&str, &str> = draft
        .ends
        .iter()
        .map(|end| {
            let name = if end.name.is_empty() {
                end.id.as_str()
            } else {
                end.name.as_str()
            };
            (end.id.as_str(), name)
        })
        .collect();
    let steps: Vec<DraftStep> = draft
        .steps
        .iter()
        .map(|step| {
            let is_gate = step.kind == "gate";
            DraftStep {
                kind: step.kind.to_owned(),
                action: String::new(),
                // The element's readable name, with the id only when the diagram has none: the
                // step table and the SOP judge must name what the diagram names.
                action_text: step.name.clone(),
                // A gateway is the runtime's authorisation point (actor `system`); an activity
                // names a person's work, not an agent: the tenant maps it to a real action before
                // the draft can publish.
                actor: Some(if is_gate { "system" } else { "human" }.to_owned()),
                preconditions: Vec::new(),
                effects: json!({"add": [], "delete": []}),
                routing: routing_value(step, &positions, &ends),
            }
        })
        .collect();
    if steps.is_empty() {
        return Err(ActionError::new(
            422,
            "converter.invalid",
            "the diagram carries no activities",
        ));
    }
    let mut notes = draft.notes.clone();
    // The conversion derives a process only when every activity names an executable step. A
    // diagram of human tasks is the human contract, and the record says so; a diagram with
    // automatable activities but no executable step gets the neutral record instead (#1639).
    let derive_process = derives_process(&steps);
    if !derive_process {
        let human_only = draft
            .steps
            .iter()
            .all(|step| step.kind == "gate" || step.human);
        notes.push(if human_only {
            "human lifecycle: no activity names an executable action; the procedure is the human \
             contract and no process is derived"
                .to_owned()
        } else {
            "no executable step: no activity names a registered action; no process is derived"
                .to_owned()
        });
    }
    Ok(ConvertedDiagram {
        steps,
        notes,
        derive_process,
    })
}

/// Ingest a BPMN 2.0, draw.io or Visio diagram as a draft process.
#[crate::action(
    name = "procedures.ingest_process",
    version = 1,
    kind = "internal",
    scopes = ["processes:write"],
    idempotent = false,
    timeout_ms = 60_000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn procedures_ingest_process(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IngestProcessIn,
) -> Result<HandlerOutput<IngestOut>, ActionError> {
    if input.title.trim().is_empty() || input.process_key.trim().is_empty() {
        return Err(invalid("title", "required", "must not be empty"));
    }
    if input.source_key.trim().is_empty() {
        return Err(invalid("source_key", "required", "must not be empty"));
    }
    let (bytes, media_type) = decode_source(&input.source)?;
    let format = process_format(&input.source.kind);
    let converter_version = format
        .as_ref()
        .map(|format| format.converter_version())
        .unwrap_or("unsupported");
    let mut meta = json!({
        "source_kind": input.source.kind,
        "media_type": media_type,
        "filename": input.source.filename,
        "sha256": sha256_hex(&bytes),
        "converter_version": converter_version,
        "knowledge_pack_ref": "",
    });
    let converted = match format.and_then(|format| convert_diagram(format, &bytes)) {
        Ok(converted) => converted,
        Err(refusal) => {
            record_refused_source(&mut *tx, &ctx, &input, meta).await?;
            return Err(refusal);
        }
    };
    // The source of record states what the conversion could not carry.
    meta["converter_notes"] = json!(converted.notes);
    let source_asset_id = create_source_asset(
        &mut *tx,
        ctx.tenant,
        ctx.actor_id,
        &input.title,
        &input.source_key,
        input.project_id,
        meta,
    )
    .await?;
    let (procedure_id, process_id) = create_derived_drafts(
        &mut *tx,
        ctx.tenant,
        ctx.actor_id,
        &input.title,
        &input.process_key,
        source_asset_id,
        "",
        converter_version,
        "",
        &json!([]),
        &converted.notes,
        &converted.steps,
        converted.derive_process,
    )
    .await?;
    // Last: a taken source key and an existing draft have refused by now.
    let mut knowledge_pack_ref = String::new();
    if let Some(store_id) = input.strata_store_id {
        (_, knowledge_pack_ref) = submit_to_strata(
            &mut *tx,
            &ctx,
            &input.title,
            &input.source_key,
            &bytes,
            &media_type,
            store_id,
        )
        .await?;
        record_strata_facts_tx(
            &mut *tx,
            &ctx,
            source_asset_id,
            json!({"knowledge_pack_ref": knowledge_pack_ref}),
        )
        .await?;
        store::procedure::set_derived_pack_ref_tx(
            &mut *tx,
            ctx.tenant,
            source_asset_id,
            &knowledge_pack_ref,
        )
        .await
        .map_err(|error| {
            tracing::error!(%error, "record the knowledge pack on the derived drafts");
            ActionError::internal()
        })?;
    }
    Ok(HandlerOutput::created(IngestOut {
        source_asset_id,
        procedure_id,
        process_id,
        steps: converted.steps.len(),
        converter_version: converter_version.to_owned(),
        knowledge_pack_ref,
        capability_id: None,
        agent_id: None,
        job_id: None,
    }))
}

/// Ingest an RDF/OWL/Turtle document as a strata knowledge pack.
#[crate::action(
    name = "procedures.ingest_rdf",
    version = 1,
    kind = "internal",
    scopes = ["processes:write"],
    idempotent = false,
    timeout_ms = 60_000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn procedures_ingest_rdf(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IngestRdfIn,
) -> Result<HandlerOutput<IngestRdfOut>, ActionError> {
    if input.title.trim().is_empty() || input.source_key.trim().is_empty() {
        return Err(invalid("title", "required", "must not be empty"));
    }
    let (bytes, media_type) = decode_source(&input.source)?;
    let meta = json!({
        "source_kind": input.source.kind,
        "media_type": media_type,
        "filename": input.source.filename,
        "sha256": sha256_hex(&bytes),
    });
    let source_asset_id = create_source_asset(
        &mut *tx,
        ctx.tenant,
        ctx.actor_id,
        &input.title,
        &input.source_key,
        input.project_id,
        meta,
    )
    .await?;
    let (document_id, knowledge_pack_ref) = submit_to_strata(
        &mut *tx,
        &ctx,
        &input.title,
        &input.source_key,
        &bytes,
        &media_type,
        input.strata_store_id,
    )
    .await?;
    record_strata_facts_tx(
        &mut *tx,
        &ctx,
        source_asset_id,
        json!({"document_id": document_id, "knowledge_pack_ref": knowledge_pack_ref}),
    )
    .await?;
    Ok(HandlerOutput::created(IngestRdfOut {
        source_asset_id,
        document_id,
        knowledge_pack_ref,
    }))
}

// ── the governed tool-request path (§11.6 item 3) ───────────────────────────────────────

/// The card type a tool request opens (`seed/catalogue.json`).
pub const TOOL_REQUEST_CARD_TYPE: &str = "tool_request";

/// The idempotency key one request is found by: one card per operation and procedure.
fn tool_request_key(tool: &str, process_id: Uuid) -> String {
    format!("{tool}@{process_id}")
}

/// One requested operation's resolution against the published catalogue.
struct ToolResolution {
    /// The operation the SOP asked for, as the draft named it.
    tool: String,
    /// The published tool that satisfies it, when one exists.
    published: Option<store::tool_authoring::PublishedTool>,
}

/// Resolve every requested operation by canonical name (`<toolkit>.<tool>`) or bare key.
async fn resolve_tool_requests(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    requested: &[String],
) -> Result<Vec<ToolResolution>, ActionError> {
    let mut out = Vec::with_capacity(requested.len());
    for tool in requested {
        let published = store::tool_authoring::published_tool_for_tx(&mut *tx, tenant, tool)
            .await
            .map_err(|error| {
                tracing::error!(%error, "resolve the requested tool");
                ActionError::internal()
            })?;
        out.push(ToolResolution {
            tool: tool.clone(),
            published,
        });
    }
    Ok(out)
}

/// The card carrying each open request, in resolution order. A read: `validate` never writes.
async fn tool_request_cards(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    project_id: Option<Uuid>,
    process_id: Uuid,
    resolutions: &[ToolResolution],
) -> Result<Vec<Option<Uuid>>, ActionError> {
    let Some(lane) = tool_request_lane(&mut *tx, tenant, project_id).await? else {
        return Ok(vec![None; resolutions.len()]);
    };
    let mut cards = Vec::with_capacity(resolutions.len());
    for resolution in resolutions {
        let card = store::card::find_live_card_by_meta_tx(
            &mut *tx,
            tenant,
            lane.board_id,
            "tool_request",
            &tool_request_key(&resolution.tool, process_id),
        )
        .await
        .map_err(|error| {
            tracing::error!(%error, "read the tool-request card");
            ActionError::internal()
        })?;
        cards.push(card.map(|record| record.card.id));
    }
    Ok(cards)
}

/// The two check lines: what is bound to a published version, and what is still open.
fn resolution_checks(
    resolutions: &[ToolResolution],
    cards: &[Option<Uuid>],
) -> (Vec<String>, Vec<String>) {
    let mut bound = Vec::new();
    let mut open = Vec::new();
    for (resolution, card) in resolutions.iter().zip(cards.iter()) {
        match &resolution.published {
            Some(found) => bound.push(format!(
                "{} -> {} v{}",
                resolution.tool,
                found.canonical_name(),
                found.toolkit_version
            )),
            None => open.push(match card {
                Some(id) => format!("{} (card {id})", resolution.tool),
                None => format!("{} (no card)", resolution.tool),
            }),
        }
    }
    (bound, open)
}

/// The facts a tool-request card records about the procedure that needs the operation.
struct ToolRequestContext<'a> {
    /// The project whose board carries the request, when the source names one.
    project_id: Option<Uuid>,
    /// The `sop_source` asset the draft came from.
    source_asset_id: Uuid,
    /// The draft procedure.
    process_id: Uuid,
    /// Its key, for the card's name and meta.
    process_key: &'a str,
}

/// The board lane that carries a project's tool requests: its first board, first lane.
struct ToolRequestLane {
    board_id: Uuid,
    list_id: Uuid,
}

/// Resolve the lane a tool-request card is born in. No project (or no board, or no lane) means
/// the request cannot be carried as a card; the caller says so rather than inventing a board.
async fn tool_request_lane(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    project_id: Option<Uuid>,
) -> Result<Option<ToolRequestLane>, ActionError> {
    let Some(project_id) = project_id else {
        return Ok(None);
    };
    let boards = store::board::list_boards_tx(&mut *tx, tenant, project_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "read the project's boards");
            ActionError::internal()
        })?;
    let Some(board) = boards.first() else {
        return Ok(None);
    };
    let list_id = store::list::first_list_id_tx(&mut *tx, tenant, board.id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "read the board's first lane");
            ActionError::internal()
        })?;
    Ok(list_id.map(|list_id| ToolRequestLane {
        board_id: board.id,
        list_id,
    }))
}

/// Open a `tool_request` card naming the operation, the procedure and its steps (§11.6 item 3).
///
/// Idempotent by the request key: one live card per operation and procedure, so a re-ingest or a
/// second validation does not multiply the queue.
async fn open_tool_request_card(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    lane: &ToolRequestLane,
    request: &ToolRequestContext<'_>,
    tool: &str,
    steps: &[Value],
) -> Result<Option<Uuid>, ActionError> {
    let key = tool_request_key(tool, request.process_id);
    if let Some(existing) = store::card::find_live_card_by_meta_tx(
        &mut *tx,
        ctx.tenant,
        lane.board_id,
        "tool_request",
        &key,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "read the existing tool-request card");
        ActionError::internal()
    })? {
        return Ok(Some(existing.card.id));
    }
    let created = crate::board::cards::cards_create(
        &mut *tx,
        ctx.clone(),
        crate::board::views::CardCreateIn {
            board_id: lane.board_id,
            list_id: lane.list_id,
            name: format!("Tool request: {tool}"),
            description: Some(format!(
                "Procedure {} needs operation {tool} and no published tool provides \
                 it. A development job implements it and publishes the toolkit version; the step \
                 then resolves to that immutable pin (SPEC_V2 §11.6 item 3). The SOP itself \
                 grants nothing.",
                request.process_key
            )),
            card_type_code: TOOL_REQUEST_CARD_TYPE.to_owned(),
            due_at: None,
            start_at: None,
            parent_card_id: None,
            job_binding_id: None,
            feature_id: None,
            meta: Some(json!({
                "tool_request": key,
                "tool": tool,
                "process_id": request.process_id.to_string(),
                "process_key": request.process_key,
                "source_asset_id": request.source_asset_id.to_string(),
                "steps": steps,
                "state": "open",
                "opened_by": "procedures.ingest_sop",
            })),
            trace_link: None,
            internal_coach_card: false,
            internal_system_card: true,
        },
    )
    .await?;
    Uuid::parse_str(&created.value.id)
        .map(Some)
        .map_err(|error| {
            tracing::error!(%error, "the created tool-request card id is not a uuid");
            ActionError::internal()
        })
}

/// The machine context a queued conversion opens its tool-request cards under: the requester's
/// id and kind, with the synthetic admin role the runtime's service contexts carry. `cards.create`
/// is called directly here (never through `invoke`), so the role is attribution, not
/// authorization — but the kind is preserved so a human intake's card keeps its `created_by`.
fn ingest_job_ctx(tenant: TenantId, actor_id: Uuid, actor_kind: &str) -> HandlerCtx {
    HandlerCtx {
        tenant,
        actor_id,
        actor_kind: actor_kind.to_owned(),
        role: Role::KataExecutor,
        policy: Default::default(),
        channel: None,
        surface: None,
        pool: None,
        request_id: None,
        depth: 0,
        version: None,
        if_match: None,
        action: "procedures.ingest_sop",
        app_key: "conveyor".to_owned(),
        approval_id: None,
        usage: None,
        build: crate::build::BuildIdentity::from_env(),
        sources: crate::sources::IntegrationSources::from_env(),
    }
}

/// Open a card for every requested operation with no published provider (the ingest-time write).
///
/// The request list comes from the converted draft; the step refs are the draft's steps so the
/// card names which steps wait on the operation.
async fn open_missing_tool_requests(
    tx: &mut PgConnection,
    tenant: TenantId,
    actor_id: Uuid,
    actor_kind: &str,
    request: &ToolRequestContext<'_>,
    requested: &[String],
    steps: &[Value],
) -> Result<Vec<Uuid>, ActionError> {
    let mut opened = Vec::new();
    if requested.is_empty() {
        return Ok(opened);
    }
    let Some(lane) = tool_request_lane(&mut *tx, tenant, request.project_id).await? else {
        return Ok(opened);
    };
    let ctx = ingest_job_ctx(tenant, actor_id, actor_kind);
    for resolution in resolve_tool_requests(&mut *tx, tenant, requested).await? {
        if resolution.published.is_some() {
            continue;
        }
        if let Some(id) =
            open_tool_request_card(&mut *tx, &ctx, &lane, request, &resolution.tool, steps).await?
        {
            opened.push(id);
        }
    }
    Ok(opened)
}

/// Validate a derived draft before its publication gate.
#[crate::action(
    name = "procedures.validate",
    version = 1,
    kind = "internal",
    scopes = ["processes:read"],
    idempotent = true,
    timeout_ms = 30_000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn procedures_validate(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ValidateIn,
) -> Result<ValidateOut, ActionError> {
    let process = store::process::get_process_tx(&mut *tx, ctx.tenant, input.process_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "read the draft to validate");
            ActionError::internal()
        })?
        .ok_or_else(|| ActionError::resource_not_found("process"))?;
    let steps = store::process::list_steps_tx(&mut *tx, ctx.tenant, process.id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "read the draft's steps");
            ActionError::internal()
        })?;
    let mut checks = Vec::new();
    for (index, step) in steps.iter().enumerate() {
        conveyor_domain::pddl::parse_preconditions("pddl_preconditions", &step.pddl_preconditions)
            .and_then(|_| conveyor_domain::pddl::parse_effects("pddl_effects", &step.pddl_effects))
            .map_err(|error| {
                ActionError::new(
                    422,
                    "pddl.invalid",
                    format!("step {}: {}", index + 1, error.detail),
                )
            })?;
        if step.procedure_id.is_none() {
            return Err(ActionError::new(
                422,
                "sop.unjudged_step",
                format!("step {} names no SOP judge", index + 1),
            ));
        }
    }
    checks.push(format!(
        "{} steps carry a SOP judge and valid PDDL",
        steps.len()
    ));

    // §11.6.3: the SOP may ASK for a tool. Intake records the request as a tool request; it is
    // never a grant, and it is no longer a refusal — the draft stays retryable until the tool is
    // published and the step is rebound. The agent's `allowed_actions` is empty by construction.
    if let Some(source_id) = process.source_asset_id {
        let asset = store::governance::get_asset_record_tx(&mut *tx, ctx.tenant, source_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "read the draft's source");
                ActionError::internal()
            })?
            .ok_or_else(|| {
                ActionError::new(
                    422,
                    "source.missing",
                    format!(
                        "the draft was derived from source {source_id}, which no longer exists"
                    ),
                )
            })?;
        let requested: Vec<String> = serde_json::from_value(
            asset
                .meta
                .get("requested_tools")
                .cloned()
                .unwrap_or_else(|| json!([])),
        )
        .unwrap_or_default();
        // §11.6 item 3 — a missing operation is a governed path, not a refusal. The SOP still
        // grants nothing (the agent's ceiling stays empty): each request either resolves to a
        // published toolkit version, which the step rebinds to, or is carried by a tool-request
        // card a development job works from. `procedures.validate` is therefore retryable after
        // a publication, and it is a read: it reports the resolution, it never writes.
        let resolutions = resolve_tool_requests(&mut *tx, ctx.tenant, &requested).await?;
        let cards = tool_request_cards(
            &mut *tx,
            ctx.tenant,
            asset.project_id,
            process.id,
            &resolutions,
        )
        .await?;
        let (bound, open) = resolution_checks(&resolutions, &cards);
        if bound.is_empty() && open.is_empty() {
            checks.push("the SOP requests no tool".to_owned());
        } else {
            if !bound.is_empty() {
                checks.push(format!(
                    "{} requested tool(s) bound to a published toolkit: {}",
                    bound.len(),
                    bound.join(", ")
                ));
            }
            if !open.is_empty() {
                checks.push(format!(
                    "{} tool request(s) open: {}",
                    open.len(),
                    open.join(", ")
                ));
            }
        }
        checks.push(format!("the source {source_id} is {:?}", asset.status));
    }
    if process.source_asset_id.is_none() {
        checks.push("the draft is hand-authored; no source review applies".to_owned());
    }
    Ok(ValidateOut {
        valid: true,
        checks,
    })
}

/// Review a `sop_source`: the human act every derived artifact waits for (T16 P5.1).
#[crate::action(
    name = "procedures.review_source",
    version = 1,
    kind = "internal",
    scopes = ["processes:write"],
    idempotent = false,
    timeout_ms = 30_000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn procedures_review_source(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ReviewSourceIn,
) -> Result<HandlerOutput<ReviewSourceOut>, ActionError> {
    // §5.6 / §5.4: the review gate is a person's act by default, and a tenant may declare a
    // non-human decider in its policy for this action. A decision that names a published
    // delegation is a rule act. This is the same admission the approval writer enforces
    // (`crates/store/src/approval.rs`: delegated -> policy -> refuse), applied here because a
    // source review writes the asset directly rather than a decision row.
    let mut decider = match ctx.actor_kind.as_str() {
        "agent" => DeciderKind::Agent,
        "service" => DeciderKind::Service,
        _ => DeciderKind::Human,
    };
    if let Some(reference) = input.delegation_ref {
        crate::programme::assert_delegation_ref(&mut *tx, ctx.tenant, reference).await?;
        decider = DeciderKind::Rule;
    }
    if decider != DeciderKind::Human {
        let allowed = input.delegation_ref.is_some()
            || store::approval_policy::allows_approver_kind(
                &mut *tx,
                ctx.tenant,
                "procedures.review_source",
                decider,
            )
            .await
            .map_err(|error| {
                tracing::error!(%error, "read the source-review policy");
                ActionError::internal()
            })?;
        if !allowed {
            return Err(ActionError::new(
                403,
                "source.review_gate_refused",
                format!(
                    "a source review is a person's act unless the tenant's policy for \
                     procedures.review_source names the decider kind ({:?} here), or the \
                     decision names a published delegation",
                    ctx.actor_kind
                ),
            ));
        }
    }
    let decision = input.decision.trim();
    if decision != "approve" && decision != "reject" {
        return Err(invalid(
            "decision",
            "invalid_value",
            "must be approve or reject",
        ));
    }
    let asset = store::governance::get_asset_record_tx(&mut *tx, ctx.tenant, input.asset_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "read the source to review");
            ActionError::internal()
        })?
        .ok_or_else(|| ActionError::resource_not_found("source"))?;
    if asset.kind != AssetKind::SopSource {
        return Err(ActionError::new(
            422,
            "source.not_sop",
            "the review applies to a sop_source asset",
        ));
    }
    if asset.owner_user_id == Some(ctx.actor_id) {
        return Err(ActionError::new(
            403,
            "source.self_review_forbidden",
            "the person who supplied the source cannot review it",
        ));
    }
    if decision == "approve" {
        // The lifecycle's legal path is draft -> in_review -> approved (the domain refuses a
        // direct draft -> approved). A review IS the in-review step: the reviewer is the person
        // the gate waited for, so both transitions happen in this one act.
        if asset.status == AssetStatus::Draft {
            store::governance::transition_asset_with_prior_tx(
                &mut *tx,
                ctx.tenant,
                asset.id,
                AssetStatus::InReview,
                Some(ctx.actor_id),
            )
            .await
            .map_err(|error| {
                tracing::error!(%error, "move the source to in-review");
                ActionError::internal()
            })?;
        }
        let (updated, _prior) = store::governance::transition_asset_with_prior_tx(
            &mut *tx,
            ctx.tenant,
            asset.id,
            AssetStatus::Approved,
            Some(ctx.actor_id),
        )
        .await
        .map_err(|error| {
            tracing::error!(%error, "approve the source");
            ActionError::internal()
        })?;
        // Who decided, and under what authority, is recorded on the source itself: the asset
        // carries no decision table, and the delegation a rule act names must be readable
        // afterwards (§5.4 "by naming its delegation").
        let mut patch = store::governance::AssetPatch::default();
        let mut meta = asset.meta.clone();
        if let Value::Object(map) = &mut meta {
            map.insert(
                "review".to_owned(),
                json!({
                    "by": ctx.actor_id,
                    "kind": decider.as_str(),
                    "delegation_ref": input.delegation_ref,
                }),
            );
        }
        patch.meta = Some(meta);
        let updated = store::governance::update_asset_tx(
            &mut *tx,
            ctx.tenant,
            updated.id,
            updated.version,
            &patch,
            Some(ctx.actor_id),
        )
        .await
        .map_err(|error| {
            tracing::error!(%error, "record the review on the source");
            ActionError::internal()
        })?;
        Ok(HandlerOutput::ok(ReviewSourceOut {
            asset_id: updated.id,
            status: updated.status.as_str().to_owned(),
        }))
    } else {
        // A rejection returns the asset to `draft` with the reason recorded on its meta; the
        // derived drafts stay unpublished and the event trail keeps the rejection.
        let mut patch = store::governance::AssetPatch::default();
        let mut meta = asset.meta.clone();
        if let Value::Object(map) = &mut meta {
            map.insert(
                "rejection".to_owned(),
                json!({"by": ctx.actor_id, "note": input.note}),
            );
        }
        patch.meta = Some(meta);
        let updated = store::governance::update_asset_tx(
            &mut *tx,
            ctx.tenant,
            asset.id,
            asset.version,
            &patch,
            Some(ctx.actor_id),
        )
        .await
        .map_err(|error| {
            tracing::error!(%error, "record the source rejection");
            ActionError::internal()
        })?;
        // `in_review -> draft` is the lifecycle's rejection edge; a draft that was rejected
        // before it ever entered review simply stays a draft with the reason recorded.
        if updated.status == AssetStatus::InReview {
            store::governance::transition_asset_with_prior_tx(
                &mut *tx,
                ctx.tenant,
                asset.id,
                AssetStatus::Draft,
                Some(ctx.actor_id),
            )
            .await
            .map_err(|error| {
                tracing::error!(%error, "return the rejected source to draft");
                ActionError::internal()
            })?;
        }
        Ok(HandlerOutput::ok(ReviewSourceOut {
            asset_id: updated.id,
            status: "draft".to_owned(),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::{DraftStep, derives_process};
    use serde_json::json;

    /// One draft step with the fields the derivation predicate reads.
    fn step(kind: &str, action: &str) -> DraftStep {
        DraftStep {
            kind: kind.to_owned(),
            action: action.to_owned(),
            action_text: String::new(),
            actor: None,
            preconditions: Vec::new(),
            effects: json!({"add": [], "delete": []}),
            routing: json!({}),
        }
    }

    /// #1639: the publishable branch of the conversion. A BPMN source cannot reach it today —
    /// the converter assigns no action — so the predicate is proved here and the record states
    /// the impossibility; a future action-bearing converter takes this branch.
    #[test]
    fn a_process_is_derived_only_when_every_activity_names_an_action() {
        assert!(derives_process(&[step("computed", "cards.get")]));
        assert!(derives_process(&[
            step("gate", ""),
            step("computed", "cards.get")
        ]));
        assert!(!derives_process(&[step("computed", "")]));
        assert!(!derives_process(&[step("gate", "")]));
    }
}
