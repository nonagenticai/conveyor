#![forbid(unsafe_code)]
//! T15 — tool authoring and BYO tools (SPEC_V2 §11.3–§11.6, §11.8, D42, D43, D50; issue #86).
//!
//! The platform (T13) can call a published tool; the estate wave (T14) publishes the platform's
//! own toolkits. This module is the third half: a tenant (or a development job) authors a tool.
//!
//! ```text
//! toolkits.import_openapi / tool_authoring.draft / toolkits.discover_mcp
//!        │  governed_asset(kind='tool_draft')
//!        ▼
//! tool_authoring.validate ──► tool_authoring.test ──► tool_authoring.review
//!        │                                                   │
//!        ▼                                                   ▼
//! tools.publish ── approval gate (human by default) ──► immutable toolkit version
//!        │                                                   │
//!        ▼                                                   ▼
//! tools.dispatch ◄── tools.call (the broker, binding-scoped)   tool_authoring.promote
//! ```
//!
//! What is enforced here, because it is the whole point of the slice:
//!
//! * **Publication refuses an unbounded draft** — wildcard egress, a free-form input schema, a
//!   write with no idempotency declaration. A missing effect class defaults to `read`, which is
//!   the spec's default and the safe one (§11.5 item 1, §11.6).
//! * **Publication is gated** — the tenant's `approval_policy` row for `tools.publish`
//!   supplies approver kind, quorum and expiry; absent means one human decision (§5.4, D43).
//!   A destructive tool is refused unless a named approver reviewed it and the policy names a
//!   human — an auto policy is not a named approver.
//! * **An approval is bound to the content it was requested for** — the gate records and shows
//!   the [`PublicationContent`]; publication holds the draft row, compares the approved content
//!   with the current one and refuses a difference by name. A gate that records no content
//!   proves nothing and is refused too (conveyor#4624).
//! * **The publishing job cannot widen its own ceiling** — every `tools.publish` call names the
//!   authoring job's binding (`binding_required` when omitted, so the ceiling check cannot be
//!   skipped); the draft's highest effect may not exceed that binding's `effect_ceiling`
//!   (§11.6 final sentence).
//! * **Publication needs a passing recorded replay** — `tool_authoring.test` records each
//!   result on the draft at its content hash, and `tools.publish` refuses a draft that has no
//!   passing replay for every operation at the current content (§11.5 item 1).
//! * **A BYO destination is a registered source, not a URL** — `tools.dispatch` is reachable
//!   only from the broker (`Authority::Internal`), and the broker passes the `tool_source` id the
//!   publication pinned; the URL and the egress allowlist are rows. A call-time `url` member is
//!   refused by the closed `tools.call` schema before any handler runs (§11.3 step 5, D42).
//! * **Promotion is not an admin toggle** — a tenant admin is refused; the request names a
//!   development project whose review gate is approved (§11.5 final sentence).
//!
//! The SQL lives in [`conveyor_store::tool_authoring`]; this module is the projection — the
//! closed input schemas, the validation, the typed refusals and the one destination dispatch.

use chrono::Utc;
use conveyor_domain::development::{ApproverKind, auto_merge_in_force};
use conveyor_store as store;
use conveyor_store::approval_policy::{ApprovalPolicy, ApprovalRequirement};
use rmcp::ServiceExt;
use rmcp::model::CallToolRequestParams;
use rmcp::service::{RoleClient, RunningService};
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use std::borrow::Cow;

mod parameters;

use self::parameters::Placement;
use crate::ingest::{Expansion, TooLarge, VALUE_BYTES};
use crate::invoke::{ActionError, HandlerCtx, InvokeOutcome, InvokeRequest};
use crate::spec::{
    ActionKind, ActionSpec, AgentHints, AgentTier, Confirm, Effect, FieldError, HandlerRef,
    SchemaRef, Scope, Tenancy,
};

/// The gate every publication request cites and every decision resolves.
pub const PUBLISH_GATE: &str = "tools.publish";

/// The one action an authored tool dispatches through.
pub const DISPATCH_ACTION: &str = "tools.dispatch";

/// The largest destination body the dispatch passes through (the broker caps again).
pub const MAX_DESTINATION_BYTES: usize = 1024 * 1024;

/// Whether `name` is a governed authoring gate (it may carry an `approval_policy` row).
pub fn is_governed_gate(name: &str) -> bool {
    name == PUBLISH_GATE
}

// ── shared shapes ───────────────────────────────────────────────────────────────────────

fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

fn finding_error(findings: &[Finding]) -> ActionError {
    let errors = findings
        .iter()
        .map(|finding| FieldError {
            field: match &finding.operation {
                Some(operation) => format!("operations.{operation}.{}", finding.field),
                None => finding.field.clone(),
            },
            code: finding.code.clone(),
            detail: finding.detail.clone(),
        })
        .collect();
    ActionError::new(422, "draft_invalid", "the draft cannot be published").with_errors(errors)
}

fn authoring_store_error(
    error: store::tool_authoring::ToolAuthoringStoreError,
    action: &str,
) -> ActionError {
    match error {
        store::tool_authoring::ToolAuthoringStoreError::NotFound(what) => {
            ActionError::resource_not_found(what)
        }
        store::tool_authoring::ToolAuthoringStoreError::DraftPublished => ActionError::new(
            409,
            "draft_published",
            "this draft is published; a changed contract is a new draft",
        ),
        store::tool_authoring::ToolAuthoringStoreError::SourceConflict { key } => ActionError::new(
            409,
            "source_conflict",
            format!("destination {key:?} is registered with a different URL or kind"),
        ),
        store::tool_authoring::ToolAuthoringStoreError::Event(error) => {
            tracing::error!(%error, action, "announce a voided publication gate");
            ActionError::internal()
        }
        store::tool_authoring::ToolAuthoringStoreError::Database(error) => {
            tracing::error!(%error, action, "tool authoring store failure");
            ActionError::internal()
        }
    }
}

/// A validation finding. One per field per operation, so the caller can fix each.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct Finding {
    /// The operation key, when the finding is about one operation.
    pub operation: Option<String>,
    /// The field the finding names.
    pub field: String,
    /// A stable slug (`input_schema_open`, `egress_wildcard`, `idempotency_missing`, …).
    pub code: String,
    /// What is wrong.
    pub detail: String,
}

/// One operation as the draft carries it and the validator sees it.
#[derive(Clone, Debug)]
struct DraftOperation {
    key: String,
    method: Option<String>,
    path: Option<String>,
    /// Where path and query parameters go; absent for an operation that declares none.
    placement: Option<Placement>,
    mcp_tool: Option<String>,
    summary: String,
    input_schema: Value,
    output_schema: Option<Value>,
    effect: Option<String>,
    idempotency: Option<String>,
    timeout_secs: i32,
    redact: Vec<String>,
    egress: Vec<String>,
}

impl DraftOperation {
    fn to_json(&self) -> Value {
        let mut document = json!({
            "key": self.key,
            "method": self.method,
            "path": self.path,
            "mcp_tool": self.mcp_tool,
            "summary": self.summary,
            "input_schema": self.input_schema,
            "output_schema": self.output_schema,
            "effect": self.effect,
            "idempotency": self.idempotency,
            "timeout_secs": self.timeout_secs,
            "redact": self.redact,
            "egress": self.egress,
        });
        // Written only when present, so a draft without parameters keeps its content hash.
        if let Some(placement) = &self.placement {
            document["placement"] = json!(placement);
        }
        document
    }

    fn from_json(value: &Value) -> Option<Self> {
        Some(Self {
            key: value.get("key")?.as_str()?.to_owned(),
            method: value
                .get("method")
                .and_then(Value::as_str)
                .map(str::to_owned),
            path: value.get("path").and_then(Value::as_str).map(str::to_owned),
            placement: match value.get("placement") {
                None => None,
                Some(placement) => Some(serde_json::from_value(placement.clone()).ok()?),
            },
            mcp_tool: value
                .get("mcp_tool")
                .and_then(Value::as_str)
                .map(str::to_owned),
            summary: value
                .get("summary")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            input_schema: value.get("input_schema").cloned().unwrap_or(Value::Null),
            output_schema: value
                .get("output_schema")
                .filter(|schema| !schema.is_null())
                .cloned(),
            effect: value
                .get("effect")
                .and_then(Value::as_str)
                .map(str::to_owned),
            idempotency: value
                .get("idempotency")
                .and_then(Value::as_str)
                .map(str::to_owned),
            timeout_secs: value
                .get("timeout_secs")
                .and_then(Value::as_i64)
                .and_then(|value| i32::try_from(value).ok())
                .unwrap_or(30),
            redact: strings(value.get("redact")),
            egress: strings(value.get("egress")),
        })
    }
}

fn strings(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

/// The draft's toolkit and source as stored in `meta`.
#[derive(Clone, Debug)]
struct DraftToolkit {
    key: String,
    title: String,
    service: String,
    owner: String,
    auth_adapter: String,
    source_kind: String,
    source_key: String,
    base_url: String,
    credential_alias: Option<String>,
    egress: Vec<String>,
    source_id: Option<Uuid>,
    operations: Vec<DraftOperation>,
}

impl DraftToolkit {
    fn to_meta(&self) -> Value {
        json!({
            "toolkit": {
                "key": self.key,
                "title": self.title,
                "service": self.service,
                "owner": self.owner,
                "auth_adapter": self.auth_adapter,
                "catalog": "tenant",
            },
            "source": {
                "kind": self.source_kind,
                "key": self.source_key,
                "base_url": self.base_url,
                "credential_alias": self.credential_alias,
                "egress": self.egress,
            },
            "source_id": self.source_id,
            "operations": self.operations.iter().map(DraftOperation::to_json).collect::<Vec<_>>(),
        })
    }

    fn from_meta(meta: &Value) -> Result<Self, ActionError> {
        let toolkit = meta.get("toolkit").ok_or_else(|| {
            invalid(
                "draft",
                "invalid_value",
                "the draft carries no toolkit document",
            )
        })?;
        let source = meta.get("source").unwrap_or(&Value::Null);
        let operations = meta
            .get("operations")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(DraftOperation::from_json)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        Ok(Self {
            key: toolkit
                .get("key")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            title: toolkit
                .get("title")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            service: toolkit
                .get("service")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            owner: toolkit
                .get("owner")
                .and_then(Value::as_str)
                .unwrap_or("tenant")
                .to_owned(),
            auth_adapter: toolkit
                .get("auth_adapter")
                .and_then(Value::as_str)
                .unwrap_or("bearer")
                .to_owned(),
            source_kind: source
                .get("kind")
                .and_then(Value::as_str)
                .unwrap_or("openapi")
                .to_owned(),
            source_key: source
                .get("key")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            base_url: source
                .get("base_url")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            credential_alias: source
                .get("credential_alias")
                .and_then(Value::as_str)
                .map(str::to_owned),
            egress: strings(source.get("egress")),
            source_id: meta
                .get("source_id")
                .and_then(Value::as_str)
                .and_then(|value| Uuid::parse_str(value).ok()),
            operations,
        })
    }
}

// ── validation: the publication gate's first lock ───────────────────────────────────────

fn effect_of(operation: &DraftOperation) -> Result<Effect, Finding> {
    match operation.effect.as_deref() {
        None | Some("") => Ok(Effect::Read),
        Some(raw) => Effect::parse(raw).ok_or_else(|| Finding {
            operation: Some(operation.key.clone()),
            field: "effect".to_owned(),
            code: "effect_invalid".to_owned(),
            detail: format!("{raw:?} is not read, write, spend or destructive"),
        }),
    }
}

fn idempotency_of(operation: &DraftOperation, effect: Effect) -> Result<String, Finding> {
    match operation.idempotency.as_deref() {
        Some(raw @ ("required" | "optional" | "forbidden")) => Ok(raw.to_owned()),
        Some(raw) => Err(Finding {
            operation: Some(operation.key.clone()),
            field: "idempotency".to_owned(),
            code: "idempotency_invalid".to_owned(),
            detail: format!("{raw:?} is not required, optional or forbidden"),
        }),
        None if matches!(effect, Effect::Write | Effect::Destructive) => Err(Finding {
            operation: Some(operation.key.clone()),
            field: "idempotency".to_owned(),
            code: "idempotency_missing".to_owned(),
            detail: "a write must declare an idempotency mode (`x-idempotency`)".to_owned(),
        }),
        // A read or a spend with no declaration is the platform default, not a hole: the
        // rule is §11.3's "writes take an idempotency_key", and a read needs none.
        None => Ok("optional".to_owned()),
    }
}

fn closed_object(schema: &Value) -> bool {
    schema.get("type").and_then(Value::as_str) == Some("object")
        && schema.get("additionalProperties").and_then(Value::as_bool) == Some(false)
}

fn host_of(base_url: &str) -> Option<String> {
    let url = reqwest::Url::parse(base_url).ok()?;
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    url.host_str().map(str::to_owned)
}

fn egress_admits(egress: &[String], host: &str) -> bool {
    egress.iter().any(|entry| entry == host)
}

/// What the first entry of an allowlist is refused for, as a finding's code and detail. An empty
/// list stands for the registered host.
fn egress_fault(egress: &[String], host: Option<&str>) -> Option<(&'static str, String)> {
    // A finding repeats what it names for every operation, and a host has at most 253 characters.
    let shown = |text: &str| text.chars().take(253).collect::<String>();
    if egress.is_empty() {
        let detail = "the operation names no allowed host".to_owned();
        return host.is_none().then_some(("egress_wildcard", detail));
    }
    let admitted = host.is_none_or(|host| egress_admits(egress, host));
    egress.iter().find_map(|entry| {
        if entry.trim().is_empty() || entry.contains('*') {
            let detail = format!("{:?} is not a concrete host", shown(entry));
            Some(("egress_wildcard", detail))
        } else if !admitted {
            let host = shown(host.unwrap_or_default());
            let detail = format!("the destination host {host:?} is not in the allowlist");
            Some(("egress_destination_not_allowed", detail))
        } else {
            None
        }
    })
}

/// The methods an OpenAPI operation can name, exactly as a call sends them.
const OPENAPI_METHODS: [&str; 5] = ["GET", "POST", "PUT", "PATCH", "DELETE"];

/// Validate every operation and the source. Publication refuses on any finding; the
/// `tool_authoring.validate` action reports the same list.
fn validate_draft(toolkit: &DraftToolkit) -> (Vec<(String, Effect, String)>, Vec<Finding>) {
    let mut findings = Vec::new();
    let mut resolved = Vec::new();

    let base_url = toolkit.base_url.trim_end_matches('/');
    let host = match host_of(base_url) {
        None => {
            findings.push(Finding {
                operation: None,
                field: "source.base_url".to_owned(),
                code: "base_url_invalid".to_owned(),
                detail: format!("{:?} is not an absolute http(s) base URL", toolkit.base_url),
            });
            None
        }
        Some(host) => Some(host),
    };
    if toolkit.source_kind != "openapi" && toolkit.source_kind != "mcp" {
        findings.push(Finding {
            operation: None,
            field: "source.kind".to_owned(),
            code: "source_kind_invalid".to_owned(),
            detail: "a source is `openapi` or `mcp`".to_owned(),
        });
    }
    if toolkit.operations.is_empty() {
        findings.push(Finding {
            operation: None,
            field: "operations".to_owned(),
            code: "no_operations".to_owned(),
            detail: "a toolkit version carries at least one operation".to_owned(),
        });
    }

    // Read once: every operation without an allowlist of its own shares this answer.
    let shared_egress = egress_fault(&toolkit.egress, host.as_deref());
    let mut seen = std::collections::BTreeSet::new();
    for operation in &toolkit.operations {
        if !valid_key(&operation.key, "abcdefghijklmnopqrstuvwxyz") {
            findings.push(Finding {
                operation: Some(operation.key.clone()),
                field: "key".to_owned(),
                code: "key_invalid".to_owned(),
                detail: "a tool key is lower_snake/dot, starting with a letter".to_owned(),
            });
        }
        if !seen.insert(operation.key.clone()) {
            findings.push(Finding {
                operation: Some(operation.key.clone()),
                field: "key".to_owned(),
                code: "key_duplicate".to_owned(),
                detail: "two operations share this key".to_owned(),
            });
        }
        match toolkit.source_kind.as_str() {
            "openapi" => {
                if operation.method.is_none() || operation.path.is_none() {
                    findings.push(Finding {
                        operation: Some(operation.key.clone()),
                        field: "operation".to_owned(),
                        code: "operation_incomplete".to_owned(),
                        detail: "an OpenAPI operation names a method and a path".to_owned(),
                    });
                }
                if let Some(method) = operation.method.as_deref()
                    && !OPENAPI_METHODS.contains(&method)
                {
                    findings.push(Finding {
                        operation: Some(operation.key.clone()),
                        field: "method".to_owned(),
                        code: "method_invalid".to_owned(),
                        detail: format!(
                            "{method:?} is not one of {}, in capitals",
                            OPENAPI_METHODS.join(", ")
                        ),
                    });
                }
                if let Some(fault) = operation
                    .path
                    .as_deref()
                    .and_then(|path| parameters::path_fault(path, operation.placement.as_ref()))
                {
                    findings.push(Finding {
                        operation: Some(operation.key.clone()),
                        field: "path".to_owned(),
                        code: "path_invalid".to_owned(),
                        detail: fault,
                    });
                }
            }
            "mcp" if operation.mcp_tool.as_deref().unwrap_or_default().is_empty() => {
                findings.push(Finding {
                    operation: Some(operation.key.clone()),
                    field: "mcp_tool".to_owned(),
                    code: "operation_incomplete".to_owned(),
                    detail: "an MCP operation names the remote tool".to_owned(),
                });
            }
            _ => {}
        }

        let effect = match effect_of(operation) {
            Ok(effect) => effect,
            Err(finding) => {
                findings.push(finding);
                Effect::Read
            }
        };
        let idempotency = match idempotency_of(operation, effect) {
            Ok(idempotency) => idempotency,
            Err(finding) => {
                findings.push(finding);
                "optional".to_owned()
            }
        };

        if !closed_object(&operation.input_schema)
            || operation
                .placement
                .as_ref()
                .is_some_and(|placement| !placement.body_is_closed(&operation.input_schema))
        {
            findings.push(Finding {
                operation: Some(operation.key.clone()),
                field: "input_schema".to_owned(),
                code: "input_schema_open".to_owned(),
                detail: "the input schema must be a closed object (`additionalProperties: false`)"
                    .to_owned(),
            });
        }

        // The operation's effective egress: its own declaration, else the source's, else the
        // registered host. A wildcard is never an allowlist.
        let fault = if operation.egress.is_empty() {
            shared_egress.clone()
        } else {
            egress_fault(&operation.egress, host.as_deref())
        };
        if let Some((code, detail)) = fault {
            findings.push(Finding {
                operation: Some(operation.key.clone()),
                field: "egress".to_owned(),
                code: code.to_owned(),
                detail,
            });
        }

        resolved.push((operation.key.clone(), effect, idempotency));
    }

    (resolved, findings)
}

fn max_effect(resolved: &[(String, Effect, String)]) -> Effect {
    resolved
        .iter()
        .map(|(_, effect, _)| *effect)
        .max_by_key(|effect| effect.rank())
        .unwrap_or(Effect::Read)
}

/// The canonical draft content a recorded `tool_authoring.test` result is bound to: the
/// toolkit, its source and every operation, without the review, publication or test bookkeeping
/// stored beside it in `governed_asset.meta`.
fn draft_content(toolkit: &DraftToolkit) -> Value {
    json!({
        "toolkit": {
            "key": toolkit.key,
            "title": toolkit.title,
            "service": toolkit.service,
            "owner": toolkit.owner,
            "auth_adapter": toolkit.auth_adapter,
        },
        "source": {
            "kind": toolkit.source_kind,
            "key": toolkit.source_key,
            "base_url": toolkit.base_url,
            "credential_alias": toolkit.credential_alias,
            "egress": toolkit.egress,
        },
        "source_id": toolkit.source_id,
        "operations": toolkit
            .operations
            .iter()
            .map(DraftOperation::to_json)
            .collect::<Vec<_>>(),
    })
}

fn draft_content_hash_of(toolkit: &DraftToolkit) -> String {
    conveyor_domain::compare::content_hash(&draft_content(toolkit))
}

/// The content hash a draft's recorded replay results are bound to.
pub fn draft_content_hash(meta: &Value) -> Result<String, ActionError> {
    DraftToolkit::from_meta(meta).map(|toolkit| draft_content_hash_of(&toolkit))
}

/// §11.5 item 1 — every operation needs a passing recorded replay at the draft's current
/// content hash. A changed draft carries a different hash and prior results no longer count.
fn require_recorded_replays(meta: &Value, toolkit: &DraftToolkit) -> Result<(), ActionError> {
    let content_hash = draft_content_hash_of(toolkit);
    let recorded = meta
        .get("contract_tests")
        .and_then(Value::as_object)
        .filter(|tests| {
            tests.get("content_hash").and_then(Value::as_str) == Some(content_hash.as_str())
        })
        .and_then(|tests| tests.get("operations"))
        .and_then(Value::as_object);
    let mut missing = Vec::new();
    let mut failed = Vec::new();
    for operation in &toolkit.operations {
        let current = recorded
            .and_then(|operations| operations.get(&operation.key))
            .filter(|result| {
                result.get("content_hash").and_then(Value::as_str) == Some(content_hash.as_str())
            });
        match current {
            Some(result) if result.get("passed").and_then(Value::as_bool) == Some(true) => {}
            Some(_) => failed.push(operation.key.clone()),
            None => missing.push(operation.key.clone()),
        }
    }
    if !missing.is_empty() {
        return Err(ActionError::new(
            422,
            "contract_test_required",
            format!(
                "tools.publish requires a passing recorded replay from tool_authoring.test for \
                 every operation at the draft's current content; missing: {}",
                missing.join(", ")
            ),
        ));
    }
    if !failed.is_empty() {
        return Err(ActionError::new(
            422,
            "contract_test_failed",
            format!(
                "the recorded tool_authoring.test replay failed for operation(s): {}",
                failed.join(", ")
            ),
        ));
    }
    Ok(())
}

fn valid_key(key: &str, alphabet: &str) -> bool {
    let mut chars = key.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    alphabet.contains(first)
        && chars.all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_' || ch == '.')
}

// ── OpenAPI 3.1 import ──────────────────────────────────────────────────────────────────

/// The operation key an OpenAPI operation publishes under.
fn operation_key(operation_id: Option<&str>, method: &str, path: &str) -> String {
    let raw = operation_id.map(str::to_owned).unwrap_or_else(|| {
        format!(
            "{}_{}",
            method.to_ascii_lowercase(),
            path.trim_matches('/').replace('/', "_")
        )
    });
    let mut cleaned = String::new();
    for ch in raw.chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_lowercase() || lower.is_ascii_digit() || lower == '_' || lower == '.' {
            cleaned.push(lower);
        } else {
            cleaned.push('_');
        }
    }
    while cleaned.contains("__") {
        cleaned = cleaned.replace("__", "_");
    }
    let cleaned = cleaned.trim_matches('_').to_owned();
    let cleaned = if cleaned.is_empty() {
        "operation".to_owned()
    } else {
        cleaned
    };
    if cleaned.chars().next().is_some_and(|ch| ch.is_ascii_digit()) {
        format!("op_{cleaned}")
    } else {
        cleaned
    }
}

