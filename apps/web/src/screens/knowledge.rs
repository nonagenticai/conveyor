//! Knowledge design — the effective configuration of a released position and the department
//! conflicts around it (T18-5, #566; SPEC_V2 §10.5.2).
//!
//! The effective configuration is the position's immutable release definition
//! (`job_releases.list`), not the editable draft: a release is what a binding pins. The
//! department view joins the position's ordered placements (`job_catalogue.list` →
//! `departments.list`) and compares the anatomy of every other position in the same department;
//! a differing `model_ref`, `knowledge`, `memory`, `executor_kind` or `prompt_recipe` is a real
//! divergence in the tenant's rows, shown with both values. Nothing is invented: a position with
//! no release says "draft", and a position whose departments have no other position says "no
//! comparison".
//!
//! conveyor#2736: the effective configuration keeps Current release, Draft and Compare as
//! distinct views over the real release snapshot and the position's draft definition; the
//! knowledge-contract editor reads `capabilities.get` and binds a pack through
//! `capabilities.bind_knowledge`, and the memory-policy editor saves the draft `memory` value on
//! the position definition through `job_catalogue.update` (never mutating a published release).
//! Each editor is gated by the manifest and names the absent action rather than inventing a write.

use std::collections::HashMap;

use leptos::prelude::*;
use leptos_router::NavigateOptions;
use leptos_router::components::A;
use leptos_router::hooks::{use_location, use_navigate, use_query_map};
use serde_json::{Value, json};

use crate::api::{ApiError, InvokeOptions};
use crate::components::{Empty, ErrorPanel, Planned, StatusPill};
use crate::screens::memory::MemoryScreen;
use crate::screens::sources::SourcesScreen;
use crate::screens::v2_data::{read_all_rows, read_rows, text};
use crate::state::AppCtx;

/// The anatomy keys the department comparison reads. They are the fields a knowledge pack, a
/// model or an executor choice would make diverge between two positions in one department.
const COMPARED_KEYS: [&str; 5] = [
    "model_ref",
    "knowledge",
    "memory",
    "executor_kind",
    "prompt_recipe",
];

/// The three configuration views the studio keeps distinct.
const CONFIG_VIEWS: [(&str, &str); 3] = [
    ("current", "Current release"),
    ("draft", "Draft"),
    ("compare", "Compare"),
];

fn value_text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

/// The anatomy a release freezes: the compiled snapshot's `anatomy` (falling back to an older
/// `definition` key when present), never the mutable draft row.
fn release_anatomy(release: &Value) -> Value {
    release
        .get("release_snapshot")
        .and_then(|snapshot| snapshot.get("anatomy"))
        .cloned()
        .filter(|value| !value.is_null())
        .or_else(|| {
            release
                .get("definition")
                .cloned()
                .filter(|value| !value.is_null())
        })
        .unwrap_or(Value::Null)
}

fn sorted_definition_rows(definition: &Value) -> Vec<(String, String)> {
    let mut rows: Vec<(String, String)> = definition
        .as_object()
        .map(|object| {
            object
                .iter()
                .map(|(key, value)| (key.clone(), value.to_string()))
                .collect()
        })
        .unwrap_or_default();
    rows.sort_by(|left, right| left.0.cmp(&right.0));
    rows
}

/// One row per setting in either definition: current value, draft value and the change class.
fn compare_definitions(current: &Value, draft: &Value) -> Vec<(String, String, String, String)> {
    let mut keys: Vec<String> = Vec::new();
    for source in [current, draft] {
        if let Some(object) = source.as_object() {
            for key in object.keys() {
                if !keys.contains(key) {
                    keys.push(key.clone());
                }
            }
        }
    }
    keys.sort();
    keys.into_iter()
        .map(|key| {
            let before = current.get(&key).cloned().unwrap_or(Value::Null);
            let after = draft.get(&key).cloned().unwrap_or(Value::Null);
            let change = if before.is_null() && !after.is_null() {
                "new in draft"
            } else if !before.is_null() && after.is_null() {
                "removed in draft"
            } else if before == after {
                "unchanged"
            } else {
                "changed"
            };
            (
                key,
                if before.is_null() {
                    "—".to_owned()
                } else {
                    before.to_string()
                },
                if after.is_null() {
                    "—".to_owned()
                } else {
                    after.to_string()
                },
                change.to_owned(),
            )
        })
        .collect()
}

