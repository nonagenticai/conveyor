#![forbid(unsafe_code)]
//! `agent.run` — the model-driven executor (S13 step 8, CONTRACT §17 / SPEC D22).
//!
//! The loop itself is pure and lives in [`conveyor_workflow::agent`]. This module is the seam the
//! step executor uses: it resolves the run's `capability_agent` into the step input
//! ([`resolve`]) and drives the loop by invoking `inference.chat` and the agent's tools
//! ([`drive`]) — one `action_invocation` per tool call, all on the run's trace id.
//!
//! ⛔ **The action's own handler refuses.** An internal action runs inside the invocation's
//! transaction and [`HandlerCtx`] carries no pool, so a handler cannot call [`invoke`] for the
//! model or a tool: doing so would need a second connection while the first holds the
//! transaction. The executor (`crate::workflow::node`) is the only layer that already invokes
//! actions outside a transaction, so it special-cases `agent.run` and calls [`drive`]. A direct
//! `POST /api/actions/agent.run/invocations` therefore fails typed instead of pretending to run a
//! loop it cannot drive.
//!
//! The tool allowlist is the resolved `tools` array, not the principal's scopes alone: a call the
//! model names but the executor did not declare is refused **before** execution
//! (`action-not-found`) and fed back to the model, never audited after the fact (CONTRACT §17).

use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

use conveyor_auth::Role;
use conveyor_domain::RunStatus;
use conveyor_domain::TenantId;
use conveyor_domain::inference::CallerKind;
use conveyor_domain::organisation::ReleaseAnatomy;
use conveyor_store as store;
use conveyor_workflow::agent::{
    Agent, AgentConfig, AgentError, ContextBudget, DEFAULT_MAX_PROMPT_CHARS,
    DEFAULT_MAX_TOOL_RESULT_CHARS, MAX_TURNS, Message, ModelReply, Plan, Reply, ToolCall,
    ToolReply, prompt_chars,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::invoke::{ActionError, Authority, HandlerCtx, InvokeRequest, UsageContext, invoke};
use crate::registry::registry;
use crate::spec::{Effect, FieldError, HandlerOutput};

/// The external action the loop calls for the model.
pub const MODEL_ACTION: &str = "inference.chat";

/// The action the loop asks once per step: the tenant's per-step fail-closed gate (conveyor#2359
/// P4). The action is closed by default; a tenant opts in through its own settings.
pub const STEP_GATE_ACTION: &str = "run.gate";

/// The gate's answer budget. A gate that cannot decide within it fails the step closed.
const STEP_GATE_TIMEOUT: Duration = Duration::from_secs(2);

/// One message in the step input, in the shape the renderer and the loop share.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AgentMessage {
    /// `system`, `user`, `assistant` or `tool`.
    pub role: String,
    /// The text, when there is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    /// The calls an assistant message asked for.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tool_calls: Vec<AgentToolCall>,
    /// The call a `tool` message answers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
    /// The tool's name, on a `tool` message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// One tool call in the step input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AgentToolCall {
    /// The model's call id.
    pub id: String,
    /// The registry action.
    pub name: String,
    /// The arguments, already parsed.
    #[serde(default)]
    pub arguments: Value,
}

/// The `agent.run` step input: exactly what CONTRACT §17 says the executor resolves.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AgentRunIn {
    /// The model ref.
    pub model: String,
    /// The conversation, including the system message the executor rendered from `prompt_ref`.
    pub messages: Vec<AgentMessage>,
    /// The tool schemas the model may name.
    #[serde(default)]
    pub tools: Vec<Value>,
    /// Turns allowed; absent takes the contract default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_turns: Option<u8>,
    /// Tool calls allowed; absent takes the contract default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_tool_calls: Option<u8>,
    /// Wall clock; absent takes the contract default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<i64>,
    /// Prompt and tool-result budget; absent takes the contract default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_budget: Option<ContextBudget>,
    /// The `capability_agent` this was resolved from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capability_agent_id: Option<Uuid>,
    /// `<name>@<version>`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt_ref: Option<String>,
    /// The run the step executes inside.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_id: Option<Uuid>,
    /// The `run_step` the step executes for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_step_id: Option<Uuid>,
    /// The trusted benchmark case this step works inside (#1735 P3). The producer sets it on the
    /// request; `drive` copies it onto every tool invocation's [`UsageContext`]. The model cannot
    /// name a case: the sandbox tool inputs are closed and carry no case field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub benchmark_case_id: Option<Uuid>,
    /// Agent→agent depth; absent is 0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub depth: Option<u8>,
}

impl AgentRunIn {
    /// The loop's config.
    pub fn into_config(self) -> AgentConfig {
        AgentConfig {
            model: self.model,
            messages: self
                .messages
                .into_iter()
                .map(|message| Message {
                    role: message.role,
                    content: message.content,
                    tool_calls: message
                        .tool_calls
                        .into_iter()
                        .map(|call| ToolCall {
                            id: call.id,
                            name: call.name,
                            arguments: call.arguments,
                        })
                        .collect(),
                    tool_call_id: message.tool_call_id,
                    name: message.name,
                })
                .collect(),
            tools: self.tools,
            broker_tools: BTreeMap::new(),
            broker_schemas: BTreeMap::new(),
            max_turns: self.max_turns,
            max_tool_calls: self.max_tool_calls,
            timeout_ms: self.timeout_ms,
            context_budget: self.context_budget,
            capability_agent_id: self.capability_agent_id,
            prompt_ref: self.prompt_ref,
            // The direct input path has no compiled prompt; `resolve` fills these from the
            // recipe it compiled. Never read from the caller's input.
            prompt_version: None,
            prompt_sha256: None,
            run_id: self.run_id,
            run_step_id: self.run_step_id,
            benchmark_case_id: self.benchmark_case_id,
            depth: self.depth,
        }
    }
}

/// One tool call in the output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AgentRunTool {
    /// The model's call id.
    pub id: String,
    /// The action invoked.
    pub name: String,
    /// Whether it failed or was refused.
    pub is_error: bool,
    /// The `action_invocation` the engine wrote, when it wrote one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invocation_id: Option<Uuid>,
}

/// What a finished loop produced.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AgentRunOut {
    /// The model's final text.
    pub output: String,
    /// Turns used.
    pub turns: u8,
    /// Every tool call, in order.
    pub tool_calls: Vec<AgentRunTool>,
    /// The last reply's `usage`, when the router sent one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage: Option<Value>,
    /// The `capability_agent` the executor resolved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capability_agent_id: Option<Uuid>,
    /// `<name>@<version>`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt_ref: Option<String>,
    /// The compiled recipe's version (S16 W7).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt_version: Option<String>,
    /// SHA-256 of the compiled system text — the draft's provenance (S21 step 4).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt_sha256: Option<String>,
    /// The model ref every call was made against — the other half of the step's provenance pin
    /// (§B08.7). Carried in the step output so the row writer persists the value the router was
    /// actually asked for, never a re-resolution of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_ref: Option<String>,
    /// Old exchanges dropped to keep every model-call prompt within the context budget.
    #[serde(default)]
    pub context_trimmed: u32,
    /// Tool results truncated to the per-result context cap.
    #[serde(default)]
    pub tool_results_truncated: u32,
}

impl From<conveyor_workflow::agent::AgentOutput> for AgentRunOut {
    fn from(output: conveyor_workflow::agent::AgentOutput) -> Self {
        Self {
            output: output.output,
            turns: output.turns,
            tool_calls: output
                .tool_calls
                .into_iter()
                .map(|call| AgentRunTool {
                    id: call.id,
                    name: call.name,
                    is_error: call.is_error,
                    invocation_id: call.invocation_id,
                })
                .collect(),
            usage: output.usage,
            capability_agent_id: output.capability_agent_id,
            prompt_ref: output.prompt_ref,
            prompt_version: None,
            prompt_sha256: None,
            model_ref: None,
            context_trimmed: output.context_trimmed,
            tool_results_truncated: output.tool_results_truncated,
        }
    }
}

/// Where one loop runs: the run, its step, and the executor's authority.
pub(crate) struct RunTrace<'a> {
    /// The run.
    pub run_id: Uuid,
    /// The `run_step` the node attempt records.
    pub run_step_id: Option<Uuid>,
    /// The nesting depth the caller is at; each model/tool call is one deeper.
    pub depth: u32,
    /// The node attempt's idempotency key: model and tool calls are keyed under it, so a node
    /// retry replays stored responses instead of buying a second round of effects.
    pub idempotency_prefix: Option<&'a str>,
    /// `APP_KEY` — entitlement reads the invocation may perform.
    pub app_key: &'a str,
    /// The recorded context-call row for this step's compiled prompt, when a manifest was written.
    pub context_call_id: Option<Uuid>,
    /// The one coding workspace every brokered tool call is held to, whatever id the model names.
    pub workspace_id: Option<&'a str>,
    /// The longest answer one model call may give. When set, a call whose highest possible cost
    /// does not fit in what is left of the run's budget is refused before it is made.
    pub max_answer_tokens: Option<u32>,
}

/// The first prompt does not fit in the context budget; no model was called.
pub(crate) const PROMPT_TOO_LONG: &str = "agent.context_budget_exceeded";

/// The one coding workspace an authoring step may work in, and the tools it may use there.
pub(crate) struct PinnedWorkspace<'a> {
    /// The workspace's id.
    pub id: &'a str,
    /// The canonical names of the tools offered to the model; every one takes the id as `id`.
    pub tools: &'a [&'a str],
    /// The longest answer one model call may give ([`RunTrace::max_answer_tokens`]).
    pub max_answer_tokens: u32,
    /// The most characters of messages and tools the first model call may carry. It is at most the
    /// loop's own limit, which holds for the later calls.
    pub first_prompt_chars: usize,
}

/// The declared action. Its handler refuses (see the module docs); the loop runs in the executor.
#[crate::action(
    name = "agent.run",
    version = 1,
    kind = "internal",
    scopes = ["workflows:write"],
    idempotent = false,
    timeout_ms = 300000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn agent_run(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    _input: AgentRunIn,
) -> Result<HandlerOutput<AgentRunOut>, ActionError> {
    Err(ActionError::new(
        409,
        "conflict",
        "agent.run executes inside a run's step, driven by its executor; start a workflow run \
         that names it rather than invoking the action directly (CONTRACT §17)",
    ))
}

/// Whether a model-named tool is on the executor's resolved surface.
///
/// This is the one gate between a tool call the model invents and an invocation: `allowed` is
/// built once from the bound capability's `allowed_actions` (or the unbound step's `tools`), and a
/// name outside it is answered `action-not-found` and fed back to the model (CONTRACT §17), never
/// dispatched. Extracted so a test can prove the refusal without a model stub.
pub fn tool_permitted(allowed: &[String], name: &str) -> bool {
    allowed.iter().any(|allowed_name| allowed_name == name)
}

/// Resolve the step input for an `agent.run` node (CONTRACT §17: the step executor, not the loop).
///
/// **A bound run is resolved from its row first, and the row is authoritative.** When the run
/// carries a `capability_agent_id`, the row supplies `model_ref`, `allowed_actions` → tool
/// schemas, the caps and the prompt recipe. The step input may supply the messages (the compiled
/// prompt is inserted here) and may **lower** a cap, never raise it; it may not substitute the
/// model, the tool surface, the prompt recipe or the executor. A conflicting field is refused by
/// name — D22's one persisted source is not advisory.
///
/// **An unbound run uses the explicit path**: the step input carries `model` and `messages`, and
/// the config records truthfully that no `capability_agent` was resolved (S13 §5.3 "Sequencing").
pub(crate) async fn resolve(
    pool: &PgPool,
    tenant: TenantId,
    run_id: Uuid,
    run_step_id: Option<Uuid>,
    capability_agent_id: Option<Uuid>,
    node_input: &Value,
    release: Option<&ReleaseAnatomy>,
) -> Result<(AgentConfig, Option<Uuid>), ActionError> {
    if let Some(agent_id) = capability_agent_id {
        return resolve_bound(
            pool,
            tenant,
            run_id,
            run_step_id,
            agent_id,
            node_input,
            release,
        )
        .await;
    }

    let has_model = node_input.get("model").and_then(Value::as_str).is_some();
    let has_messages = node_input.get("messages").is_some();
    if !(has_model && has_messages) {
        return Err(ActionError::new(
            422,
            "agent.config_missing",
            format!(
                "run {run_id} declares no capability_agent and the step input carries no explicit \
                 agent config (model + messages are required on the explicit path)"
            ),
        ));
    }
    let input: AgentRunIn = serde_json::from_value(node_input.clone()).map_err(|error| {
        ActionError::new(
            422,
            "agent.config_invalid",
            format!("the step input is not an agent config: {error}"),
        )
    })?;
    if input.capability_agent_id.is_some() {
        return Err(config_conflict(
            "the step input claims a capability_agent_id, but the run declares no executor \
             (CONTRACT §17: the run is the one source)",
        ));
    }
    // The explicit path compiles no recipe, but a caller that still names a `prompt_ref` must
    // name a real pin. Current code holds itself to the ledger's pin shape (`0237`); the CHECK
    // keeps a transitional allowance for the prior release's unvalidated explicit-path writes
    // under `call_role = 'subject'` until that release's rollback window closes. A malformed ref
    // here is a typed 422, never a lost ledger row.
    if let Some(reference) = input.prompt_ref.as_deref()
        && !valid_prompt_ref(reference)
    {
        return Err(config_invalid(format!(
            "prompt_ref must be `<key>@<version>` matching `^[a-z][a-z0-9_]*@[1-9][0-9]*$`, \
             got {reference:?}"
        )));
    }
    let mut config = input.into_config();
    config.capability_agent_id = None;
    config.run_id = Some(run_id);
    config.run_step_id = run_step_id;
    Ok((config, None))
}

