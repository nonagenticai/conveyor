//! Jobs — the catalogue positions, their published releases, their bindings and the
//! organisation spine they sit in.
//!
//! The screen carries the studio's six tabs: Catalogue, Departments, Releases, Bindings,
//! Anatomy and Legacy import. `tab=` and `job=` are the URL facets; an unknown tab opens the
//! catalogue. The catalogue, departments, industries, releases, bindings and anatomy read the
//! tenant's own actions; the legacy tab is explanatory copy, never a fixture row.
//!
//! A binding pins a release hash; the server refuses a retired binding or a stale pin with
//! `409 job_binding_stale`. The start control sends the caller's expected hash, so the screen
//! never guesses client-side: the server's own refusal is what is shown.

use std::collections::HashMap;

use leptos::prelude::*;
use leptos_router::NavigateOptions;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_query_map};
use serde_json::{Value, json};

use crate::api::{ApiError, InvokeOptions};
use crate::components::{Empty, ErrorPanel, StatusPill, Tile, fmt_int};
use crate::jobs_start::start_run;
use crate::screens::v2_data::{int, read_rows, text};
use crate::state::AppCtx;

/// The studio's six jobs tabs. `tab=` is the URL facet and an unknown value opens the catalogue.
const JOBS_TABS: [(&str, &str); 6] = [
    ("catalogue", "Catalogue"),
    ("departments", "Departments"),
    ("releases", "Releases"),
    ("bindings", "Bindings"),
    ("anatomy", "Anatomy"),
    ("legacy-import", "Legacy import"),
];

fn jobs_tab(value: &str) -> String {
    if JOBS_TABS.iter().any(|(key, _)| *key == value) {
        value.to_owned()
    } else {
        "catalogue".to_owned()
    }
}

#[derive(Clone, Debug, Default)]
struct JobsData {
    jobs: Vec<Value>,
    departments: Vec<Value>,
    industries: Vec<Value>,
}

async fn load(ctx: AppCtx) -> Result<JobsData, ApiError> {
    let client = ctx.client();
    let mut data = JobsData::default();
    if ctx.has_action("job_catalogue.list") {
        data.jobs = read_rows(&client, "job_catalogue.list", json!({})).await?;
    }
    if ctx.has_action("departments.list") {
        data.departments = read_rows(&client, "departments.list", json!({})).await?;
    }
    if ctx.has_action("industries.list") {
        data.industries = read_rows(&client, "industries.list", json!({})).await?;
    }
    Ok(data)
}

#[derive(Clone, Debug, Default)]
struct JobDetail {
    releases: Vec<Value>,
    bindings: Vec<Value>,
    agents: Vec<Value>,
    /// One row per binding: the meta-role's authority cells and the executor agent's prompt.
    wiring: Vec<Value>,
}