/// The resolved layer values a release snapshot records: setting, originating layer, effective
/// value and requirement.
fn release_layer_rows(release: &Value) -> Vec<(String, String, String, String)> {
    let rows = release
        .get("release_snapshot")
        .and_then(|snapshot| snapshot.get("layer_values"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    rows.into_iter()
        .map(|row| {
            let kind = text(&row, "kind");
            let source = row.get("source").cloned().unwrap_or(Value::Null);
            let origin = source
                .get("layer")
                .and_then(Value::as_str)
                .map(str::to_owned)
                .unwrap_or_else(|| source.to_string());
            let value = row
                .get("value")
                .map(value_text)
                .unwrap_or_else(|| "—".to_owned());
            let required = row
                .get("required")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            (
                kind,
                origin,
                value,
                if required { "required" } else { "optional" }.to_owned(),
            )
        })
        .collect()
}

#[component]
fn KnowledgeDesignBody() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let refresh = RwSignal::new(0_u32);
    let selected_job = RwSignal::new(Option::<String>::None);
    let config_view = RwSignal::new("current".to_owned());
    let selected_capability = RwSignal::new(Option::<String>::None);
    let pack_key = RwSignal::new(String::new());
    let pack_version = RwSignal::new(String::new());
    let min_score = RwSignal::new(String::new());
    let required_pack = RwSignal::new(false);
    let contract_busy = RwSignal::new(false);
    let contract_notice = RwSignal::new(Option::<String>::None);
    let memory_draft = RwSignal::new(String::new());
    let memory_job = RwSignal::new(Option::<String>::None);
    let memory_busy = RwSignal::new(false);
    let memory_notice = RwSignal::new(Option::<String>::None);

    let jobs = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move {
            if !ctx.has_action("job_catalogue.list") {
                return Ok(Vec::new());
            }
            read_all_rows(&client, "job_catalogue.list", serde_json::json!({})).await
        }
    });

    Effect::new(move |_| {
        let Some(Ok(rows)) = jobs.get() else {
            return;
        };
        let current = selected_job.get_untracked();
        let still_there = current
            .as_deref()
            .is_some_and(|id| rows.iter().any(|row| text(row, "id") == id));
        if !still_there {
            selected_job.set(rows.first().map(|row| text(row, "id")));
        }
    });

    let departments = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move {
            if !ctx.has_action("departments.list") {
                return Ok(Vec::new());
            }
            read_all_rows(&client, "departments.list", serde_json::json!({})).await
        }
    });

    let releases = LocalResource::new(move || {
        let job = selected_job.get();
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move {
            let Some(job) = job else {
                return Ok(Vec::new());
            };
            if !ctx.has_action("job_releases.list") {
                return Ok(Vec::new());
            }
            read_all_rows(
                &client,
                "job_releases.list",
                serde_json::json!({ "job_id": job }),
            )
            .await
        }
    });

    let capabilities = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let enabled = ctx.has_action("capabilities.list");
        let client = ctx.client();
        async move {
            if !enabled {
                return Ok(Vec::new());
            }
            read_all_rows(
                &client,
                "capabilities.list",
                serde_json::json!({ "limit": 100 }),
            )
            .await
        }
    });

    Effect::new(move |_| {
        let Some(Ok(rows)) = capabilities.get() else {
            return;
        };
        let current = selected_capability.get_untracked();
        let still_there = current
            .as_deref()
            .is_some_and(|id| rows.iter().any(|row| text(row, "id") == id));
        if !still_there {
            selected_capability.set(rows.first().map(|row| text(row, "id")));
        }
    });

    let capability_detail = LocalResource::new(move || {
        let capability = selected_capability.get();
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let enabled = ctx.has_action("capabilities.get");
        let client = ctx.client();
        async move {
            let Some(capability) = capability else {
                return Ok::<Value, ApiError>(Value::Null);
            };
            if !enabled {
                return Ok::<Value, ApiError>(Value::Null);
            }
            let invocation = client
                .invoke(
                    "capabilities.get",
                    serde_json::json!({ "capability_id": capability }),
                    InvokeOptions::default(),
                )
                .await?;
            Ok::<Value, ApiError>(invocation.output)
        }
    });

    // Keep the memory-policy editor's input in step with the selected position's draft definition
    // without overwriting what the operator is typing for the same position.
    Effect::new(move |_| {
        let selected = selected_job.get();
        let rows = match jobs.get() {
            Some(Ok(rows)) => rows,
            _ => return,
        };
        if memory_job.get_untracked() == selected {
            return;
        }
        memory_job.set(selected.clone());
        let value = selected
            .as_deref()
            .and_then(|id| rows.iter().find(|row| text(row, "id") == id))
            .and_then(|row| {
                row.get("definition")
                    .and_then(|definition| definition.get("memory"))
                    .cloned()
            })
            .map(|value| match value {
                Value::String(inner) => inner,
                other => other.to_string(),
            })
            .unwrap_or_default();
        memory_draft.set(value);
    });

    let retry = Callback::new(move |_| refresh.update(|n| *n += 1));

    let bind_pack = move |_| {
        let Some(capability_id) = selected_capability.get_untracked() else {
            contract_notice.set(Some("Choose a capability first.".to_owned()));
            return;
        };
        let key = pack_key.get_untracked().trim().to_owned();
        let version = pack_version
            .get_untracked()
            .trim()
            .parse::<i32>()
            .unwrap_or(0);
        let min = min_score.get_untracked().trim().parse::<f64>().ok();
        let required = required_pack.get_untracked();
        let mut input = serde_json::json!({
            "capability_id": capability_id,
            "pack_key": key,
            "pack_version": version,
            "required": required,
        });
        if let Some(score) = min {
            input["min_score"] = serde_json::json!(score);
        }
        let client = ctx.client();
        contract_busy.set(true);
        leptos::task::spawn_local(async move {
            match client
                .invoke(
                    "capabilities.bind_knowledge",
                    input,
                    InvokeOptions::default(),
                )
                .await
            {
                Ok(_) => {
                    contract_notice.set(Some(
                        "Knowledge contract updated: the pack binding is recorded for new runs; live run pins are unchanged."
                            .to_owned(),
                    ));
                    refresh.update(|n| *n += 1);
                }
                Err(error) => contract_notice.set(Some(format!("Refused · {error}"))),
            }
            contract_busy.set(false);
        });
    };

    let department_names = move || -> HashMap<String, String> {
        match departments.get() {
            Some(Ok(rows)) => rows
                .into_iter()
                .map(|row| (text(&row, "id"), text(&row, "name")))
                .collect(),
            _ => HashMap::new(),
        }
    };

    view! {
        <section class="screen" data-testid="knowledge-design">
            <div class="screen-head">
                <h1>"Knowledge design"</h1>
                <p class="muted">
                    "The effective configuration of a released position — its knowledge layers, model,
                    memory, prompt and grants — and the department placements, compared against the
                    other positions that share them."
                </p>
            </div>

            {move || {
                if !ctx.has_action("job_catalogue.list") {
                    view! {
                        <Planned
                            title="Knowledge design".to_owned()
                            detail="job_catalogue.list is not in this role's manifest; the design view is unavailable for this role.".to_owned()
                        />
                    }.into_any()
                } else {
                    view! {
                        <label class="filter">
                            <span>"Position"</span>
                            <select on:change=move |event| {
                                let value = event_target_value(&event);
                                selected_job.set((!value.is_empty()).then_some(value));
                            }>
                                <option value="">"Choose a position"</option>
                                {move || match jobs.get() {
                                    Some(Ok(rows)) => rows.into_iter().map(|row| {
                                        let id = text(&row, "id");
                                        let id_for_value = id.clone();
                                        let id_for_selected = id.clone();
                                        view! {
                                            <option
                                                value=id_for_value
                                                selected=move || selected_job.get().as_deref() == Some(id_for_selected.as_str())
                                            >
                                                {format!("{} · {}", text(&row, "key"), text(&row, "title"))}
                                            </option>
                                        }
                                    }).collect_view().into_any(),
                                    _ => view! { <option value="">"Reading positions…"</option> }.into_any(),
                                }}
                            </select>
                        </label>

                        <div class="grid two">
                            <div class="panel" data-testid="knowledge-effective">
                                <h2>"The effective configuration"</h2>
                                <p class="muted">
                                    "Current release, Draft and Compare are distinct views: a published
                                    release is immutable, a draft is the editable position definition, and
                                    a release is never mutated."
                                </p>
                                <nav class="tabs" role="tablist" aria-label="Effective configuration views" data-testid="knowledge-config-tabs">
                                    {CONFIG_VIEWS.into_iter().map(|(key, label)| view! {
                                        <button
                                            type="button"
                                            class="tab"
                                            role="tab"
                                            class:selected=move || config_view.get() == key
                                            aria-selected=move || (config_view.get() == key).to_string()
                                            data-testid=format!("knowledge-config-{key}")
                                            on:click=move |_| config_view.set(key.to_owned())
                                        >
                                            {label}
                                        </button>
                                    }).collect_view()}
                                </nav>
                                {move || match releases.get() {
                                    None => view! { <p class="muted">"Reading releases…"</p> }.into_any(),
                                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                                    Some(Ok(rows)) => {
                                        let job = selected_job.get();
                                        let job_row = match jobs.get() {
                                            Some(Ok(job_rows)) => job_rows.into_iter().find(|row| Some(text(row, "id")) == job),
                                            _ => None,
                                        };
                                        let latest = rows.into_iter().next();
                                        let draft_definition = job_row
                                            .as_ref()
                                            .and_then(|row| row.get("definition").cloned())
                                            .unwrap_or(Value::Null);
                                        let current_definition = latest
                                            .as_ref()
                                            .map(release_anatomy)
                                            .unwrap_or(Value::Null);
                                        let view = config_view.get();
                                        let (definition, label) = if view == "draft" {
                                            (
                                                draft_definition.clone(),
                                                "draft — the position's editable definition".to_owned(),
                                            )
                                        } else {
                                            match &latest {
                                                Some(release) => (
                                                    current_definition.clone(),
                                                    format!("release {} · {}", text(release, "release_hash"), text(release, "created_at")),
                                                ),
                                                None => (
                                                    draft_definition.clone(),
                                                    "draft — no release is published for this position yet".to_owned(),
                                                ),
                                            }
                                        };
                                        if definition.is_null() && view != "compare" {
                                            return view! {
                                                <Empty message="This position carries no anatomy yet. A release freezes it; the effective configuration appears here once it exists.".to_owned()/>
                                            }.into_any();
                                        }
                                        if view == "compare" {
                                            let compare_source = if latest.is_some() {
                                                "Current release snapshot vs the position's draft definition".to_owned()
                                            } else {
                                                "No published release to compare; the draft is the only definition".to_owned()
                                            };
                                            let rows_view = compare_definitions(&current_definition, &draft_definition)
                                                .into_iter()
                                                .map(|(key, current, draft, change)| view! {
                                                    <tr>
                                                        <td class="mono">{key}</td>
                                                        <td>{current}</td>
                                                        <td>{draft}</td>
                                                        <td>{change}</td>
                                                    </tr>
                                                })
                                                .collect_view();
                                            return view! {
                                                <p class="muted" data-testid="knowledge-compare-source">{compare_source}</p>
                                                <div class="tablewrap">
                                                    <table class="table" data-testid="knowledge-compare">
                                                        <thead><tr><th>"Setting"</th><th>"Current release"</th><th>"Draft"</th><th>"Change"</th></tr></thead>
                                                        <tbody>{rows_view}</tbody>
                                                    </table>
                                                </div>
                                            }.into_any();
                                        }
                                        let rows_view = sorted_definition_rows(&definition)
                                            .into_iter()
                                            .map(|(key, value)| view! {
                                                <tr>
                                                    <td class="mono">{key}</td>
                                                    <td>{value}</td>
                                                </tr>
                                            })
                                            .collect_view();
                                        let layers = latest
                                            .as_ref()
                                            .map(release_layer_rows)
                                            .unwrap_or_default();
                                        let layers_view = if view == "current" && !layers.is_empty() {
                                            view! {
                                                <h3>"Layer resolution"</h3>
                                                <table class="table" data-testid="knowledge-layers">
                                                    <thead><tr><th>"Setting"</th><th>"Originating layer"</th><th>"Effective value"</th><th>"Requirement"</th></tr></thead>
                                                    <tbody>
                                                        {layers.into_iter().map(|(kind, origin, value, required)| view! {
                                                            <tr>
                                                                <td class="mono">{kind}</td>
                                                                <td>{origin}</td>
                                                                <td>{value}</td>
                                                                <td>{required}</td>
                                                            </tr>
                                                        }).collect_view()}
                                                    </tbody>
                                                </table>
                                            }.into_any()
                                        } else if view == "current" {
                                            view! {
                                                <p class="muted">"No published release layer resolution exists for this position yet; the draft anatomy is shown as the effective configuration."</p>
                                            }.into_any()
                                        } else {
                                            view! {
                                                <p class="muted">"The draft anatomy is the catalogue definition; a release freezes it and pins the layer sources."</p>
                                            }.into_any()
                                        };
                                        view! {
                                            <p class="muted" data-testid="knowledge-source">{label}</p>
                                            <table class="table">
                                                <thead><tr><th>"Key"</th><th>"Value"</th></tr></thead>
                                                <tbody>{rows_view}</tbody>
                                            </table>
                                            {layers_view}
                                        }.into_any()
                                    }
                                }}
                            </div>

                            <div class="panel" data-testid="knowledge-departments">
                                <h2>"Departments and conflicts"</h2>
                                {move || match jobs.get() {
                                    None => view! { <p class="muted">"Reading positions…"</p> }.into_any(),
                                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                                    Some(Ok(rows)) => {
                                        let Some(selected) = selected_job.get() else {
                                            return view! { <Empty message="Choose a position to read its departments.".to_owned()/> }.into_any();
                                        };
                                        let Some(job) = rows.iter().find(|row| text(row, "id") == selected) else {
                                            return view! { <Empty message="That position is not in the tenant's catalogue.".to_owned()/> }.into_any();
                                        };
                                        let names = department_names();
                                        let placements: Vec<(String, String)> = job
                                            .get("departments")
                                            .and_then(Value::as_array)
                                            .map(|rows| rows.iter().map(|row| {
                                                let id = text(row, "department_id");
                                                let name = names.get(&id).cloned().unwrap_or_else(|| id.clone());
                                                (id, name)
                                            }).collect())
                                            .unwrap_or_default();
                                        let definition = job.get("definition").cloned().unwrap_or(Value::Null);
                                        let mut conflicts: Vec<(String, String, String, String)> = Vec::new();
                                        let mut any_peer = false;
                                        for (department_id, department_name) in &placements {
                                            for other in &rows {
                                                if text(other, "id") == selected {
                                                    continue;
                                                }
                                                let shares = other
                                                    .get("departments")
                                                    .and_then(Value::as_array)
                                                    .is_some_and(|rows| rows.iter().any(|row| text(row, "department_id") == *department_id));
                                                if !shares {
                                                    continue;
                                                }
                                                any_peer = true;
                                                let other_definition = other.get("definition").cloned().unwrap_or(Value::Null);
                                                for key in COMPARED_KEYS {
                                                    let mine = definition.get(key).cloned().unwrap_or(Value::Null);
                                                    let theirs = other_definition.get(key).cloned().unwrap_or(Value::Null);
                                                    if mine != theirs && !(mine.is_null() && theirs.is_null()) {
                                                        conflicts.push((
                                                            department_name.clone(),
                                                            text(other, "title"),
                                                            key.to_owned(),
                                                            format!("{} vs {}", mine, theirs),
                                                        ));
                                                    }
                                                }
                                            }
                                        }
                                        view! {
                                            <ul>
                                                {placements.into_iter().map(|(_, name)| view! { <li><StatusPill status="placed".to_owned()/> " " {name}</li> }).collect_view()}
                                            </ul>
                                            {if conflicts.is_empty() {
                                                if any_peer {
                                                    view! { <p class="muted">"No department conflict: every other position in these departments declares the same compared anatomy."</p> }.into_any()
                                                } else {
                                                    view! { <p class="muted">"No comparison: no other position shares these departments."</p> }.into_any()
                                                }
                                            } else {
                                                view! {
                                                    <h3>"Conflicts"</h3>
                                                    <table class="table" data-testid="knowledge-conflicts">
                                                        <thead><tr><th>"Department"</th><th>"Position"</th><th>"Key"</th><th>"Values"</th></tr></thead>
                                                        <tbody>
                                                            {conflicts.into_iter().map(|(department, position, key, values)| view! {
                                                                <tr>
                                                                    <td>{department}</td>
                                                                    <td>{position}</td>
                                                                    <td class="mono">{key}</td>
                                                                    <td>{values}</td>
                                                                </tr>
                                                            }).collect_view()}
                                                        </tbody>
                                                    </table>
                                                }.into_any()
                                            }}
                                        }.into_any()
                                    }
                                }}
                            </div>
                        </div>

                        <div class="grid two">
                            <div class="panel" data-testid="knowledge-contract">
                                <h2>"Knowledge contract"</h2>
                                <p class="muted">
                                    "The capability contract is the packs the capability pins as layered
                                    kinds and a versioned capability pack. Binding a pack applies to
                                    future runs; a live run keeps its pinned version."
                                </p>
                                {move || {
                                    if !ctx.has_action("capabilities.list") {
                                        return view! {
                                            <Planned title="Knowledge contract".to_owned() detail="capabilities.list is not in this role's manifest; the contract view is unavailable for this role.".to_owned()/>
                                        }.into_any();
                                    }
                                    view! {
                                        <label class="field">
                                            <span>"Capability"</span>
                                            <select on:change=move |event| {
                                                let value = event_target_value(&event);
                                                selected_capability.set((!value.is_empty()).then_some(value));
                                            }>
                                                <option value="">"Choose a capability"</option>
                                                {move || match capabilities.get() {
                                                    Some(Ok(rows)) => rows.into_iter().map(|row| {
                                                        let id = text(&row, "id");
                                                        let label = format!("{} · {}", text(&row, "code"), text(&row, "label"));
                                                        let id_for_selected = id.clone();
                                                        view! {
                                                            <option value=id selected=move || selected_capability.get().as_deref() == Some(id_for_selected.as_str())>
                                                                {label}
                                                            </option>
                                                        }
                                                    }).collect_view().into_any(),
                                                    _ => view! { <option value="">"Reading capabilities…"</option> }.into_any(),
                                                }}
                                            </select>
                                        </label>
                                        {move || match capability_detail.get() {
                                            None => view! { <p class="muted">"Reading the capability contract…"</p> }.into_any(),
                                            Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                                            Some(Ok(detail)) if detail.is_null() => view! {
                                                <Empty message="Choose a capability to read its contract.".to_owned()/>
                                            }.into_any(),
                                            Some(Ok(detail)) => {
                                                let code = text(&detail, "code");
                                                let label = text(&detail, "label");
                                                let status = text(&detail, "status");
                                                let ready = detail.get("ready").and_then(Value::as_bool).unwrap_or(false);
                                                let readiness_line = format!(
                                                    "{code} · {label} · {status} · {}",
                                                    if ready { "ready" } else { "blocked" }
                                                );
                                                let blocking: Vec<String> = detail
                                                    .get("blocking")
                                                    .and_then(Value::as_array)
                                                    .map(|rows| rows.iter().map(|row| format!("{}: {}", text(row, "field"), text(row, "detail"))).collect())
                                                    .unwrap_or_default();
                                                let knowledge = detail.get("knowledge").and_then(Value::as_array).cloned().unwrap_or_default();
                                                let readiness = view! {
                                                    <p class="muted" data-testid="knowledge-contract-readiness">{readiness_line}</p>
                                                }.into_any();
                                                let blocking_view = (!blocking.is_empty()).then(|| view! {
                                                    <ul class="muted">{blocking.into_iter().map(|line| view! { <li>{line}</li> }).collect_view()}</ul>
                                                });
                                                let packs_view = if knowledge.is_empty() {
                                                    view! {
                                                        <Empty message="No pack is bound to this capability: a required run refuses before the first step.".to_owned()/>
                                                    }.into_any()
                                                } else {
                                                    view! {
                                                        <table class="table" data-testid="knowledge-contract-packs">
                                                            <thead><tr><th>"Pack"</th><th class="num">"Version"</th><th>"Required"</th><th class="num">"Min score"</th></tr></thead>
                                                            <tbody>
                                                                {knowledge.into_iter().map(|row| {
                                                                    let pack = text(&row, "pack_key");
                                                                    let version = row.get("pack_version").and_then(Value::as_i64).map(|value| value.to_string()).unwrap_or_else(|| "—".to_owned());
                                                                    let required = if row.get("required").and_then(Value::as_bool).unwrap_or(false) { "required" } else { "optional" };
                                                                    let min = row.get("min_score").and_then(Value::as_f64).map(|value| format!("{value:.2}")).unwrap_or_else(|| "—".to_owned());
                                                                    view! {
                                                                        <tr>
                                                                            <td class="mono">{pack}</td>
                                                                            <td class="num">{version}</td>
                                                                            <td>{required}</td>
                                                                            <td class="num">{min}</td>
                                                                        </tr>
                                                                    }
                                                                }).collect_view()}
                                                            </tbody>
                                                        </table>
                                                    }.into_any()
                                                };
                                                view! {
                                                    {readiness}
                                                    {blocking_view}
                                                    {packs_view}
                                                }.into_any()
                                            }
                                        }}
                                        {move || {
                                            if !ctx.has_action("capabilities.bind_knowledge") {
                                                return view! {
                                                    <p class="muted" data-testid="knowledge-contract-gate">
                                                        "capabilities.bind_knowledge is not in this role's manifest; the contract editor is unavailable for this role."
                                                    </p>
                                                }.into_any();
                                            }
                                            view! {
                                                <h3>"Bind a pack"</h3>
                                                <form class="toolbar" on:submit=move |event| {
                                                    event.prevent_default();
                                                    bind_pack(());
                                                }>
                                                    <label class="field">
                                                        <span>"Pack key"</span>
                                                        <input type="text" placeholder="capability pack key"
                                                            prop:value=move || pack_key.get()
                                                            on:input=move |event| pack_key.set(event_target_value(&event))/>
                                                    </label>
                                                    <label class="field">
                                                        <span>"Pack version"</span>
                                                        <input type="number" min="1"
                                                            prop:value=move || pack_version.get()
                                                            on:input=move |event| pack_version.set(event_target_value(&event))/>
                                                    </label>
                                                    <label class="field">
                                                        <span>"Min score (optional)"</span>
                                                        <input type="number" step="0.01"
                                                            prop:value=move || min_score.get()
                                                            on:input=move |event| min_score.set(event_target_value(&event))/>
                                                    </label>
                                                    <label class="field">
                                                        <span>"Required"</span>
                                                        <input type="checkbox"
                                                            prop:checked=move || required_pack.get()
                                                            on:change=move |event| required_pack.set(event_target_checked(&event))/>
                                                    </label>
                                                    <button class="btn" type="submit" disabled=move || contract_busy.get()>"Bind pack"</button>
                                                </form>
                                                {move || contract_notice.get().map(|message| view! {
                                                    <p class="muted" data-testid="knowledge-contract-notice">{message}</p>
                                                })}
                                            }.into_any()
                                        }}
                                    }.into_any()
                                }}
                            </div>

                            <div class="panel" data-testid="knowledge-memory-policy">
                                <h2>"Memory policy"</h2>
                                <p class="muted">
                                    "The job release carries the memory policy — recall scope, hot/cold
                                    and write rules. The effective value is read from the current
                                    release; the editor saves the position's draft definition, never a
                                    published release."
                                </p>
                                {move || {
                                    let selected = selected_job.get();
                                    let rows = match jobs.get() {
                                        Some(Ok(rows)) => rows,
                                        Some(Err(error)) => return view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                                        None => return view! { <p class="muted">"Reading positions…"</p> }.into_any(),
                                    };
                                    let Some(selected_id) = selected else {
                                        return view! { <Empty message="Choose a position to read its memory policy.".to_owned()/> }.into_any();
                                    };
                                    let Some(job_row) = rows.into_iter().find(|row| text(row, "id") == selected_id) else {
                                        return view! { <Empty message="That position is not in the tenant's catalogue.".to_owned()/> }.into_any();
                                    };
                                    let effective = match releases.get() {
                                        Some(Ok(release_rows)) => release_rows
                                            .into_iter()
                                            .next()
                                            .and_then(|release| release_anatomy(&release).get("memory").cloned()),
                                        _ => None,
                                    };
                                    let draft_value = job_row
                                        .get("definition")
                                        .and_then(|definition| definition.get("memory"))
                                        .cloned();
                                    let effective_text = effective
                                        .as_ref()
                                        .map(value_text)
                                        .unwrap_or_else(|| "—".to_owned());
                                    let draft_text = draft_value
                                        .as_ref()
                                        .map(value_text)
                                        .unwrap_or_else(|| "—".to_owned());
                                    let policy_line = format!("Effective policy: {effective_text} · Draft: {draft_text}");
                                    let job_id = text(&job_row, "id");
                                    let version = job_row.get("version").and_then(Value::as_i64).unwrap_or(0);
                                    let base_definition = job_row
                                        .get("definition")
                                        .cloned()
                                        .filter(|value| value.is_object())
                                        .unwrap_or_else(|| serde_json::json!({}));
                                    let id_for_click = job_id.clone();
                                    let editor = if ctx.has_action("job_catalogue.update") {
                                        view! {
                                            <form class="toolbar" on:submit=move |event| {
                                                event.prevent_default();
                                                let raw = memory_draft.get_untracked();
                                                let value = serde_json::from_str::<Value>(&raw)
                                                    .unwrap_or(Value::String(raw));
                                                let mut next_definition = base_definition.clone();
                                                if let Some(object) = next_definition.as_object_mut() {
                                                    object.insert("memory".to_owned(), value);
                                                }
                                                let update_id = id_for_click.clone();
                                                let client = ctx.client();
                                                memory_busy.set(true);
                                                leptos::task::spawn_local(async move {
                                                    match client
                                                        .invoke(
                                                            "job_catalogue.update",
                                                            serde_json::json!({
                                                                "id": update_id,
                                                                "version": version,
                                                                "definition": next_definition,
                                                            }),
                                                            InvokeOptions::default(),
                                                        )
                                                        .await
                                                    {
                                                        Ok(_) => {
                                                            memory_notice.set(Some(
                                                                "Memory policy draft saved on the position definition; the published release is unchanged until a new release is published."
                                                                    .to_owned(),
                                                            ));
                                                            refresh.update(|n| *n += 1);
                                                        }
                                                        Err(error) => memory_notice.set(Some(format!("Refused · {error}"))),
                                                    }
                                                    memory_busy.set(false);
                                                });
                                            }>
                                                <label class="field">
                                                    <span>"Draft memory policy"</span>
                                                    <input type="text" placeholder="recall scope, hot/cold and write rules (JSON)"
                                                        prop:value=move || memory_draft.get()
                                                        on:input=move |event| memory_draft.set(event_target_value(&event))/>
                                                </label>
                                                <button class="btn" type="submit" disabled=move || memory_busy.get()>"Save memory policy draft"</button>
                                            </form>
                                        }.into_any()
                                    } else {
                                        view! {
                                            <p class="muted" data-testid="knowledge-memory-policy-gate">
                                                "job_catalogue.update is not in this role's manifest; the memory policy editor is unavailable for this role."
                                            </p>
                                        }.into_any()
                                    };
                                    view! {
                                        <p class="muted" data-testid="knowledge-memory-policy-effective">{policy_line}</p>
                                        {editor}
                                        {move || memory_notice.get().map(|message| view! {
                                            <p class="muted" data-testid="knowledge-memory-policy-notice">{message}</p>
                                        })}
                                    }.into_any()
                                }}
                            </div>
                        </div>
                    }.into_any()
                }
            }}
        </section>
    }
}