/// How deep a synthesized schema example expands nested objects before it falls back to a scalar
/// placeholder, so a recursive or malformed schema cannot overflow the stack.
const EXAMPLE_DEPTH_CAP: usize = 8;
/// Maximum object nodes one synthesized example may expand; prevents branching recursive schemas
/// from exploding the example size.
const EXAMPLE_NODE_CAP: usize = 512;
/// Maximum consecutive `$ref`/union hops one example path may follow.
const EXAMPLE_HOP_CAP: usize = 64;

/// A one-line example of a call document, built from the schema the model is judged by.
///
/// The schema is the contract. A schema that names its own example is quoted verbatim; otherwise
/// the example shows the root members (and each nested object's required members), so a small
/// model sees the action's real input shape and that the arguments are the input document itself,
/// not a wrapper and not a string.
fn call_example(schema: &Value) -> String {
    if let Some(example) = schema_example(schema) {
        return serde_json::to_string(example).unwrap_or_else(|_| "{}".to_owned());
    }
    let mut nodes = EXAMPLE_NODE_CAP;
    let mut seen: Vec<&str> = Vec::new();
    serde_json::to_string(&object_example(schema, schema, 0, 0, &mut nodes, &mut seen))
        .unwrap_or_else(|_| "{}".to_owned())
}

/// A schema's own explicit object example, when it names one.
fn schema_example(schema: &Value) -> Option<&Value> {
    schema
        .get("examples")
        .and_then(Value::as_array)
        .and_then(|examples| examples.iter().find(|value| value.is_object()))
}

/// The object example for `object_schema`: its required members, or its first member when it
/// declares none. `root` is the document `$ref` pointers resolve against; `depth` counts object
/// nesting, `nodes` bounds total expansion, and `seen` breaks a recursive reference path.
fn object_example<'a>(
    root: &'a Value,
    object_schema: &'a Value,
    depth: usize,
    hops: usize,
    nodes: &mut usize,
    seen: &mut Vec<&'a str>,
) -> Value {
    if depth >= EXAMPLE_DEPTH_CAP || *nodes == 0 {
        return Value::Object(serde_json::Map::new());
    }
    *nodes = nodes.saturating_sub(1);
    let properties = object_schema.get("properties").and_then(Value::as_object);
    let required: Vec<&str> = object_schema
        .get("required")
        .and_then(Value::as_array)
        .map(|keys| keys.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let mut object = serde_json::Map::new();
    if let Some(properties) = properties {
        let mut members: Vec<(&String, &Value)> = required
            .iter()
            .filter_map(|key| properties.get_key_value(*key))
            .collect();
        if members.is_empty() {
            members = properties.iter().take(1).collect();
        }
        for (key, member) in members {
            if *nodes == 0 {
                break;
            }
            object.insert(
                key.clone(),
                example_member(root, member, depth + 1, hops, nodes, seen),
            );
        }
    }
    Value::Object(object)
}

/// The placeholder one schema member's example uses: a member's own example, const or enum when
/// the schema names one, a resolved `$ref` or `anyOf`/`oneOf` option, an object built from its
/// required members, otherwise a value of the declared type. `$ref`/union hops do not consume the
/// object-depth cap; recursive reference paths and the node cap bound expansion.
fn example_member<'a>(
    root: &'a Value,
    member: &'a Value,
    depth: usize,
    hops: usize,
    nodes: &mut usize,
    seen: &mut Vec<&'a str>,
) -> Value {
    if let Some(example) = schema_example(member) {
        return example.clone();
    }
    if let Some(value) = member.get("const") {
        return value.clone();
    }
    if let Some(value) = member
        .get("enum")
        .and_then(Value::as_array)
        .and_then(|values| values.first())
    {
        return value.clone();
    }
    if *nodes == 0 {
        return scalar_placeholder(member);
    }
    *nodes = nodes.saturating_sub(1);
    if let Some(reference) = member.get("$ref").and_then(Value::as_str)
        && let Some(resolved) = root.pointer(reference.trim_start_matches('#'))
    {
        if seen.contains(&reference) || hops >= EXAMPLE_HOP_CAP {
            return scalar_placeholder(resolved);
        }
        seen.push(reference);
        let value = example_member(root, resolved, depth, hops + 1, nodes, seen);
        seen.pop();
        return value;
    }
    if let Some(options) = member
        .get("anyOf")
        .or_else(|| member.get("oneOf"))
        .and_then(Value::as_array)
    {
        let option = options
            .iter()
            .find(|option| !is_null_only(option))
            .or_else(|| options.first());
        if let Some(option) = option {
            if hops >= EXAMPLE_HOP_CAP {
                return scalar_placeholder(option);
            }
            return example_member(root, option, depth, hops + 1, nodes, seen);
        }
    }
    match declared_type(member) {
        Some("object") => object_example(root, member, depth, hops, nodes, seen),
        _ => scalar_placeholder(member),
    }
}

/// The non-null type a schema member declares, including a nullable `["t", "null"]` type list.
fn declared_type(member: &Value) -> Option<&str> {
    match member.get("type") {
        Some(Value::String(kind)) => Some(kind.as_str()),
        Some(Value::Array(kinds)) => kinds
            .iter()
            .filter_map(Value::as_str)
            .find(|kind| *kind != "null"),
        _ => None,
    }
}

/// Whether a schema option only admits `null` (so an `anyOf`/`oneOf` prefers another option).
fn is_null_only(option: &Value) -> bool {
    match option.get("type") {
        Some(Value::String(kind)) => kind == "null",
        Some(Value::Array(kinds)) => {
            !kinds.is_empty() && kinds.iter().all(|kind| kind.as_str() == Some("null"))
        }
        _ => false,
    }
}

/// The value placeholder a scalar member's example uses when the schema carries no example,
/// const or enum of its own.
fn scalar_placeholder(member: &Value) -> Value {
    match declared_type(member) {
        Some("string") => serde_json::json!("<string>"),
        Some("integer" | "number") => serde_json::json!(0),
        Some("boolean") => serde_json::json!(false),
        Some("array") => serde_json::json!([]),
        Some("object") => serde_json::json!({}),
        _ => serde_json::json!("<value>"),
    }
}

/// How deep the model-facing schema expands object members before a recursive schema falls back
/// to its declared shape. `$ref` and union hops do not consume this depth; a visited-reference
/// path and the node cap bound cycles and branching.
const MODEL_SCHEMA_DEPTH_CAP: usize = 8;
/// Maximum schema nodes one projected tool may expand; prevents a branching recursive schema
/// from growing the model-facing schema without bound.
const MODEL_SCHEMA_NODE_CAP: usize = 1_000;
/// Maximum consecutive `$ref`/union hops one schema path may follow.
const MODEL_SCHEMA_HOP_CAP: usize = 64;
/// Longest schema description copied into the model-facing schema.
const MODEL_SCHEMA_DESCRIPTION_CHARS: usize = 600;

/// The longest example quoted into a tool description; an oversized explicit example is omitted
/// rather than cut into invalid JSON.
const MODEL_TOOL_EXAMPLE_CHARS: usize = 4_000;

/// One model-facing function tool: the wire name, a truthful description with the argument
/// contract and nested example, and a normalized schema that resolves `$ref`/`$defs` for the
/// model. `canonical_schema` stays the validation source in the executor.
fn projected_tool(wire: &str, canonical: &str, canonical_schema: &Value) -> Value {
    let parameters = model_facing_schema(canonical_schema);
    let example = call_example(canonical_schema);
    let example = if example.chars().count() > MODEL_TOOL_EXAMPLE_CHARS {
        String::new()
    } else {
        example
    };
    let mut description = format!(
        "{canonical}. The arguments ARE this action's input document: pass one JSON object that \
         matches `parameters` at the top level (do not wrap the whole document in another object \
         and do not send it as a JSON string). Preserve every nested object exactly as declared: \
         do not flatten, hoist, or remove nested objects."
    );
    if !example.is_empty() {
        description.push_str(&format!(" Example: {example}"));
    }
    json!({
        "type": "function",
        "function": {
            "name": wire,
            "description": description,
            "parameters": parameters,
        }
    })
}

/// The model-facing form of a schema: `$ref` is resolved from the document root, a nullable
/// `anyOf`/`oneOf` wrapper is unwrapped, nullable `type` arrays drop the null, and
/// `$defs`/metadata keys the model does not need are dropped. Alternatives with several real
/// options stay alternatives; depth, visited references and node count keep recursion finite.
fn model_facing_schema(schema: &Value) -> Value {
    let mut seen: Vec<&str> = Vec::new();
    let mut nodes = MODEL_SCHEMA_NODE_CAP;
    normalize_schema(schema, schema, 0, 0, &mut seen, &mut nodes)
}

fn normalize_schema<'a>(
    root: &'a Value,
    schema: &'a Value,
    depth: usize,
    hops: usize,
    seen: &mut Vec<&'a str>,
    nodes: &mut usize,
) -> Value {
    if *nodes == 0 {
        return fallback_schema(schema);
    }
    *nodes = nodes.saturating_sub(1);
    if let Some(reference) = schema.get("$ref").and_then(Value::as_str) {
        let Some(resolved) = root.pointer(reference.trim_start_matches('#')) else {
            return fallback_schema(schema);
        };
        if seen.contains(&reference) || hops >= MODEL_SCHEMA_HOP_CAP {
            return fallback_schema(resolved);
        }
        seen.push(reference);
        let mut value = normalize_schema(root, resolved, depth, hops + 1, seen, nodes);
        seen.pop();
        copy_schema_siblings(schema, &mut value);
        return value;
    }
    if let Some(options) = schema
        .get("anyOf")
        .or_else(|| schema.get("oneOf"))
        .and_then(Value::as_array)
    {
        if hops >= MODEL_SCHEMA_HOP_CAP {
            return fallback_schema(schema);
        }
        let non_null: Vec<&Value> = options
            .iter()
            .filter(|option| !is_null_only(option))
            .collect();
        if non_null.len() == 1 && non_null.len() < options.len() {
            let mut value = normalize_schema(root, non_null[0], depth, hops + 1, seen, nodes);
            copy_schema_siblings(schema, &mut value);
            return value;
        }
        let key = if schema.get("anyOf").is_some() {
            "anyOf"
        } else {
            "oneOf"
        };
        let mut object = serde_json::Map::new();
        object.insert(
            key.to_owned(),
            Value::Array(
                options
                    .iter()
                    .map(|option| normalize_schema(root, option, depth, hops + 1, seen, nodes))
                    .collect(),
            ),
        );
        if let Some(description) = schema.get("description").and_then(Value::as_str) {
            object.insert(
                "description".to_owned(),
                json!(clip_text(description, MODEL_SCHEMA_DESCRIPTION_CHARS)),
            );
        }
        return Value::Object(object);
    }
    if depth >= MODEL_SCHEMA_DEPTH_CAP {
        return fallback_schema(schema);
    }
    let mut object = serde_json::Map::new();
    for (key, value) in schema.as_object().into_iter().flatten() {
        match key.as_str() {
            "$schema"
            | "$id"
            | "$defs"
            | "definitions"
            | "properties"
            | "items"
            | "additionalProperties"
            | "allOf"
            | "$ref"
            | "anyOf"
            | "oneOf" => {}
            "description" => {
                if let Some(text) = value.as_str() {
                    object.insert(
                        key.clone(),
                        json!(clip_text(text, MODEL_SCHEMA_DESCRIPTION_CHARS)),
                    );
                } else {
                    object.insert(key.clone(), value.clone());
                }
            }
            "type" => {
                if let Value::Array(kinds) = value {
                    let non_null: Vec<Value> = kinds
                        .iter()
                        .filter(|kind| kind.as_str() != Some("null"))
                        .cloned()
                        .collect();
                    if non_null.len() == 1 && non_null.len() < kinds.len() {
                        object.insert(key.clone(), non_null[0].clone());
                    } else {
                        object.insert(key.clone(), value.clone());
                    }
                } else {
                    object.insert(key.clone(), value.clone());
                }
            }
            _ => {
                object.insert(key.clone(), value.clone());
            }
        }
    }
    if let Some(properties) = schema.get("properties").and_then(Value::as_object) {
        let mut out = serde_json::Map::new();
        for (name, property) in properties {
            if *nodes == 0 {
                break;
            }
            out.insert(
                name.clone(),
                normalize_schema(root, property, depth + 1, hops, seen, nodes),
            );
        }
        object.insert("properties".to_owned(), Value::Object(out));
    }
    if let Some(items) = schema.get("items") {
        object.insert(
            "items".to_owned(),
            normalize_schema(root, items, depth + 1, hops, seen, nodes),
        );
    }
    if let Some(additional) = schema.get("additionalProperties") {
        let normalized = match additional {
            Value::Object(_) => normalize_schema(root, additional, depth + 1, hops, seen, nodes),
            _ => additional.clone(),
        };
        object.insert("additionalProperties".to_owned(), normalized);
    }
    if let Some(options) = schema.get("allOf").and_then(Value::as_array) {
        let mut normalized = Vec::new();
        for option in options {
            if *nodes == 0 {
                break;
            }
            normalized.push(normalize_schema(root, option, depth + 1, hops, seen, nodes));
        }
        object.insert("allOf".to_owned(), Value::Array(normalized));
    }
    Value::Object(object)
}

