//! Projects — the index and the project workspace (SPEC_V2 §10.5.1).
//!
//! `/projects` lists the tenant's projects with their programme, status, type and phase.
//! `/projects/:project_id` is the project's home: an overview (boards and the WBS summary), the
//! Deliverables tab (the register scoped to this project, from `outputs_data`) and the Work
//! packages tab (the WBS `work_package` nodes and their §5.8 spec). Every read is an existing
//! one; the workspace adds no action.

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::{
    NavigateOptions,
    hooks::{use_navigate, use_params_map, use_query_map},
};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::api::{ApiError, InvokeOptions, Page};
use crate::components::{Empty, ErrorPanel, StatusPill};
use crate::models::{ProgrammeOut, ProjectOut, ProjectView};
use crate::screens::outputs::ProjectDeliverables;
use crate::screens::v2::load_projects;
use crate::screens::work_package::WorkPackagePanel;
use crate::state::AppCtx;

fn options() -> InvokeOptions {
    InvokeOptions::default()
}

fn string(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

#[derive(Clone, Debug, Default, Deserialize)]
struct WbsRow {
    #[serde(default)]
    id: String,
    #[serde(default)]
    kind: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    card_id: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

// ── the index ─────────────────────────────────────────────────────────────────────────────

#[component]
pub fn ProjectsIndex() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let programme = RwSignal::new(String::new());
    let status = RwSignal::new(String::new());
    let search = RwSignal::new(String::new());

    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let client = ctx.client();
        let read_programmes = ctx.has_action("programmes.list");
        async move {
            let projects = load_projects(&client).await?;
            let programmes = if read_programmes {
                client
                    .invoke("programmes.list", json!({ "limit": 200 }), options())
                    .await
                    .ok()
                    .and_then(|invocation| {
                        serde_json::from_value::<Page<ProgrammeOut>>(invocation.output).ok()
                    })
                    .map(|page| page.items)
                    .unwrap_or_default()
            } else {
                Vec::new()
            };
            Ok::<_, ApiError>((projects, programmes))
        }
    });
    let retry = Callback::new(move |_| data.refetch());

    view! {
        <div class="page" data-ds="studio" aria-labelledby="projects-title" data-testid="projects-index">
            <div class="page-head">
                <div>
                    <span class="eyebrow">{move || match ctx.active_tenant() {
                        Some(tenant) => format!("Tenant workspace · role {}", crate::app::role_label(&tenant.role)),
                        None => "Tenant workspace".to_owned(),
                    }}</span>
                    <h1 id="projects-title">"Projects"</h1>
                    <p class="muted">
                        "The tenant's delivery projects, their programme, status, type and phase. Open a project for its deliverables, its boards and its work-package specs."
                    </p>
                </div>
            </div>
            {move || match data.get() {
                None => view! { <p class="muted">"Reading the projects…"</p> }.into_any(),
                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                Some(Ok((projects, programmes))) => {
                    let programme_map: std::collections::HashMap<String, String> = programmes
                        .iter()
                        .map(|programme| (programme.id.clone(), programme.name.clone()))
                        .collect();
                    // The status vocabulary is the tenant's, not the filtered set's, so choosing
                    // one status cannot hide the others from the picker.
                    let mut statuses: Vec<String> = Vec::new();
                    for project in &projects {
                        if !statuses.contains(&project.status) {
                            statuses.push(project.status.clone());
                        }
                    }
                    let rows: Vec<ProjectOut> = projects
                        .into_iter()
                        .filter(|project| {
                            programme.get().is_empty()
                                || project.programme_id.as_deref() == Some(programme.get().as_str())
                        })
                        .filter(|project| status.get().is_empty() || project.status == status.get())
                        .filter(|project| {
                            let needle = search.get().to_lowercase();
                            needle.is_empty()
                                || format!("{} {} {}", project.key, project.name, project.description)
                                    .to_lowercase()
                                    .contains(&needle)
                        })
                        .collect();
                    view! {
                        <div class="filterbar">
                            <label class="field">
                                <span>"Programme"</span>
                                <select prop:value=move || programme.get() on:change=move |event| programme.set(event_target_value(&event))>
                                    <option value="">"All programmes"</option>
                                    {programmes.iter().map(|programme| view! {
                                        <option value=programme.id.clone()>{programme.name.clone()}</option>
                                    }).collect_view()}
                                </select>
                            </label>
                            <label class="field">
                                <span>"Status"</span>
                                <select prop:value=move || status.get() on:change=move |event| status.set(event_target_value(&event))>
                                    <option value="">"Any status"</option>
                                    {statuses.into_iter().map(|value| view! {
                                        <option value=value.clone()>{value.clone()}</option>
                                    }).collect_view()}
                                </select>
                            </label>
                            <label class="field">
                                <span>"Search"</span>
                                <input type="text" on:input=move |event| search.set(event_target_value(&event))/>
                            </label>
                            <span class="mono muted">{format!("{} project(s)", rows.len())}</span>
                        </div>
                        {if rows.is_empty() {
                            view! { <Empty message="No project matches these filters.".to_owned()/> }.into_any()
                        } else {
                            view! {
                                <table class="table" data-testid="projects-table">
                                    <thead>
                                        <tr><th>"Key"</th><th>"Project"</th><th>"Programme"</th><th>"Status"</th><th>"Type"</th><th>"Phase"</th></tr>
                                    </thead>
                                    <tbody>
                                        {rows.into_iter().map(|project| {
                                            let href = format!("/projects/{}?tab=overview", project.id);
                                            let programme_name = project
                                                .programme_id
                                                .as_deref()
                                                .and_then(|id| programme_map.get(id).cloned())
                                                .unwrap_or_else(|| "—".to_owned());
                                            view! {
                                                <tr data-testid="projects-row" data-project=project.id.clone()>
                                                    <td><strong>{project.key.clone()}</strong></td>
                                                    <td>
                                                        <A href=href>{project.name.clone()}</A>
                                                        {(!project.description.is_empty()).then(|| view! {
                                                            <div class="muted"><small>{project.description.clone()}</small></div>
                                                        })}
                                                    </td>
                                                    <td>{programme_name}</td>
                                                    <td><StatusPill status=project.status.clone()/></td>
                                                    <td>{project.project_type_code.clone().unwrap_or_else(|| "—".to_owned())}</td>
                                                    <td>{project.phase_code.clone().unwrap_or_else(|| "—".to_owned())}</td>
                                                </tr>
                                            }
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            }.into_any()
                        }}
                    }.into_any()
                }
            }}
        </div>
    }
}

// ── the workspace ─────────────────────────────────────────────────────────────────────────

const TABS: [(&str, &str); 3] = [
    ("overview", "Overview"),
    ("deliverables", "Deliverables"),
    ("work-packages", "Work packages"),
];

#[component]
pub fn ProjectWorkspace() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let params = use_params_map();
    let query = use_query_map();
    let project_id = move || params.get().get("project_id").unwrap_or_default();
    let tab = RwSignal::new({
        let value = query.get_untracked().get("tab").unwrap_or_default();
        if TABS.iter().any(|(key, _)| *key == value) {
            value
        } else {
            "overview".to_owned()
        }
    });
    let selected_wp = RwSignal::new(String::new());
    let refresh = RwSignal::new(0u32);
    let navigate = use_navigate();
    Effect::new(move |_| {
        let value = tab.get();
        let id = params.get().get("project_id").unwrap_or_default();
        navigate(
            &format!("/projects/{id}?tab={value}"),
            NavigateOptions {
                replace: true,
                ..NavigateOptions::default()
            },
        );
    });

    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let id = project_id();
        let client = ctx.client();
        let read_programmes = ctx.has_action("programmes.list");
        let read_wbs = ctx.has_action("wbs.list");
        async move {
            if id.is_empty() {
                return Err(ApiError::NotFound("no project id in the route".to_owned()));
            }
            let view: ProjectView = serde_json::from_value(
                client
                    .get(&format!("/api/projects/{id}"))
                    .await
                    .map_err(|error| ApiError::Network(format!("the project: {error}")))?,
            )
            .map_err(|error| ApiError::Network(format!("the project: {error}")))?;
            let programmes = if read_programmes {
                client
                    .invoke("programmes.list", json!({ "limit": 200 }), options())
                    .await
                    .ok()
                    .and_then(|invocation| {
                        serde_json::from_value::<Page<ProgrammeOut>>(invocation.output).ok()
                    })
                    .map(|page| page.items)
                    .unwrap_or_default()
            } else {
                Vec::new()
            };
            let wbs: Vec<WbsRow> = if read_wbs {
                client
                    .invoke("wbs.list", json!({ "project_id": id }), options())
                    .await
                    .ok()
                    .and_then(|invocation| {
                        invocation
                            .output
                            .get("items")
                            .and_then(Value::as_array)
                            .map(|rows| {
                                rows.iter()
                                    .filter_map(|row| serde_json::from_value(row.clone()).ok())
                                    .collect()
                            })
                    })
                    .unwrap_or_default()
            } else {
                Vec::new()
            };
            Ok::<_, ApiError>((view, programmes, wbs))
        }
    });
    let retry = Callback::new(move |_| data.refetch());

    view! {
        <div class="page" data-ds="studio" aria-labelledby="project-title" data-testid="project-workspace">
            {move || match data.get() {
                None => view! { <p class="muted">"Reading the project…"</p> }.into_any(),
                Some(Err(error)) => view! {
                    <div class="panel problem" role="alert">
                        <h2>"The project did not load"</h2>
                        <p>{error.to_string()}</p>
                        <button class="btn" on:click=move |_| retry.run(())>"Try again"</button>
                    </div>
                }.into_any(),
                Some(Ok((view, programmes, wbs))) => {
                    let project = view.project;
                    let programme_name = project
                        .programme_id
                        .as_deref()
                        .and_then(|id| programmes.iter().find(|programme| programme.id == id))
                        .map(|programme| programme.name.clone())
                        .unwrap_or_else(|| "—".to_owned());
                    let boards = view.boards;
                    let wbs_for_overview = wbs.clone();
                    let wbs_for_packages = wbs.clone();
                    let project_for_header = project.clone();
                    view! {
                        <div class="page-head">
                            <div>
                                <span class="eyebrow">{format!("{} · {}", programme_name, project_for_header.key)}</span>
                                <h1 id="project-title">{project_for_header.name.clone()}</h1>
                                <p class="muted">
                                    {format!(
                                        "{} · {} · phase {}",
                                        project_for_header.status,
                                        project_for_header.project_type_code.clone().unwrap_or_else(|| "no type".to_owned()),
                                        project_for_header.phase_code.clone().unwrap_or_else(|| "—".to_owned()),
                                    )}
                                </p>
                            </div>
                            <div class="row">
                                <A href=format!("/outputs?project={}", project_for_header.id)>"Outputs ↗"</A>
                                <A href="/plan">"Plan ↗"</A>
                            </div>
                        </div>
                        <nav class="tabs" aria-label="Project tabs">
                            {TABS.into_iter().map(|(key, label)| {
                                let active = move || tab.get() == key;
                                view! {
                                    <button
                                        type="button"
                                        class="tab"
                                        class:selected=active
                                        data-testid=format!("project-tab-{key}")
                                        on:click=move |_| {
                                            tab.set(key.to_owned());
                                        }
                                    >
                                        {label}
                                    </button>
                                }
                            }).collect_view()}
                        </nav>
                        {move || match tab.get().as_str() {
                            "deliverables" => view! {
                                <ProjectDeliverables project_id=project.id.clone()/>
                            }.into_any(),
                            "work-packages" => view! {
                                <WorkPackages nodes=wbs_for_packages.clone() selected=selected_wp/>
                            }.into_any(),
                            _ => view! {
                                <Overview project=project.clone() boards=boards.clone() nodes=wbs_for_overview.clone()/>
                            }.into_any(),
                        }}
                    }.into_any()
                }
            }}
        </div>
    }
}