async fn load_detail(ctx: AppCtx, job_id: String) -> Result<JobDetail, ApiError> {
    let client = ctx.client();
    let mut detail = JobDetail::default();
    if job_id.is_empty() {
        return Ok(detail);
    }
    if ctx.has_action("job_releases.list") {
        detail.releases =
            read_rows(&client, "job_releases.list", json!({ "job_id": job_id })).await?;
    }
    if ctx.has_action("job_bindings.list") {
        detail.bindings =
            read_rows(&client, "job_bindings.list", json!({ "job_id": job_id })).await?;
    }
    if ctx.has_action("capability_agents.list") {
        detail.agents = read_rows(
            &client,
            "capability_agents.list",
            json!({ "page": { "limit": 50 } }),
        )
        .await?;
    }
    // #1921 P5: the operator sees each binding's role wiring — its meta-role's authority cells
    // and its executor agent's ADR 0028 role text — from the actions the surface already serves.
    for binding in &detail.bindings {
        let meta_role = binding
            .get("meta")
            .and_then(|meta| meta.get("meta_role"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let (mut allowed, mut effective) = (0i64, 0i64);
        if !meta_role.is_empty() && ctx.has_action("job_authorities.get") {
            let out = ctx
                .invoke(
                    "job_authorities.get",
                    json!({ "meta_role": meta_role.clone() }),
                    InvokeOptions::default(),
                )
                .await
                .map(|invocation| invocation.output)
                .unwrap_or(Value::Null);
            if let Some(cells) = out.get("effective").and_then(Value::as_array) {
                for cell in cells {
                    effective += 1;
                    if cell
                        .get("allowed")
                        .and_then(Value::as_bool)
                        .unwrap_or(false)
                    {
                        allowed += 1;
                    }
                }
            }
        }
        let prompt = match binding.get("capability_agent_id").and_then(Value::as_str) {
            Some(agent_id) if ctx.has_action("capability_agents.get") => {
                let out = ctx
                    .invoke(
                        "capability_agents.get",
                        json!({ "agent_id": agent_id }),
                        InvokeOptions::default(),
                    )
                    .await
                    .map(|invocation| invocation.output)
                    .unwrap_or(Value::Null);
                let role = out
                    .get("params")
                    .and_then(|params| params.get("role"))
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                if role.trim().is_empty() {
                    "missing"
                } else {
                    "ready"
                }
            }
            Some(_) => "unknown",
            // A procedure binding's agents are its process steps, not a row this screen reads.
            None => "procedure",
        };
        detail.wiring.push(json!({
            "meta_role": if meta_role.is_empty() { "—".to_owned() } else { meta_role },
            "status": binding.get("status").cloned().unwrap_or(Value::Null),
            "allowed": allowed,
            "effective": effective,
            "prompt": prompt,
        }));
    }
    Ok(detail)
}

fn short(value: String) -> String {
    if value == "—" || value.len() <= 14 {
        value
    } else {
        format!("{}…", &value[..14])
    }
}

/// A JSON value as display text: a string verbatim, an object/array compact JSON, null `—`.
fn json_text(value: &Value) -> String {
    match value {
        Value::Null => "—".to_owned(),
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

/// The job's ordered placement rows (`departments` array on `job_catalogue.list`).
fn placements(row: &Value) -> Vec<Value> {
    row.get("departments")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

/// The job's department names in declared order, marking the primary placement.
fn department_names(row: &Value) -> Vec<String> {
    placements(row)
        .iter()
        .map(|placement| {
            let name = text(placement, "name");
            let name = if name == "—" {
                text(placement, "department_id")
            } else {
                name
            };
            if placement
                .get("is_primary")
                .and_then(Value::as_bool)
                .unwrap_or(false)
                && name != "—"
            {
                format!("{name} (primary)")
            } else {
                name
            }
        })
        .collect()
}

#[component]
pub fn JobsScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let query = use_query_map();
    let navigate = use_navigate();
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        async move { load(ctx).await }
    });
    let initial = query.get_untracked();
    let initial_job = initial.get("job").unwrap_or_default();
    let selected = RwSignal::new(if initial_job.trim().is_empty() {
        None
    } else {
        Some(initial_job)
    });
    let tab = RwSignal::new(jobs_tab(&initial.get("tab").unwrap_or_default()));
    let detail = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let job = selected.get();
        async move {
            match job {
                None => Ok(JobDetail::default()),
                Some(job) => load_detail(ctx, job).await,
            }
        }
    });
    // The mock opens its first position; the screen opens the first catalogue row once the read
    // lands, so a direct `/jobs?tab=anatomy` link renders a position instead of an empty panel.
    Effect::new(move |_| {
        if selected.get_untracked().is_some() {
            return;
        }
        if let Some(Ok(data)) = data.get() {
            if let Some(first) = data.jobs.first() {
                let id = text(first, "id");
                if id != "—" {
                    selected.set(Some(id));
                }
            }
        }
    });
    // The URL is the state in both directions: an external change (back button, deep link)
    // sets the signals, and the effect below mirrors a tab/position change back into the URL.
    Effect::new(move |_| {
        let query_now = query.get();
        let requested = jobs_tab(&query_now.get("tab").unwrap_or_default());
        if requested != tab.get_untracked() {
            tab.set(requested);
        }
        let requested_job = query_now.get("job").unwrap_or_default();
        if !requested_job.trim().is_empty()
            && selected.get_untracked().as_deref() != Some(requested_job.as_str())
        {
            selected.set(Some(requested_job));
        }
    });
    Effect::new(move |_| {
        let tab_now = tab.get();
        let job_now = selected.get().unwrap_or_default();
        let current = query.get_untracked();
        let current_tab = jobs_tab(&current.get("tab").unwrap_or_default());
        let current_job = current.get("job").unwrap_or_default();
        if current_tab == tab_now && current_job == job_now {
            return;
        }
        let target = if job_now.is_empty() {
            format!("/jobs?tab={tab_now}")
        } else {
            format!("/jobs?tab={tab_now}&job={job_now}")
        };
        navigate(
            &target,
            NavigateOptions {
                replace: true,
                ..NavigateOptions::default()
            },
        );
    });
    let retry = Callback::new(move |_| data.refetch());
    let detail_retry = Callback::new(move |_| detail.refetch());

    view! {
        <section class="screen" aria-labelledby="jobs-title">
            <header class="screen-head">
                <div>
                    <h1 id="jobs-title">"Jobs"</h1>
                    <p class="muted">"The catalogue, the published releases, and the bindings that pin them."</p>
                </div>
                <button class="btn" on:click=move |_| data.refetch()>"Refresh"</button>
            </header>
            <nav class="tabs" aria-label="Jobs tabs">
                {JOBS_TABS
                    .into_iter()
                    .map(|(key, label)| {
                        let active = move || tab.get() == key;
                        view! {
                            <button
                                type="button"
                                class="tab"
                                class:selected=active
                                data-testid=format!("jobs-tab-{key}")
                                on:click=move |_| {
                                    tab.set(key.to_owned());
                                }
                            >
                                {label}
                            </button>
                        }
                    })
                    .collect_view()}
            </nav>
            {move || {
                let tab_key = tab.get();
                match data.get() {
                    None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                    Some(Ok(data)) => view! {
                        <JobsBody
                            tab=tab_key
                            tab_signal=tab
                            data=data
                            selected=selected
                            detail=detail
                            detail_retry=detail_retry
                        />
                    }.into_any(),
                }
            }}
        </section>
    }
}

#[component]
fn JobsBody(
    tab: String,
    tab_signal: RwSignal<String>,
    data: JobsData,
    selected: RwSignal<Option<String>>,
    detail: LocalResource<Result<JobDetail, ApiError>>,
    detail_retry: Callback<()>,
) -> impl IntoView {
    match tab.as_str() {
        "departments" => view! {
            <JobsDepartments
                jobs=data.jobs
                departments=data.departments
                industries=data.industries
            />
        }
        .into_any(),
        "releases" => view! {
            <JobsReleases
                jobs=data.jobs
                selected=selected
                detail=detail
                detail_retry=detail_retry
            />
        }
        .into_any(),
        "bindings" => view! {
            <JobsBindings
                jobs=data.jobs
                selected=selected
                detail=detail
                detail_retry=detail_retry
            />
        }
        .into_any(),
        "anatomy" => view! {
            <JobsAnatomy
                jobs=data.jobs
                industries=data.industries
                selected=selected
                detail=detail
                detail_retry=detail_retry
            />
        }
        .into_any(),
        "legacy-import" => view! { <JobsLegacyImport tab_signal=tab_signal/> }.into_any(),
        _ => view! {
            <JobsCatalogue
                jobs=data.jobs
                departments=data.departments
                industries=data.industries
                selected=selected
                detail=detail
                detail_retry=detail_retry
                tab_signal=tab_signal
            />
        }
        .into_any(),
    }
}

