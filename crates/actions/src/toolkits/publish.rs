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
use serde::Serialize;
use serde_json::{Value, json};
use sqlx::PgConnection;

use super::manifest::{self, ToolkitManifest};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::{Effect, FieldError};
use crate::views::EmptyIn;

/// The published tool version's timeout bound, in seconds. It equals the broker's own 1,500 s
/// (`tools.call` / `tools.resume`) and the `tool.timeout_secs` CHECK: a row above either could
/// never be reached, because the narrower caller would give up first. Canonical in [`manifest`].
pub use super::manifest::TOOL_TIMEOUT_SECS_CAP;

/// One toolkit's outcome.
#[derive(Clone, Debug, Serialize, schemars::JsonSchema)]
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
#[derive(Clone, Debug, Serialize, schemars::JsonSchema)]
pub struct ToolkitsPublishOut {
    /// Every toolkit the wave touched, in manifest order.
    pub toolkits: Vec<PublishedToolkit>,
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
    _input: EmptyIn,
) -> Result<ToolkitsPublishOut, ActionError> {
    let manifests = manifest::manifests().map_err(|error| {
        tracing::error!(%error, "publish: the embedded toolkit manifests are invalid");
        ActionError::internal()
    })?;
    let mut out = Vec::with_capacity(manifests.len());
    for entry in manifests {
        out.push(publish_one(&mut *tx, ctx.clone(), entry).await?);
    }
    Ok(ToolkitsPublishOut { toolkits: out })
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
        // The timeout class is a publish contract, not only a parser rule (P5, #2359): a class
        // `validate` cannot resolve must be refused here too, before any version row is written.
        if let Some(class) = tool.timeout_class.as_deref()
            && manifest::timeout_class_secs(class).is_none()
        {
            return Err(ActionError::invalid_input(vec![FieldError {
                field: format!("tools[{}].timeout_class", tool.key),
                code: "timeout_class".to_owned(),
                detail: format!(
                    "{} declares timeout_class {class:?}, not fast|standard|slow",
                    tool.key
                ),
            }]));
        }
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
        let synchronous = tool
            .verify
            .as_ref()
            .is_some_and(|verify| verify.synchronous == Some(true));
        let Some(verification) = tool.verification.as_deref() else {
            if synchronous {
                // The destination's own 2xx response is the confirmation; no sibling read-back
                // tool exists for this synchronous write.
                continue;
            }
            return Err(ActionError::invalid_input(vec![FieldError {
                field: format!("tools[{}].verification", tool.key),
                code: "write_contract".to_owned(),
                detail: format!(
                    "{} is {} and must name a read-back tool or declare verify.synchronous = true",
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
        // `manifests()` validated that this action exists and is reachable for the toolkit's
        // destination (external, or an in-process handler for a declared internal toolkit); a
        // miss here would mean the registry changed between validation and this loop, which
        // cannot happen in one process — so a miss is an internal error, not a caller's.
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
            None if tool
                .verify
                .as_ref()
                .is_some_and(|verify| verify.synchronous == Some(true)) =>
            {
                json!({ "verification": "synchronous" })
            }
            None => json!({}),
        };
        // The row's bound is the broker's own (`tools.call`, `tools.resume`: 1..=1,500 s). A
        // declared `timeout_class` resolves here (P5, #2359: fast = 30 s, standard = 300 s,
        // slow = 1,200 s); absent, it falls back to the action's budget, clamped so the tool
        // version never gives up before the destination does (conveyor#3501,
        // `migrations/0269_tool_timeout_bound_1500.sql`).
        let timeout_secs = tool.resolved_timeout_secs(spec.timeout_ms);
        // The declared verification path travels with the tool version (§11.3); a read tool's
        // absent declaration is stored as `{}`, never as JSON null.
        let verify = serde_json::to_value(tool.verify.as_ref())
            .ok()
            .filter(|value| !value.is_null())
            .unwrap_or_else(|| json!({}));
        // The declared scope echo travels with the tool version as `{sent_field, echo_pointer,
        // required}`, or JSON `null` when the tool declares none (P7, #2359). A tool that
        // declares none is unchecked; the broker only ever judges a declaration it can see.
        let scope_echo = serde_json::to_value(tool.scope_echo.as_ref())
            .ok()
            .filter(|value| !value.is_null())
            .unwrap_or(Value::Null);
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
                scope_echo: &scope_echo,
                effect: spec.effect.as_str(),
                idempotency: tool.idempotency.as_deref().unwrap_or("optional"),
                timeout_secs,
                timeout_class: tool.timeout_class.as_deref(),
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
