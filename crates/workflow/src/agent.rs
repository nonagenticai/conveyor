#![forbid(unsafe_code)]
//! The model-driven executor (S13 step 8): `agent.run`, one bounded tool loop.
//!
//! The split is the same as [`crate::scheduler`]'s, for the same reason: this crate has no I/O and
//! no clock. [`Agent::start`] validates the step input and says what the caller must do — call the
//! model, call a tool — and [`Agent::apply`] takes the reply and says what comes next. The caller
//! (S13's `workflow.node`, S11's `procedure.step`) performs the effects and reports them.
//!
//! Everything the loop needs arrives in the step input (CONTRACT §17 / SPEC D22): `agent.run` never
//! queries a `capability_agent` row. The caps are the contract's 8/32 turns, 20/50 tool calls and
//! 1200 s; a caller may lower one, never raise it above the ceiling, and hitting one fails **typed**
//! (`agent.turn_limit`, `agent.tool_limit`, `agent.timeout`) — never a silent stop (S13 §8 trap 5).

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

/// Turns a step input gets when it names none (CONTRACT §17).
pub const DEFAULT_TURNS: u8 = 8;
/// The turn ceiling; a step input or a `capability_agent` row may not exceed it.
pub const MAX_TURNS: u8 = 32;
/// Tool calls a step input gets when it names none.
pub const DEFAULT_TOOL_CALLS: u8 = 20;
/// The tool-call ceiling.
pub const MAX_TOOL_CALLS: u8 = 50;
/// The wall-clock ceiling for one loop, in milliseconds.
///
/// Strictly above the `inference.chat` action bound (1,200,000 ms) by a documented 60 s margin
/// (conveyor#3769 P6): the loop must have wall clock left after a full-length model call to
/// record its outcome instead of expiring at the same instant as the call it grants.
pub const MAX_TIMEOUT_MS: i64 = 1_260_000;

// Compile-time ordering guard (conveyor#3769 P6): a later edit cannot silently invert the
// loop bound below the model call it grants.
const _: () = assert!(
    MAX_TIMEOUT_MS > 1_200_000,
    "agent MAX_TIMEOUT_MS must strictly exceed inference.chat 1,200,000 ms"
);
/// The wall clock a step input gets when it names none — the pre-2026-11-29 ceiling, kept as the
/// default so raising the bound does not silently lengthen every run that names none.
pub const DEFAULT_TIMEOUT_MS: i64 = 300_000;
/// Agent→agent depth: an `agent.run` inside an `agent.run` is refused (S13 §9.5).
pub const MAX_DEPTH: u8 = 0;
/// The prompt size (serialized char count of messages plus tools) a step input gets when it names
/// no [`ContextBudget`].
pub const DEFAULT_MAX_PROMPT_CHARS: usize = 60_000;
/// The prompt-size ceiling; a [`ContextBudget`] may not exceed it.
pub const MAX_PROMPT_CHARS: usize = 200_000;
/// The tool-result size a step input gets when it names no [`ContextBudget`].
pub const DEFAULT_MAX_TOOL_RESULT_CHARS: usize = 8_000;
/// The tool-result ceiling; a [`ContextBudget`] may not exceed it.
pub const MAX_TOOL_RESULT_CHARS: usize = 40_000;

/// The deterministic context budget a loop runs under: how large the prompt sent to the model may
/// be, and how large one tool result fed back into the conversation may be.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ContextBudget {
    /// Maximum serialized char count of the messages plus tool schemas on a model call.
    #[serde(default = "default_max_prompt_chars")]
    pub max_prompt_chars: usize,
    /// Maximum char count of one tool result kept in the conversation.
    #[serde(default = "default_max_tool_result_chars")]
    pub max_tool_result_chars: usize,
}

impl Default for ContextBudget {
    fn default() -> Self {
        Self {
            max_prompt_chars: DEFAULT_MAX_PROMPT_CHARS,
            max_tool_result_chars: DEFAULT_MAX_TOOL_RESULT_CHARS,
        }
    }
}

fn default_max_prompt_chars() -> usize {
    DEFAULT_MAX_PROMPT_CHARS
}

fn default_max_tool_result_chars() -> usize {
    DEFAULT_MAX_TOOL_RESULT_CHARS
}

