//! Knowledge design — the effective configuration of a released position and the department
//! conflicts around it (T18-5, #566; SPEC_V2 §10.5.2).
//!
//! The effective configuration is the position's immutable release definition
//! (`job_releases.list`), not the editable draft: a release is what a binding pins. The
//! department view joins the position's ordered placements (`job_catalogue.list` →
//! `departments.list`) and compares the anatomy of every other position in the same department;
//! a differing `model_ref`, `knowledge`, `memory`, `executor_kind` or `prompt_recipe` is a real
//! divergence in the tenant's rows, shown with both values. Nothing is invented: a position with
//! no release says "draft", and a department with no other position says "no comparison".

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
use crate::screens::v2_data::{read_rows, text};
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

#[component]
fn KnowledgeDesignBody() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let refresh = RwSignal::new(0_u32);
    let selected_job = RwSignal::new(Option::<String>::None);

    let jobs = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move {
            if !ctx.has_action("job_catalogue.list") {
                return Ok(Vec::new());
            }
            read_rows(&client, "job_catalogue.list", serde_json::json!({})).await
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
            read_rows(&client, "departments.list", serde_json::json!({})).await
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
            read_rows(
                &client,
                "job_releases.list",
                serde_json::json!({ "job_id": job }),
            )
            .await
        }
    });

    let retry = Callback::new(move |_| refresh.update(|n| *n += 1));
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
                            detail="job_catalogue.list is not in this role's manifest. The design view appears when the action lands, not before.".to_owned()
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
                                {move || match releases.get() {
                                    None => view! { <p class="muted">"Reading releases…"</p> }.into_any(),
                                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                                    Some(Ok(rows)) => {
                                        let job = selected_job.get();
                                        let job_row = match jobs.get() {
                                            Some(Ok(rows)) => rows.into_iter().find(|row| Some(text(row, "id")) == job),
                                            _ => None,
                                        };
                                        let latest = rows.into_iter().next();
                                        let (definition, label) = match latest {
                                            Some(release) => (
                                                release.get("definition").cloned().unwrap_or(Value::Null),
                                                format!("release {} · {}", text(&release, "release_hash"), text(&release, "created_at")),
                                            ),
                                            None => (
                                                job_row.as_ref().and_then(|row| row.get("definition").cloned()).unwrap_or(Value::Null),
                                                "draft — no release is published for this position yet".to_owned(),
                                            ),
                                        };
                                        if definition.is_null() {
                                            return view! {
                                                <Empty message="This position carries no anatomy yet. A release freezes it; the effective configuration appears here once it exists.".to_owned()/>
                                            }.into_any();
                                        }
                                        let rows_view = match definition.as_object() {
                                            Some(object) => object
                                                .iter()
                                                .map(|(key, value)| view! {
                                                    <tr>
                                                        <td class="mono">{key.clone()}</td>
                                                        <td>{value.to_string()}</td>
                                                    </tr>
                                                })
                                                .collect_view()
                                                .into_any(),
                                            None => view! { <tr><td colspan="2">"—"</td></tr> }.into_any(),
                                        };
                                        view! {
                                            <p class="muted" data-testid="knowledge-source">{label}</p>
                                            <table class="table">
                                                <thead><tr><th>"Key"</th><th>"Value"</th></tr></thead>
                                                <tbody>{rows_view}</tbody>
                                            </table>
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
                                                view! { <p class="muted">"No department conflict: every other position in these departments declares the same compared anatomy."</p> }.into_any()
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
                excluded entries are named as a gate wherever no read provides them."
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
    let kinds = ["completions", "copilot", "process", "external", "agent_run"];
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
                        placeholder="the source, procedure, job or memory id"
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
            let rows = read_rows(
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
