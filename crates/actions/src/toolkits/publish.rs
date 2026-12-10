#![forbid(unsafe_code)]
//! `toolkits.publish` — the estate import wave (SPEC_V2 §11.2, §11.8; T14, #83).
//!
//! Publishing is idempotent by **content**, not by call: each manifest's content hash is stored
//! on the toolkit version it produced, so a second publish of unchanged manifests writes nothing
//! and returns `unchanged`. A changed manifest inserts the next `toolkit_version`; a published
//! row is never updated except for its status transition (`draft` → `published` → `retired`).
//!
//! The input schemas are copied from the live registry at publish time. That is the whole point:
//! the broker validates a call against `tool.input_schema`, so a hand-written copy would drift the
//! first time an action changed — and the drift would surface as a `422` on a legitimate call.

use conveyor_store as store;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;

use super::manifest::{self, ToolkitManifest};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::{Effect, FieldError};

/// One toolkit's outcome.
#[derive(Clone, Debug, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PublishedToolkit {
    /// The toolkit key.
    pub key: String,
    /// The version this publish created, advanced, or found current.
    pub toolkit_version: i64,
    /// The status the catalogue now carries.
    pub status: String,
    /// `created | version_bumped | status_changed | unchanged`.
    pub outcome: String,
}

/// The publish answer: one row per embedded toolkit.
#[derive(Clone, Debug, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ToolkitsPublishOut {
    /// Every toolkit the wave touched, in manifest order.
    pub toolkits: Vec<PublishedToolkit>,
}

/// `toolkits.publish` input.
#[derive(Clone, Debug, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ToolkitsPublishIn {
    /// An optional idempotency key: a second publish naming the same key returns the first
    /// response and writes no second wave (TOOL.12, #2168).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
}

#[crate::action(
    name = "toolkits.publish",
    version = 1,
    kind = "internal",
    scopes = ["tools:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn toolkits_publish(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ToolkitsPublishIn,
) -> Result<ToolkitsPublishOut, ActionError> {
    let key = input
        .idempotency_key
        .as_deref()
        .map(str::trim)
        .filter(|key| !key.is_empty());
    let request_hash = match key {
        Some(_) => conveyor_store::idempotency::request_hash(
            &serde_json::to_value(&input).map_err(ActionError::serialize)?,
        ),
        None => String::new(),
    };
    if let Some(key) = key
        && let Some(record) = store::tool::publication_by_key_tx(&mut *tx, ctx.tenant, key)
            .await
            .map_err(|error| {
                tracing::error!(%error, "publish: read the idempotency record");
                ActionError::internal()
            })?
    {
        return replay(record, &request_hash);
    }
    let manifests = manifest::manifests().map_err(|error| {
        tracing::error!(%error, "publish: the embedded toolkit manifests are invalid");
        ActionError::internal()
    })?;
    let mut out = Vec::with_capacity(manifests.len());
    for entry in manifests {
        out.push(publish_one(&mut *tx, ctx.clone(), entry).await?);
    }
    let out = ToolkitsPublishOut { toolkits: out };
    if let Some(key) = key {
        let response = serde_json::to_value(&out).map_err(ActionError::serialize)?;
        let record =
            store::tool::record_publication_tx(&mut *tx, ctx.tenant, key, &request_hash, &response)
                .await
                .map_err(|error| {
                    tracing::error!(%error, "publish: record the idempotency key");
                    ActionError::internal()
                })?;
        if record.response != response {
            return replay(record, &request_hash);
        }
    }
    Ok(out)
}

/// Answer a keyed publish from its stored record: the same key returns the first wave's
/// versions verbatim, and a different input under the same key is a typed conflict.
fn replay(
    record: store::tool::PublicationRecord,
    request_hash: &str,
) -> Result<ToolkitsPublishOut, ActionError> {
    if record.request_hash != request_hash {
        return Err(ActionError::idempotency(
            "the same idempotency key names a different publication input",
        ));
    }
    serde_json::from_value(record.response).map_err(|error| {
        tracing::error!(%error, "publish: the stored idempotency response is not a publication");
        ActionError::internal()
    })
}