/// The deterministic size of one model-call prompt: the serialized JSON character count of every
/// wire-shaped message plus every tool schema. Character counts, never bytes, so a multibyte body
/// does not blow a budget by encoding width.
pub fn prompt_chars(messages: &[Message], tools: &[Value]) -> usize {
    let messages_chars = messages
        .iter()
        .map(|message| serialized_chars(&wire_message(message)))
        .fold(0usize, usize::saturating_add);
    let tools_chars = tools
        .iter()
        .map(serialized_chars)
        .fold(0usize, usize::saturating_add);
    messages_chars.saturating_add(tools_chars)
}

/// The OpenAI message shape the router accepts — the same wire form the executor sends: content
/// is always present (empty when absent), tool calls are wrapped as functions with their
/// arguments serialized to a JSON string, and tool_call_id/name are included when present.
fn wire_message(message: &Message) -> Value {
    let mut wire = serde_json::json!({
        "role": message.role.clone(),
        "content": message.content.clone().unwrap_or_default(),
    });
    if !message.tool_calls.is_empty() {
        wire["tool_calls"] = Value::Array(
            message
                .tool_calls
                .iter()
                .map(|call| {
                    serde_json::json!({
                        "id": call.id.clone(),
                        "type": "function",
                        "function": {
                            "name": call.name.clone(),
                            "arguments": call.arguments.to_string(),
                        }
                    })
                })
                .collect(),
        );
    }
    if let Some(id) = &message.tool_call_id {
        wire["tool_call_id"] = serde_json::json!(id);
    }
    if let Some(name) = &message.name {
        wire["name"] = serde_json::json!(name);
    }
    wire
}

fn serialized_chars<T: Serialize + ?Sized>(value: &T) -> usize {
    match serde_json::to_string(value) {
        Ok(serialized) => serialized.chars().count(),
        Err(_) => 0,
    }
}

/// One chat message in the normalised shape the loop records and replays.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Message {
    /// `system`, `user`, `assistant` or `tool`.
    pub role: String,
    /// The text, when there is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    /// The tool calls an assistant message asked for.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tool_calls: Vec<ToolCall>,
    /// The call a `tool` message answers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
    /// The tool's name, on a `tool` message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl Message {
    /// A message with text only.
    pub fn text(role: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            role: role.into(),
            content: Some(content.into()),
            tool_calls: Vec::new(),
            tool_call_id: None,
            name: None,
        }
    }

    /// The result of one tool call, fed back to the model.
    pub fn tool_result(call: &ToolCall, content: impl Into<String>) -> Self {
        Self {
            role: "tool".to_owned(),
            content: Some(content.into()),
            tool_calls: Vec::new(),
            tool_call_id: Some(call.id.clone()),
            name: Some(call.name.clone()),
        }
    }
}

/// One tool call the model asked for, normalised.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ToolCall {
    /// The model's call id; the `tool` message answers it.
    pub id: String,
    /// The registry action to invoke.
    pub name: String,
    /// The arguments, already parsed (the router sends a JSON string).
    #[serde(default)]
    pub arguments: Value,
}

/// The validated caps one loop runs under.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Caps {
    /// Model calls allowed.
    pub turns: u8,
    /// Tool calls allowed, counted across every turn.
    pub tool_calls: u8,
    /// Wall clock for the whole loop.
    pub timeout_ms: i64,
    /// Agent→agent depth; anything above [`MAX_DEPTH`] is refused.
    pub depth: u8,
    /// Resolved maximum serialized char count of a model-call prompt.
    pub prompt_budget_chars: usize,
    /// Resolved maximum char count of one tool result kept in the conversation.
    pub tool_result_chars: usize,
}

impl Default for Caps {
    fn default() -> Self {
        Self {
            turns: DEFAULT_TURNS,
            tool_calls: DEFAULT_TOOL_CALLS,
            timeout_ms: DEFAULT_TIMEOUT_MS,
            depth: MAX_DEPTH,
            prompt_budget_chars: DEFAULT_MAX_PROMPT_CHARS,
            tool_result_chars: DEFAULT_MAX_TOOL_RESULT_CHARS,
        }
    }
}

