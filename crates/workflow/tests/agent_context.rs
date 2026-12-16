//! #2822's deterministic context budget on the pure agent loop: prompt size accounting, oldest
//! exchange trimming, tool-result truncation and the typed refusal when even the minimum prompt
//! does not fit.

use std::collections::BTreeMap;

use conveyor_workflow::agent::{
    Agent, AgentConfig, AgentError, ContextBudget, DEFAULT_MAX_PROMPT_CHARS,
    DEFAULT_MAX_TOOL_RESULT_CHARS, MAX_PROMPT_CHARS, MAX_TOOL_RESULT_CHARS, Message, ModelReply,
    Plan, Reply, ToolCall, ToolReply, fit_messages, prompt_chars,
};
use serde_json::{Value, json};
use uuid::Uuid;

fn call(id: &str) -> ToolCall {
    ToolCall {
        id: id.to_owned(),
        name: "cards.move".to_owned(),
        arguments: json!({}),
    }
}

fn assistant_calls(calls: &[ToolCall]) -> Message {
    Message {
        role: "assistant".to_owned(),
        content: None,
        tool_calls: calls.to_vec(),
        tool_call_id: None,
        name: None,
    }
}

fn tools() -> Vec<Value> {
    vec![json!({"type": "function", "function": {"name": "cards.move"}})]
}

fn config(messages: Vec<Message>, tools: Vec<Value>) -> AgentConfig {
    AgentConfig {
        model: "test-model".to_owned(),
        messages,
        tools,
        broker_tools: BTreeMap::new(),
        broker_schemas: BTreeMap::new(),
        max_turns: Some(16),
        max_tool_calls: Some(32),
        timeout_ms: None,
        capability_agent_id: None,
        prompt_ref: None,
        prompt_version: None,
        prompt_sha256: None,
        run_id: None,
        run_step_id: None,
        benchmark_case_id: None,
        depth: None,
        context_budget: None,
    }
}

fn expect_model(plan: Plan) -> (String, Vec<Message>, Vec<Value>) {
    match plan {
        Plan::CallModel {
            model,
            messages,
            tools,
        } => (model, messages, tools),
        other => panic!("expected CallModel, got {other:?}"),
    }
}

fn expect_tool(plan: Plan) -> ToolCall {
    match plan {
        Plan::CallTool(call) => call,
        other => panic!("expected CallTool, got {other:?}"),
    }
}

fn expect_failed(plan: Plan) -> AgentError {
    match plan {
        Plan::Failed(error) => error,
        other => panic!("expected Failed, got {other:?}"),
    }
}

fn complete_calls(
    agent: &mut Agent,
    calls: &[ToolCall],
    results: &[String],
    invocation_id: Option<Uuid>,
) -> Plan {
    assert_eq!(calls.len(), results.len());
    let mut plan = agent.apply(Reply::Model(ModelReply::calls(calls.to_vec())));
    for (call, result) in calls.iter().zip(results.iter()) {
        assert_eq!(expect_tool(plan), call.clone());
        plan = agent.apply(Reply::Tool(ToolReply {
            id: call.id.clone(),
            content: result.clone(),
            is_error: false,
            invocation_id,
        }));
    }
    plan
}

fn finish(agent: &mut Agent) -> conveyor_workflow::agent::AgentOutput {
    match agent.apply(Reply::Model(ModelReply::text("done"))) {
        Plan::Finished(output) => output,
        other => panic!("expected Finished, got {other:?}"),
    }
}

fn assert_pairs_intact(messages: &[Message]) {
    let mut index = 0;
    while index < messages.len() {
        let message = &messages[index];
        if message.role == "assistant" && !message.tool_calls.is_empty() {
            let ids: Vec<&str> = message
                .tool_calls
                .iter()
                .map(|call| call.id.as_str())
                .collect();
            let mut cursor = index + 1;
            let mut answered: Vec<String> = Vec::new();
            while cursor < messages.len() && messages[cursor].role == "tool" {
                let id = messages[cursor]
                    .tool_call_id
                    .as_deref()
                    .expect("a tool result carries its call id");
                assert!(
                    ids.contains(&id),
                    "tool result {id} answers no call in the preceding assistant message"
                );
                answered.push(id.to_owned());
                cursor += 1;
            }
            for id in ids {
                assert!(
                    answered.iter().any(|seen| seen == id),
                    "tool call {id} was orphaned from its tool result"
                );
            }
            index = cursor;
        } else {
            assert!(message.role != "tool", "orphan tool result: {message:?}");
            index += 1;
        }
    }
}

