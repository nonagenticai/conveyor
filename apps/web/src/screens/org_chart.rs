//! T20 U5 — the organisation destinations (SPEC_V2 §4.7, §10.5.1; issue #1182).
//!
//! `/organisation/chart` is one read of one graph behind a four-scope switcher; the chart is a
//! DOM tree whose node is a button and a URL, with the selected seat's ancestors and their
//! authority beside it. `/organisation/raci` is the assignment matrix; a second `A` is refused
//! in the form with the server's own `409 accountable_exists`. `/organisation/positions/:id` is
//! one seat: its chain, its delegations with their expiry, and the escalation each decision
//! class resolves to.
//!
//! Every read is an action's own output. The screens add no row, no action and no fixture.

use std::collections::{HashMap, HashSet};

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_params_map;
use serde_json::{Value, json};
use wasm_bindgen::JsCast;

use crate::api::{ApiError, Client, InvokeOptions};
use crate::components::{Empty, ErrorPanel};
use crate::screens::v2::NotYetLive;
use crate::screens::v2_data::{get_all_pages, read_all_rows, text};
use crate::state::AppCtx;

// ── shared helpers ───────────────────────────────────────────────────────────────────────

pub(crate) fn select_value(event: &web_sys::Event) -> String {
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::HtmlSelectElement>().ok())
        .map(|select| select.value())
        .unwrap_or_default()
}

fn input_value(event: &web_sys::Event) -> String {
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
        .map(|input| input.value())
        .unwrap_or_default()
}

/// A deep link may name the scope: `?scope=programme&id=<uuid>`.
fn query_param(name: &str) -> Option<String> {
    let search = web_sys::window()?.location().search().ok()?;
    let search = search.strip_prefix('?')?;
    search.split('&').find_map(|pair| {
        let (key, value) = pair.split_once('=')?;
        (key == name).then(|| value.to_owned())
    })
}

/// The server's refusal with its status and machine code, never a client paraphrase.
pub(crate) fn refusal(error: &ApiError) -> String {
    match error {
        ApiError::Conflict(_) => format!("409 {error}"),
        ApiError::Invalid { .. } => format!("422 {error}"),
        ApiError::Forbidden(_) => format!("403 {error}"),
        ApiError::NotFound(_) => format!("404 {error}"),
        ApiError::Precondition { .. } => format!("412 {error}"),
        other => other.to_string(),
    }
}

// ── /organisation/chart ─────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, Default)]
struct ScopeOptions {
    programmes: Vec<Value>,
    projects: Vec<Value>,
    projects_error: Option<String>,
}

async fn load_scopes(ctx: AppCtx) -> Result<ScopeOptions, ApiError> {
    let client = ctx.client();
    let programmes = if ctx.has_action("programmes.list") {
        read_all_rows(&client, "programmes.list", json!({ "limit": 200 })).await?
    } else {
        Vec::new()
    };
    let (projects, projects_error) = match get_all_pages(&client, "/api/projects?limit=200").await {
        Ok(projects) => (projects, None),
        Err(error) => (Vec::new(), Some(error.to_string())),
    };
    Ok(ScopeOptions {
        programmes,
        projects,
        projects_error,
    })
}

async fn load_chart(ctx: AppCtx, kind: String, id: String) -> Result<Value, ApiError> {
    let client = ctx.client();
    let mut input = json!({ "scope_kind": kind });
    // A non-tenant scope with no row is sent as-is: the server's 422 names `scope_id`, and the
    // screen shows it rather than inventing a client-side message.
    if kind != "tenant" && !id.is_empty() {
        input["scope_id"] = json!(id);
    }
    Ok(client
        .invoke("positions.chart", input, InvokeOptions::default())
        .await?
        .output)
}

/// `(seat id, depth, authority rows)`, the selected seat first and then its ancestors.
async fn load_panel(ctx: AppCtx, id: String) -> Result<Vec<(String, i64, Vec<Value>)>, ApiError> {
    let client = ctx.client();
    let detail = client
        .invoke(
            "positions.get",
            json!({ "id": id }),
            InvokeOptions::default(),
        )
        .await?
        .output;
    let mut seats = vec![(id.clone(), 0, authority_rows(&ctx, &client, &id).await?)];
    if let Some(ancestors) = detail["ancestors"].as_array() {
        for ancestor in ancestors {
            let position_id = text(ancestor, "position_id");
            let depth = ancestor["depth"].as_i64().unwrap_or(0);
            let rows = authority_rows(&ctx, &client, &position_id).await?;
            seats.push((position_id, depth, rows));
        }
    }
    Ok(seats)
}