async fn publish_one(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    entry: &ToolkitManifest,
) -> Result<PublishedToolkit, ActionError> {
    // Refuse before `latest_toolkit`: a refused contract must not write a version row.
    check_contract(entry)?;
    let hash = manifest::content_hash(entry);
    let latest = store::tool::latest_toolkit(&mut *tx, ctx.tenant, &entry.key)
        .await
        .map_err(|error| {
            tracing::error!(%error, toolkit = %entry.key, "publish: read the newest version");
            ActionError::internal()
        })?;

    let meta = json!({
        "content_hash": hash,
        "health_path": entry.health_path,
        // T7 (#958): the probe reads this to know an internal toolkit has no HTTP destination.
        "destination": entry.destination.as_deref().unwrap_or("external"),
    });

    match latest {
        None => {
            let version = 1;
            let id = insert_version(&mut *tx, ctx, entry, version, &meta).await?;
            let _ = id;
            Ok(PublishedToolkit {
                key: entry.key.clone(),
                toolkit_version: version,
                status: entry.status.clone(),
                outcome: "created".to_owned(),
            })
        }
        Some(current) => {
            let same_content = current
                .meta
                .get("content_hash")
                .and_then(Value::as_str)
                .is_some_and(|stored| stored == hash);
            if same_content {
                if current.status == entry.status {
                    return Ok(PublishedToolkit {
                        key: entry.key.clone(),
                        toolkit_version: current.toolkit_version,
                        status: current.status,
                        outcome: "unchanged".to_owned(),
                    });
                }
                store::tool::set_toolkit_status(&mut *tx, ctx.tenant, current.id, &entry.status)
                    .await
                    .map_err(|error| {
                        tracing::error!(%error, toolkit = %entry.key, "publish: move the status");
                        ActionError::internal()
                    })?;
                return Ok(PublishedToolkit {
                    key: entry.key.clone(),
                    toolkit_version: current.toolkit_version,
                    status: entry.status.clone(),
                    outcome: "status_changed".to_owned(),
                });
            }
            let version = current.toolkit_version + 1;
            insert_version(&mut *tx, ctx, entry, version, &meta).await?;
            Ok(PublishedToolkit {
                key: entry.key.clone(),
                toolkit_version: version,
                status: entry.status.clone(),
                outcome: "version_bumped".to_owned(),
            })
        }
    }
}

/// Refuse a write or destructive tool that does not declare its full contract.
///
/// The manifest parser has already checked the declaration's shape and that the verification
/// sibling is a read. This is the publication rule (SPEC_V2 §11.3, §11.6): a write without an
/// idempotency key or a read-back path cannot be published. The error names the tool; it is
/// returned before `latest_toolkit`, so no version row is written.
pub fn check_contract(entry: &ToolkitManifest) -> Result<(), ActionError> {
    for tool in &entry.tools {
        let Some(spec) = crate::registry::registry().get(tool.action.as_str()) else {
            continue;
        };
        if !matches!(spec.effect, Effect::Write | Effect::Destructive) {
            continue;
        }
        if tool.idempotency.as_deref() != Some("required") {
            return Err(ActionError::invalid_input(vec![FieldError {
                field: format!("tools[{}].idempotency", tool.key),
                code: "write_contract".to_owned(),
                detail: format!(
                    "{} is {} and must declare idempotency = \"required\"",
                    tool.key,
                    spec.effect.as_str()
                ),
            }]));
        }
        let Some(verification) = tool.verification.as_deref() else {
            return Err(ActionError::invalid_input(vec![FieldError {
                field: format!("tools[{}].verification", tool.key),
                code: "write_contract".to_owned(),
                detail: format!(
                    "{} is {} and must name a read-back tool",
                    tool.key,
                    spec.effect.as_str()
                ),
            }]));
        };
        let Some(sibling) = entry
            .tools
            .iter()
            .find(|candidate| candidate.key == verification)
        else {
            return Err(ActionError::invalid_input(vec![FieldError {
                field: format!("tools[{}].verification", tool.key),
                code: "write_contract".to_owned(),
                detail: format!("{verification:?} is not a tool in this toolkit"),
            }]));
        };
        let sibling_spec = crate::registry::registry().get(sibling.action.as_str());
        if !sibling_spec.is_some_and(|candidate| candidate.effect == Effect::Read) {
            return Err(ActionError::invalid_input(vec![FieldError {
                field: format!("tools[{}].verification", tool.key),
                code: "write_contract".to_owned(),
                detail: format!("{verification:?} is not a read-back tool"),
            }]));
        }
    }
    Ok(())
}