/// Keep the sibling metadata of a `$ref` or nullable-union wrapper when the resolved target does
/// not carry its own.
fn copy_schema_siblings(source: &Value, target: &mut Value) {
    let Some(object) = target.as_object_mut() else {
        return;
    };
    for key in ["description", "default", "examples", "title"] {
        if !object.contains_key(key)
            && let Some(value) = source.get(key)
        {
            let value = if key == "description" {
                value
                    .as_str()
                    .map(|text| json!(clip_text(text, MODEL_SCHEMA_DESCRIPTION_CHARS)))
                    .unwrap_or_else(|| value.clone())
            } else {
                value.clone()
            };
            object.insert(key.to_owned(), value);
        }
    }
}

fn clip_text(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_owned();
    }
    let mut out: String = text.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}

/// The bounded fallback for a schema expanded past [`MODEL_SCHEMA_DEPTH_CAP`]: its declared
/// type/const/enum and description, never a recursive expansion.
fn fallback_schema(schema: &Value) -> Value {
    let mut object = serde_json::Map::new();
    if let Some(options) = schema
        .get("anyOf")
        .or_else(|| schema.get("oneOf"))
        .and_then(Value::as_array)
    {
        let key = if schema.get("anyOf").is_some() {
            "anyOf"
        } else {
            "oneOf"
        };
        let variants: Vec<Value> = options
            .iter()
            .filter(|option| !is_null_only(option))
            .map(fallback_schema)
            .collect();
        if !variants.is_empty() {
            object.insert(key.to_owned(), Value::Array(variants));
        }
    }
    let kind = declared_type(schema).or_else(|| {
        if schema.get("properties").is_some() {
            Some("object")
        } else {
            None
        }
    });
    if let Some(kind) = kind {
        object.insert("type".to_owned(), json!(kind));
    }
    for key in ["const", "enum", "description"] {
        if let Some(value) = schema.get(key) {
            let value = if key == "description" {
                value
                    .as_str()
                    .map(|text| json!(clip_text(text, MODEL_SCHEMA_DESCRIPTION_CHARS)))
                    .unwrap_or_else(|| value.clone())
            } else {
                value.clone()
            };
            object.insert(key.to_owned(), value);
        }
    }
    if object.is_empty() {
        json!({"type": "object"})
    } else {
        Value::Object(object)
    }
}

/// Decode exactly one JSON-string layer for members the tool's schema types as an object or an
/// array.
///
/// Small models stringify a nested object although the schema asks for an object: measured live
/// 2026-12-14, the recorded input of `coding.jobs_create` was
/// `{"kind":"check","input":"{\"kind\":\"git\",…}"}` — the inner content exactly right, the
/// member a string. The tool's own schema decides: only a member whose resolved type is an
/// object or an array is decoded, only one layer, and only when the string parses to a JSON
/// object or array. Everything else — a string-typed member, a non-JSON string, a scalar — is
/// left exactly as the model sent it, so the broker's refusal still names the field.
fn decode_stringified_arguments(schema: &Value, arguments: &Value) -> Value {
    decode_stringified_value(schema, schema, arguments)
}

fn decode_stringified_value(root: &Value, schema: &Value, value: &Value) -> Value {
    let resolved = deref_schema(root, schema);
    match value {
        Value::String(text) => {
            let (object, array) = container_types(root, resolved);
            if (object || array)
                && let Ok(parsed @ (Value::Object(_) | Value::Array(_))) =
                    serde_json::from_str::<Value>(text)
            {
                let fits = matches!(&parsed, Value::Object(_) if object)
                    || matches!(&parsed, Value::Array(_) if array);
                if fits {
                    return decode_stringified_value(root, resolved, &parsed);
                }
            }
            value.clone()
        }
        Value::Object(members) => {
            let properties = resolved.get("properties").and_then(Value::as_object);
            let mut out = serde_json::Map::new();
            for (key, member) in members {
                let decoded = match properties.and_then(|properties| properties.get(key)) {
                    Some(member_schema) => decode_stringified_value(root, member_schema, member),
                    None => member.clone(),
                };
                out.insert(key.clone(), decoded);
            }
            Value::Object(out)
        }
        Value::Array(items) => {
            let items_schema = resolved.get("items");
            Value::Array(
                items
                    .iter()
                    .map(|item| match items_schema {
                        Some(schema) => decode_stringified_value(root, schema, item),
                        None => item.clone(),
                    })
                    .collect(),
            )
        }
        other => other.clone(),
    }
}

/// The schema a `$ref` (`#/$defs/X`) points at inside the same document.
fn deref_schema<'a>(root: &'a Value, schema: &'a Value) -> &'a Value {
    let mut current = schema;
    for _ in 0..8 {
        match current.get("$ref").and_then(Value::as_str) {
            Some(reference) => match root.pointer(reference.trim_start_matches('#')) {
                Some(target) => current = target,
                None => return schema,
            },
            None => return current,
        }
    }
    schema
}

/// Whether a schema can hold a JSON object or array, through `$ref` or `anyOf`/`oneOf`.
fn container_types(root: &Value, schema: &Value) -> (bool, bool) {
    let resolved = deref_schema(root, schema);
    let kind = resolved.get("type").and_then(Value::as_str);
    let mut object = kind == Some("object") || resolved.get("properties").is_some();
    let mut array = kind == Some("array");
    for selector in ["anyOf", "oneOf"] {
        if let Some(options) = resolved.get(selector).and_then(Value::as_array) {
            for option in options {
                let (inner_object, inner_array) = container_types(root, option);
                object |= inner_object;
                array |= inner_array;
            }
        }
    }
    (object, array)
}