/// The `agent.run` step input (CONTRACT §17): resolved by the step executor, never by the loop.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentConfig {
    /// The model ref the router is asked for.
    pub model: String,
    /// The conversation, including the one system message the executor rendered from `prompt_ref`.
    pub messages: Vec<Message>,
    /// The tool schemas the model may name, built from the row's `allowed_actions`.
    #[serde(default)]
    pub tools: Vec<Value>,
    /// The model-facing wire name → canonical `<toolkit>.<tool.key>` map for the run's bound
    /// tools (SPEC_V2 §4.5). Empty when the agent may not call `tools.call` or the run grants no
    /// toolkit. The map is resolved once by the executor and travels with the loop; a model call
    /// to a key here is dispatched to `tools.call`, never to a registry action of that name.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub broker_tools: BTreeMap<String, String>,
    /// The input schema of each bound tool, keyed by the same wire name — what the agent layer
    /// decodes a stringified nested argument against (`decode_stringified_arguments`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub broker_schemas: BTreeMap<String, Value>,
    /// Turns allowed; absent takes [`DEFAULT_TURNS`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_turns: Option<u8>,
    /// Tool calls allowed; absent takes [`DEFAULT_TOOL_CALLS`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_tool_calls: Option<u8>,
    /// Wall clock; absent takes [`DEFAULT_TIMEOUT_MS`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<i64>,
    /// The `capability_agent` row the executor resolved this from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capability_agent_id: Option<Uuid>,
    /// `<name>@<version>`, carried so the invocation hash and the trace pin what ran.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt_ref: Option<String>,
    /// The compiled recipe's version (S16 W7), filled by the executor that compiled it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt_version: Option<String>,
    /// SHA-256 of the compiled system text (S16 W7). Never the full-request hash.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt_sha256: Option<String>,
    /// The run the loop executes inside (the caller's join key).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_id: Option<Uuid>,
    /// The `run_step` the loop executes for, when the caller knows it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_step_id: Option<Uuid>,
    /// The trusted benchmark case this loop works inside (#1735 P3). The executor sets it from
    /// the producer's request field; it rides every tool invocation's usage context. It is never
    /// read from a model-supplied tool input — those schemas are closed and carry no case field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub benchmark_case_id: Option<Uuid>,
    /// Agent→agent depth; absent is 0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub depth: Option<u8>,
    /// The deterministic context budget; absent takes the defaults.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_budget: Option<ContextBudget>,
}

impl AgentConfig {
    /// The caps this input asks for, or the first one that is out of range.
    pub fn caps(&self) -> Result<Caps, AgentError> {
        let turns = self.max_turns.unwrap_or(DEFAULT_TURNS);
        if turns == 0 || turns > MAX_TURNS {
            return Err(AgentError::CapInvalid {
                field: "max_turns",
                value: i64::from(turns),
                cap: i64::from(MAX_TURNS),
            });
        }
        let tool_calls = self.max_tool_calls.unwrap_or(DEFAULT_TOOL_CALLS);
        if tool_calls == 0 || tool_calls > MAX_TOOL_CALLS {
            return Err(AgentError::CapInvalid {
                field: "max_tool_calls",
                value: i64::from(tool_calls),
                cap: i64::from(MAX_TOOL_CALLS),
            });
        }
        let timeout_ms = self.timeout_ms.unwrap_or(DEFAULT_TIMEOUT_MS);
        if timeout_ms <= 0 || timeout_ms > MAX_TIMEOUT_MS {
            return Err(AgentError::CapInvalid {
                field: "timeout_ms",
                value: timeout_ms,
                cap: MAX_TIMEOUT_MS,
            });
        }
        let depth = self.depth.unwrap_or(MAX_DEPTH);
        if depth > MAX_DEPTH {
            return Err(AgentError::Depth { depth });
        }
        if self.model.trim().is_empty() {
            return Err(AgentError::CapInvalid {
                field: "model",
                value: 0,
                cap: 0,
            });
        }
        let budget = self.context_budget.unwrap_or_default();
        if budget.max_prompt_chars == 0 || budget.max_prompt_chars > MAX_PROMPT_CHARS {
            return Err(AgentError::CapInvalid {
                field: "context_budget.max_prompt_chars",
                value: i64::try_from(budget.max_prompt_chars).unwrap_or(i64::MAX),
                cap: i64::try_from(MAX_PROMPT_CHARS).unwrap_or(i64::MAX),
            });
        }
        if budget.max_tool_result_chars == 0 || budget.max_tool_result_chars > MAX_TOOL_RESULT_CHARS
        {
            return Err(AgentError::CapInvalid {
                field: "context_budget.max_tool_result_chars",
                value: i64::try_from(budget.max_tool_result_chars).unwrap_or(i64::MAX),
                cap: i64::try_from(MAX_TOOL_RESULT_CHARS).unwrap_or(i64::MAX),
            });
        }
        if budget.max_tool_result_chars > budget.max_prompt_chars {
            return Err(AgentError::CapInvalid {
                field: "context_budget.max_tool_result_chars_vs_max_prompt_chars",
                value: i64::try_from(budget.max_tool_result_chars).unwrap_or(i64::MAX),
                cap: i64::try_from(budget.max_prompt_chars).unwrap_or(i64::MAX),
            });
        }
        Ok(Caps {
            turns,
            tool_calls,
            timeout_ms,
            depth,
            prompt_budget_chars: budget.max_prompt_chars,
            tool_result_chars: budget.max_tool_result_chars,
        })
    }
}