// ── the knowledge and memory workbench (issue #2670) ──────────────────────────────────────

/// The six flows a reader moves between without hunting three screens and the run inspector.
/// `tab=` is the URL facet; an unknown value opens `configuration`.
const WORKBENCH_TABS: [(&str, &str); 6] = [
    ("configuration", "Effective configuration"),
    ("sources", "Sources & retrieval"),
    ("memory", "Memory"),
    ("explain", "Explain context"),
    ("evaluation", "Evaluation"),
    ("review", "Review & release"),
];

fn workbench_tab(value: &str) -> String {
    if WORKBENCH_TABS.iter().any(|(key, _)| *key == value) {
        value.to_owned()
    } else {
        "configuration".to_owned()
    }
}

/// The old `/knowledge/sources` and `/knowledge/memory` paths open the matching tab.
fn tab_from_path(path: &str) -> Option<&'static str> {
    if path.ends_with("/knowledge/sources") {
        Some("sources")
    } else if path.ends_with("/knowledge/memory") {
        Some("memory")
    } else {
        None
    }
}

#[component]
pub fn KnowledgeScreen() -> impl IntoView {
    let location = use_location();
    let query = use_query_map();
    let navigate = use_navigate();
    let initial = tab_from_path(&location.pathname.get_untracked())
        .map(str::to_owned)
        .unwrap_or_else(|| workbench_tab(&query.get_untracked().get("tab").unwrap_or_default()));
    let tab = RwSignal::new(initial);

    // The URL is the state in both directions: a reload keeps the tab, and Back restores the
    // previous flow.
    Effect::new(move |_| {
        let path = location.pathname.get();
        let requested = tab_from_path(&path)
            .map(str::to_owned)
            .unwrap_or_else(|| workbench_tab(&query.get().get("tab").unwrap_or_default()));
        if requested != tab.get_untracked() {
            tab.set(requested);
        }
    });

    view! {
        <section class="screen" data-testid="knowledge-workbench-screen">
            <header class="screen-head">
                <div>
                    <h1>"Knowledge & memory"</h1>
                    <p class="muted">
                        "Inspect, explain, test, revise, review and release the tenant's knowledge and
                        memory rows from one workbench. Every flow reads the rows the server serves."
                    </p>
                </div>
            </header>
            <nav
                class="tabs"
                aria-label="Knowledge workbench tabs"
                data-testid="knowledge-workbench"
            >
                {WORKBENCH_TABS
                    .into_iter()
                    .map(|(key, label)| {
                        let active = move || tab.get() == key;
                        let navigate = navigate.clone();
                        view! {
                            <button
                                type="button"
                                class="tab"
                                class:selected=active
                                data-testid=format!("knowledge-tab-{key}")
                                on:click=move |_| {
                                    tab.set(key.to_owned());
                                    navigate(
                                        &format!("/knowledge?tab={key}"),
                                        NavigateOptions::default(),
                                    );
                                }
                            >
                                {label}
                            </button>
                        }
                    })
                    .collect_view()}
            </nav>
            {move || match tab.get().as_str() {
                "sources" => view! { <SourcesScreen embedded=true/> }.into_any(),
                "memory" => view! { <MemoryScreen embedded=true/> }.into_any(),
                "explain" => view! { <ExplainContextTab/> }.into_any(),
                "evaluation" => view! { <EvaluationTab/> }.into_any(),
                "review" => view! { <ReviewTab/> }.into_any(),
                _ => view! { <KnowledgeDesignBody/> }.into_any(),
            }}
        </section>
    }
}