/// The bound half of [`resolve`]: the row is the configuration; the step input may only narrow it.
async fn resolve_bound(
    pool: &PgPool,
    tenant: TenantId,
    run_id: Uuid,
    run_step_id: Option<Uuid>,
    agent_id: Uuid,
    node_input: &Value,
    release: Option<&ReleaseAnatomy>,
) -> Result<(AgentConfig, Option<Uuid>), ActionError> {
    if let Some(claimed) = node_input
        .get("capability_agent_id")
        .and_then(Value::as_str)
    {
        let claimed = Uuid::parse_str(claimed).map_err(|error| {
            config_invalid(format!("capability_agent_id is not a uuid: {error}"))
        })?;
        if claimed != agent_id {
            return Err(config_conflict(format!(
                "the step input names capability_agent {claimed}; the run is bound to {agent_id}"
            )));
        }
    }

    let mut tx = store::begin_scoped(pool, tenant).await.map_err(|error| {
        tracing::error!(%error, "agent.run: begin the capability read");
        ActionError::internal()
    })?;
    let record = store::capability::get_agent_tx(&mut tx, tenant, agent_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "agent.run: read the capability agent");
            ActionError::internal()
        })?
        .ok_or_else(|| {
            ActionError::new(
                422,
                "agent.executor_missing",
                format!("run {run_id} names capability_agent {agent_id}, which does not exist"),
            )
        })?;
    tx.commit().await.map_err(|error| {
        tracing::error!(%error, "agent.run: commit the capability read");
        ActionError::internal()
    })?;

    if record.status != "active" {
        return Err(ActionError::new(
            409,
            "capability_not_ready",
            format!(
                "capability_agent {agent_id} is {:?}, not active",
                record.status
            ),
        ));
    }

    // The frozen release is the execution authority (ADR 0010): its model, recipe and caps win
    // over the live row, and the row is the outer ceiling the release may narrow.
    let effective_model = match release {
        Some(anatomy) => anatomy.effective_model_ref(&record.model_ref).to_owned(),
        None => record.model_ref.clone(),
    };
    let effective_prompt = match release {
        Some(anatomy) => anatomy
            .effective_prompt_ref(record.prompt_ref.as_deref())
            .map(str::to_owned),
        None => record.prompt_ref.clone(),
    };
    // SPEC_V2 §7.7: a model call exists only over compiled text. An agent with no prompt has no
    // compiler input, so the run refuses here — before any inference and before the loop starts.
    if effective_prompt.is_none() {
        return Err(ActionError::new(
            409,
            "capability_not_ready",
            format!(
                "capability_agent {agent_id} names no prompt_ref; a model call needs compiled text"
            ),
        ));
    }

    // How the row's configuration is defended: a step may narrow it, never substitute it.
    if let Some(model) = node_input.get("model").and_then(Value::as_str)
        && model != effective_model.as_str()
    {
        return Err(config_conflict(format!(
            "the step input names model {model:?}; the bound capability_agent {agent_id} uses {effective_model:?}"
        )));
    }
    if let Some(tools) = node_input.get("tools") {
        match tools.as_array() {
            Some(list) if list.is_empty() => {}
            _ => {
                return Err(config_conflict(format!(
                    "the step input supplies tools; the bound capability_agent {agent_id}'s \
                     allowed_actions are the tool surface"
                )));
            }
        }
    }
    if let Some(reference) = node_input.get("prompt_ref").and_then(Value::as_str)
        && Some(reference) != effective_prompt.as_deref()
    {
        return Err(config_conflict(format!(
            "the step input names prompt {reference:?}; the bound capability_agent {agent_id} \
             resolves {effective_prompt:?}"
        )));
    }
    let bound_turns = match release {
        Some(anatomy) => anatomy.effective_max_iterations(record.max_iterations),
        None => u8::try_from(record.max_iterations).unwrap_or(MAX_TURNS),
    };
    let max_turns = match node_input.get("max_turns") {
        None | Some(Value::Null) => bound_turns,
        Some(value) => {
            let asked = value
                .as_u64()
                .ok_or_else(|| config_invalid("max_turns is not a non-negative integer"))?;
            if asked > u64::from(bound_turns) {
                return Err(cap_exceeds_bound(
                    "max_turns",
                    asked,
                    u64::from(bound_turns),
                ));
            }
            u8::try_from(asked).map_err(|_| config_invalid("max_turns does not fit a u8"))?
        }
    };
    let bound_timeout_ms = match release {
        Some(anatomy) => anatomy.effective_timeout_ms(record.timeout_secs),
        None => i64::from(record.timeout_secs) * 1000,
    };
    let timeout_ms = match node_input.get("timeout_ms") {
        None | Some(Value::Null) => bound_timeout_ms,
        Some(value) => {
            let asked = value
                .as_i64()
                .ok_or_else(|| config_invalid("timeout_ms is not an integer"))?;
            if asked > bound_timeout_ms {
                return Err(cap_exceeds_bound("timeout_ms", asked, bound_timeout_ms));
            }
            asked
        }
    };
    let bound_tool_calls = release.and_then(ReleaseAnatomy::effective_max_tool_calls);
    let max_tool_calls = match node_input.get("max_tool_calls") {
        None | Some(Value::Null) => bound_tool_calls,
        Some(value) => {
            let asked = value
                .as_u64()
                .and_then(|asked| u8::try_from(asked).ok())
                .ok_or_else(|| config_invalid("max_tool_calls is not a u8"))?;
            if let Some(bound) = bound_tool_calls
                && asked > bound
            {
                return Err(cap_exceeds_bound("max_tool_calls", asked, bound));
            }
            Some(asked)
        }
    };

    let mut tools = Vec::with_capacity(record.allowed_actions.len());
    let mut projected: BTreeSet<String> = BTreeSet::new();
    for name in &record.allowed_actions {
        // `tools.call` is the broker's dispatch action, never a model-facing tool. When it is in
        // the allowlist, the run's bound tools are projected below in its place (#556).
        if name.as_str() == crate::tools::TOOLS_CALL {
            continue;
        }
        let Some(spec) = registry().get(name) else {
            return Err(capability_not_ready(
                "allowed_actions",
                "unknown_action",
                format!("{name} is not a registered action"),
            ));
        };
        let canonical_schema = spec.input_schema();
        projected.insert(spec.name.to_string());
        tools.push(projected_tool(
            spec.name.as_ref(),
            spec.name.as_ref(),
            &canonical_schema,
        ));
    }

    // SPEC_V2 §4.5: the agent's Tools source is "the curated list of tools bound to this job,
    // with their closed schemas". `tools.call` in `allowed_actions` is the permission gate
    // (CONTRACT §17: the row remains the allowlist); the binding pins which tools exist. The set
    // is resolved once, here, and pinned for the step — a mid-run binding change is a new step.
    let mut broker_tools = BTreeMap::new();
    let mut broker_schemas = BTreeMap::new();
    if record
        .allowed_actions
        .iter()
        .any(|name| name.as_str() == crate::tools::TOOLS_CALL)
    {
        let mut tx = store::begin_scoped(pool, tenant).await.map_err(|error| {
            tracing::error!(%error, "agent.run: begin the tool-binding read");
            ActionError::internal()
        })?;
        let run_ctx = store::tool::run_context(&mut tx, tenant, run_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "agent.run: read the run's tool context");
                ActionError::internal()
            })?
            .ok_or_else(|| {
                ActionError::new(
                    409,
                    "tool_not_ready",
                    format!("run {run_id} is not in this tenant"),
                )
            })?;
        let bound = store::tool::bound_tools(&mut tx, tenant, &run_ctx)
            .await
            .map_err(|error| {
                tracing::error!(%error, "agent.run: read the run's bound tools");
                ActionError::internal()
            })?;
        tx.commit().await.map_err(|error| {
            tracing::error!(%error, "agent.run: commit the tool-binding read");
            ActionError::internal()
        })?;

        // Every canonical name the BINDING reaches, before either ceiling narrows it. The
        // release-grant readiness check below reads this set: a granted op with no bound tool is
        // a refusal, while an op narrowed off by a ceiling is a legitimate silent absence.
        let mut bound_canonical: BTreeSet<String> = BTreeSet::new();
        for tool in bound {
            let Some(effect) = Effect::parse(&tool.effect) else {
                tracing::error!(tool = %tool.tool_key, effect = %tool.effect, "agent.run: unknown tool effect");
                return Err(ActionError::internal());
            };
            let Some(ceiling) = Effect::parse(&tool.effect_ceiling) else {
                tracing::error!(tool = %tool.tool_key, ceiling = %tool.effect_ceiling, "agent.run: unknown binding ceiling");
                return Err(ActionError::internal());
            };
            let canonical = format!("{}.{}", tool.toolkit_key, tool.tool_key);
            bound_canonical.insert(canonical.clone());
            // A binding narrows: a tool above the ceiling is not offered to the model. The broker
            // re-checks at call time if the model names it by another route.
            if effect.rank() > ceiling.rank() {
                continue;
            }
            // The release grant narrows further (SPEC_V2 §11.4): only an enabled operation whose
            // effect is within the grant's ceiling reaches the model. A release that declares no
            // grants projects no brokered tool at all — an empty allowlist, never "allow all".
            if let Some(anatomy) = release {
                let Some(grant) = anatomy.enabled_grant(&canonical) else {
                    continue;
                };
                if !crate::spec::admitted_by(effect, grant.max_side_effect) {
                    continue;
                }
            }
            let wire = format!("{}_{}", tool.toolkit_key, tool.tool_key.replace('.', "_"));
            if !projected.insert(wire.clone()) {
                return Err(capability_not_ready(
                    "allowed_actions",
                    "tool_name_conflict",
                    format!("the projected tool {wire:?} collides with an allowed action"),
                ));
            }
            let canonical_schema = tool.input_schema.clone();
            broker_schemas.insert(wire.clone(), canonical_schema.clone());
            tools.push(projected_tool(&wire, &canonical, &canonical_schema));
            broker_tools.insert(wire, canonical);
        }

        // An enabled grant op the binding cannot reach is a refusal, before any model call: the
        // model must not be offered a job the run cannot do, and the run must not silently lack a
        // tool its release promises (SPEC_V2 §11.3 step 1 applied to the agent surface).
        if let Some(anatomy) = release {
            for grant in anatomy.grants.iter().filter(|grant| grant.enabled) {
                if !bound_canonical.contains(&grant.op) {
                    return Err(capability_not_ready(
                        "grants",
                        "tool_not_ready",
                        format!(
                            "the release grants {} but the run's binding reaches no published tool \
                             for it",
                            grant.op
                        ),
                    ));
                }
            }
        }
    }

    let mut messages: Vec<AgentMessage> = node_input
        .get("messages")
        .cloned()
        .map(serde_json::from_value)
        .transpose()
        .map_err(|error| {
            ActionError::new(
                422,
                "agent.config_invalid",
                format!("the node input's messages are malformed: {error}"),
            )
        })?
        .unwrap_or_default();

    let context_budget = match node_input.get("context_budget") {
        None | Some(Value::Null) => None,
        Some(value) => {
            let asked: ContextBudget = serde_json::from_value(value.clone())
                .map_err(|error| config_invalid(format!("context_budget is invalid: {error}")))?;
            if asked.max_prompt_chars > DEFAULT_MAX_PROMPT_CHARS {
                return Err(cap_exceeds_bound(
                    "context_budget.max_prompt_chars",
                    asked.max_prompt_chars as u64,
                    DEFAULT_MAX_PROMPT_CHARS as u64,
                ));
            }
            if asked.max_tool_result_chars > DEFAULT_MAX_TOOL_RESULT_CHARS {
                return Err(cap_exceeds_bound(
                    "context_budget.max_tool_result_chars",
                    asked.max_tool_result_chars as u64,
                    DEFAULT_MAX_TOOL_RESULT_CHARS as u64,
                ));
            }
            Some(asked)
        }
    };
    let effective_budget = context_budget.unwrap_or_default();

    // Validate the full effective caps BEFORE compiling the prompt or writing the context
    // manifest. `Agent::start` refuses the same values, but it runs in `drive` after the manifest
    // transaction has committed, so an invalid cap would leave an orphan
    // run_context_manifest/run_context_call row for a step that never invokes a model. Reuse the
    // loop's own `caps()` validation so the error code and message match the driver exactly.
    let caps_check = AgentConfig {
        model: effective_model.clone(),
        messages: Vec::new(),
        tools: Vec::new(),
        broker_tools: BTreeMap::new(),
        broker_schemas: BTreeMap::new(),
        max_turns: Some(max_turns),
        max_tool_calls,
        timeout_ms: Some(timeout_ms),
        capability_agent_id: Some(agent_id),
        prompt_ref: effective_prompt.clone(),
        prompt_version: None,
        prompt_sha256: None,
        run_id: Some(run_id),
        run_step_id,
        benchmark_case_id: None,
        depth: Some(0),
        context_budget,
    };
    if let Err(error) = caps_check.caps() {
        return Err(typed(error));
    }
    // Validate the producer's trusted case id before compiling or recording the manifest, so a
    // malformed value cannot leave an orphan manifest call for a prompt that never ran.
    let benchmark_case_id = match node_input.get("benchmark_case_id") {
        None | Some(Value::Null) => None,
        Some(Value::String(raw)) => Some(Uuid::parse_str(raw).map_err(|error| {
            config_invalid(format!("benchmark_case_id is not a uuid: {error}"))
        })?),
        Some(_) => {
            return Err(config_invalid("benchmark_case_id must be a uuid string"));
        }
    };
    // A well-formed uuid is not enough: the case must exist in this tenant before the manifest
    // is written, so an unknown id is a typed config refusal and leaves no orphan manifest call.
    if let Some(case_id) = benchmark_case_id {
        let mut case_tx = store::begin_scoped_read_only(pool, tenant)
            .await
            .map_err(|error| {
                tracing::error!(%error, %case_id, "agent.run: begin the benchmark case read");
                ActionError::internal()
            })?;
        match store::benchmark::session_case_tx(&mut case_tx, tenant, case_id).await {
            Ok(_) => {}
            Err(store::benchmark::BenchmarkStoreError::NotFound { .. }) => {
                return Err(config_invalid(format!(
                    "benchmark_case_id {case_id} is not a known benchmark case"
                )));
            }
            Err(error) => {
                tracing::error!(%error, %case_id, "agent.run: read the benchmark case");
                return Err(ActionError::internal());
            }
        }
    }

    // The resolved path has exactly one source for the system message: the catalogue (SPEC D27).
    // A caller-supplied one here would make the compiled prompt and the input two truths, so it
    // is refused rather than silently preferred either way.
    let mut compiled_identity: Option<(String, String)> = None;
    let mut context_call_id: Option<Uuid> = None;
    if let Some(reference) = effective_prompt.as_deref() {
        if messages.iter().any(|message| message.role == "system") {
            return Err(ActionError::new(
                422,
                "agent.prompt_conflict",
                format!(
                    "capability_agent {agent_id} resolves prompt {reference:?}; the step input must \
                     not also carry a system message (the catalogue is the one source)"
                ),
            ));
        }
        let crate::prompt::CompiledWithManifest {
            prompt,
            mut manifest,
        } = crate::prompt::compile_for_run_with_manifest(
            pool,
            tenant,
            run_id,
            run_step_id,
            reference,
            release,
        )
        .await
        .map_err(|error| error.into_action_error("agent.run"))?;
        if let Some(policy) = manifest.policy.as_object_mut() {
            policy.insert("capability_id".to_owned(), json!(record.capability_id));
            policy.insert("capability_agent_id".to_owned(), json!(agent_id));
            policy.insert("model_ref".to_owned(), json!(&effective_model));
            if let Some(hash) = node_input.get("release_hash").and_then(Value::as_str) {
                policy.insert("release_hash".to_owned(), json!(hash));
            }
            if let Some(gate) = node_input.get("gate").filter(|value| !value.is_null()) {
                policy.insert("gate_policy".to_owned(), gate.clone());
            }
        }
        let prompt_version = prompt.version.clone();
        let prompt_sha256 = prompt.sha256.clone();
        compiled_identity = Some((prompt_version.clone(), prompt_sha256.clone()));
        messages.insert(
            0,
            AgentMessage {
                role: "system".to_owned(),
                content: Some(prompt.text),
                tool_calls: Vec::new(),
                tool_call_id: None,
                name: None,
            },
        );
        // Reconcile the effective ContextBudget against the compiled prompt plus the tool and
        // message overhead BEFORE writing the manifest, so a refusal leaves no orphan manifest.
        // The refusal names both numbers.
        let wire_messages: Vec<Message> = messages
            .iter()
            .map(|message| Message {
                role: message.role.clone(),
                content: message.content.clone(),
                tool_calls: message
                    .tool_calls
                    .iter()
                    .map(|call| ToolCall {
                        id: call.id.clone(),
                        name: call.name.clone(),
                        arguments: call.arguments.clone(),
                    })
                    .collect(),
                tool_call_id: message.tool_call_id.clone(),
                name: message.name.clone(),
            })
            .collect();
        let needed_chars = prompt_chars(&wire_messages, &tools);
        if needed_chars > effective_budget.max_prompt_chars {
            return Err(ActionError::new(
                422,
                PROMPT_TOO_LONG,
                format!(
                    "the compiled prompt plus tool and message overhead renders {needed_chars} \
                     chars, over the effective context_budget.max_prompt_chars of {} chars",
                    effective_budget.max_prompt_chars
                ),
            ));
        }
        if let Some(budget) = manifest.budget.as_object_mut() {
            budget.insert(
                "context_budget_chars".to_owned(),
                json!(effective_budget.max_prompt_chars),
            );
            budget.insert("compiled_prompt_chars".to_owned(), json!(needed_chars));
        }
        let mut manifest_tx = store::begin_scoped(pool, tenant).await.map_err(|error| {
            tracing::error!(%error, "agent.run: begin the context manifest write");
            ActionError::internal()
        })?;
        let call = store::context_manifest::NewContextCall {
            run_step_id,
            action: "agent.run",
            prompt_ref: reference,
            prompt_version: &prompt_version,
            prompt_sha256: &prompt_sha256,
            model_ref: Some(&effective_model),
            eligible_sources: manifest.eligible_sources,
            eligible_memory: manifest.eligible_memory,
            entries: manifest.entries,
            policy: manifest.policy,
            budget: manifest.budget,
            reconstructable: manifest.reconstructable,
            missing: manifest.missing,
            eval_case_id: None,
            eval_rep: None,
            eval_attempt: None,
        };
        context_call_id = Some(
            store::context_manifest::record_call_tx(&mut manifest_tx, tenant, run_id, &call)
                .await
                .map_err(|error| {
                    tracing::error!(%error, "agent.run: record the context manifest");
                    ActionError::internal()
                })?,
        );
        manifest_tx.commit().await.map_err(|error| {
            tracing::error!(%error, "agent.run: commit the context manifest");
            ActionError::internal()
        })?;
    }

    let input = AgentRunIn {
        model: effective_model,
        messages,
        tools,
        max_turns: Some(max_turns),
        max_tool_calls,
        timeout_ms: Some(timeout_ms),
        context_budget,
        capability_agent_id: Some(agent_id),
        prompt_ref: effective_prompt,
        run_id: Some(run_id),
        run_step_id,
        // The producer's trusted case id rides the step input; a bound agent does not own it.
        benchmark_case_id,
        depth: Some(0),
    };
    let mut config = input.into_config();
    config.broker_tools = broker_tools;
    config.broker_schemas = broker_schemas;
    if let Some((version, sha256)) = compiled_identity {
        config.prompt_version = Some(version);
        config.prompt_sha256 = Some(sha256);
    }
    Ok((config, context_call_id))
}

