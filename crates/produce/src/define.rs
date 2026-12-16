#![forbid(unsafe_code)]
//! Compile a blueprint's ordered phases into a workflow definition (conveyor#2064, P5).
//!
//! A blueprint is an ordered phase list whose phases name registered actions or bind a published
//! procedure (plan 04 §2). The executor that makes it runnable is the workflow engine the
//! repository already has: `S13` runs ordered `action` and `procedure` nodes with gates, retries,
//! idempotency and a crash-safe trace. This module is the pure half of the bridge — it never
//! reads a database, a registry or a clock, so the shape it produces is testable without either.
//!
//! **One definition per blueprint, not one per call.** A phase whose committed `params` are empty
//! carries the template `{{ run.inputs.phases.<id> }}`; the caller's input for that phase travels
//! as a run input, so repeating the same blueprint reuses the published workflow instead of
//! churning a version per input set. A phase whose committed `params` name capture fields as
//! templates (e.g. `"url": "{{ run.inputs.phases.site_capture.url }}"`) carries that document as
//! its template and still requires the caller's phase input — this is how a capture stage names
//! the fields it needs without pinning their values. A phase whose committed `params` are
//! entirely literal carries them verbatim, and a caller key for that phase is refused rather than
//! silently ignored: the manifest is the one source of truth for what a phase says.
//!
//! **Optional `when` guards.** A phase may carry a `when` predicate over the run's phase inputs
//! (`run.inputs.phases.<phase>.<knob>`). `build` validates and evaluates the guard at compile
//! time: a false guard omits the phase (and its caller input key is accepted and ignored), and a
//! blueprint that selects no phase is refused. Ungated phases behave exactly as before.
//! `build_all` compiles every phase regardless of guard for publish validation, so a deselected
//! phase is still checked for a registered action, retry validity and template vocabulary.
//!
//! **Procedure bindings.** A phase that binds a published procedure key compiles to a
//! `procedure` node carrying that key and the phase's input template under `inputs` (the path
//! the scheduler resolves for a procedure node). A phase without a binding compiles to an
//! `action` node, unchanged.
//!
//! Only serial nodes are emitted. There are no conditions, loops or output threading — a
//! blueprint is an ordering with optional compile-time guards and procedure bindings, not a
//! control-flow language, and the engine's richer kinds are not invented here.

use std::collections::BTreeMap;

use conveyor_workflow::definition::{
    Definition, Edge, Node, NodeKindTag, PublishError, SCHEMA_VERSION,
};
use conveyor_workflow::nodes::{NodeError, evaluate_predicate, input_context};
use serde_json::{Value, json};

use crate::manifest::{Blueprint, Phase};

/// Why a blueprint could not be compiled.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DefineError {
    /// A blueprint with no phases cannot be a run.
    #[error("blueprint `{blueprint}` has no phases")]
    NoPhases { blueprint: String },

    /// A phase id cannot be a workflow node id or a template path segment.
    #[error("blueprint `{blueprint}` phase `{phase}` is not a usable node id")]
    UnsafePhaseId { blueprint: String, phase: String },

    /// A phase carries no committed params and the caller supplied no input for it.
    #[error("blueprint `{blueprint}` phase `{phase}` needs an input; none was supplied")]
    PhaseInputMissing { blueprint: String, phase: String },

    /// The caller supplied an input for a phase the blueprint does not have.
    #[error("blueprint `{blueprint}` has no phase `{phase}` to accept an input")]
    PhaseInputUnknown { blueprint: String, phase: String },

    /// The caller supplied an input for a phase whose committed params already say what it runs.
    #[error(
        "blueprint `{blueprint}` phase `{phase}` takes its committed params; a caller input is refused"
    )]
    PhaseInputNotAccepted { blueprint: String, phase: String },

    /// A phase's `when` guard is not a valid predicate.
    #[error("blueprint `{blueprint}` phase `{phase}` has an invalid `when` guard: {source}")]
    WhenInvalid {
        blueprint: String,
        phase: String,
        source: Box<PublishError>,
    },

    /// A phase's `when` guard could not be evaluated against the caller's phase inputs.
    #[error(
        "blueprint `{blueprint}` phase `{phase}` `when` guard could not be evaluated: {source}"
    )]
    WhenUnevaluable {
        blueprint: String,
        phase: String,
        source: Box<NodeError>,
    },

    /// Every phase was excluded by its `when` guard, so the blueprint would run nothing.
    #[error("blueprint `{blueprint}` selects no phases: every phase's `when` guard is false")]
    NoSelectedPhases { blueprint: String },
}