/// Explain context — the workbench entry into each run's Context panel.
#[component]
fn ExplainContextTab() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let refresh = RwSignal::new(0_u32);
    let runs = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move {
            if !ctx.has_action("runs.list") {
                return Ok(Vec::new());
            }
            // The Explain tab lists the newest 25 runs as a recent sample, not the full history.
            read_rows(&client, "runs.list", json!({ "limit": 25 })).await
        }
    });
    let retry = Callback::new(move |_| refresh.update(|n| *n += 1));

    view! {
        <div class="panel" data-testid="knowledge-explain-tab">
            <h2>"Explain context"</h2>
            <p class="muted">
                "Every run records the executor, binding pin, release hash and prompt hash it
                compiled. Open a run's Context panel to see what was recorded; the retrieved and
                excluded entries are read through runs.context_get and named as a gate only when
                that action is absent from the role's manifest. The table is the newest 25 runs;
                the Runs screen carries the full history."
            </p>
            {move || if !ctx.has_action("runs.list") {
                view! {
                    <Planned
                        title="Run context".to_owned()
                        detail="runs.list is not in this role's manifest, so the runs with a context panel are unavailable to your role.".to_owned()
                    />
                }.into_any()
            } else {
                match runs.get() {
                    None => view! { <p class="muted">"Reading runs…"</p> }.into_any(),
                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                    Some(Ok(rows)) if rows.is_empty() => view! {
                        <Empty message="No run in this tenant yet; a run's context panel appears once one has executed.".to_owned()/>
                    }.into_any(),
                    Some(Ok(rows)) => view! {
                        <table class="table" data-testid="explain-runs">
                            <thead><tr><th>"Run"</th><th>"Status"</th><th>"Executor"</th><th></th></tr></thead>
                            <tbody>
                                {rows.into_iter().map(|row| {
                                    let id = text(&row, "id");
                                    let executor = row
                                        .get("executor_kind")
                                        .and_then(Value::as_str)
                                        .unwrap_or("—")
                                        .to_owned();
                                    view! {
                                        <tr>
                                            <td class="mono">{short_run(&id)}</td>
                                            <td><StatusPill status=text(&row, "status")/></td>
                                            <td class="mono">{executor}</td>
                                            <td>
                                                <A href=format!("/runs/{id}#run-context")>
                                                    "Explain context"
                                                </A>
                                            </td>
                                        </tr>
                                    }
                                }).collect_view()}
                            </tbody>
                        </table>
                    }.into_any(),
                }
            }}
        </div>
    }
}

