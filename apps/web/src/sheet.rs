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

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};

use leptos::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};
use wasm_bindgen::JsCast;

use crate::api::{ApiError, FieldError, InvokeOptions};
use crate::components::StatusPill;
use crate::picker::RecordPicker;
use crate::record_picker::{Control, Group, form_plan, presentation};
pub use crate::schema::RecordBinding;
use crate::schema::{ActionSpec, FieldKind, form_payload, required_keys};
use crate::state::AppCtx;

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

/// A per-sheet dialog title id, so two mounted sheets never share an `aria-labelledby` target.
static NEXT_SHEET_ID: AtomicUsize = AtomicUsize::new(0);

/// The controls a modal sheet's Tab trap cycles. Hidden controls (a closed fallback's textarea)
/// are filtered by `offset_parent` in [`sheet_focusables`].
const SHEET_FOCUSABLE: &str = "a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex=\"-1\"])";

fn same_node(active: &web_sys::Element, target: &web_sys::Element) -> bool {
    let active: &web_sys::Node = active.unchecked_ref();
    let target: &web_sys::Node = target.unchecked_ref();
    active.is_same_node(Some(target))
}

fn sheet_focusables(dialog: &web_sys::Element) -> Vec<web_sys::HtmlElement> {
    let Ok(nodes) = dialog.query_selector_all(SHEET_FOCUSABLE) else {
        return Vec::new();
    };
    let mut focusable = Vec::new();
    for index in 0..nodes.length() {
        let Some(node) = nodes.item(index) else {
            continue;
        };
        let Some(element) = node.dyn_ref::<web_sys::HtmlElement>() else {
            continue;
        };
        if element.offset_parent().is_some() {
            focusable.push(element.clone());
        }
    }
    focusable
}

/// Move focus into the sheet: its first visible focusable control, else the dialog element
/// itself (which is `tabindex="-1"` and therefore still inside the dialog).
fn focus_into_sheet(dialog: &web_sys::Element) {
    if let Some(first) = sheet_focusables(dialog).into_iter().next() {
        let _ = first.focus();
    } else if let Some(dialog) = dialog.dyn_ref::<web_sys::HtmlElement>() {
        let _ = dialog.focus();
    }
}

/// The tenant's policy for one action, as `approval_policies.get` answers it.
#[derive(Clone, Debug, Deserialize)]
struct ApprovalPolicy {
    #[serde(default)]
    #[allow(dead_code)]
    action: String,
    #[serde(default)]
    approval: String,
    #[serde(default)]
    self_approval: String,
    #[serde(default)]
    approver_kind: String,
    #[serde(default)]
    #[allow(dead_code)]
    required_decisions: u16,
}