/// The closed empty input schema an operation with no request body carries.
fn empty_input_schema() -> Value {
    json!({"type": "object", "properties": {}, "additionalProperties": false})
}

/// `inherited` is what a call could not meet of the document's own security requirement.
fn parse_operation(
    document: &Value,
    inherited: Option<&str>,
    item: &Value,
    path: &str,
    method: &str,
    operation: &Value,
    expansion: &mut Expansion,
) -> Result<DraftOperation, ActionError> {
    let operation = crate::ingest::resolve(operation, document, 0, expansion).map_err(too_large)?;
    let at = format!("{method} {path}");
    require_resolved(&at, &operation)?;
    // A response that is not read would publish the tool without its output schema.
    if let Some(responses) = operation.get("responses") {
        require_resolved(&at, responses)?;
        for (_, response) in responses.as_object().into_iter().flatten() {
            require_resolved(&at, response)?;
        }
    }
    let operation_id = operation.get("operationId").and_then(Value::as_str);
    let key = operation_key(operation_id, method, path);
    let unmet = match operation.get("security") {
        Some(declared) => {
            parameters::unmet_security(declared, document, expansion).map_err(too_large)?
        }
        None => inherited.map(str::to_owned),
    };
    if let Some(scheme) = unmet {
        return Err(unsupported(
            "openapi_security_unsupported",
            format!("{method} {path}: the import cannot apply {scheme}"),
        ));
    }
    let body = match operation.pointer("/requestBody/content/application~1json/schema") {
        Some(schema) => Some(schema.clone()),
        None if operation.get("requestBody").is_some() => {
            return Err(unsupported(
                "openapi_request_body_unsupported",
                format!(
                    "{method} {path}: the request body declares no application/json schema, and \
                     the import cannot carry another body"
                ),
            ));
        }
        None => None,
    };
    // Every operation of the path item gets a copy of what they share.
    let shared = item
        .get("parameters")
        .map(|parameters| crate::ingest::copy(parameters, expansion))
        .transpose()
        .map_err(too_large)?;
    let (placement, input_schema) =
        match Placement::import(shared.as_ref(), &operation, method, path, body.as_ref()) {
            Ok(Some((placement, schema))) => (Some(placement), schema),
            Ok(None) => (None, body.unwrap_or_else(empty_input_schema)),
            Err((code, detail)) => {
                return Err(unsupported(
                    code,
                    format!("{method} {path}: the import cannot carry {detail}"),
                ));
            }
        };
    let output_schema = {
        let schema = crate::ingest::success_schema(&operation);
        if schema == json!({"type": "object"}) {
            None
        } else {
            Some(schema)
        }
    };
    // `resolve` stops at its depth guard and leaves the reference in place: a published schema
    // that still points into the document is not a closed contract.
    if let Some(reference) = std::iter::once(&input_schema)
        .chain(output_schema.as_ref())
        .find_map(remaining_ref)
    {
        return Err(unsupported(
            "openapi_unresolved_ref",
            format!("{method} {path}: the $ref {reference:?} is nested too deeply to resolve"),
        ));
    }
    let effect = operation
        .get("x-effect")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let idempotency = operation
        .get("x-idempotency")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let timeout_secs = operation
        .get("x-timeout-seconds")
        .and_then(Value::as_i64)
        .and_then(|value| i32::try_from(value).ok())
        .unwrap_or(30)
        .clamp(1, crate::toolkits::manifest::TOOL_TIMEOUT_SECS_CAP);
    Ok(DraftOperation {
        key,
        method: Some(method.to_ascii_uppercase()),
        path: Some(path.to_owned()),
        placement,
        mcp_tool: None,
        summary: operation
            .get("summary")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        input_schema,
        output_schema,
        effect,
        idempotency,
        timeout_secs,
        redact: strings(operation.get("x-redact")),
        egress: strings(operation.get("x-egress")),
    })
}

/// The typed refusal for a construct the import cannot carry (T15 design D8, acceptance 8): a
/// document imports whole or is refused by name, never partially.
fn unsupported(code: &str, detail: String) -> ActionError {
    invalid("document.paths", code, detail)
}

/// The refusal for a document whose references expand past the bound.
fn too_large(error: TooLarge) -> ActionError {
    unsupported("openapi_too_large", error.to_string())
}

/// `$ref` siblings that annotate and never constrain; dropping one keeps the contract.
const REF_ANNOTATIONS: [&str; 7] = [
    "$ref",
    "$comment",
    "deprecated",
    "description",
    "example",
    "summary",
    "title",
];

/// The extensions [`parse_operation`] reads. Beside an operation's `$ref` they are members, not
/// annotations: dropping one would change the tool.
const READ_EXTENSIONS: [&str; 5] = [
    "x-effect",
    "x-egress",
    "x-idempotency",
    "x-redact",
    "x-timeout-seconds",
];

/// Where in a path item a value stands: it decides which `$ref` siblings count.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Place {
    PathItem,
    Operation,
    Other,
}

impl Place {
    /// The place of the member `key`.
    fn member(self, key: &str) -> Self {
        let methods = [
            "get", "put", "post", "delete", "options", "head", "patch", "trace", "query",
        ];
        if self == Self::PathItem && methods.contains(&key) {
            Self::Operation
        } else {
            Self::Other
        }
    }
}

/// What [`RefCheck`] does next.
enum Step<'a> {
    Read(&'a Value, Place),
    /// Everything the reference leads to has been read.
    Leave(&'a str),
}

/// Reads every `$ref` a path item reaches, before [`crate::ingest::resolve`] rewrites the tree.
///
/// `resolve` replaces a `$ref` object with its target, keeps a reference it cannot follow and
/// stops at a depth guard. Each of those would publish a contract that differs from the document,
/// so the check refuses them: a constraining sibling, an unresolved target and a cycle. It follows
/// each target, because a defect inside a referenced component is dropped just the same.
///
/// The steps are kept on the heap and counted against the document's [`Expansion`]: how long a
/// chain of references is must not decide how much stack the server uses.
struct RefCheck<'a> {
    document: &'a Value,
    /// OpenAPI 3.1 applies the siblings of a schema's `$ref`. In 3.0 that `$ref` is a Reference
    /// Object, whose siblings are ignored by definition, so dropping them is faithful. A path
    /// item or an operation is never a Reference Object: its siblings count in every version.
    siblings_apply: bool,
    /// The references already followed, with the place they were followed from.
    checked: std::collections::BTreeSet<(&'a str, Place)>,
}

impl<'a> RefCheck<'a> {
    fn path_item(
        &mut self,
        path: &str,
        item: &'a Value,
        expansion: &mut Expansion,
    ) -> Result<(), ActionError> {
        let document = self.document;
        // The references being followed.
        let mut open = std::collections::BTreeSet::new();
        let mut steps = vec![Step::Read(item, Place::PathItem)];
        while let Some(step) = steps.pop() {
            let (value, place) = match step {
                Step::Read(value, place) => (value, place),
                Step::Leave(reference) => {
                    open.remove(reference);
                    continue;
                }
            };
            let map = match value {
                Value::Object(map) => map,
                Value::Array(items) => {
                    expansion
                        .take(VALUE_BYTES * items.len())
                        .map_err(too_large)?;
                    steps.extend(
                        items
                            .iter()
                            .rev()
                            .map(|item| Step::Read(item, Place::Other)),
                    );
                    continue;
                }
                _ => continue,
            };
            let Some(reference) = map.get("$ref").and_then(Value::as_str) else {
                expansion.take(VALUE_BYTES * map.len()).map_err(too_large)?;
                steps.extend(
                    map.iter()
                        .rev()
                        .map(|(key, nested)| Step::Read(nested, place.member(key))),
                );
                continue;
            };
            expansion
                .take(VALUE_BYTES * map.len() + reference.len())
                .map_err(too_large)?;
            if map.contains_key("type") {
                return Err(unsupported(
                    "openapi_typed_ref",
                    format!(
                        "{path}: the OpenAPI 3.1 typed $ref {reference:?} carries a sibling \
                         `type` and cannot be imported"
                    ),
                ));
            }
            let counts = |key: &str| {
                if key.starts_with("x-") {
                    place == Place::Operation && READ_EXTENSIONS.contains(&key)
                } else {
                    !REF_ANNOTATIONS.contains(&key)
                }
            };
            if (self.siblings_apply || place != Place::Other)
                && let Some(sibling) = map.keys().find(|key| counts(key.as_str()))
            {
                return Err(unsupported(
                    "openapi_ref_sibling",
                    format!(
                        "{path}: the $ref {reference:?} carries a sibling {sibling:?} the import \
                         would drop"
                    ),
                ));
            }
            if open.contains(reference) {
                return Err(unsupported(
                    "openapi_recursive_ref",
                    format!("{path}: the $ref {reference:?} refers to itself"),
                ));
            }
            if !self.checked.insert((reference, place)) {
                continue;
            }
            let Some(target) = crate::ingest::pointer(document, reference) else {
                return Err(unsupported(
                    "openapi_unresolved_ref",
                    format!("{path}: the $ref {reference:?} names nothing in this document"),
                ));
            };
            open.insert(reference);
            steps.push(Step::Leave(reference));
            steps.push(Step::Read(target, place));
        }
        Ok(())
    }
}

/// The first `$ref` still standing in a resolved schema.
fn remaining_ref(value: &Value) -> Option<&str> {
    match value {
        Value::Object(map) => map
            .get("$ref")
            .and_then(Value::as_str)
            .or_else(|| map.values().find_map(remaining_ref)),
        Value::Array(items) => items.iter().find_map(remaining_ref),
        _ => None,
    }
}

/// Refuses a value that is still a reference after `resolve`: its members were never read, so
/// importing around it would drop them without a word.
fn require_resolved(at: &str, value: &Value) -> Result<(), ActionError> {
    match value.get("$ref").and_then(Value::as_str) {
        None => Ok(()),
        Some(reference) => Err(unsupported(
            "openapi_unresolved_ref",
            format!("{at}: the $ref {reference:?} is nested too deeply to resolve"),
        )),
    }
}

/// Parse an OpenAPI 3.x document into draft operations.
fn parse_openapi(document: &Value) -> Result<Vec<DraftOperation>, ActionError> {
    parse_within(document, &mut Expansion::new())
}

/// Every step whose size the document decides counts against `expansion`. What the document says
/// once for all operations is read once.
fn parse_within(
    document: &Value,
    expansion: &mut Expansion,
) -> Result<Vec<DraftOperation>, ActionError> {
    let version = document
        .get("openapi")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if !version.starts_with("3.") {
        return Err(invalid(
            "document.openapi",
            "invalid_value",
            "an authored toolkit is an OpenAPI 3.x document",
        ));
    }
    let Some(paths) = document.get("paths").and_then(Value::as_object) else {
        return Err(invalid(
            "document.paths",
            "required",
            "the document names no paths",
        ));
    };
    let mut operations = Vec::new();
    let mut keys = std::collections::BTreeSet::new();
    let mut refs = RefCheck {
        document,
        siblings_apply: !version.starts_with("3.0"),
        checked: std::collections::BTreeSet::new(),
    };
    let inherited = document
        .get("security")
        .map(|declared| parameters::unmet_security(declared, document, expansion))
        .transpose()
        .map_err(too_large)?
        .flatten();
    for (path, raw_item) in paths {
        // The reference check reads the RAW path item: `resolve` replaces a `$ref` object with its
        // target, so checking the resolved tree could never see the defects this refuses.
        refs.path_item(path, raw_item, expansion)?;
        let item = crate::ingest::resolve(raw_item, document, 0, expansion).map_err(too_large)?;
        require_resolved(path, &item)?;
        if let Some(method) = ["head", "options", "trace", "query", "additionalOperations"]
            .into_iter()
            .find(|method| item.get(method).is_some_and(Value::is_object))
        {
            return Err(unsupported(
                "openapi_method_unsupported",
                format!("{path}: the import cannot carry the {method:?} operation"),
            ));
        }
        for method in ["get", "post", "put", "patch", "delete"] {
            let Some(operation) = item.get(method).filter(|value| value.is_object()) else {
                continue;
            };
            let parsed = parse_operation(
                document,
                inherited.as_deref(),
                &item,
                path,
                method,
                operation,
                expansion,
            )?;
            if !keys.insert(parsed.key.clone()) {
                return Err(invalid(
                    "document.paths",
                    "duplicate_operation",
                    format!("two operations derive the key {:?}", parsed.key),
                ));
            }
            operations.push(parsed);
        }
    }
    if operations.is_empty() {
        return Err(invalid(
            "document.paths",
            "invalid_value",
            "the document declares no operations",
        ));
    }
    operations.sort_by(|a, b| a.key.cmp(&b.key));
    Ok(operations)
}

// ── views ───────────────────────────────────────────────────────────────────────────────

/// `toolkits.import_openapi` input.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ImportOpenApiIn {
    /// The toolkit key (`weather`).
    pub key: String,
    /// The toolkit's title.
    pub title: String,
    /// The destination alias; defaults to `key`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service: Option<String>,
    /// The owner label; defaults to `tenant`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// The OpenAPI 3.x document, as JSON.
    pub document: Value,
    /// The destination base URL registered and reviewed at publication.
    pub base_url: String,
    /// The sealed secret's name the broker sends as the bearer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credential_alias: Option<String>,
    /// `bearer` (default), `none` or `sealed-profile`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auth_adapter: Option<String>,
    /// The host allowlist; defaults to the base URL's host.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub egress: Option<Vec<String>>,
}