fn short_run(id: &str) -> String {
    if id.is_empty() {
        "—".to_owned()
    } else {
        id.chars().take(8).collect()
    }
}

/// Object evaluation — chooses a subject and opens `/evals?subject=<kind>&id=<id>`.
#[component]
fn EvaluationTab() -> impl IntoView {
    let navigate = use_navigate();
    let kind = RwSignal::new("process".to_owned());
    let id = RwSignal::new(String::new());
    let kinds = [
        "completions",
        "copilot",
        "process",
        "external",
        "agent_run",
        "prompt",
    ];
    let open = move |_| {
        let target = format!(
            "/evals?subject={}&id={}",
            kind.get_untracked().trim(),
            id.get_untracked().trim()
        );
        navigate(&target, NavigateOptions::default());
    };
    view! {
        <div class="panel" data-testid="knowledge-evaluation-tab">
            <h2>"Object evaluation"</h2>
            <p class="muted">
                "An eval instrument measures one flow; choose its subject kind and the object id, and
                the Evaluation studio opens filtered to that subject."
            </p>
            <form class="toolbar" on:submit=move |event| {
                event.prevent_default();
                open(());
            }>
                <label class="field">
                    <span>"Subject kind"</span>
                    <select on:change=move |event| kind.set(event_target_value(&event))>
                        {kinds.into_iter().map(|value| view! {
                            <option value=value selected=move || kind.get() == value>{value}</option>
                        }).collect_view()}
                    </select>
                </label>
                <label class="field">
                    <span>"Object id"</span>
                    <input
                        type="text"
                        placeholder="the object id for the chosen subject kind"
                        prop:value=move || id.get()
                        on:input=move |event| id.set(event_target_value(&event))
                    />
                </label>
                <button class="btn" type="submit">"Open evaluation"</button>
                <A href="/evals" attr:class="btn small">"All evaluation instruments"</A>
            </form>
        </div>
    }
}

