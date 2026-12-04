//! The action sheet and the record sheet — one host, two kinds.
//!
//! `ActionSheet` renders an `actions.describe` request schema as typed controls (string, number,
//! boolean, enum, array, object, date-time), with a labelled JSON fallback that sends the same
//! payload. `RecordSheet` binds the same host to a record: it renders the record's title,
//! headline, version and available actions, reserves the pending-call and problem regions in one
//! fixed order on every route, and opens an action pre-bound to the record's id and version.
//!
//! The server is the authority: a `422` field error renders verbatim beside its field, a `412`
//! shows the version that was sent beside the version the server holds now, and every other
//! refusal is shown exactly as it came back.

use std::collections::{HashMap, HashSet};

use leptos::prelude::*;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use wasm_bindgen::JsCast;

use crate::api::{ActionSpec, ApiError, FieldError, InvokeOptions};
use crate::state::AppCtx;

/// A record an action is opened from: the schema properties its id answers to (a record's
/// actions do not all name the id the same way — `cards.claim` takes `card_id`, `cards.update`
/// takes `id`), and the version sent as `If-Match` for the records whose update requires the
/// precondition. Only properties the action's own schema declares are filled.
#[derive(Clone, Debug)]
pub struct RecordBinding {
    pub fields: Vec<(String, String)>,
    /// The record's version, read when the call is submitted — never captured at click time, so
    /// an action opened after a refetch sends the version the record holds now.
    pub version: Signal<Option<i64>>,
}

/// The manifest-filtered fallback for a record's available actions: the candidates the screen
/// knows the record kind offers, kept only when this role's manifest carries them.
///
/// `actions.available` (conveyor#1452) is the primary source; until it is delivered the manifest
/// is the contract this region reads, and a name the manifest does not carry is not rendered.
pub fn manifest_actions(ctx: &AppCtx, candidates: &[&str]) -> Vec<String> {
    candidates
        .iter()
        .filter(|name| ctx.has_action(name))
        .map(|name| (*name).to_owned())
        .collect()
}

/// The record's available actions: `actions.available` for the record kinds it serves (v1:
/// `card` only), and the manifest-filtered candidates when the action is absent or the kind is
/// not served yet (conveyor#1452).
pub async fn available_actions(
    ctx: AppCtx,
    kind: &str,
    id: &str,
    candidates: &[String],
) -> Vec<String> {
    if kind == "card" {
        let requested = ctx
            .invoke(
                "actions.available",
                json!({ "kind": kind, "id": id }),
                InvokeOptions::default(),
            )
            .await;
        if let Ok(invocation) = requested
            && let Some(actions) = invocation.output.get("actions").and_then(Value::as_array)
        {
            return actions
                .iter()
                .filter_map(|action| {
                    action
                        .get("name")
                        .and_then(Value::as_str)
                        .map(str::to_owned)
                })
                .collect();
        }
    }
    let candidates: Vec<&str> = candidates.iter().map(String::as_str).collect();
    manifest_actions(&ctx, &candidates)
}

#[derive(Clone, Debug, PartialEq)]
enum FieldKind {
    Text,
    Number,
    Bool,
    Select(Vec<String>),
    Date,
    Json,
}

/// The schema's field kind. `type` may be a string or an array including `null` (an `Option`);
/// an `enum` wins because its closed vocabulary is its control.
fn field_kind(prop: &Value) -> FieldKind {
    if let Some(values) = prop.get("enum").and_then(Value::as_array) {
        return FieldKind::Select(
            values
                .iter()
                .map(|value| {
                    value
                        .as_str()
                        .map(str::to_owned)
                        .unwrap_or_else(|| value.to_string())
                })
                .collect(),
        );
    }
    let type_name = match prop.get("type") {
        Some(Value::String(name)) => Some(name.as_str()),
        Some(Value::Array(names)) => names
            .iter()
            .filter_map(Value::as_str)
            .find(|name| *name != "null"),
        _ => None,
    };
    match type_name {
        Some("boolean") => FieldKind::Bool,
        Some("number") | Some("integer") => FieldKind::Number,
        Some("array") | Some("object") => FieldKind::Json,
        Some("string") if prop.get("format").and_then(Value::as_str) == Some("date-time") => {
            FieldKind::Date
        }
        _ => FieldKind::Text,
    }
}