/// One operation on the wire.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct OperationOut {
    /// The operation key.
    pub key: String,
    /// The effect the version will carry (a missing declaration is `read`).
    pub effect: String,
    /// The idempotency mode the version will carry.
    pub idempotency: String,
}

/// `toolkits.import_openapi` answer.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ImportOpenApiOut {
    /// The draft's governed-asset id.
    pub draft_id: Uuid,
    /// The toolkit key.
    pub key: String,
    /// `draft`.
    pub status: String,
    /// The imported operations with their resolved defaults.
    pub operations: Vec<OperationOut>,
}

/// `tool_authoring.draft` input: an explicit operation list (the tool-request path's writer).
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DraftIn {
    /// The toolkit key.
    pub key: String,
    /// The toolkit's title.
    pub title: String,
    /// The destination alias; defaults to `key`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service: Option<String>,
    /// The owner label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// The registered source, for a new source; or `source_id` for an existing one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<DraftSourceIn>,
    /// An existing `tool_source` id (the MCP registration path).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_id: Option<Uuid>,
    /// The operations.
    pub operations: Vec<DraftOperationIn>,
}

/// The source document a draft names.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DraftSourceIn {
    /// `openapi` or `mcp`.
    pub kind: String,
    /// The destination alias.
    pub key: String,
    /// The registered base URL.
    pub base_url: String,
    /// The sealed secret's name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credential_alias: Option<String>,
    /// The host allowlist.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub egress: Option<Vec<String>>,
}

/// One operation a draft carries.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DraftOperationIn {
    /// The operation key.
    pub key: String,
    /// The HTTP method, for an OpenAPI operation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    /// The path, for an OpenAPI operation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// The remote tool name, for an MCP operation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mcp_tool: Option<String>,
    /// A summary.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// The closed input schema.
    pub input_schema: Value,
    /// The output schema.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_schema: Option<Value>,
    /// `read | write | spend | destructive`; absent is `read`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effect: Option<String>,
    /// `required | optional | forbidden`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idempotency: Option<String>,
    /// `1..=TOOL_TIMEOUT_SECS_CAP` (1,500 s); absent is 30.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_secs: Option<i32>,
    /// The result fields the broker redacts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub redact: Option<Vec<String>>,
    /// The operation's host allowlist.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub egress: Option<Vec<String>>,
}

/// `tool_authoring.validate` input.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ValidateIn {
    /// The draft to validate.
    pub draft_id: Uuid,
}

/// The validation report.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ValidateOut {
    /// The draft.
    pub draft_id: Uuid,
    /// The toolkit key.
    pub key: String,
    /// True when publication would accept the draft.
    pub valid: bool,
    /// The highest effect the published version would carry.
    pub max_effect: String,
    /// Every operation with its resolved defaults.
    pub operations: Vec<OperationOut>,
    /// Every finding; empty when `valid`.
    pub findings: Vec<Finding>,
}

/// A recorded replay for `tool_authoring.test`.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReplayIn {
    /// The operation key.
    pub operation: String,
    /// The request document the caller would send.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request: Option<Value>,
    /// The recorded response.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub response: Option<ReplayResponseIn>,
}

/// The recorded response of a replay.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReplayResponseIn {
    /// The status the destination answered.
    pub status: u16,
    /// The body it answered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<Value>,
}

/// `tool_authoring.test` input.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TestIn {
    /// The draft to contract-test.
    pub draft_id: Uuid,
    /// The recorded replay.
    pub replay: ReplayIn,
}

/// One contract check.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TestCheck {
    /// What was checked.
    pub check: String,
    /// Whether it held.
    pub ok: bool,
    /// Why it did not.
    pub detail: String,
}

/// `tool_authoring.test` answer.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TestOut {
    /// The draft.
    pub draft_id: Uuid,
    /// The operation tested.
    pub operation: String,
    /// True when every check held.
    pub passed: bool,
    /// The checks.
    pub checks: Vec<TestCheck>,
}

/// `tool_authoring.review` input.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReviewIn {
    /// The draft under review.
    pub draft_id: Uuid,
    /// `approve` or `reject`.
    pub decision: String,
    /// The reviewer's note.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// The person who reviewed a destructive tool — required for one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub named_approver: Option<String>,
}

/// `tool_authoring.review` answer.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ReviewOut {
    /// The draft.
    pub draft_id: Uuid,
    /// `in_review` or `archived`.
    pub status: String,
    /// The recorded decision.
    pub decision: String,
    /// The named approver, for a destructive tool.
    pub named_approver: Option<String>,
}

/// `tools.publish` input.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PublishIn {
    /// The validated draft.
    pub draft_id: Uuid,
    /// The decided gate; absent requests one and returns it pending.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approval_id: Option<Uuid>,
    /// The authoring job's own grant; its ceiling bounds the published effect.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub binding_id: Option<Uuid>,
}

/// `tools.publish` answer.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PublishOut {
    /// The draft.
    pub draft_id: Uuid,
    /// `pending_approval | published | unchanged`.
    pub outcome: String,
    /// The publication gate.
    pub approval_id: Option<Uuid>,
    /// The gate's status after this call.
    pub approval_status: String,
    /// How many decisions the tenant's policy requires.
    pub required_decisions: u16,
    /// `human` or `auto`.
    pub approver_kind: String,
    /// The toolkit version row, when one was written.
    pub toolkit_id: Option<Uuid>,
    /// The toolkit key.
    pub toolkit_key: String,
    /// The version this publish created.
    pub toolkit_version: Option<i64>,
    /// The content hash of the installed operation set.
    pub content_hash: Option<String>,
    /// The highest effect the version carries.
    pub max_effect: String,
}

/// `toolkits.register_mcp` input.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RegisterMcpIn {
    /// The destination alias.
    pub key: String,
    /// The title.
    pub title: String,
    /// The streamable-HTTP MCP endpoint (`https://mcp.example.com/mcp`).
    pub url: String,
    /// The sealed secret's name the broker sends as the bearer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credential_alias: Option<String>,
    /// `bearer` (default), `none` or `sealed-profile`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auth_adapter: Option<String>,
    /// The host allowlist; defaults to the URL's host.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub egress: Option<Vec<String>>,
}

/// `toolkits.register_mcp` answer.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RegisterMcpOut {
    /// The registered source.
    pub source_id: Uuid,
    /// The destination alias.
    pub key: String,
    /// `mcp`.
    pub kind: String,
    /// The registered URL.
    pub base_url: String,
    /// The credential alias.
    pub credential_alias: Option<String>,
    /// The host allowlist.
    pub egress: Vec<String>,
    /// `published`.
    pub status: String,
}

/// `toolkits.discover_mcp` input.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DiscoverMcpIn {
    /// The registered source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_id: Option<Uuid>,
    /// The registered source, by destination alias.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_key: Option<String>,
    /// The toolkit key; defaults to the source's alias.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// The toolkit title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// `toolkits.discover_mcp` answer.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DiscoverMcpOut {
    /// The draft the discovery wrote.
    pub draft_id: Uuid,
    /// The toolkit key.
    pub key: String,
    /// The discovered tool names, in the server's order.
    pub discovered: Vec<String>,
    /// How many operations the draft carries.
    pub operations: usize,
}

/// `tool_authoring.promote` input.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PromoteIn {
    /// The published tenant toolkit.
    pub toolkit_id: Uuid,
    /// The development project whose platform review sanctions the promotion.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub development_project_id: Option<Uuid>,
}

/// `tool_authoring.promote` answer.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PromoteOut {
    /// The request row.
    pub promotion_id: Uuid,
    /// The toolkit.
    pub toolkit_id: Uuid,
    /// The development project.
    pub development_project_id: Uuid,
    /// The approved review gate.
    pub review_approval_id: Uuid,
    /// The platform-catalogue version this promotion stamps on the request row. The record is
    /// stamped before the response is returned, so the promotion is never `requested` alone.
    pub platform_version: i64,
    /// `requested`.
    pub status: String,
}

// ── the actions ─────────────────────────────────────────────────────────────────────────