#[test]
fn prompt_chars_counts_serialized_characters() {
    let messages = vec![
        Message::text("system", "héllo 🌍"),
        Message::text("user", "task"),
    ];
    let tools = tools();
    let expected_messages: usize = messages
        .iter()
        .map(|message| {
            let wire = json!({
                "role": message.role.clone(),
                "content": message.content.clone().unwrap_or_default(),
            });
            wire.to_string().chars().count()
        })
        .sum();
    let expected_tools: usize = tools
        .iter()
        .map(|tool| tool.to_string().chars().count())
        .sum();
    assert_eq!(
        prompt_chars(&messages, &tools),
        expected_messages + expected_tools
    );
    assert_eq!(prompt_chars(&[], &[]), 0);
}

#[test]
fn prompt_chars_counts_the_wire_shape_for_escaped_tool_arguments() {
    let arguments = json!({"query": "say \"hi\" now", "path": "a\\b"});
    let tool_call = ToolCall {
        id: "call-1".to_owned(),
        name: "cards.move".to_owned(),
        arguments: arguments.clone(),
    };
    let assistant = assistant_calls(std::slice::from_ref(&tool_call));
    let tools = tools();
    let expected_wire = json!({
        "role": "assistant",
        "content": "",
        "tool_calls": [{
            "id": "call-1",
            "type": "function",
            "function": {
                "name": "cards.move",
                "arguments": arguments.to_string(),
            }
        }]
    });
    let expected_wire_chars = expected_wire.to_string().chars().count();
    let expected_tools_chars: usize = tools
        .iter()
        .map(|tool| tool.to_string().chars().count())
        .sum();
    assert_eq!(
        prompt_chars(std::slice::from_ref(&assistant), &tools),
        expected_wire_chars + expected_tools_chars
    );
    // The derived Message form is smaller: it omits the always-present content and keeps
    // arguments as an object instead of the string the wire carries.
    let derived = serde_json::to_string(&assistant)
        .expect("message serialises")
        .chars()
        .count();
    assert!(
        expected_wire_chars > derived,
        "wire {expected_wire_chars} must exceed derived {derived}"
    );

    let result = Message::tool_result(&tool_call, "ok");
    let expected_result = json!({
        "role": "tool",
        "content": "ok",
        "tool_call_id": "call-1",
        "name": "cards.move",
    });
    assert_eq!(
        prompt_chars(&[result], &[]),
        expected_result.to_string().chars().count()
    );
}

#[test]
fn caps_resolve_default_and_custom_budgets() {
    assert_eq!(DEFAULT_MAX_PROMPT_CHARS, 60_000);
    assert_eq!(MAX_PROMPT_CHARS, 200_000);
    assert_eq!(DEFAULT_MAX_TOOL_RESULT_CHARS, 8_000);
    assert_eq!(MAX_TOOL_RESULT_CHARS, 40_000);

    let (agent, _) =
        Agent::start(config(vec![Message::text("user", "hi")], vec![])).expect("valid config");
    let caps = agent.caps();
    assert_eq!(caps.prompt_budget_chars, DEFAULT_MAX_PROMPT_CHARS);
    assert_eq!(caps.tool_result_chars, DEFAULT_MAX_TOOL_RESULT_CHARS);

    let mut cfg = config(vec![Message::text("user", "hi")], vec![]);
    cfg.context_budget = Some(ContextBudget {
        max_prompt_chars: 1_234,
        max_tool_result_chars: 567,
    });
    let (agent, _) = Agent::start(cfg).expect("valid config");
    let caps = agent.caps();
    assert_eq!(caps.prompt_budget_chars, 1_234);
    assert_eq!(caps.tool_result_chars, 567);
}

