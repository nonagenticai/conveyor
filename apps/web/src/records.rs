//! The Records inspector — any kind, any id, from the principal's manifest.
//!
//! The kind table is derived from the served manifest (a prefix carrying `list` and `get`), not
//! a hand-written one, so it cannot drift from the contract and every kind the principal can
//! read is present. Each kind's list and get input is derived from the action's own
//! `actions.describe` schema (`record_schema`): a kind whose list needs a parent selector asks
//! for it instead of sending a body the server answers with a 422, a get whose selector is not
//! `id` renders and fills that selector, and a row's identity column follows the row's own
//! id/key. The detail is the server's row: scalar fields, the raw document, relationship ids
//! that resolve to another manifest kind, and the record sheet's candidate actions (the same
//! sheet the screens use).
//!
//! The inspector is reachable from the Admin screen's Records tab and from a palette command
//! for every principal. It adds no route, so the census and the game mirror are untouched.

use std::collections::{HashMap, HashSet};

use leptos::prelude::*;
use serde_json::{Value, json};

use crate::api::{ApiError, Client, InvokeOptions};
use crate::components::{Empty, StatusPill, short_id};
use crate::record_schema::{
    SelectorMode, SelectorPlan, get_payload, list_payload, needs_selector_message,
    open_by_id_field, page_is_nested, row_identity, selector_plan, selector_values_from_row,
    singular, unwrap_record,
};
use crate::schema::{ActionSpec, FieldKind};
use crate::screens::v2_data::{read_all_rows, rows, text};
use crate::sheet::{RecordBinding, RecordSheet};
use crate::state::AppCtx;

/// The record kinds the manifest carries: a `<prefix>.list` and a `<prefix>.get`.
fn record_kinds(actions: &[String]) -> Vec<String> {
    let names: HashSet<&str> = actions.iter().map(String::as_str).collect();
    let mut kinds: Vec<String> = actions
        .iter()
        .filter_map(|name| name.strip_suffix(".list").map(str::to_owned))
        .filter(|prefix| {
            prefix
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        })
        .filter(|prefix| names.contains(format!("{prefix}.get").as_str()))
        .collect();
    kinds.sort();
    kinds.dedup();
    kinds
}

#[derive(Clone, Debug)]
struct KindSpecs {
    /// The kind these contracts were described for. A reload keeps the previous kind's
    /// contracts while the new ones load, so every consumer checks this before using them.
    kind: String,
    list: ActionSpec,
    get: ActionSpec,
}

async fn load_kind_specs(client: &Client, kind: &str) -> Result<KindSpecs, String> {
    let list = client
        .describe(&format!("{kind}.list"))
        .await
        .map_err(|error| error.to_string())?;
    let get = client
        .describe(&format!("{kind}.get"))
        .await
        .map_err(|error| error.to_string())?;
    Ok(KindSpecs {
        kind: kind.to_owned(),
        list,
        get,
    })
}

/// A cursor walk for an action whose page envelope is the nested `page` object.
async fn read_nested_page_rows(
    client: &Client,
    name: &str,
    input: Value,
) -> Result<Vec<Value>, ApiError> {
    let mut all = Vec::new();
    let mut cursor: Option<String> = None;
    let mut seen = HashSet::new();
    let mut body = input;
    if !body.get("page").is_some_and(Value::is_object) {
        body["page"] = json!({});
    }
    for _ in 0..50 {
        if let Some(next) = cursor.as_deref()
            && !next.is_empty()
        {
            if !seen.insert(next.to_owned()) {
                break;
            }
            body["page"]["cursor"] = Value::String(next.to_owned());
        }
        let invocation = client
            .invoke(name, body.clone(), InvokeOptions::default())
            .await?;
        let next = invocation
            .output
            .get("next_cursor")
            .and_then(Value::as_str)
            .map(str::to_owned);
        all.extend(rows(&invocation.output));
        cursor = next;
        if cursor.as_deref().is_none_or(str::is_empty) {
            break;
        }
    }
    Ok(all)
}