/// A pending approval row, as `approvals.list` returns it.
#[derive(Clone, Debug, Default, serde::Deserialize)]
struct ReviewApproval {
    #[serde(default)]
    id: String,
    #[serde(default)]
    gate: String,
    #[serde(default)]
    kind: String,
    #[serde(default)]
    project_id: Option<String>,
    #[serde(default)]
    status: String,
}

/// One needs-review row, as `review.inbox` returns it.
#[derive(Clone, Debug, Default, serde::Deserialize)]
struct ReviewInboxItem {
    #[serde(default)]
    id: String,
    #[serde(default)]
    run_id: String,
    #[serde(default)]
    requested_by: String,
    #[serde(default)]
    state: String,
}

fn inbox_items(output: Value) -> Vec<ReviewInboxItem> {
    let items = if output.is_array() {
        output
    } else {
        output
            .get("items")
            .cloned()
            .unwrap_or(Value::Array(Vec::new()))
    };
    serde_json::from_value::<Vec<ReviewInboxItem>>(items).unwrap_or_default()
}

/// Review and release — the pending approvals and the needs-review inbox, each row linked.
#[component]
fn ReviewTab() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let refresh = RwSignal::new(0_u32);

    let approvals = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move {
            if !ctx.has_action("approvals.list") {
                return Ok(Vec::<ReviewApproval>::new());
            }
            let rows = read_all_rows(
                &client,
                "approvals.list",
                json!({ "status": "pending", "limit": 50 }),
            )
            .await?;
            serde_json::from_value::<Vec<ReviewApproval>>(Value::Array(rows))
                .map_err(|error| ApiError::Network(format!("approvals: {error}")))
        }
    });

    let inbox = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move {
            if !ctx.has_action("review.inbox") {
                return Ok(Vec::<ReviewInboxItem>::new());
            }
            client
                .invoke("review.inbox", json!({}), InvokeOptions::default())
                .await
                .map(|invocation| inbox_items(invocation.output))
        }
    });

    let retry = Callback::new(move |_| refresh.update(|n| *n += 1));

    view! {
        <div class="panel" data-testid="knowledge-review-tab">
            <h2>"Review and release"</h2>
            <p class="muted">
                "The queues that hold a release: pending approvals and the needs-review inbox. The
                gates are the server's own; nothing here publishes itself."
            </p>
            <h3>"Pending approvals"</h3>
            {move || if !ctx.has_action("approvals.list") {
                view! {
                    <p class="muted" role="note">
                        "approvals.list is not in this role's manifest, so the pending approvals are unavailable to your role."
                    </p>
                }.into_any()
            } else {
                match approvals.get() {
                    None => view! { <p class="muted">"Reading approvals…"</p> }.into_any(),
                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                    Some(Ok(rows)) if rows.is_empty() => view! {
                        <Empty message="No pending approval in this tenant.".to_owned()/>
                    }.into_any(),
                    Some(Ok(rows)) => view! {
                        <table class="table" data-testid="knowledge-review-approvals">
                            <thead><tr><th>"Approval"</th><th>"Gate"</th><th>"Kind"</th><th>"Project"</th><th>"Status"</th><th></th></tr></thead>
                            <tbody>
                                {rows.into_iter().map(|row| view! {
                                    <tr>
                                        <td class="mono">{short_run(&row.id)}</td>
                                        <td>{row.gate}</td>
                                        <td>{row.kind}</td>
                                        <td class="mono">{row.project_id.unwrap_or_else(|| "—".to_owned())}</td>
                                        <td><StatusPill status=row.status/></td>
                                        <td><A href="/approvals">"Open approval"</A></td>
                                    </tr>
                                }).collect_view()}
                            </tbody>
                        </table>
                    }.into_any(),
                }
            }}
            <h3>"Needs review"</h3>
            {move || if !ctx.has_action("review.inbox") {
                view! {
                    <p class="muted" role="note">
                        "review.inbox is not in this role's manifest, so the needs-review queue is unavailable to your role."
                    </p>
                }.into_any()
            } else {
                match inbox.get() {
                    None => view! { <p class="muted">"Reading the review inbox…"</p> }.into_any(),
                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                    Some(Ok(items)) if items.is_empty() => view! {
                        <Empty message="No run is waiting for review.".to_owned()/>
                    }.into_any(),
                    Some(Ok(items)) => view! {
                        <table class="table" data-testid="knowledge-review-inbox">
                            <thead><tr><th>"Item"</th><th>"Run"</th><th>"Requested by"</th><th>"State"</th></tr></thead>
                            <tbody>
                                {items.into_iter().map(|item| view! {
                                    <tr>
                                        <td class="mono">{short_run(&item.id)}</td>
                                        <td>
                                            <A href=format!("/runs/{}", item.run_id)>
                                                {short_run(&item.run_id)}
                                            </A>
                                        </td>
                                        <td class="mono">{short_run(&item.requested_by)}</td>
                                        <td><StatusPill status=item.state/></td>
                                    </tr>
                                }).collect_view()}
                            </tbody>
                        </table>
                    }.into_any(),
                }
            }}
        </div>
    }
}