async fn authority_rows(
    ctx: &AppCtx,
    client: &Client,
    position_id: &str,
) -> Result<Vec<Value>, ApiError> {
    if ctx.has_action("authority.list") {
        read_all_rows(
            client,
            "authority.list",
            json!({ "position_id": position_id }),
        )
        .await
    } else {
        Ok(Vec::new())
    }
}

fn node_view(
    node: Value,
    by_parent: &HashMap<String, Vec<Value>>,
    letters: &HashMap<String, Vec<String>>,
    selected: RwSignal<String>,
) -> AnyView {
    let id = text(&node, "id");
    let title = text(&node, "title");
    let kind = text(&node, "scope_kind");
    let href = format!("/organisation/positions/{id}");
    let link_label = format!("open {title}");
    let click_id = id.clone();
    let badge_key = id.clone();
    let child_key = id.clone();
    let badges = letters.get(&badge_key).cloned().unwrap_or_default();
    let children = by_parent.get(&child_key).cloned().unwrap_or_default();
    let child_views = children
        .into_iter()
        .map(|child| node_view(child, by_parent, letters, selected))
        .collect::<Vec<_>>();
    view! {
        <li class="chart-node-row">
            <button
                class="btn chart-node"
                type="button"
                on:click=move |_| selected.set(click_id.clone())
            >
                {title}
            </button>
            <span class="muted">{kind}</span>
            {badges
                .into_iter()
                .map(|letter| view! { <span class="pill">{letter}</span> })
                .collect_view()}
            <A href=href attr:aria-label=link_label>"open"</A>
            <ul class="chart-children">{child_views.into_iter().collect_view()}</ul>
        </li>
    }
    .into_any()
}