#[test]
fn context_budget_above_the_maximum_is_refused() {
    let cases = [
        (
            ContextBudget {
                max_prompt_chars: MAX_PROMPT_CHARS + 1,
                max_tool_result_chars: DEFAULT_MAX_TOOL_RESULT_CHARS,
            },
            "context_budget.max_prompt_chars",
            i64::try_from(MAX_PROMPT_CHARS + 1).expect("fits"),
            i64::try_from(MAX_PROMPT_CHARS).expect("fits"),
        ),
        (
            ContextBudget {
                max_prompt_chars: DEFAULT_MAX_PROMPT_CHARS,
                max_tool_result_chars: MAX_TOOL_RESULT_CHARS + 1,
            },
            "context_budget.max_tool_result_chars",
            i64::try_from(MAX_TOOL_RESULT_CHARS + 1).expect("fits"),
            i64::try_from(MAX_TOOL_RESULT_CHARS).expect("fits"),
        ),
        (
            ContextBudget {
                max_prompt_chars: 0,
                max_tool_result_chars: DEFAULT_MAX_TOOL_RESULT_CHARS,
            },
            "context_budget.max_prompt_chars",
            0,
            i64::try_from(MAX_PROMPT_CHARS).expect("fits"),
        ),
        (
            ContextBudget {
                max_prompt_chars: DEFAULT_MAX_PROMPT_CHARS,
                max_tool_result_chars: 0,
            },
            "context_budget.max_tool_result_chars",
            0,
            i64::try_from(MAX_TOOL_RESULT_CHARS).expect("fits"),
        ),
    ];
    for (budget, expected_field, expected_value, expected_cap) in cases {
        let mut cfg = config(
            vec![Message::text("system", "s"), Message::text("user", "u")],
            vec![],
        );
        cfg.context_budget = Some(budget);
        let error = Agent::start(cfg).expect_err("out-of-range budget is refused");
        match error {
            AgentError::CapInvalid { field, value, cap } => {
                assert_eq!(field, expected_field);
                assert_eq!(value, expected_value);
                assert_eq!(cap, expected_cap);
            }
            other => panic!("expected CapInvalid for {expected_field}, got {other:?}"),
        }
    }
}

#[test]
fn a_tool_result_cap_larger_than_the_prompt_cap_is_refused() {
    let mut cfg = config(vec![Message::text("user", "hi")], vec![]);
    cfg.context_budget = Some(ContextBudget {
        max_prompt_chars: 1_000,
        max_tool_result_chars: 1_001,
    });
    let error = Agent::start(cfg).expect_err("result cap cannot exceed prompt cap");
    match error {
        AgentError::CapInvalid { field, value, cap } => {
            assert_eq!(
                field,
                "context_budget.max_tool_result_chars_vs_max_prompt_chars"
            );
            assert_eq!(value, 1_001);
            assert_eq!(cap, 1_000);
        }
        other => panic!("expected CapInvalid relation refusal, got {other:?}"),
    }

    let mut cfg = config(vec![Message::text("user", "hi")], vec![]);
    cfg.context_budget = Some(ContextBudget {
        max_prompt_chars: 1_000,
        max_tool_result_chars: 1_000,
    });
    let (agent, _) = Agent::start(cfg).expect("equal caps are valid");
    assert_eq!(agent.caps().tool_result_chars, 1_000);
}

#[test]
fn a_prompt_under_budget_is_unchanged() {
    let messages = vec![
        Message::text("system", "be terse"),
        Message::text("user", "say hello"),
    ];
    let tools = tools();
    let (mut agent, plan) =
        Agent::start(config(messages.clone(), tools.clone())).expect("valid config");
    let (_, sent, sent_tools) = expect_model(plan);
    assert_eq!(sent, messages);
    assert_eq!(sent_tools, tools);
    assert!(prompt_chars(&sent, &sent_tools) <= DEFAULT_MAX_PROMPT_CHARS);

    let first = call("call-1");
    let plan = complete_calls(
        &mut agent,
        std::slice::from_ref(&first),
        &["short result".to_owned()],
        None,
    );
    let (_, sent, sent_tools) = expect_model(plan);
    assert!(
        prompt_chars(&sent, &sent_tools) <= DEFAULT_MAX_PROMPT_CHARS,
        "an under-budget exchange is sent whole"
    );
    assert_eq!(sent.len(), 4);
    assert_eq!(sent[..2], messages[..]);
    assert_eq!(sent[2].tool_calls, vec![first]);
    assert_eq!(sent[3].tool_call_id.as_deref(), Some("call-1"));
    assert_eq!(sent[3].content.as_deref(), Some("short result"));

    let output = finish(&mut agent);
    assert_eq!(output.context_trimmed, 0);
    assert_eq!(output.tool_results_truncated, 0);
}