/// Import an OpenAPI 3.x document as a tool draft (`governed_asset(kind='tool_draft')`).
#[crate::action(
    name = "toolkits.import_openapi",
    version = 1,
    kind = "internal",
    scopes = ["tools:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn toolkits_import_openapi(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ImportOpenApiIn,
) -> Result<crate::spec::HandlerOutput<ImportOpenApiOut>, ActionError> {
    let key = input.key.trim().to_owned();
    if !valid_key(&key, "abcdefghijklmnopqrstuvwxyz") || key.contains('.') {
        return Err(invalid(
            "key",
            "invalid_value",
            "a toolkit key is lower_snake, starting with a letter",
        ));
    }
    let service = input
        .service
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(&key)
        .to_owned();
    let base_url = input.base_url.trim().trim_end_matches('/').to_owned();
    let Some(host) = host_of(&base_url) else {
        return Err(invalid(
            "base_url",
            "invalid_value",
            "the destination must be an absolute http(s) URL",
        ));
    };
    if input.base_url.contains('*') {
        return Err(invalid(
            "base_url",
            "invalid_value",
            "the destination may not be a wildcard",
        ));
    }
    let operations = parse_openapi(&input.document)?;
    if operations
        .iter()
        .any(|operation| operation.placement.is_some())
        && !reqwest::Url::parse(&base_url).is_ok_and(|url| parameters::plain_base(&url))
    {
        return Err(invalid(
            "base_url",
            "invalid_value",
            "a destination whose operations have parameters carries no query or fragment",
        ));
    }
    check_alias(&mut *tx, ctx.tenant, input.credential_alias.as_deref()).await?;
    let egress = input
        .egress
        .filter(|entries| !entries.is_empty())
        .unwrap_or_else(|| vec![host.clone()]);
    let toolkit = DraftToolkit {
        key: key.clone(),
        title: input.title.trim().to_owned(),
        service: service.clone(),
        owner: input
            .owner
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or("tenant")
            .to_owned(),
        auth_adapter: input.auth_adapter.unwrap_or_else(|| "bearer".to_owned()),
        source_kind: "openapi".to_owned(),
        source_key: service,
        base_url,
        credential_alias: input.credential_alias,
        egress,
        source_id: None,
        operations,
    };
    let meta = toolkit.to_meta();
    let body = serde_json::to_string(&input.document).unwrap_or_default();
    let draft = store::tool_authoring::upsert_draft_tx(
        &mut *tx,
        ctx.tenant,
        &store::tool_authoring::NewDraft {
            key: &key,
            title: &toolkit.title,
            body: &body,
            meta,
            author_id: Some(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| authoring_store_error(error, "toolkits.import_openapi"))?;

    let (resolved, _findings) = validate_draft(&toolkit);
    let operations = resolved
        .into_iter()
        .map(|(key, effect, idempotency)| OperationOut {
            key,
            effect: effect.as_str().to_owned(),
            idempotency,
        })
        .collect();
    Ok(crate::spec::HandlerOutput::created(ImportOpenApiOut {
        draft_id: draft.id,
        key,
        status: draft.status,
        operations,
    }))
}

/// Write or replace a draft from an explicit operation list.
#[crate::action(
    name = "tool_authoring.draft",
    version = 1,
    kind = "internal",
    scopes = ["tools:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn tool_authoring_draft(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DraftIn,
) -> Result<crate::spec::HandlerOutput<ValidateOut>, ActionError> {
    let key = input.key.trim().to_owned();
    if !valid_key(&key, "abcdefghijklmnopqrstuvwxyz") || key.contains('.') {
        return Err(invalid(
            "key",
            "invalid_value",
            "a toolkit key is lower_snake, starting with a letter",
        ));
    }
    let (source_kind, source_key, base_url, credential_alias, egress, source_id) =
        match (&input.source, input.source_id) {
            (Some(source), None) => {
                let base_url = source.base_url.trim().trim_end_matches('/').to_owned();
                if host_of(&base_url).is_none() || base_url.contains('*') {
                    return Err(invalid(
                        "source.base_url",
                        "invalid_value",
                        "the destination must be an absolute http(s) URL with no wildcard",
                    ));
                }
                let host = host_of(&base_url).expect("checked above");
                (
                    source.kind.clone(),
                    source.key.clone(),
                    base_url,
                    source.credential_alias.clone(),
                    source.egress.clone().unwrap_or_else(|| vec![host]),
                    None,
                )
            }
            (None, Some(source_id)) => {
                let source = store::tool_authoring::source_tx(&mut *tx, ctx.tenant, source_id)
                    .await
                    .map_err(|error| authoring_store_error(error, "tool_authoring.draft"))?
                    .ok_or_else(|| invalid("source_id", "not_found", "no such source"))?;
                (
                    source.kind,
                    source.key,
                    source.base_url,
                    source.credential_alias,
                    strings(Some(&source.egress)),
                    Some(source.id),
                )
            }
            _ => {
                return Err(invalid(
                    "source",
                    "invalid_value",
                    "a draft names exactly one source (`source` or `source_id`)",
                ));
            }
        };
    check_alias(&mut *tx, ctx.tenant, credential_alias.as_deref()).await?;
    if source_kind == "openapi"
        && let Some(operation) = input.operations.iter().find(|operation| {
            operation
                .path
                .as_deref()
                .is_some_and(|path| !path.starts_with('/'))
        })
    {
        return Err(invalid(
            &format!("operations.{}.path", operation.key),
            "path_invalid",
            "a path begins with a slash",
        ));
    }
    let operations = input
        .operations
        .into_iter()
        .map(|operation| DraftOperation {
            key: operation.key,
            method: operation.method,
            path: operation.path,
            placement: None,
            mcp_tool: operation.mcp_tool,
            summary: operation.summary.unwrap_or_default(),
            input_schema: operation.input_schema,
            output_schema: operation.output_schema,
            effect: operation.effect,
            idempotency: operation.idempotency,
            timeout_secs: operation
                .timeout_secs
                .unwrap_or(30)
                .clamp(1, crate::toolkits::manifest::TOOL_TIMEOUT_SECS_CAP),
            redact: operation.redact.unwrap_or_default(),
            egress: operation.egress.unwrap_or_default(),
        })
        .collect();
    let toolkit = DraftToolkit {
        key: key.clone(),
        title: input.title.trim().to_owned(),
        service: input.service.unwrap_or_else(|| source_key.clone()),
        owner: input.owner.unwrap_or_else(|| "tenant".to_owned()),
        auth_adapter: "bearer".to_owned(),
        source_kind,
        source_key,
        base_url,
        credential_alias,
        egress,
        source_id,
        operations,
    };
    let meta = toolkit.to_meta();
    let draft = store::tool_authoring::upsert_draft_tx(
        &mut *tx,
        ctx.tenant,
        &store::tool_authoring::NewDraft {
            key: &key,
            title: &toolkit.title,
            body: "",
            meta,
            author_id: Some(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| authoring_store_error(error, "tool_authoring.draft"))?;
    let out = validate_out(draft.id, &toolkit);
    Ok(crate::spec::HandlerOutput::created(out))
}

fn validate_out(draft_id: Uuid, toolkit: &DraftToolkit) -> ValidateOut {
    let (resolved, findings) = validate_draft(toolkit);
    let max = max_effect(&resolved);
    ValidateOut {
        draft_id,
        key: toolkit.key.clone(),
        valid: findings.is_empty(),
        max_effect: max.as_str().to_owned(),
        operations: resolved
            .into_iter()
            .map(|(key, effect, idempotency)| OperationOut {
                key,
                effect: effect.as_str().to_owned(),
                idempotency,
            })
            .collect(),
        findings,
    }
}

async fn load_toolkit(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    draft_id: Uuid,
) -> Result<(store::tool_authoring::DraftRecord, DraftToolkit), ActionError> {
    let draft = store::tool_authoring::draft_tx(&mut *tx, ctx.tenant, draft_id)
        .await
        .map_err(|error| authoring_store_error(error, "tool draft"))?
        .ok_or_else(|| ActionError::resource_not_found("tool draft"))?;
    let toolkit = DraftToolkit::from_meta(&draft.meta)?;
    Ok((draft, toolkit))
}

/// [`load_toolkit`] for an action that writes the draft back: the draft stays locked, so a
/// change made in between is neither lost nor overlooked.
async fn lock_toolkit(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    draft_id: Uuid,
) -> Result<(store::tool_authoring::DraftRecord, DraftToolkit), ActionError> {
    let draft = store::tool_authoring::draft_for_update_tx(&mut *tx, ctx.tenant, draft_id)
        .await
        .map_err(|error| authoring_store_error(error, "tool draft"))?
        .ok_or_else(|| ActionError::resource_not_found("tool draft"))?;
    let toolkit = DraftToolkit::from_meta(&draft.meta)?;
    Ok((draft, toolkit))
}

/// Validate a draft: the closed schema, the effect/idempotency rules and the egress.
#[crate::action(
    name = "tool_authoring.validate",
    version = 1,
    kind = "internal",
    scopes = ["tools:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn tool_authoring_validate(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ValidateIn,
) -> Result<ValidateOut, ActionError> {
    let (draft, toolkit) = load_toolkit(&mut *tx, &ctx, input.draft_id).await?;
    Ok(validate_out(draft.id, &toolkit))
}

/// Contract-test a draft against a recorded replay.
#[crate::action(
    name = "tool_authoring.test",
    version = 1,
    kind = "internal",
    scopes = ["tools:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn tool_authoring_test(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: TestIn,
) -> Result<TestOut, ActionError> {
    let (draft, toolkit) = lock_toolkit(&mut *tx, &ctx, input.draft_id).await?;
    let (resolved, findings) = validate_draft(&toolkit);
    let mut checks = vec![TestCheck {
        check: "draft_validates".to_owned(),
        ok: findings.is_empty(),
        detail: if findings.is_empty() {
            String::new()
        } else {
            findings
                .iter()
                .map(|finding| format!("{}: {}", finding.field, finding.detail))
                .collect::<Vec<_>>()
                .join("; ")
        },
    }];
    let operation = toolkit
        .operations
        .iter()
        .find(|operation| operation.key == input.replay.operation);
    match operation {
        None => checks.push(TestCheck {
            check: "operation_exists".to_owned(),
            ok: false,
            detail: format!("the draft has no operation {:?}", input.replay.operation),
        }),
        Some(operation) => {
            checks.push(TestCheck {
                check: "operation_exists".to_owned(),
                ok: true,
                detail: String::new(),
            });
            if let Some(request) = &input.replay.request {
                let errors = crate::spec::validate_input(&operation.input_schema, request);
                checks.push(TestCheck {
                    check: "request_matches_closed_schema".to_owned(),
                    ok: errors.is_empty(),
                    detail: errors
                        .iter()
                        .map(|error| format!("{}: {}", error.field, error.detail))
                        .collect::<Vec<_>>()
                        .join("; "),
                });
            }
            if let Some(response) = &input.replay.response {
                let status_ok = (200..300).contains(&response.status);
                checks.push(TestCheck {
                    check: "replay_status_is_success".to_owned(),
                    ok: status_ok,
                    detail: if status_ok {
                        String::new()
                    } else {
                        format!("the recorded replay answered {}", response.status)
                    },
                });
                if let (Some(schema), Some(body)) = (&operation.output_schema, &response.body) {
                    let errors = crate::spec::validate_input(schema, body);
                    checks.push(TestCheck {
                        check: "replay_body_matches_output_schema".to_owned(),
                        ok: errors.is_empty(),
                        detail: errors
                            .iter()
                            .map(|error| format!("{}: {}", error.field, error.detail))
                            .collect::<Vec<_>>()
                            .join("; "),
                    });
                }
            }
        }
    }
    let _ = resolved;
    let passed = checks.iter().all(|check| check.ok);

    // §11.5 item 1 — the result is recorded on the draft, bound to its current content hash.
    // `tools.publish` reads it and refuses a draft without a passing replay for every operation.
    let content_hash = draft_content_hash_of(&toolkit);
    let mut meta = draft.meta.clone();
    if !meta.is_object() {
        meta = json!({});
    }
    let tested_result = json!({
        "passed": passed,
        "content_hash": content_hash.clone(),
        "tested_at": Utc::now(),
        "tested_by": ctx.actor_id,
        "checks": serde_json::to_value(&checks).unwrap_or_default(),
    });
    if let Some(object) = meta.as_object_mut() {
        let same_content = object
            .get("contract_tests")
            .and_then(Value::as_object)
            .is_some_and(|tests| {
                tests.get("content_hash").and_then(Value::as_str) == Some(content_hash.as_str())
            });
        let mut operations = if same_content {
            object
                .get("contract_tests")
                .and_then(Value::as_object)
                .and_then(|tests| tests.get("operations"))
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default()
        } else {
            serde_json::Map::new()
        };
        operations.insert(input.replay.operation.clone(), tested_result);
        object.insert(
            "contract_tests".to_owned(),
            json!({
                "content_hash": content_hash,
                "operations": Value::Object(operations),
            }),
        );
    }
    store::tool_authoring::set_draft_meta_tx(&mut *tx, ctx.tenant, draft.id, &meta)
        .await
        .map_err(|error| authoring_store_error(error, "tool_authoring.test"))?;

    Ok(TestOut {
        draft_id: draft.id,
        operation: input.replay.operation,
        passed,
        checks,
    })
}

/// Record the security review of a draft. A destructive tool needs a named approver.
#[crate::action(
    name = "tool_authoring.review",
    version = 1,
    kind = "internal",
    scopes = ["tools:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn tool_authoring_review(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ReviewIn,
) -> Result<ReviewOut, ActionError> {
    let (draft, toolkit) = lock_toolkit(&mut *tx, &ctx, input.draft_id).await?;
    if draft.status == "approved" {
        return Err(ActionError::new(
            409,
            "draft_published",
            "a published draft cannot be reviewed again",
        ));
    }
    let decision = input.decision.trim();
    if decision != "approve" && decision != "reject" {
        return Err(invalid(
            "decision",
            "invalid_value",
            "the review decision is `approve` or `reject`",
        ));
    }
    let (resolved, findings) = validate_draft(&toolkit);
    let max = max_effect(&resolved);
    let named = input
        .named_approver
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    if decision == "approve" && max == Effect::Destructive && named.is_none() {
        return Err(ActionError::new(
            422,
            "approver_required",
            "a destructive tool needs a named approver at review",
        ));
    }
    let mut meta = draft.meta.clone();
    if let Some(object) = meta.as_object_mut() {
        object.insert(
            "review".to_owned(),
            json!({
                "decision": decision,
                "note": input.note.unwrap_or_default(),
                "named_approver": named,
                "reviewer_id": ctx.actor_id,
                "reviewed_at": Utc::now(),
                "findings": findings.len(),
            }),
        );
    }
    let status = if decision == "approve" {
        "in_review"
    } else {
        "archived"
    };
    let record = store::tool_authoring::set_draft_status_tx(
        &mut *tx,
        ctx.tenant,
        draft.id,
        status,
        Some(&meta),
        &format!("review:{decision}"),
        Some(ctx.actor_id),
    )
    .await
    .map_err(|error| authoring_store_error(error, "tool_authoring.review"))?;
    Ok(ReviewOut {
        draft_id: record.id,
        status: record.status,
        decision: decision.to_owned(),
        named_approver: named,
    })
}

fn policy_of(policy: Option<ApprovalPolicy>) -> ApprovalPolicy {
    policy.unwrap_or_else(|| ApprovalPolicy::default_for(PUBLISH_GATE))
}

/// The publication gate's terms as the tenant configured them.
fn publication_policy(
    policy: &ApprovalPolicy,
) -> Result<(u16, Option<chrono::DateTime<Utc>>), ActionError> {
    if policy.required_decisions == 0 || policy.required_decisions > 255 {
        return Err(ActionError::new(
            500,
            "policy_invalid",
            "the publication policy's required_decisions is outside 1..=255",
        ));
    }
    Ok((policy.required_decisions, policy.expires_at))
}

fn auto_publication_admits(policy: &ApprovalPolicy, max: Effect) -> bool {
    if policy.approver_kind != ApproverKind::Auto {
        return false;
    }
    if !auto_merge_in_force(policy.expires_at, Utc::now()) {
        return false;
    }
    let allowed = policy
        .conditions
        .get("max_effect")
        .and_then(Value::as_str)
        .and_then(Effect::parse)
        .unwrap_or(Effect::Read);
    max.rank() <= allowed.rank()
}

/// How many operations and hosts a gate's description lists before it counts the rest.
const DESCRIBED_ITEMS: usize = 20;

/// The way forward every refused approval names.
const REQUEST_A_NEW_GATE: &str =
    "call tools.publish without approval_id to request a gate for the current content";

/// The destination terms a published version calls with.
///
/// A registered source is immutable and wins over what the draft declares, so an approver is
/// shown the registered terms wherever the publication would use them.
#[derive(Clone, Debug, PartialEq, Eq)]
struct SourceTerms {
    kind: String,
    key: String,
    base_url: String,
    auth_adapter: String,
    credential_alias: Option<String>,
    egress: Vec<String>,
}

impl SourceTerms {
    fn registered(source: &store::tool_authoring::SourceRecord) -> Self {
        Self {
            kind: source.kind.clone(),
            key: source.key.clone(),
            base_url: source.base_url.trim_end_matches('/').to_owned(),
            auth_adapter: source.auth_adapter.clone(),
            credential_alias: source.credential_alias.clone(),
            egress: strings(Some(&source.egress)),
        }
    }

    fn declared(toolkit: &DraftToolkit) -> Self {
        Self {
            kind: toolkit.source_kind.clone(),
            key: toolkit.source_key.clone(),
            base_url: toolkit.base_url.trim_end_matches('/').to_owned(),
            auth_adapter: toolkit.auth_adapter.clone(),
            credential_alias: toolkit.credential_alias.clone(),
            egress: source_egress(toolkit),
        }
    }
}

/// The terms the draft would publish with now: its registered source, the source already
/// registered under its alias for the same URL, or the one publication will register.
async fn source_terms_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    toolkit: &DraftToolkit,
) -> Result<SourceTerms, ActionError> {
    if let Some(source_id) = toolkit.source_id {
        let source = store::tool_authoring::source_tx(&mut *tx, ctx.tenant, source_id)
            .await
            .map_err(|error| authoring_store_error(error, "tools.publish"))?
            .ok_or_else(|| ActionError::resource_not_found("tool source"))?;
        return Ok(SourceTerms::registered(&source));
    }
    let declared = SourceTerms::declared(toolkit);
    let registered =
        store::tool_authoring::source_by_key_tx(&mut *tx, ctx.tenant, &toolkit.source_key)
            .await
            .map_err(|error| authoring_store_error(error, "tools.publish"))?
            .map(|source| SourceTerms::registered(&source))
            // Another URL or kind under this alias is refused as `source_conflict` below.
            .filter(|terms| terms.kind == declared.kind && terms.base_url == declared.base_url);
    Ok(registered.unwrap_or(declared))
}

/// Everything an approver of a publication relies on: the whole draft, the destination it will
/// use, each operation's resolved effect and idempotency, and a destructive tool's named
/// approver. That name is shown and compared as text; who may decide is the policy's question.
/// The value behind a credential alias is not part of it; the alias is.
struct PublicationContent<'a> {
    toolkit: &'a DraftToolkit,
    source: SourceTerms,
    resolved: &'a [(String, Effect, String)],
    named_approver: Option<&'a str>,
}

impl PublicationContent<'_> {
    fn hash(&self) -> String {
        conveyor_domain::compare::content_hash(&json!({
            "draft_content_hash": draft_content_hash_of(self.toolkit),
            "source": {
                "kind": self.source.kind,
                "key": self.source.key,
                "base_url": self.source.base_url,
                "auth_adapter": self.source.auth_adapter,
                "credential_alias": self.source.credential_alias,
                "egress": self.source.egress,
            },
            "operations": self.resolved.iter().map(|(key, effect, idempotency)| json!({
                "key": key,
                "effect": effect.as_str(),
                "idempotency": idempotency,
            })).collect::<Vec<_>>(),
            "named_approver": self.named_approver,
        }))
    }

    /// What the approver reads. Values an author typed are quoted and escaped, so none of them
    /// can pass for another term. The counts per effect and per method come before any list and
    /// before the first value an author typed, so neither the number of operations nor the
    /// length of a name can hide one. In a list `DELETE` comes first, then the highest effect.
    fn describe(&self, hash: &str) -> String {
        let max = max_effect(self.resolved);
        let declared: std::collections::BTreeMap<&str, &DraftOperation> = self
            .toolkit
            .operations
            .iter()
            .map(|operation| (operation.key.as_str(), operation))
            .collect();
        let mut operations: Vec<(&DraftOperation, Effect)> = self
            .resolved
            .iter()
            .filter_map(|(key, effect, _)| Some((*declared.get(key.as_str())?, *effect)))
            .collect();
        operations.sort_by_key(|(operation, effect)| {
            (
                called_method(operation) != "DELETE",
                std::cmp::Reverse(effect.rank()),
            )
        });
        let mut shown = Vec::with_capacity(operations.len());
        let mut writing_reads = Vec::new();
        let mut effects = Vec::with_capacity(operations.len());
        let mut methods = Vec::with_capacity(operations.len());
        for (operation, effect) in operations {
            let method = called_method(operation);
            shown.push(described_operation(operation, effect));
            if effect == Effect::Read && operation.mcp_tool.is_none() && method != "GET" {
                writing_reads.push(format!("{:?} ({method:?})", operation.key));
            }
            effects.push(effect.as_str());
            methods.push(method);
        }
        let attention = if writing_reads.is_empty() {
            String::new()
        } else {
            format!(
                " Attention: {} operation(s) count as read but use a writing method: {}.",
                writing_reads.len(),
                listed(&writing_reads)
            )
        };
        let hosts: Vec<String> = self
            .source
            .egress
            .iter()
            .map(|host| format!("{host:?}"))
            .collect();
        let credential = match &self.source.credential_alias {
            Some(alias) => format!("{alias:?}"),
            None => "none".to_owned(),
        };
        let mut text = format!(
            "Publish {} operation(s); highest effect: {}; by effect: {}; by method: {}; \
             content {hash}.{attention} Toolkit {:?}. Destination {:?} ({}) at {:?}; \
             authentication: {:?}; credential alias: {credential}; allowed hosts: {}. \
             Operations: {}.",
            shown.len(),
            max.as_str(),
            counted(&effects),
            counted(&methods),
            self.toolkit.key,
            self.source.key,
            self.source.kind,
            self.source.base_url,
            self.source.auth_adapter,
            listed(&hosts),
            listed(&shown),
        );
        if let Some(name) = self.named_approver {
            text.push_str(&format!(" Named approver: {name:?}."));
        }
        text
    }
}

/// The HTTP method an operation calls, or `MCP` for a tool of an MCP server. A gate describes
/// a draft without findings, so the method is one of [`OPENAPI_METHODS`].
fn called_method(operation: &DraftOperation) -> &str {
    if operation.mcp_tool.is_some() {
        return "MCP";
    }
    operation.method.as_deref().unwrap_or("none")
}

/// How often each value occurs, in the order the values first occur: `DELETE 1, POST 25`.
fn counted(values: &[&str]) -> String {
    let mut counts: Vec<(&str, usize)> = Vec::new();
    for &value in values {
        match counts.iter_mut().find(|(known, _)| *known == value) {
            Some((_, count)) => *count += 1,
            None => counts.push((value, 1)),
        }
    }
    counts
        .iter()
        .map(|(value, count)| format!("{value} {count}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// One operation as its approver reads it: the call it makes, and whether it carries
/// parameters, a body and redacted fields. The draft holds their full terms.
fn described_operation(operation: &DraftOperation, effect: Effect) -> String {
    let properties = operation
        .input_schema
        .get("properties")
        .and_then(Value::as_object)
        .map_or(0, serde_json::Map::len);
    let (call, parameters, body) = match (&operation.mcp_tool, &operation.placement) {
        (Some(tool), _) => (format!("MCP tool {tool:?}"), properties, false),
        (None, placement) => {
            let method = operation.method.as_deref().unwrap_or_default();
            let path = operation.path.as_deref().unwrap_or_default();
            let (parameters, body) = match placement {
                Some(placement) => (placement.parameter_count(), placement.has_body()),
                // Without a placement the whole input is the query or the body.
                None if matches!(method, "GET" | "DELETE") => (properties, false),
                None => (0, properties > 0),
            };
            (format!("{method:?} {path:?}"), parameters, body)
        }
    };
    let declared = match operation.effect.as_deref() {
        None | Some("") => ", not declared",
        Some(_) => "",
    };
    format!(
        "{:?} ({}{declared}; {call}; parameters: {parameters}; body: {}; redacted fields: {})",
        operation.key,
        effect.as_str(),
        if body { "yes" } else { "no" },
        operation.redact.len()
    )
}

fn listed(items: &[String]) -> String {
    let shown = items
        .iter()
        .take(DESCRIBED_ITEMS)
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    if items.len() <= DESCRIBED_ITEMS {
        return shown;
    }
    format!(
        "{shown} [list cut off: {DESCRIBED_ITEMS} of {} shown, the draft holds them all]",
        items.len()
    )
}

/// The gate must record exactly the content it is used for now.
pub(crate) fn require_approved_content(
    record: &store::approval::ApprovalRecord,
    content_hash: &str,
    way_forward: &str,
) -> Result<(), ActionError> {
    let id = record.approval.id;
    match record.meta.get("content_hash").and_then(Value::as_str) {
        Some(approved) if approved == content_hash => Ok(()),
        Some(_) => Err(ActionError::new(
            409,
            "approval_content_changed",
            format!("approval {id} was requested for other content; {way_forward}"),
        )),
        None => Err(ActionError::new(
            409,
            "approval_content_unproven",
            format!("approval {id} records no content; {way_forward}"),
        )),
    }
}

/// Whether the requester decided their own gate (§5.4). D77's one-person tenant is the one
/// exception, and the decision writer records it on the decision itself.
pub(crate) fn is_self_decision(
    record: &store::approval::ApprovalRecord,
    decision: &store::approval::ApprovalDecisionRecord,
) -> bool {
    let sole_holder = decision
        .via
        .as_ref()
        .and_then(|via| via.get("sole_holder_waiver"))
        .and_then(Value::as_bool);
    record.requested_by == Some(decision.approver_id) && sole_holder != Some(true)
}

/// Whether the decision was taken under a delegation document instead of by its own approver.
fn is_delegated(decision: &store::approval::ApprovalDecisionRecord) -> bool {
    decision
        .via
        .as_ref()
        .and_then(|via| via.get("delegation_ref"))
        .is_some_and(|reference| !reference.is_null())
}

/// Whether a meeting recorded the decision: the position of a seat, not an approver's own
/// answer to this gate.
fn is_by_meeting(decision: &store::approval::ApprovalDecisionRecord) -> bool {
    decision
        .via
        .as_ref()
        .and_then(|via| via.get("surface"))
        .and_then(Value::as_str)
        == Some("meeting")
}

/// Whether persons decided the gate. Every rule here that needs a person asks this, and the
/// store alone decides who counts as one.
pub(crate) async fn decided_by_persons_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    approval_id: Uuid,
) -> Result<bool, ActionError> {
    store::approval::approved_by_persons_tx(&mut *tx, ctx.tenant, approval_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "read who decided the gate");
            ActionError::internal()
        })
}

/// A gate that only persons other than its requester may have decided.
///
/// Changing who approves a publication rests on this: the setting would otherwise be decided by
/// the kind of approver it admits.
pub(crate) async fn require_decided_by_other_persons_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    action: &str,
    approval_id: Uuid,
) -> Result<store::approval::ApprovalRecord, ActionError> {
    let read_failed = |error: store::ApprovalStoreError| {
        tracing::error!(%error, action, "read the gate and its decisions");
        ActionError::internal()
    };
    let record = store::approval::get_approval_tx(&mut *tx, ctx.tenant, approval_id)
        .await
        .map_err(read_failed)?
        .ok_or_else(|| ActionError::resource_not_found("approval"))?;
    let decisions =
        store::approval::list_decisions_for_approvals_tx(&mut *tx, ctx.tenant, &[approval_id])
            .await
            .map_err(read_failed)?;
    let not_their_own = decisions.iter().any(|decision| {
        decision.decision == "approve"
            && (is_self_decision(&record, decision) || is_by_meeting(decision))
    });
    if not_their_own || !decided_by_persons_tx(&mut *tx, ctx, approval_id).await? {
        return Err(ActionError::new(
            403,
            "person_decision_required",
            format!(
                "approval {approval_id} does not authorise {action}: a person other than the \
                 requester must approve this change with approvals.decide; request a new gate"
            ),
        ));
    }
    Ok(record)
}