/// Why a loop stopped, one code per failure the contract names.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum AgentError {
    /// A cap in the step input is out of range; the input is refused, never clamped.
    #[error("{field} = {value} is outside 1..={cap}")]
    CapInvalid {
        /// The input field.
        field: &'static str,
        /// What it asked for.
        value: i64,
        /// The ceiling.
        cap: i64,
    },
    /// The loop used every turn it was allowed and the model still asked for a tool.
    #[error("the agent used its {turns} of {cap} turns")]
    TurnLimit {
        /// Turns used.
        turns: u8,
        /// Turns allowed.
        cap: u8,
    },
    /// The loop asked for more tool calls than it was allowed.
    #[error("the agent asked for {requested} tool calls with {cap} allowed")]
    ToolLimit {
        /// Calls requested in total.
        requested: u32,
        /// Calls allowed.
        cap: u8,
    },
    /// The loop ran longer than its wall clock.
    #[error("the agent ran {elapsed_ms} ms; its cap is {cap} ms")]
    Timeout {
        /// Measured wall time.
        elapsed_ms: i64,
        /// The cap.
        cap: i64,
    },
    /// An `agent.run` inside an `agent.run`.
    #[error("agent.run cannot call agent.run (depth {depth})")]
    Depth {
        /// The depth the input asked for.
        depth: u8,
    },
    /// The smallest prompt the loop must send (protected prefix plus tools) exceeds its budget.
    #[error("the agent prompt needs {needed} chars; its context budget is {budget} chars")]
    ContextBudget {
        /// The minimum prompt size the loop cannot drop below.
        needed: usize,
        /// The resolved prompt budget.
        budget: usize,
    },
}

impl AgentError {
    /// The typed code the error class and the audit row record.
    pub fn code(&self) -> &'static str {
        match self {
            Self::CapInvalid { .. } => "agent.cap_invalid",
            Self::TurnLimit { .. } => "agent.turn_limit",
            Self::ToolLimit { .. } => "agent.tool_limit",
            Self::Timeout { .. } => "agent.timeout",
            Self::Depth { .. } => "agent.depth",
            Self::ContextBudget { .. } => "agent.context_budget",
        }
    }
}

/// What one model reply said.
#[derive(Clone, Debug, PartialEq)]
pub struct ModelReply {
    /// The assistant text, when there is one.
    pub content: Option<String>,
    /// The calls it asked for; empty means the answer is final.
    pub tool_calls: Vec<ToolCall>,
    /// The router's `usage` object, carried to the ledger by the engine.
    pub usage: Option<Value>,
}

impl ModelReply {
    /// A final answer with no tool calls.
    pub fn text(content: impl Into<String>) -> Self {
        Self {
            content: Some(content.into()),
            tool_calls: Vec::new(),
            usage: None,
        }
    }

    /// A reply that asks for tools.
    pub fn calls(tool_calls: Vec<ToolCall>) -> Self {
        Self {
            content: None,
            tool_calls,
            usage: None,
        }
    }
}

/// What one tool invocation reported.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolReply {
    /// The call this answers; a mismatch is ignored rather than recorded against the wrong tool.
    pub id: String,
    /// The text fed back to the model (a JSON body, an error message).
    pub content: String,
    /// Whether the invocation failed or was refused.
    pub is_error: bool,
    /// The `action_invocation` the engine wrote, when it has one.
    pub invocation_id: Option<Uuid>,
}