#[test]
fn oldest_exchanges_drop_whole_while_prefix_and_newest_survive() {
    let prefix = vec![
        Message::text("system", "system one"),
        Message::text("system", "system two"),
        Message::text("user", "do the task"),
    ];
    let tools = tools();
    let result_for = |n: u32| format!("result-{n}: {}", "x".repeat(80));

    let sample_call = call("call-1");
    let sample_exchange = vec![
        assistant_calls(std::slice::from_ref(&sample_call)),
        Message::tool_result(&sample_call, result_for(1)),
    ];
    let budget = prompt_chars(&prefix, &tools) + prompt_chars(&sample_exchange, &[]);

    let mut cfg = config(prefix.clone(), tools.clone());
    cfg.context_budget = Some(ContextBudget {
        max_prompt_chars: budget,
        max_tool_result_chars: budget,
    });
    let (mut agent, plan) = Agent::start(cfg).expect("valid config");
    expect_model(plan);

    for n in 1..=3u32 {
        let c = call(&format!("call-{n}"));
        let plan = complete_calls(&mut agent, &[c], &[result_for(n)], None);
        let (_, sent, sent_tools) = expect_model(plan);
        assert!(
            prompt_chars(&sent, &sent_tools) <= budget,
            "exchange {n} exceeded the budget"
        );
        assert_eq!(&sent[..prefix.len()], prefix.as_slice());
        assert_pairs_intact(&sent);

        // Only the newest exchange survives: the oldest ones are dropped as whole units.
        assert_eq!(sent.len(), prefix.len() + 2);
        let assistant = &sent[prefix.len()];
        let tool_message = &sent[prefix.len() + 1];
        let newest_id = format!("call-{n}");
        assert_eq!(assistant.tool_calls.len(), 1);
        assert_eq!(assistant.tool_calls[0].id, newest_id);
        assert_eq!(tool_message.role, "tool");
        assert_eq!(
            tool_message.tool_call_id.as_deref(),
            Some(newest_id.as_str())
        );
        assert_eq!(
            tool_message.content.as_deref(),
            Some(result_for(n).as_str())
        );
    }

    let output = finish(&mut agent);
    assert_eq!(
        output.context_trimmed, 2,
        "two older exchanges were dropped"
    );
    assert_eq!(output.tool_results_truncated, 0);
}

#[test]
fn a_multi_call_exchange_is_never_split() {
    let prefix = vec![
        Message::text("system", "sys"),
        Message::text("user", "task"),
    ];
    let tools = tools();
    let first_pair = vec![call("a1-1"), call("a1-2")];
    let sample_exchange = vec![
        assistant_calls(&first_pair),
        Message::tool_result(&first_pair[0], "r1"),
        Message::tool_result(&first_pair[1], "r2"),
    ];
    let budget = prompt_chars(&prefix, &tools) + prompt_chars(&sample_exchange, &[]);

    let mut cfg = config(prefix.clone(), tools);
    cfg.context_budget = Some(ContextBudget {
        max_prompt_chars: budget,
        max_tool_result_chars: budget,
    });
    let (mut agent, plan) = Agent::start(cfg).expect("valid config");
    expect_model(plan);

    let exchange_one = vec![call("a1-1"), call("a1-2")];
    let plan = complete_calls(
        &mut agent,
        &exchange_one,
        &["r1".to_owned(), "r2".to_owned()],
        None,
    );
    let (_, sent, _) = expect_model(plan);
    assert_eq!(sent.len(), prefix.len() + 3);
    assert_pairs_intact(&sent);

    let exchange_two = vec![call("a2-1"), call("a2-2")];
    let plan = complete_calls(
        &mut agent,
        &exchange_two,
        &["s1".to_owned(), "s2".to_owned()],
        None,
    );
    let (_, sent, _) = expect_model(plan);
    assert_eq!(sent.len(), prefix.len() + 3);
    assert_eq!(&sent[..prefix.len()], prefix.as_slice());
    let assistant = &sent[prefix.len()];
    assert_eq!(assistant.tool_calls, exchange_two);
    assert_eq!(sent[prefix.len() + 1].tool_call_id.as_deref(), Some("a2-1"));
    assert_eq!(sent[prefix.len() + 2].tool_call_id.as_deref(), Some("a2-2"));
    assert_pairs_intact(&sent);
    assert!(
        !sent.iter().any(|message| message
            .tool_calls
            .iter()
            .any(|call| call.id.starts_with("a1-"))),
        "the older exchange was dropped whole"
    );

    let output = finish(&mut agent);
    assert_eq!(output.context_trimmed, 1);
}

