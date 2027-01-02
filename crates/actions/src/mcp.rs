#![forbid(unsafe_code)]
//! The MCP projection: `rmcp`'s streamable HTTP transport at `/mcp`.
//!
//! `tools/list` and `tools/call` read the SAME [`crate::registry::Registry`] the HTTP
//! operations do, and `tools/call` runs the SAME [`crate::invoke::invoke`]. A tool a role
//! cannot call is **absent** from `tools/list` (S4-D6), not listed-then-refused.
//!
//! Credentials fail closed at the transport: the route layer resolves the bearer before the
//! rmcp service sees the request and answers `401` when it cannot, so an unresolvable
//! tenant never reaches `tools/list`. The resolved [`conveyor_auth::Session`] rides in the
//! request extensions, which rmcp copies into `RequestContext::parts`.

use std::sync::Arc;

use conveyor_auth::Session;
use rmcp::handler::server::ServerHandler;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, CancelTaskParams, ContentBlock,
    ErrorData as McpError, GetTaskParams, GetTaskResult, ListToolsResult, PaginatedRequestParams,
    ServerCapabilities, ServerConfig, Tool, UpdateTaskParams,
};
use rmcp::service::{RequestContext, RoleServer};
use rmcp::transport::StreamableHttpServerConfig;
use rmcp::transport::streamable_http_server::StreamableHttpService;
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use rmcp::transport::streamable_http_server::session::{
    SessionState, SessionStore, SessionStoreError,
};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::invoke::{Authority, InvokeRequest, UsageContext, invoke};
use crate::registry::registry;
use crate::spec::ActionSpec;

/// The per-request tool-surface filter (`X-Conveyor-Mcp-Tools`).
pub mod filter;
/// The tasks extension (S06c): `tasks/get|update|cancel`, backed by the run.
pub mod tasks;

/// Everything the MCP handler needs that is not per-request.
#[derive(Clone)]
pub struct McpDeps {
    /// The runtime pool (tenants are resolved per request, not per session).
    pub pool: PgPool,
    /// `APP_KEY`, for `licences.get`.
    pub app_key: String,
}

/// The schema of the document `tools/call` puts in `structuredContent`.
///
/// `call_tool` returns the same body as the HTTP invocation route: the success envelope
/// `{output, request_id, duration_ms}` for a 2xx, or the RFC 9457 problem document for a
/// refusal (`isError: true`). Advertising the bare payload schema here made every successful
/// call fail client-side validation (`data must have required property 'items'`): an MCP
/// client validates `structuredContent` against the declared `outputSchema`.
///
/// The root stays `"type": "object"` because peers before protocol version 2026-07-28
/// require an object-rooted `outputSchema` (rmcp drops a `oneOf`/`anyOf` root). The payload
/// schema's `$schema` and definitions (`$defs`, legacy `definitions`) are hoisted to this
/// root: a subschema is not a schema resource, and its `#/$defs/...` references must resolve
/// against the document root.
pub fn tool_output_schema(output: &Value) -> Value {
    let mut payload = output.clone();
    let extracted = payload.as_object_mut().map(|object| {
        (
            object
                .remove("$schema")
                .and_then(|value| value.as_str().map(str::to_owned)),
            object.remove("$defs"),
            object.remove("definitions"),
        )
    });
    let (meta_schema, defs, legacy_defs) = extracted.unwrap_or((None, None, None));
    let mut schema = json!({
        "type": "object",
        "anyOf": [
            {
                "type": "object",
                "required": ["output"],
                "properties": {
                    "output": payload,
                    "request_id": {"type": ["string", "null"]},
                    "duration_ms": {"type": "integer", "minimum": 0}
                }
            },
            {
                "type": "object",
                "required": ["type", "title", "status", "detail"],
                "properties": {
                    "type": {"type": "string"},
                    "title": {"type": "string"},
                    "status": {"type": "integer"},
                    "detail": {"type": "string"},
                    "instance": {"type": ["string", "null"]},
                    "request_id": {"type": ["string", "null"]},
                    "errors": {"type": "array", "items": {"type": "object"}}
                }
            }
        ]
    });
    if let Some(object) = schema.as_object_mut() {
        if let Some(meta_schema) = meta_schema {
            object.insert("$schema".into(), Value::String(meta_schema));
        }
        if let Some(defs) = defs {
            object.insert("$defs".into(), defs);
        }
        if let Some(legacy_defs) = legacy_defs {
            object.insert("definitions".into(), legacy_defs);
        }
    }
    schema
}