/// The step input is malformed for the field it names.
fn config_invalid(detail: impl Into<String>) -> ActionError {
    ActionError::new(422, "agent.config_invalid", detail)
}

/// The step input tries to substitute a field the run's `capability_agent` owns.
fn config_conflict(detail: impl Into<String>) -> ActionError {
    ActionError::new(422, "agent.config_conflict", detail)
}

/// The ledger's `prompt_ref` pin shape (migration 0237): `<key>@<version>` with a lower-case
/// ASCII key starting with a letter and a positive version with no leading zero.
fn valid_prompt_ref(reference: &str) -> bool {
    let Some((key, version)) = reference.split_once('@') else {
        return false;
    };
    matches!(key.as_bytes().first(), Some(first) if first.is_ascii_lowercase())
        && key
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
        && version
            .as_bytes()
            .first()
            .is_some_and(|first| first.is_ascii_digit() && *first != b'0')
        && version.bytes().all(|byte| byte.is_ascii_digit())
}

/// The step input raises a cap above the bound agent's (CONTRACT §17: lower, never raise).
fn cap_exceeds_bound(
    field: &str,
    asked: impl std::fmt::Display,
    bound: impl std::fmt::Display,
) -> ActionError {
    ActionError::new(
        422,
        "agent.cap_exceeds_bound",
        format!(
            "the step input's {field} = {asked} exceeds the bound capability agent's {bound} \
             (CONTRACT §17: a step may lower a cap, never raise it)"
        ),
    )
}

fn capability_not_ready(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::new(
        409,
        "capability_not_ready",
        "agent.run: the run's capability is not ready",
    )
    .with_errors(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

/// The agent's remaining wall clock, or `None` when the cap is already spent.
///
/// CONTRACT §17's cap is wall clock, but the loop is pure and only learns the elapsed time from a
/// reply between turns: a model or tool call still in flight when the cap passes would otherwise
/// keep the step alive past it (measured live 2026-11-17: 347 753 ms against a 300 000 ms cap).
/// The executor therefore bounds every call by what is left of the budget.
fn budget_remaining(started: Instant, cap_ms: i64) -> Option<Duration> {
    let cap = Duration::from_millis(u64::try_from(cap_ms).unwrap_or(u64::MAX));
    let remaining = cap.saturating_sub(started.elapsed());
    (!remaining.is_zero()).then_some(remaining)
}

/// The typed `agent.timeout` the loop fails with when the budget is spent.
fn budget_spent(started: Instant, cap_ms: i64) -> ActionError {
    typed(AgentError::Timeout {
        elapsed_ms: started.elapsed().as_millis() as i64,
        cap: cap_ms,
    })
}

/// Read the run's status and pending nudges at one loop boundary (D78, conveyor#1259 P3).
///
/// One store call on the caller's scoped connection. The loop runs this at the top of every
/// iteration, before the next model or tool call.
///
/// `None` means the id names no row in `run` — a benchmark producer or eval run drives a
/// `benchmark_run`/eval row, and this table holds only the workflow runs a walk steers. That is
/// not a dead run: a steered run's stop IS a terminal status on its row, which the caller still
/// checks. Reporting `None` as "not live" refused every producer tick before its first model
/// call (measured 2026-12-03, `benchmark_producer`: zero calls, `no_attempt`).
async fn read_boundary(
    pool: &PgPool,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<Option<store::run::RunBoundaryRecord>, ActionError> {
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(|error| {
        tracing::error!(%error, run = %run_id, "agent.run: begin the boundary read");
        ActionError::internal()
    })?;
    let boundary = store::run::run_boundary_tx(&mut tx, tenant, run_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, run = %run_id, "agent.run: read the run boundary");
            ActionError::internal()
        })?;
    // conveyor#2359 P6: the overdue sweep's liveness beat, written at the agent loop top. The
    // UPDATE is a no-op for a run that is not `running` (and for a benchmark producer, whose
    // id names no row), so it never resets a waiting or terminal run's sweep clock.
    store::run::touch_run_progress_tx(&mut tx, tenant, run_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, run = %run_id, "agent.run: record the progress beat");
            ActionError::internal()
        })?;
    tx.commit().await.map_err(|error| {
        tracing::error!(%error, run = %run_id, "agent.run: commit the boundary read");
        ActionError::internal()
    })?;
    Ok(boundary)
}

/// Mark the nudges the loop just applied, before the next call (design §4: inject, mark, resume).
async fn mark_nudges_injected(
    pool: &PgPool,
    tenant: TenantId,
    run_id: Uuid,
    ids: &[Uuid],
) -> Result<(), ActionError> {
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(|error| {
        tracing::error!(%error, run = %run_id, "agent.run: begin the nudge mark");
        ActionError::internal()
    })?;
    store::run::mark_nudges_injected_tx(&mut tx, tenant, run_id, ids)
        .await
        .map_err(|error| {
            tracing::error!(%error, run = %run_id, "agent.run: mark the nudges injected");
            ActionError::internal()
        })?;
    tx.commit().await.map_err(|error| {
        tracing::error!(%error, run = %run_id, "agent.run: commit the nudge mark");
        ActionError::internal()
    })?;
    Ok(())
}

/// Ask the tenant's per-step gate once, before a live run takes its next model or tool call.
///
/// The action is closed by default (see [`crate::control::run_gate`]): a tenant that never opted in
/// is answered `allow`. When it is on, its answer is honoured exactly — `allow` continues,
/// `pending` defers (a retryable 5xx the step executors already map to `Deferred`), and `deny` is
/// a `409 gate_denied`. A silent gate (a timeout, a 5xx, or a verdict this loop cannot read) fails
/// closed as `503 gate_unavailable`: the step never runs on an unanswered gate.
async fn ask_step_gate(
    pool: &PgPool,
    tenant: TenantId,
    run: &RunTrace<'_>,
    actor_id: Uuid,
    actor_kind: &str,
    position: u32,
) -> Result<(), ActionError> {
    let call = invoke(
        pool,
        registry(),
        tenant,
        InvokeRequest {
            credential_alias: None,
            action: STEP_GATE_ACTION.to_owned(),
            input: json!({
                "run_id": run.run_id,
                "run_step_id": run.run_step_id,
                "position": i32::try_from(position).unwrap_or(i32::MAX),
            }),
            precondition: None,
            // Fresh every attempt: a step that deferred on a pending approval must see that
            // approval land, so the ask is never replayed from a stored answer.
            idempotency_key: None,
            approval_id: None,
            actor_id,
            actor_kind: actor_kind.to_owned(),
            role: Role::KataExecutor,
            policy: Default::default(),
            authority: Authority::Internal,
            request_id: Some(format!("agent.run:{}:gate{position}", run.run_id)),
            trace_id: Some(format!("run:{}", run.run_id)),
            depth: run.depth.saturating_add(1),
            app_key: run.app_key.to_owned(),
            usage: None,
        },
    );
    let outcome = tokio::time::timeout(STEP_GATE_TIMEOUT, call)
        .await
        .map_err(|_| gate_unavailable("the per-step gate did not answer within its budget"))?
        .map_err(|error| {
            if error.status >= 500 {
                gate_unavailable(format!(
                    "the per-step gate is unavailable: {}",
                    error.detail
                ))
            } else {
                error
            }
        })?;
    let out = outcome.body.get("output").unwrap_or(&outcome.body);
    match out.get("verdict").and_then(Value::as_str) {
        Some("allow") => Ok(()),
        Some("pending") => Err(ActionError::new(
            503,
            "gate_pending",
            "the per-step gate answered pending; the step is deferred until it decides",
        )),
        Some("deny") => Err(ActionError::new(
            409,
            "gate_denied",
            "the per-step gate denied this step",
        )),
        other => Err(gate_unavailable(format!(
            "the per-step gate answered no recognised verdict ({other:?})"
        ))),
    }
}

/// The `503 gate_unavailable` a gate that could not answer produces — fail closed.
fn gate_unavailable(detail: impl Into<String>) -> ActionError {
    ActionError::new(503, "gate_unavailable", detail)
}

/// Append steering turns into whatever budget room remains, clipping or omitting a nudge rather
/// than dropping the conversation's tool exchange. The history was already fitted by the loop.
fn append_steering_within_budget(
    mut messages: Vec<Message>,
    tools: &[Value],
    budget: usize,
    steering: &[Message],
) -> Vec<Message> {
    for nudge in steering {
        let text = nudge.content.clone().unwrap_or_default();
        let chars = text.chars().count();
        let build = |take: usize| -> Message {
            let content = if take >= chars {
                text.clone()
            } else {
                let mut clipped: String = text.chars().take(take).collect();
                clipped.push('…');
                clipped
            };
            Message {
                content: Some(content),
                ..nudge.clone()
            }
        };
        let fits = |candidate: &Message| -> bool {
            let mut trial = messages.clone();
            trial.push(candidate.clone());
            prompt_chars(&trial, tools) <= budget
        };
        let full = build(chars);
        if fits(&full) {
            messages.push(full);
            continue;
        }
        let mut best: Option<Message> = None;
        let mut low = 0usize;
        let mut high = chars;
        while low <= high {
            let mid = low + (high - low) / 2;
            let candidate = build(mid);
            if fits(&candidate) {
                best = Some(candidate);
                low = mid + 1;
            } else if mid == 0 {
                break;
            } else {
                high = mid - 1;
            }
        }
        if let Some(candidate) = best {
            messages.push(candidate);
        }
    }
    messages
}

