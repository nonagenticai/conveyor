//! Projects — the index and the project workspace (SPEC_V2 §10.5.1).
//!
//! `/projects` lists the tenant's projects with their programme, status, type and phase.
//! `/projects/:project_id` is the project's home: an overview (boards and the WBS summary), the
//! Deliverables tab (the register scoped to this project, from `outputs_data`) and the Work
//! packages tab (the WBS `work_package` nodes and their §5.8 spec). Every read is an existing
//! one. The header offers what a waiting project needs: its type (`projects.update`) or its
//! activation (`projects.activate`).

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::{
    NavigateOptions,
    hooks::{use_navigate, use_params_map, use_query_map},
};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::api::{ApiError, InvokeOptions};
use crate::components::{Empty, ErrorPanel, StatusPill};
use crate::models::{ProgrammeOut, ProjectOut, ProjectView};
use crate::screens::boards::ProjectTypeSelect;
use crate::screens::outputs::ProjectDeliverables;
use crate::screens::type_question::type_title;
use crate::screens::v2::load_projects;
use crate::screens::v2_data::{read_all_items, read_all_rows};
use crate::screens::work_package::WorkPackagePanel;
use crate::sheet::{ActionSheet, RecordBinding};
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
    #[allow(dead_code)]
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
    #[allow(dead_code)]
    updated_at: Option<String>,
}

// ── the index ─────────────────────────────────────────────────────────────────────────────

/// A sheet opened from the projects index: a schema-driven action sheet bound to the row it
/// operates on when the action takes an `id`, or unbound for `projects.create`.
#[derive(Clone)]
struct IndexSheet {
    action: String,
    binding: Option<RecordBinding>,
}

fn bound_sheet(action: &str, id: &str, version: Option<i64>) -> IndexSheet {
    IndexSheet {
        action: action.to_owned(),
        binding: Some(RecordBinding {
            fields: vec![("id".to_owned(), id.to_owned())],
            version: Signal::derive(move || version),
        }),
    }
}