/// What the caller reports to [`Agent::apply`].
#[derive(Clone, Debug, PartialEq)]
pub enum Reply {
    /// The model answered.
    Model(ModelReply),
    /// A tool ran (or was refused).
    Tool(ToolReply),
    /// The caller's wall clock, checked against the cap.
    Elapsed {
        /// Milliseconds since the loop started.
        elapsed_ms: i64,
    },
}

/// One recorded tool call in the loop's output.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ToolCallRecord {
    /// The model's call id.
    pub id: String,
    /// The action invoked.
    pub name: String,
    /// Whether it failed or was refused.
    pub is_error: bool,
    /// The `action_invocation` the engine wrote.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invocation_id: Option<Uuid>,
}

/// What a finished loop produced.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentOutput {
    /// The model's final text.
    pub output: String,
    /// Turns used.
    pub turns: u8,
    /// Every tool call, in order.
    pub tool_calls: Vec<ToolCallRecord>,
    /// The last reply's `usage`, when the router sent one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage: Option<Value>,
    /// The `capability_agent` the executor resolved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capability_agent_id: Option<Uuid>,
    /// `<name>@<version>` the executor rendered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt_ref: Option<String>,
    /// Old exchanges dropped to keep every model-call prompt within the configured budget.
    #[serde(default)]
    pub context_trimmed: u32,
    /// Tool results truncated to the configured per-result cap.
    #[serde(default)]
    pub tool_results_truncated: u32,
}

/// What the caller must do next.
#[derive(Clone, Debug, PartialEq)]
pub enum Plan {
    /// Call the model with these arguments; then [`Agent::apply`] a [`Reply::Model`].
    CallModel {
        /// The model ref.
        model: String,
        /// The conversation so far.
        messages: Vec<Message>,
        /// The tool schemas.
        tools: Vec<Value>,
    },
    /// Invoke this action; then [`Agent::apply`] a [`Reply::Tool`].
    CallTool(ToolCall),
    /// The loop answered.
    Finished(AgentOutput),
    /// The loop hit a cap or a refusal; the node records `error_class = code`.
    Failed(AgentError),
}

#[derive(Clone, Debug, PartialEq)]
enum Phase {
    Model,
    Tool,
    Done(AgentOutput),
    Failed(AgentError),
}

/// One bounded tool loop. Start it, then drive it with the replies.
#[derive(Clone, Debug)]
pub struct Agent {
    caps: Caps,
    model: String,
    tools: Vec<Value>,
    broker_tools: BTreeMap<String, String>,
    broker_schemas: BTreeMap<String, Value>,
    messages: Vec<Message>,
    prompt_ref: Option<String>,
    prompt_version: Option<String>,
    prompt_sha256: Option<String>,
    capability_agent_id: Option<Uuid>,
    turns: u8,
    tool_calls: u32,
    records: Vec<ToolCallRecord>,
    pending: VecDeque<ToolCall>,
    usage: Option<Value>,
    context_trimmed: u32,
    tool_results_truncated: u32,
    phase: Phase,
}

impl Agent {
    /// Validate the step input and say what the caller must do first.
    pub fn start(config: AgentConfig) -> Result<(Self, Plan), AgentError> {
        let caps = config.caps()?;
        let mut agent = Self {
            caps,
            model: config.model,
            tools: config.tools,
            broker_tools: config.broker_tools,
            broker_schemas: config.broker_schemas,
            messages: config.messages,
            prompt_ref: config.prompt_ref,
            prompt_version: config.prompt_version,
            prompt_sha256: config.prompt_sha256,
            capability_agent_id: config.capability_agent_id,
            turns: 0,
            tool_calls: 0,
            records: Vec::new(),
            pending: VecDeque::new(),
            usage: None,
            context_trimmed: 0,
            tool_results_truncated: 0,
            phase: Phase::Model,
        };
        let plan = agent.next();
        Ok((agent, plan))
    }

    /// The caps this loop runs under.
    pub fn caps(&self) -> Caps {
        self.caps
    }

    /// Turns used so far.
    pub fn turns(&self) -> u8 {
        self.turns
    }

    /// Tool calls executed so far.
    pub fn tool_calls(&self) -> u32 {
        self.tool_calls
    }

