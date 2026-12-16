//! Blueprints — the `/studio` pane for the sixteen production blueprints (conveyor#2064 P6).
//!
//! `produce.blueprints` lists the committed set: key, title, family and the ordered phases with
//! the action each names. `produce.run` compiles one blueprint into a published workflow and
//! starts a run against a project, taking the caller's input per phase as run inputs.
//!
//! The pane is a list and a form, not a DAG editor: the phase order and each phase's action are
//! the blueprint's, and the caller supplies only the input. The project is a required UUID
//! because a run belongs to a project and there is no `projects.list` action to pick one from —
//! pasting an id is honest, inventing a selector is not. Every server refusal is shown verbatim.
//!
//! **Procedure-bound phases need a card.** A blueprint phase bound to a published procedure runs
//! as a procedure node, which starts its child procedure under the run and therefore needs a
//! card-scoped run; a card-less `produce.run` answers `produce.procedure_requires_card`. When the
//! pane gets that refusal it creates a card in the project's live lane through the existing
//! actions (`projects.get` → `boards.get` → `card_types.list` → `cards.create`) and retries the
//! same `produce.run` with `card_id`. Unbound blueprints keep the card-less path unchanged.

use std::collections::BTreeMap;

use leptos::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::api::{ApiError, InvokeOptions};
use crate::components::{Empty, ErrorPanel, Planned};
use crate::state::AppCtx;

/// One phase, as `produce.blueprints` returns it.
#[derive(Clone, Debug, Default, Deserialize)]
struct PhaseOut {
    #[serde(default)]
    id: String,
    #[serde(default)]
    action: String,
    /// The phase's committed params. An empty object means the caller supplies its input; a
    /// template reading `run.inputs.phases.<id>` also takes the caller's input (the document
    /// names the fields without pinning their values); literal params run verbatim and refuse a
    /// caller input.
    #[serde(default)]
    params: Value,
}

/// Whether a phase's committed params read the caller's own phase input through
/// `run.inputs.phases.<this phase id>`. Mirrors `params_templated` in `crates/produce/src/define.rs`.
fn params_templated(phase: &PhaseOut) -> bool {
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

/// Whether the caller must supply this phase's input: the committed params are empty, or they
/// read the caller's own phase input as a template (`crates/produce/src/define.rs: params_templated`).
fn needs_input(phase: &PhaseOut) -> bool {
    matches!(&phase.params, Value::Object(map) if map.is_empty()) || params_templated(phase)
}

/// One deliverable blueprint.
#[derive(Clone, Debug, Default, Deserialize)]
struct BlueprintOut {
    #[serde(default)]
    key: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    family: String,
    #[serde(default)]
    phases: Vec<PhaseOut>,
}

/// The committed set: the blueprints and any phase this build cannot resolve (empty today).
#[derive(Clone, Debug, Default, Deserialize)]
struct Catalogue {
    #[serde(default)]
    blueprints: Vec<BlueprintOut>,
    #[serde(default)]
    unresolved: Vec<Value>,
}

fn catalogue_from(output: Value) -> Result<Catalogue, ApiError> {
    serde_json::from_value(output)
        .map_err(|error| ApiError::Network(format!("produce.blueprints: {error}")))
}

/// The pre-filled input object: one `{}` per phase the caller must supply. A phase with literal
/// committed params is left out — the action refuses a caller input for it, so pre-filling one
/// would make the form's own default a guaranteed 422.
fn example_inputs(blueprint: &BlueprintOut) -> String {
    let mut inputs = BTreeMap::new();
    for phase in &blueprint.phases {
        if needs_input(phase) {
            inputs.insert(phase.id.clone(), json!({}));
        }
    }
    serde_json::to_string_pretty(&inputs).unwrap_or_else(|_| "{}".to_owned())
}

/// Parse the textarea as the `phases` object; a non-object is refused here, before the call.
fn parse_inputs(text: &str) -> Result<BTreeMap<String, Value>, String> {
    let value: Value = serde_json::from_str(text)
        .map_err(|error| format!("the phase inputs are not JSON: {error}"))?;
    let object = value
        .as_object()
        .ok_or_else(|| "the phase inputs must be a JSON object keyed by phase id".to_owned())?;
    Ok(object
        .iter()
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect())
}

/// Whether `produce.run` refused the call because a bound procedure phase needs a card-scoped run.
fn needs_card(error: &ApiError) -> bool {
    matches!(
        error,
        ApiError::Invalid { errors, .. }
            if errors
                .iter()
                .any(|field| field.code == "produce.procedure_requires_card")
    )
}

/// Create a card in the project's live lane and return its id, through existing actions only.
///
/// Prefers the board's active lane (else any live lane) and the `feature` card type when the
/// tenant has it, otherwise the first active type it lists.
async fn create_run_card(ctx: &AppCtx, project: &str, blueprint: &str) -> Result<String, ApiError> {
    let view = ctx
        .invoke(
            "projects.get",
            json!({ "id": project }),
            InvokeOptions::default(),
        )
        .await?;
    let board_id = view
        .output
        .get("boards")
        .and_then(Value::as_array)
        .and_then(|boards| boards.first())
        .and_then(|board| board.get("id"))
        .and_then(Value::as_str)
        .ok_or_else(|| {
            ApiError::Network("the project has no board to create a run card on".to_owned())
        })?
        .to_owned();
    let board = ctx
        .invoke(
            "boards.get",
            json!({ "id": board_id }),
            InvokeOptions::default(),
        )
        .await?;
    let lists = board
        .output
        .get("lists")
        .and_then(Value::as_array)
        .ok_or_else(|| ApiError::Network("boards.get returned no lanes".to_owned()))?;
    let list_id = lists
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .or_else(|| {
            lists
                .iter()
                .find(|row| row["list"]["kind"] != "archive" && row["list"]["kind"] != "done")
        })
        .and_then(|row| row["list"]["id"].as_str())
        .ok_or_else(|| {
            ApiError::Network("the project's board has no live lane for a run card".to_owned())
        })?
        .to_owned();
    let card_types = ctx
        .invoke("card_types.list", json!({}), InvokeOptions::default())
        .await?;
    let items = card_types
        .output
        .get("items")
        .and_then(Value::as_array)
        .ok_or_else(|| ApiError::Network("card_types.list returned no items".to_owned()))?;
    let card_type_code = items
        .iter()
        .find(|row| row["code"] == "feature")
        .or_else(|| items.first())
        .and_then(|row| row["code"].as_str())
        .ok_or_else(|| {
            ApiError::Network("the tenant has no active card type for a run card".to_owned())
        })?
        .to_owned();
    let created = ctx
        .invoke(
            "cards.create",
            json!({
                "board_id": board_id,
                "list_id": list_id,
                "name": format!("Blueprint run: {blueprint}"),
                "card_type_code": card_type_code,
            }),
            InvokeOptions::default(),
        )
        .await?;
    created
        .output
        .get("id")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| ApiError::Network("cards.create returned no card id".to_owned()))
}