/// @verify=AGENT.8 — every model call stays within the configured prompt budget and oldest
/// exchanges drop whole.
#[test]
fn every_model_call_is_within_a_small_budget() {
    let prefix = vec![
        Message::text("system", "system prompt"),
        Message::text("user", "user task"),
    ];
    let tools = tools();
    let sample_call = call("call-1");
    let result = "r".repeat(60);
    let sample_exchange = vec![
        assistant_calls(std::slice::from_ref(&sample_call)),
        Message::tool_result(&sample_call, result.clone()),
    ];
    let budget = prompt_chars(&prefix, &tools) + prompt_chars(&sample_exchange, &[]);

    let mut cfg = config(prefix, tools);
    cfg.context_budget = Some(ContextBudget {
        max_prompt_chars: budget,
        max_tool_result_chars: budget,
    });
    let (mut agent, plan) = Agent::start(cfg).expect("valid config");
    let (_, messages, sent_tools) = expect_model(plan);
    assert!(
        prompt_chars(&messages, &sent_tools) <= budget,
        "the initial prompt exceeded the budget"
    );

    for n in 1..=4u32 {
        let c = call(&format!("call-{n}"));
        let plan = complete_calls(&mut agent, &[c], std::slice::from_ref(&result), None);
        let (_, messages, sent_tools) = expect_model(plan);
        assert!(
            prompt_chars(&messages, &sent_tools) <= budget,
            "turn {n} exceeded the budget"
        );
        assert_pairs_intact(&messages);
    }

    let output = finish(&mut agent);
    assert!(output.context_trimmed >= 1);
}

#[test]
fn an_impossible_minimum_budget_fails_typed() {
    let messages = vec![
        Message::text("system", "system prompt"),
        Message::text("user", "user task"),
    ];
    let tools = tools();
    let needed = prompt_chars(&messages, &tools);
    assert!(needed > 10);

    let mut cfg = config(messages, tools);
    cfg.context_budget = Some(ContextBudget {
        max_prompt_chars: 10,
        max_tool_result_chars: 10,
    });
    let (mut agent, plan) = Agent::start(cfg).expect("caps are valid");
    let error = expect_failed(plan);
    assert_eq!(error.code(), "agent.context_budget");
    match error {
        AgentError::ContextBudget {
            needed: got,
            budget,
        } => {
            assert_eq!(budget, 10);
            assert_eq!(got, needed);
        }
        other => panic!("expected ContextBudget, got {other:?}"),
    }

    // Terminal: no model call is ever emitted and the loop cannot reopen.
    let plan = agent.apply(Reply::Model(ModelReply::text("never")));
    assert!(matches!(
        plan,
        Plan::Failed(AgentError::ContextBudget { budget: 10, .. })
    ));
}

/// @verify=AGENT.9 — an oversized tool result is truncated with a marker naming the original
/// size and invocation.
#[test]
fn an_oversized_tool_result_is_truncated_with_a_marker() {
    let invocation_id = Uuid::now_v7();
    let messages = vec![
        Message::text("system", "sys"),
        Message::text("user", "task"),
    ];
    let mut cfg = config(messages, tools());
    cfg.context_budget = Some(ContextBudget {
        max_prompt_chars: DEFAULT_MAX_PROMPT_CHARS,
        max_tool_result_chars: 200,
    });
    let (mut agent, plan) = Agent::start(cfg).expect("valid config");
    expect_model(plan);

    let original = "x".repeat(1_000);
    let plan = complete_calls(
        &mut agent,
        &[call("call-1")],
        std::slice::from_ref(&original),
        Some(invocation_id),
    );
    let (_, sent, _) = expect_model(plan);
    let tool_message = sent.last().expect("a tool message");
    assert_eq!(tool_message.role, "tool");
    let content = tool_message.content.as_deref().expect("content");

    let marker =
        format!("\n...[truncated: original 1000 chars; full result invocation {invocation_id}]");
    assert!(
        content.chars().count() <= 200,
        "truncated content must fit the cap: {} chars",
        content.chars().count()
    );
    assert!(content.ends_with(&marker), "missing marker in {content:?}");
    let kept_prefix = content.chars().count() - marker.chars().count();
    assert_eq!(kept_prefix, 200 - marker.chars().count());
    assert_eq!(
        content.chars().take(kept_prefix).collect::<String>(),
        "x".repeat(kept_prefix)
    );
    assert!(!content.contains(&original));

    let output = finish(&mut agent);
    assert_eq!(output.tool_results_truncated, 1);
}