#[component]
pub fn ProjectsIndex() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let programme = RwSignal::new(String::new());
    let status = RwSignal::new(String::new());
    let search = RwSignal::new(String::new());
    let refresh = RwSignal::new(0u32);
    let sheet = RwSignal::new(Option::<IndexSheet>::None);

    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        let read_programmes = ctx.has_action("programmes.list");
        async move {
            let projects = load_projects(&client).await?;
            let programmes: Vec<ProgrammeOut> = if read_programmes {
                read_all_items::<ProgrammeOut>(&client, "programmes.list", json!({ "limit": 200 }))
                    .await?
            } else {
                Vec::new()
            };
            Ok::<_, ApiError>((projects, programmes))
        }
    });
    let retry = Callback::new(move |_| data.refetch());
    let refresh_sheet = Callback::new(move |_| refresh.update(|count| *count += 1));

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
                <div class="row">
                    {move || ctx.has_action("projects.create").then(|| view! {
                        <button
                            type="button"
                            class="btn primary"
                            data-testid="project-new"
                            on:click=move |_| sheet.set(Some(IndexSheet {
                                action: "projects.create".to_owned(),
                                binding: None,
                            }))
                        >
                            "New project"
                        </button>
                    })}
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
                                || format!("{} {} {} {}", project.key, project.name, project.description, type_label(project))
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
                                        <tr><th>"Key"</th><th>"Project"</th><th>"Programme"</th><th>"Status"</th><th>"Type"</th><th>"Phase"</th><th>"Actions"</th></tr>
                                    </thead>
                                    <tbody>
                                        {rows.into_iter().map(|project| {
                                            let href = format!("/projects/{}?tab=overview", project.id);
                                            let programme_name = project
                                                .programme_id
                                                .as_deref()
                                                .and_then(|id| programme_map.get(id).cloned())
                                                .unwrap_or_else(|| "—".to_owned());
                                            let can_update = ctx.has_action("projects.update");
                                            let can_close = ctx.has_action("projects.close");
                                            let type_text = type_label(&project);
                                            let row_status = project.status.clone();
                                            let row_version = project.version;
                                            let id_edit = project.id.clone();
                                            let id_activate = project.id.clone();
                                            let id_pause = project.id.clone();
                                            let id_archive = project.id.clone();
                                            let id_close = project.id.clone();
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
                                                    <td>{type_text}</td>
                                                    <td>{project.phase_code.clone().unwrap_or_else(|| "—".to_owned())}</td>
                                                    <td>
                                                        <div class="row">
                                                            {can_update.then(|| view! {
                                                                <button
                                                                    type="button"
                                                                    class="btn small"
                                                                    data-testid="project-edit"
                                                                    on:click=move |_| sheet.set(Some(bound_sheet(
                                                                        "projects.update",
                                                                        &id_edit,
                                                                        Some(row_version),
                                                                    )))
                                                                >
                                                                    "Edit"
                                                                </button>
                                                            })}
                                                            {(can_update && matches!(row_status.as_str(), "draft" | "paused")).then(|| view! {
                                                                <button
                                                                    type="button"
                                                                    class="btn small"
                                                                    data-testid="project-activate"
                                                                    on:click=move |_| sheet.set(Some(bound_sheet(
                                                                        "projects.activate",
                                                                        &id_activate,
                                                                        None,
                                                                    )))
                                                                >
                                                                    "Activate"
                                                                </button>
                                                            })}
                                                            {(can_update && row_status.as_str() == "active").then(|| view! {
                                                                <button
                                                                    type="button"
                                                                    class="btn small"
                                                                    data-testid="project-pause"
                                                                    on:click=move |_| sheet.set(Some(bound_sheet(
                                                                        "projects.pause",
                                                                        &id_pause,
                                                                        None,
                                                                    )))
                                                                >
                                                                    "Pause"
                                                                </button>
                                                            })}
                                                            {(can_update && row_status.as_str() == "closed").then(|| view! {
                                                                <button
                                                                    type="button"
                                                                    class="btn small"
                                                                    data-testid="project-archive"
                                                                    on:click=move |_| sheet.set(Some(bound_sheet(
                                                                        "projects.archive",
                                                                        &id_archive,
                                                                        None,
                                                                    )))
                                                                >
                                                                    "Archive"
                                                                </button>
                                                            })}
                                                            {can_close.then(|| view! {
                                                                <button
                                                                    type="button"
                                                                    class="btn small"
                                                                    data-testid="project-close"
                                                                    on:click=move |_| sheet.set(Some(bound_sheet(
                                                                        "projects.close",
                                                                        &id_close,
                                                                        None,
                                                                    )))
                                                                >
                                                                    "Close project"
                                                                </button>
                                                            })}
                                                        </div>
                                                    </td>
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
            {move || sheet.get().map(|open| {
                let action = open.action.clone();
                let binding = open.binding.clone();
                view! {
                    <div class="palette-backdrop" on:click=move |_| sheet.set(None)>
                        <div class="palette sheet-modal" on:click=move |event| event.stop_propagation()>
                            <ActionSheet
                                action=action
                                binding=binding
                                on_refresh=Some(refresh_sheet)
                                on_close=Callback::new(move |_| sheet.set(None))
                            />
                        </div>
                    </div>
                }
            })}
        </div>
    }
}

/// Whether a project can still go on.
fn is_open(project: &ProjectOut) -> bool {
    matches!(project.status.as_str(), "draft" | "active" | "paused")
}

/// The project's type in the index. A project that needs one before it can start says so, and the
/// search finds it.
fn type_label(project: &ProjectOut) -> String {
    match project.project_type_code.as_ref() {
        Some(code) => code.clone(),
        None if is_open(project) && project.meta["start_state"] != "started" => {
            "needs a type".to_owned()
        }
        None => "—".to_owned(),
    }
}

/// Why a project waits before its first run, or `None` when it does not. A draft that only waits
/// to be activated is told so next to its button.
fn waiting_reason(meta: &Value) -> Option<String> {
    if meta["start_reason"] == "project_not_active" {
        return None;
    }
    meta["start_detail"].as_str().map(str::to_owned)
}

/// What a project needs before it can go on, with the control that does it: its type, or its
/// activation.
#[component]
fn ProjectNextStep(project: ProjectOut, on_done: Callback<()>) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let chosen = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let open = is_open(&project);
    let needs_type = open && project.project_type_code.is_none();
    let is_draft = project.status == "draft" && !needs_type;
    let version = project.version;
    let run = move |name: &'static str, input: Value, if_match: Option<i64>| {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        leptos::task::spawn_local(async move {
            let options = InvokeOptions {
                if_match,
                ..InvokeOptions::default()
            };
            match ctx.invoke(name, input, options).await {
                Ok(_) => on_done.run(()),
                Err(error) => ctx.report(&error),
            }
            busy.set(false);
        });
    };
    let id_type = project.id.clone();
    let save_type = move |_| {
        let input = json!({ "id": id_type.clone(), "project_type_code": chosen.get_untracked() });
        run("projects.update", input, Some(version));
    };
    let id_activate = project.id.clone();
    let activate = move |_| {
        run(
            "projects.activate",
            json!({ "id": id_activate.clone() }),
            None,
        )
    };

    view! {
        {open.then(|| waiting_reason(&project.meta)).flatten().map(|reason| view! {
            <p data-testid="project-waiting">{reason}</p>
        })}
        {(needs_type && ctx.has_action("projects.update")).then(|| view! {
            <div class="formrow">
                <label class="filter">
                    <span>"Project type"</span>
                    <ProjectTypeSelect selected=chosen placeholder="Choose a type…"/>
                </label>
                <button
                    type="button"
                    class="btn primary"
                    data-testid="project-type-save"
                    disabled=move || busy.get() || chosen.get().is_empty()
                    on:click=save_type
                >
                    "Save type"
                </button>
            </div>
        })}
        {is_draft.then(|| view! {
            <div class="row" data-testid="project-draft">
                <span>"This project is a draft. It starts when somebody activates it."</span>
                {ctx.has_action("projects.activate").then(|| view! {
                    <button
                        type="button"
                        class="btn primary"
                        data-testid="project-activate"
                        disabled=move || busy.get()
                        on:click=activate
                    >
                        "Activate"
                    </button>
                })}
            </div>
        })}
    }
}