/// Insert one toolkit version and its tool rows, schemas taken from the registry.
async fn insert_version(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    entry: &ToolkitManifest,
    version: i64,
    meta: &Value,
) -> Result<uuid::Uuid, ActionError> {
    let id = store::tool::insert_toolkit(
        &mut *tx,
        ctx.tenant,
        &store::tool::NewToolkit {
            key: &entry.key,
            toolkit_version: version,
            title: &entry.title,
            service: &entry.service,
            auth_adapter: &entry.auth_adapter,
            licence_app: entry.licence_app.as_deref(),
            owner: &entry.owner,
            status: &entry.status,
            meta,
        },
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, toolkit = %entry.key, "publish: insert the toolkit version");
        ActionError::internal()
    })?;

    for tool in &entry.tools {
        // `manifests()` validated that this action exists and is external; a miss here would mean
        // the registry changed between validation and this loop, which cannot happen in one
        // process — so a miss is an internal error, not a caller's.
        let spec = crate::registry::registry().get(tool.action.as_str()).ok_or_else(|| {
            tracing::error!(action = %tool.action, "publish: the manifest names an absent action");
            ActionError::internal()
        })?;
        let schema = serde_json::to_value(spec.input_schema()).map_err(|error| {
            tracing::error!(%error, action = %tool.action, "publish: project the input schema");
            ActionError::internal()
        })?;
        let output_schema = serde_json::to_value(spec.output_schema()).map_err(|error| {
            tracing::error!(%error, action = %tool.action, "publish: project the output schema");
            ActionError::internal()
        })?;
        let redact = serde_json::to_value(&tool.redact).unwrap_or_else(|_| json!([]));
        let meta = match tool.verification.as_deref() {
            Some(verification) => json!({ "verification": verification }),
            None => json!({}),
        };
        let timeout_secs = i32::try_from(spec.timeout_ms.div_ceil(1000))
            .unwrap_or(300)
            .clamp(1, 300);
        // The declared verification path travels with the tool version (§11.3); a read tool's
        // absent declaration is stored as `{}`, never as JSON null.
        let verify = serde_json::to_value(tool.verify.as_ref())
            .ok()
            .filter(|value| !value.is_null())
            .unwrap_or_else(|| json!({}));
        store::tool::insert_tool(
            &mut *tx,
            ctx.tenant,
            &store::tool::NewTool {
                toolkit_id: id,
                key: &tool.key,
                handler_action: &tool.action,
                input_schema: &schema,
                output_schema: &output_schema,
                verify: &verify,
                effect: spec.effect.as_str(),
                idempotency: tool.idempotency.as_deref().unwrap_or("optional"),
                timeout_secs,
                redact: &redact,
                meta: &meta,
            },
        )
        .await
        .map_err(|error| {
            tracing::error!(%error, toolkit = %entry.key, tool = %tool.key, "publish: insert the tool");
            ActionError::internal()
        })?;
    }
    Ok(id)
}