#[test]
fn a_truncated_result_without_invocation_id_names_only_the_original_size() {
    let messages = vec![
        Message::text("system", "sys"),
        Message::text("user", "task"),
    ];
    let mut cfg = config(messages, tools());
    cfg.context_budget = Some(ContextBudget {
        max_prompt_chars: DEFAULT_MAX_PROMPT_CHARS,
        max_tool_result_chars: 120,
    });
    let (mut agent, plan) = Agent::start(cfg).expect("valid config");
    expect_model(plan);

    let original = "y".repeat(500);
    let plan = complete_calls(&mut agent, &[call("call-1")], &[original], None);
    let (_, sent, _) = expect_model(plan);
    let content = sent
        .last()
        .and_then(|message| message.content.as_deref())
        .expect("tool content");
    assert!(content.chars().count() <= 120);
    assert!(content.ends_with("\n...[truncated: original 500 chars]"));
    assert!(!content.contains("invocation"));

    let output = finish(&mut agent);
    assert_eq!(output.tool_results_truncated, 1);
}

#[test]
fn a_cap_too_small_for_the_marker_truncates_the_marker_deterministically() {
    let messages = vec![
        Message::text("system", "sys"),
        Message::text("user", "task"),
    ];
    let mut cfg = config(messages, tools());
    cfg.context_budget = Some(ContextBudget {
        max_prompt_chars: DEFAULT_MAX_PROMPT_CHARS,
        max_tool_result_chars: 12,
    });
    let (mut agent, plan) = Agent::start(cfg).expect("valid config");
    expect_model(plan);

    let invocation_id = Uuid::now_v7();
    let original = "z".repeat(300);
    let plan = complete_calls(
        &mut agent,
        &[call("call-1")],
        &[original],
        Some(invocation_id),
    );
    let (_, sent, _) = expect_model(plan);
    let content = sent
        .last()
        .and_then(|message| message.content.as_deref())
        .expect("tool content");
    let full_marker =
        format!("\n...[truncated: original 300 chars; full result invocation {invocation_id}]");
    let expected: String = full_marker.chars().take(12).collect();
    assert_eq!(content, expected);
    assert_eq!(content.chars().count(), 12);

    let output = finish(&mut agent);
    assert_eq!(output.tool_results_truncated, 1);
}

#[test]
fn a_tool_result_within_the_cap_is_untouched() {
    let messages = vec![
        Message::text("system", "sys"),
        Message::text("user", "task"),
    ];
    let mut cfg = config(messages, tools());
    cfg.context_budget = Some(ContextBudget {
        max_prompt_chars: DEFAULT_MAX_PROMPT_CHARS,
        max_tool_result_chars: 64,
    });
    let (mut agent, plan) = Agent::start(cfg).expect("valid config");
    expect_model(plan);

    let content = "x".repeat(64);
    let plan = complete_calls(
        &mut agent,
        &[call("call-1")],
        std::slice::from_ref(&content),
        None,
    );
    let (_, sent, _) = expect_model(plan);
    assert_eq!(
        sent.last().and_then(|message| message.content.as_deref()),
        Some(content.as_str())
    );

    let output = finish(&mut agent);
    assert_eq!(output.tool_results_truncated, 0);
}

#[test]
fn system_only_config_keeps_tool_exchange_intact() {
    let call = call("call-1");
    let tools = tools();
    let base_exchange = vec![
        assistant_calls(std::slice::from_ref(&call)),
        Message::tool_result(&call, ""),
    ];
    let mut base_messages = vec![Message::text("system", "system only")];
    base_messages.extend(base_exchange);
    let base = prompt_chars(&base_messages, &tools);
    let budget = base + 100;
    let result = "r".repeat(400);
    let mut cfg = config(
        vec![
            Message::text("system", "system only"),
            assistant_calls(std::slice::from_ref(&call)),
            Message::tool_result(&call, result.clone()),
        ],
        tools.clone(),
    );
    cfg.context_budget = Some(ContextBudget {
        max_prompt_chars: budget,
        max_tool_result_chars: budget,
    });
    let (_, plan) = Agent::start(cfg).expect("valid config");
    let (_, sent, sent_tools) = expect_model(plan);
    assert!(prompt_chars(&sent, &sent_tools) <= budget);
    assert_eq!(sent.len(), 3, "system and the whole tool exchange survive");
    assert_eq!(sent[0].role, "system");
    assert_eq!(sent[1].role, "assistant");
    assert_eq!(sent[1].tool_calls[0].id, "call-1");
    assert_eq!(sent[2].role, "tool");
    assert_eq!(sent[2].tool_call_id.as_deref(), Some("call-1"));
    let content = sent[2].content.as_deref().expect("content");
    assert!(content.chars().count() < result.chars().count());
    assert!(
        content.contains("truncated: original 400 chars"),
        "{content:?}"
    );
    assert_pairs_intact(&sent);
}