/// The kind's rows, or `None` while a required selector is not filled yet.
async fn load_kind_rows(
    client: &Client,
    kind: &str,
    specs: &KindSpecs,
    values: &HashMap<String, String>,
) -> Result<Option<Vec<Value>>, String> {
    if kind.is_empty() {
        return Ok(Some(Vec::new()));
    }
    let plan = selector_plan(SelectorMode::List, &specs.list.input);
    if plan.needs_selector() && !plan.satisfied(values) {
        return Ok(None);
    }
    let list = format!("{kind}.list");
    let input = list_payload(&specs.list.input, values)?;
    let rows = if page_is_nested(&specs.list.input) {
        read_nested_page_rows(client, &list, input).await
    } else {
        read_all_rows(client, &list, input).await
    }
    .map_err(|error| error.to_string())?;
    Ok(Some(rows))
}

/// The record, or `None` while its get selector is not filled yet.
async fn load_record(
    client: &Client,
    kind: &str,
    specs: &KindSpecs,
    values: &HashMap<String, String>,
) -> Result<Option<Value>, String> {
    let plan = selector_plan(SelectorMode::Get, &specs.get.input);
    if plan.needs_selector() && !plan.satisfied(values) {
        return Ok(None);
    }
    let get = format!("{kind}.get");
    let input = get_payload(&specs.get.input, values)?;
    let invocation = client
        .invoke(&get, input, InvokeOptions::default())
        .await
        .map_err(|error| error.to_string())?;
    Ok(Some(invocation.output))
}

fn record_title(row: &Value) -> String {
    for key in ["name", "title", "key", "label", "slug"] {
        if let Some(value) = row.get(key).and_then(Value::as_str) {
            return value.to_owned();
        }
    }
    text(row, "id")
}

/// The top-level scalar fields; objects and arrays stay in the raw document.
fn scalar_fields(row: &Value) -> Vec<(String, String)> {
    let Some(object) = row.as_object() else {
        return Vec::new();
    };
    object
        .iter()
        .filter_map(|(key, value)| match value {
            Value::String(text) => Some((key.clone(), text.clone())),
            Value::Number(number) => Some((key.clone(), number.to_string())),
            Value::Bool(flag) => Some((key.clone(), flag.to_string())),
            _ => None,
        })
        .collect()
}

/// A `*_id` field whose singular resolves to another kind the principal can read.
fn related_kind(field: &str, kinds: &[String]) -> Option<String> {
    let prefix = field.strip_suffix("_id")?;
    [
        format!("{prefix}s"),
        format!("{prefix}es"),
        prefix.to_owned(),
    ]
    .into_iter()
    .find(|candidate| kinds.iter().any(|kind| kind == candidate))
}

fn pretty(value: &Value) -> String {
    serde_json::to_string_pretty(value).unwrap_or_else(|_| value.to_string())
}