/// Drive one loop to its end. Every effect goes through [`invoke`], so each model call and tool
/// call is an `action_invocation` on the run's trace id with the engine's idempotency and audit.
pub(crate) async fn drive(
    pool: &PgPool,
    tenant: TenantId,
    run: &RunTrace<'_>,
    config: AgentConfig,
) -> Result<AgentRunOut, ActionError> {
    let agent_id = config.capability_agent_id;
    // #1735 P3: the trusted case id travels on every tool invocation the loop makes, on both
    // lanes (the broker and a direct registry action).
    let benchmark_case_id = config.benchmark_case_id;
    let (mut agent, mut plan) = Agent::start(config).map_err(typed)?;
    // CONTRACT §17: an internal invocation still acts as a real principal. When the run names an
    // agent, its own `app_user` is the principal — the agent is never a borrowed human. Only an
    // agent with no minted principal (installed before the backfill) falls back to the tenant's
    // service actor. Without an actor the call runs as the nil uuid, and an action that records
    // its author fails its foreign key (`documents.compose` → `document.created_by`, measured live
    // 2026-11-17).
    let agent_actor = match agent_id {
        Some(agent_id) => store::identity::agent_actor(pool, tenant, agent_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "agent.run: resolve the agent principal");
                ActionError::internal()
            })?,
        None => None,
    };
    let actor_id = match agent_actor {
        Some(id) => id,
        None => store::identity::tenant_actor(pool, tenant)
            .await
            .map_err(|error| {
                tracing::error!(%error, "agent.run: resolve the tenant actor");
                ActionError::internal()
            })?
            .ok_or_else(|| {
                ActionError::new(
                    422,
                    "agent.no_actor",
                    "the tenant has no active member for an agent run to act as",
                )
            })?,
    };
    // #1859: the kind the engine records must name the principal `actor_id` resolved above.
    // `agent_actor` returns the agent's own `app_user` and its query filters `u.kind = 'agent'`,
    // so when it resolved a row BOTH invocations below — the model call and every tool call the
    // loop makes — are that agent's own acts and record `agent`, never a separate service
    // caller's. Only the pre-backfill fallback to the tenant actor keeps the `service`
    // attribution it had before.
    let actor_kind = if agent_actor.is_some() {
        "agent"
    } else {
        "service"
    };
    let started = Instant::now();
    // conveyor#2359 P4: the per-step gate is opt-in per tenant, default off. Read the switch
    // once here so a tenant that never enabled it neither pays the per-step call nor sees a
    // `run.gate` invocation in its trace. `run.gate` still answers `allow` for a direct caller.
    let step_gate_enabled = {
        let mut conn = pool.acquire().await.map_err(|error| {
            tracing::error!(%error, "agent.run: acquire a connection to read the run-gate switch");
            ActionError::internal()
        })?;
        let row = store::actions::tenant_get(&mut conn, tenant)
            .await
            .map_err(|error| {
                tracing::error!(%error, "agent.run: read the run-gate switch");
                ActionError::internal()
            })?;
        row.as_ref()
            .and_then(|row| row.settings.get("run_gate"))
            .and_then(|config| config.get("enabled"))
            .and_then(Value::as_bool)
            .unwrap_or(false)
    };
    let cap_ms = agent.caps().timeout_ms;
    let allowed: Vec<String> = agent
        .tool_names()
        .iter()
        .map(|name| (*name).to_owned())
        .collect();
    let prompt_ref = agent.prompt_ref().map(str::to_owned);
    let prompt_version = agent.prompt_version().map(str::to_owned);
    let prompt_sha256 = agent.prompt_sha256().map(str::to_owned);
    // The recorded context-call row names the compiled prompt this step ran; when a manifest was
    // written it is the correlation id every invocation of this step carries.
    let correlation_id = Some(match run.context_call_id {
        Some(id) => format!("run:{}:context_call:{}", run.run_id, id),
        None => format!("run:{}", run.run_id),
    });
    // The steering turns `runs.nudge` accepted while this run was live. A nudge is executor
    // input, not a delivered conversation (D78 §4), so it is kept beside the loop and appended
    // to every model call after it lands — it never enters the loop's canonical history.
    let mut steering: Vec<Message> = Vec::new();
    // The step/turn ordinal the per-step gate is asked under (1-based, one per loop iteration).
    let mut step: u32 = 0;

    loop {
        step = step.saturating_add(1);
        // D78 §3–§4, the pause boundary: one store call reads the stop and any pending nudge
        // before the next Plan::CallModel/Plan::CallTool. An in-flight call is never interrupted;
        // the check only runs between calls, and a terminal run stops the loop before it spends.
        //
        // An absent row is not a dead run: a benchmark producer or eval run names a
        // `benchmark_run`/eval row, so there is nothing here to stop or inject and the loop
        // continues. A steered run's stop is its row's terminal status, checked below.
        let boundary = read_boundary(pool, tenant, run.run_id).await?;
        if let Some(boundary) = &boundary {
            if RunStatus::TERMINAL.contains(&boundary.status) {
                return Err(ActionError::new(
                    409,
                    "run_not_live",
                    format!(
                        "run {} is {}; the executor stopped at the step boundary",
                        run.run_id, boundary.status
                    ),
                ));
            }
            // A loop that is already finishing has no model call left to steer: leave a late
            // nudge pending rather than claim an injection the model never saw.
            if matches!(&plan, Plan::CallModel { .. } | Plan::CallTool(_))
                && !boundary.nudges.is_empty()
            {
                let ids: Vec<Uuid> = boundary.nudges.iter().map(|nudge| nudge.id).collect();
                for nudge in &boundary.nudges {
                    steering.push(Message::text("user", nudge.message.clone()));
                }
                mark_nudges_injected(pool, tenant, run.run_id, &ids).await?;
            }
        }
        let Some(remaining) = budget_remaining(started, cap_ms) else {
            return Err(budget_spent(started, cap_ms));
        };
        // conveyor#2359 P4: ask the tenant's per-step gate once, before any model or tool call.
        // Only a live run is gated — a benchmark producer has no run row, so its step is not a
        // run's step and has no verdict to record. A tenant that never opted in is not asked at
        // all; reading the switch once per run keeps the default-off path free of gate calls.
        if boundary.is_some() && step_gate_enabled {
            ask_step_gate(pool, tenant, run, actor_id, actor_kind, step).await?;
        }
        match plan {
            Plan::CallModel {
                model,
                mut messages,
                tools,
            } => {
                // The steering turns follow the loop's own history, so the model reads them as
                // the latest user instruction at the boundary and keeps them as the loop resumes.
                // They must never evict the just-executed tool exchange, so fit them into the
                // budget's remaining room (truncating or omitting a nudge when there is none).
                if !steering.is_empty() {
                    messages = append_steering_within_budget(
                        messages,
                        &tools,
                        agent.caps().prompt_budget_chars,
                        &steering,
                    );
                }
                let turn = u32::from(agent.turns()) + 1;
                // An agent with NO tool surface sends no `tools` field at all, never
                // `"tools": []`. `CompletionIn` already omits an empty array
                // (`skip_serializing_if`), and OpenAI-compatible backends reject the empty one:
                // vLLM answers 400 "`tools` must not be an empty array" before the model is
                // dialled, which is how every tool-less executor failed live on 2026-11-15.
                let mut input = json!({
                    "model": model,
                    "messages": messages.iter().map(wire_message).collect::<Vec<_>>(),
                });
                if !tools.is_empty() {
                    input["tools"] = json!(tools);
                }
                let mut open = None;
                if let (Some(max_tokens), Some(step_id)) = (run.max_answer_tokens, run.run_step_id)
                {
                    input["max_tokens"] = json!(max_tokens);
                    open = Box::pin(super::spend::reserve(
                        pool,
                        tenant,
                        (run.run_id, step_id),
                        &input,
                        max_tokens,
                    ))
                    .await?;
                }
                let call = Box::pin(invoke(
                    pool,
                    registry(),
                    tenant,
                    InvokeRequest {
                        credential_alias: None,
                        action: MODEL_ACTION.to_owned(),
                        input,
                        precondition: None,
                        idempotency_key: run
                            .idempotency_prefix
                            .map(|prefix| format!("{prefix}:turn{turn}")),
                        approval_id: None,
                        actor_id,
                        actor_kind: actor_kind.to_owned(),
                        role: Role::KataExecutor,
                        policy: Default::default(),
                        authority: Authority::Internal,
                        request_id: Some(format!("agent.run:{}:turn{turn}", run.run_id)),
                        trace_id: Some(format!("run:{}", run.run_id)),
                        depth: run.depth.saturating_add(1),
                        app_key: run.app_key.to_owned(),
                        usage: Some(UsageContext {
                            caller_kind: CallerKind::AgentRun,
                            run_id: Some(run.run_id),
                            run_step_id: run.run_step_id,
                            conversation_turn_id: None,
                            eval_run_id: None,
                            prompt_ref: prompt_ref.clone(),
                            // The compiled recipe's own version when the executor compiled one;
                            // the ref's pin otherwise. Both name the recipe, never the request.
                            prompt_version: prompt_version.clone().or_else(|| {
                                prompt_ref
                                    .as_deref()
                                    .and_then(|reference| reference.split_once('@'))
                                    .map(|(_, version)| version.to_owned())
                            }),
                            prompt_sha256: prompt_sha256.clone(),
                            call_role: Some("subject".to_owned()),
                            correlation_id: correlation_id.clone(),
                            benchmark_case_id,
                        }),
                    },
                ));
                let outcome = tokio::time::timeout(remaining, call)
                    .await
                    .map_err(|_| budget_spent(started, cap_ms))?;
                if let Some(open) = &open {
                    let answer = outcome.as_ref().map(|outcome| &outcome.body);
                    super::spend::settle(pool, tenant, open, answer).await?;
                }
                let outcome = outcome?;
                // A 5xx from the router must retry the tick, not fail the node: the caller maps
                // this status to `Deferred`.
                let reply = model_reply(&outcome.body)?;
                plan = agent.apply(Reply::Model(reply));
            }
            Plan::CallTool(call) => {
                let reply = if tool_permitted(&allowed, &call.name) {
                    let index = agent.tool_calls();
                    // A projected bound tool goes through the one broker action; an ordinary
                    // registry action keeps its own name. The map was resolved once, before the
                    // loop, so the step's tool surface cannot widen mid-run.
                    let broker = agent.broker_tool(&call.name).map(str::to_owned);
                    // A bound tool's arguments pass through the one schema-guided decode: a
                    // member the schema types as object/array and the model sent as a JSON string
                    // is decoded one layer before the broker validates it (#2585).
                    let mut arguments = match (&broker, agent.broker_schema(&call.name)) {
                        (Some(_), Some(schema)) => {
                            decode_stringified_arguments(schema, &call.arguments)
                        }
                        _ => call.arguments.clone(),
                    };
                    // The executor names the workspace, not the model.
                    if let (Some(id), Some(members)) = (run.workspace_id, arguments.as_object_mut())
                    {
                        members.insert("id".to_owned(), json!(id));
                    }
                    let (action, tool_input) = match broker {
                        Some(canonical) => (
                            crate::tools::TOOLS_CALL.to_owned(),
                            json!({
                                "run_id": run.run_id,
                                "step_id": run.run_step_id,
                                "tool": canonical,
                                "input": arguments,
                            }),
                        ),
                        None => (call.name.clone(), call.arguments.clone()),
                    };
                    let invocation = Box::pin(invoke(
                        pool,
                        registry(),
                        tenant,
                        InvokeRequest {
                            credential_alias: None,
                            action,
                            input: tool_input,
                            precondition: None,
                            idempotency_key: run
                                .idempotency_prefix
                                .map(|prefix| format!("{prefix}:tool{index}")),
                            approval_id: None,
                            actor_id,
                            actor_kind: actor_kind.to_owned(),
                            role: Role::KataExecutor,
                            policy: Default::default(),
                            authority: Authority::Internal,
                            request_id: Some(format!("agent.run:{}:tool{index}", run.run_id)),
                            trace_id: Some(format!("run:{}", run.run_id)),
                            depth: run.depth.saturating_add(1),
                            app_key: run.app_key.to_owned(),
                            // A tool the model names is still an invocation the run owns. If the
                            // tool is itself a model-capturing action (the surface can include
                            // one), the ledger must see it rather than lose a paid call.
                            usage: Some(UsageContext {
                                caller_kind: CallerKind::AgentRun,
                                run_id: Some(run.run_id),
                                run_step_id: run.run_step_id,
                                conversation_turn_id: None,
                                eval_run_id: None,
                                prompt_ref: None,
                                prompt_version: None,
                                prompt_sha256: None,
                                call_role: None,
                                correlation_id: correlation_id.clone(),
                                benchmark_case_id,
                            }),
                        },
                    ));
                    let outcome = match tokio::time::timeout(remaining, invocation).await {
                        Ok(result) => result,
                        Err(_) => return Err(budget_spent(started, cap_ms)),
                    };
                    match outcome {
                        Ok(outcome) => ToolReply {
                            id: call.id.clone(),
                            content: outcome.body.to_string(),
                            is_error: false,
                            invocation_id: outcome.invocation_id,
                        },
                        // A tool failure is the model's information, not the run's death: the
                        // contract keeps the loop alive and records the refusal. The broker's
                        // field errors travel with it: a model that cannot see which member
                        // failed can only guess, and a small model's repair turn needs the field
                        // (SPEC_V2 §17).
                        Err(error) => {
                            let mut content = json!({
                                "type": format!("/problems/{}", error.code),
                                "detail": error.detail,
                            });
                            if !error.errors.is_empty() {
                                content["errors"] =
                                    serde_json::to_value(&error.errors).unwrap_or_default();
                            }
                            ToolReply {
                                id: call.id.clone(),
                                content: content.to_string(),
                                is_error: true,
                                invocation_id: None,
                            }
                        }
                    }
                } else {
                    ToolReply {
                        id: call.id.clone(),
                        content: json!({
                            "type": "/problems/action-not-found",
                            "detail": format!(
                                "{} is not one of this executor's allowed actions",
                                call.name
                            ),
                        })
                        .to_string(),
                        is_error: true,
                        invocation_id: None,
                    }
                };
                plan = agent.apply(Reply::Tool(reply));
            }
            Plan::Finished(output) => {
                let mut out = AgentRunOut::from(output);
                if out.prompt_ref.is_none() {
                    out.prompt_ref = prompt_ref.clone();
                }
                out.prompt_version = prompt_version.clone();
                out.prompt_sha256 = prompt_sha256.clone();
                out.model_ref = Some(agent.model().to_owned());
                return Ok(out);
            }
            Plan::Failed(error) => return Err(typed(error)),
        }
    }
}