/// Whether a phase id is safe as both a workflow node id and a `{{ }}` path segment.
///
/// `validate_publish` refuses a node id over 64 characters, blank, or carrying a space or control
/// character. The template resolver splits a path on `.`, so a dot would address the wrong value;
/// braces would open a second template. All of these are committed-data defects and are named here.
fn safe_id(id: &str) -> bool {
    !id.is_empty()
        && id.chars().count() <= 64
        && id
            .chars()
            .all(|c| !c.is_control() && c != ' ' && c != '.' && c != '{' && c != '}')
}

/// The template that resolves to the caller's input for this phase.
fn phase_template(phase: &str) -> Value {
    Value::String(format!("{{{{ run.inputs.phases.{phase} }}}}"))
}

/// Whether a phase's committed params say nothing about its input.
fn params_empty(phase: &Phase) -> bool {
    matches!(&phase.params, Value::Object(map) if map.is_empty())
}

/// Whether a phase's committed params read the caller's own phase input — a reference to
/// `run.inputs.phases.<this phase id>`. Only such a phase requires the caller to supply that
/// input: a reference to a run field (`run.project_id`) or to an earlier step (`steps.N.output`)
/// is resolved by the executor from the run itself, so the phase stays self-contained.
fn params_templated(phase: &Phase) -> bool {
    let own = format!("run.inputs.phases.{}", phase.id);
    fn has_own_input(value: &Value, own: &str) -> bool {
        match value {
            Value::String(text) => text.contains(own),
            Value::Array(items) => items.iter().any(|item| has_own_input(item, own)),
            Value::Object(map) => map.values().any(|item| has_own_input(item, own)),
            _ => false,
        }
    }
    has_own_input(&phase.params, &own)
}

/// Compile one blueprint into the workflow definition its runs start from.
///
/// `phases` is the caller's per-phase input map. Every selected empty-param phase needs one entry;
/// a key that names no phase, or names a selected phase with literal committed params, is refused
/// by name. A phase whose `when` guard is false is omitted and its caller input key is accepted
/// and ignored. When no phase remains after the guards are applied, compilation is refused.
pub fn build(
    blueprint: &Blueprint,
    phases: &BTreeMap<String, Value>,
) -> Result<Definition, DefineError> {
    if blueprint.phases.is_empty() {
        return Err(DefineError::NoPhases {
            blueprint: blueprint.key.clone(),
        });
    }

    for id in phases.keys() {
        if !blueprint.phases.iter().any(|phase| &phase.id == id) {
            return Err(DefineError::PhaseInputUnknown {
                blueprint: blueprint.key.clone(),
                phase: id.clone(),
            });
        }
    }

    // The guard sees the same `{"phases": ...}` document the runner hands the workflow as
    // `run.inputs`; every other template root is empty before the run starts.
    let ctx = input_context(run_inputs(phases));
    let mut selected = Vec::with_capacity(blueprint.phases.len());
    for phase in &blueprint.phases {
        if !safe_id(&phase.id) {
            return Err(DefineError::UnsafePhaseId {
                blueprint: blueprint.key.clone(),
                phase: phase.id.clone(),
            });
        }
        if let Some(when) = &phase.when {
            when.validate(&phase.id)
                .map_err(|source| DefineError::WhenInvalid {
                    blueprint: blueprint.key.clone(),
                    phase: phase.id.clone(),
                    source: Box::new(source),
                })?;
            let keep = evaluate_predicate(&phase.id, when, &ctx).map_err(|source| {
                DefineError::WhenUnevaluable {
                    blueprint: blueprint.key.clone(),
                    phase: phase.id.clone(),
                    source: Box::new(source),
                }
            })?;
            if !keep {
                continue;
            }
        }
        selected.push(phase);
    }

    if selected.is_empty() {
        return Err(DefineError::NoSelectedPhases {
            blueprint: blueprint.key.clone(),
        });
    }

    let mut nodes = Vec::with_capacity(selected.len());
    for phase in selected {
        let input_template = if params_empty(phase) || params_templated(phase) {
            if !phases.contains_key(&phase.id) {
                return Err(DefineError::PhaseInputMissing {
                    blueprint: blueprint.key.clone(),
                    phase: phase.id.clone(),
                });
            }
            if params_empty(phase) {
                phase_template(&phase.id)
            } else {
                // The committed document is the template: its capture fields read the caller's
                // phase input, so the phase names the fields without pinning their values.
                phase.params.clone()
            }
        } else {
            if phases.contains_key(&phase.id) {
                return Err(DefineError::PhaseInputNotAccepted {
                    blueprint: blueprint.key.clone(),
                    phase: phase.id.clone(),
                });
            }
            phase.params.clone()
        };
        nodes.push(action_node(phase, input_template));
    }

    Ok(definition_from_nodes(nodes))
}