/// The selector inputs for one plan: a labelled control per selector field, typed by the
/// action's own schema. Used for both the list parent selector and the get selector.
fn selector_fields_view(plan: &SelectorPlan, values: RwSignal<HashMap<String, String>>) -> AnyView {
    let fields = plan
        .fields
        .iter()
        .map(|field| {
            let name_label = field.name.clone();
            let name_read = field.name.clone();
            let name_write = field.name.clone();
            let name_aria = field.name.clone();
            let name_placeholder = field.name.clone();
            let required = field.required;
            let description = field.description.clone();
            let kind = field.kind.clone();
            let control = match kind {
                FieldKind::Bool => view! {
                    <input
                        type="checkbox"
                        aria-label=name_aria
                        prop:checked=move || {
                            values.get().get(&name_read).is_some_and(|value| value == "true")
                        }
                        on:change=move |event| {
                            let checked = event_target_checked(&event);
                            let name = name_write.clone();
                            values.update(|map| {
                                map.insert(
                                    name,
                                    if checked { "true".to_owned() } else { "false".to_owned() },
                                );
                            });
                        }
                    />
                }
                .into_any(),
                FieldKind::Number => view! {
                    <input
                        type="number"
                        aria-label=name_aria
                        placeholder=name_placeholder
                        prop:value=move || {
                            values.get().get(&name_read).cloned().unwrap_or_default()
                        }
                        on:input=move |event| {
                            let value = event_target_value(&event);
                            let name = name_write.clone();
                            values.update(|map| {
                                map.insert(name, value);
                            });
                        }
                    />
                }
                .into_any(),
                FieldKind::Select(options) => {
                    let name_select = name_write;
                    let name_select_read = name_read;
                    view! {
                        <select
                            aria-label=name_aria
                            prop:value=move || {
                                values.get().get(&name_select_read).cloned().unwrap_or_default()
                            }
                            on:change=move |event| {
                                let value = event_target_value(&event);
                                let name = name_select.clone();
                                values.update(|map| {
                                    map.insert(name, value);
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
                        aria-label=name_aria
                        placeholder=name_placeholder
                        prop:value=move || {
                            values.get().get(&name_read).cloned().unwrap_or_default()
                        }
                        on:input=move |event| {
                            let value = event_target_value(&event);
                            let name = name_write.clone();
                            values.update(|map| {
                                map.insert(name, value);
                            });
                        }
                    ></textarea>
                }
                .into_any(),
                FieldKind::Text | FieldKind::Date => view! {
                    <input
                        type="text"
                        aria-label=name_aria
                        placeholder=name_placeholder
                        prop:value=move || {
                            values.get().get(&name_read).cloned().unwrap_or_default()
                        }
                        on:input=move |event| {
                            let value = event_target_value(&event);
                            let name = name_write.clone();
                            values.update(|map| {
                                map.insert(name, value);
                            });
                        }
                    />
                }
                .into_any(),
            };
            view! {
                <label class="filter" title=description>
                    <span>
                        {name_label}
                        {required.then(|| view! {
                            <span class="required" title="required">" *"</span>
                        })}
                    </span>
                    {control}
                </label>
            }
        })
        .collect_view();
    fields.into_any()
}

#[component]
pub fn RecordsPanel(actions: Vec<String>) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let kinds = record_kinds(&actions);
    let detail_kinds = kinds.clone();
    let kind = RwSignal::new(kinds.first().cloned().unwrap_or_default());
    let refresh = RwSignal::new(0_u32);
    let list_values = RwSignal::new(HashMap::<String, String>::new());
    let get_values = RwSignal::new(HashMap::<String, String>::new());
    let open_id = RwSignal::new(String::new());
    // A click on "Open by id" can land before the kind's describe contracts resolve; the
    // request is queued with a sequence number and applied when the specs arrive.
    let open_request = RwSignal::new(None::<(u64, String)>);
    let open_seq = RwSignal::new(0_u64);

    let specs = LocalResource::new(move || {
        let kind = kind.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move {
            if kind.is_empty() {
                return Err("no record kind in this manifest".to_owned());
            }
            load_kind_specs(&client, &kind).await
        }
    });

    let list = LocalResource::new(move || {
        let kind = kind.get();
        let values = list_values.get();
        let _ = refresh.get();
        let specs_now = specs.get();
        let client = ctx.client();
        async move {
            let Some(specs) = specs_now else {
                return Ok(None);
            };
            let specs = specs?;
            if specs.kind != kind {
                // The previous kind's contracts are still held while this kind's describe runs.
                return Ok(None);
            }
            load_kind_rows(&client, &kind, &specs, &values).await
        }
    });

    Effect::new(move |_| {
        let Some((_, value)) = open_request.get() else {
            return;
        };
        let Some(Ok(specs_now)) = specs.get() else {
            return;
        };
        if specs_now.kind != kind.get() {
            return;
        }
        let plan = selector_plan(SelectorMode::Get, &specs_now.get.input);
        if let Some(field) = open_by_id_field(&kind.get(), &plan) {
            // A fresh map: the previous record's other selector values are not this record's.
            let mut values = HashMap::new();
            values.insert(field, value.trim().to_owned());
            get_values.set(values);
        }
        open_request.set(None);
    });

    let detail = LocalResource::new(move || {
        let kind = kind.get();
        let values = get_values.get();
        let _ = refresh.get();
        let specs_now = specs.get();
        let client = ctx.client();
        async move {
            let Some(specs) = specs_now else {
                return Ok(None);
            };
            let specs = specs?;
            if specs.kind != kind {
                return Ok(None);
            }
            load_record(&client, &kind, &specs, &values).await
        }
    });

    view! {
        <div class="records-panel">
            <div class="filterbar">
                <label class="filter">
                    <span>"Kind"</span>
                    <select
                        prop:value=move || kind.get()
                        on:change=move |event| {
                            kind.set(event_target_value(&event));
                            // The old selectors and id belong to the old kind; a stale value
                            // would be a spurious 404 or a wrong payload, not an inspection.
                            list_values.set(HashMap::new());
                            get_values.set(HashMap::new());
                            open_id.set(String::new());
                            open_request.set(None);
                        }
                    >
                        {kinds.iter().map(|value| view! {
                            <option value=value.clone()>{value.clone()}</option>
                        }).collect_view()}
                    </select>
                </label>
                <label class="filter">
                    <span>"Open by id"</span>
                    <input
                        type="text"
                        placeholder="record id…"
                        prop:value=move || open_id.get()
                        on:input=move |event| open_id.set(event_target_value(&event))
                    />
                </label>
                <button
                    class="btn"
                    data-testid="record-open-by-id"
                    on:click=move |_| {
                        let value = open_id.get().trim().to_owned();
                        if value.is_empty() {
                            return;
                        }
                        open_seq.update(|seq| *seq += 1);
                        open_request.set(Some((open_seq.get_untracked(), value)));
                    }
                >
                    "Open"
                </button>
                <button class="btn" on:click=move |_| refresh.update(|count| *count += 1)>
                    "Refresh"
                </button>
            </div>

            {move || {
                let Some(Ok(specs_now)) = specs.get() else {
                    return view! { <span></span> }.into_any();
                };
                if specs_now.kind != kind.get() {
                    return view! { <span></span> }.into_any();
                }
                let plan = selector_plan(SelectorMode::List, &specs_now.list.input);
                if !plan.needs_selector() {
                    return view! { <span></span> }.into_any();
                }
                let satisfied = plan.satisfied(&list_values.get());
                let message = if satisfied {
                    format!(
                        "selector: {}",
                        plan.fields
                            .iter()
                            .map(|field| field.name.clone())
                            .collect::<Vec<_>>()
                            .join(", ")
                    )
                } else {
                    needs_selector_message(&plan)
                };
                view! {
                    <div class="filterbar" data-testid="record-list-selector">
                        <span class="muted" data-testid="record-list-selector-hint">
                            {message}
                        </span>
                        {selector_fields_view(&plan, list_values)}
                    </div>
                }
                .into_any()
            }}

            {move || match list.get() {
                None => view! { <p class="muted">"Reading the kind…"</p> }.into_any(),
                Some(Err(error)) => view! {
                    <div class="panel problem" role="alert"><p>{error}</p></div>
                }.into_any(),
                Some(Ok(None)) => view! {
                    <p class="muted" data-testid="record-list-waiting">
                        "Fill the selector to list this kind."
                    </p>
                }.into_any(),
                Some(Ok(Some(rows))) if rows.is_empty() => view! {
                    <Empty message=format!("No {} row in this tenant.", kind.get())/>
                }.into_any(),
                Some(Ok(Some(rows))) => {
                    let current_kind = kind.get();
                    let get_plan = specs
                        .get()
                        .and_then(|loaded| loaded.ok())
                        .filter(|loaded| loaded.kind == current_kind)
                        .map(|loaded| selector_plan(SelectorMode::Get, &loaded.get.input))
                        .unwrap_or_default();
                    view! {
                        <div style="overflow-x:auto">
                            <table class="table">
                                <thead><tr>
                                    <th>"Id"</th><th>"Title"</th><th>"Status"</th><th>"Version"</th><th></th>
                                </tr></thead>
                                <tbody>
                                    {rows.into_iter().map(|row| {
                                        let id = row_identity(&current_kind, &get_plan, &row);
                                        let title = record_title(&row);
                                        let status = row
                                            .get("status")
                                            .and_then(Value::as_str)
                                            .unwrap_or("—")
                                            .to_owned();
                                        let version = row
                                            .get("version")
                                            .and_then(Value::as_i64)
                                            .map(|number| number.to_string())
                                            .unwrap_or_else(|| "—".to_owned());
                                        let kind_open = current_kind.clone();
                                        let plan_open = get_plan.clone();
                                        let row_open = row.clone();
                                        view! {
                                            <tr>
                                                <td class="mono">{short_id(Some(&id))}</td>
                                                <td>{title}</td>
                                                <td><StatusPill status=status/></td>
                                                <td class="num">{version}</td>
                                                <td>
                                                    <button
                                                        class="btn small"
                                                        data-testid="record-open"
                                                        on:click=move |_| {
                                                            let prefilled = selector_values_from_row(
                                                                &kind_open,
                                                                &plan_open,
                                                                &row_open,
                                                            );
                                                            get_values.set(prefilled);
                                                        }
                                                    >"Open"</button>
                                                </td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                        </div>
                    }
                    .into_any()
                }
            }}

            {move || {
                let Some(Ok(specs_now)) = specs.get() else {
                    return view! { <span></span> }.into_any();
                };
                if specs_now.kind != kind.get() {
                    return view! { <span></span> }.into_any();
                }
                let plan = selector_plan(SelectorMode::Get, &specs_now.get.input);
                let names: Vec<&str> = plan.fields.iter().map(|field| field.name.as_str()).collect();
                if names.is_empty() || names.as_slice() == ["id"] {
                    return view! { <span></span> }.into_any();
                }
                let satisfied = plan.satisfied(&get_values.get());
                let message = if satisfied {
                    format!(
                        "get selector: {}",
                        plan.fields
                            .iter()
                            .map(|field| field.name.clone())
                            .collect::<Vec<_>>()
                            .join(", ")
                    )
                } else {
                    needs_selector_message(&plan)
                };
                view! {
                    <div class="filterbar" data-testid="record-get-selector">
                        <span class="muted" data-testid="record-get-selector-hint">
                            {message}
                        </span>
                        {selector_fields_view(&plan, get_values)}
                    </div>
                }
                .into_any()
            }}

            {move || match detail.get() {
                None | Some(Ok(None)) => view! { <span></span> }.into_any(),
                Some(Err(error)) => view! {
                    <div class="panel problem" role="alert"><p>{error}</p></div>
                }.into_any(),
                Some(Ok(Some(record))) => {
                    let current_kind = kind.get();
                    let get_plan = specs
                        .get()
                        .and_then(|loaded| loaded.ok())
                        .filter(|loaded| loaded.kind == current_kind)
                        .map(|loaded| selector_plan(SelectorMode::Get, &loaded.get.input))
                        .unwrap_or_default();
                    // Some kinds' `get` returns a wrapper view (`cards.get` → `{ card: … }`,
                    // `eval_results.get` → `{ result: …, turns }`); the record is the nested
                    // object carrying the id. The flat rows (programmes, documents) pass through.
                    let record = unwrap_record(&current_kind, record);
                    let raw_id = text(&record, "id");
                    let id = if raw_id.is_empty() {
                        row_identity(&current_kind, &get_plan, &record)
                    } else {
                        raw_id
                    };
                    let version = record.get("version").and_then(Value::as_i64);
                    let title = record_title(&record);
                    let status = record
                        .get("status")
                        .and_then(Value::as_str)
                        .unwrap_or("—")
                        .to_owned();
                    let rows = scalar_fields(&record)
                        .into_iter()
                        .map(|(key, value)| {
                            let target = related_kind(&key, &detail_kinds);
                            match target {
                                Some(target_kind) => {
                                    let open_value = value.clone();
                                    view! {
                                        <tr>
                                            <th>{key.clone()}</th>
                                            <td>
                                                <button
                                                    class="link mono"
                                                    on:click=move |_| {
                                                        let target = target_kind.clone();
                                                        kind.set(target.clone());
                                                        list_values.set(HashMap::new());
                                                        get_values.set(HashMap::new());
                                                        open_id.set(String::new());
                                                        let mut values = HashMap::new();
                                                        values.insert("id".to_owned(), open_value.clone());
                                                        values.insert(
                                                            format!("{}_id", singular(&target)),
                                                            open_value.clone(),
                                                        );
                                                        get_values.set(values);
                                                    }
                                                >{value}</button>
                                            </td>
                                        </tr>
                                    }.into_any()
                                }
                                None => view! {
                                    <tr><th>{key}</th><td class="mono">{value}</td></tr>
                                }.into_any(),
                            }
                        })
                        .collect_view();
                    let candidates: Vec<String> = actions
                        .iter()
                        .filter(|name| name.starts_with(&format!("{}.", kind.get())))
                        .filter(|name| !name.ends_with(".list") && !name.ends_with(".get"))
                        .cloned()
                        .collect();
                    let mut binding_fields: Vec<(String, String)> = Vec::new();
                    if !id.is_empty() {
                        binding_fields.push(("id".to_owned(), id.clone()));
                        binding_fields.push((format!("{}_id", singular(&current_kind)), id.clone()));
                    }
                    for (name, value) in get_values.get() {
                        if !binding_fields.iter().any(|(existing, _)| existing == &name) {
                            binding_fields.push((name, value));
                        }
                    }
                    let binding = RecordBinding {
                        fields: binding_fields,
                        version: Signal::derive(move || version),
                    };
                    view! {
                        <section class="panel" data-testid="record-detail" style="margin-top:12px">
                            <div class="ph">
                                <span class="mono">{format!("{} {}", kind.get(), short_id(Some(&id)))}</span>
                                <StatusPill status=status/>
                            </div>
                            <p class="muted">
                                {format!("{} · v{}", title, version.unwrap_or(0))}
                            </p>
                            <h3>"Fields"</h3>
                            <table class="table"><tbody>{rows}</tbody></table>
                            <h3>"Record"</h3>
                            <pre class="code">{pretty(&record)}</pre>
                            <RecordSheet
                                title=title.clone()
                                headline=id.clone()
                                version=version
                                record=binding
                                kind=kind.get()
                                actions=candidates
                                on_refresh=Callback::new(move |_| refresh.update(|count| *count += 1))
                            />
                        </section>
                    }.into_any()
                }
            }}
        </div>
    }
}

/// The palette's Records command: the same panel for every principal, scoped by their manifest.
#[component]
pub fn RecordsOverlay() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    view! {
        {move || ctx.records_open.get().then(|| view! {
            <div class="palette-backdrop" on:click=move |_| ctx.records_open.set(false)>
                <div
                    class="palette"
                    style="max-width:1100px;width:92vw;max-height:88vh;overflow:auto"
                    on:click=move |event| event.stop_propagation()
                >
                    <div class="filterbar">
                        <span class="ph">
                            <span>"Records"</span>
                            <span class="muted">"any kind, any id, from this role's manifest"</span>
                        </span>
                        <button class="btn" on:click=move |_| ctx.records_open.set(false)>
                            "Close"
                        </button>
                    </div>
                    <RecordsPanel actions=ctx.action_names()/>
                </div>
            </div>
        })}
    }
}