/// Resolve and drive one `agent.run` step — the one seam every caller of the loop shares.
///
/// S11's `procedure.step` and S13's `workflow.node` are both step executors (CONTRACT §17), so
/// neither may reach the action's handler: it refuses by construction (it holds the invocation
/// transaction and no pool). Resolving the run's `capability_agent` into the step input and
/// driving the loop is executor work, and it is identical for both — one implementation here, so
/// a procedure step naming `agent.run` behaves exactly as a workflow node does. S18's benchmark
/// producer is a third **caller**, not a fourth executor: it resolves the agent into an explicit
/// step input and drives this same loop, so the arm measures the product's loop rather than a
/// second implementation of it.
///
/// `idempotency_prefix` is the caller's attempt key (`run_step` position/attempt): every model
/// and tool call is keyed under it, so a retry replays stored responses instead of buying a
/// second round of effects.
#[allow(clippy::too_many_arguments)]
pub async fn run_step(
    pool: &PgPool,
    tenant: TenantId,
    run_id: Uuid,
    run_step_id: Option<Uuid>,
    capability_agent_id: Option<Uuid>,
    app_key: &str,
    idempotency_prefix: Option<&str>,
    depth: u32,
    input: &Value,
) -> Result<AgentRunOut, ActionError> {
    let (config, context_call_id) = resolve(
        pool,
        tenant,
        run_id,
        run_step_id,
        capability_agent_id,
        input,
        None,
    )
    .await?;
    let trace = RunTrace {
        run_id,
        run_step_id,
        depth,
        idempotency_prefix,
        app_key,
        context_call_id,
        workspace_id: None,
        max_answer_tokens: None,
    };
    drive(pool, tenant, &trace, config).await
}

/// Resolve and drive one run-level `internal_agent` step under its pinned release (S21 step 4).
///
/// It is [`run_step`] with the release in force: the release's `model_ref`, `prompt_recipe` and
/// caps win over the live row, and its grant bounds the tools the model is offered. The idempotency
/// prefix makes a reclaimed job replay its stored model/tool responses rather than buy them twice.
#[allow(clippy::too_many_arguments)]
pub async fn run_release_step(
    pool: &PgPool,
    tenant: TenantId,
    run_id: Uuid,
    run_step_id: Option<Uuid>,
    capability_agent_id: Option<Uuid>,
    app_key: &str,
    idempotency_prefix: Option<&str>,
    depth: u32,
    release: &ReleaseAnatomy,
    input: &Value,
) -> Result<AgentRunOut, ActionError> {
    let (config, context_call_id) = resolve(
        pool,
        tenant,
        run_id,
        run_step_id,
        capability_agent_id,
        input,
        Some(release),
    )
    .await?;
    let trace = RunTrace {
        run_id,
        run_step_id,
        depth,
        idempotency_prefix,
        app_key,
        context_call_id,
        workspace_id: None,
        max_answer_tokens: None,
    };
    drive(pool, tenant, &trace, config).await
}

/// Resolve and drive the step in which an agent writes a delivery's change.
///
/// It is [`run_release_step`] held to one coding workspace: the model is offered only
/// `workspace.tools`, whatever else the agent's row or the release allows, and each of those calls
/// goes to `workspace.id`. The id is not part of the schema the model sees.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn run_authoring_step(
    pool: &PgPool,
    tenant: TenantId,
    run_id: Uuid,
    run_step_id: Uuid,
    capability_agent_id: Uuid,
    app_key: &str,
    idempotency_prefix: &str,
    release: &ReleaseAnatomy,
    input: &Value,
    workspace: &PinnedWorkspace<'_>,
) -> Result<AgentRunOut, ActionError> {
    let mut release = release.clone();
    release
        .grants
        .retain(|grant| workspace.tools.contains(&grant.op.as_str()));
    let mut input = input.clone();
    input["context_budget"] = json!({
        "max_prompt_chars": workspace.first_prompt_chars,
        "max_tool_result_chars": DEFAULT_MAX_TOOL_RESULT_CHARS,
    });
    let (mut config, context_call_id) = resolve(
        pool,
        tenant,
        run_id,
        Some(run_step_id),
        Some(capability_agent_id),
        &input,
        Some(&release),
    )
    .await?;
    // That was the limit of the first prompt; the loop may use all there is.
    config.context_budget = None;
    if let Some(missing) = workspace
        .tools
        .iter()
        .find(|tool| !config.broker_tools.values().any(|bound| bound == **tool))
    {
        return Err(capability_not_ready(
            "allowed_actions",
            "tool_not_ready",
            format!("capability_agent {capability_agent_id} cannot reach {missing}"),
        ));
    }
    config.tools = Vec::with_capacity(config.broker_tools.len());
    for (wire, canonical) in &config.broker_tools {
        let Some(schema) = config.broker_schemas.get_mut(wire) else {
            continue;
        };
        hide_workspace_id(schema);
        config.tools.push(projected_tool(wire, canonical, schema));
    }
    let trace = RunTrace {
        run_id,
        run_step_id: Some(run_step_id),
        depth: 0,
        idempotency_prefix: Some(idempotency_prefix),
        app_key,
        context_call_id,
        workspace_id: Some(workspace.id),
        max_answer_tokens: Some(workspace.max_answer_tokens),
    };
    drive(pool, tenant, &trace, config).await
}

/// Drop the workspace id from a tool's schema: the executor supplies it.
fn hide_workspace_id(schema: &mut Value) {
    if let Some(properties) = schema.get_mut("properties").and_then(Value::as_object_mut) {
        properties.remove("id");
    }
    if let Some(required) = schema.get_mut("required").and_then(Value::as_array_mut) {
        required.retain(|name| name != "id");
    }
}

/// The OpenAI message shape the router accepts.
fn wire_message(message: &Message) -> Value {
    let mut wire =
        json!({"role": message.role, "content": message.content.clone().unwrap_or_default()});
    if !message.tool_calls.is_empty() {
        wire["tool_calls"] = Value::Array(
            message
                .tool_calls
                .iter()
                .map(|call| {
                    json!({
                        "id": call.id,
                        "type": "function",
                        "function": {
                            "name": call.name,
                            "arguments": call.arguments.to_string(),
                        }
                    })
                })
                .collect(),
        );
    }
    if let Some(id) = &message.tool_call_id {
        wire["tool_call_id"] = json!(id);
    }
    if let Some(name) = &message.name {
        wire["name"] = json!(name);
    }
    wire
}

/// Parse the router's answer into the loop's reply.
fn model_reply(body: &Value) -> Result<ModelReply, ActionError> {
    let doc = body.get("output").unwrap_or(body);
    // A `length` finish means the body was cut at the token cap. Its visible tail can parse as a
    // complete-looking reply (or as a tool call with partial arguments), so this is the only
    // point that can stop a truncated turn from executing as if it were whole. 422, not 5xx:
    // the workflow tick maps 5xx to `Deferred` and would re-buy the same capped call.
    if doc
        .pointer("/choices/0/finish_reason")
        .and_then(Value::as_str)
        == Some("length")
    {
        return Err(ActionError::new(
            422,
            "inference-truncated",
            format!(
                "{MODEL_ACTION}: the router's answer was truncated at its token cap \
                 (finish_reason \"length\"); refusing the partial reply"
            ),
        ));
    }
    let message = doc
        .pointer("/choices/0/message")
        .ok_or_else(|| bad_response("the router's answer has no choices[0].message"))?;
    let content = message
        .get("content")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let mut tool_calls = Vec::new();
    if let Some(calls) = message.get("tool_calls").and_then(Value::as_array) {
        for (index, call) in calls.iter().enumerate() {
            let name = call
                .pointer("/function/name")
                .and_then(Value::as_str)
                .filter(|name| !name.is_empty())
                .ok_or_else(|| {
                    ActionError::new(
                        422,
                        "inference-bad-tool-call",
                        format!(
                            "{MODEL_ACTION}: tool call {index} has no function.name; refusing a \
                             call that names nothing"
                        ),
                    )
                })?;
            let arguments = match call.pointer("/function/arguments") {
                Some(Value::String(raw)) if raw.trim().is_empty() => json!({}),
                Some(Value::String(raw)) => serde_json::from_str(raw).map_err(|error| {
                    ActionError::new(
                        422,
                        "inference-bad-tool-arguments",
                        format!(
                            "{MODEL_ACTION}: tool call {index} ({name}) has arguments that are \
                             not valid JSON ({error}); refusing to execute fabricated arguments"
                        ),
                    )
                })?,
                Some(Value::Null) => json!({}),
                Some(value) => value.clone(),
                None => json!({}),
            };
            let id = call
                .get("id")
                .and_then(Value::as_str)
                .map(str::to_owned)
                .unwrap_or_else(|| format!("call-{index}"));
            tool_calls.push(ToolCall {
                id,
                name: name.to_owned(),
                arguments,
            });
        }
    }
    Ok(ModelReply {
        content,
        tool_calls,
        usage: doc.get("usage").cloned(),
    })
}

fn bad_response(detail: &str) -> ActionError {
    ActionError::new(
        502,
        "inference-bad-response",
        format!("{MODEL_ACTION}: {detail}"),
    )
}