#[component]
fn Overview(
    project: ProjectOut,
    boards: Vec<crate::models::BoardOut>,
    nodes: Vec<WbsRow>,
) -> impl IntoView {
    let phases = nodes.iter().filter(|node| node.kind == "phase").count();
    let deliverables = nodes
        .iter()
        .filter(|node| node.kind == "deliverable")
        .count();
    let packages = nodes
        .iter()
        .filter(|node| node.kind == "work_package")
        .count();
    let accepted = nodes
        .iter()
        .filter(|node| node.status == "accepted")
        .count();
    let description = project
        .meta
        .get("problem_statement")
        .and_then(Value::as_str)
        .unwrap_or(&project.description)
        .to_owned();
    let outcome = string(&project.meta, "desired_outcome");
    let repo = project.repo_url.clone().unwrap_or_default();

    view! {
        <div class="grid two">
            <section class="panel" data-testid="project-overview">
                <div class="panel-head"><h2>"Overview"</h2></div>
                <div class="panel-body">
                    <p>{description}</p>
                    {(!outcome.is_empty()).then(|| view! {
                        <p class="muted">{format!("Desired outcome: {outcome}")}</p>
                    })}
                    {(!repo.is_empty()).then(|| view! {
                        <p class="mono muted">{repo}</p>
                    })}
                    <dl class="kv">
                        <dt>"Boards"</dt>
                        <dd>{boards.len()}</dd>
                        <dt>"WBS"</dt>
                        <dd>{format!("{phases} phase(s) · {deliverables} deliverable(s) · {packages} work package(s)")}</dd>
                        <dt>"Accepted nodes"</dt>
                        <dd>{accepted}</dd>
                    </dl>
                </div>
            </section>
            <section class="panel" data-testid="project-boards">
                <div class="panel-head">
                    <h2>"Boards"</h2>
                    <span class="badge">{boards.len()}</span>
                </div>
                <div class="panel-body">
                    {if boards.is_empty() {
                        view! { <Empty message="This project has no board.".to_owned()/> }.into_any()
                    } else {
                        view! {
                            <table class="table">
                                <thead><tr><th>"Board"</th><th>""</th></tr></thead>
                                <tbody>
                                    {boards.into_iter().map(|board| view! {
                                        <tr>
                                            <td><strong>{board.name.clone()}</strong></td>
                                            <td><A href=format!("/board/{}", board.id)>"Open ↗"</A></td>
                                        </tr>
                                    }).collect_view()}
                                </tbody>
                            </table>
                        }.into_any()
                    }}
                </div>
            </section>
        </div>
    }
}