/// The position selector shared by the Releases, Bindings and Anatomy tabs.
#[component]
fn PositionSelect(jobs: Vec<Value>, selected: RwSignal<Option<String>>) -> impl IntoView {
    view! {
        <label class="filter">
            <span>"Position"</span>
            <select
                data-testid="jobs-position"
                on:change=move |event| {
                    let value = event_target_value(&event);
                    selected.set((!value.is_empty()).then_some(value));
                }
            >
                <option value="">"Choose a position"</option>
                {jobs.into_iter().map(|row| {
                    let id = text(&row, "id");
                    let id_value = id.clone();
                    let id_selected = id.clone();
                    let label = format!("{} · {}", text(&row, "key"), text(&row, "title"));
                    view! {
                        <option
                            value=id_value
                            selected=move || selected.get().as_deref() == Some(id_selected.as_str())
                        >
                            {label}
                        </option>
                    }
                }).collect_view()}
            </select>
        </label>
    }
}

#[component]
fn JobsCatalogue(
    jobs: Vec<Value>,
    departments: Vec<Value>,
    industries: Vec<Value>,
    selected: RwSignal<Option<String>>,
    detail: LocalResource<Result<JobDetail, ApiError>>,
    detail_retry: Callback<()>,
    tab_signal: RwSignal<String>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let filter = RwSignal::new(String::new());
    let departments_for_filter = departments.clone();
    let departments_for_scope = departments.clone();
    let industries_for_scope = industries;
    let jobs_for_scope = jobs.clone();
    let jobs_for_table = jobs.clone();
    let jobs_for_detail = jobs.clone();
    let position_count = jobs.len();
    view! {
        <div class="grid-3">
            <Tile label="Positions".to_owned() value=fmt_int(position_count as i64) detail="catalogue rows".to_owned()/>
        </div>
        <div class="panel" data-testid="jobs-scope">
            <h2>"The organisation spine"</h2>
            <p class="muted">"A job sits in exactly one industry and one or more ordered departments, primary first. A department from another industry is 422 department_industry_mismatch."</p>
            {if !ctx.has_action("industries.list") {
                view! {
                    <p class="muted" role="note" data-testid="jobs-industries-gate">
                        "industries.list is not in this role's manifest, so the industry rows are unavailable to your role."
                    </p>
                }.into_any()
            } else if industries_for_scope.is_empty() {
                view! { <Empty message="No industries in this tenant yet.".to_owned()/> }.into_any()
            } else {
                view! {
                    <table class="table" data-testid="jobs-industries">
                        <thead><tr><th>"Industry"</th><th>"Key"</th><th>"Status"</th><th>"Departments"</th><th>"Jobs"</th></tr></thead>
                        <tbody>
                            {industries_for_scope.into_iter().map(|row| {
                                let id = text(&row, "id");
                                let depts = departments_for_scope
                                    .iter()
                                    .filter(|d| text(d, "industry_id") == id)
                                    .map(|d| text(d, "name"))
                                    .collect::<Vec<_>>()
                                    .join(" · ");
                                let depts = if depts.is_empty() { "—".to_owned() } else { depts };
                                let count = jobs_for_scope
                                    .iter()
                                    .filter(|job| text(job, "industry_id") == id)
                                    .count();
                                view! {
                                    <tr>
                                        <td><strong>{text(&row, "name")}</strong></td>
                                        <td class="mono">{text(&row, "key")}</td>
                                        <td><StatusPill status=text(&row, "status")/></td>
                                        <td>{depts}</td>
                                        <td class="num">{fmt_int(count as i64)}</td>
                                    </tr>
                                }
                            }).collect_view()}
                        </tbody>
                    </table>
                }.into_any()
            }}
        </div>
        <div class="panel" data-testid="jobs-catalogue-panel">
            <h2 id="catalogue">"Job catalogue"</h2>
            <div class="toolbar" data-testid="jobs-department-filter">
                <span class="mono muted">"FILTER"</span>
                <button
                    type="button"
                    class="btn"
                    class:selected=move || filter.get().is_empty()
                    on:click=move |_| filter.set(String::new())
                >
                    "All departments"
                </button>
                {departments_for_filter.iter().map(|row| {
                    let id = text(row, "id");
                    let id_click = id.clone();
                    let id_active = id.clone();
                    let label = text(row, "name");
                    view! {
                        <button
                            type="button"
                            class="btn"
                            class:selected=move || filter.get() == id_active
                            data-testid=format!("jobs-department-{id}")
                            on:click=move |_| filter.set(id_click.clone())
                        >
                            {label}
                        </button>
                    }
                }).collect_view()}
            </div>
            {if !ctx.has_action("job_catalogue.list") {
                view! {
                    <p class="muted" role="note" data-testid="jobs-catalogue-gate">
                        "job_catalogue.list is not in this role's manifest, so the catalogue positions are unavailable to your role."
                    </p>
                }.into_any()
            } else if jobs.is_empty() {
                view! { <Empty message="No catalogue positions in this tenant yet.".to_owned()/> }.into_any()
            } else {
                view! {
                    {move || {
                        let current = filter.get();
                        let visible: Vec<Value> = jobs_for_table
                            .iter()
                            .filter(|row| {
                                current.is_empty()
                                    || placements(row)
                                        .iter()
                                        .any(|p| text(p, "department_id") == current)
                            })
                            .cloned()
                            .collect();
                        if visible.is_empty() {
                            return view! {
                                <p class="muted">"No catalogue position is placed in this department."</p>
                            }.into_any();
                        }
                        view! {
                            <table class="table" data-testid="jobs-catalogue">
                                <thead><tr><th>"Job"</th><th>"Department"</th><th>"Family"</th><th>"Executor"</th><th>"Status"</th><th></th></tr></thead>
                                <tbody>
                                    {visible.into_iter().map(|row| {
                                        let id = text(&row, "id");
                                        let open = id.clone();
                                        let departments_text = department_names(&row).join(", ");
                                        let executor = row
                                            .get("definition")
                                            .and_then(|definition| definition.get("executor_kind"))
                                            .and_then(Value::as_str)
                                            .map(str::to_owned)
                                            .unwrap_or_else(|| "—".to_owned());
                                        let title = text(&row, "title");
                                        let key = text(&row, "key");
                                        let family = text(&row, "family");
                                        let status = text(&row, "status");
                                        view! {
                                            <tr>
                                                <td><strong>{title}</strong> <small class="mono">{key}</small></td>
                                                <td>{departments_text}</td>
                                                <td>{family}</td>
                                                <td>{executor}</td>
                                                <td><StatusPill status=status/></td>
                                                <td>
                                                    <button class="btn small" on:click=move |_| selected.set(Some(open.clone()))>
                                                        "Open"
                                                    </button>
                                                    " "
                                                    <A href=format!("/evals?subject=agent_run&id={id}") attr:class="btn small">
                                                        "Evaluate"
                                                    </A>
                                                </td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                        }.into_any()
                    }}
                }.into_any()
            }}
        </div>
        <div class="panel" data-testid="jobs-detail">
            {move || {
                let Some(id) = selected.get() else {
                    return view! {
                        <p class="muted">"Choose a position to see its summary."</p>
                    }.into_any();
                };
                let Some(job) = jobs_for_detail
                    .iter()
                    .find(|row| text(row, "id") == id)
                    .cloned()
                else {
                    return view! {
                        <Empty message="That position is not in the tenant's catalogue.".to_owned()/>
                    }.into_any();
                };
                match detail.get() {
                    None => view! {
                        <p class="muted">"Loading the selected position…"</p>
                    }.into_any(),
                    Some(Err(error)) => view! {
                        <ErrorPanel error=error on_retry=detail_retry/>
                    }.into_any(),
                    Some(Ok(detail)) => {
                        let title = text(&job, "title");
                        let key = text(&job, "key");
                        let department = department_names(&job).join(", ");
                        let charter = job
                            .get("definition")
                            .and_then(|definition| definition.get("charter"))
                            .map(json_text)
                            .unwrap_or_else(|| "—".to_owned());
                        let latest_binding = detail.bindings.first();
                        let latest_release = detail.releases.first();
                        let executor = latest_binding
                            .map(|binding| text(binding, "executor_kind"))
                            .or_else(|| {
                                job.get("definition")
                                    .and_then(|definition| definition.get("executor_kind"))
                                    .and_then(Value::as_str)
                                    .map(str::to_owned)
                            })
                            .unwrap_or_else(|| "—".to_owned());
                        let release = latest_release
                            .map(|row| format!("{} · {}", short(text(row, "release_hash")), text(row, "status")))
                            .unwrap_or_else(|| "—".to_owned());
                        let binding = latest_binding
                            .map(|row| format!("{} · {}", short(text(row, "id")), text(row, "status")))
                            .unwrap_or_else(|| "—".to_owned());
                        view! {
                            <h2>{title}</h2>
                            <div class="kv">
                                <dt>"Key"</dt><dd class="mono">{key}</dd>
                                <dt>"Department"</dt><dd>{department}</dd>
                                <dt>"Charter"</dt><dd>{charter}</dd>
                                <dt>"Executor"</dt><dd>{executor}</dd>
                                <dt>"Release"</dt><dd class="mono">{release}</dd>
                                <dt>"Binding"</dt><dd class="mono">{binding}</dd>
                            </div>
                            <A href="/evals">
                                <span class="btn small" data-testid="jobs-evaluate">"Evaluate this job"</span>
                            </A>
                            <button
                                type="button"
                                class="btn small"
                                data-testid="jobs-open-anatomy"
                                on:click=move |_| tab_signal.set("anatomy".to_owned())
                            >
                                "Open the full anatomy"
                            </button>
                            <p class="muted">"A job is configuration, not a loop. Its release carries the charter, capability binding, procedure, inference configuration, knowledge/memory pins, tool grants, limits, gates and authority."</p>
                        }.into_any()
                    }
                }
            }}
        </div>
    }
}

#[component]
fn JobsDepartments(
    jobs: Vec<Value>,
    departments: Vec<Value>,
    industries: Vec<Value>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let department_names: HashMap<String, String> = departments
        .iter()
        .map(|row| (text(row, "id"), text(row, "name")))
        .collect();
    let industry_names: HashMap<String, String> = industries
        .iter()
        .map(|row| (text(row, "id"), text(row, "name")))
        .collect();
    let jobs_for_departments = jobs.clone();
    view! {
        <section class="panel" data-testid="jobs-spine">
            <h2>"The organisation spine"</h2>
            <p class="muted">"A job sits in exactly one industry and one or more ordered departments, primary first. A department from another industry is 422 department_industry_mismatch. Knowledge compiles base → industry → department archetype → each department in order (with its region sub-layer) → job."</p>
            {if !ctx.has_action("industries.list") {
                view! {
                    <p class="muted" role="note" data-testid="jobs-industries-gate">
                        "industries.list is not in this role's manifest, so the industry rows are unavailable to your role."
                    </p>
                }.into_any()
            } else if industries.is_empty() {
                view! { <Empty message="No industries in this tenant yet.".to_owned()/> }.into_any()
            } else {
                view! {
                    <table class="table" data-testid="jobs-industries">
                        <thead><tr><th>"Industry"</th><th>"Key"</th><th>"Status"</th><th>"Departments"</th><th>"Jobs"</th></tr></thead>
                        <tbody>
                            {industries.iter().map(|row| {
                                let id = text(row, "id");
                                let depts = departments
                                    .iter()
                                    .filter(|d| text(d, "industry_id") == id)
                                    .map(|d| text(d, "name"))
                                    .collect::<Vec<_>>()
                                    .join(" · ");
                                let depts = if depts.is_empty() { "—".to_owned() } else { depts };
                                let count = jobs
                                    .iter()
                                    .filter(|job| text(job, "industry_id") == id)
                                    .count();
                                view! {
                                    <tr>
                                        <td><strong>{text(row, "name")}</strong></td>
                                        <td class="mono">{text(row, "key")}</td>
                                        <td><StatusPill status=text(row, "status")/></td>
                                        <td>{depts}</td>
                                        <td class="num">{fmt_int(count as i64)}</td>
                                    </tr>
                                }
                            }).collect_view()}
                        </tbody>
                    </table>
                }.into_any()
            }}
        </section>
        <section class="panel" data-testid="jobs-departments">
            <h2>"Departments"</h2>
            {if !ctx.has_action("departments.list") {
                view! {
                    <p class="muted" role="note" data-testid="jobs-departments-gate">
                        "departments.list is not in this role's manifest, so the departments are unavailable to your role."
                    </p>
                }.into_any()
            } else if departments.is_empty() {
                view! { <Empty message="No departments in this tenant yet.".to_owned()/> }.into_any()
            } else {
                view! {
                    <table class="table" data-testid="jobs-department-rows">
                        <thead><tr><th>"Department"</th><th>"Primary"</th><th>"Industry"</th><th>"Ordinal"</th><th>"Jobs"</th><th>"Parent"</th></tr></thead>
                        <tbody>
                            {departments.iter().map(|row| {
                                let id = text(row, "id");
                                let industry = row
                                    .get("industry_id")
                                    .and_then(Value::as_str)
                                    .map(|industry_id| {
                                        industry_names
                                            .get(industry_id)
                                            .cloned()
                                            .unwrap_or_else(|| industry_id.to_owned())
                                    })
                                    .unwrap_or_else(|| "—".to_owned());
                                let parent = row
                                    .get("parent_id")
                                    .and_then(Value::as_str)
                                    .map(|parent_id| {
                                        department_names
                                            .get(parent_id)
                                            .cloned()
                                            .unwrap_or_else(|| parent_id.to_owned())
                                    })
                                    .unwrap_or_else(|| "—".to_owned());
                                let job_count = jobs_for_departments
                                    .iter()
                                    .filter(|job| {
                                        placements(job)
                                            .iter()
                                            .any(|p| text(p, "department_id") == id)
                                    })
                                    .count();
                                let primary = if row
                                    .get("is_primary")
                                    .and_then(Value::as_bool)
                                    .unwrap_or(false)
                                {
                                    "primary"
                                } else {
                                    "—"
                                };
                                view! {
                                    <tr>
                                        <td><strong>{text(row, "name")}</strong></td>
                                        <td>{primary}</td>
                                        <td>{industry}</td>
                                        <td class="mono">{row.get("ordinal").and_then(Value::as_i64).map(|n| n.to_string()).unwrap_or_else(|| "—".to_owned())}</td>
                                        <td class="num">{fmt_int(job_count as i64)}</td>
                                        <td class="mono">{parent}</td>
                                    </tr>
                                }
                            }).collect_view()}
                        </tbody>
                    </table>
                }.into_any()
            }}
            <p class="muted">"A sibling department that sets one knowledge key to a different value is a department_conflict compile error, resolved only by a job-layer row."</p>
        </section>
    }
}

#[component]
fn JobsReleases(
    jobs: Vec<Value>,
    selected: RwSignal<Option<String>>,
    detail: LocalResource<Result<JobDetail, ApiError>>,
    detail_retry: Callback<()>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let notice = RwSignal::new(Option::<String>::None);
    let publish = move |_| {
        let ctx = ctx;
        let job_id = selected.get().unwrap_or_default();
        let refresh = detail_retry;
        leptos::task::spawn_local(async move {
            match ctx
                .invoke(
                    "job_releases.publish",
                    json!({ "job_id": job_id }),
                    InvokeOptions::default(),
                )
                .await
            {
                Ok(_) => {
                    notice.set(Some("Release published.".to_owned()));
                    refresh.run(());
                }
                Err(error) => notice.set(Some(error.to_string())),
            }
        });
    };

    view! {
        <PositionSelect jobs=jobs selected=selected/>
        <h2 id="releases">"Releases"</h2>
        <button
            type="button"
            class="btn small"
            disabled=move || selected.get().unwrap_or_default().is_empty()
            on:click=publish
        >
            "Publish release"
        </button>
        {move || match detail.get() {
            None => view! {
                <p class="muted">"Loading the selected position…"</p>
            }.into_any(),
            Some(Err(error)) => view! {
                <ErrorPanel error=error on_retry=detail_retry/>
            }.into_any(),
            Some(Ok(detail)) => {
                if detail.releases.is_empty() {
                    view! {
                        <Empty message="No release has been published for this position.".to_owned()/>
                    }.into_any()
                } else {
                    view! {
                        <table class="table" data-testid="jobs-releases">
                            <thead><tr><th>"Release"</th><th>"Hash"</th><th>"Status"</th><th>"Version"</th><th>"Published"</th></tr></thead>
                            <tbody>
                                {detail.releases.into_iter().map(|row| view! {
                                    <tr>
                                        <td class="mono">{short(text(&row, "id"))}</td>
                                        <td class="mono" title=text(&row, "release_hash")>{short(text(&row, "release_hash"))}</td>
                                        <td><StatusPill status=text(&row, "status")/></td>
                                        <td class="mono">{int(&row, "version").to_string()}</td>
                                        <td class="mono">{text(&row, "created_at")}</td>
                                    </tr>
                                }).collect_view()}
                            </tbody>
                        </table>
                    }.into_any()
                }
            }
        }}
        <p class="muted">"A release is immutable and pinned by a content hash. A release change is a new binding and a gate; it never rewrites a live binding."</p>
        {move || notice.get().map(|message| view! {
            <p class="notice" role="alert">{message}</p>
        })}
    }
}

#[component]
fn JobsBindings(
    jobs: Vec<Value>,
    selected: RwSignal<Option<String>>,
    detail: LocalResource<Result<JobDetail, ApiError>>,
    detail_retry: Callback<()>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let card_id = RwSignal::new(String::new());
    let expected_hash = RwSignal::new(String::new());
    let release_id = RwSignal::new(String::new());
    let agent_id = RwSignal::new(String::new());
    let notice = RwSignal::new(Option::<String>::None);

    let bind = move |_| {
        let ctx = ctx;
        let job_id = selected.get().unwrap_or_default();
        let release = release_id.get();
        let agent = agent_id.get();
        let refresh = detail_retry;
        leptos::task::spawn_local(async move {
            match ctx
                .invoke(
                    "job_bindings.create",
                    json!({
                        "job_id": job_id,
                        "release_id": release,
                        "executor_kind": "internal_agent",
                        "capability_agent_id": agent,
                    }),
                    InvokeOptions::default(),
                )
                .await
            {
                Ok(_) => {
                    notice.set(Some("Binding created.".to_owned()));
                    refresh.run(());
                }
                Err(error) => notice.set(Some(error.to_string())),
            }
        });
    };

    let start = move |binding: Value| {
        let ctx = ctx;
        let card = card_id.get();
        let hash = expected_hash.get();
        leptos::task::spawn_local(async move {
            let outcome = start_run(
                |action, input| async move {
                    ctx.invoke(action, input, InvokeOptions::default())
                        .await
                        .map(|invocation| invocation.output)
                        .map_err(|error| error.to_string())
                },
                &card,
                &binding,
                &hash,
            )
            .await;
            let notice_text = match outcome {
                Ok(notice) | Err(notice) => notice,
            };
            notice.set(Some(notice_text));
        });
    };

    view! {
        <PositionSelect jobs=jobs selected=selected/>
        <h2 id="bindings">"Bindings"</h2>
        {move || match detail.get() {
            None => view! {
                <p class="muted">"Loading the selected position…"</p>
            }.into_any(),
            Some(Err(error)) => view! {
                <ErrorPanel error=error on_retry=detail_retry/>
            }.into_any(),
            Some(Ok(detail)) => {
                let releases = detail.releases;
                let bindings = detail.bindings;
                let agents = detail.agents;
                let wiring = detail.wiring;
                view! {
                    {if bindings.is_empty() {
                        view! { <Empty message="No binding pins this position yet.".to_owned()/> }.into_any()
                    } else {
                        view! {
                            <table class="table" data-testid="jobs-bindings">
                                <thead><tr><th>"Pinned release"</th><th>"Executor"</th><th>"Status"</th><th>"Start a run"</th></tr></thead>
                                <tbody>
                                    {bindings.into_iter().map(|row| {
                                        let start_row = row.clone();
                                        view! {
                                            <tr>
                                                <td class="mono" title=text(&row, "release_hash")>{short(text(&row, "release_hash"))}</td>
                                                <td>{text(&row, "executor_kind")}</td>
                                                <td><StatusPill status=text(&row, "status")/></td>
                                                <td>
                                                    <button class="btn small" on:click=move |_| start(start_row.clone())>
                                                        "Start run"
                                                    </button>
                                                </td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                            <div class="panel">
                                <h3>"Start a run against a binding"</h3>
                                <p class="muted">"The card must be assigned to this binding. Leave the expected hash empty to accept the binding's own pin; name a different hash to prove the server's 409."</p>
                                <label class="field">
                                    <span>"Card id"</span>
                                    <input class="input mono" placeholder="00000000-0000-0000-0000-000000000000"
                                        on:input=move |event| card_id.set(event_target_value(&event))/></label>
                                <label class="field">
                                    <span>"Expected release hash (optional)"</span>
                                    <input class="input mono" placeholder="the hash the caller expects"
                                        on:input=move |event| expected_hash.set(event_target_value(&event))/></label>
                                <p class="muted">"Choose Start run on the binding above after filling the card id."</p>
                            </div>
                        }.into_any()
                    }}
                    <h3>"Role wiring"</h3>
                    {if wiring.is_empty() {
                        view! { <Empty message="No binding pins this position; no role wiring to report.".to_owned()/> }.into_any()
                    } else {
                        view! {
                            <table class="table" data-testid="jobs-wiring">
                                <thead><tr><th>"Role"</th><th>"Binding"</th><th>"Authorities"</th><th>"Role prompt"</th></tr></thead>
                                <tbody>
                                    {wiring.into_iter().map(|row| {
                                        let authorities = format!(
                                            "{} of {} allowed",
                                            int(&row, "allowed"),
                                            int(&row, "effective")
                                        );
                                        view! {
                                            <tr>
                                                <td class="mono">{text(&row, "meta_role")}</td>
                                                <td><StatusPill status=text(&row, "status")/></td>
                                                <td>{authorities}</td>
                                                <td data-testid="job-prompt">{text(&row, "prompt")}</td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                        }.into_any()
                    }}
                    <h3 id="create-binding">"Create a binding"</h3>
                    <div class="panel">
                        <label class="field">
                            <span>"Release"</span>
                            <select class="input" on:change=move |event| release_id.set(event_target_value(&event))>
                                <option value="">"Choose a published release"</option>
                                {releases.iter().map(|row| {
                                    let id = text(row, "id");
                                    let label = format!("{} · {}", short(text(row, "release_hash")), text(row, "status"));
                                    view! { <option value=id>{label}</option> }
                                }).collect_view()}
                            </select></label>
                        <label class="field">
                            <span>"Capability agent"</span>
                            <select class="input" on:change=move |event| agent_id.set(event_target_value(&event))>
                                <option value="">"Choose a capability agent"</option>
                                {agents.iter().map(|row| {
                                    let id = text(row, "id");
                                    let label = format!("{} · {}", text(row, "key"), text(row, "status"));
                                    view! { <option value=id>{label}</option> }
                                }).collect_view()}
                            </select></label>
                        <p class="muted">"The binding pins the release and executes the agent; the run path is the one below."</p>
                        <button class="btn"
                            disabled=move || release_id.get().is_empty() || agent_id.get().is_empty()
                            on:click=bind>"Create binding"</button>
                    </div>
                }.into_any()
            }
        }}
        {move || notice.get().map(|message| view! {
            <p class="notice" role="alert">{message}</p>
        })}
    }
}

#[component]
fn JobsAnatomy(
    jobs: Vec<Value>,
    industries: Vec<Value>,
    selected: RwSignal<Option<String>>,
    detail: LocalResource<Result<JobDetail, ApiError>>,
    detail_retry: Callback<()>,
) -> impl IntoView {
    let jobs_for_select = jobs.clone();
    let jobs_for_find = jobs;
    view! {
        <PositionSelect jobs=jobs_for_select selected=selected/>
        {move || {
            let Some(job_id) = selected.get() else {
                return view! {
                    <Empty message="Choose a position to read its anatomy.".to_owned()/>
                }.into_any();
            };
            let Some(job) = jobs_for_find
                .iter()
                .find(|row| text(row, "id") == job_id)
                .cloned()
            else {
                return view! {
                    <Empty message="That position is not in the tenant's catalogue.".to_owned()/>
                }.into_any();
            };
            match detail.get() {
                None => view! {
                    <p class="muted">"Loading the selected position…"</p>
                }.into_any(),
                Some(Err(error)) => view! {
                    <ErrorPanel error=error on_retry=detail_retry/>
                }.into_any(),
                Some(Ok(detail)) => {
                    let latest = detail.releases.into_iter().next();
                    let snapshot = latest
                        .as_ref()
                        .and_then(|row| row.get("release_snapshot"))
                        .cloned()
                        .unwrap_or(Value::Null);
                    let release_anatomy = snapshot.get("anatomy").cloned().unwrap_or(Value::Null);
                    let definition = job.get("definition").cloned().unwrap_or(Value::Null);
                    let release_label = match &latest {
                        Some(release) => format!(
                            "release {} · status {} · published {}",
                            text(release, "release_hash"),
                            text(release, "status"),
                            text(release, "created_at")
                        ),
                        None => "draft — no release is published for this position yet".to_owned(),
                    };
                    let title = text(&job, "title");
                    let industry = industries
                        .iter()
                        .find(|row| text(row, "id") == text(&job, "industry_id"))
                        .map(|row| text(row, "name"))
                        .unwrap_or_else(|| text(&job, "industry_id"));
                    let departments_text = department_names(&job).join(" · ");
                    let placement = if departments_text.is_empty() {
                        format!("{industry} · no department")
                    } else {
                        format!("{industry} · {departments_text}")
                    };
                    let field_value = |key: &str| -> Value {
                        let from_release = release_anatomy.get(key).cloned().unwrap_or(Value::Null);
                        if from_release.is_null() {
                            definition.get(key).cloned().unwrap_or(Value::Null)
                        } else {
                            from_release
                        }
                    };
                    let value_of = |key: &str| -> String {
                        let value = field_value(key);
                        if value.is_null() {
                            "—".to_owned()
                        } else {
                            json_text(&value)
                        }
                    };
                    let grants_value = match field_value("grants") {
                        Value::Array(items) => {
                            if items.is_empty() {
                                "—".to_owned()
                            } else {
                                items.iter().map(json_text).collect::<Vec<_>>().join(", ")
                            }
                        }
                        other if other.is_null() => "—".to_owned(),
                        other => json_text(&other),
                    };
                    let executor_fallback = detail
                        .bindings
                        .first()
                        .map(|row| text(row, "executor_kind"))
                        .unwrap_or_else(|| "—".to_owned());
                    let executor = match field_value("executor_kind") {
                        Value::String(slug) if !slug.is_empty() => slug,
                        _ => executor_fallback,
                    };
                    let model_params = {
                        let model = field_value("model_ref");
                        let params = field_value("params");
                        match (model.is_null(), params.is_null()) {
                            (true, true) => "—".to_owned(),
                            (false, true) => json_text(&model),
                            (true, false) => json_text(&params),
                            (false, false) => format!("{} · {}", json_text(&model), json_text(&params)),
                        }
                    };
                    let release_hash = latest
                        .as_ref()
                        .map(|row| text(row, "release_hash"))
                        .unwrap_or_else(|| "—".to_owned());
                    let release_status = latest
                        .as_ref()
                        .map(|row| text(row, "status"))
                        .unwrap_or_else(|| "draft".to_owned());
                    let release_created = latest
                        .as_ref()
                        .map(|row| text(row, "created_at"))
                        .unwrap_or_else(|| "—".to_owned());
                    let known: Vec<(&str, &str, String, &str)> = vec![
                        ("job_key", "stable position key", text(&job, "key"), "conveyor (job_catalogue)"),
                        ("title", "display title", title.clone(), "conveyor (job_catalogue)"),
                        ("placement", "industry, ordered departments, region", placement, "conveyor"),
                        ("charter", "purpose, outcomes, non-goals, escalation", value_of("charter"), "conveyor (release instruction)"),
                        ("capability binding", "one or more capabilities", value_of("capabilities"), "conveyor (job_binding)"),
                        ("procedure_ref", "published procedure version(s)", value_of("procedure_ref"), "conveyor (procedure)"),
                        ("executor", "procedure | internal_agent", executor, "conveyor (job_binding)"),
                        ("model_ref, params", "inference-router model and parameters", model_params, "conveyor (release)"),
                        ("prompt_recipe", "compiled-prompt recipe", value_of("prompt_recipe"), "conveyor (release)"),
                        ("knowledge pins", "layer kinds + capability pack", value_of("knowledge"), "conveyor (release)"),
                        ("memory policy", "recall scope, hot/cold, write rules", value_of("memory"), "conveyor (release)"),
                        ("tool grants", "operation allowlist + per-call gate", grants_value, "conveyor (release)"),
                        ("tool binding", "pinned toolkit versions, ceiling, credential", value_of("binding"), "conveyor (tool_binding)"),
                        ("decision options", "laya option sets and policies", value_of("decision_options"), "conveyor (decision_*)"),
                        ("limits", "max iterations, timeout, token/cost budget", value_of("limits"), "conveyor (release)"),
                        ("gates", "required approvals, dual control, evidence", value_of("gates"), "conveyor (binding + policy)"),
                        ("authority", "what the job may do without a gate", value_of("authority"), "conveyor binding"),
                        ("metrics", "computed from execution", "—".to_owned(), "conveyor (read model)"),
                        ("release_hash", "immutable release content hash", release_hash, "conveyor (job_release)"),
                        ("release_status", "published | retired | draft", release_status, "conveyor (job_release)"),
                        ("published_at", "release compile time", release_created, "conveyor (job_release)"),
                    ];
                    let known_keys = [
                        "job_key", "title", "charter", "capabilities", "capability_binding",
                        "procedure_ref", "executor_kind", "model_ref", "params", "prompt_recipe",
                        "knowledge", "memory", "grants", "binding", "decision_options", "limits",
                        "gates", "authority", "metrics",
                    ];
                    let mut extra: Vec<(String, String)> = release_anatomy
                        .as_object()
                        .map(|object| {
                            object
                                .iter()
                                .filter(|(key, _)| !known_keys.contains(&key.as_str()))
                                .map(|(key, value)| (key.clone(), json_text(value)))
                                .collect()
                        })
                        .unwrap_or_default();
                    extra.sort_by(|left, right| left.0.cmp(&right.0));
                    let layers: Vec<Value> = snapshot
                        .get("layer_values")
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default();
                    let anatomy_title = format!("{title} · anatomy");
                    view! {
                        <h2>{anatomy_title}</h2>
                        <p class="muted">"One author: the conveyor. Every field lives in the catalogue or the immutable release; nothing is authored in another system for a conveyor job."</p>
                        <p class="muted" data-testid="jobs-anatomy-release">{release_label}</p>
                        <table class="table" data-testid="jobs-anatomy">
                            <thead><tr><th>"Field"</th><th>"Meaning"</th><th>"Value"</th><th>"Author"</th></tr></thead>
                            <tbody>
                                {known.into_iter().map(|(field, meaning, value, author)| view! {
                                    <tr>
                                        <td class="mono">{field}</td>
                                        <td>{meaning}</td>
                                        <td class="mono">{value}</td>
                                        <td><small>{author}</small></td>
                                    </tr>
                                }).collect_view()}
                                {extra.into_iter().map(|(field, value)| view! {
                                    <tr>
                                        <td class="mono">{field}</td>
                                        <td>"release snapshot field"</td>
                                        <td class="mono">{value}</td>
                                        <td><small>"conveyor (release)"</small></td>
                                    </tr>
                                }).collect_view()}
                            </tbody>
                        </table>
                        {if layers.is_empty() {
                            view! {
                                <p class="muted">"No resolved knowledge layers are carried by this position yet."</p>
                            }.into_any()
                        } else {
                            view! {
                                <h3>"Resolved release layers"</h3>
                                <table class="table" data-testid="jobs-anatomy-layers">
                                    <thead><tr><th>"Kind"</th><th>"Value"</th><th>"Required"</th><th>"Source"</th></tr></thead>
                                    <tbody>
                                        {layers.into_iter().map(|row| view! {
                                            <tr>
                                                <td class="mono">{text(&row, "kind")}</td>
                                                <td class="mono">{row.get("value").map(json_text).unwrap_or_else(|| "—".to_owned())}</td>
                                                <td>{if row.get("required").and_then(Value::as_bool).unwrap_or(false) { "yes" } else { "no" }}</td>
                                                <td class="mono">{row.get("source").map(json_text).unwrap_or_else(|| "—".to_owned())}</td>
                                            </tr>
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            }.into_any()
                        }}
                        <p class="muted">"Rule: a job may lower a limit at run time, never raise it. The resolved job_key, release_hash, procedure_ref, model_ref and allowed_actions travel in the run's input hash."</p>
                    }.into_any()
                }
            }
        }}
    }
}

#[component]
fn JobsLegacyImport(tab_signal: RwSignal<String>) -> impl IntoView {
    view! {
        <section class="panel" data-testid="jobs-legacy-import">
            <h2>"Legacy import — not the live model"</h2>
            <p class="muted">
                "The S12 study carried 92 historical agent job seeds from the RM defaults and the earlier v4 registry. SPEC_V2 replaces that vocabulary with the conveyor's own job_catalogue: a person curates positions, publishes releases and binds them. The historical snapshot remains import material."
            </p>
            <div class="kv">
                <dt>"Historical definitions"</dt><dd>"92 RM/v4 entries — import material"</dd>
                <dt>"Live model"</dt><dd>"industry → department → jobs authored in job_catalogue"</dd>
                <dt>"Use"</dt><dd>"import reference; no historical job is automatically live"</dd>
            </div>
            <button
                type="button"
                class="btn small"
                data-testid="jobs-open-catalogue"
                on:click=move |_| tab_signal.set("catalogue".to_owned())
            >
                "Open the live catalogue"
            </button>
            <p class="muted">"A draft catalogue may be generated from the derivation chain; a person curates it into published jobs. V2 does not auto-generate a thousand live jobs from an ontology."</p>
        </section>
    }
}