#[test]
fn leading_user_and_system_messages_are_protected() {
    let prefix = vec![
        Message::text("user", "first instruction"),
        Message::text("system", "system between users"),
        Message::text("user", "second instruction"),
    ];
    let tools = tools();
    let result_for = |n: u32| format!("result-{n}: {}", "y".repeat(80));
    let c1 = call("call-1");
    let c2 = call("call-2");
    let sample_exchange = vec![
        assistant_calls(std::slice::from_ref(&c1)),
        Message::tool_result(&c1, result_for(1)),
    ];
    let budget = prompt_chars(&prefix, &tools) + prompt_chars(&sample_exchange, &[]);
    let mut messages = prefix.clone();
    messages.push(assistant_calls(std::slice::from_ref(&c1)));
    messages.push(Message::tool_result(&c1, result_for(1)));
    messages.push(assistant_calls(std::slice::from_ref(&c2)));
    messages.push(Message::tool_result(&c2, result_for(2)));
    let mut cfg = config(messages, tools);
    cfg.context_budget = Some(ContextBudget {
        max_prompt_chars: budget,
        max_tool_result_chars: budget,
    });
    let (_, plan) = Agent::start(cfg).expect("valid config");
    let (_, sent, sent_tools) = expect_model(plan);
    assert!(prompt_chars(&sent, &sent_tools) <= budget);
    assert_eq!(
        &sent[..prefix.len()],
        prefix.as_slice(),
        "every leading user/system instruction survives"
    );
    assert_eq!(sent.len(), prefix.len() + 2);
    let assistant = &sent[prefix.len()];
    assert_eq!(assistant.role, "assistant");
    assert_eq!(assistant.tool_calls[0].id, "call-2");
    assert_eq!(sent[prefix.len() + 1].role, "tool");
    assert_eq!(
        sent[prefix.len() + 1].tool_call_id.as_deref(),
        Some("call-2")
    );
    assert_pairs_intact(&sent);
}

#[test]
fn newest_oversized_exchange_is_shrunk_and_kept() {
    let prefix = vec![
        Message::text("system", "sys"),
        Message::text("user", "task"),
    ];
    let tools = tools();
    let c = call("call-1");
    let mut base_messages = prefix.clone();
    base_messages.push(assistant_calls(std::slice::from_ref(&c)));
    base_messages.push(Message::tool_result(&c, ""));
    let base = prompt_chars(&base_messages, &tools);
    let budget = base + 500;
    let result_len = budget;
    assert!(budget <= MAX_PROMPT_CHARS);
    assert!(budget <= MAX_TOOL_RESULT_CHARS);
    assert!(base < budget);

    let mut cfg = config(prefix.clone(), tools);
    cfg.context_budget = Some(ContextBudget {
        max_prompt_chars: budget,
        max_tool_result_chars: budget,
    });
    let (mut agent, plan) = Agent::start(cfg).expect("valid config");
    expect_model(plan);

    let result = "r".repeat(result_len);
    let plan = complete_calls(&mut agent, std::slice::from_ref(&c), &[result], None);
    let (_, sent, sent_tools) = expect_model(plan);
    assert!(prompt_chars(&sent, &sent_tools) <= budget);
    assert_eq!(&sent[..prefix.len()], prefix.as_slice());
    assert_eq!(
        sent.len(),
        prefix.len() + 2,
        "the newest exchange is kept, not dropped"
    );
    let assistant = &sent[prefix.len()];
    let tool_message = &sent[prefix.len() + 1];
    assert_eq!(assistant.role, "assistant");
    assert_eq!(assistant.tool_calls[0].id, "call-1");
    assert_eq!(tool_message.role, "tool");
    assert_eq!(tool_message.tool_call_id.as_deref(), Some("call-1"));
    let content = tool_message.content.as_deref().expect("content");
    assert!(content.chars().count() < result_len);
    assert!(content.starts_with('r'), "content prefix preserved");
    let marker = format!("\n...[truncated: original {result_len} chars]");
    assert!(content.ends_with(&marker), "missing marker in {content:?}");
    assert_pairs_intact(&sent);

    let output = finish(&mut agent);
    assert_eq!(output.context_trimmed, 0, "nothing was dropped");
    assert_eq!(
        output.tool_results_truncated, 0,
        "the per-result cap was not hit; the prompt fit shrunk it"
    );
}