#[component]
pub fn OrgChartScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let has = move || ctx.has_action("positions.chart");
    let kind = RwSignal::new(query_param("scope").unwrap_or_else(|| "tenant".to_owned()));
    let scope_id = RwSignal::new(query_param("id").unwrap_or_default());
    let wp_project = RwSignal::new(String::new());
    let selected = RwSignal::new(String::new());

    let scopes = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        async move { load_scopes(ctx).await }
    });
    let chart = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let kind = kind.get();
        let id = scope_id.get();
        async move { load_chart(ctx, kind, id).await }
    });
    let work_packages = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let project = wp_project.get();
        async move {
            if project.is_empty() || !ctx.has_action("wbs.list") {
                Ok(Vec::new())
            } else {
                read_all_rows(&ctx.client(), "wbs.list", json!({ "project_id": project })).await
            }
        }
    });
    let panel = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let id = selected.get();
        async move {
            if id.is_empty() {
                Ok(Vec::new())
            } else {
                load_panel(ctx, id).await
            }
        }
    });
    let retry_chart = Callback::new(move |_| chart.refetch());
    let retry_panel = Callback::new(move |_| panel.refetch());

    view! {
        <section class="screen" aria-labelledby="org-chart-title">
            <header class="screen-head">
                <div>
                    <h1 id="org-chart-title">"Org chart"</h1>
                    <p class="muted">
                        "One graph, four projections. Every node is a URL to its seat."
                    </p>
                </div>
                <button class="btn" on:click=move |_| chart.refetch()>"Refresh"</button>
            </header>
            {move || if !has() {
                view! {
                    <NotYetLive
                        slice="T20"
                        detail="The org chart is not in this principal's manifest"
                    />
                }
                .into_any()
            } else {
                view! {
                    <div class="filters">
                        <label class="field">
                            <span>"Scope"</span>
                            {move || {
                                let current = kind.get();
                                view! {
                                    <select on:change=move |event| {
                                        kind.set(select_value(&event));
                                        scope_id.set(String::new());
                                        selected.set(String::new());
                                    }>
                                        <option value="tenant" selected=current == "tenant">"Whole organisation"</option>
                                        <option value="programme" selected=current == "programme">"Programme"</option>
                                        <option value="project" selected=current == "project">"Project"</option>
                                        <option value="work_package" selected=current == "work_package">"Work package"</option>
                                    </select>
                                }
                            }}
                        </label>
                        {move || (kind.get() != "tenant").then(|| view! {
                            <label class="field">
                                <span>"Scope row"</span>
                                <select on:change=move |event| scope_id.set(select_value(&event))>
                                    {move || {
                                        let current = kind.get();
                                        let selected_now = scope_id.get();
                                        let value = scopes.get();
                                        let items: Vec<Value> = match (&value, current.as_str()) {
                                            (Some(Ok(options)), "programme") => options.programmes.clone(),
                                            (Some(Ok(options)), "project") => options.projects.clone(),
                                            _ => Vec::new(),
                                        };
                                        items
                                            .into_iter()
                                            .map(|row| {
                                                let id = text(&row, "id");
                                                let name = text(&row, "name");
                                                let is_selected = id == selected_now;
                                                view! { <option value=id selected=is_selected>{name}</option> }
                                                    .into_any()
                                            })
                                            .collect_view()
                                    }}
                                </select>
                            </label>
                        })}
                        {move || {
                            let current = kind.get();
                            (current == "work_package").then(|| view! {
                                <label class="field">
                                    <span>"Project"</span>
                                    <select on:change=move |event| {
                                        wp_project.set(select_value(&event));
                                        scope_id.set(String::new());
                                    }>
                                        {move || {
                                            let value = scopes.get();
                                            let items = match &value {
                                                Some(Ok(options)) => options.projects.clone(),
                                                _ => Vec::new(),
                                            };
                                            items
                                                .into_iter()
                                                .map(|row| {
                                                    let id = text(&row, "id");
                                                    let name = text(&row, "name");
                                                    view! { <option value=id>{name}</option> }.into_any()
                                                })
                                                .collect_view()
                                        }}
                                    </select>
                                </label>
                                <label class="field">
                                    <span>"Work package"</span>
                                    <select on:change=move |event| scope_id.set(select_value(&event))>
                                        {move || {
                                            let value = work_packages.get();
                                            let items = match &value {
                                                Some(Ok(rows)) => rows
                                                    .iter()
                                                    .filter(|row| text(row, "kind") == "work_package")
                                                    .cloned()
                                                    .collect::<Vec<_>>(),
                                                _ => Vec::new(),
                                            };
                                            items
                                                .into_iter()
                                                .map(|row| {
                                                    let id = text(&row, "id");
                                                    let title = text(&row, "title");
                                                    view! { <option value=id>{title}</option> }.into_any()
                                                })
                                                .collect_view()
                                        }}
                                    </select>
                                </label>
                            })
                        }}
                    </div>
                    {move || {
                        let value = scopes.get();
                        match value {
                            Some(Ok(options)) => options.projects_error.map(|detail| view! {
                                <p class="problem">{format!("The project read failed: {detail}")}</p>
                            }).into_any(),
                            _ => ().into_any(),
                        }
                    }}
                    {move || match chart.get() {
                        None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                        Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry_chart/> }.into_any(),
                        Some(Ok(data)) => {
                            let nodes = data["nodes"].as_array().cloned().unwrap_or_default();
                            if nodes.is_empty() {
                                view! {
                                    <Empty message="No seat serves this scope yet. Create a seat at this scope with positions.create (change chain) to give it a command path.".to_owned()/>
                                }
                                .into_any()
                            } else {
                                let edges = data["edges"].as_array().cloned().unwrap_or_default();
                                let overlay = data["overlay"].as_array().cloned().unwrap_or_default();
                                let mut by_parent: HashMap<String, Vec<Value>> = HashMap::new();
                                let mut child_ids: HashSet<String> = HashSet::new();
                                for edge in &edges {
                                    let parent = text(edge, "parent_id");
                                    let child = text(edge, "child_id");
                                    child_ids.insert(child.clone());
                                    if let Some(node) = nodes
                                        .iter()
                                        .find(|node| text(node, "id") == child)
                                        .cloned()
                                    {
                                        by_parent.entry(parent).or_default().push(node);
                                    }
                                }
                                let mut letters: HashMap<String, Vec<String>> = HashMap::new();
                                for entry in &overlay {
                                    letters
                                        .entry(text(entry, "position_id"))
                                        .or_default()
                                        .push(text(entry, "letter"));
                                }
                                let roots: Vec<Value> = nodes
                                    .iter()
                                    .filter(|node| !child_ids.contains(&text(node, "id")))
                                    .cloned()
                                    .collect();
                                let roots = if roots.is_empty() { nodes.clone() } else { roots };
                                let root_views = roots
                                    .into_iter()
                                    .map(|node| node_view(node, &by_parent, &letters, selected))
                                    .collect::<Vec<_>>();
                                view! {
                                    <div class="split">
                                        <div class="tree-pane">
                                            <ul class="chart-tree">
                                                {root_views.into_iter().collect_view()}
                                            </ul>
                                        </div>
                                        <aside
                                            class="detail-pane"
                                            aria-label="Seat ancestors and authority"
                                        >
                                            {move || match panel.get() {
                                                None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                                                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry_panel/> }.into_any(),
                                                Some(Ok(seats)) if seats.is_empty() => view! {
                                                    <p class="muted">"Select a seat to read its ancestors and their authority."</p>
                                                }.into_any(),
                                                Some(Ok(seats)) => view! {
                                                    <h2>"Ancestors and authority"</h2>
                                                    <ol>
                                                        {seats
                                                            .into_iter()
                                                            .map(|(position_id, depth, authorities)| {
                                                                let href = format!("/organisation/positions/{position_id}");
                                                                view! {
                                                                    <li>
                                                                        <A href=href>{position_id.clone()}</A>
                                                                        <span class="muted">
                                                                            {if depth == 0 {
                                                                                "this seat".to_owned()
                                                                            } else {
                                                                                format!("ancestor {depth}")
                                                                            }}
                                                                        </span>
                                                                        {if authorities.is_empty() {
                                                                            view! { <p class="field-hint">"No authority rows."</p> }.into_any()
                                                                        } else {
                                                                            view! {
                                                                                <table class="table">
                                                                                    <thead>
                                                                                        <tr>
                                                                                            <th>"Action"</th>
                                                                                            <th>"Class"</th>
                                                                                            <th>"Allowed"</th>
                                                                                            <th>"Ceiling"</th>
                                                                                        </tr>
                                                                                    </thead>
                                                                                    <tbody>
                                                                                        {authorities
                                                                                            .into_iter()
                                                                                            .map(|row| {
                                                                                                view! {
                                                                                                    <tr>
                                                                                                        <td>{text(&row, "action")}</td>
                                                                                                        <td>{text(&row, "decision_class")}</td>
                                                                                                        <td>{if row["allowed"].as_bool().unwrap_or(false) { "yes" } else { "no" }}</td>
                                                                                                        <td>{text(&row, "max_effect")}</td>
                                                                                                    </tr>
                                                                                                }
                                                                                            })
                                                                                            .collect_view()}
                                                                                    </tbody>
                                                                                </table>
                                                                            }.into_any()
                                                                        }}
                                                                    </li>
                                                                }
                                                            })
                                                            .collect_view()}
                                                    </ol>
                                                }.into_any(),
                                            }}
                                        </aside>
                                    </div>
                                }
                                .into_any()
                            }
                        }
                    }}
                }
                .into_any()
            }}
        </section>
    }
}