/// Turn a loop refusal into the action error the node records as its `error_class`.
fn typed(error: AgentError) -> ActionError {
    ActionError::new(422, error.code(), error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_router_answer_becomes_a_reply_with_parsed_arguments() {
        let body = json!({
            "output": {
                "choices": [{
                    "finish_reason": "tool_calls",
                    "message": {
                        "role": "assistant",
                        "content": null,
                        "tool_calls": [
                            {
                                "id": "call-1",
                                "type": "function",
                                "function": {"name": "cards.move", "arguments": "{\"card_id\":\"c1\"}"}
                            },
                            {
                                "id": "call-2",
                                "type": "function",
                                "function": {"name": "cards.label", "arguments": {"card_id": "c2"}}
                            }
                        ]
                    }
                }],
                "usage": {"total_tokens": 7}
            }
        });
        let reply = model_reply(&body).expect("a well-formed answer");
        assert_eq!(reply.tool_calls.len(), 2);
        assert_eq!(reply.tool_calls[0].name, "cards.move");
        assert_eq!(reply.tool_calls[0].arguments, json!({"card_id": "c1"}));
        assert_eq!(reply.tool_calls[1].name, "cards.label");
        assert_eq!(
            reply.tool_calls[1].arguments,
            json!({"card_id": "c2"}),
            "an arguments object passes through unchanged"
        );
        assert_eq!(reply.usage, Some(json!({"total_tokens": 7})));
        assert!(reply.content.is_none());
    }

    #[test]
    fn a_recursive_schema_example_terminates() {
        let schema = json!({
            "$defs": {"loop": {"anyOf": [{"$ref": "#/$defs/loop"}]}},
            "type": "object",
            "required": ["value"],
            "properties": {"value": {"$ref": "#/$defs/loop"}}
        });
        let example = call_example(&schema);
        assert_eq!(example, "{\"value\":\"<value>\"}");
    }

    #[test]
    fn a_referenced_object_example_keeps_its_nested_shape() {
        let schema = json!({
            "$defs": {
                "Source": {
                    "type": "object",
                    "required": ["kind", "url"],
                    "properties": {
                        "kind": {"const": "git"},
                        "url": {"type": "string"}
                    }
                }
            },
            "type": "object",
            "required": ["source"],
            "properties": {"source": {"$ref": "#/$defs/Source"}}
        });
        let example: Value =
            serde_json::from_str(&call_example(&schema)).expect("the example is valid JSON");
        assert_eq!(
            example,
            json!({"source": {"kind": "git", "url": "<string>"}}),
            "a $ref to an object expands its required members instead of emitting {{}}"
        );
    }

    #[test]
    fn an_any_of_object_example_uses_the_non_null_option() {
        let schema = json!({
            "type": "object",
            "required": ["input"],
            "properties": {
                "input": {
                    "anyOf": [
                        {"type": "null"},
                        {"type": "object", "required": ["source"],
                         "properties": {"source": {"type": "string"}}}
                    ]
                }
            }
        });
        let example: Value =
            serde_json::from_str(&call_example(&schema)).expect("the example is valid JSON");
        assert_eq!(
            example,
            json!({"input": {"source": "<string>"}}),
            "the nullable anyOf keeps the object option's shape"
        );
    }

    #[test]
    fn an_enum_member_example_uses_a_declared_value() {
        let schema = json!({
            "type": "object",
            "required": ["kind"],
            "properties": {"kind": {"type": "string", "enum": ["check", "test"]}}
        });
        let example: Value =
            serde_json::from_str(&call_example(&schema)).expect("the example is valid JSON");
        assert_eq!(example, json!({"kind": "check"}));
    }

    #[test]
    fn a_member_example_is_used_verbatim() {
        let schema = json!({
            "type": "object",
            "required": ["payload"],
            "properties": {
                "payload": {"type": "object", "examples": [{"nested": {"flag": true}}]}
            }
        });
        let example: Value =
            serde_json::from_str(&call_example(&schema)).expect("the example is valid JSON");
        assert_eq!(example, json!({"payload": {"nested": {"flag": true}}}));
    }

    #[test]
    fn model_facing_schema_resolves_refs_and_drops_definitions() {
        let schema = json!({
            "$schema": "https://json-schema.org/draft/2020-12/schema",
            "$defs": {
                "Source": {
                    "type": "object",
                    "description": "Where the code comes from.",
                    "required": ["url"],
                    "properties": {"url": {"type": "string"}}
                }
            },
            "type": "object",
            "required": ["source"],
            "properties": {
                "source": {"$ref": "#/$defs/Source"},
                "note": {"description": "Kept verbatim.", "type": "string"}
            }
        });
        let normalized = model_facing_schema(&schema);
        assert!(normalized.get("$defs").is_none(), "{normalized}");
        assert!(normalized.get("$schema").is_none(), "{normalized}");
        assert!(
            normalized.pointer("/properties/source/$ref").is_none(),
            "the $ref is resolved: {normalized}"
        );
        assert_eq!(
            normalized.pointer("/properties/source/description"),
            Some(&json!("Where the code comes from."))
        );
        assert_eq!(
            normalized.pointer("/properties/source/properties/url/type"),
            Some(&json!("string"))
        );
        assert_eq!(
            normalized.pointer("/properties/note/description"),
            Some(&json!("Kept verbatim."))
        );
    }

    #[test]
    fn model_facing_schema_unwraps_a_nullable_union() {
        let schema = json!({
            "type": "object",
            "properties": {
                "ref": {"anyOf": [{"type": "string"}, {"type": "null"}]}
            }
        });
        let normalized = model_facing_schema(&schema);
        assert_eq!(
            normalized.pointer("/properties/ref"),
            Some(&json!({"type": "string"}))
        );
    }

    #[test]
    fn model_facing_schema_keeps_a_real_union() {
        let schema = json!({
            "type": "object",
            "properties": {
                "kind": {"oneOf": [{"const": "check"}, {"const": "test"}]}
            }
        });
        let normalized = model_facing_schema(&schema);
        assert_eq!(
            normalized.pointer("/properties/kind/oneOf"),
            Some(&json!([{"const": "check"}, {"const": "test"}])),
            "both real alternatives survive: {normalized}"
        );
    }

    #[test]
    fn model_facing_schema_terminates_on_a_recursive_schema() {
        let schema = json!({
            "$defs": {"loop": {"type": "object", "properties": {"next": {"$ref": "#/$defs/loop"}}}},
            "type": "object",
            "properties": {"root": {"$ref": "#/$defs/loop"}}
        });
        let normalized = model_facing_schema(&schema);
        assert!(
            normalized.is_object(),
            "the recursive schema remains finite"
        );
    }

    #[test]
    fn model_facing_schema_keeps_a_deep_referenced_shape_and_unwraps_nullable_type() {
        let schema = json!({
            "$defs": {
                "A": {"$ref": "#/$defs/B"},
                "B": {"$ref": "#/$defs/C"},
                "C": {"$ref": "#/$defs/D"},
                "D": {"$ref": "#/$defs/E"},
                "E": {
                    "type": "object",
                    "required": ["leaf"],
                    "properties": {"leaf": {"type": ["string", "null"]}}
                }
            },
            "type": "object",
            "required": ["a"],
            "properties": {"a": {"$ref": "#/$defs/A"}}
        });
        let normalized = model_facing_schema(&schema);
        assert_eq!(
            normalized.pointer("/properties/a/properties/leaf/type"),
            Some(&json!("string")),
            "a deep $ref chain resolves and a nullable type array drops null: {normalized}"
        );
    }

    #[test]
    fn model_facing_schema_bounds_a_branching_recursive_schema() {
        let mut properties = serde_json::Map::new();
        for index in 0..40 {
            properties.insert(format!("p{index}"), json!({"$ref": "#/$defs/N"}));
        }
        let schema = json!({
            "$defs": {"N": {"type": "object", "properties": properties}},
            "type": "object",
            "required": ["root"],
            "properties": {"root": {"$ref": "#/$defs/N"}}
        });
        let normalized = model_facing_schema(&schema);
        let size = serde_json::to_string(&normalized)
            .expect("the normalized schema serializes")
            .len();
        assert!(
            size < 200_000,
            "a branching recursive schema stays bounded ({size} chars)"
        );
    }

    #[test]
    fn model_facing_schema_keeps_the_real_coding_job_nested_sources() {
        let spec = registry()
            .get("coding_jobs.create")
            .expect("the coding_jobs.create spec is registered");
        let normalized = model_facing_schema(&spec.input_schema());
        assert!(normalized.get("$defs").is_none(), "the $defs are inlined");
        assert!(
            !normalized.to_string().contains("\"$ref\""),
            "every $ref resolves: {normalized}"
        );
        let source_variants = normalized
            .pointer("/properties/input/properties/source/oneOf")
            .and_then(Value::as_array)
            .unwrap_or_else(|| panic!("input.source keeps its oneOf variants: {normalized}"));
        assert_eq!(
            source_variants.len(),
            4,
            "all four CodingSource kinds survive"
        );
        assert!(
            source_variants.iter().any(|variant| variant
                .pointer("/properties/files/items/properties/path")
                .is_some()),
            "the inline kind keeps CodingInlineFile.path: {source_variants:?}"
        );
        let named_variants = normalized
            .pointer("/properties/input/properties/sources/items/properties/source/oneOf")
            .and_then(Value::as_array)
            .unwrap_or_else(|| panic!("sources[].source keeps its oneOf variants: {normalized}"));
        assert_eq!(
            named_variants.len(),
            4,
            "the deep sources[].source reference also survives"
        );
    }

    #[test]
    fn model_facing_schema_and_example_bound_long_reference_chains() {
        let mut defs = serde_json::Map::new();
        for index in 0..300 {
            defs.insert(
                format!("D{index}"),
                json!({"$ref": format!("#/$defs/D{}", index + 1)}),
            );
        }
        defs.insert("D300".to_owned(), json!({"type": "string"}));
        let schema = json!({
            "$defs": defs,
            "type": "object",
            "required": ["a"],
            "properties": {"a": {"$ref": "#/$defs/D0"}}
        });
        let normalized = model_facing_schema(&schema);
        let normalized_size = serde_json::to_string(&normalized)
            .expect("the normalized schema serializes")
            .len();
        assert!(
            normalized_size < 10_000,
            "a long reference chain stays bounded ({normalized_size} chars)"
        );
        let example_size = call_example(&schema).len();
        assert!(
            example_size < 10_000,
            "a long reference chain example stays bounded ({example_size} chars)"
        );
    }

    #[test]
    fn a_deep_reference_example_resolves_before_the_depth_cap() {
        let schema = json!({
            "$defs": {
                "A": {"$ref": "#/$defs/B"},
                "B": {"$ref": "#/$defs/C"},
                "C": {"$ref": "#/$defs/D"},
                "D": {"$ref": "#/$defs/E"},
                "E": {
                    "type": "object",
                    "required": ["leaf"],
                    "properties": {"leaf": {"type": "string"}}
                }
            },
            "type": "object",
            "required": ["a"],
            "properties": {"a": {"$ref": "#/$defs/A"}}
        });
        let example: Value =
            serde_json::from_str(&call_example(&schema)).expect("the example is valid JSON");
        assert_eq!(
            example,
            json!({"a": {"leaf": "<string>"}}),
            "reference hops do not consume the object-depth cap"
        );
    }

    #[test]
    fn a_projected_tool_states_the_contract_and_carries_a_nested_example() {
        let schema = json!({
            "type": "object",
            "examples": [{
                "input": {"source": {"kind": "git", "url": "https://github.com/owner/repo"}}
            }],
            "required": ["input"],
            "properties": {
                "input": {
                    "type": "object",
                    "required": ["source"],
                    "properties": {
                        "source": {
                            "type": "object",
                            "required": ["kind", "url"],
                            "properties": {
                                "kind": {"const": "git"},
                                "url": {"type": "string"}
                            }
                        }
                    }
                }
            }
        });
        let tool = projected_tool("coding_jobs_create", "coding.jobs.create", &schema);
        let function = &tool["function"];
        assert_eq!(function["name"], json!("coding_jobs_create"));
        let description = function["description"]
            .as_str()
            .expect("a tool description");
        assert!(
            description.starts_with("coding.jobs.create."),
            "{description}"
        );
        assert!(
            description.contains("Preserve every nested object"),
            "{description}"
        );
        assert!(
            description.contains("do not send it as a JSON string"),
            "{description}"
        );
        assert!(
            description.contains("{\"input\":{\"source\":{\"kind\":\"git\""),
            "the explicit example is rendered with its nesting: {description}"
        );
        assert!(
            function["parameters"].get("examples").is_some(),
            "the model schema keeps the explicit example"
        );
    }

    #[test]
    fn a_truncated_router_answer_is_refused_not_executed() {
        let body = json!({
            "output": {"choices": [{
                "finish_reason": "length",
                "message": {
                    "role": "assistant",
                    "content": "the partial answer",
                    "tool_calls": [{
                        "id": "call-1",
                        "type": "function",
                        "function": {"name": "cards.move", "arguments": "{}"}
                    }]
                }
            }]}
        });
        let error = model_reply(&body).expect_err("a truncated answer must not become a reply");
        assert_eq!(error.code, "inference-truncated");
        assert_eq!(
            error.status, 422,
            "non-retryable: a 5xx would re-buy the capped call"
        );
    }

    #[test]
    fn invalid_tool_argument_json_is_refused_not_replaced_with_an_empty_object() {
        let body = json!({
            "output": {"choices": [{
                "finish_reason": "tool_calls",
                "message": {"tool_calls": [{
                    "id": "call-1",
                    "type": "function",
                    "function": {"name": "cards.move", "arguments": "{\"card_id\":"}
                }]}
            }]}
        });
        let error = model_reply(&body).expect_err("a partial argument payload must not execute");
        assert_eq!(error.code, "inference-bad-tool-arguments");
        assert_eq!(error.status, 422);
    }

    #[test]
    fn a_tool_call_with_no_name_is_a_typed_refusal_not_a_retried_5xx() {
        let body = json!({
            "output": {"choices": [{
                "finish_reason": "tool_calls",
                "message": {"tool_calls": [{
                    "id": "call-1",
                    "type": "function",
                    "function": {"arguments": "{}"}
                }]}
            }]}
        });
        let error = model_reply(&body).expect_err("a nameless call must not execute");
        assert_eq!(error.code, "inference-bad-tool-call");
        assert_eq!(
            error.status, 422,
            "non-retryable: a 5xx would re-buy the call"
        );
    }

    #[test]
    fn empty_tool_arguments_become_an_empty_object() {
        let body = json!({
            "output": {"choices": [{
                "finish_reason": "tool_calls",
                "message": {"tool_calls": [{
                    "id": "call-1",
                    "type": "function",
                    "function": {"name": "cards.list", "arguments": "   "}
                }]}
            }]}
        });
        let reply = model_reply(&body).expect("whitespace arguments mean none");
        assert_eq!(reply.tool_calls[0].arguments, json!({}));
    }

    #[test]
    fn an_answer_without_a_message_is_a_typed_refusal_not_an_empty_turn() {
        let error = model_reply(&json!({"output": {"choices": []}})).expect_err("refused");
        assert_eq!(error.code, "inference-bad-response");
    }

    #[test]
    fn the_wire_message_serialises_tool_calls_and_results() {
        let call = ToolCall {
            id: "call-1".to_owned(),
            name: "cards.move".to_owned(),
            arguments: json!({"card_id": "c1"}),
        };
        let assistant = Message {
            role: "assistant".to_owned(),
            content: None,
            tool_calls: vec![call.clone()],
            tool_call_id: None,
            name: None,
        };
        let wire = wire_message(&assistant);
        assert_eq!(wire["tool_calls"][0]["function"]["name"], "cards.move");
        assert_eq!(
            wire["tool_calls"][0]["function"]["arguments"],
            "{\"card_id\":\"c1\"}"
        );
        let result = Message::tool_result(&call, "{\"ok\":true}");
        let wire = wire_message(&result);
        assert_eq!(wire["role"], "tool");
        assert_eq!(wire["tool_call_id"], "call-1");
    }

    #[test]
    fn the_explicit_step_input_is_the_loop_config() {
        let input: AgentRunIn = serde_json::from_value(json!({
            "model": "m",
            "messages": [{"role": "system", "content": "s"}],
            "tools": [],
            "max_turns": 2
        }))
        .expect("parses");
        let config = input.into_config();
        assert_eq!(config.model, "m");
        assert_eq!(config.max_turns, Some(2));
        assert_eq!(config.caps().expect("valid").turns, 2);
    }

    #[test]
    fn the_explicit_agent_prompt_ref_must_be_a_pin() {
        assert!(valid_prompt_ref("agent@1"));
        assert!(valid_prompt_ref("copilot_system@12"));
        assert!(!valid_prompt_ref("agent"));
        assert!(!valid_prompt_ref("agent@0"));
        assert!(!valid_prompt_ref("agent@01"));
        assert!(!valid_prompt_ref("Agent@1"));
        assert!(!valid_prompt_ref("agent@1@2"));
        assert!(!valid_prompt_ref("_agent@1"));
        assert!(!valid_prompt_ref("process:review"));
    }
}