// ── the workspace ─────────────────────────────────────────────────────────────────────────

const TABS: [(&str, &str); 5] = [
    ("overview", "Overview"),
    ("deliverables", "Deliverables"),
    ("work-packages", "Work packages"),
    ("governance", "Governance"),
    ("registers", "Registers"),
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
        let read_pm = ctx.has_action("pm.get");
        async move {
            if id.is_empty() {
                return Err(ApiError::NotFound("no project id in the route".to_owned()));
            }
            let view: ProjectView =
                serde_json::from_value(client.get(&format!("/api/projects/{id}")).await?)
                    .map_err(|error| ApiError::schema("the project", error.to_string()))?;
            let programmes: Vec<ProgrammeOut> = if read_programmes {
                read_all_items::<ProgrammeOut>(&client, "programmes.list", json!({ "limit": 200 }))
                    .await?
            } else {
                Vec::new()
            };
            let wbs: Vec<WbsRow> = if read_wbs {
                let invocation = client
                    .invoke("wbs.list", json!({ "project_id": id }), options())
                    .await?;
                let rows = invocation
                    .output
                    .get("items")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                rows.into_iter()
                    .map(|row| {
                        serde_json::from_value(row)
                            .map_err(|error| ApiError::schema("wbs.list rows", error.to_string()))
                    })
                    .collect::<Result<Vec<WbsRow>, ApiError>>()?
            } else {
                Vec::new()
            };
            // The PM's own view: the charter, the gates and the baselines. Absent from the
            // manifest, the tab and the overview strip name that rather than render nothing.
            let pm = if read_pm {
                match client
                    .invoke("pm.get", json!({ "project_id": id.clone() }), options())
                    .await
                {
                    Ok(invocation) => Some(Ok(invocation.output)),
                    Err(error) => Some(Err(error.to_string())),
                }
            } else {
                None
            };
            Ok::<_, ApiError>((view, programmes, wbs, pm))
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
                Some(Ok((view, programmes, wbs, pm))) => {
                    let project = view.project;
                    let programme_name = project
                        .programme_id
                        .as_deref()
                        .and_then(|id| programmes.iter().find(|programme| programme.id == id))
                        .map(|programme| programme.name.clone())
                        .unwrap_or_else(|| "—".to_owned());
                    let boards = view.boards;
                    let repositories = view.repositories;
                    let wbs_for_overview = wbs.clone();
                    let wbs_for_packages = wbs.clone();
                    let project_for_header = project.clone();
                    let pm_for_overview = pm.clone();
                    let pm_for_governance = pm.clone();
                    view! {
                        <div class="page-head">
                            <div>
                                <span class="eyebrow">{format!("{} · {}", programme_name, project_for_header.key)}</span>
                                <h1 id="project-title">{project_for_header.name.clone()}</h1>
                                <p class="muted">
                                    {format!(
                                        "{} · {} · phase {}",
                                        project_for_header.status,
                                        project_for_header.project_type_code.as_ref().map_or_else(
                                            || "no type".to_owned(),
                                            |code| type_title(code).unwrap_or_else(|| code.clone()),
                                        ),
                                        project_for_header.phase_code.clone().unwrap_or_else(|| "—".to_owned()),
                                    )}
                                </p>
                                <ProjectNextStep
                                    project=project_for_header.clone()
                                    on_done=Callback::new(move |()| refresh.update(|count| *count += 1))
                                />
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
                            "governance" => view! {
                                <Governance pm=pm_for_governance.clone()/>
                            }.into_any(),
                            "registers" => view! {
                                <Registers project_id=project.id.clone()/>
                            }.into_any(),
                            _ => view! {
                                <Overview project=project.clone() boards=boards.clone() repositories=repositories.clone() nodes=wbs_for_overview.clone() pm=pm_for_overview.clone()/>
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
    repositories: Vec<crate::models::RepositoryLinkOut>,
    nodes: Vec<WbsRow>,
    pm: Option<Result<Value, String>>,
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
    let readiness = gate_readiness(&pm);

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
            <section class="panel" data-testid="project-repositories">
                <div class="panel-head">
                    <h2>"Repositories"</h2>
                    <span class="badge">{repositories.len()}</span>
                </div>
                <div class="panel-body">
                    {if repositories.is_empty() {
                        view! { <Empty message="No repository is linked to this project.".to_owned()/> }.into_any()
                    } else {
                        view! {
                            <table class="table" data-testid="project-repositories-table">
                                <thead><tr><th>"Repository"</th><th>"Provider"</th><th>"Branch"</th><th>"Role"</th></tr></thead>
                                <tbody>
                                    {repositories.into_iter().map(|repository| view! {
                                        <tr data-testid="project-repository-row" data-repository=repository.id.clone()>
                                            <td class="mono">{repository.url.clone()}</td>
                                            <td>{repository.provider.clone()}</td>
                                            <td>{repository.default_branch.clone()}</td>
                                            <td>{repository.role.clone()}</td>
                                        </tr>
                                    }).collect_view()}
                                </tbody>
                            </table>
                        }.into_any()
                    }}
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
        <section class="panel" data-testid="project-gate-readiness">
            <div class="panel-head"><h2>"Gate readiness"</h2></div>
            <div class="panel-body">{readiness}</div>
        </section>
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

// ── the governance tab ─────────────────────────────────────────────────────────────────────

/// `pm.get`'s pending gates and baseline state, as the overview strip names them.
fn gate_readiness(pm: &Option<Result<Value, String>>) -> AnyView {
    match pm {
        None => view! {
            <p class="muted" data-testid="gate-readiness-unavailable">
                "pm.get is not in this role's manifest, so the gate and baseline state is unavailable."
            </p>
        }
        .into_any(),
        Some(Err(error)) => view! {
            <p class="problem" role="alert" data-testid="gate-readiness-failed">
                {format!("The gate and baseline state did not load: {error}")}
            </p>
        }
        .into_any(),
        Some(Ok(value)) => {
            let gates = value
                .get("gates")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let pending: Vec<String> = gates
                .iter()
                .filter(|gate| string(gate, "status") == "pending")
                .map(|gate| string(gate, "gate"))
                .collect();
            let pending_line = if pending.is_empty() {
                "No gate is pending.".to_owned()
            } else {
                format!("Pending gates: {}", pending.join(", "))
            };
            let baselines = value
                .get("baselines")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let baseline_line = if baselines.is_empty() {
                "No baseline is recorded.".to_owned()
            } else {
                let items: Vec<String> = baselines
                    .iter()
                    .map(|baseline| {
                        let kind = string(baseline, "kind");
                        let approved = baseline
                            .get("approved_by")
                            .and_then(Value::as_str)
                            .is_some();
                        format!(
                            "{kind} · {}",
                            if approved { "approved" } else { "not approved" }
                        )
                    })
                    .collect();
                format!("Baselines: {}", items.join(", "))
            };
            view! {
                <dl class="kv">
                    <dt>"Gates"</dt>
                    <dd data-testid="gate-readiness-gates">{pending_line}</dd>
                    <dt>"Baselines"</dt>
                    <dd data-testid="gate-readiness-baselines">{baseline_line}</dd>
                </dl>
            }
            .into_any()
        }
    }
}

/// The Governance tab: the charter, the gate rail and the baselines from `pm.get`.
#[component]
fn Governance(pm: Option<Result<Value, String>>) -> impl IntoView {
    let body = match pm {
        None => view! {
            <p class="muted" role="note" data-testid="governance-unavailable">
                "pm.get is not in this role's manifest, so the charter, gates and baselines are unavailable to your role."
            </p>
        }
        .into_any(),
        Some(Err(error)) => view! {
            <p class="problem" role="alert" data-testid="governance-failed">
                {format!("The charter, gates and baselines did not load: {error}")}
            </p>
        }
        .into_any(),
        Some(Ok(value)) => {
            let charter = value
                .get("charter_asset_id")
                .and_then(Value::as_str)
                .map(str::to_owned);
            let charter_view = match charter {
                Some(id) => view! {
                    <section class="panel" data-testid="project-charter">
                        <div class="panel-head"><h2>"Charter"</h2></div>
                        <div class="panel-body">
                            <p><strong>"Charter recorded"</strong></p>
                            <p class="mono muted">{format!("asset {id}")}</p>
                            <A href="/approvals">"Open the charter's gate in Approvals ↗"</A>
                        </div>
                    </section>
                }
                .into_any(),
                None => view! {
                    <section class="panel" data-testid="project-charter">
                        <div class="panel-head"><h2>"Charter"</h2></div>
                        <div class="panel-body">
                            <p class="muted">"No charter is recorded for this project."</p>
                        </div>
                    </section>
                }
                .into_any(),
            };

            let gates = value
                .get("gates")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let gate_rows = gates
                .iter()
                .map(|gate| {
                    let name = string(gate, "gate");
                    let status = string(gate, "status");
                    let name_attr = name.clone();
                    let status_attr = status.clone();
                    let name_cell = name.clone();
                    let status_cell = status.clone();
                    view! {
                        <tr data-testid="project-gate-row" data-gate=name_attr data-status=status_attr>
                            <td><strong>{name_cell}</strong></td>
                            <td><StatusPill status=status_cell/></td>
                        </tr>
                    }
                })
                .collect_view();
            let gates_view = if gates.is_empty() {
                view! {
                    <p class="muted" data-testid="project-gates-empty">
                        "No gate is recorded for this project."
                    </p>
                }
                .into_any()
            } else {
                view! {
                    <table class="table" data-testid="project-gates">
                        <thead><tr><th>"Gate"</th><th>"Status"</th></tr></thead>
                        <tbody>{gate_rows}</tbody>
                    </table>
                }
                .into_any()
            };

            let baselines = value
                .get("baselines")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let baseline_rows = baselines
                .iter()
                .map(|baseline| {
                    let kind = string(baseline, "kind");
                    let approved = baseline
                        .get("approved_by")
                        .and_then(Value::as_str)
                        .is_some();
                    let state = if approved {
                        "approved".to_owned()
                    } else {
                        "not approved".to_owned()
                    };
                    let kind_attr = kind.clone();
                    let kind_cell = kind.clone();
                    let state_cell = state.clone();
                    view! {
                        <tr data-testid="project-baseline-row" data-kind=kind_attr data-approved=approved.to_string()>
                            <td><StatusPill status=kind_cell/></td>
                            <td><StatusPill status=state_cell/></td>
                        </tr>
                    }
                })
                .collect_view();
            let baselines_view = if baselines.is_empty() {
                view! {
                    <p class="muted" data-testid="project-baselines-empty">
                        "No baseline is recorded for this project."
                    </p>
                }
                .into_any()
            } else {
                view! {
                    <table class="table" data-testid="project-baselines">
                        <thead><tr><th>"Kind"</th><th>"Approval"</th></tr></thead>
                        <tbody>{baseline_rows}</tbody>
                    </table>
                }
                .into_any()
            };

            view! {
                <div class="grid two">
                    {charter_view}
                    <section class="panel" data-testid="project-governance-gates">
                        <div class="panel-head">
                            <h2>"Gates"</h2>
                            <span class="badge">{gates.len()}</span>
                        </div>
                        <div class="panel-body">{gates_view}</div>
                    </section>
                    <section class="panel" data-testid="project-governance-baselines">
                        <div class="panel-head">
                            <h2>"Baselines"</h2>
                            <span class="badge">{baselines.len()}</span>
                        </div>
                        <div class="panel-body">{baselines_view}</div>
                    </section>
                </div>
            }
            .into_any()
        }
    };
    view! { <div data-testid="project-governance">{body}</div> }
}

// ── the registers tab ──────────────────────────────────────────────────────────────────────

/// The register kinds, in the order the tab groups them.
const REGISTER_KINDS: [(&str, &str); 6] = [
    ("risk", "Risks"),
    ("issue", "Issues"),
    ("assumption", "Assumptions"),
    ("dependency", "Dependencies"),
    ("benefit", "Benefits"),
    ("change", "Changes"),
];

fn kind_label(kind: &str) -> &'static str {
    REGISTER_KINDS
        .iter()
        .find(|(key, _)| *key == kind)
        .map(|(_, label)| *label)
        .unwrap_or("Register items")
}

/// Group the rows by kind, in [`REGISTER_KINDS`] order; an unknown kind still renders.
fn group_registers(rows: &[Value]) -> Vec<(String, Vec<Value>)> {
    let mut groups: Vec<(String, Vec<Value>)> = Vec::new();
    for (kind, _label) in REGISTER_KINDS {
        let items: Vec<Value> = rows
            .iter()
            .filter(|row| string(row, "kind").as_str() == kind)
            .cloned()
            .collect();
        if !items.is_empty() {
            groups.push((kind.to_owned(), items));
        }
    }
    for row in rows {
        let kind = string(row, "kind");
        if REGISTER_KINDS.iter().any(|(known, _)| *known == kind) {
            continue;
        }
        if let Some(group) = groups.iter_mut().find(|(seen, _)| *seen == kind) {
            group.1.push(row.clone());
        } else {
            groups.push((kind, vec![row.clone()]));
        }
    }
    groups
}

/// A register field, or `—` when the server answered null.
fn dash(row: &Value, key: &str) -> String {
    let value = string(row, key);
    if value.is_empty() {
        "—".to_owned()
    } else {
        value
    }
}

/// A sheet opened from the Registers tab.
#[derive(Clone)]
struct RegisterSheet {
    action: String,
    binding: Option<RecordBinding>,
}

/// The Registers tab: the project's register rows grouped by kind, with the create sheet.
#[component]
fn Registers(project_id: String) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let can_read = ctx.has_action("registers.list");
    let can_write = ctx.has_action("registers.create");
    let refresh = RwSignal::new(0u32);
    let resource_id = project_id.clone();
    let register = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        let id = resource_id.clone();
        async move {
            if !can_read {
                return Ok::<_, ApiError>(Vec::new());
            }
            read_all_rows(&client, "registers.list", json!({ "project_id": id })).await
        }
    });
    let retry = Callback::new(move |_| register.refetch());

    let sheet = RwSignal::new(Option::<RegisterSheet>::None);
    let open_sheet = Callback::new(move |open: RegisterSheet| sheet.set(Some(open)));
    let refresh_sheet = Callback::new(move |_| refresh.update(|count| *count += 1));

    let create_view = if can_write {
        let binding_id = project_id.clone();
        view! {
            <div class="row" data-testid="project-register-create-row">
                <button
                    class="btn"
                    data-testid="project-register-create"
                    on:click=move |_| open_sheet.run(RegisterSheet {
                        action: "registers.create".to_owned(),
                        binding: Some(RecordBinding {
                            fields: vec![("project_id".to_owned(), binding_id.clone())],
                            version: Signal::derive(|| None),
                        }),
                    })
                >
                    "Add a register item"
                </button>
            </div>
        }
        .into_any()
    } else {
        view! {
            <p class="muted" role="note" data-testid="registers-write-unavailable">
                "registers.create is not in this role's manifest, so a register item cannot be created here."
            </p>
        }
        .into_any()
    };

    let body = move || {
        if !can_read {
            return view! {
                <p class="muted" role="note" data-testid="registers-unavailable">
                    "registers.list is not in this role's manifest, so the registers are unavailable to your role."
                </p>
            }
            .into_any();
        }
        match register.get() {
            None => view! { <p class="muted">"Reading the registers…"</p> }.into_any(),
            Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
            Some(Ok(rows)) => {
                if rows.is_empty() {
                    return view! {
                        <Empty message="This project has no register item yet.".to_owned()/>
                    }
                    .into_any();
                }
                let groups = group_registers(&rows);
                view! {
                    <div>
                        {groups.into_iter().map(|(kind, items)| {
                            let label = kind_label(&kind);
                            let testid = format!("project-register-{kind}");
                            let row_kind = kind.clone();
                            let count = items.len();
                            view! {
                                <section class="panel" data-testid=testid>
                                    <div class="panel-head">
                                        <h2>{label}</h2>
                                        <span class="badge">{count}</span>
                                    </div>
                                    <div class="panel-body">
                                        <table class="table">
                                            <thead><tr><th>"Code"</th><th>"Title"</th><th>"Severity"</th><th>"Status"</th></tr></thead>
                                            <tbody>
                                                {items.into_iter().map(|row| {
                                                    let kind = row_kind.clone();
                                                    view! {
                                                        <tr data-testid="project-register-row" data-kind=kind>
                                                            <td class="mono">{dash(&row, "code")}</td>
                                                            <td><strong>{dash(&row, "title")}</strong></td>
                                                            <td>{dash(&row, "severity")}</td>
                                                            <td><StatusPill status=dash(&row, "status")/></td>
                                                        </tr>
                                                    }
                                                }).collect_view()}
                                            </tbody>
                                        </table>
                                    </div>
                                </section>
                            }
                        }).collect_view()}
                    </div>
                }
                .into_any()
            }
        }
    };

    let sheet_view = move || {
        sheet.get().map(|open| {
            let close = Callback::new(move |_| sheet.set(None));
            view! {
                <div class="palette-backdrop" on:click=move |_| sheet.set(None)>
                    <div class="palette sheet-modal" on:click=move |event| event.stop_propagation()>
                        <ActionSheet
                            action=open.action
                            binding=open.binding
                            on_refresh=Some(refresh_sheet)
                            on_close=close
                        />
                    </div>
                </div>
            }
        })
    };

    view! {
        <section class="panel" data-testid="project-registers">
            <div class="panel-head"><h2>"Registers"</h2></div>
            <div class="panel-body">
                {create_view}
                {body}
            </div>
        </section>
        {sheet_view}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An open project without a type says so in the index, whether or not it was started.
    #[test]
    fn every_open_project_without_a_type_says_so() {
        let label = |status: &str, code: Option<&str>, start_state: &str| {
            let project: ProjectOut = serde_json::from_value(json!({
                "id": "1", "key": "K", "name": "N", "description": "", "status": status,
                "project_type_code": code, "meta": {"start_state": start_state}, "version": 1
            }))
            .expect("a project");
            type_label(&project)
        };
        for start_state in ["pending", "started"] {
            assert_eq!(label("active", None, start_state), "needs a type");
            assert_eq!(label("active", Some("delivery"), start_state), "delivery");
            assert_eq!(label("closed", None, start_state), "—");
        }
    }
}