    /// The tool names the model may name: `function.name`, or a bare `name` for a schema without
    /// the `type: function` wrapper.
    pub fn tool_names(&self) -> Vec<&str> {
        self.tools
            .iter()
            .filter_map(|tool| {
                tool.pointer("/function/name")
                    .and_then(Value::as_str)
                    .or_else(|| tool.get("name").and_then(Value::as_str))
            })
            .collect()
    }

    /// The canonical `<toolkit>.<tool.key>` a bound wire name dispatches to, when the executor
    /// resolved one. `None` means the name is an ordinary registry action.
    pub fn broker_tool(&self, name: &str) -> Option<&str> {
        self.broker_tools.get(name).map(String::as_str)
    }

    /// The pinned input schema of a bound wire name, when the executor projected one.
    pub fn broker_schema(&self, name: &str) -> Option<&Value> {
        self.broker_schemas.get(name)
    }

    /// The `prompt_ref` the executor resolved.
    pub fn prompt_ref(&self) -> Option<&str> {
        self.prompt_ref.as_deref()
    }

    /// The compiled prompt's version, when the executor compiled one.
    pub fn prompt_version(&self) -> Option<&str> {
        self.prompt_version.as_deref()
    }

    /// SHA-256 of the compiled system text, when the executor compiled one.
    pub fn prompt_sha256(&self) -> Option<&str> {
        self.prompt_sha256.as_deref()
    }

    /// The model ref the router is asked for on every call — the other half of the step's
    /// provenance pin (§B08.7), recorded so a run alone says which model produced an output.
    pub fn model(&self) -> &str {
        &self.model
    }

    /// The `capability_agent` the executor resolved.
    pub fn capability_agent_id(&self) -> Option<Uuid> {
        self.capability_agent_id
    }

    /// Report the reply to the pending plan and say what comes next.
    pub fn apply(&mut self, reply: Reply) -> Plan {
        if matches!(&self.phase, Phase::Done(_) | Phase::Failed(_)) {
            return self.next();
        }
        match reply {
            Reply::Elapsed { elapsed_ms } => {
                if elapsed_ms > self.caps.timeout_ms {
                    self.phase = Phase::Failed(AgentError::Timeout {
                        elapsed_ms,
                        cap: self.caps.timeout_ms,
                    });
                }
            }
            Reply::Model(reply) => {
                if !matches!(&self.phase, Phase::Model) {
                    return self.next();
                }
                self.turns = self.turns.saturating_add(1);
                self.messages.push(Message {
                    role: "assistant".to_owned(),
                    content: reply.content.clone(),
                    tool_calls: reply.tool_calls.clone(),
                    tool_call_id: None,
                    name: None,
                });
                if let Some(usage) = reply.usage {
                    self.usage = Some(usage);
                }
                if reply.tool_calls.is_empty() {
                    self.phase = Phase::Done(AgentOutput {
                        output: reply.content.unwrap_or_default(),
                        turns: self.turns,
                        tool_calls: std::mem::take(&mut self.records),
                        usage: self.usage.clone(),
                        capability_agent_id: self.capability_agent_id,
                        prompt_ref: self.prompt_ref.clone(),
                        context_trimmed: self.context_trimmed,
                        tool_results_truncated: self.tool_results_truncated,
                    });
                } else if self.turns >= self.caps.turns {
                    // There is no model call left to answer the tools, so running them would be
                    // effects spent on a loop that cannot finish: fail before executing any.
                    self.phase = Phase::Failed(AgentError::TurnLimit {
                        turns: self.turns,
                        cap: self.caps.turns,
                    });
                } else {
                    let requested = self.tool_calls + reply.tool_calls.len() as u32;
                    if requested > u32::from(self.caps.tool_calls) {
                        self.phase = Phase::Failed(AgentError::ToolLimit {
                            requested,
                            cap: self.caps.tool_calls,
                        });
                    } else {
                        self.pending = reply.tool_calls.into();
                        self.phase = Phase::Tool;
                    }
                }
            }
            Reply::Tool(reply) => {
                if !matches!(&self.phase, Phase::Tool) {
                    return self.next();
                }
                if self.pending.front().map(|call| call.id.as_str()) != Some(reply.id.as_str()) {
                    // Not the call we are waiting for; a misrouted reply must not be recorded
                    // against another tool.
                    return self.next();
                }
                let Some(call) = self.pending.pop_front() else {
                    return self.next();
                };
                self.tool_calls = self.tool_calls.saturating_add(1);
                self.records.push(ToolCallRecord {
                    id: call.id.clone(),
                    name: call.name.clone(),
                    is_error: reply.is_error,
                    invocation_id: reply.invocation_id,
                });
                let (content, truncated) = truncate_tool_result(
                    &reply.content,
                    self.caps.tool_result_chars,
                    reply.invocation_id,
                );
                if truncated {
                    self.tool_results_truncated = self.tool_results_truncated.saturating_add(1);
                }
                self.messages.push(Message::tool_result(&call, content));
                if self.pending.is_empty() {
                    self.phase = Phase::Model;
                }
            }
        }
        self.next()
    }