/// One MCP tool, projected from an [`ActionSpec`] (the same value the OpenAPI operation is
/// built from).
pub fn tool_json(spec: &ActionSpec) -> Value {
    let output = spec.output_schema();
    json!({
        "name": spec.mcp_name(),
        "description": format!(
            "{} — {} action, effect {}.",
            spec.name,
            spec.kind.as_str(),
            spec.effect.as_str()
        ),
        "inputSchema": spec.input_schema(),
        "outputSchema": tool_output_schema(&output),
        "annotations": {
            "readOnlyHint": spec.effect.as_str() == "read",
            "destructiveHint": spec.effect.as_str() == "destructive",
            "idempotentHint": spec.idempotent,
            "openWorldHint": spec.kind.as_str() == "external",
        },
        "_meta": {
            // The agent imports an external MCP system's tool as `object.verb` from this key and
            // falls back to `tool.<snake>` when it is absent (`agent`'s `mcp_import.rs:199-211`).
            // Without it a conveyor tool would import as `tool.projects_create`, so the job's
            // operation names would never match this registry (S06b).
            "operation": spec.name,
            "x-action-name": spec.name,
            "x-action-version": spec.version,
            "x-spec-hash": spec.spec_hash(),
        },
    })
}

fn session_of(context: &RequestContext<RoleServer>) -> Option<Session> {
    let parts = context.extensions.get::<http::request::Parts>()?;
    parts.extensions.get::<Session>().cloned()
}

fn request_id_of(context: &RequestContext<RoleServer>) -> Option<String> {
    let parts = context.extensions.get::<http::request::Parts>()?;
    parts
        .headers
        .get("x-request-id")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
}

/// The `Idempotency-Key` HTTP header of this MCP request.
///
/// It is the transport's key, exactly as on `POST /api/actions/...` — not a member of the
/// action's input (which the schema would reject) and not `_meta` (which rmcp drops when
/// it deserializes `CallToolRequestParams`; measured 2026-11-08).
fn idempotency_key_of(context: &RequestContext<RoleServer>) -> Option<String> {
    let parts = context.extensions.get::<http::request::Parts>()?;
    parts
        .headers
        .get("idempotency-key")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
}

fn trace_id_of(context: &RequestContext<RoleServer>) -> Option<String> {
    let parts = context.extensions.get::<http::request::Parts>()?;
    parts
        .headers
        .get("traceparent")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split('-').nth(1))
        .map(str::to_owned)
}

/// The per-request tool filter from `X-Conveyor-Mcp-Tools`, or the full surface when absent.
///
/// A malformed header is JSON-RPC `-32602` (invalid params), never a silently empty list.
fn tool_filter_of(context: &RequestContext<RoleServer>) -> Result<filter::ToolFilter, McpError> {
    let Some(parts) = context.extensions.get::<http::request::Parts>() else {
        return Ok(filter::ToolFilter::all());
    };
    filter::from_headers(&parts.headers).map_err(|message| McpError::invalid_params(message, None))
}

/// The MCP server. One instance per session; the tenant and the rights come from the
/// credential carried by each request, not from the session that opened it.
#[derive(Clone)]
pub struct McpServer {
    deps: McpDeps,
}

impl McpServer {
    /// Build a handler over the shared dependencies.
    pub fn new(deps: McpDeps) -> Self {
        Self { deps }
    }
}