/// The gate's quorum, counted again at publication from the recorded decisions.
///
/// Only a decision its approver took directly counts. A meeting's does not. A delegated one
/// counts only when its document covers this gate and draft; a document has no way to state
/// that today, so none counts.
///
/// People decide by default. The tenant's policy for this gate may admit one more kind of
/// approver (D43, D50); the policy is the current one, so a kind it no longer names no longer
/// counts. Persons alone or the admitted kind alone reach the quorum, not both together.
///
/// For a destructive tool only persons' decisions count.
async fn require_counted_quorum_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    record: &store::approval::ApprovalRecord,
    policy: &ApprovalPolicy,
) -> Result<(), ActionError> {
    let id = record.approval.id;
    let refuse = |code: &'static str, reason: &str| {
        ActionError::new(
            403,
            code,
            format!("approval {id} does not count: {reason}; {REQUEST_A_NEW_GATE}"),
        )
    };
    let mut decisions =
        store::approval::list_decisions_for_approvals_tx(&mut *tx, ctx.tenant, &[id])
            .await
            .map_err(|error| {
                tracing::error!(%error, "read the publication gate's decisions");
                ActionError::internal()
            })?;
    decisions.retain(|decision| decision.decision == "approve");
    let required = usize::from(record.approval.required_decisions);
    if decisions
        .iter()
        .any(|decision| is_self_decision(record, decision))
    {
        return Err(refuse(
            "approval_quorum_missing",
            "the requester decided their own gate",
        ));
    }
    let by_meeting = decisions.iter().any(is_by_meeting);
    let delegated = decisions.iter().any(is_delegated);
    decisions.retain(|decision| !is_by_meeting(decision) && !is_delegated(decision));
    if decisions.len() < required && by_meeting {
        return Err(refuse(
            "meeting_decision_not_counted",
            "a meeting recorded a decision, and a publication counts only what an approver \
             decides with approvals.decide",
        ));
    }
    if decisions.len() < required && delegated {
        return Err(refuse(
            "delegation_not_covering",
            "a decision was delegated, and its document does not state that it covers this gate",
        ));
    }
    if decisions.len() < required {
        return Err(refuse(
            "approval_quorum_missing",
            "an approving decision is missing",
        ));
    }
    let admitted_kind = match policy.approver_kind {
        ApproverKind::Human | ApproverKind::Auto => None,
        kind => Some(kind.as_str()),
    };
    let by_admitted_kind = decisions
        .iter()
        .filter(|decision| Some(decision.decided_by_kind.as_str()) == admitted_kind)
        .count();
    if by_admitted_kind < required && !decided_by_persons_tx(&mut *tx, ctx, id).await? {
        return Err(refuse(
            "approver_kind_not_admitted",
            "neither persons nor the one other kind of approver that the tenant's policy names \
             reached the quorum alone",
        ));
    }
    Ok(())
}