// ── /organisation/raci ──────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, Default)]
struct RaciData {
    matrix: Value,
    assignments: Vec<Value>,
    seats: Vec<Value>,
}

async fn load_raci(ctx: AppCtx) -> Result<RaciData, ApiError> {
    let client = ctx.client();
    let matrix = client
        .invoke("raci.matrix", json!({}), InvokeOptions::default())
        .await?
        .output;
    let assignments = if ctx.has_action("raci.list") {
        read_all_rows(&client, "raci.list", json!({})).await?
    } else {
        Vec::new()
    };
    let seats = if ctx.has_action("positions.list") {
        read_all_rows(&client, "positions.list", json!({})).await?
    } else {
        Vec::new()
    };
    Ok(RaciData {
        matrix,
        assignments,
        seats,
    })
}

#[component]
pub fn RaciScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let has = move || ctx.has_action("raci.matrix");
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        async move { load_raci(ctx).await }
    });
    let retry = Callback::new(move |_| data.refetch());
    let subject_kind = RwSignal::new("programme".to_owned());
    let subject_id = RwSignal::new(String::new());
    let letter = RwSignal::new("A".to_owned());
    let position_id = RwSignal::new(String::new());
    let notice = RwSignal::new(Option::<String>::None);

    let assign = move |_| {
        let ctx = ctx;
        let subject_kind = subject_kind.get();
        let subject_id = subject_id.get();
        let letter = letter.get();
        let position_id = position_id.get();
        leptos::task::spawn_local(async move {
            if subject_id.is_empty() || position_id.is_empty() {
                notice.set(Some(
                    "Name the subject id and the seat before assigning.".to_owned(),
                ));
                return;
            }
            let input = json!({
                "subject_kind": subject_kind,
                "subject_id": subject_id,
                "letter": letter,
                "position_id": position_id,
            });
            match ctx
                .invoke("raci.assign", input, InvokeOptions::default())
                .await
            {
                Ok(_) => {
                    notice.set(None);
                    data.refetch();
                }
                Err(error) => notice.set(Some(refusal(&error))),
            }
        });
    };

    let revoke = move |id: String, version: i64| {
        let ctx = ctx;
        leptos::task::spawn_local(async move {
            let input = json!({ "id": id, "version": version });
            match ctx
                .invoke("raci.revoke", input, InvokeOptions::default())
                .await
            {
                Ok(_) => {
                    notice.set(None);
                    data.refetch();
                }
                Err(error) => notice.set(Some(refusal(&error))),
            }
        });
    };

    view! {
        <section class="screen" aria-labelledby="raci-title">
            <header class="screen-head">
                <div>
                    <h1 id="raci-title">"RACI"</h1>
                    <p class="muted">
                        "A row is a subject, a cell is a seat. Only an approval decides; the letters assign."
                    </p>
                </div>
                <button class="btn" on:click=move |_| data.refetch()>"Refresh"</button>
            </header>
            {move || if !has() {
                view! {
                    <NotYetLive
                        slice="T20"
                        detail="The RACI matrix is not in this principal's manifest"
                    />
                }
                .into_any()
            } else {
                match data.get() {
                    None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                    Some(Ok(data)) => {
                        let sole_holder = data.matrix["sole_holder"].as_bool().unwrap_or(false);
                        let positions = data.matrix["positions"].as_array().cloned().unwrap_or_default();
                        let matrix_rows = data.matrix["rows"].as_array().cloned().unwrap_or_default();
                        let assignments = data.assignments;
                        let seats = data.seats;
                        let mut cells: HashMap<(String, String, String), Vec<String>> = HashMap::new();
                        for row in &matrix_rows {
                            let kind = text(row, "subject_kind");
                            let subject = text(row, "subject_id");
                            if let Some(items) = row["cells"].as_array() {
                                for cell in items {
                                    cells
                                        .entry((kind.clone(), subject.clone(), text(cell, "position_id")))
                                        .or_default()
                                        .push(text(cell, "letter"));
                                }
                            }
                        }
                        view! {
                            {sole_holder.then(|| view! {
                                <p class="field-hint">
                                    "Sole-holder mode: this tenant has one human member, so two seats may share that holder as R and A."
                                </p>
                            })}
                            {move || notice.get().map(|text| view! { <p class="problem" role="alert">{text}</p> })}
                            {if matrix_rows.is_empty() {
                                view! { <Empty message="No RACI assignments in this tenant yet.".to_owned()/> }.into_any()
                            } else {
                                view! {
                                    <table class="table" data-testid="raci-matrix">
                                        <thead>
                                            <tr>
                                                <th>"Subject"</th>
                                                {positions
                                                    .iter()
                                                    .map(|seat| view! { <th>{text(seat, "title")}</th> })
                                                    .collect_view()}
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {matrix_rows
                                                .iter()
                                                .map(|row| {
                                                    let kind = text(row, "subject_kind");
                                                    let subject = text(row, "subject_id");
                                                    view! {
                                                        <tr>
                                                            <td>{format!("{kind} {subject}")}</td>
                                                            {positions
                                                                .iter()
                                                                .map(|seat| {
                                                                    let key = (
                                                                        kind.clone(),
                                                                        subject.clone(),
                                                                        text(seat, "position_id"),
                                                                    );
                                                                    let letters = cells
                                                                        .get(&key)
                                                                        .cloned()
                                                                        .unwrap_or_default()
                                                                        .join(" ");
                                                                    view! { <td>{letters}</td> }
                                                                })
                                                                .collect_view()}
                                                        </tr>
                                                    }
                                                })
                                                .collect_view()}
                                        </tbody>
                                    </table>
                                }.into_any()
                            }}
                            {if ctx.has_action("raci.assign") {
                                view! {
                                    <section class="panel">
                                        <h2>"Assign a letter"</h2>
                                        <div class="filters">
                                            <label class="field">
                                                <span>"Subject kind"</span>
                                                <select on:change=move |event| subject_kind.set(select_value(&event))>
                                                    <option value="programme" selected=true>"programme"</option>
                                                    <option value="project">"project"</option>
                                                    <option value="work_package">"work_package"</option>
                                                    <option value="department">"department"</option>
                                                    <option value="capability">"capability"</option>
                                                </select>
                                            </label>
                                            <label class="field">
                                                <span>"Subject id"</span>
                                                <input
                                                    type="text"
                                                    on:input=move |event| subject_id.set(input_value(&event))
                                                />
                                            </label>
                                            <label class="field">
                                                <span>"Letter"</span>
                                                <select on:change=move |event| letter.set(select_value(&event))>
                                                    <option value="A" selected=true>"A"</option>
                                                    <option value="R">"R"</option>
                                                    <option value="C">"C"</option>
                                                    <option value="I">"I"</option>
                                                </select>
                                            </label>
                                            <label class="field">
                                                <span>"Seat"</span>
                                                <select on:change=move |event| position_id.set(select_value(&event))>
                                                    {seats
                                                        .iter()
                                                        .map(|seat| {
                                                            let id = text(seat, "id");
                                                            let title = text(seat, "title");
                                                            view! { <option value=id>{title}</option> }.into_any()
                                                        })
                                                        .collect_view()}
                                                </select>
                                            </label>
                                        </div>
                                        <button class="btn" type="button" on:click=assign>"Assign"</button>
                                    </section>
                                }.into_any()
                            } else {
                                ().into_any()
                            }}
                            {if assignments.is_empty() {
                                ().into_any()
                            } else {
                                view! {
                                    <section>
                                        <h2>"Assignments"</h2>
                                        <table class="table" data-testid="raci-assignments">
                                            <thead>
                                                <tr>
                                                    <th>"Subject"</th>
                                                    <th>"Letter"</th>
                                                    <th>"Seat"</th>
                                                    <th>"Version"</th>
                                                    <th></th>
                                                </tr>
                                            </thead>
                                            <tbody>
                                                {assignments
                                                    .into_iter()
                                                    .map(|row| {
                                                        let id = text(&row, "id");
                                                        let version = row["version"].as_i64().unwrap_or(0);
                                                        let waived = row["meta"]["sole_holder_waiver"] == true;
                                                        view! {
                                                            <tr>
                                                                <td>{format!("{} {}", text(&row, "subject_kind"), text(&row, "subject_id"))}</td>
                                                                <td>
                                                                    {text(&row, "letter")}
                                                                    {waived.then_some(" (sole-holder exception)")}
                                                                </td>
                                                                <td>{text(&row, "position_id")}</td>
                                                                <td>{version.to_string()}</td>
                                                                <td>
                                                                    <button
                                                                        class="btn"
                                                                        type="button"
                                                                        on:click=move |_| revoke(id.clone(), version)
                                                                    >
                                                                        "Revoke"
                                                                    </button>
                                                                </td>
                                                            </tr>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </tbody>
                                        </table>
                                    </section>
                                }.into_any()
                            }}
                        }
                        .into_any()
                    }
                }
            }}
        </section>
    }
}

// ── /organisation/positions/:id ─────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
enum Escalation {
    Resolved(Value),
    Refused(String),
}

#[derive(Clone, Debug, Default)]
struct SeatData {
    detail: Value,
    authorities: Vec<Value>,
    escalations: Vec<(String, Escalation)>,
}

async fn load_seat(ctx: AppCtx, id: String) -> Result<SeatData, ApiError> {
    let client = ctx.client();
    let detail = client
        .invoke(
            "positions.get",
            json!({ "id": id }),
            InvokeOptions::default(),
        )
        .await?
        .output;
    let authorities = if ctx.has_action("authority.list") {
        read_all_rows(&client, "authority.list", json!({ "position_id": id })).await?
    } else {
        Vec::new()
    };
    let mut classes: Vec<String> = authorities
        .iter()
        .map(|row| text(row, "decision_class"))
        .filter(|class| class != "—")
        .collect();
    classes.sort();
    classes.dedup();
    if classes.is_empty() {
        classes.push("approve".to_owned());
    }
    let mut escalations = Vec::new();
    if ctx.has_action("positions.escalate_for") {
        for class in classes {
            let input = json!({ "position_id": id, "decision_class": class });
            match client
                .invoke("positions.escalate_for", input, InvokeOptions::default())
                .await
            {
                Ok(invocation) => {
                    escalations.push((class, Escalation::Resolved(invocation.output)))
                }
                Err(error) => escalations.push((class, Escalation::Refused(refusal(&error)))),
            }
        }
    }
    Ok(SeatData {
        detail,
        authorities,
        escalations,
    })
}

#[component]
pub fn PositionSeatScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let params = use_params_map();
    let seat_id = move || params.get().get("id").unwrap_or_default();
    let has = move || ctx.has_action("positions.get");
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let id = seat_id();
        async move { load_seat(ctx, id).await }
    });
    let retry = Callback::new(move |_| data.refetch());

    view! {
        <section class="screen" aria-labelledby="seat-title">
            <header class="screen-head">
                <div>
                    <h1 id="seat-title">"Seat"</h1>
                    <p class="muted">{seat_id}</p>
                </div>
                <button class="btn" on:click=move |_| data.refetch()>"Refresh"</button>
            </header>
            {move || if !has() {
                view! {
                    <NotYetLive
                        slice="T20"
                        detail="The seat read is not in this principal's manifest"
                    />
                }
                .into_any()
            } else {
                match data.get() {
                    None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                    Some(Err(ApiError::NotFound(_))) => {
                        view! { <Empty message="No such seat.".to_owned()/> }.into_any()
                    }
                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                    Some(Ok(data)) => {
                        let detail = data.detail;
                        let authorities = data.authorities;
                        let escalations = data.escalations;
                        let vacant = detail["holder_user_id"].is_null() && detail["binding_id"].is_null();
                        let ancestors = detail["ancestors"].as_array().cloned().unwrap_or_default();
                        let delegations = detail["delegations"].as_array().cloned().unwrap_or_default();
                        view! {
                            <section class="panel">
                                <h2>{text(&detail, "title")}</h2>
                                <p>
                                    <span class="pill">{text(&detail, "status")}</span>
                                    <span class="muted">{format!("{} {}", text(&detail, "chain"), text(&detail, "scope_kind"))}</span>
                                </p>
                                {vacant.then(|| view! {
                                    <p class="problem">"This seat is vacant: it keeps its authority and loses its vote."</p>
                                })}
                            </section>
                            <section>
                                <h2>"Chain"</h2>
                                {if ancestors.is_empty() {
                                    view! { <p class="field-hint">"This seat is a chain root."</p> }.into_any()
                                } else {
                                    view! {
                                        <ol>
                                            {ancestors
                                                .into_iter()
                                                .map(|ancestor| {
                                                    let id = text(&ancestor, "position_id");
                                                    let depth = ancestor["depth"].as_i64().unwrap_or(0);
                                                    let href = format!("/organisation/positions/{id}");
                                                    view! {
                                                        <li>
                                                            <A href=href>{id.clone()}</A>
                                                            <span class="muted">{format!("ancestor {depth}")}</span>
                                                        </li>
                                                    }
                                                })
                                                .collect_view()}
                                        </ol>
                                    }.into_any()
                                }}
                            </section>
                            <section>
                                <h2>"Delegations"</h2>
                                {if delegations.is_empty() {
                                    view! { <p class="field-hint">"No delegation on this seat."</p> }.into_any()
                                } else {
                                    view! {
                                        <table class="table" data-testid="seat-delegations">
                                            <thead>
                                                <tr>
                                                    <th>"Class"</th>
                                                    <th>"To"</th>
                                                    <th>"Starts"</th>
                                                    <th>"Ends"</th>
                                                    <th>"Revoked"</th>
                                                </tr>
                                            </thead>
                                            <tbody>
                                                {delegations
                                                    .into_iter()
                                                    .map(|row| {
                                                        view! {
                                                            <tr>
                                                                <td>{text(&row, "authority_class")}</td>
                                                                <td>{text(&row, "to_user_id")}</td>
                                                                <td>{text(&row, "starts_at")}</td>
                                                                <td>{text(&row, "ends_at")}</td>
                                                                <td>{if row["revoked_at"].is_null() { "—" } else { "yes" }}</td>
                                                            </tr>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </tbody>
                                        </table>
                                    }.into_any()
                                }}
                            </section>
                            <section>
                                <h2>"Escalation per class"</h2>
                                {if escalations.is_empty() {
                                    view! { <p class="field-hint">"No decision class to resolve."</p> }.into_any()
                                } else {
                                    view! {
                                        <table class="table" data-testid="seat-escalations">
                                            <thead>
                                                <tr>
                                                    <th>"Class"</th>
                                                    <th>"Resolves to"</th>
                                                </tr>
                                            </thead>
                                            <tbody>
                                                {escalations
                                                    .into_iter()
                                                    .map(|(class, resolved)| match resolved {
                                                        Escalation::Resolved(value) => {
                                                            let id = text(&value, "ancestor_id");
                                                            let depth = value["depth"].as_i64().unwrap_or(0);
                                                            let href = format!("/organisation/positions/{id}");
                                                            view! {
                                                                <tr>
                                                                    <td>{class}</td>
                                                                    <td>
                                                                        <A href=href>{id.clone()}</A>
                                                                        <span class="muted">{format!("depth {depth}")}</span>
                                                                    </td>
                                                                </tr>
                                                            }
                                                            .into_any()
                                                        }
                                                        Escalation::Refused(text) => view! {
                                                            <tr>
                                                                <td>{class}</td>
                                                                <td class="problem">{text}</td>
                                                            </tr>
                                                        }
                                                        .into_any(),
                                                    })
                                                    .collect_view()}
                                            </tbody>
                                        </table>
                                    }.into_any()
                                }}
                            </section>
                            <section>
                                <h2>"Authority rows"</h2>
                                {if authorities.is_empty() {
                                    view! { <p class="field-hint">"No authority rows on this seat."</p> }.into_any()
                                } else {
                                    view! {
                                        <table class="table" data-testid="seat-authority">
                                            <thead>
                                                <tr>
                                                    <th>"Action"</th>
                                                    <th>"Class"</th>
                                                    <th>"Allowed"</th>
                                                    <th>"Ceiling"</th>
                                                </tr>
                                            </thead>
                                            <tbody>
                                                {authorities
                                                    .into_iter()
                                                    .map(|row| {
                                                        view! {
                                                            <tr>
                                                                <td>{text(&row, "action")}</td>
                                                                <td>{text(&row, "decision_class")}</td>
                                                                <td>{if row["allowed"].as_bool().unwrap_or(false) { "yes" } else { "no" }}</td>
                                                                <td>{text(&row, "max_effect")}</td>
                                                            </tr>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </tbody>
                                        </table>
                                    }.into_any()
                                }}
                            </section>
                        }
                        .into_any()
                    }
                }
            }}
            <SeatQueues position_id=seat_id()/>
        </section>
    }
}

// ── seat queues (conveyor#1702 D4) ──────────────────────────────────────────────────────

/// One computed queue table: the card, its project, lane and holder the server returned.
fn queue_table(rows: Vec<Value>, testid: &'static str) -> impl IntoView {
    view! {
        <table class="table" data-testid=testid>
            <thead>
                <tr>
                    <th>"Card"</th><th>"Project"</th><th>"Lane"</th>
                    <th>"Kind"</th><th>"Due"</th><th>"Assignee"</th>
                </tr>
            </thead>
            <tbody>
                {rows.into_iter().map(|row| view! {
                    <tr>
                        <td>{text(&row, "card_name")}</td>
                        <td class="mono">{text(&row, "project_id")}</td>
                        <td class="mono">{text(&row, "list_id")}</td>
                        <td>{text(&row, "list_kind")}</td>
                        <td>{row.get("due_at").and_then(Value::as_str).unwrap_or("—").to_owned()}</td>
                        <td class="mono">
                            {row.get("assignee_id").and_then(Value::as_str).unwrap_or("—").to_owned()}
                        </td>
                    </tr>
                }).collect_view()}
            </tbody>
        </table>
    }
}

/// The three computed queues of one seat: the position queue, the leased-or-live working set,
/// and the team queue over the command chain with an explicit vacant toggle.
#[component]
fn SeatQueues(#[prop(into)] position_id: String) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let refresh = RwSignal::new(0_u32);
    let include_vacant = RwSignal::new(false);
    let queue_id = position_id.clone();
    let queue = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let id = queue_id.clone();
        let client = ctx.client();
        async move {
            if !ctx.has_action("queues.position") {
                return Ok(Vec::new());
            }
            read_all_rows(&client, "queues.position", json!({ "position_id": id })).await
        }
    });
    let working_id = position_id.clone();
    let working = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let id = working_id.clone();
        let client = ctx.client();
        async move {
            if !ctx.has_action("queues.working_set") {
                return Ok(Vec::new());
            }
            read_all_rows(&client, "queues.working_set", json!({ "position_id": id })).await
        }
    });
    let team = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let id = position_id.clone();
        let vacant = include_vacant.get();
        let client = ctx.client();
        async move {
            if !ctx.has_action("queues.team") {
                return Ok(Vec::new());
            }
            read_all_rows(
                &client,
                "queues.team",
                json!({ "team_root_id": id, "include_vacant": vacant }),
            )
            .await
        }
    });
    let retry = Callback::new(move |_| {
        queue.refetch();
        working.refetch();
        team.refetch();
    });

    view! {
        <section>
            <h2>"Queue"</h2>
            {move || if !ctx.has_action("queues.position") {
                view! {
                    <p class="muted" role="note">
                        "queues.position is not in this role's manifest, so the seat queue is unavailable to your role."
                    </p>
                }.into_any()
            } else {
                match queue.get() {
                    None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                    Some(Ok(rows)) if rows.is_empty() => view! {
                        <Empty message="No live card on this seat yet.".to_owned()/>
                    }.into_any(),
                    Some(Ok(rows)) => queue_table(rows, "seat-queue").into_any(),
                }
            }}
            <h2>"Working set"</h2>
            {move || if !ctx.has_action("queues.working_set") {
                view! {
                    <p class="muted" role="note">
                        "queues.working_set is not in this role's manifest."
                    </p>
                }.into_any()
            } else {
                match working.get() {
                    None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                    Some(Ok(rows)) if rows.is_empty() => view! {
                        <Empty message="No leased or live-run card on this seat.".to_owned()/>
                    }.into_any(),
                    Some(Ok(rows)) => queue_table(rows, "seat-working-set").into_any(),
                }
            }}
            <h2>"Team queue"</h2>
            <label class="field">
                <span>"Include vacant seats"</span>
                <input
                    type="checkbox"
                    prop:checked=move || include_vacant.get()
                    on:change=move |event| {
                        include_vacant.set(
                            event
                                .target()
                                .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
                                .map(|input| input.checked())
                                .unwrap_or(false),
                        );
                    }
                />
            </label>
            {move || if !ctx.has_action("queues.team") {
                view! {
                    <p class="muted" role="note">
                        "queues.team is not in this role's manifest."
                    </p>
                }.into_any()
            } else {
                match team.get() {
                    None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                    Some(Ok(rows)) if rows.is_empty() => view! {
                        <Empty message="No card over this team's chain yet.".to_owned()/>
                    }.into_any(),
                    Some(Ok(rows)) => queue_table(rows, "seat-team-queue").into_any(),
                }
            }}
        </section>
    }
}
