#![forbid(unsafe_code)]
//! Eval-case facts for fact-bearing prompt recipes.
//!
//! An eval case may carry a `prompt_facts` object (top level, or under `context.prompt_facts`)
//! describing the run facts a fact-bearing recipe renders: process, step, capability, project,
//! card, knowledge hits and prior steps. This module parses that JSON into the typed
//! [`PromptFacts`] the one compiler consumes, with missing or malformed fields becoming the
//! corresponding `None`/empty default — never a panic.
//!
//! Card-memory rows (`PromptFacts::memory`) are deliberately not parsed: memory selection is
//! backed by the tenant's card memory table, which an eval case does not own, so `memory` is
//! always left empty here.

use conveyor_domain::memory::StepMemoryLine;
use conveyor_domain::prompt::{
    CapabilityFacts, CardFacts, KnowledgeFacts, KnowledgeHit, ProcessFacts, ProjectFacts,
    PromptFacts, StepFacts,
};
use serde_json::{Map, Value};
use uuid::Uuid;

/// The `prompt_facts` object an eval case input carries: top level first, then `context.prompt_facts`.
fn prompt_facts_object(input: &Value) -> Option<&Map<String, Value>> {
    let facts = input
        .get("prompt_facts")
        .filter(|value| !value.is_null())
        .or_else(|| {
            input
                .get("context")
                .and_then(|context| context.get("prompt_facts"))
                .filter(|value| !value.is_null())
        })?;
    facts.as_object()
}

/// True when the eval case input carries a `prompt_facts` object.
pub fn eval_input_has_prompt_facts(input: &Value) -> bool {
    prompt_facts_object(input).is_some()
}

/// Parse the eval case input's `prompt_facts` into [`PromptFacts`].
///
/// Missing fields, unknown members and members of the wrong JSON type become `None`/empty
/// defaults; the function never panics. `memory` is always empty (see the module docs).
pub fn prompt_facts_from_eval_input(input: &Value) -> PromptFacts {
    let Some(facts) = prompt_facts_object(input) else {
        return PromptFacts::default();
    };
    PromptFacts {
        process: facts.get("process").and_then(parse_process),
        step: facts.get("step").and_then(parse_step),
        capability: facts.get("capability").and_then(parse_capability),
        project: facts.get("project").and_then(parse_project),
        card: facts.get("card").and_then(parse_card),
        knowledge: facts
            .get("knowledge")
            .and_then(parse_knowledge)
            .unwrap_or_default(),
        prior_steps: facts
            .get("prior_steps")
            .and_then(Value::as_array)
            .map(|items| items.iter().filter_map(parse_prior_step).collect())
            .unwrap_or_default(),
        // Card memory is selected from the tenant's card memory table, which an eval case does
        // not own; eval JSON memories are not supported and are left empty.
        memory: Vec::new(),
    }
}

fn string_field(object: &Map<String, Value>, key: &str) -> String {
    object
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

fn optional_string_field(object: &Map<String, Value>, key: &str) -> Option<String> {
    object.get(key).and_then(Value::as_str).map(str::to_owned)
}

fn i32_field(object: &Map<String, Value>, key: &str) -> Option<i32> {
    object
        .get(key)
        .and_then(Value::as_i64)
        .and_then(|value| i32::try_from(value).ok())
}

fn string_array(object: &Map<String, Value>, key: &str) -> Vec<String> {
    object
        .get(key)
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

fn parse_process(value: &Value) -> Option<ProcessFacts> {
    let object = value.as_object()?;
    let steps = object
        .get("steps")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .enumerate()
                .filter_map(|(index, step)| {
                    let step = step.as_object()?;
                    let position = i32_field(step, "position").unwrap_or_else(|| {
                        i32::try_from(index)
                            .ok()
                            .and_then(|index| index.checked_add(1))
                            .unwrap_or(1)
                    });
                    Some((
                        position,
                        string_field(step, "action"),
                        optional_string_field(step, "gate"),
                    ))
                })
                .collect()
        })
        .unwrap_or_default();
    Some(ProcessFacts {
        key: string_field(object, "key"),
        title: string_field(object, "title"),
        description: string_field(object, "description"),
        version: object.get("version").and_then(Value::as_i64).unwrap_or(0),
        steps,
    })
}

fn parse_step(value: &Value) -> Option<StepFacts> {
    let object = value.as_object()?;
    Some(StepFacts {
        position: i32_field(object, "position").unwrap_or(0),
        attempt: i32_field(object, "attempt").unwrap_or(1),
        action: string_field(object, "action"),
        node_id: optional_string_field(object, "node_id"),
        on_result: optional_string_field(object, "on_result"),
        action_text: optional_string_field(object, "action_text"),
        input: object
            .get("input")
            .filter(|input| !input.is_null())
            .cloned(),
        outputs: string_array(object, "outputs"),
        gate: optional_string_field(object, "gate"),
    })
}

fn parse_capability(value: &Value) -> Option<CapabilityFacts> {
    let object = value.as_object()?;
    let id = object
        .get("id")
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .unwrap_or_default();
    Some(CapabilityFacts {
        id,
        key: string_field(object, "key"),
        title: string_field(object, "title"),
        agent_key: string_field(object, "agent_key"),
        model_ref: string_field(object, "model_ref"),
        intended_role: string_field(object, "intended_role"),
        allowed_actions: string_array(object, "allowed_actions"),
        max_iterations: i32_field(object, "max_iterations").unwrap_or(0),
        timeout_secs: i32_field(object, "timeout_secs").unwrap_or(0),
    })
}

fn parse_project(value: &Value) -> Option<ProjectFacts> {
    let object = value.as_object()?;
    Some(ProjectFacts {
        key: string_field(object, "key"),
        title: string_field(object, "title"),
        description: string_field(object, "description"),
        problem_statement: string_field(object, "problem_statement"),
        desired_outcome: string_field(object, "desired_outcome"),
    })
}

fn parse_card(value: &Value) -> Option<CardFacts> {
    let object = value.as_object()?;
    Some(CardFacts {
        id: string_field(object, "id"),
        name: string_field(object, "name"),
        description: string_field(object, "description"),
        list_name: optional_string_field(object, "list_name"),
    })
}

fn parse_knowledge(value: &Value) -> Option<KnowledgeFacts> {
    let object = value.as_object()?;
    let hits = object
        .get("hits")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .enumerate()
                .filter_map(|(index, hit)| {
                    let hit = hit.as_object()?;
                    let id = hit
                        .get("id")
                        .and_then(Value::as_str)
                        .map(str::to_owned)
                        .unwrap_or_else(|| format!("hit-{index}"));
                    Some(KnowledgeHit {
                        id,
                        text: string_field(hit, "text"),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    Some(KnowledgeFacts {
        packs: string_array(object, "packs"),
        hits,
    })
}

fn parse_prior_step(value: &Value) -> Option<StepMemoryLine> {
    let object = value.as_object()?;
    Some(StepMemoryLine {
        id: string_field(object, "id"),
        action: string_field(object, "action"),
        status: string_field(object, "status"),
        body: string_field(object, "body"),
    })
}