#[test]
fn an_impossible_structured_newest_exchange_fails_typed() {
    let prefix = vec![
        Message::text("system", "sys"),
        Message::text("user", "task"),
    ];
    let tools = tools();
    let mut huge = call("call-big");
    huge.arguments = json!({"blob": "q".repeat(2_000)});
    let assistant = assistant_calls(std::slice::from_ref(&huge));
    let tool_result = Message::tool_result(&huge, "ok");
    let minimized_exchange = vec![
        Message {
            content: None,
            ..assistant.clone()
        },
        Message {
            content: None,
            ..tool_result.clone()
        },
    ];
    let mut minimized = prefix.clone();
    minimized.extend(minimized_exchange);
    let structured_min = prompt_chars(&minimized, &tools);
    let prefix_chars = prompt_chars(&prefix, &tools);
    assert!(structured_min > prefix_chars + 1);
    let budget = structured_min - 1;

    let mut cfg = config(prefix, tools);
    cfg.messages.push(assistant);
    cfg.messages.push(tool_result);
    cfg.context_budget = Some(ContextBudget {
        max_prompt_chars: budget,
        max_tool_result_chars: budget,
    });
    let (_, plan) = Agent::start(cfg).expect("caps are valid");
    match expect_failed(plan) {
        AgentError::ContextBudget {
            needed,
            budget: got_budget,
        } => {
            assert_eq!(got_budget, budget);
            assert_eq!(needed, structured_min);
        }
        other => panic!("expected ContextBudget, got {other:?}"),
    }
}

#[test]
fn fit_messages_rebounds_after_appended_steering_message() {
    let prefix = vec![
        Message::text("system", "sys"),
        Message::text("user", "task"),
    ];
    let tools = tools();
    let result_for = |n: u32| format!("result-{n}: {}", "s".repeat(100));
    let c1 = call("call-1");
    let c2 = call("call-2");
    let sample_exchange = vec![
        assistant_calls(std::slice::from_ref(&c1)),
        Message::tool_result(&c1, result_for(1)),
    ];
    let budget = prompt_chars(&prefix, &tools) + prompt_chars(&sample_exchange, &[]);
    let mut messages = prefix.clone();
    messages.push(assistant_calls(std::slice::from_ref(&c1)));
    messages.push(Message::tool_result(&c1, result_for(1)));
    messages.push(assistant_calls(std::slice::from_ref(&c2)));
    messages.push(Message::tool_result(&c2, result_for(2)));
    let mut cfg = config(messages, tools.clone());
    cfg.context_budget = Some(ContextBudget {
        max_prompt_chars: budget,
        max_tool_result_chars: budget,
    });
    let (mut agent, plan) = Agent::start(cfg).expect("valid config");
    let (_, fitted, sent_tools) = expect_model(plan);
    assert!(prompt_chars(&fitted, &sent_tools) <= budget);
    assert_eq!(&fitted[..prefix.len()], prefix.as_slice());
    assert_pairs_intact(&fitted);
    let output = finish(&mut agent);
    assert_eq!(output.context_trimmed, 1);

    let mut steered = fitted;
    let steering = "steer: keep the newest exchange";
    steered.push(Message::text("user", steering));
    let (refitted, dropped_again) = fit_messages(steered, &tools, budget).expect("refit");
    assert!(dropped_again >= 1);
    assert!(prompt_chars(&refitted, &tools) <= budget);
    assert_eq!(&refitted[..prefix.len()], prefix.as_slice());
    assert_eq!(
        refitted
            .last()
            .and_then(|message| message.content.as_deref()),
        Some(steering)
    );
    assert_pairs_intact(&refitted);
}