fn label_of(key: &str, prop: &Value) -> String {
    prop.get("title")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .unwrap_or_else(|| key.to_owned())
}

fn required_keys(schema: &Value) -> HashSet<String> {
    schema
        .get("required")
        .and_then(Value::as_array)
        .map(|keys| {
            keys.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn property_map(schema: &Value) -> Map<String, Value> {
    schema
        .get("properties")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default()
}

/// Build the payload the form would send. Fails with the first named problem, so a required or
/// malformed field is reported before any call is made.
fn form_payload(
    spec: &ActionSpec,
    binding: Option<&RecordBinding>,
    texts: &HashMap<String, String>,
    bools: &HashMap<String, bool>,
    raw: &HashMap<String, String>,
) -> Result<Value, String> {
    let properties = property_map(&spec.input);
    let required = required_keys(&spec.input);
    let mut out = Map::new();
    if let Some(binding) = binding {
        for (field, id) in &binding.fields {
            if properties.contains_key(field) {
                out.insert(field.clone(), Value::String(id.clone()));
            }
        }
    }
    for (key, prop) in &properties {
        let is_required = required.contains(key);
        match field_kind(prop) {
            FieldKind::Bool => {
                let checked = bools.get(key).copied().unwrap_or(false);
                if is_required || checked {
                    out.insert(key.clone(), Value::Bool(checked));
                }
            }
            FieldKind::Number => {
                let text = texts.get(key).map(String::as_str).unwrap_or("").trim();
                if text.is_empty() {
                    if is_required {
                        return Err(format!("{key} is required"));
                    }
                } else if let Ok(integer) = text.parse::<i64>() {
                    out.insert(key.clone(), Value::from(integer));
                } else if let Ok(number) = text.parse::<f64>() {
                    out.insert(key.clone(), Value::from(number));
                } else {
                    return Err(format!("{key} must be a number"));
                }
            }
            FieldKind::Date => {
                let text = texts.get(key).map(String::as_str).unwrap_or("").trim();
                if text.is_empty() {
                    if is_required {
                        return Err(format!("{key} is required"));
                    }
                } else {
                    let parsed = chrono::NaiveDateTime::parse_from_str(text, "%Y-%m-%dT%H:%M:%S")
                        .or_else(|_| chrono::NaiveDateTime::parse_from_str(text, "%Y-%m-%dT%H:%M"))
                        .map_err(|_| {
                            format!("{key} must be a date and time (YYYY-MM-DDTHH:MM:SS)")
                        })?;
                    out.insert(
                        key.clone(),
                        Value::String(
                            parsed
                                .and_utc()
                                .to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
                        ),
                    );
                }
            }
            FieldKind::Json => {
                let text = raw.get(key).map(String::as_str).unwrap_or("").trim();
                if text.is_empty() {
                    if is_required {
                        return Err(format!("{key} is required"));
                    }
                } else {
                    let parsed: Value = serde_json::from_str(text)
                        .map_err(|error| format!("{key}: invalid JSON ({error})"))?;
                    out.insert(key.clone(), parsed);
                }
            }
            FieldKind::Select(_) | FieldKind::Text => {
                let text = texts.get(key).cloned().unwrap_or_default();
                if text.trim().is_empty() {
                    if is_required {
                        return Err(format!("{key} is required"));
                    }
                } else {
                    out.insert(key.clone(), Value::String(text));
                }
            }
        }
    }
    Ok(Value::Object(out))
}

fn pretty(value: &Value) -> String {
    serde_json::to_string_pretty(value).unwrap_or_else(|_| "{}".to_owned())
}

fn details_open(event: &web_sys::Event) -> bool {
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::HtmlDetailsElement>().ok())
        .map(|details| details.open())
        .unwrap_or(false)
}

/// The tenant's policy for one action, as `approval_policies.get` answers it.
#[derive(Clone, Debug, Deserialize)]
struct ApprovalPolicy {
    #[serde(default)]
    action: String,
    #[serde(default)]
    approval: String,
    #[serde(default)]
    self_approval: String,
    #[serde(default)]
    approver_kind: String,
    #[serde(default)]
    required_decisions: u16,
}

/// One action's sheet: the typed form, the effect/confirm/policy line for a destructive action,
/// the approval-id requirement, and the JSON fallback.
#[component]
pub fn ActionSheet(
    action: String,
    // Required `Option` props, not `#[prop(optional)]`: the record sheet passes its own
    // `Option` through unchanged, and an optional prop would demand the inner value.
    binding: Option<RecordBinding>,
    on_refresh: Option<Callback<()>>,
    /// A refusal reported to the record that opened the sheet, so the record's problem region
    /// shows the server's sentence verbatim while the record stays displayed.
    #[prop(optional)]
    on_problem: Option<Callback<String>>,
    on_close: Callback<()>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let spec = RwSignal::new(None::<Result<ActionSpec, String>>);
    let policy = RwSignal::new(None::<Result<ApprovalPolicy, String>>);
    let texts = RwSignal::new(HashMap::<String, String>::new());
    let bools = RwSignal::new(HashMap::<String, bool>::new());
    let raw = RwSignal::new(HashMap::<String, String>::new());
    let fallback_text = RwSignal::new(String::new());
    let use_fallback = RwSignal::new(false);
    let field_errors = RwSignal::new(Vec::<FieldError>::new());
    let problem = RwSignal::new(None::<String>);
    let result = RwSignal::new(None::<String>);
    let approval_id = RwSignal::new(String::new());
    let busy = RwSignal::new(false);

    {
        let action = action.clone();
        let client = ctx.client();
        Effect::new(move |_| {
            let action = action.clone();
            let client = client.clone();
            leptos::task::spawn_local(async move {
                let loaded = match client.describe(&action).await {
                    Ok(spec) => {
                        if spec.effect == "destructive" {
                            // The policy is part of the control: an unset policy answers with the
                            // strict default, never with "no policy" (approval_policies.get).
                            let outcome = client
                                .invoke(
                                    "approval_policies.get",
                                    json!({ "action": action.clone() }),
                                    InvokeOptions::default(),
                                )
                                .await
                                .and_then(|invocation| {
                                    serde_json::from_value::<ApprovalPolicy>(invocation.output)
                                        .map_err(|error| {
                                            ApiError::Network(format!("policy: {error}"))
                                        })
                                })
                                .map_err(|error| error.to_string());
                            policy.set(Some(outcome));
                        }
                        Ok(spec)
                    }
                    Err(error) => Err(error.to_string()),
                };
                spec.set(Some(loaded));
            });
        });
    }

    let submit = {
        let action = action.clone();
        let binding = binding.clone();
        Callback::new(move |_: ()| {
            let Some(Ok(spec_value)) = spec.get_untracked() else {
                return;
            };
            let payload = if use_fallback.get_untracked() {
                match serde_json::from_str::<Value>(&fallback_text.get_untracked()) {
                    Ok(value @ Value::Object(_)) => Ok(value),
                    Ok(_) => Err("the JSON fallback must be an object".to_owned()),
                    Err(error) => Err(format!("invalid JSON: {error}")),
                }
            } else {
                form_payload(
                    &spec_value,
                    binding.as_ref(),
                    &texts.get_untracked(),
                    &bools.get_untracked(),
                    &raw.get_untracked(),
                )
            };
            let payload = match payload {
                Ok(payload) => payload,
                Err(message) => {
                    problem.set(Some(message));
                    return;
                }
            };
            if spec_value.effect == "destructive" && approval_id.get_untracked().trim().is_empty() {
                problem.set(Some(
                    "a destructive action needs an approval id before it can be sent".to_owned(),
                ));
                return;
            }
            field_errors.set(Vec::new());
            problem.set(None);
            result.set(Some("invoking…".to_owned()));
            busy.set(true);
            let ctx = ctx;
            let action = action.clone();
            let sent_version = binding
                .as_ref()
                .and_then(|binding| binding.version.get_untracked());
            let approval = approval_id.get_untracked();
            leptos::task::spawn_local(async move {
                let outcome = ctx
                    .invoke(
                        &action,
                        payload,
                        InvokeOptions {
                            if_match: sent_version,
                            idempotency_key: None,
                            approval_id: (!approval.trim().is_empty()).then(|| approval.clone()),
                        },
                    )
                    .await;
                busy.set(false);
                match outcome {
                    Ok(invocation) => {
                        result.set(Some(format!(
                            "ok · request {}",
                            invocation.request_id.unwrap_or_else(|| "—".to_owned())
                        )));
                    }
                    Err(ApiError::Invalid { detail, errors }) => {
                        result.set(None);
                        field_errors.set(errors);
                        if let Some(on_problem) = on_problem {
                            on_problem.run(detail.clone());
                        }
                        problem.set(Some(detail));
                    }
                    Err(ApiError::Precondition { detail, current }) => {
                        result.set(None);
                        // Both versions, named: the one this sheet sent and the one the server
                        // holds now. The record is refetched so the next attempt starts current.
                        let current = current
                            .map(|value| {
                                value
                                    .as_i64()
                                    .map(|version| version.to_string())
                                    .unwrap_or_else(|| value.to_string())
                            })
                            .unwrap_or_else(|| "unknown".to_owned());
                        problem.set(Some(format!(
                            "sent version {} · server now at {current} · {detail}",
                            sent_version
                                .map(|version| version.to_string())
                                .unwrap_or_else(|| "—".to_owned())
                        )));
                        if let Some(on_problem) = on_problem {
                            on_problem.run(detail);
                        }
                        if let Some(refresh) = on_refresh {
                            refresh.run(());
                        }
                    }
                    Err(error) => {
                        result.set(None);
                        let text = error.to_string();
                        if let Some(on_problem) = on_problem {
                            on_problem.run(text.clone());
                        }
                        problem.set(Some(text));
                    }
                }
            });
        })
    };

    let request_approval = {
        let action = action.clone();
        let binding = binding.clone();
        Callback::new(move |_: ()| {
            let Some(Ok(spec_value)) = spec.get_untracked() else {
                return;
            };
            let payload = if use_fallback.get_untracked() {
                serde_json::from_str::<Value>(&fallback_text.get_untracked())
                    .map_err(|error| format!("invalid JSON: {error}"))
            } else {
                form_payload(
                    &spec_value,
                    binding.as_ref(),
                    &texts.get_untracked(),
                    &bools.get_untracked(),
                    &raw.get_untracked(),
                )
            };
            let Ok(payload) = payload else {
                problem.set(Some(
                    "fill the form before requesting an approval".to_owned(),
                ));
                return;
            };
            let ctx = ctx;
            let action = action.clone();
            let request = json!({
                "gate": action.clone(),
                "kind": "action",
                "action": action.clone(),
                "input": payload,
                "proposed_input": payload,
                "description": format!("{action} from the action sheet"),
            });
            leptos::task::spawn_local(async move {
                match ctx
                    .invoke("approvals.request", request, InvokeOptions::default())
                    .await
                {
                    Ok(invocation) => match invocation
                        .output
                        .get("id")
                        .and_then(Value::as_str)
                        .map(str::to_owned)
                    {
                        Some(id) => {
                            approval_id.set(id.clone());
                            result.set(Some(format!("approval {id} requested")));
                        }
                        None => problem.set(Some("the approval response carried no id".to_owned())),
                    },
                    Err(error) => problem.set(Some(error.to_string())),
                }
            });
        })
    };

    let schema_view = move || match spec.get() {
        None => view! { <p class="muted">"Reading the action's contract…"</p> }.into_any(),
        Some(Err(error)) => view! { <p class="problem" role="alert">{error}</p> }.into_any(),
        Some(Ok(spec_value)) => {
            let properties = property_map(&spec_value.input);
            let required = required_keys(&spec_value.input);
            let destructive = spec_value.effect == "destructive";
            let confirm = spec_value.confirm.clone();
            let fields = properties
                .iter()
                .map(|(key, prop)| {
                    let key = key.clone();
                    let key_error = key.clone();
                    let kind = field_kind(prop);
                    let label = label_of(&key, prop);
                    let is_required = required.contains(&key);
                    let field_error = move || {
                        field_errors
                            .get()
                            .into_iter()
                            .find(|error| error.field == key_error)
                            .map(|error| {
                                view! {
                                    <p class="field-error" role="alert">{error.detail}</p>
                                }
                            })
                    };
                    let key_input = key.clone();
                    let key_bool = key.clone();
                    let key_raw = key.clone();
                    // The reading closure and the writing closure each capture their own copy:
                    // two `move` closures cannot both own the same key.
                    let key_input_read = key_input.clone();
                    let key_bool_read = key_bool.clone();
                    let key_raw_read = key_raw.clone();
                    let control = match kind {
                        FieldKind::Bool => view! {
                            <input
                                type="checkbox"
                                prop:checked=move || {
                                    bools.get().get(&key_bool_read).copied().unwrap_or(false)
                                }
                                on:change=move |event| {
                                    let checked = event_target_checked(&event);
                                    let key = key_bool.clone();
                                    bools.update(|map| {
                                        map.insert(key, checked);
                                    });
                                }
                            />
                        }
                        .into_any(),
                        FieldKind::Number => view! {
                            <input
                                type="number"
                                prop:value=move || {
                                    texts.get().get(&key_input_read).cloned().unwrap_or_default()
                                }
                                on:input=move |event| {
                                    let value = event_target_value(&event);
                                    let key = key_input.clone();
                                    texts.update(|map| {
                                        map.insert(key, value);
                                    });
                                }
                            />
                        }
                        .into_any(),
                        FieldKind::Date => view! {
                            <input
                                type="datetime-local"
                                prop:value=move || {
                                    texts.get().get(&key_input_read).cloned().unwrap_or_default()
                                }
                                on:input=move |event| {
                                    let value = event_target_value(&event);
                                    let key = key_input.clone();
                                    texts.update(|map| {
                                        map.insert(key, value);
                                    });
                                }
                            />
                        }
                        .into_any(),
                        FieldKind::Select(options) => {
                            let key_select = key.clone();
                            let key_select_read = key_select.clone();
                            view! {
                                <select
                                    prop:value=move || {
                                        texts.get().get(&key_select_read).cloned().unwrap_or_default()
                                    }
                                    on:change=move |event| {
                                        let value = event_target_value(&event);
                                        let key = key_select.clone();
                                        texts.update(|map| {
                                            map.insert(key, value);
                                        });
                                    }
                                >
                                    <option value="">"choose…"</option>
                                    {options
                                        .into_iter()
                                        .map(|option| {
                                            let value = option.clone();
                                            view! { <option value=value.clone()>{option}</option> }
                                        })
                                        .collect_view()}
                                </select>
                            }
                            .into_any()
                        }
                        FieldKind::Json => view! {
                            <textarea
                                class="mono"
                                placeholder="JSON for this field"
                                prop:value=move || {
                                    raw.get().get(&key_raw_read).cloned().unwrap_or_default()
                                }
                                on:input=move |event| {
                                    let value = event_target_value(&event);
                                    let key = key_raw.clone();
                                    raw.update(|map| {
                                        map.insert(key, value);
                                    });
                                }
                            ></textarea>
                        }
                        .into_any(),
                        FieldKind::Text => view! {
                            <input
                                type="text"
                                prop:value=move || {
                                    texts.get().get(&key_input_read).cloned().unwrap_or_default()
                                }
                                on:input=move |event| {
                                    let value = event_target_value(&event);
                                    let key = key_input.clone();
                                    texts.update(|map| {
                                        map.insert(key, value);
                                    });
                                }
                            />
                        }
                        .into_any(),
                    };
                    view! {
                        <label class="form-row">
                            <span class="label">
                                {label}
                                {is_required.then(|| view! {
                                    <span class="required" title="required">" *"</span>
                                })}
                            </span>
                            {control}
                            {field_error}
                        </label>
                    }
                })
                .collect_view();
            let binding_line = binding.clone().map(|binding| {
                let (field, id) = binding
                    .fields
                    .first()
                    .cloned()
                    .unwrap_or_else(|| ("—".to_owned(), "—".to_owned()));
                let version = binding.version;
                view! {
                    <p class="muted" data-testid="sheet-binding">
                        "bound to this record: "
                        <span class="mono">{field}</span>
                        " · "
                        <span class="mono">{id}</span>
                        {move || version.get().map(|version| view! {
                            <span>" · v"{version}</span>
                        })}
                    </p>
                }
            });
            let destructive_line = destructive.then(|| {
                view! {
                    <p class="sheet-effect" data-testid="sheet-effect">
                        <span class="pill bad">"destructive"</span>
                        " · confirm "
                        <span class="mono">{confirm.clone()}</span>
                        {move || policy.get().map(|policy| match policy {
                            Ok(policy) => {
                                let line = format!(
                                    " · policy {} · self-approval {} · approver {}",
                                    policy.approval, policy.self_approval, policy.approver_kind
                                );
                                view! { <span data-testid="sheet-policy">{line}</span> }
                                    .into_any()
                            }
                            Err(error) => view! {
                                <span class="problem" role="alert">
                                    {format!(" · policy: {error}")}
                                </span>
                            }
                            .into_any(),
                        })}
                    </p>
                }
            });
            let binding_toggle = binding.clone();
            let approval_row = destructive.then(|| {
                view! {
                    <div class="form-row" data-testid="sheet-approval">
                        <span class="label">"approval id"<span class="required">" *"</span></span>
                        <input
                            type="text"
                            placeholder="paste an approved approval id, or request one"
                            prop:value=move || approval_id.get()
                            on:input=move |event| approval_id.set(event_target_value(&event))
                        />
                        <button class="btn" on:click=move |_| request_approval.run(())>
                            "Request approval"
                        </button>
                    </div>
                }
            });
            view! {
                <div class="palette-action sheet-body" data-testid="action-sheet">
                    <h3>{spec_value.name.clone()}</h3>
                    {binding_line}
                    {destructive_line}
                    {approval_row}
                    <div class="form sheet-form">{fields}</div>
                    <details
                        class="sheet-fallback"
                        data-testid="sheet-fallback"
                        on:toggle=move |event| {
                            if details_open(&event) {
                                let payload = spec.get_untracked().and_then(|loaded| {
                                    loaded.ok().and_then(|spec| {
                                        form_payload(
                                            &spec,
                                            binding_toggle.as_ref(),
                                            &texts.get_untracked(),
                                            &bools.get_untracked(),
                                            &raw.get_untracked(),
                                        )
                                        .ok()
                                    })
                                });
                                fallback_text
                                    .set(pretty(&payload.unwrap_or_else(|| json!({}))));
                                use_fallback.set(true);
                            }
                        }
                    >
                        <summary>"JSON fallback"</summary>
                        <textarea
                            class="mono"
                            prop:value=move || fallback_text.get()
                            on:input=move |event| {
                                use_fallback.set(true);
                                fallback_text.set(event_target_value(&event));
                            }
                        ></textarea>
                    </details>
                    <div class="palette-actions">
                        <button class="btn" on:click=move |_| on_close.run(())>"Close"</button>
                        <button
                            class="btn primary"
                            disabled=move || {
                                busy.get()
                                    || (destructive && approval_id.get().trim().is_empty())
                            }
                            on:click=move |_| submit.run(())
                        >
                            "Invoke"
                        </button>
                    </div>
                    {move || result.get().map(|message| view! {
                        <p class="palette-result mono" role="status">{message}</p>
                    })}
                    {move || problem.get().map(|message| view! {
                        <p class="problem" role="alert">{message}</p>
                    })}
                </div>
            }
            .into_any()
        }
    };

    view! { {schema_view} }
}

/// One record-sheet kind of the same host: the record's head, version, available actions, and
/// the pending-call and problem regions — reserved, in that order, on every route that adopts it.
#[component]
pub fn RecordSheet(
    #[prop(into)] title: Signal<String>,
    #[prop(into)] headline: Signal<String>,
    #[prop(optional, into)] version: Signal<Option<i64>>,
    #[prop(optional)] record: Option<RecordBinding>,
    /// The record kind `actions.available` is asked about (v1 serves `card`); other kinds use
    /// the manifest-filtered `actions` list.
    #[prop(optional)]
    kind: Option<String>,
    #[prop(optional)] actions: Vec<String>,
    #[prop(optional)] pending: Option<Signal<Option<String>>>,
    #[prop(optional)] problem: Option<Signal<Option<String>>>,
    #[prop(optional)] on_refresh: Option<Callback<()>>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let open_action = RwSignal::new(None::<String>);
    // The refusal an action opened from this sheet was answered with. It renders in the same
    // reserved problem region the screen's own problems use, verbatim.
    let refusal = RwSignal::new(None::<String>);
    let report_refusal = Callback::new(move |text: String| refusal.set(Some(text)));
    let record = record.clone();
    let available = RwSignal::new(actions);
    if let (Some(kind), Some(binding)) = (kind.clone(), record.clone()) {
        let candidates = available.get_untracked();
        Effect::new(move |_| {
            let id = binding
                .fields
                .first()
                .map(|(_, id)| id.clone())
                .unwrap_or_default();
            let kind = kind.clone();
            let candidates = candidates.clone();
            let signals = available;
            leptos::task::spawn_local(async move {
                signals.set(available_actions(ctx, &kind, &id, &candidates).await);
            });
        });
    }
    let available_view = move || {
        available
            .get()
            .into_iter()
            .map(|name| {
                let label = name.clone();
                view! {
                    <button
                        class="btn small"
                        data-testid="record-action"
                        on:click=move |_| open_action.set(Some(name.clone()))
                    >
                        {label}
                    </button>
                }
            })
            .collect_view()
    };
    let close_sheet = Callback::new(move |_| open_action.set(None));
    view! {
        <header class="screen-head record-sheet">
            <div class="record-head">
                <h1 data-testid="record-title">{move || title.get()}</h1>
                <p class="muted" data-testid="record-headline">{move || headline.get()}</p>
                {move || version.get().map(|version| view! {
                    <p class="muted record-version" data-testid="record-version">"v"{version}</p>
                })}
            </div>
            <div class="actions record-actions">{available_view}</div>
        </header>
        <section class="record-pending" data-testid="record-pending" role="status">
            {move || pending.and_then(|pending| pending.get())}
        </section>
        <section class="record-problem problem" data-testid="record-problem" role="alert">
            {move || {
                refusal
                    .get()
                    .or_else(|| problem.and_then(|problem| problem.get()))
            }}
        </section>
        {children.map(|children| children())}
        {move || open_action.get().map(|name| view! {
            <div class="palette-backdrop" on:click=move |_| open_action.set(None)>
                <div class="palette sheet-modal" on:click=move |event| event.stop_propagation()>
                    <ActionSheet
                        action=name
                        binding=record.clone()
                        on_refresh=on_refresh
                        on_problem=report_refusal
                        on_close=close_sheet
                    />
                </div>
            </div>
        })}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(input: Value) -> ActionSpec {
        serde_json::from_value(json!({
            "name": "e2e.action",
            "version": 1,
            "kind": "internal",
            "effect": "write",
            "confirm": "none",
            "tenancy": "tenant",
            "input": input,
            "output": {},
        }))
        .expect("the test schema is a valid ActionSpec")
    }

    #[test]
    fn every_schema_field_kind_has_its_control() {
        assert_eq!(field_kind(&json!({"type": "string"})), FieldKind::Text);
        assert_eq!(
            field_kind(&json!({"type": "string", "format": "date-time"})),
            FieldKind::Date
        );
        assert_eq!(field_kind(&json!({"type": "number"})), FieldKind::Number);
        assert_eq!(field_kind(&json!({"type": "integer"})), FieldKind::Number);
        assert_eq!(field_kind(&json!({"type": "boolean"})), FieldKind::Bool);
        assert_eq!(
            field_kind(&json!({"type": "string", "enum": ["a", "b"]})),
            FieldKind::Select(vec!["a".to_owned(), "b".to_owned()])
        );
        assert_eq!(
            field_kind(&json!({"type": "array", "items": {"type": "string"}})),
            FieldKind::Json
        );
        assert_eq!(field_kind(&json!({"type": "object"})), FieldKind::Json);
        // An Option: `type` is an array and `null` is dropped, never its own control.
        assert_eq!(
            field_kind(&json!({"type": ["string", "null"]})),
            FieldKind::Text
        );
    }

    #[test]
    fn the_payload_binds_only_the_fields_the_action_declares() {
        let spec = spec(json!({
            "type": "object",
            "properties": {
                "id": {"type": "string"},
                "card_id": {"type": "string"},
                "name": {"type": "string"},
            },
            "required": ["id", "name"],
        }));
        let binding = RecordBinding {
            fields: vec![
                ("id".to_owned(), "c-1".to_owned()),
                ("run_id".to_owned(), "c-1".to_owned()),
                ("card_id".to_owned(), "c-1".to_owned()),
            ],
            version: Signal::stored(None::<i64>),
        };
        let mut texts = HashMap::new();
        texts.insert("name".to_owned(), "renamed".to_owned());
        let payload = form_payload(
            &spec,
            Some(&binding),
            &texts,
            &HashMap::new(),
            &HashMap::new(),
        )
        .expect("a complete form builds a payload");
        let object = payload.as_object().expect("the payload is an object");
        assert_eq!(object.get("id").and_then(Value::as_str), Some("c-1"));
        assert_eq!(object.get("card_id").and_then(Value::as_str), Some("c-1"));
        // The schema does not declare `run_id`; injecting it would be refused by the server.
        assert!(object.get("run_id").is_none());
        assert_eq!(object.get("name").and_then(Value::as_str), Some("renamed"));
    }

    #[test]
    fn typed_fields_build_typed_json() {
        let spec = spec(json!({
            "type": "object",
            "properties": {
                "count": {"type": "integer"},
                "flag": {"type": "boolean"},
                "when": {"type": "string", "format": "date-time"},
                "items": {"type": "array", "items": {"type": "string"}},
                "extra": {"type": "object"},
            },
        }));
        let mut texts = HashMap::new();
        texts.insert("count".to_owned(), "3".to_owned());
        texts.insert("when".to_owned(), "2026-12-04T10:30:00".to_owned());
        let mut bools = HashMap::new();
        bools.insert("flag".to_owned(), true);
        let mut raw = HashMap::new();
        raw.insert("items".to_owned(), r#"["a","b"]"#.to_owned());
        raw.insert("extra".to_owned(), r#"{"k":1}"#.to_owned());
        let payload = form_payload(&spec, None, &texts, &bools, &raw).expect("typed payload");
        let object = payload.as_object().expect("object");
        assert_eq!(object.get("count").and_then(Value::as_i64), Some(3));
        assert_eq!(object.get("flag").and_then(Value::as_bool), Some(true));
        assert_eq!(
            object.get("when").and_then(Value::as_str),
            Some("2026-12-04T10:30:00Z")
        );
        assert_eq!(object.get("items"), Some(&json!(["a", "b"])));
        assert_eq!(object.get("extra"), Some(&json!({"k": 1})));
    }

    #[test]
    fn a_missing_required_field_is_named_before_any_call() {
        let spec = spec(json!({
            "type": "object",
            "properties": {"name": {"type": "string"}},
            "required": ["name"],
        }));
        let error = form_payload(
            &spec,
            None,
            &HashMap::new(),
            &HashMap::new(),
            &HashMap::new(),
        )
        .expect_err("an empty required field is refused");
        assert_eq!(error, "name is required");
    }
}