/// Compile every phase of a blueprint regardless of its `when` guard.
///
/// Publish validation runs over this all-phases definition as well as the selected one, so a phase
/// the caller's inputs deselect still passes every node check (action registration, retry policy,
/// template vocabulary). It takes no caller inputs because it is never executed.
pub fn build_all(blueprint: &Blueprint) -> Result<Definition, DefineError> {
    if blueprint.phases.is_empty() {
        return Err(DefineError::NoPhases {
            blueprint: blueprint.key.clone(),
        });
    }
    let mut nodes = Vec::with_capacity(blueprint.phases.len());
    for phase in &blueprint.phases {
        if !safe_id(&phase.id) {
            return Err(DefineError::UnsafePhaseId {
                blueprint: blueprint.key.clone(),
                phase: phase.id.clone(),
            });
        }
        if let Some(when) = &phase.when {
            when.validate(&phase.id)
                .map_err(|source| DefineError::WhenInvalid {
                    blueprint: blueprint.key.clone(),
                    phase: phase.id.clone(),
                    source: Box::new(source),
                })?;
        }
        let input_template = if params_empty(phase) {
            phase_template(&phase.id)
        } else {
            phase.params.clone()
        };
        nodes.push(action_node(phase, input_template));
    }
    Ok(definition_from_nodes(nodes))
}

fn action_node(phase: &Phase, input_template: Value) -> Node {
    match &phase.procedure_key {
        Some(procedure_key) => Node {
            id: phase.id.clone(),
            kind: NodeKindTag::Procedure,
            action: None,
            input_template: None,
            on_error: None,
            max_attempts: None,
            timeout_ms: None,
            procedure_key: Some(procedure_key.clone()),
            inputs: Some(input_template),
            predicate: None,
            items: None,
            max_iterations: None,
            gate_kind: None,
            scenario_keys: Vec::new(),
        },
        None => Node {
            id: phase.id.clone(),
            kind: NodeKindTag::Action,
            action: Some(phase.action.clone()),
            input_template: Some(input_template),
            on_error: None,
            max_attempts: None,
            timeout_ms: None,
            procedure_key: None,
            inputs: None,
            predicate: None,
            items: None,
            max_iterations: None,
            gate_kind: None,
            scenario_keys: Vec::new(),
        },
    }
}

fn definition_from_nodes(nodes: Vec<Node>) -> Definition {
    let edges = nodes
        .windows(2)
        .map(|pair| Edge {
            from: pair[0].id.clone(),
            to: pair[1].id.clone(),
            when: None,
        })
        .collect();
    Definition {
        schema: SCHEMA_VERSION,
        nodes,
        edges,
    }
}

/// The run inputs the definition's templates read: the caller's per-phase map under `phases`.
pub fn run_inputs(phases: &BTreeMap<String, Value>) -> Value {
    json!({ "phases": phases })
}