#[component]
pub fn BlueprintsPane() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let refresh = RwSignal::new(0_u32);
    let project = RwSignal::new(String::new());
    let notice = RwSignal::new(Option::<String>::None);
    let started = RwSignal::new(Option::<String>::None);
    let busy = RwSignal::new(Option::<String>::None);
    // An edit per blueprint, keyed by the blueprint key. Absent means "the pre-filled default".
    let inputs = RwSignal::new(BTreeMap::<String, String>::new());

    let catalogue = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move {
            client
                .invoke("produce.blueprints", json!({}), InvokeOptions::default())
                .await
                .and_then(|invocation| catalogue_from(invocation.output))
        }
    });

    let start = Callback::new(move |key: String| {
        let Some(blueprint) = catalogue
            .get()
            .and_then(Result::ok)
            .and_then(|catalogue| catalogue.blueprints.into_iter().find(|row| row.key == key))
        else {
            notice.set(Some("the catalogue changed; reload the pane".to_owned()));
            return;
        };
        let project_value = project.get_untracked().trim().to_owned();
        if project_value.is_empty() {
            notice.set(Some(
                "a project id is required: a run belongs to a project".to_owned(),
            ));
            return;
        }
        let text = inputs
            .get_untracked()
            .get(&key)
            .cloned()
            .unwrap_or_else(|| example_inputs(&blueprint));
        let phases = match parse_inputs(&text) {
            Ok(phases) => phases,
            Err(message) => {
                notice.set(Some(message));
                return;
            }
        };
        started.set(None);
        busy.set(Some(key.clone()));
        let blueprint_key = blueprint.key.clone();
        let ctx = ctx;
        leptos::task::spawn_local(async move {
            let mut payload = json!({
                "blueprint": blueprint_key.clone(),
                "project_id": project_value.clone(),
                "phases": phases,
            });
            let mut result = ctx
                .invoke("produce.run", payload.clone(), InvokeOptions::default())
                .await;
            let refused_for_card = matches!(&result, Err(error) if needs_card(error));
            if refused_for_card {
                match create_run_card(&ctx, &project_value, &blueprint_key).await {
                    Ok(card_id) => {
                        payload["card_id"] = json!(card_id);
                        result = ctx
                            .invoke("produce.run", payload, InvokeOptions::default())
                            .await;
                    }
                    Err(card_error) => result = Err(card_error),
                }
            }
            busy.set(None);
            match result {
                Ok(invocation) => match invocation.output.get("id").and_then(|id| id.as_str()) {
                    Some(id) => {
                        notice.set(None);
                        started.set(Some(id.to_owned()));
                    }
                    None => notice.set(Some("produce.run returned no run id".to_owned())),
                },
                Err(error) => notice.set(Some(error.to_string())),
            }
        });
    });

    view! {
        {move || {
            if !ctx.has_action("produce.blueprints") {
                view! {
                    <Planned
                        title="Blueprints are not in this role's manifest".to_owned()
                        detail="produce.blueprints is not in this role's manifest, so this pane cannot list the production blueprints.".to_owned()
                    />
                }
                .into_any()
            } else {
                view! {
                    <section class="panel" data-testid="studio-blueprints">
                        <h2>"Production blueprints"</h2>
                        <p class="muted">
                            "The sixteen committed blueprints, in phase order. A run compiles one into a published workflow; you supply each phase's input. A procedure-bound blueprint runs on a card in the project; the pane creates one when needed."
                        </p>
                        <label class="field">
                            <span>"Project id (required)"</span>
                            <input
                                type="text"
                                class="mono"
                                placeholder="the project the run belongs to"
                                aria-label="Project id"
                                data-testid="studio-blueprints-project"
                                prop:value=move || project.get()
                                on:input=move |event| project.set(event_target_value(&event))
                            />
                        </label>
                        {move || notice.get().map(|message| view! {
                            <p class="notice" role="alert" data-testid="studio-blueprints-notice">{message}</p>
                        })}
                        {move || started.get().map(|id| {
                            let href = format!("/runs/{id}");
                            view! {
                                <p class="notice" role="status" data-testid="studio-blueprints-run">
                                    "Run started: "
                                    <a class="link" href=href>{id}</a>
                                </p>
                            }
                        })}
                        {move || match catalogue.get() {
                            None => view! { <p class="muted">"Loading the catalogue…"</p> }.into_any(),
                            Some(Err(error)) => view! {
                                <ErrorPanel
                                    error=error
                                    on_retry=Callback::new(move |_| refresh.update(|n| *n += 1))
                                />
                            }.into_any(),
                            Some(Ok(catalogue)) if catalogue.blueprints.is_empty() => view! {
                                <Empty message="The committed blueprint set is empty in this build.".to_owned()/>
                            }.into_any(),
                            Some(Ok(catalogue)) => {
                                let unresolved = catalogue.unresolved.len();
                                let rows = catalogue.blueprints.into_iter().map(|blueprint| {
                                    let key = blueprint.key.clone();
                                    let default_inputs = example_inputs(&blueprint);
                                    let phases = blueprint.phases.iter().map(|phase| view! {
                                        <li class="mono">
                                            {format!("{} → {}", phase.id, phase.action)}
                                        </li>
                                    }).collect_view();
                                    let input_key = key.clone();
                                    let input_default = default_inputs.clone();
                                    let edit_key = key.clone();
                                    let button_key = key.clone();
                                    let click_key = key.clone();
                                    let busy_key = key.clone();
                                    let can_start = ctx.has_action("produce.run");
                                    view! {
                                        <article class="panel" data-testid=format!("studio-blueprints-row-{key}")>
                                            <h3>{format!("{} — {}", blueprint.key, blueprint.title)}</h3>
                                            <p class="muted">{format!("{} family · {} phases", blueprint.family, blueprint.phases.len())}</p>
                                            <ol>{phases}</ol>
                                            <label class="field">
                                                <span>"Phase inputs (JSON object keyed by phase id)"</span>
                                                <textarea
                                                    class="mono"
                                                    rows="6"
                                                    aria-label=format!("Phase inputs for {}", key)
                                                    data-testid=format!("studio-blueprints-input-{key}")
                                                    prop:value=move || inputs.get().get(&input_key).cloned().unwrap_or_else(|| input_default.clone())
                                                    on:input=move |event| {
                                                        let value = event_target_value(&event);
                                                        let field = edit_key.clone();
                                                        inputs.update(|map| { map.insert(field, value); });
                                                    }
                                                ></textarea>
                                            </label>
                                            <button
                                                class="btn primary"
                                                data-testid=format!("studio-blueprints-start-{button_key}")
                                                disabled=move || !can_start || busy.get().as_deref() == Some(busy_key.as_str())
                                                on:click=move |_| start.run(click_key.clone())
                                            >
                                                "Start run"
                                            </button>
                                        </article>
                                    }
                                }).collect_view();
                                view! {
                                    {(unresolved > 0).then(|| view! {
                                        <p class="notice" role="alert" data-testid="studio-blueprints-unresolved">
                                            {format!("{unresolved} phase(s) name an action this build does not register; a run on that blueprint is refused by name.")}
                                        </p>
                                    })}
                                    {rows}
                                }.into_any()
                            }
                        }}
                    </section>
                }
                .into_any()
            }
        }}
    }
}