/// The server's sentence, without the client's classification prefix. The record's problem
/// region renders exactly what the server answered.
fn refusal_text(error: &ApiError) -> String {
    match error {
        ApiError::Forbidden(detail) | ApiError::NotFound(detail) | ApiError::Conflict(detail) => {
            detail.clone()
        }
        ApiError::Server { detail, .. } => detail.clone(),
        other => other.to_string(),
    }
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

    // A sheet is a modal dialog (GEMBA-WALK-SPEC §8): focus enters it on open, Tab stays inside,
    // Escape closes, and closing returns focus to the opener that was focused before the mount.
    let dialog_ref = NodeRef::<leptos::html::Div>::new();
    let opener = StoredValue::new_local(None::<web_sys::Element>);
    let title_id = format!(
        "action-sheet-title-{}",
        NEXT_SHEET_ID.fetch_add(1, Ordering::Relaxed)
    );

    Effect::new(move |_| {
        let Some(dialog) = dialog_ref.get() else {
            return;
        };
        let dialog: &web_sys::Element = dialog.unchecked_ref();
        let active = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.active_element());
        // Read reactively so the effect runs again when the action's contract resolves.
        let loaded = spec.with(|entry| entry.is_some());
        let first_open = opener.get_value().is_none();
        if first_open {
            if let Some(active) = active.as_ref()
                && !same_node(active, dialog)
                && !dialog
                    .unchecked_ref::<web_sys::Node>()
                    .contains(Some(active.unchecked_ref::<web_sys::Node>()))
            {
                opener.set_value(Some(active.clone()));
            }
            focus_into_sheet(dialog);
        } else if loaded
            && active
                .as_ref()
                .is_some_and(|active| same_node(active, dialog))
        {
            // The contract resolved after the mount: move from the dialog host to its first
            // control (the walk's sheet starts at its first field too), unless the operator
            // has already moved focus themselves.
            focus_into_sheet(dialog);
        }
    });

    on_cleanup(move || {
        let previous = opener.get_value();
        if let Some(previous) = previous
            && previous.unchecked_ref::<web_sys::Node>().is_connected()
            && let Some(previous) = previous.dyn_ref::<web_sys::HtmlElement>()
        {
            let _ = previous.focus();
        }
    });

    // The words of this form; an action without its own keeps the generic ones.
    let words = presentation(&action);
    let picker_prefix = title_id.clone();
    let title_action = action.clone();
    let title_text = move || {
        if let Some(words) = words {
            return words.title.to_owned();
        }
        spec.get()
            .and_then(|loaded| loaded.ok())
            .map(|loaded| loaded.name)
            .unwrap_or_else(|| title_action.clone())
    };

    let on_keydown = move |event: web_sys::KeyboardEvent| match event.key().as_str() {
        "Escape" => {
            event.prevent_default();
            on_close.run(());
        }
        "Tab" => {
            let Some(dialog) = dialog_ref.get() else {
                return;
            };
            let dialog: &web_sys::Element = dialog.unchecked_ref();
            let focusable = sheet_focusables(dialog);
            if focusable.is_empty() {
                event.prevent_default();
                if let Some(dialog) = dialog.dyn_ref::<web_sys::HtmlElement>() {
                    let _ = dialog.focus();
                }
                return;
            }
            let active = web_sys::window()
                .and_then(|window| window.document())
                .and_then(|document| document.active_element());
            let inside = active.as_ref().is_some_and(|active| {
                dialog
                    .unchecked_ref::<web_sys::Node>()
                    .contains(Some(active.unchecked_ref::<web_sys::Node>()))
            });
            let first = &focusable[0];
            let last = &focusable[focusable.len() - 1];
            let active_is = |target: &web_sys::HtmlElement| {
                active.as_ref().is_some_and(|active| {
                    same_node(active, target.unchecked_ref::<web_sys::Element>())
                })
            };
            if !inside {
                event.prevent_default();
                let _ = first.focus();
            } else if event.shift_key() && active_is(first) {
                event.prevent_default();
                let _ = last.focus();
            } else if !event.shift_key() && active_is(last) {
                event.prevent_default();
                let _ = first.focus();
            }
        }
        _ => {}
    };

    {
        let action = action.clone();
        let client = ctx.client();
        Effect::new(move |_| {
            let action = action.clone();
            let client = client.clone();
            leptos::task::spawn_local(async move {
                // A contract read that never answers names its deadline rather than leaving the
                // operator on "Reading the action's contract…" (measured 2026-12-12: a stalled
                // describe held a publish sheet for the whole 60 s test timeout).
                match client
                    .describe_within(&action, Some(crate::api::DESCRIBE_TIMEOUT_MS))
                    .await
                {
                    Ok(spec_value) => {
                        // The form renders from the contract; the destructive action's policy
                        // read completes beside it, so a slow policy cannot hide the form.
                        let destructive = spec_value.effect == "destructive";
                        spec.set(Some(Ok(spec_value)));
                        if destructive {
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
                    }
                    Err(error) => spec.set(Some(Err(error.to_string()))),
                }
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
                let bound: Vec<(String, String)> = binding
                    .as_ref()
                    .map(|binding| binding.fields.clone())
                    .unwrap_or_default();
                form_payload(
                    &spec_value,
                    &bound,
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
                            // The client mints a fresh key from the manifest rule when the
                            // action is not idempotent (conveyor#2723); the sheet invents none.
                            idempotency_key: None,
                            approval_id: (!approval.trim().is_empty()).then(|| approval.clone()),
                        },
                    )
                    .await;
                busy.set(false);
                match outcome {
                    Ok(invocation) => {
                        result.set(Some(match words {
                            Some(words) => words.done.to_owned(),
                            None => format!(
                                "ok · request {}",
                                invocation.request_id.unwrap_or_else(|| "—".to_owned())
                            ),
                        }));
                        // The write landed: the opener refetches, so a revision, a request or a
                        // gate state that the server just changed is visible without a reload.
                        if let Some(refresh) = on_refresh {
                            refresh.run(());
                        }
                    }
                    Err(ApiError::Invalid { detail, errors }) => {
                        result.set(None);
                        // The API's top-level detail is generic ("the input does not match
                        // the action schema"); the server's specific refusal is in each field
                        // error, including a bound field the form does not render. The
                        // problem region carries both, so the sentence stays verbatim.
                        let sentence = if errors.is_empty() {
                            detail
                        } else {
                            format!(
                                "{detail} · {}",
                                errors
                                    .iter()
                                    .map(|error| format!("{}: {}", error.field, error.detail))
                                    .collect::<Vec<_>>()
                                    .join(" · ")
                            )
                        };
                        field_errors.set(errors);
                        if let Some(on_problem) = on_problem {
                            on_problem.run(sentence.clone());
                        }
                        problem.set(Some(sentence));
                    }
                    Err(ApiError::Precondition { detail, current }) => {
                        result.set(None);
                        // Both versions, named: the one this sheet sent and the one the server
                        // holds now. The record is refetched so the next attempt starts current.
                        // `current` is the version or the whole record, depending on the
                        // action: a card's precondition problem carries the row.
                        let current = current
                            .map(|value| {
                                value
                                    .get("version")
                                    .and_then(Value::as_i64)
                                    .or_else(|| value.as_i64())
                                    .map(|version| version.to_string())
                                    .unwrap_or_else(|| value.to_string())
                            })
                            .unwrap_or_else(|| "unknown".to_owned());
                        let sentence = format!(
                            "sent version {} · server now at {current} · {detail}",
                            sent_version
                                .map(|version| version.to_string())
                                .unwrap_or_else(|| "—".to_owned())
                        );
                        if let Some(on_problem) = on_problem {
                            on_problem.run(sentence.clone());
                        }
                        problem.set(Some(sentence));
                        if let Some(refresh) = on_refresh {
                            refresh.run(());
                        }
                    }
                    Err(error) => {
                        result.set(None);
                        let text = refusal_text(&error);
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
                let bound: Vec<(String, String)> = binding
                    .as_ref()
                    .map(|binding| binding.fields.clone())
                    .unwrap_or_default();
                form_payload(
                    &spec_value,
                    &bound,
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
            let bound_names: Vec<String> = binding
                .as_ref()
                .map(|binding| {
                    binding
                        .fields
                        .iter()
                        .map(|(name, _)| name.clone())
                        .collect()
                })
                .unwrap_or_default();
            let bound_values: HashMap<String, String> = binding
                .as_ref()
                .map(|binding| binding.fields.iter().cloned().collect())
                .unwrap_or_default();
            let plan = form_plan(&spec_value.name, &spec_value.input, &bound_names);
            let required = required_keys(&spec_value.input, &spec_value.input);
            let destructive = spec_value.effect == "destructive";
            let confirm = spec_value.confirm.clone();
            let picker_prefix = picker_prefix.clone();
            let (main, more): (Vec<_>, Vec<_>) = plan
                .into_iter()
                .map(|field| {
                    let group = field.group;
                    let label = field.label;
                    let key = field.property;
                    let key_error = key.clone();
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
                    let (kind, choices) = match field.control {
                        Control::Record(source) => {
                            let id = format!("{picker_prefix}-{key}");
                            let needed = source
                                .needs
                                .and_then(|name| bound_values.get(name).cloned());
                            // The label names the select by id: wrapping it would make every
                            // option part of the field's accessible name.
                            let row = view! {
                                <div class="form-row">
                                    <label class="label" for=id.clone()>
                                        {label}
                                        {is_required.then(|| view! {
                                            <span class="required" title="required">" *"</span>
                                        })}
                                    </label>
                                    <RecordPicker
                                        id=id
                                        property=key
                                        source=source
                                        required=is_required
                                        texts=texts
                                        needed=needed
                                    />
                                    {field_error}
                                </div>
                            };
                            return (group, row.into_any());
                        }
                        Control::Choice(choices) => (
                            FieldKind::Select(
                                choices.iter().map(|(value, _)| (*value).to_owned()).collect(),
                            ),
                            choices,
                        ),
                        Control::Schema(kind) => (kind, Default::default()),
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
                                            let words = choices
                                                .iter()
                                                .find(|(value, _)| *value == option)
                                                .map_or_else(
                                                    || option.clone(),
                                                    |(_, words)| (*words).to_owned(),
                                                );
                                            view! { <option value=option>{words}</option> }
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
                    let row = view! {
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
                    };
                    (group, row.into_any())
                })
                .partition(|(group, _)| *group == Group::Main);
            let main = main.into_iter().map(|(_, row)| row).collect_view();
            let more = (!more.is_empty()).then(|| {
                let rows = more.into_iter().map(|(_, row)| row).collect_view();
                view! {
                    <details class="sheet-more" data-testid="sheet-more">
                        <summary>"More options"</summary>
                        <div class="form sheet-form">{rows}</div>
                    </details>
                }
            });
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
                <>
                    {binding_line}
                    {destructive_line}
                    {approval_row}
                    <div class="form sheet-form">{main}</div>
                    {more}
                    <details
                        class="sheet-fallback"
                        data-testid="sheet-fallback"
                        on:toggle=move |event| {
                            if details_open(&event) {
                                let bound: Vec<(String, String)> = binding_toggle
                                    .as_ref()
                                    .map(|binding| binding.fields.clone())
                                    .unwrap_or_default();
                                let payload = spec.get_untracked().and_then(|loaded| {
                                    loaded.ok().and_then(|spec| {
                                        form_payload(
                                            &spec,
                                            &bound,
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
                            aria-label="Request JSON"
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
                            {words.map_or("Invoke", |words| words.submit)}
                        </button>
                    </div>
                    {move || result.get().map(|message| view! {
                        <p class="palette-result mono" role="status">{message}</p>
                    })}
                    {move || problem.get().map(|message| view! {
                        <p class="problem" role="alert">{message}</p>
                    })}
                </>
            }
            .into_any()
        }
    };

    let title_id_aria = title_id.clone();
    view! {
        <div
            class="palette-action sheet-body"
            data-testid="action-sheet"
            role="dialog"
            aria-modal="true"
            aria-labelledby=title_id_aria
            tabindex="-1"
            node_ref=dialog_ref
            on:keydown=on_keydown
        >
            <h3 id=title_id>{title_text}</h3>
            {schema_view}
        </div>
    }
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
    /// The record's status pill, rendered in the same head on every route.
    #[prop(optional)]
    status: Option<String>,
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
        view! {
            <select
                class="record-actions-select"
                data-testid="record-actions"
                aria-label="available actions"
                on:change=move |event| {
                    let value = event_target_value(&event);
                    if !value.is_empty() {
                        open_action.set(Some(value));
                    }
                }
            >
                <option value="">"Available actions…"</option>
                {available
                    .get()
                    .into_iter()
                    .map(|name| {
                        let label = name.clone();
                        view! { <option value=name.clone()>{label}</option> }
                    })
                    .collect_view()}
            </select>
        }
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
            <div class="actions record-actions">
                {status.map(|status| view! { <StatusPill status=status/> })}
                {available_view}
            </div>
        </header>
        <section class="record-pending" data-testid="record-pending">
            {move || pending.and_then(|pending| pending.get()).map(|message| view! {
                <p role="status">{message}</p>
            })}
        </section>
        <section class="record-problem" data-testid="record-problem">
            {move || {
                refusal
                    .get()
                    .or_else(|| problem.and_then(|problem| problem.get()))
                    .map(|message| view! {
                        <p class="problem" role="alert">{message}</p>
                    })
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