impl ServerHandler for McpServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(
            ServerCapabilities::builder()
                .enable_tools()
                .enable_tasks()
                .build(),
        )
        .with_instructions(
            "conveyor actions. Every tool is one action of the HTTP registry; \
                 `tools/call` takes the action's input document as its arguments. \
                 A task-capable action (projects.execute) returns a task whose id is its run; \
                 poll `tasks/get`, answer `inputRequests` with `tasks/update`, stop with \
                 `tasks/cancel`.",
        )
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, McpError> {
        let Some(session) = session_of(&context) else {
            return Err(McpError::invalid_request("unauthenticated", None));
        };
        let filter = tool_filter_of(&context)?;
        // A machine principal sees its tenant's channel grants, NOT its role's surface (S06d).
        // The role is `kata_executor` for every intra-action check; the grant set is where the
        // elevation lives, so intersecting it with the role would hide `projects.create` — the
        // very action the agent exists to call.
        let mut tools: Vec<Tool> = if let Some(authority) = &session.channel {
            registry()
                .iter()
                // T7 (#958): a cluster verb is broker-only for every principal, including a
                // granted machine — the shared `invoke` refuses a direct call.
                .filter(|spec| {
                    spec.permits_channel(authority)
                        && !crate::ops::is_cluster_destination(spec.name.as_ref())
                        && filter.allows_action(spec.name.as_ref())
                })
                .map(tool_json)
                .filter_map(|value| serde_json::from_value(value).ok())
                .collect()
        } else {
            registry()
                .permitted(session.role)
                .filter(|spec| {
                    !crate::ops::is_cluster_destination(spec.name.as_ref())
                        && filter.allows_action(spec.name.as_ref())
                })
                .map(tool_json)
                .filter_map(|value| serde_json::from_value(value).ok())
                .collect()
        };
        // S04 P1: the tenant's approved imported actions are tools of the same session.
        match crate::resolve::imported(&self.deps.pool, session.tenant).await {
            Ok(imported) => {
                for action in imported {
                    let visible = match &session.channel {
                        Some(authority) => {
                            !action.machine_forbidden()
                                && crate::channel::allows(authority, &action.name)
                        }
                        None => action.permits_role(session.role),
                    };
                    if visible
                        && filter.allows_action(&action.name)
                        && let Ok(tool) = serde_json::from_value::<Tool>(action.tool_json())
                    {
                        tools.push(tool);
                    }
                }
            }
            Err(error) => tracing::warn!(%error, "tools/list: imported actions unavailable"),
        }
        Ok(ListToolsResult {
            tools,
            next_cursor: None,
            result_type: None,
            ttl_ms: None,
            cache_scope: None,
            meta: None,
        })
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, McpError> {
        let Some(session) = session_of(&context) else {
            return Err(McpError::invalid_request("unauthenticated", None));
        };
        let filter = tool_filter_of(&context)?;
        let tool_name = request.name.as_ref();
        // S04 P1: a compiled action first, then the tenant's approved imported rows. Both
        // arrive at the same `invoke`, so HTTP and MCP cannot diverge. An unknown NAME is a
        // JSON-RPC -32602; a tool outside this role's set resolves and the shared `invoke`
        // refuses it (the S4-D6 guarantee is the `tools/list` absence, not indistinguishability
        // at `tools/call`).
        let (action_name, route_path, task_capable) =
            match registry().iter().find(|spec| spec.mcp_name() == tool_name) {
                Some(spec) => {
                    // A machine principal is different: its channel grants ARE its contract, so an
                    // action outside them (or under the floor) is refused in the same words as an
                    // unknown name — the refusal must not tell a long-lived unattended credential
                    // what else exists.
                    if let Some(authority) = &session.channel
                        && !spec.permits_channel(authority)
                    {
                        return Err(McpError::invalid_params(
                            format!("unknown tool {:?}", request.name),
                            None,
                        ));
                    }
                    (spec.name.to_string(), spec.route_path(), spec.task_capable)
                }
                None => {
                    let imported = crate::resolve::imported(&self.deps.pool, session.tenant)
                        .await
                        .map_err(|_| McpError::internal_error("resolve imported actions", None))?;
                    let matches: Vec<_> = imported
                        .into_iter()
                        .filter(|action| action.mcp_name() == tool_name)
                        .collect();
                    match matches.as_slice() {
                        [] => {
                            return Err(McpError::invalid_params(
                                format!("unknown tool {:?}", request.name),
                                None,
                            ));
                        }
                        [action] => {
                            let visible = match &session.channel {
                                Some(authority) => {
                                    !action.machine_forbidden()
                                        && crate::channel::allows(authority, &action.name)
                                }
                                None => action.permits_role(session.role),
                            };
                            if !visible {
                                return Err(McpError::invalid_params(
                                    format!("unknown tool {:?}", request.name),
                                    None,
                                ));
                            }
                            (action.name.clone(), action.route_path(), false)
                        }
                        _ => {
                            return Err(McpError::invalid_params(
                                format!(
                                    "tool {:?} is ambiguous: MCP names are not injective",
                                    request.name
                                ),
                                None,
                            ));
                        }
                    }
                }
            };
        // The per-request filter narrows what this session may call; a tool outside it is
        // refused in the same style as coding's `X-Coding-Mcp-Tools` refusal.
        if !filter.allows_action(&action_name) {
            return Err(McpError::invalid_params(
                format!(
                    "tool {:?} is not exposed by this server (X-Conveyor-Mcp-Tools)",
                    request.name
                ),
                None,
            ));
        }

        let input = request
            .arguments
            .map(Value::Object)
            .unwrap_or_else(|| json!({}));
        let invoke_request = InvokeRequest {
            credential_alias: None,
            action: action_name,
            input,
            precondition: None,
            idempotency_key: idempotency_key_of(&context),
            approval_id: None,
            actor_id: session.principal.user_id.as_uuid(),
            actor_kind: session.principal.kind.as_actor_kind().to_owned(),
            role: session.role,
            policy: session.policy.clone(),
            authority: Authority::of_mcp(&session),
            request_id: request_id_of(&context),
            trace_id: trace_id_of(&context),
            depth: 0,
            app_key: self.deps.app_key.clone(),
            // S16 W7: an MCP call is an ordinary tool invocation and names its caller the same
            // way an HTTP call does — `Other`, no ledger join key; the request id is transport
            // correlation only. Captured only when the action declares `captures_usage`.
            usage: Some(UsageContext {
                caller_kind: conveyor_domain::inference::CallerKind::Other,
                run_id: None,
                run_step_id: None,
                conversation_turn_id: None,
                eval_run_id: None,
                prompt_ref: None,
                prompt_version: None,
                prompt_sha256: None,
                correlation_id: request_id_of(&context),
                benchmark_case_id: None,
                call_role: None,
            }),
        };

        let (status, body) =
            match invoke(&self.deps.pool, registry(), session.tenant, invoke_request).await {
                Ok(outcome) => (outcome.status, outcome.body),
                Err(error) => {
                    let instance = route_path.clone();
                    (
                        error.status,
                        error.problem(Some(&instance), request_id_of(&context).as_deref()),
                    )
                }
            };
        let text = serde_json::to_string(&body).unwrap_or_default();
        // S06c: a task-capable action's successful call is the task's START. The task id is
        // the run the action created; a failed call stays an ordinary error result, so the
        // client never gets a task for work that never started.
        if task_capable && (200..300).contains(&status) {
            return Ok(CallToolResponse::Task(tasks::start_result(&body)?));
        }
        let mut result = CallToolResult::success(vec![ContentBlock::text(text)]);
        // `structuredContent` is an object in every MCP protocol version; a 204 invocation has
        // no body, so the text content is the whole result there.
        if body.is_object() {
            result.structured_content = Some(body);
        }
        result.is_error = Some(!(200..300).contains(&status));
        Ok(result.into())
    }

    async fn get_task(
        &self,
        request: GetTaskParams,
        context: RequestContext<RoleServer>,
    ) -> Result<GetTaskResult, McpError> {
        let Some(session) = session_of(&context) else {
            return Err(McpError::invalid_request("unauthenticated", None));
        };
        tasks::get(&self.deps.pool, &session, &request.task_id).await
    }

    async fn update_task(
        &self,
        request: UpdateTaskParams,
        context: RequestContext<RoleServer>,
    ) -> Result<(), McpError> {
        let Some(session) = session_of(&context) else {
            return Err(McpError::invalid_request("unauthenticated", None));
        };
        // `_meta` is read from the CONTEXT, not from `request.meta`: rmcp strips the wire
        // `params._meta` into the request extensions and the service loop moves it to
        // `context.meta` before dispatch, so `UpdateTaskParams.meta` is always `None` on the
        // wire (measured in rmcp 3.11). This is where the agent platform's
        // `_meta.delegation_ref` reaches `approvals.decide`.
        tasks::update(
            &self.deps.pool,
            &session,
            &request.task_id,
            &request.input_responses,
            &context.meta,
        )
        .await
    }

    async fn cancel_task(
        &self,
        request: CancelTaskParams,
        context: RequestContext<RoleServer>,
    ) -> Result<(), McpError> {
        let Some(session) = session_of(&context) else {
            return Err(McpError::invalid_request("unauthenticated", None));
        };
        tasks::cancel(&self.deps.pool, &session, &request.task_id).await
    }
}