#[component]
fn WorkPackages(nodes: Vec<WbsRow>, selected: RwSignal<String>) -> impl IntoView {
    let packages: Vec<WbsRow> = nodes
        .into_iter()
        .filter(|node| node.kind == "work_package")
        .collect();
    let view_body = move || {
        let id = selected.get();
        if id.is_empty() {
            return view! {
                <Empty message="Select a work package to see its spec.".to_owned()/>
            }
            .into_any();
        }
        let applicable_id = id.clone();
        let applicable = Signal::derive(move || !applicable_id.is_empty());
        view! {
            <WorkPackagePanel card_id=id.clone() applicable=applicable initial=None/>
        }
        .into_any()
    };

    view! {
        <div class="grid two">
            <section class="panel" data-testid="project-work-packages">
                <div class="panel-head">
                    <h2>"Work packages"</h2>
                    <span class="badge">{packages.len()}</span>
                </div>
                <div class="panel-body">
                    {if packages.is_empty() {
                        view! { <Empty message="This project's WBS records no work package.".to_owned()/> }.into_any()
                    } else {
                        view! {
                            <table class="table">
                                <thead><tr><th>"Work package"</th><th>"Status"</th><th>"Card"</th><th>""</th></tr></thead>
                                <tbody>
                                    {packages.into_iter().map(|node| {
                                        let id = node.card_id.clone().unwrap_or_default();
                                        let has_card = !id.is_empty();
                                        let link_card = node.card_id.clone();
                                        let open = move |_| selected.set(id.clone());
                                        let card_link = link_card.map(|card| view! {
                                            <A href=format!("/card/{card}")>{card.chars().take(8).collect::<String>()}</A>
                                        }.into_any()).unwrap_or_else(|| view! { <span class="muted">"—"</span> }.into_any());
                                        view! {
                                            <tr data-testid="project-wp-row">
                                                <td><strong>{node.title.clone()}</strong></td>
                                                <td><StatusPill status=node.status.clone()/></td>
                                                <td>{card_link}</td>
                                                <td><button class="btn small" disabled=!has_card on:click=open>"Open spec"</button></td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                        }.into_any()
                    }}
                </div>
            </section>
            <section class="panel" data-testid="project-work-package-spec">
                <div class="panel-head"><h2>"Spec"</h2></div>
                <div class="panel-body">{view_body}</div>
            </section>
        </div>
    }
}
