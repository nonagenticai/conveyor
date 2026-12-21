//! The Records inspector — any kind, any id, from the principal's manifest.
//!
//! The kind table is derived from the served manifest (a prefix carrying `list` and `get`), not
//! a hand-written one, so it cannot drift from the contract and every kind the principal can
//! read is present. The list reads its input from the list action's own `actions.describe`
//! schema (`{limit}` or `{page:{limit}}`); a kind whose list needs a parent shows the server's
//! refusal verbatim, and a known id can be opened directly. The detail is the server's row:
//! scalar fields, the raw document, relationship ids that resolve to another manifest kind, and
//! the record sheet's candidate actions (the same sheet the screens use).
//!
//! The inspector is reachable from the Admin screen's Records tab and from a palette command
//! for every principal. It adds no route, so the census and the game mirror are untouched.

use std::collections::HashSet;

use leptos::prelude::*;
use serde_json::{Value, json};

use crate::api::{ApiError, Client, InvokeOptions};
use crate::components::{Empty, StatusPill, short_id};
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

/// The list input from the action's described schema; never a guessed payload.
fn list_input(spec: &crate::schema::ActionSpec) -> Value {
    let properties = spec.input.get("properties").and_then(Value::as_object);
    if properties.is_some_and(|map| map.contains_key("limit") || map.contains_key("cursor")) {
        json!({ "limit": 50 })
    } else if properties.is_some_and(|map| map.contains_key("page")) {
        json!({ "page": { "limit": 50 } })
    } else {
        json!({})
    }
}

fn page_is_nested(spec: &crate::schema::ActionSpec) -> bool {
    let properties = spec.input.get("properties").and_then(Value::as_object);
    !properties.is_some_and(|map| map.contains_key("limit") || map.contains_key("cursor"))
        && properties.is_some_and(|map| map.contains_key("page"))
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
        if let Some(next) = cursor.as_deref() {
            if !next.is_empty() {
                if !seen.insert(next.to_owned()) {
                    break;
                }
                body["page"]["cursor"] = Value::String(next.to_owned());
            }
        }
        let invocation = client
            .invoke(name, body.clone(), InvokeOptions::default())
            .await?;
        let next = invocation
            .output
            .get("next_cursor")
            .and_then(Value::as_str)
            .map(str::to_owned);
        if next
            .as_deref()
            .is_some_and(|next| !next.is_empty() && seen.contains(next))
        {
            break;
        }
        all.extend(rows(&invocation.output));
        cursor = next;
        if cursor.as_deref().is_none_or(str::is_empty) {
            break;
        }
    }
    Ok(all)
}

async fn load_kind_rows(client: &Client, kind: &str) -> Result<Vec<Value>, String> {
    if kind.is_empty() {
        return Ok(Vec::new());
    }
    let list = format!("{kind}.list");
    let spec = client
        .describe(&list)
        .await
        .map_err(|error| error.to_string())?;
    let input = list_input(&spec);
    let rows = if page_is_nested(&spec) {
        read_nested_page_rows(client, &list, input).await
    } else {
        read_all_rows(client, &list, input).await
    }
    .map_err(|error| error.to_string())?;
    Ok(rows)
}

async fn load_record(client: &Client, kind: &str, id: &str) -> Result<Value, String> {
    let get = format!("{kind}.get");
    let invocation = client
        .invoke(&get, json!({ "id": id }), InvokeOptions::default())
        .await
        .map_err(|error| error.to_string())?;
    Ok(invocation.output)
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
    for candidate in [
        format!("{prefix}s"),
        format!("{prefix}es"),
        prefix.to_owned(),
    ] {
        if kinds.iter().any(|kind| kind == &candidate) {
            return Some(candidate);
        }
    }
    None
}

fn singular(kind: &str) -> &str {
    kind.strip_suffix('s').unwrap_or(kind)
}

fn pretty(value: &Value) -> String {
    serde_json::to_string_pretty(value).unwrap_or_else(|_| value.to_string())
}

#[component]
pub fn RecordsPanel(actions: Vec<String>) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let kinds = record_kinds(&actions);
    let detail_kinds = kinds.clone();
    let kind = RwSignal::new(kinds.first().cloned().unwrap_or_default());
    let refresh = RwSignal::new(0_u32);
    let selected = RwSignal::new(String::new());
    let open_id = RwSignal::new(String::new());

    let list = LocalResource::new(move || {
        let kind = kind.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move { load_kind_rows(&client, &kind).await }
    });
    let detail = LocalResource::new(move || {
        let kind = kind.get();
        let id = selected.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move {
            if id.is_empty() {
                Ok(None)
            } else {
                load_record(&client, &kind, &id).await.map(Some)
            }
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
                            // The old id belongs to the old kind; a stale detail would be a
                            // spurious 404, not an inspection.
                            selected.set(String::new());
                        }
                    >
                        {kinds.iter().cloned().map(|value| view! {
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
                    on:click=move |_| selected.set(open_id.get().trim().to_owned())
                >
                    "Open"
                </button>
                <button class="btn" on:click=move |_| refresh.update(|count| *count += 1)>
                    "Refresh"
                </button>
            </div>

            {move || match list.get() {
                None => view! { <p class="muted">"Reading the kind…"</p> }.into_any(),
                Some(Err(error)) => view! {
                    <div class="panel problem" role="alert"><p>{error}</p></div>
                }.into_any(),
                Some(Ok(rows)) if rows.is_empty() => view! {
                    <Empty message=format!("No {} row in this tenant.", kind.get())/>
                }.into_any(),
                Some(Ok(rows)) => view! {
                    <div style="overflow-x:auto">
                        <table class="table">
                            <thead><tr>
                                <th>"Id"</th><th>"Title"</th><th>"Status"</th><th>"Version"</th><th></th>
                            </tr></thead>
                            <tbody>
                                {rows.into_iter().map(|row| {
                                    let id = text(&row, "id");
                                    let open = id.clone();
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
                                                    on:click=move |_| selected.set(open.clone())
                                                >"Open"</button>
                                            </td>
                                        </tr>
                                    }
                                }).collect_view()}
                            </tbody>
                        </table>
                    </div>
                }.into_any(),
            }}

            {move || match detail.get() {
                None | Some(Ok(None)) => view! { <span></span> }.into_any(),
                Some(Err(error)) => view! {
                    <div class="panel problem" role="alert"><p>{error}</p></div>
                }.into_any(),
                Some(Ok(Some(record))) => {
                    // Some kinds' `get` returns a wrapper view (`cards.get` → `{ card: … }`);
                    // the record is the nested object under the kind's singular name when the
                    // wrapper carries one. The flat rows (programmes, documents) pass through.
                    let record = record
                        .get(singular(&kind.get()))
                        .filter(|inner| inner.is_object())
                        .cloned()
                        .unwrap_or(record);
                    let id = text(&record, "id");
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
                                                        kind.set(target_kind.clone());
                                                        selected.set(open_value.clone());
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
                    let binding = RecordBinding {
                        fields: vec![
                            ("id".to_owned(), id.clone()),
                            (format!("{}_id", singular(&kind.get())), id.clone()),
                        ],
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