/// Publish a validated draft behind the tenant's publication gate.
#[crate::action(
    name = "tools.publish",
    version = 1,
    kind = "internal",
    scopes = ["tools:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn tool_authoring_publish(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PublishIn,
) -> Result<PublishOut, ActionError> {
    // The draft stays locked to the end, so what is compared with the approval is published.
    let (draft, toolkit) = lock_toolkit(&mut *tx, &ctx, input.draft_id).await?;

    let (resolved, findings) = validate_draft(&toolkit);
    if !findings.is_empty() {
        return Err(finding_error(&findings));
    }
    let max = max_effect(&resolved);

    // P2 (#3139) — every publication names the authoring job's binding, so omitting
    // `binding_id` cannot skip the ceiling check (§11.6 final sentence).
    let Some(binding_id) = input.binding_id else {
        return Err(ActionError::new(
            422,
            "binding_required",
            "tools.publish requires the authoring job's binding_id; the effect ceiling cannot be skipped",
        ));
    };
    let grant = store::tool_authoring::binding_grant_tx(&mut *tx, ctx.tenant, binding_id)
        .await
        .map_err(|error| authoring_store_error(error, "tools.publish"))?
        .ok_or_else(|| ActionError::resource_not_found("tool binding"))?;
    if !grant.enabled {
        return Err(ActionError::new(
            403,
            "binding_disabled",
            "the authoring job's binding is disabled",
        ));
    }
    let ceiling = Effect::parse(&grant.effect_ceiling).ok_or_else(|| {
        ActionError::new(
            500,
            "binding_invalid",
            "the authoring job's binding carries an unknown ceiling",
        )
    })?;
    if max.rank() > ceiling.rank() {
        return Err(ActionError::new(
            403,
            "effect_ceiling",
            format!(
                "this binding allows at most {} and the draft publishes a {} tool",
                ceiling.as_str(),
                max.as_str()
            ),
        ));
    }

    // P1 (#3139) — a draft publishes only with a passing recorded replay for every operation
    // at its current content hash (§11.5 item 1).
    require_recorded_replays(&draft.meta, &toolkit)?;

    // A draft publishes once: a second call answers `unchanged` rather than bumping a version.
    if let Some((toolkit_id, toolkit_key, toolkit_version, meta)) =
        store::tool_authoring::published_for_draft_tx(&mut *tx, ctx.tenant, draft.id)
            .await
            .map_err(|error| authoring_store_error(error, "tools.publish"))?
    {
        return Ok(PublishOut {
            draft_id: draft.id,
            outcome: "unchanged".to_owned(),
            approval_id: None,
            approval_status: "approved".to_owned(),
            required_decisions: 1,
            approver_kind: "human".to_owned(),
            toolkit_id: Some(toolkit_id),
            toolkit_key,
            toolkit_version: Some(toolkit_version),
            content_hash: meta
                .get("content_hash")
                .and_then(Value::as_str)
                .map(str::to_owned),
            max_effect: meta
                .get("max_effect")
                .and_then(Value::as_str)
                .unwrap_or("read")
                .to_owned(),
        });
    }

    if draft.status == "archived" {
        return Err(ActionError::new(
            409,
            "draft_rejected",
            "the last review rejected this draft; tool_authoring.review records an approving one",
        ));
    }

    let policy = policy_of(
        store::approval_policy::get(&mut *tx, ctx.tenant, PUBLISH_GATE)
            .await
            .map_err(|error| {
                tracing::error!(%error, "read the publication policy");
                ActionError::internal()
            })?,
    );
    let (required_decisions, expires_at) = publication_policy(&policy)?;

    // P2.3 — a destructive tool needs a named approver, and an auto/waived policy is not one.
    let named_approver = draft
        .meta
        .pointer("/review/named_approver")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty() && max == Effect::Destructive);
    if max == Effect::Destructive {
        if named_approver.is_none() {
            return Err(ActionError::new(
                422,
                "approver_required",
                "a destructive tool needs a named approver at review",
            ));
        }
        if policy.approval == ApprovalRequirement::Waived
            || policy.approver_kind != ApproverKind::Human
        {
            return Err(ActionError::new(
                422,
                "approver_required",
                "a destructive tool needs a policy that names a human approver",
            ));
        }
    }

    let content = PublicationContent {
        toolkit: &toolkit,
        source: source_terms_tx(&mut *tx, &ctx, &toolkit).await?,
        resolved: &resolved,
        named_approver,
    };
    let approved_content_hash = content.hash();
    let gate_meta = json!({
        "target": draft.id.to_string(),
        "draft_id": draft.id.to_string(),
        "toolkit_key": toolkit.key,
        "max_effect": max.as_str(),
        "content_hash": approved_content_hash,
        "description": content.describe(&approved_content_hash),
    });
    // A caller that names a decided gate is continuing a request; the gate must be THIS
    // draft's publication gate, whatever its status. A caller that names none is asking for
    // one, and gets the pending row (the unique index keeps it single).
    let (mut record, _created) = match input.approval_id {
        Some(approval_id) => {
            let record = store::approval::get_approval_tx(&mut *tx, ctx.tenant, approval_id)
                .await
                .map_err(|error| {
                    tracing::error!(%error, "read the named approval");
                    ActionError::internal()
                })?
                .ok_or_else(|| {
                    ActionError::new(
                        404,
                        "approval_not_found",
                        format!("no approval {approval_id} in this tenant"),
                    )
                })?;
            let named_draft = record
                .meta
                .get("draft_id")
                .and_then(Value::as_str)
                .unwrap_or_default();
            if record.approval.gate != PUBLISH_GATE
                || record.approval.kind != store::tool_authoring::GATE_KIND
                || named_draft != draft.id.to_string()
            {
                return Err(ActionError::new(
                    403,
                    "approval_wrong_gate",
                    format!("approval {approval_id} is not this draft's publication gate"),
                ));
            }
            (record, false)
        }
        None => store::tool_authoring::request_publication_gate_tx(
            &mut *tx,
            ctx.tenant,
            draft.id,
            required_decisions,
            Some(ctx.actor_id),
            expires_at,
            &approved_content_hash,
            &gate_meta,
        )
        .await
        .map_err(|error| authoring_store_error(error, "tools.publish"))?,
    };

    if matches!(
        record.approval.status,
        conveyor_domain::ApprovalStatus::Rejected
            | conveyor_domain::ApprovalStatus::Expired
            | conveyor_domain::ApprovalStatus::Voided
    ) {
        return Err(ActionError::new(
            403,
            "approval_not_approved",
            format!(
                "the publication gate is {}; {REQUEST_A_NEW_GATE}",
                record.approval.status.as_str()
            ),
        ));
    }
    // An approval publishes one version. A repeat of that publication answered `unchanged` above.
    if let Some(published) = record.meta.get("published").filter(|used| !used.is_null()) {
        return Err(ActionError::new(
            409,
            "approval_already_used",
            format!(
                "approval {} published version {} of this toolkit; {REQUEST_A_NEW_GATE}",
                record.approval.id,
                published.get("toolkit_version").unwrap_or(&Value::Null)
            ),
        ));
    }
    // Before any decision is relied on or taken: the rule below decides this content or none.
    require_approved_content(&record, &approved_content_hash, REQUEST_A_NEW_GATE)?;

    // The earned auto path: only a non-destructive draft inside the policy's terms, and the
    // decision row says `rule` because a policy has no principal.
    let mut decided_by_policy = false;
    if record.approval.status == conveyor_domain::ApprovalStatus::Pending
        && max != Effect::Destructive
        && auto_publication_admits(&policy, max)
    {
        let policy_document = json!({
            "action": PUBLISH_GATE,
            "approver_kind": policy.approver_kind.as_str(),
            "conditions": policy.conditions,
            "expires_at": policy.expires_at,
        });
        store::tool_authoring::auto_approve_tx(
            &mut *tx,
            ctx.tenant,
            record.approval.id,
            ctx.actor_id,
            &policy_document,
        )
        .await
        .map_err(|error| authoring_store_error(error, "tools.publish"))?;
        decided_by_policy = true;
        record = store::approval::get_approval_tx(&mut *tx, ctx.tenant, record.approval.id)
            .await
            .map_err(|_| ActionError::internal())?
            .ok_or_else(ActionError::internal)?;
    }

    if record.approval.status != conveyor_domain::ApprovalStatus::Approved {
        return Ok(PublishOut {
            draft_id: draft.id,
            outcome: "pending_approval".to_owned(),
            approval_id: Some(record.approval.id),
            approval_status: record.approval.status.as_str().to_owned(),
            required_decisions,
            approver_kind: policy.approver_kind.as_str().to_owned(),
            toolkit_id: None,
            toolkit_key: toolkit.key,
            toolkit_version: None,
            content_hash: None,
            max_effect: max.as_str().to_owned(),
        });
    }

    // The policy's own decision was taken above, in this transaction and for this content.
    if !decided_by_policy {
        require_counted_quorum_tx(&mut *tx, &ctx, &record, &policy).await?;
    }

    // ── the version ───────────────────────────────────────────────────────────────────
    let source = match toolkit.source_id {
        Some(source_id) => store::tool_authoring::source_tx(&mut *tx, ctx.tenant, source_id)
            .await
            .map_err(|error| authoring_store_error(error, "tools.publish"))?
            .ok_or_else(|| ActionError::resource_not_found("tool source"))?,
        None => {
            check_alias(&mut *tx, ctx.tenant, toolkit.credential_alias.as_deref()).await?;
            let egress = source_egress(&toolkit);
            store::tool_authoring::insert_source_tx(
                &mut *tx,
                ctx.tenant,
                &store::tool_authoring::NewSource {
                    key: &toolkit.source_key,
                    title: &toolkit.title,
                    kind: &toolkit.source_kind,
                    base_url: &toolkit.base_url,
                    auth_adapter: &toolkit.auth_adapter,
                    credential_alias: toolkit.credential_alias.as_deref(),
                    egress: &Value::Array(egress.into_iter().map(Value::String).collect()),
                    meta: json!({"registered_by": "tools.publish"}),
                },
            )
            .await
            .map_err(|error| authoring_store_error(error, "tools.publish"))?
        }
    };
    // A concurrent registration of the same alias may have won since the terms were read.
    if SourceTerms::registered(&source) != content.source {
        return Err(ActionError::new(
            409,
            "approval_content_changed",
            format!("the destination was registered with other terms; {REQUEST_A_NEW_GATE}"),
        ));
    }
    let version =
        store::tool_authoring::latest_toolkit_version_tx(&mut *tx, ctx.tenant, &toolkit.key)
            .await
            .map_err(|error| authoring_store_error(error, "tools.publish"))?
            .map_or(1, |(_, version, _)| version + 1);

    let content = json!({
        "toolkit": toolkit.key,
        "service": toolkit.service,
        "source": {
            "kind": source.kind,
            "key": source.key,
            "base_url": source.base_url,
        },
        "operations": resolved.iter().map(|(key, effect, idempotency)| {
            let operation = toolkit.operations.iter().find(|operation| &operation.key == key);
            json!({
                "key": key,
                "effect": effect.as_str(),
                "idempotency": idempotency,
                "input_schema": operation.map(|operation| operation.input_schema.clone()),
                "destination": operation.map(destination_json),
            })
        }).collect::<Vec<_>>(),
    });
    let hash = conveyor_domain::compare::content_hash(&content);

    // The Values NewPublishedTool borrows must outlive the struct, so they are built first.
    let destinations: Vec<Value> = toolkit.operations.iter().map(destination_json).collect();
    let redactions: Vec<Value> = toolkit
        .operations
        .iter()
        .map(|operation| {
            Value::Array(
                operation
                    .redact
                    .iter()
                    .cloned()
                    .map(Value::String)
                    .collect(),
            )
        })
        .collect();
    let published_tools: Vec<store::tool_authoring::NewPublishedTool<'_>> = toolkit
        .operations
        .iter()
        .zip(destinations.iter())
        .zip(redactions.iter())
        .filter_map(|((operation, destination), redact)| {
            resolved
                .iter()
                .find(|(key, _, _)| key == &operation.key)
                .map(
                    |(key, effect, idempotency)| store::tool_authoring::NewPublishedTool {
                        key,
                        handler_action: DISPATCH_ACTION,
                        input_schema: &operation.input_schema,
                        output_schema: operation.output_schema.as_ref(),
                        effect: effect.as_str(),
                        idempotency,
                        timeout_secs: operation.timeout_secs,
                        redact,
                        source_id: source.id,
                        destination,
                    },
                )
        })
        .collect();

    let toolkit_meta = json!({
        "content_hash": hash,
        "catalog": "tenant",
        "source_id": source.id,
        "draft_id": draft.id,
        "egress": source.egress,
        "max_effect": max.as_str(),
    });
    let toolkit_id = store::tool_authoring::insert_published_toolkit_tx(
        &mut *tx,
        ctx.tenant,
        &store::tool_authoring::NewPublishedToolkit {
            key: &toolkit.key,
            toolkit_version: version,
            title: &toolkit.title,
            service: &source.key,
            auth_adapter: &source.auth_adapter,
            licence_app: None,
            owner: &toolkit.owner,
            meta: &toolkit_meta,
            tools: &published_tools,
        },
    )
    .await
    .map_err(|error| authoring_store_error(error, "tools.publish"))?;

    // §11.6.3: publishing the tool rebinds every step that was waiting for its operation. A step
    // already pinned is left alone — binding is a forward act, never a silent upgrade.
    for tool in &published_tools {
        let action = format!("{}.{}", toolkit.key, tool.key);
        store::process::pin_steps_to_tool_tx(
            &mut *tx, ctx.tenant, &action, toolkit_id, version, tool.key,
        )
        .await
        .map_err(|error| {
            tracing::error!(%error, %action, "rebind the steps waiting for the published tool");
            ActionError::internal()
        })?;
    }

    let published = json!({
        "toolkit_id": toolkit_id,
        "toolkit_key": toolkit.key,
        "toolkit_version": version,
        "content_hash": hash,
        "max_effect": max.as_str(),
    });
    let mut meta = draft.meta.clone();
    if let Some(object) = meta.as_object_mut() {
        object.insert("publication".to_owned(), published.clone());
    }
    store::tool_authoring::set_draft_status_tx(
        &mut *tx,
        ctx.tenant,
        draft.id,
        "approved",
        Some(&meta),
        "published",
        Some(ctx.actor_id),
    )
    .await
    .map_err(|error| authoring_store_error(error, "tools.publish"))?;
    store::tool_authoring::record_publication_tx(
        &mut *tx,
        ctx.tenant,
        record.approval.id,
        &published,
    )
    .await
    .map_err(|error| authoring_store_error(error, "tools.publish"))?;

    Ok(PublishOut {
        draft_id: draft.id,
        outcome: "published".to_owned(),
        approval_id: Some(record.approval.id),
        approval_status: "approved".to_owned(),
        required_decisions,
        approver_kind: policy.approver_kind.as_str().to_owned(),
        toolkit_id: Some(toolkit_id),
        toolkit_key: toolkit.key,
        toolkit_version: Some(version),
        content_hash: Some(hash),
        max_effect: max.as_str().to_owned(),
    })
}

/// The source allowlist: the declared source hosts plus every operation's declared egress.
/// The publish validator has already refused a wildcard and a destination outside the
/// operation's list, so the union is concrete and covers every call the version can make.
fn source_egress(toolkit: &DraftToolkit) -> Vec<String> {
    let mut hosts: Vec<String> = toolkit.egress.clone();
    let mut listed: std::collections::BTreeSet<&str> =
        toolkit.egress.iter().map(String::as_str).collect();
    for operation in &toolkit.operations {
        for entry in &operation.egress {
            if listed.insert(entry) {
                hosts.push(entry.clone());
            }
        }
    }
    if hosts.is_empty()
        && let Some(host) = host_of(&toolkit.base_url)
    {
        hosts.push(host);
    }
    hosts
}

fn destination_json(operation: &DraftOperation) -> Value {
    if let Some(mcp_tool) = &operation.mcp_tool {
        json!({"kind": "mcp", "mcp_tool": mcp_tool})
    } else {
        let mut destination = json!({
            "kind": "openapi",
            "method": operation.method,
            "path": operation.path,
        });
        // Written only when present, so a tool without parameters keeps its published hash.
        if let Some(placement) = &operation.placement {
            destination["placement"] = json!(placement);
        }
        destination
    }
}

/// Register a streamable-HTTP MCP endpoint as a tenant destination.
#[crate::action(
    name = "toolkits.register_mcp",
    version = 1,
    kind = "internal",
    scopes = ["tools:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn toolkits_register_mcp(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RegisterMcpIn,
) -> Result<crate::spec::HandlerOutput<RegisterMcpOut>, ActionError> {
    let key = input.key.trim().to_owned();
    if !valid_key(&key, "abcdefghijklmnopqrstuvwxyz") || key.contains('.') {
        return Err(invalid(
            "key",
            "invalid_value",
            "a destination alias is lower_snake, starting with a letter",
        ));
    }
    let url = input.url.trim().trim_end_matches('/').to_owned();
    let parsed = reqwest::Url::parse(&url).map_err(|_| {
        invalid(
            "url",
            "invalid_value",
            "the MCP endpoint must be an absolute URL",
        )
    })?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(invalid(
            "url",
            "invalid_value",
            "the MCP endpoint must be http(s)",
        ));
    }
    if parsed.username() != "" || parsed.password().is_some() {
        return Err(invalid(
            "url",
            "invalid_value",
            "a registered endpoint never carries credentials in its URL",
        ));
    }
    if input.url.contains('*') {
        return Err(invalid(
            "url",
            "invalid_value",
            "a registered endpoint is concrete, never a wildcard",
        ));
    }
    let Some(host) = parsed.host_str().map(str::to_owned) else {
        return Err(invalid("url", "invalid_value", "the endpoint has no host"));
    };
    let egress = input
        .egress
        .filter(|entries| !entries.is_empty())
        .unwrap_or_else(|| vec![host.clone()]);
    if egress.is_empty()
        || egress
            .iter()
            .any(|entry| entry.trim().is_empty() || entry.contains('*'))
    {
        return Err(invalid(
            "egress",
            "invalid_value",
            "an allowlist names concrete hosts, never a wildcard",
        ));
    }
    if !egress.iter().any(|entry| entry == &host) {
        return Err(invalid(
            "egress",
            "invalid_value",
            "the endpoint's own host must be in its allowlist",
        ));
    }
    alias_token(&mut *tx, ctx.tenant, input.credential_alias.as_deref()).await?;
    let source = store::tool_authoring::insert_source_tx(
        &mut *tx,
        ctx.tenant,
        &store::tool_authoring::NewSource {
            key: &key,
            title: input.title.trim(),
            kind: "mcp",
            base_url: &url,
            auth_adapter: &input.auth_adapter.unwrap_or_else(|| "bearer".to_owned()),
            credential_alias: input.credential_alias.as_deref(),
            egress: &Value::Array(egress.iter().cloned().map(Value::String).collect()),
            meta: json!({"registered_by": "toolkits.register_mcp"}),
        },
    )
    .await
    .map_err(|error| authoring_store_error(error, "toolkits.register_mcp"))?;
    Ok(crate::spec::HandlerOutput::created(RegisterMcpOut {
        source_id: source.id,
        key: source.key,
        kind: source.kind,
        base_url: source.base_url,
        credential_alias: source.credential_alias,
        egress,
        status: source.status,
    }))
}

async fn mcp_client(
    url: &str,
    token: Option<String>,
) -> Result<RunningService<RoleClient, ()>, ActionError> {
    let config = match token {
        Some(token) => StreamableHttpClientTransportConfig::with_uri(url).auth_header(token),
        None => StreamableHttpClientTransportConfig::with_uri(url),
    };
    let transport = StreamableHttpClientTransport::from_config(config);
    ().serve(transport).await.map_err(|error| {
        tracing::warn!(%error, %url, "connect the MCP client");
        ActionError::new(
            502,
            "mcp_unreachable",
            format!("the MCP endpoint {url} did not complete the initialize handshake"),
        )
    })
}

/// The bearer a destination alias names.
///
/// The destination is a host the tenant chose, so only a raw bearer may go there. A structured
/// value (the GitHub App credential, a PEM key, a minted envelope) is refused by name: it is never
/// sent, and no installation token is minted from it for a third party.
async fn alias_token(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    alias: Option<&str>,
) -> Result<Option<String>, ActionError> {
    let Some(alias) = alias else {
        return Ok(None);
    };
    match store::secret::open_named_tx(&mut *tx, tenant, alias).await {
        Ok(bytes) => String::from_utf8(bytes)
            .ok()
            .filter(|token| store::secret::is_raw_bearer(token))
            .map(Some)
            .ok_or_else(|| {
                invalid(
                    "credential_alias",
                    "not_a_bearer_token",
                    format!(
                        "the secret {alias:?} is not a raw bearer token; a JSON or PEM credential \
                         is never sent to a tool destination"
                    ),
                )
            }),
        Err(store::secret::SecretError::NotFound) => Err(invalid(
            "credential_alias",
            "not_found",
            format!("this tenant has no secret named {alias:?}"),
        )),
        Err(error) => {
            tracing::warn!(%error, "open the destination credential");
            Err(ActionError::new(
                503,
                "credential_unavailable",
                "the destination credential could not be opened",
            ))
        }
    }
}

/// The bearer an already registered destination or binding names.
///
/// The caller of a discovery or a tool call did not supply this alias, so a secret the tenant has
/// not sealed is missing configuration (`409`, RQ-07) and not an invalid input. It is refused
/// before the destination is contacted.
async fn registered_token(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    alias: Option<&str>,
) -> Result<Option<String>, ActionError> {
    if let Some(name) = alias
        && !store::secret::exists_named_tx(&mut *tx, tenant, name)
            .await
            .map_err(|error| {
                tracing::error!(%error, "check the registered credential alias");
                ActionError::internal()
            })?
    {
        return Err(ActionError::new(
            409,
            "tool_not_ready",
            format!("the destination names the secret {name:?}, which this tenant has not sealed"),
        ));
    }
    alias_token(tx, tenant, alias).await
}

/// Refuse at registration an alias whose secret [`alias_token`] would refuse at use. A secret that
/// does not exist yet is left to the use-time check.
async fn check_alias(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    alias: Option<&str>,
) -> Result<(), ActionError> {
    let Some(name) = alias else {
        return Ok(());
    };
    let known = store::secret::exists_named_tx(&mut *tx, tenant, name)
        .await
        .map_err(|error| {
            tracing::error!(%error, "check the credential alias");
            ActionError::internal()
        })?;
    if known {
        alias_token(&mut *tx, tenant, alias).await?;
    }
    Ok(())
}