    fn next(&mut self) -> Plan {
        if matches!(&self.phase, Phase::Model) {
            return self.call_model_plan();
        }
        if matches!(&self.phase, Phase::Tool) {
            if let Some(call) = self.pending.front() {
                return Plan::CallTool(call.clone());
            }
            return self.call_model_plan();
        }
        match &self.phase {
            Phase::Done(output) => Plan::Finished(output.clone()),
            Phase::Failed(error) => Plan::Failed(error.clone()),
            Phase::Model | Phase::Tool => unreachable!("handled above"),
        }
    }

    /// Build a model-call plan with the oldest droppable exchanges removed until the prompt fits
    /// the configured budget, shrinking the newest exchange's text contents when it alone is too
    /// large. A protected minimum (leading system/user messages plus the tools) that is already
    /// over budget fails the loop typed — the model is never called over budget.
    fn call_model_plan(&mut self) -> Plan {
        match fit_messages(
            self.messages.clone(),
            &self.tools,
            self.caps.prompt_budget_chars,
        ) {
            Ok((messages, dropped)) => {
                self.context_trimmed = self.context_trimmed.max(dropped);
                Plan::CallModel {
                    model: self.model.clone(),
                    messages,
                    tools: self.tools.clone(),
                }
            }
            Err(error) => {
                self.phase = Phase::Failed(error.clone());
                Plan::Failed(error)
            }
        }
    }
}

/// Re-bound a conversation to `budget` prompt characters with the agent loop's rules: protect
/// every leading `system`/`user` message, group the remainder into exchanges (an assistant tool
/// call stays with its tool results), drop the oldest exchanges first, and shrink the newest
/// exchange's text contents when it alone does not fit. The newest exchange is never dropped.
/// Returns the fitted messages and the number of older exchanges dropped.
pub fn fit_messages(
    messages: Vec<Message>,
    tools: &[Value],
    budget: usize,
) -> Result<(Vec<Message>, u32), AgentError> {
    let prefix_end = protected_prefix_len(&messages);
    let minimum = prompt_chars(&messages[..prefix_end], tools);
    if minimum > budget {
        return Err(AgentError::ContextBudget {
            needed: minimum,
            budget,
        });
    }
    if prefix_end == messages.len() {
        return Ok((messages, 0));
    }
    let prefix = &messages[..prefix_end];
    let exchanges = group_exchanges(&messages[prefix_end..]);
    let mut dropped = 0usize;
    loop {
        let mut kept = Vec::with_capacity(
            prefix.len()
                + exchanges[dropped..]
                    .iter()
                    .map(|exchange| exchange.len())
                    .sum::<usize>(),
        );
        kept.extend_from_slice(prefix);
        for exchange in &exchanges[dropped..] {
            kept.extend_from_slice(exchange);
        }
        if prompt_chars(&kept, tools) <= budget {
            return Ok((kept, u32::try_from(dropped).unwrap_or(u32::MAX)));
        }
        if dropped + 1 < exchanges.len() {
            dropped += 1;
            continue;
        }
        let newest = exchanges[dropped];
        let fitted = shrink_newest_exchange(prefix, newest, tools, budget)?;
        let mut kept = Vec::with_capacity(prefix.len() + fitted.len());
        kept.extend_from_slice(prefix);
        kept.extend(fitted);
        return Ok((kept, u32::try_from(dropped).unwrap_or(u32::MAX)));
    }
}