/// The shared MCP session store (#4770).
///
/// `rmcp` calls it after a successful `initialize` and, when a request names a session this
/// instance does not hold in memory (it opened on another instance or before a restart), it
/// loads the handshake parameters and replays `initialize` here. The row holds protocol
/// handshake state only; the credential of each call supplies the tenant and the rights, so
/// restoring a session on another instance never lends the opener's rights.
struct PgSessionStore {
    pool: PgPool,
}

impl PgSessionStore {
    fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn session_store_error(error: impl std::fmt::Display) -> SessionStoreError {
    Box::new(std::io::Error::other(error.to_string()))
}

#[async_trait::async_trait]
impl SessionStore for PgSessionStore {
    async fn load(&self, session_id: &str) -> Result<Option<SessionState>, SessionStoreError> {
        let stored: Option<String> = sqlx::query_scalar(
            "SELECT initialize_params::text FROM mcp_session WHERE session_id = $1",
        )
        .bind(session_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(session_store_error)?;
        let Some(stored) = stored else {
            return Ok(None);
        };
        let state = serde_json::from_str(&stored).map_err(session_store_error)?;
        Ok(Some(state))
    }

    async fn store(&self, session_id: &str, state: &SessionState) -> Result<(), SessionStoreError> {
        let state = serde_json::to_string(state).map_err(session_store_error)?;
        sqlx::query(
            "INSERT INTO mcp_session (session_id, initialize_params)
             VALUES ($1, $2::jsonb)
             ON CONFLICT (session_id) DO UPDATE
                SET initialize_params = EXCLUDED.initialize_params,
                    updated_at = now()",
        )
        .bind(session_id)
        .bind(state)
        .execute(&self.pool)
        .await
        .map_err(session_store_error)?;
        Ok(())
    }

    async fn delete(&self, session_id: &str) -> Result<(), SessionStoreError> {
        sqlx::query("DELETE FROM mcp_session WHERE session_id = $1")
            .bind(session_id)
            .execute(&self.pool)
            .await
            .map_err(session_store_error)?;
        Ok(())
    }
}

/// The `/mcp` tower service. Mount it with `route_service`; the caller's auth middleware
/// must run first (it inserts the [`Session`] the handler reads).
pub fn service(deps: McpDeps) -> StreamableHttpService<McpServer, LocalSessionManager> {
    // Non-exhaustive in rmcp: start from Default and set the fields this service owns.
    // One session per client; the session state is shared through Postgres so any instance
    // answers a session opened on another (a tool call is a bounded request/response, so JSON
    // is simpler than SSE and identical on the wire for the actions this slice serves).
    let store: Arc<dyn SessionStore> = Arc::new(PgSessionStore::new(deps.pool.clone()));
    let mut config = StreamableHttpServerConfig::default();
    config.legacy_session_mode = true;
    config.json_response = true;
    config.session_store = Some(store);
    let config = match std::env::var("CONVEYOR_MCP_ALLOWED_HOSTS") {
        Ok(hosts) if !hosts.trim().is_empty() => {
            config.with_allowed_hosts(hosts.split(',').map(str::trim).filter(|h| !h.is_empty()))
        }
        _ => config,
    };
    let server = McpServer::new(deps);
    StreamableHttpService::new(
        move || Ok(server.clone()),
        Arc::new(LocalSessionManager::default()),
        config,
    )
}

/// A helper for the parity test and S10: invoke through the registry as MCP would, but
/// without a transport. It is the same function `call_tool` calls.
pub async fn mcp_tool_body(
    pool: &PgPool,
    spec: &ActionSpec,
    session: &Session,
    arguments: Value,
    request_id: Option<String>,
    app_key: String,
) -> (u16, Value) {
    let request = InvokeRequest {
        credential_alias: None,
        action: spec.name.to_string(),
        input: arguments,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: session.principal.user_id.as_uuid(),
        actor_kind: session.principal.kind.as_actor_kind().to_owned(),
        role: session.role,
        policy: session.policy.clone(),
        authority: Authority::of_mcp(session),
        request_id: request_id.clone(),
        trace_id: None,
        depth: 0,
        app_key,
        // The `_tool` helper is another MCP entry point into the same seam (S06c); it names the
        // caller exactly as `call_tool` does.
        usage: Some(UsageContext {
            caller_kind: conveyor_domain::inference::CallerKind::Other,
            run_id: None,
            run_step_id: None,
            conversation_turn_id: None,
            eval_run_id: None,
            prompt_ref: None,
            prompt_version: None,
            prompt_sha256: None,
            correlation_id: request_id,
            benchmark_case_id: None,
            call_role: None,
        }),
    };
    match invoke(pool, registry(), session.tenant, request).await {
        Ok(outcome) => (outcome.status, outcome.body),
        Err(error) => {
            let instance = spec.route_path();
            (error.status, error.problem(Some(&instance), None))
        }
    }
}