/// Discover a registered MCP server's tools into a tool draft.
#[crate::action(
    name = "toolkits.discover_mcp",
    version = 1,
    kind = "internal",
    scopes = ["tools:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn toolkits_discover_mcp(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DiscoverMcpIn,
) -> Result<DiscoverMcpOut, ActionError> {
    let source = match (input.source_id, input.source_key.as_deref()) {
        (Some(id), _) => store::tool_authoring::source_tx(&mut *tx, ctx.tenant, id).await,
        (None, Some(key)) => {
            store::tool_authoring::source_by_key_tx(&mut *tx, ctx.tenant, key).await
        }
        (None, None) => {
            return Err(invalid(
                "source_id",
                "required",
                "name the registered source by id or alias",
            ));
        }
    }
    .map_err(|error| authoring_store_error(error, "toolkits.discover_mcp"))?
    .ok_or_else(|| ActionError::resource_not_found("tool source"))?;
    if source.kind != "mcp" {
        return Err(invalid(
            "source_id",
            "invalid_value",
            "discovery reads a registered MCP endpoint, not an OpenAPI source",
        ));
    }
    let token = registered_token(&mut *tx, ctx.tenant, source.credential_alias.as_deref()).await?;
    let client = mcp_client(&source.base_url, token).await?;
    let listed = match client.list_tools(None).await {
        Ok(listed) => listed,
        Err(error) => {
            let _ = client.cancel().await;
            tracing::warn!(%error, source = %source.key, "list the MCP tools");
            return Err(ActionError::new(
                502,
                "mcp_discovery_failed",
                "the MCP endpoint refused or failed `tools/list`",
            ));
        }
    };
    let mut discovered = Vec::new();
    let mut operations = Vec::new();
    for tool in &listed.tools {
        let key = operation_key(Some(tool.name.as_ref()), "mcp", tool.name.as_ref());
        if operations
            .iter()
            .any(|operation: &DraftOperation| operation.key == key)
        {
            continue;
        }
        discovered.push(tool.name.to_string());
        operations.push(DraftOperation {
            key,
            method: None,
            path: None,
            placement: None,
            mcp_tool: Some(tool.name.to_string()),
            summary: tool.description.as_deref().unwrap_or_default().to_owned(),
            input_schema: Value::Object((*tool.input_schema).clone()),
            output_schema: tool
                .output_schema
                .as_ref()
                .map(|schema| Value::Object((**schema).clone())),
            effect: None,
            idempotency: None,
            timeout_secs: 30,
            redact: Vec::new(),
            egress: strings(Some(&source.egress)),
        });
    }
    let _ = client.cancel().await;
    let key = input.key.unwrap_or_else(|| source.key.clone());
    let toolkit = DraftToolkit {
        key: key.clone(),
        title: input.title.unwrap_or_else(|| source.title.clone()),
        service: source.key.clone(),
        owner: "tenant".to_owned(),
        auth_adapter: source.auth_adapter.clone(),
        source_kind: "mcp".to_owned(),
        source_key: source.key.clone(),
        base_url: source.base_url.clone(),
        credential_alias: source.credential_alias.clone(),
        egress: strings(Some(&source.egress)),
        source_id: Some(source.id),
        operations,
    };
    let meta = toolkit.to_meta();
    let draft = store::tool_authoring::upsert_draft_tx(
        &mut *tx,
        ctx.tenant,
        &store::tool_authoring::NewDraft {
            key: &key,
            title: &toolkit.title,
            body: "",
            meta,
            author_id: Some(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| authoring_store_error(error, "toolkits.discover_mcp"))?;
    Ok(DiscoverMcpOut {
        draft_id: draft.id,
        key,
        discovered,
        operations: toolkit.operations.len(),
    })
}

/// Request promotion of a tenant toolkit into the platform catalogue. A tenant admin alone is
/// refused; the request names a development project whose review gate is approved.
#[crate::action(
    name = "tool_authoring.promote",
    version = 1,
    kind = "internal",
    scopes = ["tools:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn tool_authoring_promote(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PromoteIn,
) -> Result<PromoteOut, ActionError> {
    let toolkit = store::tool::toolkit_by_id(&mut *tx, ctx.tenant, input.toolkit_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "read the toolkit");
            ActionError::internal()
        })?
        .ok_or_else(|| ActionError::resource_not_found("toolkit"))?;
    if toolkit.status != "published" {
        return Err(ActionError::new(
            409,
            "toolkit_not_published",
            "only a published tenant toolkit can be promoted",
        ));
    }
    if toolkit.meta.get("catalog").and_then(Value::as_str) != Some("tenant") {
        return Err(ActionError::new(
            422,
            "promotion_not_tenant",
            "the toolkit is not a tenant-authored toolkit",
        ));
    }
    let Some(development_project_id) = input.development_project_id else {
        return Err(ActionError::new(
            403,
            "platform_review_required",
            "promoting a toolkit to the platform catalogue is a development project with a \
             platform review, never an admin toggle",
        ));
    };
    let project =
        store::tool_authoring::development_project_tx(&mut *tx, ctx.tenant, development_project_id)
            .await
            .map_err(|error| authoring_store_error(error, "tool_authoring.promote"))?
            .ok_or_else(|| ActionError::resource_not_found("development project"))?;
    if project.1 == "refused" {
        return Err(ActionError::new(
            409,
            "project_refused",
            "a refused development project cannot carry a promotion",
        ));
    }
    let review = store::tool_authoring::approved_development_review_tx(
        &mut *tx,
        ctx.tenant,
        development_project_id,
    )
    .await
    .map_err(|error| authoring_store_error(error, "tool_authoring.promote"))?
    .ok_or_else(|| {
        ActionError::new(
            403,
            "platform_review_required",
            "the development project has no approved review gate",
        )
    })?;
    // §11.5: the platform catalogue adopts the tenant version being promoted, and the promotion
    // row is stamped with it so the request carries a platform version, not `requested` alone.
    let platform_version = toolkit.toolkit_version;
    let promotion = store::tool_authoring::open_promotion_tx(
        &mut *tx,
        ctx.tenant,
        toolkit.id,
        development_project_id,
        review,
        Some(ctx.actor_id),
        platform_version,
    )
    .await
    .map_err(|error| authoring_store_error(error, "tool_authoring.promote"))?;
    Ok(PromoteOut {
        promotion_id: promotion.id,
        toolkit_id: toolkit.id,
        development_project_id: promotion.development_project_id,
        review_approval_id: promotion.review_approval_id,
        platform_version,
        status: promotion.status,
    })
}

// ── tools.dispatch — the one registered-destination path ───────────────────────────────

/// The dispatch input the broker builds. It is never a caller's document: the broker's
/// `tools.call` schema is closed and its handler passes the pinned tool's own operation here.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ToolDispatchIn {
    /// The registered source the publication pinned.
    source_id: Uuid,
    /// The toolkit key (audit context).
    toolkit_key: String,
    /// The operation key (audit context).
    tool_key: String,
    /// `{kind, method, path}` or `{kind, mcp_tool}`.
    destination: Value,
    /// The tool's own validated input document.
    arguments: Value,
    /// The grant's credential alias, when it names one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    credential_alias: Option<String>,
}

fn dispatch_input_schema() -> crate::spec::Schema {
    schemars::schema_for!(ToolDispatchIn)
}

fn dispatch_output_schema() -> crate::spec::Schema {
    schemars::json_schema!({
        "type": "object",
        "description": "The registered destination's result document, capped by the broker.",
        "additionalProperties": true
    })
}

/// `tools.dispatch` — reachable only from the broker (`HandlerRef::ToolDestination`).
fn tools_dispatch() -> ActionSpec {
    ActionSpec {
        name: Cow::Borrowed(DISPATCH_ACTION),
        version: 1,
        kind: ActionKind::Internal,
        input: SchemaRef::Compiled(dispatch_input_schema),
        output: SchemaRef::Compiled(dispatch_output_schema),
        scopes: Cow::Borrowed(&[Scope::RunsWrite]),
        idempotent: false,
        timeout_ms: 300_000,
        effect: Effect::Read,
        confirm: Confirm::None,
        tenancy: Tenancy::Tenant,
        agent: AgentHints {
            tier: AgentTier::None,
            proposal_required: false,
        },
        task_capable: false,
        captures_usage: false,
        artefact: None,
        approval_target: None,
        handler: HandlerRef::ToolDestination,
    }
}

inventory::submit! { crate::registry::ActionRegistration::new(tools_dispatch) }

/// Dispatch one authored call to its registered source.
///
/// `invoke` routes [`HandlerRef::ToolDestination`] here and refuses every authority but
/// [`Authority::Internal`] first, so this function is the broker's arm and never a caller's.
pub(crate) async fn invoke_destination(
    pool: &PgPool,
    spec: &ActionSpec,
    ctx: HandlerCtx,
    input: Value,
    _request: &InvokeRequest,
) -> Result<InvokeOutcome, ActionError> {
    let call: ToolDispatchIn = serde_json::from_value(input).map_err(|error| {
        tracing::error!(%error, action = %spec.name, "the broker's dispatch document is invalid");
        ActionError::internal()
    })?;
    tracing::debug!(
        toolkit = %call.toolkit_key,
        tool = %call.tool_key,
        "dispatch a registered tool"
    );
    let mut tx = store::begin_scoped(pool, ctx.tenant)
        .await
        .map_err(|_| ActionError::internal())?;
    let source = store::tool_authoring::source_tx(&mut tx, ctx.tenant, call.source_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "read the registered source");
            ActionError::internal()
        })?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "tool_not_ready",
                "the registered destination no longer exists",
            )
        })?;
    if source.status != "published" {
        return Err(ActionError::new(
            409,
            "tool_not_ready",
            "the registered destination is not published",
        ));
    }
    let alias = call
        .credential_alias
        .as_deref()
        .or(source.credential_alias.as_deref());
    let token = registered_token(&mut tx, ctx.tenant, alias).await?;
    let _ = tx.rollback().await;

    // The call-time egress check: a registration that slipped past validation still cannot
    // reach a host outside its allowlist.
    let base = reqwest::Url::parse(source.base_url.trim_end_matches('/')).map_err(|_| {
        ActionError::new(500, "tool_misconfigured", "the registered URL is not a URL")
    })?;
    let host = base.host_str().unwrap_or_default().to_owned();
    let egress = strings(Some(&source.egress));
    if !egress_admits(&egress, &host) {
        return Err(ActionError::new(
            403,
            "tool_egress_forbidden",
            format!("{host:?} is not in the registered allowlist"),
        ));
    }

    let kind = call
        .destination
        .get("kind")
        .and_then(Value::as_str)
        .unwrap_or(source.kind.as_str());
    match kind {
        "mcp" => {
            let tool = call
                .destination
                .get("mcp_tool")
                .and_then(Value::as_str)
                .ok_or_else(ActionError::internal)?;
            let client = mcp_client(&source.base_url, token).await?;
            let arguments = call.arguments.as_object().cloned().unwrap_or_default();
            let result = client
                .call_tool(CallToolRequestParams::new(tool.to_owned()).with_arguments(arguments))
                .await;
            let _ = client.cancel().await;
            let result = result.map_err(|error| {
                tracing::warn!(%error, tool, "the MCP destination call failed");
                ActionError::new(
                    502,
                    "tool_backend_error",
                    format!("the MCP destination failed to answer {tool:?}"),
                )
            })?;
            let body = match result.structured_content {
                Some(value) => value,
                None => {
                    let mut texts = Vec::new();
                    for block in &result.content {
                        if let rmcp::model::ContentBlock::Text(text) = block {
                            texts.push(text.text.clone());
                        }
                    }
                    if texts.len() == 1 {
                        serde_json::from_str(&texts[0])
                            .unwrap_or_else(|_| json!({"text": texts[0]}))
                    } else {
                        json!({"content": texts})
                    }
                }
            };
            let status = if result.is_error.unwrap_or(false) {
                422
            } else {
                200
            };
            Ok(InvokeOutcome::new(status, body))
        }
        "openapi" => {
            let method = call
                .destination
                .get("method")
                .and_then(Value::as_str)
                .unwrap_or("POST");
            let path = call
                .destination
                .get("path")
                .and_then(Value::as_str)
                .unwrap_or("/");
            let misconfigured = |detail: &str| ActionError::new(500, "tool_misconfigured", detail);
            let placed = match call.destination.get("placement") {
                None => None,
                Some(placement) => Some(
                    Placement::deserialize(placement)
                        .ok()
                        .zip(reqwest::Method::from_bytes(method.as_bytes()).ok())
                        .ok_or_else(|| {
                            misconfigured("the published parameter placement cannot be read")
                        })?,
                ),
            };
            let (url, body) = match &placed {
                Some((placement, _)) => placement.request(&base, path, &call.arguments)?,
                None => {
                    let url = format!("{}{path}", source.base_url.trim_end_matches('/'));
                    let url = reqwest::Url::parse(&url).map_err(|_| {
                        misconfigured("the registered URL and the published path form no URL")
                    })?;
                    (url, None)
                }
            };
            on_registered_destination(&base, &url)?;
            // An earlier version could publish a path whose parameters nothing fills.
            if placed.is_none() && path.contains(['{', '}']) {
                return Err(misconfigured(
                    "the published path names a parameter the tool does not place; import and \
                     publish its document again",
                ));
            }
            let client = destination_client()?;
            let mut request = if let Some((_, method)) = placed {
                let request = client.request(method, url);
                match body {
                    Some(body) => request.json(&body),
                    None => request,
                }
            } else {
                match method {
                    "GET" => client.get(url).query(&query_pairs(&call.arguments)?),
                    "DELETE" => client.delete(url).query(&query_pairs(&call.arguments)?),
                    "PUT" => client.put(url).json(&call.arguments),
                    "PATCH" => client.patch(url).json(&call.arguments),
                    _ => client.post(url).json(&call.arguments),
                }
            };
            request = request.header(crate::invoke::TENANT_HEADER, ctx.tenant.to_string());
            if let Some(token) = &token {
                request = request.bearer_auth(token);
            }
            let response = request.send().await.map_err(|error| {
                // The URL holds the caller's values, and the transport error repeats it.
                let redirected = error.is_redirect();
                let error = error.without_url();
                tracing::warn!(
                    %error,
                    %host,
                    toolkit = %call.toolkit_key,
                    tool = %call.tool_key,
                    "the registered destination call failed"
                );
                ActionError::new(
                    502,
                    "tool_backend_error",
                    if redirected {
                        format!(
                            "the destination {host} answered with a redirect that is not followed"
                        )
                    } else {
                        format!("the destination {host} did not answer")
                    },
                )
            })?;
            let status = response.status().as_u16();
            let bytes = response.bytes().await.unwrap_or_default();
            if bytes.len() > MAX_DESTINATION_BYTES {
                return Err(ActionError::new(
                    502,
                    "tool_response_too_large",
                    format!(
                        "the destination answered {} bytes; the cap is {MAX_DESTINATION_BYTES}",
                        bytes.len()
                    ),
                ));
            }
            let body = if bytes.is_empty() {
                Value::Null
            } else {
                serde_json::from_slice(&bytes)
                    .unwrap_or_else(|_| json!({"body": String::from_utf8_lossy(&bytes)}))
            };
            Ok(InvokeOutcome::new(status, body))
        }
        other => Err(ActionError::new(
            500,
            "tool_misconfigured",
            format!("the registered source kind {other:?} is unknown"),
        )),
    }
}

/// The URL that is sent keeps the scheme, host, port and user of the registered one and stays
/// below its path.
///
/// The allowlist reads the registered URL. This reads the URL of the request, whatever version
/// stored its path.
fn on_registered_destination(base: &reqwest::Url, url: &reqwest::Url) -> Result<(), ActionError> {
    let user = |url: &reqwest::Url| (url.username().to_owned(), url.password().map(str::to_owned));
    if url.origin() == base.origin()
        && user(url) == user(base)
        && parameters::stays_below(base, url)
    {
        return Ok(());
    }
    Err(ActionError::new(
        403,
        "tool_egress_forbidden",
        "the published path does not stay below the registered URL",
    ))
}

/// The client of one destination call.
///
/// It follows a redirect inside the origin that was called and refuses any other: the egress
/// allowlist admitted that origin only, and the next request would carry the tenant, the
/// arguments and possibly the credential.
fn destination_client() -> Result<reqwest::Client, ActionError> {
    let same_origin = reqwest::redirect::Policy::custom(|attempt| {
        let called = attempt.previous().last().map(reqwest::Url::origin);
        if called == Some(attempt.url().origin()) {
            reqwest::redirect::Policy::default().redirect(attempt)
        } else {
            attempt.error("a redirect to another origin")
        }
    });
    reqwest::Client::builder()
        .redirect(same_origin)
        .build()
        .map_err(|error| {
            tracing::error!(%error, "build the destination client");
            ActionError::internal()
        })
}