/// Shrink the newest exchange's textual contents with the truncation marker until it fits the
/// budget. Structured content (tool_calls, their arguments, ids and names) is never removed: if
/// that minimum alone exceeds the budget the loop fails typed instead.
fn shrink_newest_exchange(
    prefix: &[Message],
    newest: &[Message],
    tools: &[Value],
    budget: usize,
) -> Result<Vec<Message>, AgentError> {
    let minimized: Vec<Message> = newest
        .iter()
        .map(|message| Message {
            content: None,
            ..message.clone()
        })
        .collect();
    let mut base_messages = Vec::with_capacity(prefix.len() + minimized.len());
    base_messages.extend_from_slice(prefix);
    base_messages.extend_from_slice(&minimized);
    let base_chars = prompt_chars(&base_messages, tools);
    if base_chars > budget {
        return Err(AgentError::ContextBudget {
            needed: base_chars,
            budget,
        });
    }
    let max_content_chars = newest
        .iter()
        .filter_map(|message| message.content.as_ref())
        .map(|content| content.chars().count())
        .max()
        .unwrap_or(0);
    if max_content_chars == 0 {
        return Ok(minimized);
    }
    let fit_with_cap = |cap: usize| -> Vec<Message> {
        newest
            .iter()
            .map(|message| {
                let content = message
                    .content
                    .as_ref()
                    .map(|text| truncate_tool_result(text, cap, None).0);
                Message {
                    content,
                    ..message.clone()
                }
            })
            .collect()
    };
    // Invariant: `low` fits (at cap 0 every content is empty, matching the minimized base) and
    // `high` does not (at the largest content length nothing is truncated, and the caller only
    // shrinks a newest exchange that is over budget).
    let mut low = 0usize;
    let mut high = max_content_chars;
    while low + 1 < high {
        let mid = low + (high - low) / 2;
        let candidate = fit_with_cap(mid);
        let mut assembled = Vec::with_capacity(prefix.len() + candidate.len());
        assembled.extend_from_slice(prefix);
        assembled.extend_from_slice(&candidate);
        if prompt_chars(&assembled, tools) <= budget {
            low = mid;
        } else {
            high = mid;
        }
    }
    Ok(fit_with_cap(low))
}

/// The protected prefix is every leading `system` or `user` message — all system instructions and
/// user task/steering text — stopping at the first assistant or tool message.
fn protected_prefix_len(messages: &[Message]) -> usize {
    messages
        .iter()
        .take_while(|message| message.role == "system" || message.role == "user")
        .count()
}

/// Group droppable messages into indivisible exchanges. An assistant message that called tools is
/// kept together with the contiguous tool messages answering those call ids; every other message
/// is its own exchange.
fn group_exchanges(messages: &[Message]) -> Vec<&[Message]> {
    let mut exchanges = Vec::new();
    let mut index = 0;
    while index < messages.len() {
        let message = &messages[index];
        if message.role == "assistant" && !message.tool_calls.is_empty() {
            let call_ids: BTreeSet<&str> = message
                .tool_calls
                .iter()
                .map(|call| call.id.as_str())
                .collect();
            let mut end = index + 1;
            while end < messages.len()
                && messages[end].role == "tool"
                && messages[end]
                    .tool_call_id
                    .as_deref()
                    .is_some_and(|id| call_ids.contains(id))
            {
                end += 1;
            }
            exchanges.push(&messages[index..end]);
            index = end;
        } else {
            exchanges.push(&messages[index..index + 1]);
            index += 1;
        }
    }
    exchanges
}

/// Truncate one tool result to `budget` characters, appending an explicit marker carrying the
/// original char count and, when known, the invocation id. When the budget cannot hold the whole
/// marker the marker itself is truncated deterministically to `budget` characters.
fn truncate_tool_result(
    content: &str,
    budget: usize,
    invocation_id: Option<Uuid>,
) -> (String, bool) {
    let original = content.chars().count();
    if original <= budget {
        return (content.to_owned(), false);
    }
    let marker = match invocation_id {
        Some(id) => {
            format!("\n...[truncated: original {original} chars; full result invocation {id}]")
        }
        None => format!("\n...[truncated: original {original} chars]"),
    };
    let marker_chars = marker.chars().count();
    let truncated = if budget >= marker_chars {
        let keep = budget - marker_chars;
        let mut output: String = content.chars().take(keep).collect();
        output.push_str(&marker);
        output
    } else {
        marker.chars().take(budget).collect()
    };
    (truncated, true)
}