/// The input of a call without a placement as a query. A null is left out. A list or an object
/// has no written form here, and an earlier version could publish a tool that takes one.
fn query_pairs(arguments: &Value) -> Result<Vec<(String, String)>, ActionError> {
    let mut pairs = Vec::new();
    for (key, value) in arguments.as_object().into_iter().flatten() {
        let text = match value {
            Value::Null => continue,
            Value::String(text) => text.clone(),
            Value::Number(number) => number.to_string(),
            Value::Bool(flag) => flag.to_string(),
            Value::Array(_) | Value::Object(_) => {
                return Err(invalid(
                    key,
                    "invalid_type",
                    "this tool sends its input as a query, which carries no list or object",
                ));
            }
        };
        pairs.push((key.clone(), text));
    }
    Ok(pairs)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn operation(key: &str, effect: Option<&str>, idempotency: Option<&str>) -> DraftOperation {
        DraftOperation {
            key: key.to_owned(),
            method: Some("POST".to_owned()),
            path: Some("/things".to_owned()),
            placement: None,
            mcp_tool: None,
            summary: String::new(),
            input_schema: json!({
                "type": "object",
                "properties": {"name": {"type": "string"}},
                "additionalProperties": false,
            }),
            output_schema: None,
            effect: effect.map(str::to_owned),
            idempotency: idempotency.map(str::to_owned),
            timeout_secs: 30,
            redact: Vec::new(),
            egress: Vec::new(),
        }
    }

    fn toolkit(operations: Vec<DraftOperation>) -> DraftToolkit {
        DraftToolkit {
            key: "weather".to_owned(),
            title: "Weather".to_owned(),
            service: "weather".to_owned(),
            owner: "tenant".to_owned(),
            auth_adapter: "bearer".to_owned(),
            source_kind: "openapi".to_owned(),
            source_key: "weather".to_owned(),
            base_url: "https://api.example.com".to_owned(),
            credential_alias: None,
            egress: vec!["api.example.com".to_owned()],
            source_id: None,
            operations,
        }
    }

    #[test]
    fn a_missing_effect_defaults_to_read_and_a_write_needs_idempotency() {
        let (resolved, findings) = validate_draft(&toolkit(vec![operation("a.b", None, None)]));
        assert!(findings.is_empty(), "{findings:?}");
        assert_eq!(resolved[0].1, Effect::Read);

        let (_, findings) =
            validate_draft(&toolkit(vec![operation("a.write", Some("write"), None)]));
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert_eq!(findings[0].code, "idempotency_missing");

        let (_, findings) = validate_draft(&toolkit(vec![operation(
            "a.write",
            Some("write"),
            Some("required"),
        )]));
        assert!(findings.is_empty(), "{findings:?}");
    }

    #[test]
    fn an_open_schema_and_a_wildcard_egress_are_findings() {
        let mut open = operation("a.open", None, None);
        open.input_schema = json!({"type": "object"});
        let (_, findings) = validate_draft(&toolkit(vec![open]));
        assert!(findings.iter().any(|f| f.code == "input_schema_open"));

        let mut wildcard = operation("a.wild", None, None);
        wildcard.egress = vec!["*".to_owned()];
        let (_, findings) = validate_draft(&toolkit(vec![wildcard]));
        assert!(findings.iter().any(|f| f.code == "egress_wildcard"));
    }

    #[test]
    fn the_operation_key_is_stable_and_closed() {
        assert_eq!(
            operation_key(Some("Get Weather"), "get", "/x"),
            "get_weather"
        );
        assert_eq!(operation_key(None, "post", "/v1/things"), "post_v1_things");
        assert_eq!(operation_key(Some("1st"), "get", "/x"), "op_1st");
    }

    /// The hash was computed outside this code, over the document `main@a65a3e9d06` writes: a
    /// draft that was already tested or published must keep its identity.
    #[test]
    fn a_draft_without_parameters_keeps_its_content_hash() {
        let toolkit = toolkit(vec![operation("a.b", None, None)]);
        assert_eq!(
            draft_content_hash_of(&toolkit),
            "5247db5cc93da29d64678448336a5eb69685b0076577a0455f7dc6b817846df2"
        );
        assert_eq!(
            destination_json(&toolkit.operations[0]),
            json!({"kind": "openapi", "method": "POST", "path": "/things"})
        );
    }

    #[test]
    fn an_openapi_document_parses_into_draft_operations() {
        let document = json!({
            "openapi": "3.1.0",
            "paths": {
                "/widgets": {
                    "post": {
                        "operationId": "createWidget",
                        "summary": "Create a widget",
                        "requestBody": {
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "type": "object",
                                        "properties": {"name": {"type": "string"}},
                                        "additionalProperties": false
                                    }
                                }
                            }
                        },
                        "responses": {
                            "201": {
                                "content": {
                                    "application/json": {
                                        "schema": {
                                            "type": "object",
                                            "properties": {"id": {"type": "string"}},
                                            "required": ["id"]
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        });
        let operations = parse_openapi(&document).expect("parse");
        assert_eq!(operations.len(), 1);
        assert_eq!(operations[0].key, "createwidget");
        assert_eq!(operations[0].method.as_deref(), Some("POST"));
        assert!(operations[0].effect.is_none());
        assert!(operations[0].output_schema.is_some());
    }

    /// One `POST /x` whose JSON body is `schema`, over `components`.
    fn one_operation(version: &str, schema: Value, components: Value) -> Value {
        json!({
            "openapi": version,
            "paths": {"/x": {"post": {
                "operationId": "x",
                "requestBody": {"content": {"application/json": {"schema": schema}}},
                "responses": {"200": {"description": "ok"}}
            }}},
            "components": components
        })
    }

    fn refusal(document: &Value) -> String {
        let error = parse_openapi(document).expect_err("the document is refused");
        error.errors[0].code.clone()
    }

    /// @verify=OAPAR.21
    #[test]
    fn a_path_item_or_operation_behind_too_many_references_is_refused() {
        const LINKS: usize = 100;
        let ok = json!({"200": {"description": "ok"}});
        let operation = json!({"operationId": "x", "x-effect": "destructive", "responses": ok});
        // `links` references that end in `target`.
        let chain = |links: usize, target: &Value| {
            let mut chain = serde_json::Map::new();
            for link in 0..links {
                let next = json!({"$ref": format!("#/components/x-chain/L{}", link + 1)});
                chain.insert(format!("L{link}"), next);
            }
            chain.insert(format!("L{links}"), target.clone());
            json!({"x-chain": chain})
        };
        let first = json!({"$ref": "#/components/x-chain/L0"});
        for (item, target) in [
            (first.clone(), json!({"post": operation})),
            (json!({"post": first}), operation.clone()),
            (
                json!({"post": {"operationId": "x", "responses": first}}),
                ok.clone(),
            ),
            (
                json!({"post": {"operationId": "x", "responses": {"200": first}}}),
                json!({"description": "ok"}),
            ),
        ] {
            let document = |links: usize| {
                json!({
                    "openapi": "3.1.0",
                    // The import stays possible without `/x`.
                    "paths": {"/good": {"get": {"operationId": "good", "responses": ok}}, "/x": item},
                    "components": chain(links, &target)
                })
            };
            assert_eq!(
                refusal(&document(LINKS)),
                "openapi_unresolved_ref",
                "{item}"
            );
            let operations = parse_openapi(&document(3)).expect("a short chain imports");
            assert_eq!(operations.len(), 2, "{item}");
        }
    }

    #[test]
    fn a_ref_the_import_would_rewrite_is_refused_wherever_it_sits() {
        let nested = |property: Value| {
            json!({"schemas": {
                "Body": {
                    "type": "object",
                    "properties": {"m": property},
                    "additionalProperties": false
                },
                "M": {"type": "string"}
            }})
        };
        let body = json!({"$ref": "#/components/schemas/Body"});
        for (property, code) in [
            (
                json!({"$ref": "#/components/schemas/M", "type": "string"}),
                "openapi_typed_ref",
            ),
            (
                json!({"$ref": "#/components/schemas/M", "maxLength": 3}),
                "openapi_ref_sibling",
            ),
            (
                json!({"$ref": "https://example.com/s.json#/M"}),
                "openapi_unresolved_ref",
            ),
            (
                json!({"$ref": "#/components/schemas/Absent"}),
                "openapi_unresolved_ref",
            ),
            (
                json!({"$ref": "#/components/schemas/Body"}),
                "openapi_recursive_ref",
            ),
        ] {
            let document = one_operation("3.1.0", body.clone(), nested(property.clone()));
            assert_eq!(refusal(&document), code, "{property}");
        }
    }

    #[test]
    fn a_plain_ref_still_imports_resolved() {
        let components = json!({"schemas": {
            "Body": {
                "type": "object",
                "properties": {
                    "a": {"$ref": "#/components/schemas/M", "description": "annotated"},
                    "b": {"$ref": "#/components/schemas/M"}
                },
                "additionalProperties": false
            },
            "M": {"type": "string"}
        }});
        let body = json!({"$ref": "#/components/schemas/Body"});
        let operations =
            parse_openapi(&one_operation("3.1.0", body, components)).expect("the document parses");
        let schema = &operations[0].input_schema;
        assert_eq!(schema["properties"]["a"]["type"], "string", "{schema}");
        assert_eq!(schema["properties"]["b"]["type"], "string", "{schema}");

        // OpenAPI 3.0 ignores a constraining sibling by definition, so dropping it is faithful.
        let sibling = json!({"schemas": {"M": {
            "type": "object", "properties": {}, "additionalProperties": false
        }}});
        let body = json!({"$ref": "#/components/schemas/M", "maxProperties": 3});
        assert_eq!(
            parse_openapi(&one_operation("3.0.3", body, sibling))
                .expect("a 3.0 sibling is ignored")
                .len(),
            1
        );
    }

    #[test]
    fn an_operation_the_import_would_drop_is_refused() {
        let good = json!({"get": {"operationId": "good", "responses": {}}});
        let parameter = |location: &str, name: &str, required: bool| {
            json!({"get": {
                "operationId": "read",
                "parameters": [{"name": name, "in": location, "required": required}],
                "responses": {}
            }})
        };
        for (path, item, code) in [
            (
                "/lost",
                json!({"$ref": "https://example.com/paths.json#/lost"}),
                "openapi_unresolved_ref",
            ),
            (
                "/lost",
                json!({"head": {"operationId": "lost", "responses": {}}}),
                "openapi_method_unsupported",
            ),
            (
                "/items",
                parameter("cookie", "session", true),
                "openapi_parameter_unsupported",
            ),
            (
                "/items",
                parameter("header", "X-Region", true),
                "openapi_parameter_unsupported",
            ),
            (
                "/upload",
                json!({"post": {
                    "operationId": "upload",
                    "requestBody": {"content": {"multipart/form-data": {"schema": {}}}},
                    "responses": {}
                }}),
                "openapi_request_body_unsupported",
            ),
        ] {
            let mut paths = serde_json::Map::new();
            paths.insert("/good".to_owned(), good.clone());
            paths.insert(path.to_owned(), item);
            let document = json!({"openapi": "3.1.0", "paths": paths});
            assert_eq!(refusal(&document), code, "{document}");
        }

        // The dispatcher sends the tenant header itself, and an optional header may be left out.
        for (name, required) in [("x-tenant-id", true), ("X-Region", false)] {
            let document = json!({
                "openapi": "3.1.0",
                "paths": {"/items": parameter("header", name, required)}
            });
            assert_eq!(
                parse_openapi(&document).expect("imports").len(),
                1,
                "{name}"
            );
        }
    }

    /// A document whose `count` operations share its own security list.
    fn secured(count: usize, security: Value, schemes: Value) -> Value {
        let paths: serde_json::Map<String, Value> = (0..count)
            .map(|index| {
                let operation = json!({
                    "operationId": format!("call_{index}"),
                    "responses": {"200": {"description": "ok"}}
                });
                (format!("/x{index}"), json!({"get": operation}))
            })
            .collect();
        json!({
            "openapi": "3.1.0",
            "paths": paths,
            "security": security,
            "components": {"securitySchemes": schemes}
        })
    }

    /// @verify=OAPAR.15
    #[test]
    fn security_requirements_are_read_within_the_bound() {
        let schemes = json!({
            "basic": {"type": "http", "scheme": "basic"},
            "bearer": {"type": "http", "scheme": "bearer"}
        });
        let list = |length: usize| {
            let mut alternatives = vec![json!({"basic": []}); length];
            alternatives.push(json!({"bearer": []}));
            Value::Array(alternatives)
        };
        let spent = |count: usize, length: usize| {
            let mut expansion = Expansion::new();
            let document = secured(count, list(length), schemes.clone());
            let operations = parse_within(&document, &mut expansion).expect("the document parses");
            assert_eq!(operations.len(), count);
            expansion.spent()
        };
        // The document's own list is counted, and once however many operations share it.
        let one = spent(1, 1_000) - spent(1, 0);
        assert!(one >= 1_000 * VALUE_BYTES, "{one}");
        assert_eq!(spent(50, 1_000) - spent(50, 0), one);

        // It holds until an operation replaces it.
        let mut replaced = secured(1, json!([{"basic": []}]), schemes.clone());
        assert_eq!(refusal(&replaced), "openapi_security_unsupported");
        replaced["paths"]["/x0"]["get"]["security"] = json!([]);
        assert_eq!(parse_openapi(&replaced).expect("imports").len(), 1);

        // An operation's own list counts too, with the references its schemes follow.
        let name = "s".repeat(200 * 1024);
        let mut schemes = serde_json::Map::new();
        schemes.insert(name.clone(), json!({"type": "http", "scheme": "basic"}));
        let target = format!("#/components/securitySchemes/{name}");
        schemes.insert("linked".to_owned(), json!({"$ref": target}));
        let own = |length: usize| {
            let mut document = secured(1, json!([]), json!(schemes));
            document["paths"]["/x0"]["get"]["security"] =
                Value::Array(vec![json!({"linked": []}); length]);
            refusal(&document)
        };
        assert_eq!(own(1), "openapi_security_unsupported");
        assert_eq!(own(1_000), "openapi_too_large");
    }

    /// @verify=OAPAR.16
    #[test]
    fn what_operations_share_counts_for_each_of_them() {
        let document = |methods: &[&str]| {
            let mut item = json!({"parameters": [{
                "name": "q",
                "in": "query",
                "description": "d".repeat(24 * 1024 * 1024),
                "schema": {"type": "string"}
            }]});
            for method in methods {
                item[*method] = json!({
                    "operationId": method,
                    "responses": {"200": {"description": "ok"}}
                });
            }
            json!({"openapi": "3.1.0", "paths": {"/x": item}})
        };
        assert_eq!(
            parse_openapi(&document(&["get"])).expect("imports").len(),
            1
        );
        let every = document(&["get", "post", "put", "patch", "delete"]);
        assert_eq!(refusal(&every), "openapi_too_large");
    }

    #[test]
    fn a_shared_allowlist_gives_each_operation_one_finding() {
        let mut shared = toolkit(vec![
            operation("one", None, None),
            operation("two", None, None),
        ]);
        let faults = |shared: &DraftToolkit| -> Vec<(Option<String>, String)> {
            validate_draft(shared)
                .1
                .into_iter()
                .filter(|finding| finding.field == "egress")
                .map(|finding| (finding.operation, finding.code))
                .collect()
        };
        for (egress, code) in [
            (vec!["*.example.com", "*"], "egress_wildcard"),
            (vec!["other.example.com"], "egress_destination_not_allowed"),
        ] {
            shared.egress = egress.into_iter().map(str::to_owned).collect();
            for operation in &mut shared.operations {
                operation.egress.clear();
            }
            assert_eq!(
                faults(&shared),
                [
                    (Some("one".to_owned()), code.to_owned()),
                    (Some("two".to_owned()), code.to_owned())
                ]
            );
        }
        shared.egress.clear();
        assert!(faults(&shared).is_empty(), "the registered host stands in");
    }

    /// Runs in a process of its own, so a stack that runs out ends that process and not this one.
    ///
    /// @verify=OAPAR.9
    #[test]
    fn a_long_chain_of_references_is_answered() {
        const CHILD: &str = "CONVEYOR_TEST_REFERENCE_CHAIN";
        const NAME: &str = "tool_authoring::tests::a_long_chain_of_references_is_answered";
        const LINKS: usize = 50_000;
        if std::env::var_os(CHILD).is_none() {
            let child = std::process::Command::new(std::env::current_exe().expect("this binary"))
                .args(["--exact", NAME])
                .env(CHILD, "1")
                .output()
                .expect("start the child");
            let printed = String::from_utf8_lossy(&child.stdout);
            assert!(
                child.status.success() && printed.contains("1 passed"),
                "the child ended with {}: {printed}",
                child.status
            );
            return;
        }
        // The stack of a server worker.
        std::thread::Builder::new()
            .stack_size(2 * 1024 * 1024)
            .spawn(|| {
                let mut schemas = serde_json::Map::new();
                for link in 0..LINKS {
                    let next = format!("#/components/schemas/S{}", link + 1);
                    schemas.insert(format!("S{link}"), json!({"allOf": [{"$ref": next}]}));
                }
                schemas.insert(format!("S{LINKS}"), json!({"type": "string"}));
                let body = json!({"$ref": "#/components/schemas/S0"});
                let document = one_operation("3.1.0", body, json!({"schemas": schemas}));
                assert_eq!(refusal(&document), "openapi_unresolved_ref");
            })
            .expect("start the thread")
            .join()
            .expect("the document is answered");
    }
}
